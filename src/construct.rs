//! Konstruktion des Rasters aus der Grammatik, ohne Zufallssuche.
//!
//! Jeder Satz hat die Form
//!
//! ```text
//!     es ist | Zahl [Minuten] vor/nach [drei viertel|halb] | Stunde   (relativ)
//!     es ist | Stunde | Uhr | Zahl                                    (digital)
//! ```
//!
//! Weil "fünf nach fünf" dasselbe Wort zweimal braucht, kommt jedes Zahlwort
//! mindestens zweimal vor. Zweimal reicht auch, mit dieser Blockfolge:
//!
//! ```text
//!     ES IST | Block A: Minute (relativ) oder Stunde (digital)
//!            | Mitte:   Minuten, vor/nach, drei vier tel, halb, punkt, Uhr
//!            | Block B: Stunde (relativ) oder Minute (digital)
//! ```
//!
//! Innerhalb eines Blocks ist die Reihenfolge bis auf wenige Regeln frei. Die
//! dynamische Programmierung findet je Breite die kürzeste Packung, die diese
//! Regeln einhält: Zustand = (Menge gesetzter Wörter, letztes Wort), Wert =
//! früheste Schreibposition. Die früheste Position ist nie schlechter.

use crate::layout::{tokenize, Layout, GAP};
use crate::vocab::{with_prefixes, ANFAENGE, GRUESSE, GRUSS_GRATIS};
use std::collections::{BTreeMap, HashMap};

const ONES: [&str; 9] =
    ["EINS", "ZWEI", "DREI", "VIER", "FÜNF", "SECHS", "SIEBEN", "ACHT", "NEUN"];
/// 13..19: Einer vor ZEHN
const TEENS: &[&str] = &["DREI", "VIER", "FÜNF", "SECHS", "SIEBEN", "ACHT", "NEUN"];

struct Word {
    name: &'static str,
    text: Vec<char>,
    preds: Vec<&'static str>,
}

type Segment = Vec<Word>;

fn word(name: &'static str, text: &str, preds: &[&'static str]) -> Word {
    Word { name, text: text.chars().collect(), preds: preds.to_vec() }
}

