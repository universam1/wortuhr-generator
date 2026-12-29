//! Süddeutscher Wortschatz für die Uhrzeit, minutengenau.
//!
//! Schreibweise eines Satzes: Leerzeichen trennt Wörter (dazwischen braucht es
//! in derselben Zeile eine dunkle Zelle), "+" trennt Teile eines Wortes, die
//! einzeln im Raster stehen dürfen ("drei+vier+tel", "vier+und+zwanzig").

const HOURS: [&str; 12] = [
    "zwölf", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn",
    "elf",
];

const UNITS: [&str; 20] = [
    "", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf",
    "zwölf", "drei+zehn", "vier+zehn", "fünf+zehn", "sech+zehn", "sieb+zehn", "acht+zehn",
    "neun+zehn",
];

const Q: &str = "vier+tel";

/// Zahlwort 1..=59, in legbare Teile gesplittet.
pub fn number(n: u32) -> String {
    assert!((1..=59).contains(&n), "Zahl außerhalb 1..=59: {n}");
    if n < 20 {
        return UNITS[n as usize].to_string();
    }
    let tens = ["zwanzig", "drei+ßig", "vier+zig", "fünf+zig"][(n / 10 - 2) as usize];
    match n % 10 {
        0 => tens.to_string(),
        1 => format!("ein+und+{tens}"),
        unit => format!("{}+und+{tens}", UNITS[unit as usize]),
    }
}

/// Zahlen vor "Uhr": "vier Uhr", "sechzehn Uhr" oder beides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stunden {
    Zwoelf,
    Vierundzwanzig,
    Beide,
}

/// Welche Sprechweisen die Uhr beherrschen soll. `Default`: 12 h, alles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub stunden: Stunden,
    /// "elf Uhr fünfzehn"
    pub digital: bool,
    /// "zehn nach elf", "zehn vor zwölf"
    pub relativ: bool,
    /// "fünf vor halb"
    pub halb_bezug: bool,
    /// "viertel zehn" für 9:15
    pub viertel: bool,
    /// "fünf vor viertel", "nach dreiviertel"
    pub viertel_bezug: bool,
    /// "viertel nach elf", "viertel vor zwölf"
    pub viertel_nach: bool,
    /// "dreiviertel vier"
    pub dreiviertel: bool,
    /// "fünf Minuten nach"
    pub minuten: bool,
    /// "punkt vier"
    pub punkt: bool,
    /// 5 = nur 5-Minuten-Schritte (dazu 4 Minutenpunkte)
    pub raster: u32,
    /// je Zeit nur die erste Form
    pub nur_standard: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            stunden: Stunden::Zwoelf,
            digital: true,
            relativ: true,
            halb_bezug: true,
            viertel: true,
            viertel_bezug: true,
            viertel_nach: true,
            dreiviertel: true,
            minuten: true,
            punkt: true,
            raster: 1,
            nur_standard: false,
        }
    }
}

impl Options {
    /// Gruppe per Name abschalten (Kommandozeile `--ohne`).
    pub fn without(&mut self, group: &str) -> Result<(), String> {
        let flag = match group {
            "digital" => &mut self.digital,
            "relativ" => &mut self.relativ,
            "halb" => &mut self.halb_bezug,
            "viertel" => &mut self.viertel,
            "viertelbezug" => &mut self.viertel_bezug,
            "viertelnach" => &mut self.viertel_nach,
            "dreiviertel" => &mut self.dreiviertel,
            "minuten" => &mut self.minuten,
            "punkt" => &mut self.punkt,
            _ => return Err(format!("unbekannte Gruppe: {group}")),
        };
        *flag = false;
        Ok(())
    }

    pub fn hours(&self) -> u32 {
        if self.stunden == Stunden::Zwoelf {
            12
        } else {
            24
        }
    }
}

fn digital_hours(hour: u32, mode: Stunden) -> Vec<String> {
    let twelve = HOURS[(hour % 12) as usize].to_string();
    let full = if hour == 0 { "null".to_string() } else { number(hour) };
    let mut words = match mode {
        Stunden::Zwoelf => vec![twelve],
        Stunden::Vierundzwanzig => vec![full],
        Stunden::Beide => vec![twelve, full],
    };
    words.dedup();
    words.into_iter().map(|w| if w == "eins" { "ein".to_string() } else { w }).collect()
}

