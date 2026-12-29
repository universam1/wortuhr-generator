//! Variantenstudie: Welche Sprechweise kostet wie viele Buchstaben?

use crate::construct::construct;
use crate::layout::{Layout, GAP};
use crate::search::{search, Settings};
use crate::vocab::{phrases, Options, Stunden};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct Outcome {
    sentences: usize,
    layout: Layout,
    method: &'static str,
    /// Zellen der reinen Konstruktion (ohne Suche)
    constructed: usize,
}

const GROUPS: [(&str, &str); 9] = [
    ("digital („elf Uhr fünfzehn“)", "digital"),
    ("vor/nach Stunde („zehn nach elf“)", "relativ"),
    ("vor/nach halb", "halb"),
    ("„viertel zehn“", "viertel"),
    ("vor/nach viertel und dreiviertel", "viertelbezug"),
    ("„viertel nach/vor“ Stunde", "viertelnach"),
    ("„dreiviertel“", "dreiviertel"),
    ("das Wort „Minuten“", "minuten"),
    ("„punkt“", "punkt"),
];

fn without(mut opt: Options, groups: &[&str]) -> Options {
    for group in groups {
        opt.without(group).expect("bekannte Gruppe");
    }
    opt
}

type Table = (String, Vec<(String, Options)>, Option<Options>);

fn tables() -> Vec<Table> {
    let all12 = Options::default();
    let all24 = Options { stunden: Stunden::Beide, ..all12 };
    let standard = Options { nur_standard: true, ..all12 };
    let digital_only = ["relativ", "halb", "viertel", "viertelbezug", "viertelnach", "dreiviertel", "punkt", "minuten"];
    let mut out: Vec<Table> = vec![(
        "12 und 24 Stunden".into(),
        vec![
            ("12 h, alle Varianten".into(), all12),
            ("24 h, Zahlen vor „Uhr“ nur 0–23".into(), Options { stunden: Stunden::Vierundzwanzig, ..all12 }),
            ("24 h, beide Zählweisen".into(), all24),
            ("12 h, nur Standardform".into(), standard),
            (
                "24 h, nur digital („sechzehn Uhr fünf“)".into(),
                without(Options { stunden: Stunden::Vierundzwanzig, nur_standard: true, ..all12 }, &digital_only),
            ),
        ],
        None,
    )];
    for (hours, base) in [("12 h", all12), ("24 h", all24)] {
        let mut rows = vec![(format!("alles ({hours})"), base)];
        rows.extend(GROUPS.iter().map(|(label, key)| (format!("ohne {label}"), without(base, &[key]))));
        out.push((format!("{hours}: eine Gruppe weglassen"), rows, Some(base)));
    }
    let a = ["minuten", "viertelbezug"];
    let b = ["minuten", "viertelbezug", "punkt"];
    let c = ["minuten", "viertelbezug", "punkt", "digital"];
    let d = ["relativ", "halb", "viertelbezug", "minuten", "punkt"];
    for (hours, base) in [("12 h", all12), ("24 h", all24)] {
        out.push((
            format!("{hours}: Pakete"),
            vec![
                (format!("alles ({hours})"), base),
                ("A: ohne „Minuten“ und vor/nach viertel".into(), without(base, &a)),
                ("B: wie A, ohne „punkt“".into(), without(base, &b)),
                ("C: wie B, ohne digital (nur Umgangssprache)".into(), without(base, &c)),
                ("D: nur digital + viertel/halb".into(), without(base, &d)),
            ],
            Some(base),
        ));
    }
    out.push((
        "5-Minuten-Schritte (+ 4 Minutenpunkte)".into(),
        vec![
            ("12 h, alles".into(), Options { raster: 5, ..all12 }),
            ("12 h, Paket C".into(), without(Options { raster: 5, ..all12 }, &c)),
            ("12 h, nur Standardform".into(), Options { raster: 5, ..standard }),
            ("24 h, alles".into(), Options { raster: 5, ..all24 }),
        ],
        None,
    ));
    out
}

fn measure(opt: &Options, settings: Settings) -> Result<Outcome, String> {
    let texts = phrases(opt)?;
    let built = construct(&texts, 9..=22)?;
    let constructed = built.cells();
    let found = search(&texts, (9, 20), settings).ok();
    let (layout, method) = match found {
        Some(found) if found.cells() < built.cells() => (found, "Suche"),
        _ => (built, "Konstruktion"),
    };
    if let Some(missing) = texts.iter().find(|t| layout.find(t).is_none()) {
        return Err(format!("nicht ablesbar: {missing}"));
    }
    Ok(Outcome { sentences: texts.len(), layout, method, constructed })
}

