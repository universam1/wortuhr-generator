# wortuhr-generator

Sucht das kleinste Buchstabenraster für eine **süddeutsche, minutengenaue Wortuhr**.

## Stand

**Gewählt: Variante B** (12 x 10, 12-Stunden-System, eine süddeutsche Standardform je Minute).

| Raster | Zellen | Inhalt |
|---|---|---|
| `output/voll.txt` (13 x 13) | 169 | alle 1728 Sprechweisen für 720 Minuten |
| `output/kompakt.txt` (12 x 10) | 120 | **Variante B**: eine süddeutsche Standardform je Minute |

Das sind die besten gefundenen Raster, kein Beweis für das Minimum.

## Benutzen

Benötigt Python 3.10+ (ohne Zusatzpakete) und zum Suchen Rust (`cargo`).

```bash
python3 -m wortuhr eval output/kompakt.txt          # Evaluation Suite (Variante B)
python3 -m wortuhr eval output/voll.txt --profile voll
python3 -m wortuhr show output/kompakt.txt 3:45     # Zeit im Raster anzeigen
python3 -m wortuhr generate --widths 9-15 --seconds 540 -o output/kompakt.txt
python3 -m pytest                                  # Tests (pip install -r requirements-dev.txt)
```

`generate` nutzt alle Kerne. Wegen des Zeitlimits ist das Ergebnis nicht exakt reproduzierbar.

## Wortschatz

- Regeln: `wortuhr/vocab.py` (`viertel vier`, `halb`, `dreiviertel`, `vor/nach halb`, `elf Uhr fünfzehn`, ...).
- Beispiele von Hand: `eval/beispiele.tsv`. Zeilen ergänzen und `eval` laufen lassen.
- `+` trennt Wortteile, die einzeln leuchten dürfen: `drei+vier+tel`, `vier+und+zwanzig`.
- Nicht enthalten: `Minute(n)` ("fünf Minuten nach"), 24-Stunden-Zahlen, `kurz vor`, `gleich`.

Die Standardform ist die erste in `variants()`: `viertel vier`, `halb vier`,
`dreiviertel vier`, rund um die halbe Stunde `vor/nach halb`. `eval --profile kompakt`
(Standard) prüft nur diese; Nebenformen aus den Beispielen werden gezählt, nicht gewertet.

## Algorithmus

Strahlsuche über Wortteile (`solver/`, Rust):

1. Das Raster wird in Leserichtung Wortteil für Wortteil aufgebaut: mit Buchstaben-Überlappung
   (`ZWEINS`), direkt angehängt, mit Lücke oder in neuer Zeile.
2. Je Phrase wird nur gemerkt, wie weit sie schon ablesbar ist. Das früheste Vorkommen ist
   immer optimal, deshalb reicht das.
3. Bewertung: belegte Zellen plus Schätzung der fehlenden Buchstaben.
4. Ein Thread je Kern. Nach dem ersten Durchgang über alle Breiten werden die besten Raster
   ab einer zufälligen Zeile neu aufgebaut. Ziel: wenig Zellen, möglichst quadratisch.

`wortuhr/layout.py` liest Raster unabhängig von der Suche und dient so als Gegenprobe.
Zwischen zwei Wörtern in derselben Zeile bleibt mindestens eine Zelle dunkel.

## Vorbilder

Angeschaut, kein Code übernommen: [ni-m/wordclock-mech](https://github.com/ni-m/wordclock-mech),
[ESPWortuhr/Wortuhr](https://github.com/ESPWortuhr/Wortuhr),
[AlessioM/TimePiece](https://github.com/AlessioM/TimePiece).

## Später

CAD (Frontplatte mit frei wählbarer Größe, Schablonenschrift für O, A, R).
