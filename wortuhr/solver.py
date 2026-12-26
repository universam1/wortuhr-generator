"""Aufruf der Rust-Suche (solver/); der Wortschatz bleibt in Python."""

import subprocess
from pathlib import Path

from .layout import Layout

CRATE = Path(__file__).resolve().parent.parent / "solver"
BINARY = CRATE / "target" / "release" / "wortuhr-solver"


def solve(phrases: list[str], widths: tuple[int, int], seconds: float = 60,
          seed: int = 0) -> Layout:
    """Sucht das kleinste Raster mit Breite aus widths, das alle Phrasen zeigt."""
    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=CRATE, check=True)
    result = subprocess.run(
        [str(BINARY), "--widths", f"{widths[0]}-{widths[1]}",
         "--seconds", str(seconds), "--seed", str(seed)],
        input="\n".join(phrases), stdout=subprocess.PIPE, text=True,
        encoding="utf-8", check=True)
    return Layout(result.stdout.split())
