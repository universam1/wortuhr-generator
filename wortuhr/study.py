"""Variantenstudie: Welche Sprechweise kostet wie viele Buchstaben?

python3 -m wortuhr.study [Sekunden je Suche] > docs/varianten.md
"""

import sys
from dataclasses import replace

from .construct import construct
from .solver import solve
from .vocab import Options, phrases

GROUPS = {
    "digital („elf Uhr fünfzehn“)": "digital",
    "vor/nach Stunde („zehn nach elf“)": "relativ",
    "vor/nach halb": "halb_bezug",
    "vor/nach viertel und dreiviertel": "viertel_bezug",
    "„viertel nach/vor“ Stunde": "viertel_nach",
    "„dreiviertel“": "dreiviertel",
    "das Wort „Minuten“": "minuten",
    "„punkt“": "punkt",
}


def measure(opt: Options, seconds: float):
    """Kleinstes Raster aus beiden Verfahren: (Zellen, Breite, Höhe, Verfahren, Sätze)."""
    texts = phrases(opt)
    found = []
    for name, make in (("Konstruktion", lambda: construct(texts, range(10, 21))),
                       ("Suche", lambda: solve(texts, (9, 20), seconds=seconds))):
        layout = make()
        missing = [p for p in texts if not layout.find(p)]
        assert not missing, (name, missing[:3])
        found.append((layout.width * layout.height, layout.width, layout.height,
                      name, len(texts), layout))
    return min(found, key=lambda f: f[0])


def main() -> None:
    seconds = float(sys.argv[1]) if len(sys.argv) > 1 else 40
    all12, all24 = Options(), Options(stunden="beide")
    standard = Options(nur_standard=True)
    cache = {}

    def run(opt):
        if opt not in cache:
            cache[opt] = measure(opt, seconds)
            r = cache[opt]
            print(r[:5], opt, file=sys.stderr, flush=True)
        return cache[opt]

    def table(title, rows, base=None):
        print(f"\n## {title}\n")
        print("| Szenario | Sätze | Raster | Buchstaben | Unterschied | Verfahren |")
        print("|---|---:|---|---:|---:|---|")
        for label, opt in rows:
            cells, w, h, method, count, _ = run(opt)
            diff = "" if base is None else f"{cells - run(base)[0]:+d}"
            print(f"| {label} | {count} | {w} × {h} | {cells} | {diff} | {method} |")

    print("# Variantenstudie")
    print("\nJede Minute bleibt anzeigbar, außer bei „5-Minuten-Schritte“ (dann 4 Minutenpunkte)."
          "\nDie Zahlen sind die besten gefundenen Raster, kein bewiesenes Minimum;"
          " Unterschiede unter etwa 10 Buchstaben sind Rauschen.")
    table("12 und 24 Stunden", [
        ("12 h, alle Varianten", all12),
        ("24 h, Zahlen vor „Uhr“ nur 0–23", Options(stunden="24")),
        ("24 h, beide Zählweisen", all24),
        ("12 h, nur Standardform", standard),
        ("24 h, Standardform, nur digital",
         Options(stunden="24", nur_standard=True, relativ=False, halb_bezug=False,
                 viertel_bezug=False, viertel_nach=False, dreiviertel=False,
                 punkt=False, minuten=False)),
    ])
    for hours, base in (("12 h", all12), ("24 h", all24)):
        table(f"{hours}: eine Gruppe weglassen",
              [(f"alles ({hours})", base)]
              + [(f"ohne {label}", replace(base, **{key: False}))
                 for label, key in GROUPS.items()], base)
    reduced = dict(minuten=False, viertel_bezug=False)
    core = dict(reduced, digital=False, punkt=False)
    for hours, base in (("12 h", all12), ("24 h", all24)):
        table(f"{hours}: Pakete", [
            (f"alles ({hours})", base),
            ("A: ohne „Minuten“ und vor/nach viertel", replace(base, **reduced)),
            ("B: wie A, ohne „punkt“", replace(base, **reduced, punkt=False)),
            ("C: wie B, ohne digital (nur Umgangssprache)", replace(base, **core)),
            ("D: nur digital + Viertel/halb",
             replace(base, relativ=False, halb_bezug=False, viertel_bezug=False,
                     minuten=False, punkt=False)),
        ], base)
    table("5-Minuten-Schritte (+ 4 Minutenpunkte)", [
        ("12 h, alles", replace(all12, raster=5)),
        ("12 h, Paket C", replace(all12, raster=5, **core)),
        ("12 h, nur Standardform", replace(standard, raster=5)),
        ("24 h, alles", replace(all24, raster=5)),
    ])
    print("\n## Raster zu den Szenarien\n")
    for opt, (cells, w, h, *_, layout) in cache.items():
        changed = {k: v for k, v in vars(opt).items() if v != getattr(Options(), k)}
        print(f"`{changed or 'Standard (12 h, alles)'}` → {w} × {h}\n\n```\n"
              + "\n".join(layout.rows) + "\n```\n")


if __name__ == "__main__":
    main()
