//! Freie TTF-Schriften (fonts/, OFL) als druckbare Ausschnitte.
//!
//! Jeder Buchstabe wird mit 0,1 mm gerastert. Hängt Material nicht oder nur
//! dünner als `MIN_STEG` am Rest, kommt ein senkrechter Steg dazu; Haarlinien
//! werden auf Düsenbreite verbreitert.

use crate::render::{letter_size, outline, CELL, STROKE};
use ttf_parser::{Face, OutlineBuilder, Tag};

const RES: f64 = 0.1;
/// Schmalstes Material, das noch trägt (2 Bahnen einer 0,4-mm-Düse).
const MIN_STEG: f64 = 0.8;
/// Schmalster Schlitz, durch den Licht fällt und der sich drucken lässt.
const MIN_SCHLITZ: f64 = 0.4;
const STEG: f64 = 1.2;
pub const ZEICHEN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜẞ";

/// (Datei, Anzeigename)
pub const SCHRIFTEN: [(&str, &str); 15] = [
    ("stardosstencil", "Stardos Stencil (Serife)"),
    ("allertastencil", "Allerta Stencil"),
    ("sairastencilone", "Saira Stencil"),
    ("bigshouldersstencil", "Big Shoulders Stencil"),
    ("blackopsone", "Black Ops One (Militär)"),
    ("sirinstencil", "Sirin Stencil (Serife)"),
    ("sticknobills", "Stick No Bills"),
    ("sharetechmono", "Share Tech Mono (CNC-Look)"),
    ("michroma", "Michroma (technisch)"),
    ("orbitron", "Orbitron (technisch)"),
    ("josefinsans", "Josefin Sans (geometrisch)"),
    ("comfortaa", "Comfortaa (rund)"),
    ("zillaslab", "Zilla Slab (Serife kräftig)"),
    ("ebgaramond", "EB Garamond (Serife)"),
    ("playfairdisplay", "Playfair Display (Serife fein)"),
];

/// Ausschnitt eines Buchstabens in mm, Ursprung links oben in der Zelle.
pub struct Glyph {
    /// SVG-Pfad der Kontur
    pub path: String,
    /// dieselbe Kontur als Polygone (für das CAD)
    pub polys: Vec<Vec<(f64, f64)>>,
    /// Verbreiterung der Kontur nach außen
    pub offset: f64,
    /// Stege: (x, y, Breite, Höhe)
    pub bridges: Vec<(f64, f64, f64, f64)>,
}

#[derive(Default)]
struct Pen {
    path: String,
    polys: Vec<Vec<(f64, f64)>>,
    scale: (f64, f64),
    origin: (f64, f64),
}

impl Pen {
    fn map(&self, x: f32, y: f32) -> (f64, f64) {
        (self.origin.0 + f64::from(x) * self.scale.0, self.origin.1 - f64::from(y) * self.scale.1)
    }

    fn last(&self) -> (f64, f64) {
        *self.polys.last().and_then(|p| p.last()).expect("Kontur begonnen")
    }

    fn curve(&mut self, command: char, controls: &[(f64, f64)]) {
        let mut points = vec![self.last()];
        points.extend_from_slice(controls);
        for step in 1..=8 {
            let t = f64::from(step) / 8.0;
            // de Casteljau
            let mut p = points.clone();
            while p.len() > 1 {
                p = p.windows(2).map(|w| (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t)).collect();
            }
            self.polys.last_mut().expect("Kontur begonnen").push(p[0]);
        }
        self.path.push(command);
        for (x, y) in controls {
            self.path += &format!("{x:.2} {y:.2} ");
        }
    }
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.map(x, y);
        self.path += &format!("M{:.2} {:.2}", p.0, p.1);
        self.polys.push(vec![p]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.map(x, y);
        self.path += &format!("L{:.2} {:.2}", p.0, p.1);
        self.polys.last_mut().expect("Kontur begonnen").push(p);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let c = [self.map(x1, y1), self.map(x, y)];
        self.curve('Q', &c);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let c = [self.map(x1, y1), self.map(x2, y2), self.map(x, y)];
        self.curve('C', &c);
    }
    fn close(&mut self) {
        self.path.push('Z');
    }
}

/// Raster einer Zelle; `true` = ausgeschnitten.
#[derive(Clone)]
pub struct Raster {
    n: usize,
    cut: Vec<bool>,
}

