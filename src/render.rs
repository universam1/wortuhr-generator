//! Simulation der Frontplatte mit eigener Schablonenschrift als SVG (Maße in mm).

use crate::layout::{Layout, GAP};
use crate::vocab::{variants, Options};

/// Strichbreite und Stegbreite in mm (druckbar mit 0,4-mm-Düse).
pub const STROKE: f64 = 1.4;
pub const BRIDGE: f64 = 1.0;

/// Strichzug auf dem Raster x 0..4, y 0..6. Am Anfang/Ende eines Zugs steht,
/// wie er für einen Steg gekürzt wird: `j` vor einem anderen Strich,
/// `h` vor seiner Gegenhälfte, `-` gar nicht.
type Stroke = (&'static str, &'static [(f64, f64)]);

#[rustfmt::skip]
fn glyph(c: char) -> Option<&'static [Stroke]> {
    const LEFT: Stroke = ("hh", &[(2.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 5.0), (1.0, 6.0), (2.0, 6.0)]);
    const RIGHT: Stroke = ("hh", &[(2.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 5.0), (3.0, 6.0), (2.0, 6.0)]);
    const STEM: Stroke = ("--", &[(0.0, 0.0), (0.0, 6.0)]);
    const P_BOWL: Stroke = ("jj", &[(0.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.2), (3.0, 3.2), (0.0, 3.2)]);
    Some(match c {
        'A' | 'Ä' => &[("--", &[(0.0, 6.0), (0.0, 1.5), (1.2, 0.0), (2.8, 0.0), (4.0, 1.5), (4.0, 6.0)]),
                       ("jj", &[(0.0, 3.8), (4.0, 3.8)])],
        'B' => &[STEM, ("jj", &[(0.0, 0.0), (3.0, 0.0), (4.0, 0.9), (4.0, 2.0), (3.0, 3.0), (0.0, 3.0)]),
                 ("jj", &[(0.0, 3.0), (3.0, 3.0), (4.0, 4.0), (4.0, 5.1), (3.0, 6.0), (0.0, 6.0)])],
        'C' => &[("--", &[(4.0, 1.0), (3.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0)])],
        'D' => &[STEM, ("jj", &[(0.0, 0.0), (2.5, 0.0), (4.0, 1.5), (4.0, 4.5), (2.5, 6.0), (0.0, 6.0)])],
        'E' => &[("--", &[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0), (4.0, 6.0)]), ("--", &[(0.0, 3.0), (3.2, 3.0)])],
        'F' => &[("--", &[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0)]), ("--", &[(0.0, 3.0), (3.2, 3.0)])],
        'G' => &[("--", &[(4.0, 1.0), (3.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0), (4.0, 3.2), (2.2, 3.2)])],
        'H' => &[STEM, ("--", &[(4.0, 0.0), (4.0, 6.0)]), ("--", &[(0.0, 3.0), (4.0, 3.0)])],
        'I' => &[("--", &[(2.0, 0.0), (2.0, 6.0)])],
        'J' => &[("--", &[(4.0, 0.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0)])],
        'K' => &[STEM, ("--", &[(4.0, 0.0), (0.0, 3.6)]), ("--", &[(1.5, 2.3), (4.0, 6.0)])],
        'L' => &[("--", &[(0.0, 0.0), (0.0, 6.0), (4.0, 6.0)])],
        'M' => &[("--", &[(0.0, 6.0), (0.0, 0.0), (2.0, 3.0), (4.0, 0.0), (4.0, 6.0)])],
        'N' => &[("--", &[(0.0, 6.0), (0.0, 0.0), (4.0, 6.0), (4.0, 0.0)])],
        'O' | 'Ö' => &[LEFT, RIGHT],
        'P' => &[STEM, P_BOWL],
        'Q' => &[LEFT, RIGHT, ("--", &[(2.4, 4.0), (4.0, 6.0)])],
        'R' => &[STEM, P_BOWL, ("--", &[(2.0, 3.2), (4.0, 6.0)])],
        'S' => &[("--", &[(4.0, 1.0), (3.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 2.0), (1.0, 3.0), (3.0, 3.0), (4.0, 4.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0)])],
        'T' => &[("--", &[(0.0, 0.0), (4.0, 0.0)]), ("--", &[(2.0, 0.0), (2.0, 6.0)])],
        'U' | 'Ü' => &[("--", &[(0.0, 0.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0), (4.0, 0.0)])],
        'V' => &[("--", &[(0.0, 0.0), (2.0, 6.0), (4.0, 0.0)])],
        'W' => &[("--", &[(0.0, 0.0), (0.8, 6.0), (2.0, 2.5), (3.2, 6.0), (4.0, 0.0)])],
        'X' => &[("--", &[(0.0, 0.0), (4.0, 6.0)]), ("--", &[(4.0, 0.0), (0.0, 6.0)])],
        'Y' => &[("--", &[(0.0, 0.0), (2.0, 3.0), (4.0, 0.0)]), ("--", &[(2.0, 3.0), (2.0, 6.0)])],
        'Z' => &[("--", &[(0.0, 0.0), (4.0, 0.0), (0.0, 6.0), (4.0, 6.0)])],
        'ẞ' => &[("--", &[(0.0, 6.0), (0.0, 1.0), (1.0, 0.0), (3.2, 0.0), (4.0, 0.8), (2.0, 2.6), (4.0, 4.0), (4.0, 5.0), (3.0, 6.0), (1.8, 6.0)])],
        _ => return None,
    })
}

