# wortuhr-generator

Sucht das kleinste Buchstabenraster für eine **süddeutsche, minutengenaue Wortuhr**.

## Stand

| Raster | Zellen | Inhalt | Erzeugt durch |
|---|---|---|---|
| `output/voll.txt` (15 x 12) | 180 | alle 3624 Sätze für 720 Minuten, 12-Stunden-System | Konstruktion, unter 1 s |
| `output/kompakt.txt` (12 x 10) | 120 | nur eine Standardform je Minute | Suche |

Vergleich vieler Wortschätze (12/24 h, mit und ohne einzelne Formen): [docs/varianten.md](docs/varianten.md).

## Sweet Spot

- 24 h kostet gegenüber 12 h keine Buchstaben (180 mit allen Varianten).
- Teuerste Gruppen: die digitale Form (-24 ohne sie), danach "Minuten" und "vor/nach Stunde" (je rund -15).
- Empfehlung: nur Umgangssprache (ohne digital, "Minuten", vor/nach viertel, "punkt"):
  11 x 12 = 132 Buchstaben, nur 12 mehr als eine einzige Form je Minute.
  `cargo run --release -- generate --suche --ohne digital,minuten,viertelbezug,punkt`
- Unterschiede bis etwa 15 Buchstaben (eine Zeile) sind Rauschen der Verfahren.

## Benutzen

Nur Rust (`cargo`) nötig, keine weiteren Abhängigkeiten.

```bash
cargo run --release -- generate -o output/voll.txt          # Konstruktion
cargo run --release -- eval output/voll.txt                 # Evaluation Suite
cargo run --release -- show output/voll.txt 3:45 --alle     # Zeit anzeigen
cargo run --release -- generate --suche --standard --sekunden 540 -o output/kompakt.txt
cargo run --release -- eval output/kompakt.txt --standard
cargo run --release -- generate --stunden beide --ohne minuten,punkt
cargo run --release -- study > docs/varianten.md            # einige Minuten
cargo test --release
```

## Web-Simulator

[web/simulator.html](web/simulator.html) im Browser öffnen: aktuelle oder beliebige Zeit,
Wortschatz, Satzanfang ("es ist", "es isch", "s isch", "jetzt isch", "wir haben jetzt") und die Grüße
FEIERABEND, MAHLZEIT, SERVUS (PROST, wo es frei passt), dazu Schriften: eigene Schablone (mit und ohne Serifen), freie Schriften
aus `fonts/` (OFL, von github.com/google/fonts) mit automatischen Stegen (mind. 0,8 mm) und
verbreiterten Haarlinien, sowie Systemschriften nur zur Ansicht. Raster wie die LED-Streifen (60 LEDs/m, 16,7 x 16,7 mm). Neu erzeugen:

```bash
cargo run --release -- simulator -o web/simulator.html
```

Das Raster dazu für 12 h mit allem (`output/a-extras.txt`):

```bash
cargo run --release -- generate --extras -o output/a-extras.txt
```

## Als Bildschirmhintergrund (macOS)

