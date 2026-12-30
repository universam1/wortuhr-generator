use std::process::ExitCode;
use wortuhr::cad;
use wortuhr::construct::{construct, construct_extras};
use wortuhr::evaluate::evaluate;
use wortuhr::layout::Layout;
use wortuhr::render::{svg, Front, CELL};
use wortuhr::search::{search, Settings};
use wortuhr::simulator;
use wortuhr::study;
use wortuhr::vocab::{phrases, variants, Options, Stunden};

const HELP: &str = "wortuhr <Befehl>
  generate [-o DATEI] [--suche] [--breiten 9-22] [--sekunden 60] [--extras] [Wortschatz]
  eval DATEI [Wortschatz]
  show DATEI HH:MM [--alle] [Wortschatz]
  render DATEI -o SVG --zelle BxH [--platte 189] [--zeit HH:MM]
  cad DATEI -o MAKRO.FCMacro [--schnitt DATEI] [--schrift orbitron] [--zelle BxH] [--senkrecht] [--gitter 7 | --tiefe 22] [--led-abstand 16]
  simulator -o HTML
  corpus [Wortschatz]
  study [--sekunden 30]
Wortschatz: --stunden 12|24|beide  --ohne GRUPPE,...  --raster 5  --standard
Gruppen: digital relativ halb viertel viertelbezug viertelnach dreiviertel minuten punkt";

struct Args {
    positional: Vec<String>,
    options: Options,
    output: Option<String>,
    widths: (usize, usize),
    seconds: Option<f64>,
    use_search: bool,
    extras: bool,
    all: bool,
    cell: Option<(f64, f64)>,
    cut: Option<String>,
    vertical: bool,
    depth: f64,
    total: Option<f64>,
    led_distance: Option<f64>,
    font: String,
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
        extras: false,
        all: false,
        cell: None,
        cut: None,
        vertical: false,
        depth: 7.0,
        total: None,
        led_distance: None,
        font: "orbitron".into(),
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
            "--extras" => args.extras = true,
            "--alle" => args.all = true,
            "--platte" => args.plate = value()?.parse().map_err(|_| bad())?,
            "--zeit" => args.time = Some(value()?),
            "--zelle" => args.cell = Some(pair(&value()?).ok_or_else(bad)?),
            "--schrift" => args.font = value()?,
            "--schnitt" => args.cut = Some(value()?),
            "--senkrecht" => args.vertical = true,
            "--led-abstand" => args.led_distance = Some(value()?.parse().map_err(|_| bad())?),
            "--tiefe" => args.total = Some(value()?.parse().map_err(|_| bad())?),
            "--gitter" => args.depth = value()?.parse().map_err(|_| bad())?,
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

/// "3x2" -> (3, 2)
fn pair<T: std::str::FromStr>(text: &str) -> Option<(T, T)> {
    let (a, b) = text.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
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
            let layout = if args.extras {
                construct_extras(&texts, |l| l.width().max(l.height()) as f64 + l.cells() as f64 / 1000.0)?
            } else if args.use_search {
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
            let front = Front { cell: args.cell.unwrap_or(CELL), plate: args.plate };
            let picture = svg(&layout, &front, &lit)?;
            match &args.output {
                Some(path) => std::fs::write(path, picture).map_err(|e| format!("{path}: {e}"))?,
                None => out += &picture,
            }
        }
        "cad" => {
            let layout = Layout::load(positional(1)?)?;
            let cut = match &args.cut {
                Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?,
                None => cad::SCHNITT.into(),
            };
            let grid = (args.cell.is_some() || args.vertical || args.total.is_some() || args.led_distance.is_some()).then(|| cad::Grid {
                cell: args.cell.unwrap_or(CELL),
                vertical: args.vertical,
                depth: args.depth,
                total: args.total,
                led_distance: args.led_distance,
            });
            let script = cad::script(&layout, &cut, &args.font, grid)?;
            match &args.output {
                Some(path) => std::fs::write(path, script).map_err(|e| format!("{path}: {e}"))?,
                None => out += &script,
            }
        }
        "simulator" => {
            let page = simulator::page()?;
            match &args.output {
                Some(path) => {
                    std::fs::write(path, &page).map_err(|e| format!("{path}: {e}"))?;
                    // daneben die reine Uhr-Ansicht für den Bildschirmhintergrund
                    let dir = std::path::Path::new(path).with_file_name("uhr");
                    let clock = page.replacen("<body>", "<body class=\"uhr\">", 1);
                    std::fs::create_dir_all(&dir)
                        .and_then(|()| std::fs::write(dir.join("index.html"), clock))
                        .map_err(|e| format!("{}: {e}", dir.display()))?;
                }
                None => out += &page,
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
