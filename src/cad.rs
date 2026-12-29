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

/// Makro für die Teile aus `schnitt`: das Raster plus ringsum gleich viele Randzellen.
pub fn script(layout: &Layout, schnitt: &str, schrift: &str) -> Result<String, String> {
    let cut: Vec<&str> = schnitt.split_whitespace().collect();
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
    let (cw, ch) = CELL;
    let &(file, name) = SCHRIFTEN
        .iter()
        .find(|s| s.0 == schrift)
        .ok_or(format!("unbekannte Schrift {schrift}; möglich: {}", SCHRIFTEN.map(|s| s.0).join(" ")))?;
    let font = fonts::load(file, name)?;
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
            let contours: Vec<String> = glyph
                .polys
                .iter()
                .map(|p| {
                    let points: Vec<String> =
                        p.iter().map(|(px, py)| format!("({:.3},{:.3})", x + px, y + py)).collect();
                    format!("[{}]", points.join(","))
                })
                .collect();
            let bridges: Vec<String> = glyph
                .bridges
                .iter()
                .map(|(bx, by, w, h)| format!("({:.3},{:.3},{w:.3},{h:.3})", x + bx, y + by))
                .collect();
            letters += &format!(
                "    ({col}, {row}, \"{c}\", [{}], [{}]),\n",
                contours.join(", "),
                bridges.join(", ")
            );
        }
    }
    Ok(format!(
        "# Erzeugt mit `wortuhr cad`; Änderungen besser in cad/wortuhr_cad.py.\n\
         ZELLE_B, ZELLE_H = {cw:.4}, {ch:.4}\n\
         RAND_ZELLEN = {rand}\n\
         SCHNITT = {cut:?}\n\
         BUCHSTABEN = [\n{letters}]\n\n{BUILDER}"
    ))
}