fn describe(opt: &Options) -> String {
    let base = Options::default();
    let mut parts = vec![match opt.stunden {
        Stunden::Zwoelf => "12 h",
        Stunden::Vierundzwanzig => "24 h (0–23)",
        Stunden::Beide => "24 h (beide)",
    }
    .to_string()];
    let flags = [
        (opt.digital, base.digital, "digital"),
        (opt.relativ, base.relativ, "relativ"),
        (opt.halb_bezug, base.halb_bezug, "halb"),
        (opt.viertel, base.viertel, "viertel"),
        (opt.viertel_bezug, base.viertel_bezug, "viertelbezug"),
        (opt.viertel_nach, base.viertel_nach, "viertelnach"),
        (opt.dreiviertel, base.dreiviertel, "dreiviertel"),
        (opt.minuten, base.minuten, "minuten"),
        (opt.punkt, base.punkt, "punkt"),
    ];
    parts.extend(flags.iter().filter(|f| f.0 != f.1).map(|f| format!("ohne {}", f.2)));
    if opt.raster != 1 {
        parts.push(format!("{}-Minuten-Schritte", opt.raster));
    }
    if opt.nur_standard {
        parts.push("nur Standardform".into());
    }
    parts.join(", ")
}

/// Alle Szenarien rechnen (parallel, je Suche ein Thread) und als Markdown ausgeben.
pub fn report(seconds: f64) -> Result<String, String> {
    let tables = tables();
    let mut unique: Vec<Options> = Vec::new();
    for (_, rows, _) in &tables {
        for (_, opt) in rows {
            if !unique.contains(opt) {
                unique.push(*opt);
            }
        }
    }
    let threads = Settings::default().threads;
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Result<Outcome, String>>>> = Mutex::new(unique.iter().map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(opt) = unique.get(i) else { break };
                let result = measure(opt, Settings { seconds, threads: 1, ..Settings::default() });
                eprintln!("{}/{} {}", i + 1, unique.len(), describe(opt));
                done.lock().expect("Sperre")[i] = Some(result);
            });
        }
    });
    let results: Vec<Outcome> = done
        .into_inner()
        .expect("Sperre")
        .into_iter()
        .map(|r| r.expect("jedes Szenario wurde gerechnet"))
        .collect::<Result<_, _>>()?;
    let result = |opt: &Options| &results[unique.iter().position(|o| o == opt).expect("Szenario")];

    let mut md = String::from(
        "# Variantenstudie\n\nJede Minute bleibt anzeigbar, außer bei „5-Minuten-Schritte“ (dann 4 Minutenpunkte).\n\
         „Buchstaben“ ist die Fläche des Rasters, „belegt“ zählt nur die Wortbuchstaben darin.\n\
         Es sind die besten gefundenen Raster, kein bewiesenes Minimum.\n",
    );
    for (title, rows, base) in &tables {
        let _ = write!(md, "\n## {title}\n\n| Szenario | Sätze | Raster | Buchstaben | belegt | Unterschied | Verfahren |\n|---|---:|---|---:|---:|---:|---|\n");
        for (label, opt) in rows {
            let r = result(opt);
            let filled = r.layout.rows.iter().flatten().filter(|&&c| c != GAP).count();
            let diff = base.map_or(String::new(), |b| {
                format!("{:+}", r.layout.cells() as i64 - result(&b).layout.cells() as i64)
            });
            let _ = writeln!(
                md,
                "| {label} | {} | {} × {} | {} | {filled} | {diff} | {} |",
                r.sentences,
                r.layout.width(),
                r.layout.height(),
                r.layout.cells(),
                r.method
            );
        }
    }
    md.push_str("\n## Raster zu den Szenarien\n");
    for (opt, r) in unique.iter().zip(&results) {
        let _ = write!(
            md,
            "\n{} → {} × {} (Konstruktion allein: {} Zellen)\n\n```\n{}```\n",
            describe(opt),
            r.layout.width(),
            r.layout.height(),
            r.constructed,
            r.layout.text()
        );
    }
    Ok(md)
}
