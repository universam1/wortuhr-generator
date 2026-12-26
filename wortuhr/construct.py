"""Konstruktion des Rasters aus der Grammatik, ohne Zufallssuche.

Jeder Satz hat die Form
    es ist | Zahl [Minuten] vor/nach [drei viertel|halb] | Stunde        (relativ)
    es ist | Stunde | Uhr | Zahl                                         (digital)
Weil "fünf nach fünf" dasselbe Wort zweimal braucht, kommt jedes Zahlwort
mindestens zweimal vor. Zweimal reicht auch, mit dieser Blockfolge:

    ES IST | Block A: Minute (relativ) oder Stunde (digital)
           | Mitte:   Minuten, vor/nach, drei vier tel, halb, punkt, Uhr
           | Block B: Stunde (relativ) oder Minute (digital)

Innerhalb eines Blocks ist die Reihenfolge bis auf wenige Regeln frei
(Einer vor "zehn" und "und", "und" vor den Zehnern). Die dynamische
Programmierung findet für jede Breite die kürzeste Packung, die diese Regeln
einhält: Zustand = (Menge gesetzter Wörter, letztes Wort), Wert = früheste
Schreibposition. Die früheste Position ist nie schlechter, also ist das exakt.
"""

from .layout import GAP, Layout, tokenize

ONES = ["EINS", "ZWEI", "DREI", "VIER", "FÜNF", "SECHS", "SIEBEN", "ACHT", "NEUN"]
TEEN = ONES[2:]                       # 13..19: Einer vor ZEHN


def _with_quarter(block):
    """"viertel nach drei": TEL direkt hinter VIER, noch im Zahlenblock A.

    So kann sich TEL mit dem folgenden Wort überlappen (VIERTELFÜNF).
    """
    block["TEL¹"] = ("TEL", {"VIER"})
    return block


def _block(extra, tens, tail_rules):
    """Wörter eines Zahlenblocks mit Vorgängern: {Name: (Text, {Vorgänger})}."""
    words = {w: (w, set()) for w in ONES + ["ELF", "ZWÖLF"] + extra}
    words["ZEHN"] = ("ZEHN", set(TEEN))
    words["UND"] = ("UND", set(ONES))
    for name, text in tens.items():
        words[name] = (text, {"UND"} | tail_rules.get(name, set()))
    return words


SEGMENTS = [
    {"ES": ("ES", set())},
    {"IST": ("IST", set())},
    # Block A: relative Minuten reichen nur bis 29, deshalb nur ZWANZIG
    _with_quarter(_block(["EINE", "NULL"], {"ZWANZIG": "ZWANZIG"}, {})),
    {
        "MINUTEN": ("MINUTEN", set()),
        "VOR": ("VOR", {"MINUTEN"}),
        "NACH": ("NACH", {"MINUTEN"}),
        "DREI·": ("DREI", {"VOR", "NACH"}),
        "VIER·": ("VIER", {"DREI·"}),
        "TEL": ("TEL", {"VIER·"}),
        "HALB": ("HALB", {"VOR", "NACH"}),
        "PUNKT": ("PUNKT", set()),
        "UHR": ("UHR", set()),
    },
    # Block B: digitale Minuten bis 59; "vier zig" und "fünf zig" nutzen ZWANZIG
    _block([], {"DREI²": "DREI", "VIER²": "VIER", "FÜNF²": "FÜNF",
                "ẞIG": "ẞIG", "ZWANZIG": "ZWANZIG"},
           {"ẞIG": {"DREI²"}, "ZWANZIG": {"VIER²", "FÜNF²"}}),
]


def _ancestors(segment):
    """Je Wort alle Wörter, die laut Regeln sicher davor stehen."""
    done = {}

    def visit(name):
        if name not in done:
            done[name] = set(segment[name][1])
            for p in segment[name][1]:
                done[name] |= visit(p)
        return done[name]

    for name in segment:
        visit(name)
    return done


