//! Strahlsuche (Beam Search) nach dem kleinsten Wortuhr-Raster.
//!
//! Liest eine Phrase je Zeile von stdin (Leerzeichen trennt Wörter, "+" trennt
//! Teile eines Wortes) und schreibt die Rasterzeilen nach stdout.
//!
//! Das Raster wird in Leserichtung Wortteil für Wortteil aufgebaut. Jeder
//! Zustand merkt sich je Phrase, wie weit sie schon ablesbar ist. Weil das
//! jeweils früheste Vorkommen immer optimal ist, genügt dafür (Anzahl Teile,
//! frühester Startplatz). Mehrere Threads probieren Breiten aus und bauen
//! danach die besten Lösungen ab einer zufälligen Zeile neu.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, Write};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const GAP: u8 = 0;
const NONE: u8 = u8::MAX;
const MAX_TOKENS: usize = 64;
const MAX_WIDTH: usize = 40;

struct Problem {
    alphabet: Vec<char>,
    tokens: Vec<Vec<u8>>,
    /// Phrasen als (Teil, klebt am vorigen)
    phrases: Vec<Vec<(u8, u8)>>,
    /// rem[p][i][t]: wie oft Teil t in Phrase p ab Position i noch vorkommt
    rem: Vec<Vec<[u8; MAX_TOKENS]>>,
    total: usize,
}

impl Problem {
    fn parse(lines: &[String]) -> Result<Problem, String> {
        let split: BTreeSet<Vec<(String, u8)>> = lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|line| {
                line.split_whitespace()
                    .flat_map(|word| {
                        word.split('+').enumerate().map(|(i, part)| {
                            let upper = part.replace('ß', "ẞ").to_uppercase();
                            (upper, u8::from(i > 0))
                        })
                    })
                    .collect()
            })
            .collect();
        if split.is_empty() {
            return Err("keine Phrasen".into());
        }
        let words: BTreeSet<&str> = split.iter().flatten().map(|(t, _)| t.as_str()).collect();
        if words.len() > MAX_TOKENS {
            return Err(format!("mehr als {MAX_TOKENS} verschiedene Wortteile"));
        }
        let mut alphabet = vec!['.'];
        let tokens: Vec<Vec<u8>> = words
            .iter()
            .map(|w| {
                w.chars()
                    .map(|c| {
                        let at = alphabet.iter().position(|&a| a == c);
                        at.unwrap_or_else(|| {
                            alphabet.push(c);
                            alphabet.len() - 1
                        }) as u8
                    })
                    .collect()
            })
            .collect();
        let ids: BTreeMap<&str, u8> = words.iter().zip(0..).map(|(w, i)| (*w, i)).collect();
        let phrases: Vec<Vec<(u8, u8)>> = split
            .iter()
            .map(|p| p.iter().map(|(t, g)| (ids[t.as_str()], *g)).collect())
            .collect();
        let rem = phrases
            .iter()
            .map(|p| {
                let mut table = vec![[0u8; MAX_TOKENS]; p.len() + 1];
                for i in (0..p.len()).rev() {
                    table[i] = table[i + 1];
                    table[i][p[i].0 as usize] += 1;
                }
                table
            })
            .collect();
        let total = phrases.iter().map(Vec::len).sum();
        Ok(Problem { alphabet, tokens, phrases, rem, total })
    }

    fn longest_token(&self) -> usize {
        self.tokens.iter().map(Vec::len).max().unwrap_or(0)
    }
}

#[derive(Clone)]
struct State {
    rows: Vec<Vec<u8>>,
    /// je Phrase: Anzahl schon ablesbarer Teile
    idx: Vec<u8>,
    /// je Phrase: Spalte hinter dem letzten Treffer in der letzten Zeile, sonst NONE
    col: Vec<u8>,
}

