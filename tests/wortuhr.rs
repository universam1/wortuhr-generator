use wortuhr::construct::construct;
use wortuhr::evaluate::{check_case, evaluate, parse_gold, GOLD};
use wortuhr::layout::Layout;
use wortuhr::search::{search, Settings};
use wortuhr::vocab::{number, phrases, variants, Options, Stunden};

fn load(name: &str) -> Layout {
    Layout::load(format!("{}/output/{name}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn beispiele_im_vollen_raster() {
    let layout = load("voll");
    for (hour, minute, sentence) in parse_gold(GOLD).unwrap() {
        assert_eq!(check_case(&layout, hour, minute, &sentence), Ok(()), "{sentence}");
    }
}

#[test]
fn volles_raster_zeigt_jede_sprechweise() {
    let report = evaluate(&load("voll"), &Options::default()).unwrap();
    assert_eq!(report.variants_shown, report.variants_total);
    assert!(report.passed());
}

#[test]
fn kompaktes_raster_zeigt_jede_minute() {
    let opt = Options { nur_standard: true, ..Options::default() };
    assert!(evaluate(&load("kompakt"), &opt).unwrap().passed());
}

#[test]
fn konstruktion_ist_deterministisch_und_passt_zur_datei() {
    let texts = phrases(&Options::default()).unwrap();
    assert_eq!(construct(&texts, 9..=22).unwrap(), load("voll"));
}

#[test]
fn konstruktion_kann_24_stunden_und_reduzierte_wortschaetze() {
    let mut reduced = Options::default();
    for group in ["digital", "minuten", "punkt"] {
        reduced.without(group).unwrap();
    }
    let all24 = Options { stunden: Stunden::Beide, ..Options::default() };
    for opt in [all24, reduced] {
        let texts = phrases(&opt).unwrap();
        let layout = construct(&texts, 9..=22).unwrap();
        assert!(texts.iter().all(|t| layout.find(t).is_some()));
    }
}

#[test]
fn zahlwoerter() {
    assert_eq!(number(1), "eins");
    assert_eq!(number(16), "sech+zehn");
    assert_eq!(number(21), "ein+und+zwanzig");
    assert_eq!(number(30), "drei+ßig");
}

#[test]
fn leserichtung_und_wortabstand() {
    let find = |rows: &str, phrase: &str| Layout::parse(rows).unwrap().find(phrase).is_some();
    assert!(!find("ZEHNVOR", "vor zehn"));
    assert!(!find("ZEHNVOR", "zehn vor")); // Wortlücke fehlt
    assert!(find("ZEHN.VOR", "zehn vor"));
    assert!(find("ZEHN VOR.", "zehn vor"));
    assert!(find("DREIZEHN", "drei+zehn")); // Wortteile dürfen kleben
    assert!(find("DREIXZEHN", "drei+zehn")); // oder getrennt sein
}

#[test]
fn unsagbare_zeit_ist_ein_fehler() {
    let mut opt = Options::default();
    opt.without("digital").unwrap();
    opt.without("relativ").unwrap();
    assert!(variants(1, 7, &Options { halb_bezug: false, viertel_bezug: false, ..opt }).is_empty());
    assert!(phrases(&Options { halb_bezug: false, viertel_bezug: false, ..opt }).is_err());
}

#[test]
fn suche_findet_kleines_beispiel() {
    let texts: Vec<String> = ["es ist halb vier", "es ist drei+vier+tel vier", "es ist vier uhr"]
        .map(String::from)
        .into();
    let layout = search(&texts, (9, 9), Settings { seconds: 0.2, ..Settings::default() }).unwrap();
    assert!(texts.iter().all(|t| layout.find(t).is_some()));
}

#[test]
fn schablonenschrift_hat_keine_inseln() {
    for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜẞ".chars() {
        for (width, height) in [(6.4, 10.9), (7.5, 7.4), (7.4, 8.2)] {
            assert_eq!(wortuhr::render::has_island(c, width, height), Ok(false), "{c}");
        }
    }
}

#[test]
fn cad_makro_enthaelt_alle_teile() {
    use wortuhr::cad::{script, SCHNITT};
    let layout = load("a-extras");
    let makro = script(&layout, SCHNITT, "orbitron", None).unwrap();
    assert_eq!(makro.lines().filter(|l| l.starts_with("    (") && l.contains(", \"")).count(), 15 * 15);
    assert!(('A'..='I').chain('a'..='l').all(|teil| SCHNITT.contains(teil)));
    assert!(script(&load("voll"), SCHNITT, "orbitron", None).is_err());
}

#[test]
fn alle_anfaenge_und_gruesse_sind_ablesbar() {
    use wortuhr::construct::construct_extras;
    use wortuhr::vocab::{ANFAENGE, GRUESSE};
    for stunden in [Stunden::Zwoelf, Stunden::Vierundzwanzig, Stunden::Beide] {
        let texts = phrases(&Options { stunden, ..Options::default() }).unwrap();
        let layout = construct_extras(&texts, Layout::quality).unwrap();
        // höchstens 2 x 2 Druckplatten zu je 11 x 11 Zellen
        assert!(layout.width() <= 22 && layout.height() <= 22);
        for text in &texts {
            let rest = text.strip_prefix("es ist ").unwrap();
            for anfang in ANFAENGE {
                assert!(layout.find(&format!("{anfang} {rest}")).is_some(), "{anfang} {rest}");
            }
        }
        for gruss in GRUESSE {
            assert!(layout.find(gruss).is_some(), "{gruss}");
        }
    }
}

#[test]
fn serifenschablone_hat_keine_inseln() {
    use wortuhr::render::{islands, letter_size, outline_serif, CELL};
    let (width, height) = letter_size(CELL);
    for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜẞ".chars() {
        assert!(!islands(&outline_serif(c, width, height).unwrap(), width, height), "{c}");
    }
}

#[test]
fn eingebettete_schriften_sind_druckbar() {
    use wortuhr::fonts::{load, SCHRIFTEN};
    for (file, name) in SCHRIFTEN {
        for (c, _, raster) in load(file, name).unwrap().glyphs {
            assert!(raster.loose().is_empty(), "{name} {c}: lose Fläche");
            assert!(raster.hairlines() <= 0.12, "{name} {c}: Haarlinien {:.2}", raster.hairlines());
        }
    }
}

#[test]
fn viertel_zehn_ist_waehlbar() {
    let has = |opt: &Options| variants(9, 15, opt).iter().any(|v| v == "es ist vier+tel zehn");
    let mut opt = Options::default();
    assert!(has(&opt));
    opt.without("viertel").unwrap();
    opt.without("viertelnach").unwrap();
    assert!(!has(&opt));
    assert_eq!(variants(9, 15, &opt)[0], "es ist vier+tel nach neun");
}
