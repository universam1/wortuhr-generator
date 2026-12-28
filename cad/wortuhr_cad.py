# Baut Frontkacheln und Lichtgitterkacheln in FreeCAD (>= 0.21) und exportiert STL.
# Die Daten davor (Zellen, Kacheln, Buchstaben) schreibt `wortuhr cad`.
#
# Koordinaten: x nach rechts, y nach unten (Blick von vorn), z von vorn nach hinten.
# So liegt jedes Teil schon richtig auf dem Druckbett: die Front mit der
# Sichtseite unten, das Gitter mit der Papierseite unten. In der FreeCAD-Ansicht
# "von oben" schaut man deshalb auf die Rückseite.
import os

import FreeCAD as App
import Mesh
import MeshPart
import Part
from FreeCAD import Vector as V

# --- Parameter in mm --------------------------------------------------------
FRONT_D = 1.6        # Dicke der Frontplatte, zugleich Breite der 45°-Überlappung
GITTER_H = 18.0      # Tiefe des Lichtgitters (Abstand LED - Papier)
WAND = 1.2           # Stege im Gitter
AUSSENWAND = 1.6     # Rand ohne Nachbarkachel
NUTWAND = 2.4        # Kachelwand mit Nut
FEDERWAND = 1.2      # Kachelwand mit Feder
FUGE = 0.1           # Spalt zwischen zwei Kacheln
FEDER_T = 1.2        # wie weit die Feder vorsteht
FEDER_FUSS = 4.0     # Höhe der Feder an der Wand
FEDER_KOPF = 1.6     # Höhe an der Spitze (45°-Flanken, druckt ohne Stützen)
SPIEL = 0.2          # Luft rundum zwischen Feder und Nut
STREIFEN_B = 10.6    # Aussparung für den LED-Streifen (IP65-Streifen: 12.6)
STREIFEN_T = 0.8     # Tiefe: Platine plus etwas Kleber
ZAPFEN_D = 2.0       # Zapfen an der Front, halten Front und Papier auf dem Gitter
ZAPFEN_H = 2.0
ZAPFEN_SPIEL = 0.15  # je Seite
DOM_D = 4.8          # Verstärkung im Gitter um das Zapfenloch
DOM_H = 5.0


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


def zapfenstellen(i, j):
    """Innere Stegkreuzungen der Kachel."""
    return [((i * KACHEL_S + s) * ZELLE_B, (j * KACHEL_Z + z) * ZELLE_H)
            for s in range(1, KACHEL_S) for z in range(1, KACHEL_Z)]


def schlitze(i, j):
    """Körper aller Buchstabenschlitze einer Kachel."""
    teile = []
    for spalte, zeile, _zeichen, zuege in BUCHSTABEN:
        if spalte // KACHEL_S != i or zeile // KACHEL_Z != j:
            continue
        for zug in zuege:
            for (ax, ay), (bx, by) in zip(zug, zug[1:]):
                a, b = V(ax, ay, -1), V(bx, by, -1)
                quer = V(-(b - a).y, (b - a).x, 0)
                quer.normalize()
                quer *= STRICH / 2
                teile.append(prisma([a + quer, b + quer, b - quer, a - quer],
                                    V(0, 0, FRONT_D + 2)))
            for px, py in zug[1:-1]:  # runde Ecken
                teile.append(Part.makeCylinder(STRICH / 2, FRONT_D + 2, V(px, py, -1)))
    return teile


def front(i, j):
    x0, x1, links, rechts = kante(i, TEILE_X, KACHEL_S, ZELLE_B)
    y0, y1, oben, unten = kante(j, TEILE_Y, KACHEL_Z, ZELLE_H)
    d = FRONT_D
    # An den Fugen läuft die Kante unter 45° nach hinten: die Kacheln überlappen.
    xl, xr = x0 + (d if links else 0), x1 + (d if rechts else 0)
    yo, yu = y0 + (d if oben else 0), y1 + (d if unten else 0)
    gross = 2000
    qx = prisma([V(x0, -gross, 0), V(x1, -gross, 0), V(xr, -gross, d), V(xl, -gross, d)],
                V(0, 2 * gross, 0))
    qy = prisma([V(-gross, y0, 0), V(-gross, y1, 0), V(-gross, yu, d), V(-gross, yo, d)],
                V(2 * gross, 0, 0))
    teil = qx.common(qy).cut(Part.makeCompound(schlitze(i, j)))
    zapfen = []
    for px, py in zapfenstellen(i, j):
        r = ZAPFEN_D / 2
        zapfen.append(Part.makeCylinder(r, ZAPFEN_H - 0.5, V(px, py, d)))
        zapfen.append(Part.makeCone(r, r - 0.5, 0.5, V(px, py, d + ZAPFEN_H - 0.5)))
    if zapfen:
        teil = teil.fuse(zapfen)
    return teil.removeSplitter()


