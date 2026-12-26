"""Kommandozeile: python3 -m wortuhr {generate,corpus,eval,show}"""

import argparse
import sys

from .construct import construct
from .evaluate import GOLD, evaluate
from .layout import Layout
from .solver import solve
from .vocab import corpus, variants


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(prog="wortuhr")
    sub = parser.add_subparsers(dest="command", required=True)

    gen = sub.add_parser("generate", help="Raster erzeugen")
    gen.add_argument("--method", choices=["konstruktion", "suche"],
                     default="konstruktion", help="suche = Rust-Strahlsuche")
    gen.add_argument("--profile", choices=["voll", "kompakt"], default="voll")
    gen.add_argument("--widths", default="11-18", help="z. B. 11-18")
    gen.add_argument("--seconds", type=float, default=300)
    gen.add_argument("--seed", type=int, default=0)
    gen.add_argument("-o", "--output", required=True)

    cor = sub.add_parser("corpus", help="Wortschatz als Phrasenliste ausgeben")
    cor.add_argument("--profile", choices=["voll", "kompakt"], default="voll")

    ev = sub.add_parser("eval", help="Raster prüfen")
    ev.add_argument("layout")
    ev.add_argument("--gold", default=GOLD)
    ev.add_argument("--profile", choices=["voll", "kompakt"], default="voll")

    show = sub.add_parser("show", help="Uhrzeit im Raster anzeigen")
    show.add_argument("layout")
    show.add_argument("time", help="HH:MM")
    show.add_argument("--all", action="store_true", help="alle Sprechweisen")

    args = parser.parse_args(argv)
    if args.command == "generate":
        low, _, high = args.widths.partition("-")
        widths = int(low), int(high or low)
        if args.method == "konstruktion":
            layout = construct(corpus(args.profile), range(widths[0], widths[1] + 1))
        else:
            layout = solve(corpus(args.profile), widths,
                           seconds=args.seconds, seed=args.seed)
        layout.save(args.output)
        print(evaluate(layout, profile=args.profile))
        return 0
    if args.command == "corpus":
        print("\n".join(corpus(args.profile)))
        return 0
    layout = Layout.load(args.layout)
    if args.command == "eval":
        report = evaluate(layout, args.gold, args.profile)
        print(report)
        return 0 if report.passed else 1
    hour, minute = map(int, args.time.split(":"))
    for phrase in variants(hour, minute)[: None if args.all else 1]:
        print(phrase.replace("+", ""))
        print(layout.render(phrase) if layout.find(phrase) else "(nicht ablesbar)")
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
