"""Süddeutscher Wortschatz für die Uhrzeit, minutengenau.

Schreibweise einer Phrase: Leerzeichen trennt Wörter (dazwischen braucht es in
derselben Zeile eine dunkle Zelle), "+" trennt Teile eines Wortes, die einzeln
im Raster stehen dürfen ("drei+vier+tel", "vier+und+zwanzig").
"""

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


def variants(hour: int, minute: int) -> list[str]:
    """Alle gültigen Sprechweisen; die erste ist die süddeutsche Standardform."""
    h, n = HOURS[hour % 12], HOURS[(hour + 1) % 12]
    uhr = f"{'ein' if h == 'eins' else h} uhr"
    out = []
    # Viertelformen zuerst, sie sind im Süden die Standardform
    if minute == 15:
        out += [f"{Q} {n}", f"{Q} nach {h}"]
    if minute == 30:
        out += [f"halb {n}"]
    if minute == 45:
        out += [f"drei+{Q} {n}", f"{Q} vor {n}"]
    if minute == 0:
        out += [uhr, f"punkt {h}"]
    else:
        # relativ zu viertel, halb und dreiviertel
        out += _around(minute, 30, f"halb {n}")
        out += _around(minute, 15, f"{Q} {n}")
        out += _around(minute, 45, f"drei+{Q} {n}")
        # relativ zur vollen Stunde
        if minute < 30:
            out += _rel(minute, "nach", h)
        if minute > 30:
            out += _rel(60 - minute, "vor", n)
        out.append(f"{uhr} {number(minute)}")
    return [f"es ist {p}" for p in out]


TIMES = [(h, m) for h in range(12) for m in range(60)]


def corpus(profile: str = "voll") -> list[str]:
    """"voll": jede Form jeder Minute. "kompakt": nur die Standardform je Minute."""
    if profile == "kompakt":
        return [variants(h, m)[0] for h, m in TIMES]
    if profile == "voll":
        return [p for h, m in TIMES for p in variants(h, m)]
    raise ValueError(f"unbekanntes Profil: {profile}")