/// Phrasen weiterschalten, nachdem die letzte Zeile auf `row` gewachsen ist.
/// Gibt die Zahl der neu abgelesenen Teile zurück.
fn advance(pb: &Problem, idx: &mut [u8], col: &mut [u8], row: &[u8], old_len: usize) -> usize {
    // first[t][need]: erstes neues Vorkommen von t ab Spalte need
    let mut first = [[NONE; MAX_WIDTH + 2]; MAX_TOKENS];
    for (t, token) in pb.tokens.iter().enumerate() {
        let n = token.len();
        if n > row.len() {
            continue;
        }
        // nur Vorkommen, die in den neu angehängten Buchstaben enden
        let from = (old_len + 1).saturating_sub(n);
        let mut next = NONE;
        for at in (0..=row.len() - n).rev() {
            if at >= from && row[at..at + n] == token[..] {
                next = at as u8;
            }
            first[t][at] = next;
        }
    }
    let mut advanced = 0;
    for (p, phrase) in pb.phrases.iter().enumerate() {
        while let Some(&(t, glued)) = phrase.get(idx[p] as usize) {
            let need = if col[p] == NONE { 0 } else { col[p] + 1 - glued };
            let at = first[t as usize][need as usize];
            if at == NONE {
                break;
            }
            col[p] = at + pb.tokens[t as usize].len() as u8;
            idx[p] += 1;
            advanced += 1;
        }
    }
    advanced
}

