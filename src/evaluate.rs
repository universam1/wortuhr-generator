//! Evaluation Suite: prüft ein Raster gegen den süddeutschen Wortschatz.

use crate::layout::{tokenize, upper, Layout};
use crate::vocab::{variants, Options};
use std::fmt;

/// Die von Hand gepflegten Beispiele, ins Programm eingebaut.
pub const GOLD: &str = include_str!("../eval/beispiele.tsv");

fn squash(text: &str) -> String {
    upper(text).replace(['+', ' '], "")
}

/// (Stunde, Minute, Satz)
pub fn parse_gold(text: &str) -> Result<Vec<(u32, u32, String)>, String> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|line| {
            let bad = || format!("ungültige Beispielzeile: {line}");
            let (clock, sentence) = line.split_once('\t').ok_or_else(bad)?;
            let (h, m) = clock.split_once(':').ok_or_else(bad)?;
            let hour: u32 = h.parse().map_err(|_| bad())?;
            let minute: u32 = m.parse().map_err(|_| bad())?;
            Ok((hour % 12, minute, sentence.trim().to_string()))
        })
        .collect()
}

pub fn check_case(layout: &Layout, hour: u32, minute: u32, sentence: &str) -> Result<(), String> {
    let wanted = squash(sentence);
    let phrase = variants(hour, minute, &Options::default())
        .into_iter()
        .find(|v| squash(v) == wanted)
        .ok_or("fehlt im Wortschatz")?;
    let hits = layout.find(&phrase).ok_or("im Raster nicht ablesbar")?;
    let lit: String = hits.iter().flat_map(|&(r, c, n)| &layout.rows[r][c..c + n]).collect();
    if lit != wanted {
        return Err(format!("leuchtet falsch: {lit}"));
    }
    Ok(())
}

pub struct Report {
    width: usize,
    height: usize,
    gold_total: usize,
    pub gold_failed: Vec<String>,
    gold_skipped: usize,
    minutes_total: usize,
    pub minutes_shown: usize,
    pub variants_total: usize,
    pub variants_shown: usize,
    split_words: usize,
    words: usize,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.gold_failed.is_empty() && self.minutes_shown == self.minutes_total
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (w, h) = (self.width, self.height);
        let ratio = w.max(h) as f64 / w.min(h) as f64;
        writeln!(f, "Raster:                 {w} x {h} = {} Zellen (Seitenverhältnis {ratio:.2})", w * h)?;
        write!(f, "Beispiele:              {}/{}", self.gold_total - self.gold_failed.len(), self.gold_total)?;
        if self.gold_skipped > 0 {
            write!(f, " ({} Nebenformen nicht geprüft)", self.gold_skipped)?;
        }
        writeln!(f)?;
        writeln!(f, "Minuten anzeigbar:      {}/{}", self.minutes_shown, self.minutes_total)?;
        writeln!(f, "Sprechweisen ablesbar:  {}/{}", self.variants_shown, self.variants_total)?;
        let split = 100.0 * self.split_words as f64 / self.words.max(1) as f64;
        write!(f, "Gesplittet leuchtende Wörter: {split:.1} %")?;
        for failure in &self.gold_failed {
            write!(f, "\n  FEHLER {failure}")?;
        }
        Ok(())
    }
}

/// `opt` bestimmt, welche Sprechweisen das Raster zeigen soll.
pub fn evaluate(layout: &Layout, opt: &Options) -> Result<Report, String> {
    let mut report = Report {
        width: layout.width(),
        height: layout.height(),
        gold_total: 0,
        gold_failed: vec![],
        gold_skipped: 0,
        minutes_total: 0,
        minutes_shown: 0,
        variants_total: 0,
        variants_shown: 0,
        split_words: 0,
        words: 0,
    };
    for (hour, minute, sentence) in parse_gold(GOLD)? {
        let wanted = squash(&sentence);
        let in_full = variants(hour, minute, &Options::default()).iter().any(|v| squash(v) == wanted);
        let in_scope = variants(hour, minute, opt).iter().any(|v| squash(v) == wanted);
        if in_full && !in_scope {
            report.gold_skipped += 1;
            continue;
        }
        report.gold_total += 1;
        if let Err(why) = check_case(layout, hour, minute, &sentence) {
            report.gold_failed.push(format!("{hour:02}:{minute:02} {sentence:?}: {why}"));
        }
    }
    for hour in 0..opt.hours() {
        for minute in (0..60).step_by(opt.raster.max(1) as usize) {
            let mut shown = 0;
            for phrase in variants(hour, minute, opt) {
                report.variants_total += 1;
                let Some(hits) = layout.find(&phrase) else { continue };
                shown += 1;
                // gesplittet: Teile eines Wortes liegen nicht aneinander
                let mut split = false;
                for (i, (_, glued)) in tokenize(&phrase).iter().enumerate() {
                    if !glued {
                        report.words += 1;
                        split = false;
                    } else if !split && (hits[i - 1].0, hits[i - 1].1 + hits[i - 1].2) != (hits[i].0, hits[i].1) {
                        report.split_words += 1;
                        split = true;
                    }
                }
            }
            report.variants_shown += shown;
            report.minutes_total += 1;
            report.minutes_shown += usize::from(shown > 0);
        }
    }
    Ok(report)
}
