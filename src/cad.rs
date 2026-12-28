//! Erzeugt das FreeCAD-Makro für die gekachelte Front mit Lichtgitter.
//!
//! Die Buchstaben kommen aus `fonts` (freie Schrift mit automatischen Stegen);
//! die Volumenkörper baut `cad/wortuhr_cad.py`, das hinter die Daten gehängt wird.

use crate::layout::Layout;
use crate::fonts::{self, SCHRIFTEN};
use crate::render::{filled, CELL};

/// Abstand der LEDs bei 60 LEDs/m in mm; zugleich die Spaltenbreite.
pub const LED_PITCH: f64 = 1000.0 / 60.0;

const BUILDER: &str = include_str!("../cad/wortuhr_cad.py");

#[derive(Clone, Copy, Debug)]
pub struct Teilung {
    /// Zellen je Kachel (Spalten, Zeilen)
    pub cells: (usize, usize),
    /// Kacheln (nebeneinander, untereinander)
    pub tiles: (usize, usize),
}

impl Default for Teilung {
    /// Testdruck: vier kleine Kacheln mit einer Kreuzfuge.
    fn default() -> Self {
        Teilung { cells: (3, 2), tiles: (2, 2) }
    }
}

/// Makro für den Ausschnitt des Rasters ab links oben.
pub fn script(layout: &Layout, split: Teilung, schrift: &str) -> Result<String, String> {
    let (cols, rows) = (split.cells.0 * split.tiles.0, split.cells.1 * split.tiles.1);
    if cols == 0 || rows == 0 || cols > layout.width() || rows > layout.height() {
        return Err(format!(
            "Ausschnitt {cols} x {rows} passt nicht in das Raster {} x {}",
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
    for row in 0..rows {
        for col in 0..cols {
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
         KACHEL_S, KACHEL_Z = {}, {}\n\
         TEILE_X, TEILE_Y = {}, {}\n\
         BUCHSTABEN = [\n{letters}]\n\n{BUILDER}",
        split.cells.0, split.cells.1, split.tiles.0, split.tiles.1
    ))
}
