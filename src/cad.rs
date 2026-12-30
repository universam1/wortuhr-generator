//! Erzeugt das FreeCAD-Makro für die gekachelte Front mit Lichtgitter und hohlem Rand.
//!
//! Die Buchstaben kommen aus `fonts` (freie Schrift mit automatischen Stegen);
//! die Volumenkörper baut `cad/wortuhr_cad.py`, das hinter die Daten gehängt wird.

use crate::layout::Layout;
use crate::fonts::{self, SCHRIFTEN};
use crate::render::{filled, CELL};

/// Abstand der LEDs bei 60 LEDs/m in mm; zugleich die Spaltenbreite.
pub const LED_PITCH: f64 = 1000.0 / 60.0;

const BUILDER: &str = include_str!("../cad/wortuhr_cad.py");

/// Zerlegung von Front (15 x 15) und Rand in Puzzleteile: je Zelle ein Buchstabe,
/// groß für Front-Teile, klein für Randteile.
pub const SCHNITT: &str = include_str!("../cad/schnitt-15x15.txt");

/// Luft um den breitesten Buchstaben und über hohen Zeichen (eigene Zellgröße).
const MARGIN: f64 = 3.8;
/// Dicke der Front wie in cad/wortuhr_cad.py.
const FRONT_D: f64 = 1.6;
/// Höhe der WS2812B über der Platine.
const LED_H: f64 = 1.6;
const TOP: f64 = 2.5;

/// Abweichendes Raster: Zelle (Breite, Höhe), Lage der LED-Streifen, Gittertiefe.
#[derive(Clone, Copy)]
pub struct Grid {
    pub cell: (f64, f64),
    pub vertical: bool,
    pub depth: f64,
    /// Gesamttiefe: Stege und Rand gleich hoch; `None`: Rand in Standardtiefe.
    pub total: Option<f64>,
    /// Abstand LED-Fläche bis Front; bestimmt die Tiefe der Streifen-Aussparung.
    pub led_distance: Option<f64>,
}

