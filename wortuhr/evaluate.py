"""Evaluation Suite: prüft ein Raster gegen den süddeutschen Wortschatz."""

from dataclasses import dataclass, field
from pathlib import Path

from .layout import Layout, tokenize, upper
from .vocab import TIMES, variants

GOLD = Path(__file__).resolve().parent.parent / "eval" / "beispiele.tsv"


def _squash(text: str) -> str:
    return upper(text).replace("+", "").replace(" ", "")


def load_gold(path=GOLD) -> list[tuple[int, int, str]]:
    cases = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        clock, sentence = line.split("\t")
        hour, minute = map(int, clock.split(":"))
        cases.append((hour % 12, minute, sentence.strip()))
    return cases


def check_case(layout: Layout, hour: int, minute: int, sentence: str) -> str | None:
    """None = in Ordnung, sonst die Fehlerursache."""
    match = [v for v in variants(hour, minute) if _squash(v) == _squash(sentence)]
    if not match:
        return "fehlt im Wortschatz"
    hits = layout.find(match[0])
    if hits is None:
        return "im Raster nicht ablesbar"
    lit = "".join(layout.rows[r][c:c + n] for r, c, n in hits)
    if lit != _squash(sentence):
        return f"leuchtet falsch: {lit}"
    return None


@dataclass
class Report:
    width: int
    height: int
    gold_total: int = 0
    gold_failed: list = field(default_factory=list)
    gold_skipped: int = 0
    profile: str = "kompakt"
    minutes_shown: int = 0
    variants_total: int = 0
    variants_shown: int = 0
    split_words: int = 0
    words: int = 0

    @property
    def passed(self) -> bool:
        return not self.gold_failed and self.minutes_shown == len(TIMES)

    def __str__(self) -> str:
        cells = self.width * self.height
        ratio = max(self.width, self.height) / min(self.width, self.height)
        lines = [
            f"Raster:                 {self.width} x {self.height} = {cells} Zellen"
            f" (Seitenverhältnis {ratio:.2f})",
            f"Beispiele:              {self.gold_total - len(self.gold_failed)}"
            f"/{self.gold_total}"
            + (f" ({self.gold_skipped} Nebenformen nicht Teil von Variante B)"
               if self.gold_skipped else ""),
            f"Minuten anzeigbar:      {self.minutes_shown}/{len(TIMES)}",
            f"Sprechweisen ablesbar:  {self.variants_shown}/{self.variants_total}",
            f"Gesplittet leuchtende Wörter: "
            f"{100 * self.split_words / max(1, self.words):.1f} %",
        ]
        lines += [f"  FEHLER {h:02d}:{m:02d} {s!r}: {why}"
                  for h, m, s, why in self.gold_failed]
        return "\n".join(lines)


def _count_splits(layout, phrase, hits) -> tuple[int, int]:
    """(gesplittete Wörter, Wörter): Teile eines Wortes liegen nicht aneinander."""
    words, split = 0, set()
    for i, ((_, glued), (r, c, _n)) in enumerate(zip(tokenize(phrase), hits)):
        if not glued:
            words += 1
        elif (hits[i - 1][0], hits[i - 1][1] + hits[i - 1][2]) != (r, c):
            split.add(words)
    return len(split), words


def evaluate(layout: Layout, gold=GOLD, profile: str = "kompakt") -> Report:
    """kompakt (Variante B): je Minute nur die Standardform; voll: alle Formen."""
    report = Report(layout.width, layout.height, profile=profile)
    for hour, minute, sentence in load_gold(gold):
        standard = variants(hour, minute)[0]
        if (profile == "kompakt" and _squash(sentence) != _squash(standard)
                and any(_squash(sentence) == _squash(v)
                        for v in variants(hour, minute))):
            report.gold_skipped += 1
            continue
        report.gold_total += 1
        why = check_case(layout, hour, minute, sentence)
        if why:
            report.gold_failed.append((hour, minute, sentence, why))
    for hour, minute in TIMES:
        shown = 0
        wanted = variants(hour, minute)[: 1 if profile == "kompakt" else None]
        for phrase in wanted:
            report.variants_total += 1
            hits = layout.find(phrase)
            if hits:
                shown += 1
                split, words = _count_splits(layout, phrase, hits)
                report.split_words += split
                report.words += words
        report.variants_shown += shown
        report.minutes_shown += shown > 0
    return report