impl Raster {
    /// Füllregel "nonzero" wie in SVG.
    fn fill(polys: &[Vec<(f64, f64)>]) -> Raster {
        let n = (CELL.0 / RES) as usize;
        let mut cut = vec![false; n * n];
        for row in 0..n {
            let y = (row as f64 + 0.5) * RES;
            let mut hits: Vec<(f64, i32)> = Vec::new();
            for poly in polys {
                for i in 0..poly.len() {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    if (a.1 <= y) != (b.1 <= y) {
                        let x = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
                        hits.push((x, if b.1 > a.1 { 1 } else { -1 }));
                    }
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0;
            for w in hits.windows(2) {
                winding += w[0].1;
                if winding != 0 {
                    for col in (w[0].0 / RES).round().max(0.0) as usize..((w[1].0 / RES).round() as usize).min(n) {
                        cut[row * n + col] = true;
                    }
                }
            }
        }
        Raster { n, cut }
    }

    /// Ausschnitt (`to` = true) oder Material (`to` = false) um `radius` mm verbreitern.
    fn grow(&self, radius: f64, to: bool) -> Raster {
        let r = (radius / RES).round() as isize;
        let disk: Vec<(isize, isize)> = (-r..=r)
            .flat_map(|y| (-r..=r).map(move |x| (x, y)))
            .filter(|(x, y)| x * x + y * y <= r * r)
            .collect();
        let n = self.n as isize;
        let mut out = self.clone();
        for i in 0..n * n {
            if self.cut[i as usize] != to {
                continue;
            }
            for &(dx, dy) in &disk {
                let (x, y) = (i % n + dx, i / n + dy);
                if (0..n).contains(&x) && (0..n).contains(&y) {
                    out.cut[(y * n + x) as usize] = to;
                }
            }
        }
        out
    }

    /// Zusammenhängende Materialflächen ohne Verbindung zum Rand.
    pub fn islands(&self) -> Vec<Vec<usize>> {
        let n = self.n;
        let mut seen = self.cut.clone();
        let mut found = Vec::new();
        for start in 0..n * n {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let (mut area, mut stack, mut border) = (Vec::new(), vec![start], false);
            while let Some(i) = stack.pop() {
                area.push(i);
                let (x, y) = (i % n, i / n);
                border |= x == 0 || y == 0 || x == n - 1 || y == n - 1;
                let next = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < n).then(|| i + 1),
                    (y > 0).then(|| i - n),
                    (y + 1 < n).then(|| i + n),
                ];
                for j in next.into_iter().flatten() {
                    if !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            if !border {
                found.push(area);
            }
        }
        found
    }

    /// Anteil des Ausschnitts, der schmaler als `MIN_SCHLITZ` ist.
    pub fn hairlines(&self) -> f64 {
        let opened = self.grow(MIN_SCHLITZ / 2.0, false).grow(MIN_SCHLITZ / 2.0, true);
        let all = self.cut.iter().filter(|&&c| c).count();
        let lost = self.cut.iter().zip(&opened.cut).filter(|&(&a, &b)| a && !b).count();
        lost as f64 / all.max(1) as f64
    }

    /// Lose Inseln, auch solche, die nur an zu dünnem Material hängen.
    pub fn loose(&self) -> Vec<Vec<usize>> {
        let mut all = self.grow(MIN_STEG / 2.0 - RES / 2.0, true).islands();
        all.extend(self.islands());
        all
    }

    fn clear(&mut self, (x, y, w, h): (f64, f64, f64, f64)) {
        let n = self.n;
        for row in 0..n {
            for col in 0..n {
                let (px, py) = ((col as f64 + 0.5) * RES, (row as f64 + 0.5) * RES);
                if (x..x + w).contains(&px) && (y..y + h).contains(&py) {
                    self.cut[row * n + col] = false;
                }
            }
        }
    }

    /// Stege nach oben und unten, bis nichts mehr lose ist.
    fn bridge(&mut self) -> Vec<(f64, f64, f64, f64)> {
        let mut bridges = Vec::new();
        for _ in 0..4 {
            let loose = self.loose();
            let Some(island) = loose.iter().max_by_key(|a| a.len()) else { break };
            let n = self.n;
            let cx = island.iter().map(|i| (i % n) as f64).sum::<f64>() / island.len() as f64;
            let cy = island.iter().map(|i| (i / n) as f64).sum::<f64>() / island.len() as f64;
            let (cx, cy) = ((cx + 0.5) * RES, (cy + 0.5) * RES);
            // von der Inselmitte bis hinter den äußersten Schnitt in dieser Spalte
            let rows: Vec<usize> = (0..n)
                .filter(|&r| {
                    let from = ((cx - STEG / 2.0) / RES).max(0.0) as usize;
                    (from..(((cx + STEG / 2.0) / RES) as usize).min(n)).any(|c| self.cut[r * n + c])
                })
                .collect();
            let top = rows.first().map_or(cy, |&r| r as f64 * RES - STROKE / 2.0);
            let bottom = rows.last().map_or(cy, |&r| (r + 1) as f64 * RES + STROKE / 2.0);
            for rect in [(cx - STEG / 2.0, top, STEG, cy - top), (cx - STEG / 2.0, cy, STEG, bottom - cy)] {
                self.clear(rect);
                bridges.push(rect);
            }
        }
        bridges
    }
}

pub struct Font {
    pub name: &'static str,
    pub glyphs: Vec<(char, Glyph, Raster)>,
}

/// Eigene Schablonenschrift als Ersatz für fehlende Zeichen (ẞ).
fn fallback(c: char) -> Result<Pen, String> {
    let (width, height) = letter_size(CELL);
    let (left, top) = ((CELL.0 - width) / 2.0, (CELL.1 - height) / 2.0);
    let mut pen = Pen::default();
    for stroke in outline(c, width, height)? {
        for w in stroke.windows(2) {
            let (a, b) = ((w[0].0 + left, w[0].1 + top), (w[1].0 + left, w[1].1 + top));
            let len = (b.0 - a.0).hypot(b.1 - a.1).max(1e-9);
            let (nx, ny) = (-(b.1 - a.1) / len * STROKE / 2.0, (b.0 - a.0) / len * STROKE / 2.0);
            let quad = [(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)];
            pen.path += &format!(
                "M{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}Z",
                quad[0].0, quad[0].1, quad[1].0, quad[1].1, quad[2].0, quad[2].1, quad[3].0, quad[3].1
            );
            pen.polys.push(quad.to_vec());
        }
    }
    Ok(pen)
}

fn glyph(face: &Face, c: char, cap: f64, use_font: bool) -> Result<(Glyph, Raster), String> {
    let (_, height) = letter_size(CELL);
    let pen = match face.glyph_index(c).filter(|_| use_font) {
        Some(id) => {
            let scale = height / cap;
            let bounds = face.glyph_bounding_box(id).ok_or(format!("{c}: leeres Zeichen"))?;
            let width = f64::from(bounds.x_max - bounds.x_min) * scale;
            let sx = scale * (0.74 * CELL.0 / width).min(1.0);
            let center = f64::from(bounds.x_max + bounds.x_min) / 2.0 * sx;
            let mut pen = Pen {
                scale: (sx, scale),
                origin: (CELL.0 / 2.0 - center, (CELL.1 + height) / 2.0),
                ..Pen::default()
            };
            face.outline_glyph(id, &mut pen).ok_or(format!("{c}: keine Kontur"))?;
            pen
        }
        None => fallback(c)?,
    };
    // verbreitern, bis auch nach den Stegen kaum Haarlinien bleiben
    let mut step = 0;
    loop {
        let offset = f64::from(step) * 0.1;
        let mut raster = Raster::fill(&pen.polys).grow(offset, true);
        let bridges = raster.bridge();
        if raster.hairlines() <= 0.1 || step == 3 {
            return Ok((Glyph { path: pen.path, polys: pen.polys, offset, bridges }, raster));
        }
        step += 1;
    }
}

pub fn load(file: &str, name: &'static str) -> Result<Font, String> {
    let path = format!("{}/fonts/{file}.ttf", env!("CARGO_MANIFEST_DIR"));
    let data = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut face = Face::parse(&data, 0).map_err(|e| format!("{path}: {e}"))?;
    face.set_variation(Tag::from_bytes(b"wght"), 600.0);
    let cap = face
        .glyph_index('H')
        .and_then(|id| face.glyph_bounding_box(id))
        .map(|b| f64::from(b.y_max))
        .ok_or(format!("{path}: kein H"))?;
    let glyphs = ZEICHEN
        .chars()
        // Michroma hat für ẞ nur ein leeres Kästchen
        .map(|c| glyph(&face, c, cap, !(file == "michroma" && c == 'ẞ')).map(|(g, r)| (c, g, r)))
        .collect::<Result<_, _>>()?;
    Ok(Font { name, glyphs })
}
