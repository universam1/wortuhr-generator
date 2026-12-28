//! Erzeugt das FreeCAD-Makro für die gekachelte Front und das Lichtgitter.
//!
//! Die Buchstaben kommen aus derselben Schablonenschrift wie `render`; die
//! Volumenkörper baut `cad/wortuhr_cad.py`, das hinter die Daten gehängt wird.

use crate::layout::Layout;
use crate::render::{filled, has_island, letter_size, outline, STROKE};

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
pub fn script(layout: &Layout, cell: (f64, f64), split: Teilung) -> Result<String, String> {
    let (cols, rows) = (split.cells.0 * split.tiles.0, split.cells.1 * split.tiles.1);
    if cols == 0 || rows == 0 || cols > layout.width() || rows > layout.height() {
        return Err(format!(
            "Ausschnitt {cols} x {rows} passt nicht in das Raster {} x {}",
            layout.width(),
            layout.height()
        ));
    }
    let (cw, ch) = cell;
    let (width, height) = letter_size(cell);
    let mut letters = String::new();
    for row in 0..rows {
        for col in 0..cols {
            let c = filled(layout, row, col);
            if has_island(c, width, height)? {
                return Err(format!("{c}: Innenfläche würde herausfallen"));
            }
            let x = col as f64 * cw + (cw - width) / 2.0;
            let y = row as f64 * ch + (ch - height) / 2.0;
            let strokes: Vec<String> = outline(c, width, height)?
                .iter()
                .map(|s| {
                    let points: Vec<String> =
                        s.iter().map(|(px, py)| format!("({:.3},{:.3})", x + px, y + py)).collect();
                    format!("[{}]", points.join(","))
                })
                .collect();
            letters += &format!("    ({col}, {row}, \"{c}\", [{}]),\n", strokes.join(", "));
        }
    }
    Ok(format!(
        "# Erzeugt mit `wortuhr cad`; Änderungen besser in cad/wortuhr_cad.py.\n\
         ZELLE_B, ZELLE_H = {cw:.4}, {ch:.4}\n\
         KACHEL_S, KACHEL_Z = {}, {}\n\
         TEILE_X, TEILE_Y = {}, {}\n\
         STRICH = {STROKE}\n\
         BUCHSTABEN = [\n{letters}]\n\n{BUILDER}",
        split.cells.0, split.cells.1, split.tiles.0, split.tiles.1
    ))
}
