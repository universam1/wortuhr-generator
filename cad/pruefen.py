# Aus cad/: freecadcmd pruefen.py - jedes Teil 1 Körper, keine Überschneidung, Steckweg frei.
import itertools, os
exec(open(os.environ.get("WORTUHR_MAKRO","testdruck.FCMacro"),encoding="utf-8").read().split("DOC, TEILE = bauen()")[0], globals())
doc, teile = bauen()
T = {t: teile[teilname(t)] for t in NAMEN}
for n, f in sorted(T.items()):
    b=f.BoundBox; m=netz(f)
    print(n, f.isValid(), len(f.Solids), m.isSolid(), m.hasSelfIntersections(), f"{b.XLength:.0f}x{b.YLength:.0f}x{b.ZLength:.1f}")
nah = lambda a, b: a.BoundBox.intersect(b.BoundBox)
print("Überschneidung", [(a,b) for a,b in itertools.combinations(sorted(T),2) if nah(T[a],T[b]) and T[a].common(T[b]).Volume>1e-3])
WEGE=[0.2,0.6,1.2]+list(range(2,41))+[60,90,130,180]
bad=[]
def stecken(neu, liegt, richtung):
    """Teile `neu` kommen aus `richtung` (dx, dy) an ihren Platz neben `liegt`."""
    for n in neu:
        for d in WEGE:
            g=T[n].copy(); g.translate(V(richtung[0]*d,richtung[1]*d,0))
            for m in liegt:
                if nah(g,T[m]):
                    v=g.common(T[m]).Volume
                    if v>1e-3: bad.append((n,m,d,round(v,3)))
for r in REIHEN:
    for k in range(1,len(r)): stecken([r[k]], list(r[:k]), (1,0))
for k in range(1,len(REIHEN)):
    stecken(list(REIHEN[k]), list("".join(REIHEN[:k])), (0,1))
print("Steckweg blockiert:", bad or "nein")
# an jeder Fugenkante muss eine Feder sitzen
zm=FRONT_D+GITTER_H/2; fugen=0; ohne=[]
for z in range(ZEILEN):
    for s in range(SPALTEN):
        for ds,dz in ((1,0),(0,1)):
            a,b=SCHNITT[z][s],teil_bei(s+ds,z+dz)
            if b in (None,a): continue
            p=V(X[s+1]+0.3,(Y[z]+Y[z+1])/2,zm) if ds else V((X[s]+X[s+1])/2,Y[z+1]+0.3,zm)
            fugen+=1
            if not T[a].isInside(p,1e-6,True): ohne.append((a,b,s,z))
print("Fugenkanten", fugen, "ohne Feder:", ohne or "keine")
