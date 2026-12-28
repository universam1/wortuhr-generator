//! Buchstabenraster und Ablesen eines Satzes in Leserichtung.
//!
//! Unabhängig von Konstruktion und Suche, dient daher als Gegenprobe.

use std::path::Path;

pub const GAP: char = '.';

/// (Teil in Großbuchstaben, klebt am vorigen Teil)
pub fn tokenize(phrase: &str) -> Vec<(Vec<char>, bool)> {
    phrase
        .split_whitespace()
        .flat_map(|word| {
            word.split('+')
                .enumerate()
                .map(|(i, part)| (upper(part).chars().collect(), i > 0))
        })
        .collect()
}

pub fn upper(text: &str) -> String {
    text.replace('ß', "ẞ").to_uppercase()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub rows: Vec<Vec<char>>,
}

/// Ein abgelesener Teil: Zeile, Spalte, Länge.
pub type Hit = (usize, usize, usize);

impl Layout {
    pub fn parse(text: &str) -> Result<Layout, String> {
        let rows: Vec<Vec<char>> = text.split_whitespace().map(|l| l.chars().collect()).collect();
        if rows.is_empty() || rows.iter().any(|r| r.len() != rows[0].len()) {
            return Err("Raster ist leer oder die Zeilen sind unterschiedlich lang".into());
        }
        Ok(Layout { rows })
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Layout, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Layout::parse(&text)
    }

    pub fn width(&self) -> usize {
        self.rows[0].len()
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    pub fn cells(&self) -> usize {
        self.width() * self.height()
    }

    /// Kleiner ist besser: Zellen plus Strafe für Abweichung vom Quadrat.
    pub fn quality(&self) -> f64 {
        let (w, h) = (self.width(), self.height());
        self.cells() as f64 + 25.0 * (w.max(h) as f64 / w.min(h) as f64 - 1.0)
    }

    pub fn text(&self) -> String {
        self.rows.iter().map(|r| r.iter().collect::<String>() + "\n").collect()
    }

    /// Früheste Lage jedes Teils, oder `None`, wenn der Satz nicht ablesbar ist.
    pub fn find(&self, phrase: &str) -> Option<Vec<Hit>> {
        let mut hits: Vec<Hit> = Vec::new();
        let (mut row, mut col) = (0, 0);
        for (token, glued) in tokenize(phrase) {
            let mut start = col + usize::from(!hits.is_empty() && !glued);
            let at = loop {
                let line = self.rows.get(row)?;
                let found = (start..(line.len() + 1).saturating_sub(token.len()))
                    .find(|&at| line[at..at + token.len()] == token[..]);
                match found {
                    Some(at) => break at,
                    None => (row, start) = (row + 1, 0),
                }
            };
            hits.push((row, at, token.len()));
            col = at + token.len();
        }
        Some(hits)
    }

    /// Legt ein einzeln leuchtendes Wort waagrecht ins Raster: dorthin, wo die
    /// meisten Buchstaben schon stehen und sonst nur freie Zellen sind, sonst in
    /// eine neue Zeile. `false`, wenn es dafür höher als `max_rows` würde.
    pub fn add_word(&mut self, word: &str, max_rows: usize) -> bool {
        let text: Vec<char> = upper(word).chars().collect();
        let (width, n) = (self.width(), text.len());
        if n > width {
            return false;
        }
        let mut best: Option<(usize, usize, usize)> = None; // (vorhanden, Zeile, Spalte)
        for (row, line) in self.rows.iter().enumerate() {
            for col in 0..=width - n {
                let cells = &line[col..col + n];
                if cells.iter().zip(&text).all(|(&c, &t)| c == GAP || c == t) {
                    let have = cells.iter().filter(|&&c| c != GAP).count();
                    if best.is_none_or(|(most, ..)| have > most) {
                        best = Some((have, row, col));
                    }
                }
            }
        }
        let (row, col) = match best {
            Some((_, row, col)) => (row, col),
            None if self.height() < max_rows => {
                self.rows.push(vec![GAP; width]);
                (self.height() - 1, 0)
            }
            None => return false,
        };
        self.rows[row][col..col + n].copy_from_slice(&text);
        true
    }

    /// Raster mit nur den leuchtenden Buchstaben.
    pub fn render(&self, hits: &[Hit]) -> String {
        let lit = |r: usize, c: usize| hits.iter().any(|&(hr, hc, n)| hr == r && (hc..hc + n).contains(&c));
        self.rows
            .iter()
            .enumerate()
            .map(|(r, line)| {
                let cells: Vec<String> = line
                    .iter()
                    .enumerate()
                    .map(|(c, &ch)| if lit(r, c) { ch } else { '·' }.to_string())
                    .collect();
                cells.join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
