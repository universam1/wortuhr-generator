use std::process::ExitCode;
use wortuhr::construct::construct;
use wortuhr::evaluate::evaluate;
use wortuhr::layout::Layout;
use wortuhr::render::{svg, Front};
use wortuhr::search::{search, Settings};
use wortuhr::study;
use wortuhr::vocab::{phrases, variants, Options, Stunden};

const HELP: &str = "wortuhr <Befehl>
  generate [-o DATEI] [--suche] [--breiten 9-22] [--sekunden 60] [Wortschatz]
  eval DATEI [Wortschatz]
  show DATEI HH:MM [--alle] [Wortschatz]
  render DATEI -o SVG --zelle BxH [--platte 189] [--zeit HH:MM]
  corpus [Wortschatz]
  study [--sekunden 30]
Wortschatz: --stunden 12|24|beide  --ohne GRUPPE,...  --raster 5  --standard
Gruppen: digital relativ halb viertelbezug viertelnach dreiviertel minuten punkt";

struct Args {
    positional: Vec<String>,
    options: Options,
    output: Option<String>,
    widths: (usize, usize),
    seconds: Option<f64>,
    use_search: bool,
    all: bool,
    cell: (f64, f64),
    plate: f64,
    time: Option<String>,
}

fn parse() -> Result<Args, String> {
    let mut args = Args {
        positional: vec![],
        options: Options::default(),
        output: None,
        widths: (9, 22),
        seconds: None,
        use_search: false,
        all: false,
        cell: (10.4, 16.0),
        plate: 189.0,
        time: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or(format!("{arg}: Wert fehlt"));
        let bad = || format!("{arg}: ungültiger Wert");
        match arg.as_str() {
            "-o" => args.output = Some(value()?),
            "--suche" => args.use_search = true,
            "--alle" => args.all = true,
            "--platte" => args.plate = value()?.parse().map_err(|_| bad())?,
            "--zeit" => args.time = Some(value()?),
            "--zelle" => {
                let v = value()?;
                let (w, h) = v.split_once('x').ok_or_else(bad)?;
                args.cell = (w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?);
            }
            "--standard" => args.options.nur_standard = true,
            "--sekunden" => args.seconds = Some(value()?.parse().map_err(|_| bad())?),
            "--raster" => args.options.raster = value()?.parse().map_err(|_| bad())?,
            "--breiten" => {
                let v = value()?;
                let (low, high) = v.split_once('-').unwrap_or((&v, &v));
                args.widths = (low.parse().map_err(|_| bad())?, high.parse().map_err(|_| bad())?);
            }
            "--stunden" => {
                args.options.stunden = match value()?.as_str() {
                    "12" => Stunden::Zwoelf,
                    "24" => Stunden::Vierundzwanzig,
                    "beide" => Stunden::Beide,
                    _ => return Err(bad()),
                }
            }
            "--ohne" => {
                for group in value()?.split(',') {
                    args.options.without(group)?;
                }
            }
            _ if arg.starts_with('-') => return Err(format!("unbekannte Option {arg}\n{HELP}")),
            _ => args.positional.push(arg),
        }
    }
    Ok(args)
}

fn clock(time: &str) -> Result<(u32, u32), String> {
    time.split_once(':')
        .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)))
        .filter(|&(h, m)| h < 24 && m < 60)
        .ok_or(format!("ungültige Uhrzeit: {time}"))
}

fn run() -> Result<bool, String> {
    let args = parse()?;
    let mut out = String::new();
    let mut ok = true;
    let positional = |i: usize| args.positional.get(i).map(String::as_str).ok_or(HELP);
    match positional(0)? {
        "generate" => {
            let texts = phrases(&args.options)?;
            let layout = if args.use_search {
                let settings = Settings { seconds: args.seconds.unwrap_or(60.0), ..Settings::default() };
                search(&texts, args.widths, settings)?
            } else {
                construct(&texts, args.widths.0..=args.widths.1)?
            };
            if let Some(path) = &args.output {
                std::fs::write(path, layout.text()).map_err(|e| format!("{path}: {e}"))?;
            } else {
                out += &layout.text();
            }
            let report = evaluate(&layout, &args.options)?;
            eprintln!("{report}");
            ok = report.passed();
        }
        "eval" => {
            let report = evaluate(&Layout::load(positional(1)?)?, &args.options)?;
            out += &format!("{report}\n");
            ok = report.passed();
        }
        "show" => {
            let layout = Layout::load(positional(1)?)?;
            let time = positional(2)?;
            let (hour, minute) = clock(time)?;
            let found = variants(hour, minute, &args.options);
            for phrase in found.iter().take(if args.all { found.len() } else { 1 }) {
                let shown = layout.find(phrase).map_or("(nicht ablesbar)".into(), |h| layout.render(&h));
                out += &format!("{}\n{shown}\n\n", phrase.replace('+', ""));
            }
        }
        "render" => {
            let layout = Layout::load(positional(1)?)?;
            let lit = match &args.time {
                Some(time) => {
                    let (hour, minute) = clock(time)?;
                    let phrase = variants(hour, minute, &args.options).into_iter().next();
                    let phrase = phrase.ok_or("Zeit ist nicht sagbar")?;
                    layout.find(&phrase).ok_or(format!("nicht ablesbar: {phrase}"))?
                }
                None => vec![],
            };
            let front = Front { cell: args.cell, plate: args.plate };
            let picture = svg(&layout, &front, &lit)?;
            match &args.output {
                Some(path) => std::fs::write(path, picture).map_err(|e| format!("{path}: {e}"))?,
                None => out += &picture,
            }
        }
        "corpus" => out += &(phrases(&args.options)?.join("\n") + "\n"),
        "study" => out += &study::report(args.seconds.unwrap_or(30.0))?,
        _ => return Err(HELP.into()),
    }
    // eine abgebrochene Pipe (z. B. `| head`) ist kein Fehler
    let _ = std::io::Write::write_all(&mut std::io::stdout(), out.as_bytes());
    Ok(ok)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
