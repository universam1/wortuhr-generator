"""Süddeutscher Wortschatz für die Uhrzeit, minutengenau.

Schreibweise einer Phrase: Leerzeichen trennt Wörter (dazwischen braucht es in
derselben Zeile eine dunkle Zelle), "+" trennt Teile eines Wortes, die einzeln
im Raster stehen dürfen ("drei+vier+tel", "vier+und+zwanzig").
"""

from dataclasses import dataclass

HOURS = ["zwölf", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben",
         "acht", "neun", "zehn", "elf"]

_UNITS = ["", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht",
          "neun", "zehn", "elf", "zwölf", "drei+zehn", "vier+zehn", "fünf+zehn",
          "sech+zehn", "sieb+zehn", "acht+zehn", "neun+zehn"]
_TENS = {2: "zwanzig", 3: "drei+ßig", 4: "vier+zig", 5: "fünf+zig"}

Q = "vier+tel"


def number(n: int) -> str:
    """Zahlwort 1..59, in legbare Teile gesplittet."""
    if not 1 <= n <= 59:
        raise ValueError(n)
    if n < 20:
        return _UNITS[n]
    tens, unit = divmod(n, 10)
    if not unit:
        return _TENS[tens]
    return f"{'ein' if unit == 1 else _UNITS[unit]}+und+{_TENS[tens]}"


def _rel(n: int, direction: str, target: str) -> list[str]:
    """"fünf nach drei" und "fünf Minuten nach drei"."""
    unit = "eine minute" if n == 1 else f"{number(n)} minuten"
    return [f"{number(n)} {direction} {target}", f"{unit} {direction} {target}"]


def _around(minute: int, anchor: int, target: str) -> list[str]:
    """Bis zu 10 Minuten vor oder nach einem Ankerpunkt (viertel, halb, ...)."""
    diff = minute - anchor
    if not 1 <= abs(diff) <= 10:
        return []
    return _rel(abs(diff), "nach" if diff > 0 else "vor", target)


@dataclass(frozen=True)
class Options:
    """Welche Sprechweisen die Uhr beherrschen soll. Standard: 12 h, alles."""
    stunden: str = "12"          # Zahlen vor "Uhr": "12", "24" oder "beide"
    digital: bool = True         # "elf Uhr fünfzehn"
    relativ: bool = True         # "zehn nach elf", "zehn vor zwölf"
    halb_bezug: bool = True      # "fünf vor halb"
    viertel_bezug: bool = True   # "fünf vor viertel", "nach dreiviertel"
    viertel_nach: bool = True    # "viertel nach elf", "viertel vor zwölf"
    dreiviertel: bool = True     # "dreiviertel vier"
    minuten: bool = True         # "fünf Minuten nach"
    punkt: bool = True           # "punkt vier"
    raster: int = 1              # 5 = nur 5-Minuten-Schritte (+ 4 Minutenpunkte)
    nur_standard: bool = False   # je Zeit nur die erste Form


ALLE = Options()


def _digital_hours(hour: int, mode: str) -> list[str]:
    twelve, full = HOURS[hour % 12], "null" if hour == 0 else number(hour) if hour else ""
    words = {"12": [twelve], "24": [full], "beide": [twelve, full]}[mode]
    return ["ein" if w == "eins" else w for w in dict.fromkeys(words)]


def variants(hour: int, minute: int, opt: Options = ALLE) -> list[str]:
    """Alle gültigen Sprechweisen; die erste ist die süddeutsche Standardform."""
    h, n = HOURS[hour % 12], HOURS[(hour + 1) % 12]
    uhr = [f"{w} uhr" for w in _digital_hours(hour, opt.stunden)]

    def rel(diff, direction, target):
        return _rel(diff, direction, target)[: 2 if opt.minuten else 1]

    def around(anchor, target):
        diff = minute - anchor
        if not 1 <= abs(diff) <= 10:
            return []
        return rel(abs(diff), "nach" if diff > 0 else "vor", target)

    out = []
    # Viertelformen zuerst, sie sind im Süden die Standardform
    if minute == 15:
        out.append(f"{Q} {n}")
        if opt.viertel_nach:
            out.append(f"{Q} nach {h}")
    if minute == 30:
        out.append(f"halb {n}")
    if minute == 45:
        if opt.dreiviertel:
            out.append(f"drei+{Q} {n}")
        if opt.viertel_nach or not opt.dreiviertel:
            out.append(f"{Q} vor {n}")
    if minute == 0:
        if opt.digital or not opt.punkt:
            out += uhr
        if opt.punkt:
            out.append(f"punkt {h}")
    else:
        # Die Reihenfolge zählt: die erste Form ist der Standard
        if opt.halb_bezug:
            out += around(30, f"halb {n}")
        if opt.relativ and minute < 30:
            out += rel(minute, "nach", h)
        if opt.relativ and minute > 30:
            out += rel(60 - minute, "vor", n)
        if opt.viertel_bezug:
            out += around(15, f"{Q} {n}")
            if opt.dreiviertel:
                out += around(45, f"drei+{Q} {n}")
        if opt.digital:
            out += [f"{u} {number(minute)}" for u in uhr]
    if not out:
        raise ValueError(f"{hour:02d}:{minute:02d} ist mit diesen Optionen nicht sagbar")
    if opt.nur_standard:
        out = out[:1]
    return [f"es ist {p}" for p in out]


def phrases(opt: Options) -> list[str]:
    """Alle Sätze für diese Optionen, über den ganzen Tag bzw. 12 Stunden."""
    hours = range(12 if opt.stunden == "12" else 24)
    return [p for h in hours for m in range(0, 60, opt.raster)
            for p in variants(h, m, opt)]


TIMES = [(h, m) for h in range(12) for m in range(60)]


def corpus(profile: str = "voll") -> list[str]:
    """"voll": jede Form jeder Minute. "kompakt": nur die Standardform je Minute."""
    if profile == "kompakt":
        return [variants(h, m)[0] for h, m in TIMES]
    if profile == "voll":
        return [p for h, m in TIMES for p in variants(h, m)]
    raise ValueError(f"unbekanntes Profil: {profile}")