fn number_block(extra: &[&'static str]) -> Segment {
    let mut block: Segment =
        ONES.iter().chain(["ELF", "ZWÖLF"].iter()).chain(extra).map(|w| word(w, w, &[])).collect();
    block.push(word("ZEHN", "ZEHN", TEENS));
    block.push(word("UND", "UND", &ONES));
    block
}

/// Mögliche Lagen der beiden verschiebbaren Wörter; alle werden durchgerechnet.
#[derive(Clone, Copy)]
struct Shape {
    /// TEL für "viertel nach" im Zahlenblock A statt davor in der Mitte
    tel_in_block: bool,
    punkt_in_block: bool,
}

const SHAPES: [Shape; 4] = [
    Shape { tel_in_block: true, punkt_in_block: false },
    Shape { tel_in_block: true, punkt_in_block: true },
    Shape { tel_in_block: false, punkt_in_block: false },
    Shape { tel_in_block: false, punkt_in_block: true },
];

fn segments(shape: Shape) -> Vec<Segment> {
    // Block A: relative Minuten reichen nur bis 29, deshalb nur ZWANZIG
    let mut a = number_block(&["EINE", "NULL"]);
    a.push(word("ZWANZIG", "ZWANZIG", &["UND"]));

    let mut middle: Segment = vec![word("MINUTEN", "MINUTEN", &[])];
    let mut before: Vec<&'static str> = vec!["MINUTEN"];
    if shape.tel_in_block {
        // direkt hinter VIER, kann sich mit dem folgenden Wort überlappen
        a.push(word("TEL¹", "TEL", &["VIER"]));
    } else {
        middle.push(word("TEL¹", "TEL", &[]));
        before.push("TEL¹");
    }
    middle.extend([
        word("VOR", "VOR", &before),
        word("NACH", "NACH", &before),
        word("DREI·", "DREI", &["VOR", "NACH"]),
        word("VIER·", "VIER", &["DREI·"]),
        word("TEL", "TEL", &["VIER·"]),
        word("HALB", "HALB", &["VOR", "NACH"]),
        word("UHR", "UHR", &[]),
    ]);
    let punkt = word("PUNKT", "PUNKT", &[]);
    if shape.punkt_in_block {
        a.push(punkt);
    } else {
        middle.push(punkt);
    }

    // Block B: digitale Minuten bis 59; "vier zig" und "fünf zig" nutzen ZWANZIG
    let mut b = number_block(&[]);
    b.extend([
        word("DREI²", "DREI", &["UND"]),
        word("VIER²", "VIER", &["UND"]),
        word("FÜNF²", "FÜNF", &["UND"]),
        word("ẞIG", "ẞIG", &["UND", "DREI²"]),
        word("ZWANZIG", "ZWANZIG", &["UND", "VIER²", "FÜNF²"]),
    ]);

    // Satzanfänge; nur die verlangten landen im Raster
    let start = |w: &'static str| vec![word(w, w, &[])];
    vec![start("WIR"), start("ES"), start("HABEN"), start("IST"), start("JETZT"), start("ISCH"), a, middle, b]
}

/// Je Wort die Bitmenge aller Wörter seines Blocks, die sicher davor stehen.
fn ancestors(segment: &Segment) -> Vec<u32> {
    let index = |name: &str| segment.iter().position(|w| w.name == name);
    let mut done: Vec<u32> = segment
        .iter()
        .map(|w| w.preds.iter().filter_map(|p| index(p)).fold(0, |m, i| m | 1 << i))
        .collect();
    loop {
        let next: Vec<u32> = done
            .iter()
            .map(|&m| (0..done.len()).filter(|i| m >> i & 1 == 1).fold(m, |a, i| a | done[i]))
            .collect();
        if next == done {
            return done;
        }
        done = next;
    }
}

/// Wort als (Block, Index)
type Node = (usize, usize);

/// Ordnet jedem Teil jedes Satzes das früheste Wort zu, das *sicher* hinter dem
/// vorigen steht. Ergebnis: je Wortpaar der nötige Abstand. Fehlt ein Paar,
/// stehen die Wörter nie im selben Satz und dürfen sich überlappen.
fn joints(segs: &[Segment], phrases: &[String]) -> Result<HashMap<(Node, Node), usize>, String> {
    let before: Vec<Vec<u32>> = segs.iter().map(ancestors).collect();
    let mut need = HashMap::new();
    for phrase in phrases {
        let mut used: Vec<Node> = Vec::new();
        for (token, glued) in tokenize(phrase) {
            let last = used.last().copied();
            let first_segment = last.map_or(0, |n| n.0);
            let node = (first_segment..segs.len())
                .find_map(|s| {
                    (0..segs[s].len())
                        .filter(|&i| {
                            segs[s][i].text.windows(token.len()).any(|w| w == &token[..])
                                && last.is_none_or(|(ls, li)| s > ls || before[s][i] >> li & 1 == 1)
                        })
                        .min_by_key(|&i| before[s][i].count_ones())
                        .map(|i| (s, i))
                })
                .ok_or_else(|| format!("Blockfolge passt nicht zu {phrase:?}"))?;
            for (j, &a) in used.iter().enumerate() {
                let gap = usize::from(!(glued && j + 1 == used.len()));
                let entry = need.entry((a, node)).or_insert(0);
                *entry = gap.max(*entry);
            }
            used.push(node);
        }
    }
    Ok(need)
}

/// (Zeile, Spalte)
type Pos = (usize, usize);

/// Früheste Position hinter `text`, wenn es auf das Wort `prev` folgt.
/// Ergebnis: (neues Ende, Startspalte).
fn place(pos: Pos, prev: &[char], gap: Option<usize>, text: &[char], width: usize) -> (Pos, usize) {
    let (row, col) = pos;
    let n = text.len();
    if gap.is_none() {
        for k in (1..prev.len().min(n)).rev() {
            if prev.ends_with(&text[..k]) && col + n - k <= width {
                return ((row, col + n - k), col - k);
            }
        }
    }
    let start = if col > 0 { col + gap.unwrap_or(0) } else { 0 };
    if start + n <= width {
        ((row, start + n), start)
    } else {
        ((row + 1, n), 0)
    }
}

struct Step {
    at: Pos,
    node: Node,
    previous: usize,
}

fn pack(segs: &[Segment], need: &HashMap<(Node, Node), usize>, used: &[u32], width: usize) -> Layout {
    let mut path: Vec<Step> = Vec::new();
    // letztes Wort -> (Position, Index in path)
    let mut frontier: BTreeMap<Option<Node>, (Pos, usize)> =
        BTreeMap::from([(None, ((0, 0), usize::MAX))]);
    for (s, segment) in segs.iter().enumerate() {
        let all = used[s];
        if all == 0 {
            continue;
        }
        let before = ancestors(segment);
        let mut layer: BTreeMap<(u32, Option<Node>), (Pos, usize)> =
            frontier.iter().map(|(&last, &value)| ((0, last), value)).collect();
        for _ in 0..all.count_ones() {
            let mut next: BTreeMap<(u32, Option<Node>), (Pos, usize)> = BTreeMap::new();
            for (&(mask, last), &(pos, previous)) in &layer {
                let prev: &[char] = last.map_or(&[], |(a, i)| &segs[a][i].text);
                for (i, w) in segment.iter().enumerate() {
                    let open = all >> i & 1 == 1 && mask >> i & 1 == 0;
                    if !open || before[i] & all & !mask != 0 {
                        continue;
                    }
                    let gap = last.and_then(|l| need.get(&(l, (s, i))).copied());
                    let (end, start) = place(pos, prev, gap, &w.text, width);
                    let key = (mask | 1 << i, Some((s, i)));
                    if next.get(&key).is_none_or(|&(old, _)| end < old) {
                        path.push(Step { at: (end.0, start), node: (s, i), previous });
                        next.insert(key, (end, path.len() - 1));
                    }
                }
            }
            layer = next;
        }
        frontier = BTreeMap::new();
        for ((_, last), value) in layer {
            if frontier.get(&last).is_none_or(|old| value.0 < old.0) {
                frontier.insert(last, value);
            }
        }
    }
    let &(end, mut at) = frontier.values().min_by_key(|v| v.0).expect("Blöcke sind nicht leer");
    let mut rows = vec![vec![GAP; width]; end.0 + 1];
    while at != usize::MAX {
        let step = &path[at];
        let text = &segs[step.node.0][step.node.1].text;
        rows[step.at.0][step.at.1..step.at.1 + text.len()].copy_from_slice(text);
        at = step.previous;
    }
    Layout { rows }
}

/// Höchstmaße in Zellen; quadratische Zellen, die Front soll möglichst quadratisch sein.
pub const MAX_BREITE: usize = 18;
const MAX_HOEHE: usize = 18;

fn with_greetings(layout: &Layout) -> Option<Layout> {
    let mut out = layout.clone();
    GRUESSE.iter().all(|w| out.add_word(w, MAX_HOEHE)).then_some(out)
}

/// Raster mit allen Satzanfängen und Grüßen.
pub fn construct_extras(
    phrases: &[String],
    score: impl Fn(&Layout) -> f64,
) -> Result<Layout, String> {
    let texts = with_prefixes(phrases, &ANFAENGE);
    let base = construct_by(&texts, 9..=MAX_BREITE, |l| {
        with_greetings(l).filter(|g| g.height() <= MAX_HOEHE).map_or(f64::MAX, |g| score(&g))
    })?;
    let mut out = with_greetings(&base).ok_or("Grüße passen nicht ins Raster")?;
    if out.height() > MAX_HOEHE {
        return Err("Raster wird zu hoch".into());
    }
    out.add_word(GRUSS_GRATIS, out.height());
    Ok(out)
}

/// Bestes Raster über alle Breiten und Lagen: wenig Zellen, möglichst quadratisch.
pub fn construct(phrases: &[String], widths: std::ops::RangeInclusive<usize>) -> Result<Layout, String> {
    construct_by(phrases, widths, Layout::quality)
}

/// Wie `construct`, aber mit eigener Bewertung (kleiner ist besser).
pub fn construct_by(
    phrases: &[String],
    widths: std::ops::RangeInclusive<usize>,
    score: impl Fn(&Layout) -> f64,
) -> Result<Layout, String> {
    let mut best: Option<Layout> = None;
    for shape in SHAPES {
        let segs = segments(shape);
        let need = joints(&segs, phrases)?;
        // nur Wörter setzen, die irgendein Satz braucht
        let mut used = vec![0u32; segs.len()];
        for &(a, b) in need.keys() {
            used[a.0] |= 1 << a.1;
            used[b.0] |= 1 << b.1;
        }
        let longest = segs.iter().flatten().map(|w| w.text.len()).max().unwrap_or(1);
        // je Breite ein Thread
        let layouts: Vec<Layout> = std::thread::scope(|scope| {
            let jobs: Vec<_> = widths
                .clone()
                .filter(|&w| w >= longest)
                .map(|width| {
                    let (segs, need, used) = (&segs, &need, &used);
                    scope.spawn(move || pack(segs, need, used, width))
                })
                .collect();
            jobs.into_iter().map(|j| j.join().expect("Packung")).collect()
        });
        for layout in layouts {
            if best.as_ref().is_none_or(|b| score(&layout) < score(b)) {
                best = Some(layout);
            }
        }
    }
    let best = best.ok_or("keine Breite passt")?;
    match phrases.iter().find(|p| best.find(p).is_none()) {
        Some(missing) => Err(format!("nicht ablesbar: {missing}")),
        None => Ok(best),
    }
}
