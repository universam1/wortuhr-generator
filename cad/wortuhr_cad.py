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


ZEILEN, SPALTEN = len(SCHNITT), len(SCHNITT[0])
NAMEN = sorted({teil for zeile in SCHNITT for teil in zeile})


def teil_bei(s, z):
    return SCHNITT[z][s] if 0 <= s < SPALTEN and 0 <= z < ZEILEN else None


def reihe(teil):
    return (ord(teil) - ord("A")) // TEILE_JE_REIHE


def mit_feder(a, b, senkrecht):
    """Gesteckt wird erst in der Reihe seitlich, dann Reihe an Reihe. Nur Kanten quer
    zur Steckrichtung tragen Feder und Nut; die Zahnflanken stoßen stumpf, sonst
    ließen sich die Zähne nicht ineinanderschieben."""
    return (reihe(a) == reihe(b)) == senkrecht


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


def zellen(teil):
    return [(s, z) for z in range(ZEILEN) for s in range(SPALTEN) if SCHNITT[z][s] == teil]


def wand(teil, s, z, ds, dz):
    """Wandstärke der Zelle (s, z) auf der Seite zum Nachbarn (s + ds, z + dz)."""
    nachbar = teil_bei(s + ds, z + dz)
    if nachbar is None:
        return AUSSENWAND
    if nachbar == teil:
        return WAND / 2
    if not mit_feder(teil, nachbar, ds != 0):
        return FUGE / 2 + WAND
    return FUGE / 2 + (FEDERWAND if ds + dz > 0 else NUTWAND)


def laeufe(kanten):
    """Aneinanderstoßende Einheitskanten zu (Linie, Anfang, Ende) zusammenfassen."""
    ergebnis = []
    for linie, pos in sorted(kanten):
        if ergebnis and ergebnis[-1][0] == linie and ergebnis[-1][2] == pos:
            ergebnis[-1][2] = pos + 1
        else:
            ergebnis.append([linie, pos, pos + 1])
    return ergebnis


def puzzleteil(teil):
    z0, z1 = FRONT_D, FRONT_D + GITTER_H
    eigene = zellen(teil)
    fremde = set()
    koerper, hohl = [], []
    for s, z in eigene:
        x0, x1, y0, y1 = s * ZELLE_B, (s + 1) * ZELLE_B, z * ZELLE_H, (z + 1) * ZELLE_H
        koerper.append(box(x0, x1, y0, y1, 0, z1))
        innen = box(x0 + wand(teil, s, z, -1, 0), x1 - wand(teil, s, z, 1, 0),
                    y0 + wand(teil, s, z, 0, -1), y1 - wand(teil, s, z, 0, 1), z0, z1 + 1)
        ecken = []
        for ds in (-1, 0, 1):
            for dz in (-1, 0, 1):
                nachbar = teil_bei(s + ds, z + dz)
                if nachbar not in (None, teil):
                    fremde.add((s + ds, z + dz))
                    if ds and dz:  # Eckpfosten, wo nur diagonal ein anderes Teil liegt
                        x, y = (x1 if ds > 0 else x0), (y1 if dz > 0 else y0)
                        r = NUTWAND
                        ecken.append(box(x - r, x + r, y - r, y + r, z0 - 1, z1 + 2))
        hohl.append(innen.cut(Part.makeCompound(ecken)) if ecken else innen)

    form = koerper[0].fuse(koerper[1:]).removeSplitter()
    g = FUGE / 2
    form = form.cut(Part.makeCompound(
        [box(s * ZELLE_B - g, (s + 1) * ZELLE_B + g, z * ZELLE_H - g, (z + 1) * ZELLE_H + g,
             -1, z1 + 1) for s, z in sorted(fremde)]))
    form = form.cut(Part.makeCompound(hohl))

    # Kanten mit Feder (Nachbar rechts/unten) und mit Nut (Nachbar links/oben)
    kanten = {}
    for s, z in eigene:
        for ds, dz in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            nachbar = teil_bei(s + ds, z + dz)
            if nachbar in (None, teil) or not mit_feder(teil, nachbar, ds != 0):
                continue
            senkrecht = ds != 0
            linie = s + (ds > 0) if senkrecht else z + (dz > 0)
            kanten.setdefault((senkrecht, ds + dz > 0), []).append((linie, z if senkrecht else s))

    zm = z0 + GITTER_H / 2
    fuss, kopf = FEDER_FUSS / 2, FEDER_KOPF / 2
    h = fuss + SPIEL_Z       # halbe Höhe der Nut an der Wand
    tiefe = FEDER_T + SPIEL_T
    ecke = 2.0
    for (senkrecht, feder), liste in sorted(kanten.items()):
        quer, lang = (ZELLE_B, ZELLE_H) if senkrecht else (ZELLE_H, ZELLE_B)
        for linie, anfang, ende in laeufe(liste):
            a = linie * quer - FUGE / 2          # Stirnfläche auf der Federseite
            if feder:
                von, bis = anfang * lang + ecke, ende * lang - ecke
                profil = [(a, zm - fuss), (a + FEDER_T, zm - kopf),
                          (a + FEDER_T, zm + kopf), (a, zm + fuss)]
            else:
                von, bis = anfang * lang - 0.5, ende * lang + 0.5
                profil = [(a, zm - h), (a, zm + h),
                          (a + tiefe, zm + h - tiefe), (a + tiefe, zm - h + tiefe)]
            if senkrecht:
                p = prisma([V(u, von, w) for u, w in profil], V(0, bis - von, 0))
            else:
                p = prisma([V(von, u, w) for u, w in profil], V(bis - von, 0, 0))
            form = form.fuse(p) if feder else form.cut(p)

    # LED-Streifen: von hinten in alle senkrechten Wände eingelassen
    schnitte = []
    for s, z in eigene:
        y = (z + 0.5) * ZELLE_H
        schnitte.append(box(s * ZELLE_B - 1.5, (s + 1) * ZELLE_B + 1.5,
                            y - STREIFEN_B / 2, y + STREIFEN_B / 2, z1 - STREIFEN_T, z1 + 1))
    for spalte, zeile, _zeichen, zuege, stege in BUCHSTABEN:
        if SCHNITT[zeile][spalte] == teil:
            schnitte += schlitz(zuege, stege)
    return form.cut(Part.makeCompound(schnitte)).removeSplitter()