def gitter(i, j):
    x0, x1, links, rechts = kante(i, TEILE_X, KACHEL_S, ZELLE_B)
    y0, y1, oben, unten = kante(j, TEILE_Y, KACHEL_Z, ZELLE_H)
    z0, z1 = FRONT_D, FRONT_D + GITTER_H
    wl = NUTWAND if links else AUSSENWAND
    wo = NUTWAND if oben else AUSSENWAND
    wr = FEDERWAND if rechts else AUSSENWAND
    wu = FEDERWAND if unten else AUSSENWAND

    innen = box(x0 + wl, x1 - wr, y0 + wo, y1 - wu, z0, z1)
    teil = box(x0, x1, y0, y1, z0, z1).cut(innen)
    stege = []
    for s in range(1, KACHEL_S):
        x = (i * KACHEL_S + s) * ZELLE_B
        stege.append(box(x - WAND / 2, x + WAND / 2, y0, y1, z0, z1))
    for z in range(1, KACHEL_Z):
        y = (j * KACHEL_Z + z) * ZELLE_H
        stege.append(box(x0, x1, y - WAND / 2, y + WAND / 2, z0, z1))
    stellen = zapfenstellen(i, j)
    stege += [Part.makeCylinder(DOM_D / 2, DOM_H, V(px, py, z0)) for px, py in stellen]
    teil = teil.fuse(stege)

    for px, py in stellen:
        teil = teil.cut(Part.makeCylinder(ZAPFEN_D / 2 + ZAPFEN_SPIEL, ZAPFEN_H + 0.6,
                                          V(px, py, z0)))

    # LED-Streifen: von hinten in alle senkrechten Wände eingelassen
    for z in range(KACHEL_Z):
        y = (j * KACHEL_Z + z + 0.5) * ZELLE_H
        teil = teil.cut(box(x0 - 1, x1 + 1, y - STREIFEN_B / 2, y + STREIFEN_B / 2,
                            z1 - STREIFEN_T, z1 + 1))

    zm = z0 + GITTER_H / 2
    fuss, kopf, c = FEDER_FUSS / 2, FEDER_KOPF / 2, SPIEL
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
    # Gegenprofil zur Feder, um SPIEL größer; Nutgrund bei a + tiefe
    tiefe = FEDER_T + SPIEL + 0.1
    if links:
        a = x0 - FUGE
        teil = teil.cut(prisma(
            [V(a, y0 - 1, zm - fuss - c - FUGE), V(a, y0 - 1, zm + fuss + c + FUGE),
             V(a + tiefe, y0 - 1, zm + fuss + c + FUGE - tiefe),
             V(a + tiefe, y0 - 1, zm - fuss - c - FUGE + tiefe)],
            V(0, y1 - y0 + 2, 0)))
    if oben:
        a = y0 - FUGE
        teil = teil.cut(prisma(
            [V(x0 - 1, a, zm - fuss - c - FUGE), V(x0 - 1, a, zm + fuss + c + FUGE),
             V(x0 - 1, a + tiefe, zm + fuss + c + FUGE - tiefe),
             V(x0 - 1, a + tiefe, zm - fuss - c - FUGE + tiefe)],
            V(x1 - x0 + 2, 0, 0)))
    return teil.removeSplitter()


def bauen():
    doc = App.newDocument("Wortuhr")
    teile = {}
    for j in range(TEILE_Y):
        for i in range(TEILE_X):
            for art, bau in (("front", front), ("gitter", gitter)):
                name = f"{art}_z{j + 1}_s{i + 1}"
                form = bau(i, j)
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
