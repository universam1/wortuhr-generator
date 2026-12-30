# Baut die Front-Puzzleteile (Front und Lichtgitter in einem Teil) und den hohlen Rand
# für die Elektronik in FreeCAD und exportiert STL.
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
GITTER_H = globals().get("GITTER_H", 7.0)  # Tiefe des Lichtgitters (`--gitter`)
SENKRECHT = globals().get("SENKRECHT", False)  # LED-Streifen senkrecht (`--senkrecht`)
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
STREIFEN_T = globals().get("STREIFEN_T", 1.4)  # Tiefe: Platine, Kleber und Lötpunkte
RAND = 80.0          # Breite des Rands rundherum
RAND_T = globals().get("RAND_T", 25.0)  # Tiefe des Rands samt Front (hinten offen, Platz für die Elektronik)
RAND_WAND = 2.0      # Außenwand des Rands
RAND_STEG = max(10.0, FRONT_D + GITTER_H / 2 + 4)  # Höhe der Stoßwände zwischen Randteilen (darüber laufen die Kabel)
KABEL_B, KABEL_T = 14.0, 10.0  # Kabeldurchlass unten in der Außenwand, von hinten offen
BETT = 190.0         # größte erlaubte Kantenlänge eines Teils


def box(x0, x1, y0, y1, z0, z1):
    return Part.makeBox(x1 - x0, y1 - y0, z1 - z0, V(x0, y0, z0))


def prisma(punkte, richtung):
    flaeche = Part.Face(Part.makePolygon(punkte + [punkte[0]]))
    return flaeche.extrude(richtung)


# SCHNITT umfasst Front und Rand: RAND_ZELLEN Zellen je Seite gehören zum Rand.
# Großbuchstaben sind Front-Teile (ihre Finger reichen auch in den Rand), Kleinbuchstaben Randteile.
# Gesteckt wird erst jede Reihe seitlich, dann Reihe an Reihe.


def raender(n, zelle):
    r = RAND / RAND_ZELLEN
    innen = [RAND + i * zelle for i in range(n + 1)]
    return ([i * r for i in range(RAND_ZELLEN)] + innen
            + [innen[-1] + (i + 1) * r for i in range(RAND_ZELLEN)])


ZEILEN, SPALTEN = len(SCHNITT), len(SCHNITT[0])
X = raender(SPALTEN - 2 * RAND_ZELLEN, ZELLE_B)
Y = raender(ZEILEN - 2 * RAND_ZELLEN, ZELLE_H)
NAMEN = sorted({teil for zeile in SCHNITT for teil in zeile})


def ist_rand(teil):
    return teil.islower()


def teilname(teil):
    return f"rand_{ord(teil) - ord('a') + 1:02d}" if ist_rand(teil) else "teil_" + teil


def mit_streifen(s, z):
    """Liegt die Zelle in einer Zeile bzw. Spalte mit LED-Streifen?"""
    i, n = (s, SPALTEN) if SENKRECHT else (z, ZEILEN)
    return RAND_ZELLEN <= i < n - RAND_ZELLEN


def teil_bei(s, z):
    return SCHNITT[z][s] if 0 <= s < SPALTEN and 0 <= z < ZEILEN else None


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
        return RAND_WAND if ist_rand(teil) else AUSSENWAND
    if nachbar == teil:
        return 0 if ist_rand(teil) else WAND / 2  # der Rand ist innen durchgehend hohl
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


def durchlaesse(eigene, teil):
    """Randteile: Fugenwände nur so hoch wie nötig, damit der Hohlraum durchgeht."""
    innen = box(RAND_WAND, X[-1] - RAND_WAND, RAND_WAND, Y[-1] - RAND_WAND, -1, RAND_T + 2)
    d, schnitte = NUTWAND + FUGE, []
    for s, z in eigene:
        for ds, dz in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            nachbar = teil_bei(s + ds, z + dz)
            if nachbar in (None, teil):
                continue
            h = RAND_STEG if ist_rand(nachbar) else FRONT_D + GITTER_H
            if ds:
                x = X[s + (ds > 0)]
                schnitte.append(box(x - d, x + d, Y[z], Y[z + 1], h, RAND_T + 1))
            else:
                y = Y[z + (dz > 0)]
                schnitte.append(box(X[s], X[s + 1], y - d, y + d, h, RAND_T + 1))
            # Schlitz für das Ende des LED-Streifens
            if bool(dz) == SENKRECHT and not ist_rand(nachbar) and mit_streifen(s, z):
                z_ab = FRONT_D + GITTER_H - STREIFEN_T
                if SENKRECHT:
                    m = (X[s] + X[s + 1]) / 2
                    schnitte.append(box(m - STREIFEN_B / 2, m + STREIFEN_B / 2, y - d, y + d, z_ab, RAND_T + 1))
                else:
                    m = (Y[z] + Y[z + 1]) / 2
                    schnitte.append(box(x - d, x + d, m - STREIFEN_B / 2, m + STREIFEN_B / 2, z_ab, RAND_T + 1))
    schnitte = [c.common(innen) for c in schnitte]
    mitte = X[-1] / 2
    schnitte.append(box(mitte - KABEL_B / 2, mitte + KABEL_B / 2, Y[-1] - RAND_WAND - 1,
                        Y[-1] + 1, RAND_T - KABEL_T, RAND_T + 1))
    return schnitte