/// Makro für die Teile aus `schnitt`: das Raster plus ringsum gleich viele Randzellen.
pub fn script(layout: &Layout, schnitt: &str, schrift: &str, grid: Option<Grid>) -> Result<String, String> {
    let (header, lines): (Vec<&str>, Vec<&str>) = schnitt.lines().partition(|l| l.starts_with('#'));
    let order: Vec<&str> = header.iter().flat_map(|l| l[1..].split_whitespace()).collect();
    let cut: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
    let (rows, cols) = (cut.len(), cut.first().map_or(0, |r| r.len()));
    let valid = |r: &&str| r.len() == cols && r.bytes().all(|b| b.is_ascii_alphabetic());
    if rows == 0 || !cut.iter().all(valid) {
        return Err("Schnitt: Zeilen aus Buchstaben, alle gleich lang".into());
    }
    let rand = cols.saturating_sub(layout.width()) / 2;
    let front = |r: &&str| r[rand..cols - rand].bytes().all(|b| b.is_ascii_uppercase());
    if rand == 0
        || cols != layout.width() + 2 * rand
        || rows != layout.height() + 2 * rand
        || !cut[rand..rows - rand].iter().all(front)
    {
        return Err(format!(
            "Schnitt {cols} x {rows} passt nicht zum Raster {} x {}",
            layout.width(),
            layout.height()
        ));
    }
    let (cw, ch) = grid.map_or(CELL, |g| g.cell);
    let used: std::collections::BTreeSet<char> = (0..layout.height())
        .flat_map(|row| (0..layout.width()).map(move |col| filled(layout, row, col)))
        .collect();
    let &(file, name) = SCHRIFTEN
        .iter()
        .find(|s| s.0 == schrift)
        .ok_or(format!("unbekannte Schrift {schrift}; möglich: {}", SCHRIFTEN.map(|s| s.0).join(" ")))?;
    let font = fonts::load(file, name)?;
    // bei eigener Zellgröße wachsen die Buchstaben mit, begrenzt vom breitesten
    let widest = font
        .glyphs
        .iter()
        .filter(|g| used.contains(&g.0))
        .map(|g| {
            let xs = || g.1.polys.iter().flatten().map(|p| p.0);
            xs().fold(f64::MIN, f64::max) - xs().fold(f64::MAX, f64::min)
        })
        .fold(0.0, f64::max);
    let zoom = ((cw - MARGIN) / widest).min(ch / CELL.1);
    let mut letters = String::new();
    for row in 0..layout.height() {
        for col in 0..layout.width() {
            let c = filled(layout, row, col);
            let (_, glyph, _) =
                font.glyphs.iter().find(|g| g.0 == c).ok_or(format!("kein Zeichen für {c:?}"))?;
            if glyph.offset > 0.0 {
                return Err(format!("{name}: {c} hat Haarlinien, die das CAD noch nicht verbreitert"));
            }
            let (x, y) = (col as f64 * cw, row as f64 * ch);
            // Lage in der Zelle; hohe Zeichen (Umlaute) werden gestaucht, bis sie hineinpassen
            let place = |px: f64, py: f64| match grid {
                None => (px, py),
                Some(_) => (cw / 2.0 + (px - CELL.0 / 2.0) * zoom, ch / 2.0 + (py - CELL.1 / 2.0) * zoom),
            };
            let ys = || glyph.polys.iter().flatten().map(|&(px, py)| place(px, py).1);
            let (top, bottom) = (ys().fold(f64::MAX, f64::min), ys().fold(f64::MIN, f64::max));
            let squeeze = if grid.is_some() && top < TOP { (bottom - TOP) / (bottom - top) } else { 1.0 };
            let fit = |px: f64, py: f64| {
                let (px, py) = place(px, py);
                (px, bottom - (bottom - py) * squeeze)
            };
            let contours: Vec<String> = glyph
                .polys
                .iter()
                .map(|p| {
                    let points: Vec<String> =
                        p
                        .iter()
                        .map(|&(px, py)| {
                            let (px, py) = fit(px, py);
                            format!("({:.3},{:.3})", x + px, y + py)
                        })
                        .collect();
                    format!("[{}]", points.join(","))
                })
                .collect();
            let bridges: Vec<String> = glyph
                .bridges
                .iter()
                .map(|&(bx, by, w, h)| {
                    let ((x0, y0), (x1, y1)) = (fit(bx, by), fit(bx + w, by + h));
                    format!("({:.3},{:.3},{:.3},{:.3})", x + x0, y + y0, x1 - x0, y1 - y0)
                })
                .collect();
            letters += &format!(
                "    ({col}, {row}, \"{c}\", [{}], [{}]),\n",
                contours.join(", "),
                bridges.join(", ")
            );
        }
    }
    let settings = grid.map_or(String::new(), |g| {
        let vertical = if g.vertical { "True" } else { "False" };
        let depth = g.total.map_or(format!("GITTER_H = {:.1}", g.depth), |t| {
            format!("RAND_T = {t:.1}\nGITTER_H = {:.1}", t - FRONT_D)
        });
        let recess = g.led_distance.map_or(String::new(), |d| {
            let grid_depth = g.total.map_or(g.depth, |t| t - FRONT_D);
            format!("STREIFEN_T = {:.1}\n", grid_depth - d - LED_H)
        });
        format!("{depth}\nSENKRECHT = {vertical}\n{recess}")
    });
    Ok(format!(
        "# Erzeugt mit `wortuhr cad`; Änderungen besser in cad/wortuhr_cad.py.\n\
         ZELLE_B, ZELLE_H = {cw:.4}, {ch:.4}\n\
         RAND_ZELLEN = {rand}\n\
         {settings}REIHEN = {order:?}\n\
         SCHNITT = {cut:?}\n\
         BUCHSTABEN = [\n{letters}]\n\n{BUILDER}"
    ))
}