type Points = Vec<(f64, f64)>;

/// Zug vom Anfang her um `by` mm kürzen.
fn trim_start(points: &mut Points, mut by: f64) {
    while by > 0.0 && points.len() > 1 {
        let (a, b) = (points[0], points[1]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        if len > by {
            let t = by / len;
            points[0] = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            return;
        }
        points.remove(0);
        by -= len;
    }
}

/// Die Aussparungen eines Buchstabens in mm, links oben bei (0, 0).
pub fn outline(c: char, width: f64, height: f64) -> Result<Vec<Points>, String> {
    let strokes = glyph(c).ok_or(format!("kein Zeichen für {c:?}"))?;
    let umlaut = matches!(c, 'Ä' | 'Ö' | 'Ü');
    // Umlaute: Buchstabe etwas niedriger, darüber zwei Punkte
    let top = if umlaut { STROKE + BRIDGE } else { 0.0 };
    let scale = |(x, y): (f64, f64)| (x / 4.0 * width, top + y / 6.0 * (height - top));
    let mut out: Vec<Points> = strokes
        .iter()
        .map(|(cuts, points)| {
            let mut p: Points = points.iter().map(|&q| scale(q)).collect();
            for (end, cut) in cuts.chars().enumerate() {
                let by = match cut {
                    'j' => BRIDGE + STROKE / 2.0,
                    'h' => BRIDGE / 2.0,
                    _ => continue,
                };
                if end == 1 {
                    p.reverse();
                }
                trim_start(&mut p, by);
                if end == 1 {
                    p.reverse();
                }
            }
            p
        })
        .collect();
    if umlaut {
        for x in [0.22 * width, 0.78 * width] {
            out.push(vec![(x, -STROKE / 2.0), (x, STROKE / 2.0)]);
        }
    }
    Ok(out)
}

/// Fällt etwas heraus? Rastert den Buchstaben (0,1 mm) und flutet das Material
/// von außen; jede nicht erreichte Materialstelle wäre eine lose Insel.
pub fn has_island(c: char, width: f64, height: f64) -> Result<bool, String> {
    const RES: f64 = 0.1;
    let pad = 2.0 * STROKE;
    let (nx, ny) = (((width + 2.0 * pad) / RES) as usize, ((height + 2.0 * pad) / RES) as usize);
    let strokes = outline(c, width, height)?;
    let cut = |px: f64, py: f64| {
        strokes.iter().any(|s| {
            let on_segment = s.windows(2).any(|w| {
                let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let len = dx.hypot(dy);
                let along = ((px - w[0].0) * dx + (py - w[0].1) * dy) / len;
                let across = ((px - w[0].0) * dy - (py - w[0].1) * dx).abs() / len;
                (0.0..=len).contains(&along) && across <= STROKE / 2.0
            });
            on_segment
                || s[1..s.len() - 1].iter().any(|&(x, y)| (px - x).hypot(py - y) <= STROKE / 2.0)
        })
    };
    let mut free: Vec<bool> = (0..nx * ny)
        .map(|i| !cut((i % nx) as f64 * RES - pad, (i / nx) as f64 * RES - pad))
        .collect();
    let mut stack = vec![0];
    free[0] = false;
    while let Some(i) = stack.pop() {
        let (x, y) = (i % nx, i / nx);
        let neighbours = [
            (x > 0).then(|| i - 1),
            (x + 1 < nx).then(|| i + 1),
            (y > 0).then(|| i - nx),
            (y + 1 < ny).then(|| i + nx),
        ];
        for j in neighbours.into_iter().flatten() {
            if free[j] {
                free[j] = false;
                stack.push(j);
            }
        }
    }
    Ok(free.contains(&true))
}

pub struct Front {
    /// Zellengröße in mm (Spaltenabstand = LED-Abstand, Zeilenabstand)
    pub cell: (f64, f64),
    /// Kantenlänge der quadratischen Platte in mm
    pub plate: f64,
}

/// Buchstabengröße (Breite, Höhe): passt in die Zelle und bleibt schmaler als hoch.
pub fn letter_size((cw, ch): (f64, f64)) -> (f64, f64) {
    let height = (0.68 * ch).min(1.6 * 0.68 * cw);
    ((0.62 * cw).min(0.72 * height), height)
}

/// Leere Zellen mit unauffälligen Füllbuchstaben belegen.
pub(crate) fn filled(layout: &Layout, row: usize, col: usize) -> char {
    const FILL: &[u8] = b"KMBLTARHPXOG";
    match layout.rows[row][col] {
        GAP => FILL[(row * 7 + col * 5) % FILL.len()] as char,
        c => c,
    }
}

/// SVG der Front; `lit` sind die leuchtenden Stellen (siehe `Layout::find`).
pub fn svg(layout: &Layout, front: &Front, lit: &[(usize, usize, usize)]) -> Result<String, String> {
    let (cw, ch) = front.cell;
    let (grid_w, grid_h) = (cw * layout.width() as f64, ch * layout.height() as f64);
    if grid_w > front.plate || grid_h > front.plate {
        return Err(format!("Raster {grid_w:.0} x {grid_h:.0} mm passt nicht auf {} mm", front.plate));
    }
    let (width, height) = letter_size(front.cell);
    let (left, top) = ((front.plate - grid_w) / 2.0, (front.plate - grid_h) / 2.0);
    let p = front.plate;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {p} {p}\" width=\"{p}mm\" height=\"{p}mm\">\n\
         <rect width=\"{p}\" height=\"{p}\" rx=\"3\" fill=\"#141414\"/>\n\
         <g fill=\"none\" stroke-width=\"{STROKE}\" stroke-linejoin=\"round\">\n"
    );
    for row in 0..layout.height() {
        for col in 0..layout.width() {
            let c = filled(layout, row, col);
            if has_island(c, width, height)? {
                return Err(format!("{c}: Innenfläche würde herausfallen"));
            }
            let on = lit.iter().any(|&(r, c0, n)| r == row && (c0..c0 + n).contains(&col));
            let color = if on { "#ffd9a0" } else { "#4a4a48" };
            out += &format!("<g class=\"c\" stroke=\"{color}\">\n");
            let x = left + col as f64 * cw + (cw - width) / 2.0;
            let y = top + row as f64 * ch + (ch - height) / 2.0;
            for stroke in outline(c, width, height)? {
                let points: Vec<String> =
                    stroke.iter().map(|(px, py)| format!("{:.2},{:.2}", x + px, y + py)).collect();
                out += &format!("<polyline points=\"{}\"/>\n", points.join(" "));
            }
            out += "</g>\n";
        }
    }
    out += "</g>\n</svg>\n";
    Ok(out)
}