/// Mögliche neue Inhalte: (neue Zeile?, Text der letzten Zeile, alte Länge)
fn moves(token: &[u8], row: &[u8], width: usize, out: &mut Vec<(bool, Vec<u8>, usize)>) {
    out.clear();
    let n = row.len();
    for k in (0..=n.min(token.len() - 1)).rev() {
        if row[n - k..] == token[..k] && n + token.len() - k <= width {
            out.push((false, [row, &token[k..]].concat(), n));
        }
    }
    if n > 0 && n + 1 + token.len() <= width {
        out.push((false, [row, &[GAP], token].concat(), n));
    }
    if n > 0 {
        out.push((true, token.to_vec(), 0));
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // SplitMix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

struct Job {
    width: usize,
    beam: usize,
    seed: u64,
    missing_weight: f64,
    open_weight: f64,
    prefix: Vec<Vec<u8>>,
    /// nur Lösungen mit weniger Zellen sind interessant
    limit: usize,
}

fn solve(pb: &Problem, job: &Job, deadline: Instant) -> Option<Vec<Vec<u8>>> {
    let width = job.width;
    let n = pb.phrases.len();
    let mut rng = Rng(job.seed);
    let mut start = State { rows: vec![], idx: vec![0; n], col: vec![NONE; n] };
    for line in &job.prefix {
        start.col.fill(NONE);
        advance(pb, &mut start.idx, &mut start.col, line, 0);
        start.rows.push(line.clone());
    }
    if start.rows.is_empty() {
        start.rows.push(vec![]);
    }
    let done = |idx: &[u8]| idx.iter().zip(&pb.phrases).all(|(&i, p)| i as usize == p.len());
    if done(&start.idx) {
        return Some(start.rows);
    }
    let mut states = vec![start];
    let mut best: Option<Vec<Vec<u8>>> = None;
    let mut limit = job.limit;
    let mut options = Vec::new();
    let mut idx = vec![0u8; n];
    let mut col = vec![0u8; n];

    // Kandidaten erst bewerten und nur die besten als Zustand anlegen
    struct Child {
        score: f64,
        parent: usize,
        newline: bool,
        text: Vec<u8>,
        old_len: usize,
    }

    while !states.is_empty() {
        if Instant::now() > deadline && best.is_some() {
            break;
        }
        let mut children: Vec<Child> = Vec::new();
        let mut seen = HashSet::new();
        for (parent, state) in states.iter().enumerate() {
            let mut wanted = [false; MAX_TOKENS];
            for (p, phrase) in pb.phrases.iter().enumerate() {
                if let Some(&(t, _)) = phrase.get(state.idx[p] as usize) {
                    wanted[t as usize] = true;
                }
            }
            let last = state.rows.last().expect("mindestens eine Zeile");
            for (t, token) in pb.tokens.iter().enumerate() {
                if !wanted[t] {
                    continue;
                }
                moves(token, last, width, &mut options);
                for (newline, text, old_len) in options.drain(..) {
                    let height = state.rows.len() + usize::from(newline);
                    let cells = (height - 1) * width + text.len();
                    if cells >= limit {
                        continue;
                    }
                    idx.copy_from_slice(&state.idx);
                    if newline {
                        col.fill(NONE);
                    } else {
                        col.copy_from_slice(&state.col);
                    }
                    if advance(pb, &mut idx, &mut col, &text, old_len) == 0 {
                        continue;
                    }
                    if done(&idx) {
                        let mut rows = state.rows.clone();
                        if !newline {
                            rows.pop();
                        }
                        rows.push(text);
                        limit = cells;
                        best = Some(rows);
                        continue;
                    }
                    let mut hasher = DefaultHasher::new();
                    (&idx, &col, text.len(), height).hash(&mut hasher);
                    if !seen.insert(hasher.finish()) {
                        continue;
                    }
                    let mut counts = [0u8; MAX_TOKENS];
                    let mut read = 0usize;
                    for (p, table) in pb.rem.iter().enumerate() {
                        read += idx[p] as usize;
                        for (c, &r) in counts.iter_mut().zip(&table[idx[p] as usize]) {
                            *c = (*c).max(r);
                        }
                    }
                    let missing: usize = counts
                        .iter()
                        .zip(&pb.tokens)
                        .map(|(&c, t)| c as usize * t.len())
                        .sum();
                    let open = (pb.total - read) as f64 / pb.total as f64;
                    let score = cells as f64
                        + job.missing_weight * missing as f64
                        + job.open_weight * open
                        + rng.unit() * 0.5;
                    children.push(Child { score, parent, newline, text, old_len });
                }
            }
        }
        if children.len() > job.beam {
            children.select_nth_unstable_by(job.beam, |a, b| a.score.total_cmp(&b.score));
            children.truncate(job.beam);
        }
        states = children
            .into_iter()
            .map(|c| {
                let mut next = states[c.parent].clone();
                if c.newline {
                    next.col.fill(NONE);
                    next.rows.push(Vec::new());
                }
                advance(pb, &mut next.idx, &mut next.col, &c.text, c.old_len);
                *next.rows.last_mut().expect("Zeile") = c.text;
                next
            })
            .collect();
    }
    best
}

/// Kleiner ist besser: Zellen plus Strafe für Abweichung vom Quadrat.
fn quality(width: usize, height: usize, aspect_weight: f64) -> f64 {
    let ratio = width.max(height) as f64 / width.min(height) as f64;
    (width * height) as f64 + aspect_weight * (ratio - 1.0)
}

struct Shared {
    queue: Vec<usize>,
    best: BTreeMap<usize, (f64, Vec<Vec<u8>>)>,
    best_quality: f64,
    rng: Rng,
    runs: usize,
}

struct Args {
    widths: (usize, usize),
    seconds: f64,
    beam: usize,
    seed: u64,
    threads: usize,
    aspect: f64,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        widths: (12, 18),
        seconds: 60.0,
        beam: 400,
        seed: 0,
        threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
        aspect: 25.0,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag}: Wert fehlt"))?;
        let bad = |_| format!("{flag}: ungültiger Wert {value}");
        let num = |s: &str| s.parse::<usize>().map_err(|e| bad(e.to_string()));
        match flag.as_str() {
            "--widths" => {
                let (low, high) = value.split_once('-').unwrap_or((&value, &value));
                args.widths = (num(low)?, num(high)?);
            }
            "--seconds" => args.seconds = value.parse().map_err(|_| bad(String::new()))?,
            "--beam" => args.beam = num(&value)?.max(1),
            "--seed" => args.seed = num(&value)? as u64,
            "--threads" => args.threads = num(&value)?.max(1),
            "--aspect" => args.aspect = value.parse().map_err(|_| bad(String::new()))?,
            _ => return Err(format!("unbekannte Option {flag}")),
        }
    }
    Ok(args)
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let lines: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    let pb = Problem::parse(&lines)?;
    let low = args.widths.0.max(pb.longest_token());
    let high = args.widths.1.min(MAX_WIDTH);
    if low > high {
        return Err("Breiten passen nicht zum Wortschatz".into());
    }
    let started = Instant::now();
    let deadline = started + Duration::from_secs_f64(args.seconds);
    let shared = Mutex::new(Shared {
        queue: (low..=high).rev().collect(),
        best: BTreeMap::new(),
        best_quality: f64::INFINITY,
        rng: Rng(args.seed),
        runs: 0,
    });

    std::thread::scope(|scope| {
        for _ in 0..args.threads {
            scope.spawn(|| loop {
                let job = {
                    let mut s = shared.lock().expect("Sperre");
                    if let Some(width) = s.queue.pop() {
                        Job {
                            width,
                            beam: args.beam,
                            seed: args.seed,
                            missing_weight: 0.8,
                            open_weight: 60.0,
                            prefix: vec![],
                            limit: usize::MAX,
                        }
                    } else if Instant::now() > deadline || s.best.is_empty() {
                        break;
                    } else {
                        // eine der vier besten Breiten ab zufälliger Zeile neu bauen
                        let mut ranked: Vec<_> =
                            s.best.iter().map(|(&w, (q, _))| (*q, w)).collect();
                        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
                        let pick = s.rng.below(ranked.len().min(4));
                        let width = ranked[pick].1;
                        let height = s.best[&width].1.len();
                        let keep = s.rng.below(height.saturating_sub(3).max(1));
                        let prefix = s.best[&width].1[..keep].to_vec();
                        let beam = args.beam << s.rng.below(4);
                        // nichts suchen, was nicht besser als das Beste wäre
                        let limit = (s.best_quality.ceil() as usize)
                            .min(width * (height.saturating_sub(1)) + 1)
                            .max(width);
                        Job {
                            width,
                            beam,
                            seed: s.rng.next(),
                            missing_weight: 0.5 + 0.9 * s.rng.unit(),
                            open_weight: 10.0 + 290.0 * s.rng.unit(),
                            prefix,
                            limit,
                        }
                    }
                };
                let found = solve(&pb, &job, deadline);
                let mut s = shared.lock().expect("Sperre");
                s.runs += 1;
                if let Some(rows) = found {
                    let q = quality(job.width, rows.len(), args.aspect);
                    if s.best.get(&job.width).is_none_or(|(old, _)| q < *old) {
                        if q < s.best_quality {
                            s.best_quality = q;
                            eprintln!(
                                "{:6.1}s  {} x {} = {} Zellen",
                                started.elapsed().as_secs_f64(),
                                job.width,
                                rows.len(),
                                job.width * rows.len()
                            );
                        }
                        s.best.insert(job.width, (q, rows));
                    }
                }
            });
        }
    });

    let s = shared.into_inner().expect("Sperre");
    let (width, (_, rows)) = s
        .best
        .iter()
        .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        .ok_or("keine Lösung gefunden")?;
    eprintln!("{} Läufe", s.runs);
    let out = std::io::stdout();
    let mut out = out.lock();
    for row in rows {
        let mut line: String = row.iter().map(|&c| pb.alphabet[c as usize]).collect();
        line.extend(std::iter::repeat_n('.', width - row.len()));
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("Fehler: {message}");
        std::process::exit(2);
    }
}