/// Alle gültigen Sprechweisen; die erste ist die süddeutsche Standardform.
/// Leer, wenn die Zeit mit diesen Optionen nicht sagbar ist.
pub fn variants(hour: u32, minute: u32, opt: &Options) -> Vec<String> {
    let h = HOURS[(hour % 12) as usize];
    let n = HOURS[((hour + 1) % 12) as usize];
    let uhr: Vec<String> =
        digital_hours(hour, opt.stunden).into_iter().map(|w| format!("{w} uhr")).collect();

    // "fünf nach drei" und "fünf Minuten nach drei"
    let rel = |out: &mut Vec<String>, diff: u32, direction: &str, target: &str| {
        out.push(format!("{} {direction} {target}", number(diff)));
        if opt.minuten {
            let unit = if diff == 1 {
                "eine minute".to_string()
            } else {
                format!("{} minuten", number(diff))
            };
            out.push(format!("{unit} {direction} {target}"));
        }
    };
    // bis zu 10 Minuten vor oder nach viertel, halb, dreiviertel
    let around = |out: &mut Vec<String>, anchor: u32, target: &str| {
        let diff = minute.abs_diff(anchor);
        if (1..=10).contains(&diff) {
            rel(out, diff, if minute > anchor { "nach" } else { "vor" }, target);
        }
    };

    let mut out = Vec::new();
    // Viertelformen zuerst, sie sind im Süden die Standardform
    if minute == 15 {
        if opt.viertel {
            out.push(format!("{Q} {n}"));
        }
        if opt.viertel_nach || !opt.viertel {
            out.push(format!("{Q} nach {h}"));
        }
    }
    if minute == 30 {
        out.push(format!("halb {n}"));
    }
    if minute == 45 {
        if opt.dreiviertel {
            out.push(format!("drei+{Q} {n}"));
        }
        if opt.viertel_nach || !opt.dreiviertel {
            out.push(format!("{Q} vor {n}"));
        }
    }
    if minute == 0 {
        if opt.digital || !opt.punkt {
            out.extend(uhr.iter().cloned());
        }
        if opt.punkt {
            out.push(format!("punkt {h}"));
        }
    } else {
        // Die Reihenfolge zählt: die erste Form ist der Standard
        if opt.halb_bezug {
            around(&mut out, 30, &format!("halb {n}"));
        }
        if opt.relativ && minute < 30 {
            rel(&mut out, minute, "nach", h);
        }
        if opt.relativ && minute > 30 {
            rel(&mut out, 60 - minute, "vor", n);
        }
        if opt.viertel_bezug {
            if opt.viertel {
                around(&mut out, 15, &format!("{Q} {n}"));
            }
            if opt.dreiviertel {
                around(&mut out, 45, &format!("drei+{Q} {n}"));
            }
        }
        if opt.digital {
            out.extend(uhr.iter().map(|u| format!("{u} {}", number(minute))));
        }
    }
    if opt.nur_standard {
        out.truncate(1);
    }
    out.into_iter().map(|p| format!("es ist {p}")).collect()
}

/// Wählbare Satzanfänge; der erste ist der in `variants` verwendete.
/// "es is+ch" nutzt das IS von IST und braucht nur zwei Buchstaben mehr.
pub const ANFAENGE: [&str; 5] =
    ["es ist", "es isch", "s isch", "jetzt isch", "wir haben jetzt"];

/// Wörter, die unabhängig von der Zeit leuchten.
pub const GRUESSE: [&str; 3] = ["feierabend", "mahlzeit", "servus"];

/// Leuchtet nur mit, wenn es ohne zusätzliche Zeile passt.
pub const GRUSS_GRATIS: &str = "prost";

/// Die Sätze dazu je Anfang und erstem Folgewort ein Beispiel, damit die
/// Konstruktion Platz für alle Anfänge vorsieht.
pub fn with_prefixes(phrases: &[String], prefixes: &[&str]) -> Vec<String> {
    let mut all = phrases.to_vec();
    let mut seen = std::collections::HashSet::new();
    for rest in phrases.iter().filter_map(|p| p.strip_prefix("es ist ")) {
        if seen.insert(rest.split([' ', '+']).next()) {
            all.extend(prefixes.iter().map(|a| format!("{a} {rest}")));
        }
    }
    all
}

/// Alle Sätze für diese Optionen; Fehler, wenn eine Zeit nicht sagbar ist.
pub fn phrases(opt: &Options) -> Result<Vec<String>, String> {
    let mut all = Vec::new();
    for hour in 0..opt.hours() {
        for minute in (0..60).step_by(opt.raster.max(1) as usize) {
            let found = variants(hour, minute, opt);
            if found.is_empty() {
                return Err(format!("{hour:02}:{minute:02} ist mit diesen Optionen nicht sagbar"));
            }
            all.extend(found);
        }
    }
    Ok(all)
}
