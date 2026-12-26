# wortuhr-generator

Sucht das kleinste Buchstabenraster für eine **süddeutsche, minutengenaue Wortuhr**.

## Stand

| Raster | Zellen | Inhalt | Erzeugt durch |
|---|---|---|---|
| `output/voll.txt` (15 x 12) | 180 | alle 3624 Sätze für 720 Minuten, 12-Stunden-System | Konstruktion, unter 5 s |
| `output/kompakt.txt` (12 x 10) | 120 | nur eine Standardform je Minute | Suche |

```bash
python3 -m wortuhr generate -o output/voll.txt              # Konstruktion
python3 -m wortuhr eval output/voll.txt                     # Evaluation Suite
python3 -m wortuhr show output/voll.txt 3:45 --all          # Zeit anzeigen
python3 -m wortuhr generate --method suche --profile kompakt --widths 9-15 --seconds 540 -o output/kompakt.txt
python3 -m wortuhr eval output/kompakt.txt --profile kompakt
python3 -m pytest                                           # pip install -r requirements-dev.txt
```

Python 3.10+ ohne Zusatzpakete; nur `--method suche` braucht Rust (`cargo`).

## Konstruktion (`wortuhr/construct.py`)

Die Sätze folgen einer festen Grammatik. "fünf nach fünf" braucht jedes Zahlwort zweimal,
und zweimal reicht mit dieser Blockfolge:

    ES IST | Zahlenblock A | Minuten, vor/nach, drei vier tel, halb, punkt, Uhr | Zahlenblock B

Block A ist die Minute (relativ) oder die Stunde (digital), Block B umgekehrt. In einem Block
schließen sich die Zahlwörter gegenseitig aus und dürfen sich deshalb überlappen (`ZWEINS`,
`SIEBENEUN`). Dynamische Programmierung packt jeden Block exakt: Zustand = (gesetzte Wörter,
letztes Wort), Wert = früheste Schreibposition.

Das Ergebnis ist je Breite optimal **innerhalb dieser Blockfolge und ihrer Reihenfolge-Regeln**.
Ein Beweis, dass keine andere Struktur kleiner wird, ist das nicht.

## Suche (`solver/`)

Ältere Strahlsuche über Wortteile in Rust. Sie ist viel langsamer und nur noch für das
kompakte Raster nützlich, wo die Blockstruktur zu viel Platz verschenkt.

## Wortschatz

- Regeln: `wortuhr/vocab.py` (`viertel vier`, `halb`, `dreiviertel`, `vor/nach halb`, `elf Uhr fünfzehn`, ...).
- Beispiele von Hand: `eval/beispiele.tsv`. Zeilen ergänzen und `eval` laufen lassen.
- `+` trennt Wortteile, die einzeln leuchten dürfen: `drei+vier+tel`, `vier+und+zwanzig`.
- Nicht enthalten: 24-Stunden-Zahlen, `kurz vor`, `gleich`.

Die Standardform ist die erste in `variants()`: `viertel vier`, `halb vier`,
`dreiviertel vier`, rund um die halbe Stunde `vor/nach halb`. `eval --profile kompakt` prüft nur diese; Nebenformen aus den Beispielen werden gezählt, nicht gewertet.

## Vorbilder

Angeschaut, kein Code übernommen: [ni-m/wordclock-mech](https://github.com/ni-m/wordclock-mech),
[ESPWortuhr/Wortuhr](https://github.com/ESPWortuhr/Wortuhr),
[AlessioM/TimePiece](https://github.com/AlessioM/TimePiece).

## Später

CAD (Frontplatte mit frei wählbarer Größe, Schablonenschrift für O, A, R).