/// Web-Simulator: eine HTML-Datei mit der Front und allen Sätzen jeder Minute
/// (12 Stunden). Die Zellen sind zeilenweise durchnummeriert.
pub fn simulator(layout: &Layout, front: &Front, opt: &Options) -> Result<String, String> {
    let picture = svg(layout, front, &[])?
        // die Farbe kommt im Simulator aus dem Stylesheet
        .replace(" stroke=\"#4a4a48\"", "");
    let mut times = Vec::new();
    for hour in 0..12 {
        for minute in 0..60 {
            let mut forms = Vec::new();
            for phrase in variants(hour, minute, opt) {
                let hits = layout.find(&phrase).ok_or(format!("nicht ablesbar: {phrase}"))?;
                let cells: Vec<String> = hits
                    .iter()
                    .flat_map(|&(r, c, n)| (c..c + n).map(move |x| (r * layout.width() + x).to_string()))
                    .collect();
                forms.push(format!("[\"{}\",[{}]]", phrase.replace('+', ""), cells.join(",")));
            }
            if forms.is_empty() {
                return Err(format!("{hour:02}:{minute:02} ist nicht sagbar"));
            }
            times.push(format!("[{}]", forms.join(",")));
        }
    }
    Ok(include_str!("simulator.html")
        .replace("__SVG__", &picture)
        .replace("__DATA__", &format!("[\n{}\n]", times.join(",\n"))))
}
