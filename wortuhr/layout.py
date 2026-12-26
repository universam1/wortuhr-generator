"""Buchstabenraster und Ablesen einer Phrase (in Leserichtung)."""

from dataclasses import dataclass

GAP = "."


def tokenize(phrase: str) -> list[tuple[str, bool]]:
    """-> [(TEIL, klebt_am_vorigen), ...]"""
    out = []
    for word in phrase.split():
        for i, part in enumerate(word.split("+")):
            out.append((upper(part), i > 0))
    return out


def upper(text: str) -> str:
    return text.replace("ß", "ẞ").upper()


@dataclass
class Layout:
    rows: list[str]

    @property
    def width(self) -> int:
        return len(self.rows[0])

    @property
    def height(self) -> int:
        return len(self.rows)

    def find(self, phrase: str) -> list[tuple[int, int, int]] | None:
        """Früheste Lage je Teil als (Zeile, Spalte, Länge), sonst None."""
        hits, row, col = [], 0, 0
        for token, glued in tokenize(phrase):
            start = col + (1 if hits and not glued else 0)
            r = row
            while r < self.height:
                at = self.rows[r].find(token, start)
                if at >= 0:
                    break
                r, start = r + 1, 0
            else:
                return None
            hits.append((r, at, len(token)))
            row, col = r, at + len(token)
        return hits

    def render(self, phrase: str) -> str:
        hits = self.find(phrase)
        if hits is None:
            raise ValueError(f"nicht darstellbar: {phrase}")
        lit = {(r, c + i) for r, c, n in hits for i in range(n)}
        return "\n".join(
            " ".join(ch if (r, c) in lit else "·" for c, ch in enumerate(line))
            for r, line in enumerate(self.rows))

    def save(self, path) -> None:
        with open(path, "w", encoding="utf-8") as f:
            f.write("\n".join(self.rows) + "\n")

    @classmethod
    def load(cls, path) -> "Layout":
        with open(path, encoding="utf-8") as f:
            rows = [line.strip() for line in f if line.strip()]
        if len({len(r) for r in rows}) != 1:
            raise ValueError("Zeilen sind unterschiedlich lang")
        return cls(rows)