def bauen():
    doc = App.newDocument("Wortuhr")
    teile = {}
    for teil in NAMEN:
        form = puzzleteil(teil)
        objekt = doc.addObject("Part::Feature", "teil_" + teil)
        objekt.Shape = form
        teile["teil_" + teil] = form
    doc.recompute()
    return doc, teile


def netz(form):
    """STL-Netz, für den Druck auf z = 0 abgesenkt."""
    form = form.copy()
    form.translate(V(0, 0, -form.BoundBox.ZMin))
    return MeshPart.meshFromShape(Shape=form, LinearDeflection=0.05, AngularDeflection=0.3)


# die vier Teile links oben, die an einer Ecke zusammentreffen
PROBE = ["A", "B", chr(ord("A") + TEILE_JE_REIHE), chr(ord("B") + TEILE_JE_REIHE)]


def exportieren(doc, teile, ordner):
    os.makedirs(ordner, exist_ok=True)
    platte = Mesh.Mesh()
    netze = {}
    for name, form in sorted(teile.items()):
        netze[name] = netz(form)
        netze[name].write(os.path.join(ordner, name + ".stl"))
    # Druckplatte mit den vier Probeteilen, 2 x 2
    proben = [netze["teil_" + t].copy() for t in PROBE]
    breite = max(m.BoundBox.XLength for m in proben) + 4
    hoehe = max(m.BoundBox.YLength for m in proben) + 4
    for n, m in enumerate(proben):
        b = m.BoundBox
        m.translate(n % 2 * breite - b.XMin, n // 2 * hoehe - b.YMin, 0)
        platte.addMesh(m)
    platte.write(os.path.join(ordner, "druckplatte_" + "".join(PROBE) + ".stl"))
    Part.export(list(doc.Objects), os.path.join(ordner, "zusammenbau.step"))
    doc.saveAs(os.path.join(ordner, "wortuhr.FCStd"))
    return platte


DOC, TEILE = bauen()
ZIEL = os.environ.get("WORTUHR_STL") or os.path.join(
    os.path.dirname(os.path.abspath(globals().get("__file__", "."))), "stl")
PLATTE = exportieren(DOC, TEILE, ZIEL)
App.Console.PrintMessage(
    f"{len(TEILE)} Teile nach {ZIEL}; Probeplatte "
    f"{PLATTE.BoundBox.XLength:.0f} x {PLATTE.BoundBox.YLength:.0f} mm\n")
