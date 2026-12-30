# Elektronik: Strom, Dimmen, Dithern

Für das Set mit doppeltem Raster (550 x 660 mm). **Alle Zahlen sind geschätzt oder gerechnet,
nichts davon ist gemessen.**

## LEDs und Strom

450 WS2812B: 15 senkrechte Streifen zu je 30 LEDs, 2 LEDs je Buchstabe. Im Uhrbetrieb leuchten
etwa 40.

| Zustand (warmweiß, 5 V) | Strom | Leistung |
|---|---|---|
| Tag, ca. 40 % Helligkeit | ca. 1 A | ca. 5 W |
| Nacht, ca. 2 % | ca. 0,35 A | ca. 1,7 W |
| alle LEDs weiß, 100 % | bis 27 A | 135 W |

- Den letzten Fall **muss die Firmware verhindern** (Helligkeit und Gesamtstrom begrenzen): das
  Gehäuse ist aus PLA.
- Netzteil: 5 V / 5 A mit Strombegrenzung.
- Verbrauch: ca. 35 kWh im Jahr, dazu die Verluste des Netzteils.
- Nachts überwiegt der Ruhestrom der 450 LEDs.

## Dimmen

WS2812B kennen 8 Bit je Farbe. Die kleinste Stufe ist 1/255 (0,4 %); ganz unten wird die Farbe
stichig und das Dimmen stufig. Zeitliches Dithern mit +1 Bit halbiert den kleinsten Schritt
(0,2 %), mit +2 Bit sind es 0,1 %.

Ein Dither-Muster mit +n Bit wiederholt sich erst nach 2^n Bildern. Damit das nicht flimmert,
braucht es eine hohe Bildrate, und die hängt an der Zahl der Datenleitungen (800 kHz Datentakt
ist fest, Übertakten liegt außerhalb der Spezifikation):

| Datenleitungen | Bilder/s | +2 Bit wiederholt mit | +3 Bit wiederholt mit |
|---|---|---|---|
| 1 | ca. 70 | 18 Hz, störend | 9 Hz |
| 4 | ca. 280 | 70 Hz, meist unauffällig | 35 Hz, sichtbar |
| 8 | ca. 550 | 140 Hz | 70 Hz |

**Empfehlung: 4 Stränge.** Die 15 Streifen in vier Gruppen, je ein Datenpin.

## Controller

- Klassischer ESP32 (WROOM): 8 RMT-Sendekanäle, LED-Ausgabe auf dem zweiten Kern.
- Pegelwandler 74AHCT125 (3,3 V auf 5 V) auf den Datenleitungen.
- ESP32-S3: 4 Sendekanäle. ESP32-C3: nur 2 Sendekanäle (ca. 140 Bilder/s, +1 Bit) und ein Kern.

Alternative SK9822/APA102: eigene Taktleitung mit mehreren MHz und globale Helligkeit in 31
Stufen. Teurer, 2 Leitungen; Streifenbreite und Aussparung vorher prüfen.

## Gegenphasiges Dithern (Konzept)

Jeder Buchstabe hat zwei LEDs, deren Licht sich im Transparentpapier mischt. Sie können deshalb
gegenphasig dithern: Ist die eine gerade heller, ist die andere dunkler. Die Summe bleibt
(nahezu) gleich, das Flimmern hebt sich weitgehend auf.

| Verfahren | Gewinn | Flimmern |
|---|---|---|
| räumlich: eine LED auf 1, die andere auf 0 | halbe Stufe (+1 Bit) | keines |
| zusätzlich zeitlich, gegenphasig | +2 Bit wirken auch bei 140 Bildern/s ruhig | weitgehend aufgehoben |
| dasselbe bei 280 Bildern/s | vielleicht +3 Bit | ungeprüft |

Beispiel für +2 Bit, Zielwert 1,25 Stufen (Werte der beiden LEDs je Bild):

| Bild | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| LED oben | 2 | 1 | 1 | 1 |
| LED unten | 1 | 1 | 2 | 1 |
| Mittel im Buchstaben | 1,5 | 1 | 1,5 | 1 |

Der Buchstabe wechselt dann nur noch mit der halben Bildrate statt mit einem Viertel, und halb so
stark wie eine einzelne LED.

- Das Muster zusätzlich zwischen Nachbarzellen versetzen, damit nicht alle gleichzeitig wechseln.
- FastLED macht das nicht von selbst; dafür sind einige Zeilen eigener Code nötig.
- Die Wirkung hängt davon ab, wie gut sich beide LEDs mischen: jede leuchtet vor allem ihre Hälfte
  des Buchstabens aus. **Ein Test mit einer Zelle steht aus.**

## Ausleuchtung

![Gleichmäßigkeit je Abstand](cad/licht-doppelt.png)

Monte-Carlo-Rechnung für die Zelle des doppelten Rasters (`cad/licht.py`): bei 16 mm Abstand
LED zu Papier und weißen Wänden etwa 86 % Gleichmäßigkeit im Mittel aller Buchstaben, W etwa
70 %. Die Streuung im Papier ist nicht gerechnet.

```bash
python3 cad/licht.py cad/doppelt.FCMacro docs/cad/licht-doppelt.png   # braucht numpy, matplotlib (z. B. FreeCADs Python)
```