def _joints(phrases):
    """Welche Wörter (Block, Name) braucht welcher Satz, und was folgt daraus?

    Jedem Teil eines Satzes wird das früheste Wort zugeordnet, das *sicher*
    hinter dem vorigen steht (späterer Block oder per Regel dahinter). Gelingt
    das für alle Sätze, zeigt jede Packung der Blöcke alle Sätze.

    (a, b) fehlt: nie im selben Satz -> dürfen sich überlappen.
    0: Teile eines Wortes -> dürfen aneinanderstoßen.
    1: getrennte Wörter -> eine dunkle Zelle dazwischen.
    """
    before = [_ancestors(seg) for seg in SEGMENTS]
    need = {}
    for phrase in phrases:
        used = []
        for token, glued in tokenize(phrase):
            last = used[-1] if used else (-1, "")
            for i in range(max(last[0], 0), len(SEGMENTS)):
                fits = [n for n, (text, _) in SEGMENTS[i].items()
                        if token in text                    # SECH in SECHS, ZIG in ZWANZIG
                        and (i > last[0] or last[1] in before[i][n])]
                if fits:
                    node = (i, min(fits, key=lambda n: len(before[i][n])))
                    break
            else:
                raise RuntimeError(f"Blockfolge passt nicht zu {phrase!r} ({token})")
            for j, a in enumerate(used):
                gap = 0 if (glued and j == len(used) - 1) else 1
                need[a, node] = max(gap, need.get((a, node), 0))
            used.append(node)
    return need


def _prune(need):
    """Wörter entfernen, die kein Satz braucht; Reihenfolge-Regeln bleiben."""
    used = {node for pair in need for node in pair}
    segments = []
    for i, seg in enumerate(SEGMENTS):
        before = _ancestors(seg)
        keep = {n for n in seg if (i, n) in used}
        segments.append({n: (seg[n][0], before[n] & keep) for n in seg if n in keep})
    return segments


def _place(segments, pos, last, node, width, need):
    """Früheste Position hinter node, wenn es auf das Wort last folgt."""
    row, col = pos
    text = segments[node[0]][node[1]][0]
    gap = need.get((last, node))
    if gap is None:
        prev = segments[last[0]][last[1]][0] if last else ""
        for k in range(min(len(prev), len(text)) - 1, 0, -1):
            if prev.endswith(text[:k]) and col + len(text) - k <= width:
                return (row, col + len(text) - k), col - k
        gap = 0
    start = col + gap if col else 0
    if start + len(text) <= width:
        return (row, start + len(text)), start
    return (row + 1, len(text)), 0


def construct_width(width: int, need, segments) -> Layout:
    # letztes Wort -> (Position, Weg); der Weg ist eine verkettete Liste
    frontier = {None: ((0, 0), None)}
    for number, segment in enumerate(segments):
        names = list(segment)
        bit = {name: 1 << i for i, name in enumerate(names)}
        preds = [sum(bit[p] for p in segment[n][1]) for n in names]
        layer = {(0, last): value for last, value in frontier.items()}
        for _ in names:                            # je Schicht ein Wort mehr
            following = {}
            for (mask, last), (pos, path) in layer.items():
                for i, name in enumerate(names):
                    if mask >> i & 1 or preds[i] & mask != preds[i]:
                        continue
                    text = segment[name][0]
                    node = (number, name)
                    end, start = _place(segments, pos, last, node, width, need)
                    key = (mask | 1 << i, node)
                    if key not in following or end < following[key][0]:
                        following[key] = (end, ((end[0], start, text), path))
            layer = following
        frontier = {last: value for (_, last), value in layer.items()}
    (last_row, _), path = min(frontier.values(), key=lambda v: v[0])
    rows = [[GAP] * width for _ in range(last_row + 1)]
    while path:
        (row, col, text), path = path
        rows[row][col:col + len(text)] = text
    return Layout(["".join(r) for r in rows])


def construct(phrases: list[str], widths=range(11, 19), aspect: float = 25.0) -> Layout:
    """Bestes Raster über alle Breiten: wenig Zellen, möglichst quadratisch."""
    need = _joints(phrases)
    segments = _prune(need)

    def quality(layout):
        w, h = layout.width, layout.height
        return w * h + aspect * (max(w, h) / min(w, h) - 1)

    best = min((construct_width(w, need, segments) for w in widths), key=quality)
    missing = [p for p in phrases if not best.find(p)]
    if missing:
        raise RuntimeError(f"{len(missing)} Sätze nicht ablesbar, z. B. {missing[:5]}")
    return best