def puzzleteil(teil):
    rand = ist_rand(teil)
    z0, z1 = FRONT_D, FRONT_D + GITTER_H
    hoch = RAND_T if rand else z1
    eigene = zellen(teil)
    fremde = set()
    koerper, hohl = [], []
    for s, z in eigene:
        x0, x1, y0, y1 = X[s], X[s + 1], Y[z], Y[z + 1]
        koerper.append(box(x0, x1, y0, y1, 0, hoch))
        innen = box(x0 + wand(teil, s, z, -1, 0), x1 - wand(teil, s, z, 1, 0),
                    y0 + wand(teil, s, z, 0, -1), y1 - wand(teil, s, z, 0, 1), z0, hoch + 1)
        ecken = []
        for ds in (-1, 0, 1):
            for dz in (-1, 0, 1):
                nachbar = teil_bei(s + ds, z + dz)
                if nachbar not in (None, teil):
                    fremde.add((s + ds, z + dz))
                    if ds and dz:  # Eckpfosten, wo nur diagonal ein anderes Teil liegt
                        x, y = (x1 if ds > 0 else x0), (y1 if dz > 0 else y0)
                        r = NUTWAND
                        ecken.append(box(x - r, x + r, y - r, y + r, z0 - 1, hoch + 2))
        hohl.append(innen.cut(Part.makeCompound(ecken)) if ecken else innen)

    form = koerper[0].fuse(koerper[1:]).removeSplitter() if len(koerper) > 1 else koerper[0]
    g = FUGE / 2
    form = form.cut(Part.makeCompound(
        [box(X[s] - g, X[s + 1] + g, Y[z] - g, Y[z + 1] + g, -1, RAND_T + 1)
         for s, z in sorted(fremde)]))
    for h in hohl:
        form = form.cut(h)
    if rand:
        for c in durchlaesse(eigene, teil):
            form = form.cut(c)

    # Kanten mit Feder (Nachbar rechts/unten) und mit Nut (Nachbar links/oben). An den
    # Zahnflanken längs der Steckrichtung gleitet die Feder durch die offene Nut.
    kanten = {}
    for s, z in eigene:
        for ds, dz in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            nachbar = teil_bei(s + ds, z + dz)
            if nachbar in (None, teil):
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
        quer, lang = (X, Y) if senkrecht else (Y, X)
        for linie, anfang, ende in laeufe(liste):
            a = quer[linie] - FUGE / 2          # Stirnfläche auf der Federseite
            if feder:
                von, bis = lang[anfang] + ecke, lang[ende] - ecke
                profil = [(a, zm - fuss), (a + FEDER_T, zm - kopf),
                          (a + FEDER_T, zm + kopf), (a, zm + fuss)]
            else:
                von, bis = lang[anfang] - 0.5, lang[ende] + 0.5
                profil = [(a, zm - h), (a, zm + h),
                          (a + tiefe, zm + h - tiefe), (a + tiefe, zm - h + tiefe)]
            if senkrecht:
                p = prisma([V(u, von, w) for u, w in profil], V(0, bis - von, 0))
            else:
                p = prisma([V(von, u, w) for u, w in profil], V(bis - von, 0, 0))
            form = form.fuse(p) if feder else form.cut(p)

    if rand:
        return form.removeSplitter()
    # LED-Streifen: von hinten in alle Wände quer zum Streifen eingelassen
    schnitte = []
    for s, z in eigene:
        if not mit_streifen(s, z):
            continue
        if SENKRECHT:
            m = (X[s] + X[s + 1]) / 2
            schnitte.append(box(m - STREIFEN_B / 2, m + STREIFEN_B / 2,
                                Y[z] - 1.5, Y[z + 1] + 1.5, z1 - STREIFEN_T, z1 + 1))
        else:
            m = (Y[z] + Y[z + 1]) / 2
            schnitte.append(box(X[s] - 1.5, X[s + 1] + 1.5,
                                m - STREIFEN_B / 2, m + STREIFEN_B / 2, z1 - STREIFEN_T, z1 + 1))
    for spalte, zeile, _zeichen, zuege, stege in BUCHSTABEN:
        if SCHNITT[zeile + RAND_ZELLEN][spalte + RAND_ZELLEN] == teil:
            for koerperchen in schlitz(zuege, stege):
                koerperchen.translate(V(RAND, RAND, 0))
                schnitte.append(koerperchen)
    return form.cut(Part.makeCompound(schnitte)).removeSplitter()


def bauen():
    doc = App.newDocument("Wortuhr")
    teile = {}
    for teil in NAMEN:
        form = puzzleteil(teil)
        name = teilname(teil)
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
    for name, form in sorted(teile.items()):
        b = form.BoundBox
        assert max(b.XLength, b.YLength) < BETT, f"{name} passt nicht aufs Druckbett"
        netz(form).write(os.path.join(ordner, name + ".stl"))
    Part.export(list(doc.Objects), os.path.join(ordner, "zusammenbau.step"))
    doc.saveAs(os.path.join(ordner, "wortuhr.FCStd"))


DOC, TEILE = bauen()
ZIEL = os.environ.get("WORTUHR_STL") or os.path.join(
    os.path.dirname(os.path.abspath(globals().get("__file__", "."))), "stl")
exportieren(DOC, TEILE, ZIEL)
App.Console.PrintMessage(
    f"{len(TEILE)} Teile nach {ZIEL}; Uhr {X[-1]:.0f} x {Y[-1]:.0f} x {RAND_T:.0f} mm\n")
