# Baut die Kacheln (Front und Lichtgitter in einem Teil) in FreeCAD und exportiert STL.
# Die Daten davor (Zellen, Kacheln, Buchstaben) schreibt `wortuhr cad`.
#
# Koordinaten: x nach rechts, y nach unten (Blick von vorn), z von vorn nach hinten.
# So liegt jede Kachel schon richtig auf dem Druckbett: mit der Sichtseite unten.
# In der FreeCAD-Ansicht "von oben" schaut man deshalb auf die Rückseite.
import os

import FreeCAD as App
import Mesh
import MeshPart
import Part
from FreeCAD import Vector as V

# --- Parameter in mm --------------------------------------------------------
FRONT_D = 1.6        # Dicke der Front
GITTER_H = 7.0       # Tiefe des Lichtgitters hinter der Front
WAND = 1.2           # Stege im Gitter
AUSSENWAND = 1.6     # Rand ohne Nachbarkachel
NUTWAND = 2.1        # Kachelwand mit Nut
FEDERWAND = 1.2      # Kachelwand mit Feder
FUGE = 0.1           # Spalt zwischen zwei Kacheln
FEDER_T = 1.0        # wie weit die Feder vorsteht
FEDER_FUSS = 3.2     # Höhe der Feder an der Wand
FEDER_KOPF = 1.2     # Höhe an der Spitze (45°-Flanken, druckt ohne Stützen)
SPIEL_Z = 0.1        # Luft je Seite von vorn nach hinten (bestimmt, wie bündig die Front ist)
SPIEL_T = 0.25       # Luft zwischen Federspitze und Nutgrund
STREIFEN_B = 10.6    # Aussparung für den LED-Streifen (IP65-Streifen: 12.6)
STREIFEN_T = 1.4     # Tiefe: Platine, Kleber und Lötpunkte


def box(x0, x1, y0, y1, z0, z1):
    return Part.makeBox(x1 - x0, y1 - y0, z1 - z0, V(x0, y0, z0))


def prisma(punkte, richtung):
    flaeche = Part.Face(Part.makePolygon(punkte + [punkte[0]]))
    return flaeche.extrude(richtung)


def kante(i, anzahl, zellen, mass):
    """Lage der Kachel i entlang einer Achse: (Anfang, Ende, Nachbar davor, danach)."""
    davor, danach = i > 0, i < anzahl - 1
    a = i * zellen * mass + (FUGE / 2 if davor else 0)
    b = (i + 1) * zellen * mass - (FUGE / 2 if danach else 0)
    return a, b, davor, danach


def flaeche(zug):
    punkte = [V(x, y, -1) for x, y in zug]
    punkte = [p for n, p in enumerate(punkte) if (p - punkte[n - 1]).Length > 1e-3]
    return Part.Face(Part.makePolygon(punkte + [punkte[0]]))


def umlauf(zug):
    """Vorzeichenbehaftete Fläche: Außenkonturen und Löcher laufen entgegengesetzt."""
    return sum(ax * by - bx * ay for (ax, ay), (bx, by) in zip(zug, zug[1:] + zug[:1]))


def schlitz(zuege, stege):
    """Ausschnitt eines Buchstabens durch die Front, ohne seine Stege."""
    aussen = umlauf(max(zuege, key=lambda z: abs(umlauf(z)))) > 0
    voll = [flaeche(z) for z in zuege if (umlauf(z) > 0) == aussen]
    loecher = [flaeche(z) for z in zuege if (umlauf(z) > 0) != aussen]
    form = voll[0].fuse(voll[1:]) if len(voll) > 1 else voll[0]
    if loecher:
        form = form.cut(Part.makeCompound(loecher))
    # nur durch die Front, die Stege des Gitters dahinter bleiben ganz
    koerper = Part.makeCompound([f.extrude(V(0, 0, FRONT_D + 1)) for f in form.Faces])
    if stege:
        koerper = koerper.cut(Part.makeCompound(
            [box(x, x + b, y, y + h, -2, FRONT_D + 2) for x, y, b, h in stege]))
    return koerper.Solids


def schlitze(i, j):
    """Körper aller Buchstabenschlitze einer Kachel."""
    teile = []
    for spalte, zeile, _zeichen, zuege, stege in BUCHSTABEN:
        if spalte // KACHEL_S == i and zeile // KACHEL_Z == j:
            teile += schlitz(zuege, stege)
    return teile