`web/uhr/index.html` ist die reine Uhr: jede Minute zufällige Sprechweise, Satzanfang, Schrift und
Lichtfarbe. In [Plash](https://sindresorhus.com/plash): Menüleistensymbol → "Add Website…" →
"Local Website" → Ordner `web/uhr` wählen.

## Konstruktion (`src/construct.rs`)

Die Sätze folgen einer festen Grammatik. "fünf nach fünf" braucht jedes Zahlwort zweimal,
und zweimal reicht mit dieser Blockfolge:

    ES IST | Zahlenblock A | Minuten, vor/nach, drei vier tel, halb, punkt, Uhr | Zahlenblock B

Block A ist die Minute (relativ) oder die Stunde (digital), Block B umgekehrt. In einem Block
schließen sich die Zahlwörter gegenseitig aus und dürfen sich deshalb überlappen (`ZWEINS`,
`SIEBENEUN`). Dynamische Programmierung packt jeden Block exakt: Zustand = (gesetzte Wörter,
letztes Wort), Wert = früheste Schreibposition.

Das Ergebnis ist je Breite optimal **innerhalb dieser Blockfolge und ihrer Reihenfolge-Regeln**.
Ein Beweis, dass keine andere Struktur kleiner wird, ist das nicht.

## Suche (`src/search.rs`)

Ältere Strahlsuche über Wortteile. Sie ist viel langsamer und nur noch für kleine
Wortschätze nützlich, wo die Blockstruktur zu viel Platz verschenkt.

## Wortschatz

- Regeln: `src/vocab.rs` (`viertel vier`, `halb`, `dreiviertel`, `vor/nach halb`, `elf Uhr fünfzehn`, ...).
- Beispiele von Hand: `eval/beispiele.tsv`. Zeilen ergänzen, neu bauen und `eval` laufen lassen.
- `+` trennt Wortteile, die einzeln leuchten dürfen: `drei+vier+tel`, `vier+und+zwanzig`.
- Nicht enthalten: 24-Stunden-Zahlen, `kurz vor`, `gleich`.

Die Standardform ist die erste in `variants()`: `viertel vier`, `halb vier`,
`dreiviertel vier`, rund um die halbe Stunde `vor/nach halb`. `eval --standard` prüft nur diese; Nebenformen aus den Beispielen werden gezählt, nicht gewertet.

## Vorbilder

Angeschaut, kein Code übernommen: [ni-m/wordclock-mech](https://github.com/ni-m/wordclock-mech),
[ESPWortuhr/Wortuhr](https://github.com/ESPWortuhr/Wortuhr),
[AlessioM/TimePiece](https://github.com/AlessioM/TimePiece).

## Frontplatte simulieren

`render` zeichnet die Front mit eigener Schablonenschrift (`src/render.rs`, Strich 1,4 mm,
Steg 1 mm) und bricht ab, wenn eine Innenfläche herausfallen würde.

```bash
cargo run --release -- generate --breiten 17 -o /tmp/g17.txt
cargo run --release -- render /tmp/g17.txt --zelle 10.4x16 --zeit 3:45 -o front.svg
```

![Vergleich](docs/front/vergleich.png)

## Druck-Set (FreeCAD, FDM)

Uhr 410 x 410 x 25 mm für 24 h mit allen Sprechweisen (`output/24h-extras.txt`, 15 x 15, erzeugt mit
`generate --extras --stunden beide`), Schrift
Orbitron, WS2812b mit 60 LEDs/m.

- Front und Rand sind ein Puzzle mit einzelnen Zellen als Fingern; Schnitt in
  `cad/schnitt-15x15.txt` (Großbuchstaben Front, Kleinbuchstaben Rand).
- `teil_A` bis `teil_I`: Front (1,6 mm mit Stegen) und Lichtgitter (7 mm).
- `rand_01` bis `rand_12`: 8 cm breiter Rand, 25 mm tief, hinten offen. Hohlraum für die
  Elektronik, Schlitze für die Streifen-Enden, Kabeldurchlass unten (14 x 10 mm). Maße (`RAND`,
  `RAND_T`) oben in `cad/wortuhr_cad.py`.

```bash
cargo run --release -- cad output/24h-extras.txt -o cad/testdruck.FCMacro
cd cad && WORTUHR_STL=$PWD/stl freecadcmd testdruck.FCMacro && freecadcmd pruefen.py
```

![Vorschau](docs/cad/uhr-410.png)

Vorschau neu erzeugen: `python3 cad/vorschau.py cad/stl` (braucht numpy und matplotlib, z. B.
FreeCADs Python).

Ergebnis in `cad/stl/`: ein STL je Teil, STEP und FCStd. Jedes Teil ist kleiner als 19 x 19 cm.
Drucken: ohne Stützen, Sichtseite auf dem Bett.

Zusammenbau mit der Rückseite nach oben, reihenweise: in jeder Reihe die Teile von links nach
rechts seitlich aneinanderschieben (rand 1-3; rand 4, A, B, C, rand 5; rand 6, D, E, F, rand 7;
rand 8, G, H, I, rand 9; rand 10-12), dann die nächste Reihe von hinten an die fertige schieben.

Zu prüfen: Sitz von Feder und Nut, Streifen in der Aussparung, Gleichmäßigkeit des Lichts hinter
dem Transparentpapier (von hinten in die Zellen gelegt), Lesbarkeit der Schrift.

### Variante mit doppeltem Raster, Streifen senkrecht

550 x 660 x 22 mm, Sirin Stencil, Zelle 26 x 33,3 mm: je Buchstabe zwei LEDs übereinander
(15 Streifen zu je 30 LEDs). Die Spalte ist so schmal, wie es das breiteste Zeichen (W, 22 mm)
erlaubt. Stege und Rand gleich hoch, 22 mm gesamt (`--tiefe`), LED-Fläche
16 mm hinter der Front (`--led-abstand`, Aussparung dafür 2,8 mm tief). 15 Front- und 20 Randteile.

```bash
cargo run --release -- cad output/24h-extras.txt --schnitt cad/schnitt-doppelt.txt --schrift sirinstencil --zelle 26x33.3333 --senkrecht --tiefe 22 --led-abstand 16 -o cad/doppelt.FCMacro
cd cad && WORTUHR_STL=$PWD/stl-doppelt freecadcmd doppelt.FCMacro && WORTUHR_MAKRO=doppelt.FCMacro freecadcmd pruefen.py
```

![Vorschau doppeltes Raster](docs/cad/uhr-doppelt.png)

Gesteckt wird wie oben reihenweise; die Reihen stehen in der ersten Zeile von
`cad/schnitt-doppelt.txt` (klein Rand, groß Front; `a` ist `rand_01`).

## Elektronik

Strom, Dimmen, Controller und das gegenphasige Dithern: [docs/elektronik.md](docs/elektronik.md).

## Später

Rückwand mit Verdrahtung und Elektronik, CAM für CNC.
