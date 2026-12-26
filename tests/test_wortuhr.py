import pytest

from wortuhr.construct import construct
from wortuhr.evaluate import check_case, evaluate, load_gold
from wortuhr.layout import Layout
from wortuhr.solver import solve
from wortuhr.vocab import TIMES, corpus, number, variants

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VOLL = Layout.load(ROOT / "output" / "voll.txt")
KOMPAKT = Layout.load(ROOT / "output" / "kompakt.txt")


@pytest.mark.parametrize("hour,minute,sentence", load_gold())
def test_beispiele_im_vollen_raster(hour, minute, sentence):
    assert check_case(VOLL, hour, minute, sentence) is None


def test_volles_raster_zeigt_jede_sprechweise():
    report = evaluate(VOLL, profile="voll")
    assert report.variants_shown == report.variants_total
    assert report.passed


def test_variante_b_zeigt_jede_minute():
    report = evaluate(KOMPAKT, profile="kompakt")
    assert report.passed
    assert report.variants_total == len(TIMES)


def test_zahlwoerter():
    assert number(1) == "eins"
    assert number(21) == "ein+und+zwanzig"
    assert number(16) == "sech+zehn"
    assert number(30) == "drei+ßig"
    with pytest.raises(ValueError):
        number(60)


def test_leserichtung_und_wortabstand():
    assert Layout(["ZEHNVOR"]).find("vor zehn") is None
    assert Layout(["ZEHNVOR"]).find("zehn vor") is None      # Wortlücke fehlt
    assert Layout(["ZEHN.VOR"]).find("zehn vor")
    assert Layout(["ZEHN", "VOR."]).find("zehn vor")
    assert Layout(["DREIZEHN"]).find("drei+zehn")            # Wortteile dürfen kleben
    assert Layout(["DREIXZEHN"]).find("drei+zehn")           # oder getrennt sein


def test_solver_kleines_beispiel():
    phrases = ["es ist halb vier", "es ist drei+vier+tel vier", "es ist vier uhr"]
    layout = solve(phrases, (9, 9), seconds=1)
    assert all(layout.find(p) for p in phrases)


def test_korpus_groesse():
    assert len(corpus("kompakt")) == 720
    assert len(corpus("voll")) > 1500


def test_konstruktion_zeigt_alles_und_ist_deterministisch():
    layout = construct(corpus("voll"))
    assert layout.rows == VOLL.rows
    assert evaluate(layout, profile="voll").passed