def kachel(i, j):
    x0, x1, links, rechts = kante(i, TEILE_X, KACHEL_S, ZELLE_B)
    y0, y1, oben, unten = kante(j, TEILE_Y, KACHEL_Z, ZELLE_H)
    z0, z1 = FRONT_D, FRONT_D + GITTER_H  # Zellen von z0 bis z1
    wl = NUTWAND if links else AUSSENWAND
    wo = NUTWAND if oben else AUSSENWAND
    wr = FEDERWAND if rechts else AUSSENWAND
    wu = FEDERWAND if unten else AUSSENWAND

    innen = box(x0 + wl, x1 - wr, y0 + wo, y1 - wu, z0, z1)
    teil = box(x0, x1, y0, y1, 0, z1).cut(innen)
    stege = []
    for s in range(1, KACHEL_S):
        x = (i * KACHEL_S + s) * ZELLE_B
        stege.append(box(x - WAND / 2, x + WAND / 2, y0, y1, z0, z1))
    for z in range(1, KACHEL_Z):
        y = (j * KACHEL_Z + z) * ZELLE_H
        stege.append(box(x0, x1, y - WAND / 2, y + WAND / 2, z0, z1))
    teil = teil.fuse(stege).cut(Part.makeCompound(schlitze(i, j)))

    # LED-Streifen: von hinten in alle senkrechten Wände eingelassen
    for z in range(KACHEL_Z):
        y = (j * KACHEL_Z + z + 0.5) * ZELLE_H
        teil = teil.cut(box(x0 - 1, x1 + 1, y - STREIFEN_B / 2, y + STREIFEN_B / 2,
                            z1 - STREIFEN_T, z1 + 1))

    zm = z0 + GITTER_H / 2
    fuss, kopf = FEDER_FUSS / 2, FEDER_KOPF / 2
    h = fuss + SPIEL_Z  # halbe Höhe der Nut an der Wand
    ecke = 2.0

    # Feder rechts (läuft in y) und unten (läuft in x)
    if rechts:
        teil = teil.fuse(prisma(
            [V(x1, y0 + ecke, zm - fuss), V(x1 + FEDER_T, y0 + ecke, zm - kopf),
             V(x1 + FEDER_T, y0 + ecke, zm + kopf), V(x1, y0 + ecke, zm + fuss)],
            V(0, y1 - y0 - 2 * ecke, 0)))
    if unten:
        teil = teil.fuse(prisma(
            [V(x0 + ecke, y1, zm - fuss), V(x0 + ecke, y1 + FEDER_T, zm - kopf),
             V(x0 + ecke, y1 + FEDER_T, zm + kopf), V(x0 + ecke, y1, zm + fuss)],
            V(x1 - x0 - 2 * ecke, 0, 0)))

    # Nut links und oben, über die ganze Kante offen
    # Gegenprofil zur Feder, je Seite um SPIEL_Z höher; Nutgrund bei a + tiefe
    tiefe = FEDER_T + SPIEL_T
    if links:
        a = x0 - FUGE
        teil = teil.cut(prisma(
            [V(a, y0 - 1, zm - h), V(a, y0 - 1, zm + h),
             V(a + tiefe, y0 - 1, zm + h - tiefe), V(a + tiefe, y0 - 1, zm - h + tiefe)],
            V(0, y1 - y0 + 2, 0)))
    if oben:
        a = y0 - FUGE
        teil = teil.cut(prisma(
            [V(x0 - 1, a, zm - h), V(x0 - 1, a, zm + h),
             V(x0 - 1, a + tiefe, zm + h - tiefe), V(x0 - 1, a + tiefe, zm - h + tiefe)],
            V(x1 - x0 + 2, 0, 0)))
    return teil.removeSplitter()


def bauen():
    doc = App.newDocument("Wortuhr")
    teile = {}
    for j in range(TEILE_Y):
        for i in range(TEILE_X):
            name = f"kachel_z{j + 1}_s{i + 1}"
            form = kachel(i, j)
            objekt = doc.addObject("Part::Feature", name)
            objekt.Shape = form
            teile[name] = form
    doc.recompute()
    return doc, teile


def netz(form):
    """STL-Netz, für den Druck auf z = 0 abgesenkt."""
    form = form.copy()
    form.translate(V(0, 0, -form.BoundBox.ZMin))
    return MeshPart.meshFromShape(Shape=form, LinearDeflection=0.05, AngularDeflection=0.3)


def exportieren(doc, teile, ordner):
    os.makedirs(ordner, exist_ok=True)
    platte = Mesh.Mesh()
    abstand = 4.0
    breite = KACHEL_S * ZELLE_B + FEDER_T + abstand
    hoehe = KACHEL_Z * ZELLE_H + FEDER_T + abstand
    for n, (name, form) in enumerate(sorted(teile.items())):
        m = netz(form)
        m.write(os.path.join(ordner, name + ".stl"))
        # Sammelplatte: Teile in Spalten nebeneinander
        je_reihe = max(1, int(180 // breite))
        b = form.BoundBox
        m.translate(n % je_reihe * breite - b.XMin, n // je_reihe * hoehe - b.YMin, 0)
        platte.addMesh(m)
    platte.write(os.path.join(ordner, "alle_teile.stl"))
    Part.export(list(doc.Objects), os.path.join(ordner, "zusammenbau.step"))
    doc.saveAs(os.path.join(ordner, "wortuhr.FCStd"))
    return platte


DOC, TEILE = bauen()
ZIEL = os.environ.get("WORTUHR_STL") or os.path.join(
    os.path.dirname(os.path.abspath(globals().get("__file__", "."))), "stl")
PLATTE = exportieren(DOC, TEILE, ZIEL)
App.Console.PrintMessage(
    f"{len(TEILE)} Teile nach {ZIEL}; Sammelplatte "
    f"{PLATTE.BoundBox.XLength:.0f} x {PLATTE.BoundBox.YLength:.0f} mm\n")
