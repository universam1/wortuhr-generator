//! Web-Simulator: eine HTML-Datei mit einem vorberechneten Raster je
//! Wortschatz-Auswahl (Stundenzählung x 9 Gruppen) und der Schablonenschrift.

use crate::construct::construct_extras;
use crate::fonts::{self, SCHRIFTEN};
use crate::layout::{Layout, GAP};
use crate::render::{letter_size, outline, outline_serif, Points, CELL, FILL};
use crate::vocab::{phrases, Options, Stunden};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Reihenfolge der Bits; muss zu `GRUPPEN` in simulator.html passen.
const GROUPS: [&str; 9] = [
    "digital", "relativ", "halb", "viertel", "viertelbezug", "viertelnach", "dreiviertel", "minuten", "punkt",
];

/// Kantenlänge des Quadrats um das Raster; bei Gleichstand zählen die Zellen.
fn edge(layout: &Layout) -> f64 {
    let side = (layout.width() as f64 * CELL.0).max(layout.height() as f64 * CELL.1);
    side + layout.cells() as f64 / 1000.0
}

/// Auswahl Nummer `key`: je Gruppe ein Bit, darüber die Stundenzählung.
fn options(key: usize) -> Options {
    let mut opt = Options {
        stunden: [Stunden::Zwoelf, Stunden::Vierundzwanzig, Stunden::Beide][key >> GROUPS.len()],
        ..Options::default()
    };
    for (bit, group) in GROUPS.iter().enumerate() {
        if key >> bit & 1 == 0 {
            opt.without(group).expect("bekannte Gruppe");
        }
    }
    opt
}

/// Rasterzeilen mit "/" getrennt; `None`, wenn nicht jede Minute sagbar ist.
fn grid(key: usize) -> Result<Option<String>, String> {
    let Ok(texts) = phrases(&options(key)) else {
        return Ok(None);
    };
    let layout = construct_extras(&texts, edge)?;
    let rows: Vec<String> = layout.rows.iter().map(|r| r.iter().collect()).collect();
    Ok(Some(rows.join("/")))
}

type Outline = fn(char, f64, f64) -> Result<Vec<Points>, String>;

/// Die Zeichen als JSON-Objekt: je Buchstabe seine Streckenzüge.
fn alphabet(shape: Outline, width: f64, height: f64) -> Result<String, String> {
    let mut out = Vec::new();
    for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜẞ".chars() {
        let strokes: Vec<String> = shape(c, width, height)?
            .iter()
            .map(|s| {
                let p: Vec<String> = s.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
                format!("\"{}\"", p.join(" "))
            })
            .collect();
        out.push(format!("\"{c}\":[{}]", strokes.join(",")));
    }
    Ok(format!("{{{}}}", out.join(",")))
}

fn glyphs() -> Result<String, String> {
    let (width, height) = letter_size(CELL);
    Ok(format!(
        "{{\"zelle\":[{},{}],\"buchstabe\":[{width:.2},{height:.2}],\"fuell\":\"{FILL}\",\"leer\":\"{GAP}\",\"zeichen\":{},\"serifen\":{}}}",
        CELL.0,
        CELL.1,
        alphabet(outline, width, height)?,
        alphabet(outline_serif, width, height)?
    ))
}

/// Die eingebetteten Schriften als JSON-Liste.
fn embedded() -> Result<String, String> {
    let mut out = Vec::new();
    for (file, name) in SCHRIFTEN {
        let font = fonts::load(file, name)?;
        let glyphs: Vec<String> = font
            .glyphs
            .iter()
            .map(|(c, g, _)| {
                let bridges: Vec<String> = g
                    .bridges
                    .iter()
                    .map(|(x, y, w, h)| format!("[{x:.2},{y:.2},{w:.2},{h:.2}]"))
                    .collect();
                format!(
                    "\"{c}\":{{\"d\":\"{}\",\"v\":{:.2},\"s\":[{}]}}",
                    g.path,
                    g.offset,
                    bridges.join(",")
                )
            })
            .collect();
        out.push(format!("{{\"name\":\"{}\",\"zeichen\":{{{}}}}}", font.name, glyphs.join(",")));
    }
    Ok(format!("[\n{}\n]", out.join(",\n")))
}

pub fn page() -> Result<String, String> {
    let total = 3 << GROUPS.len();
    let next = AtomicUsize::new(0);
    let grids: Mutex<Vec<Result<Option<String>, String>>> = Mutex::new(vec![Ok(None); total]);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let key = next.fetch_add(1, Ordering::Relaxed);
                if key >= total {
                    break;
                }
                let result = grid(key);
                grids.lock().expect("Sperre")[key] = result;
            });
        }
    });
    let grids: Vec<String> = grids
        .into_inner()
        .expect("Sperre")
        .into_iter()
        .map(|g| g.map(|g| g.map_or("null".into(), |rows| format!("\"{rows}\""))))
        .collect::<Result<_, _>>()?;
    Ok(include_str!("simulator.html")
        .replace("__SCHRIFT__", &glyphs()?)
        .replace("__FONTS__", &embedded()?)
        .replace("__RASTER__", &format!("[\n{}\n]", grids.join(",\n"))))
}
