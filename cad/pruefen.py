import itertools
exec(open("testdruck.FCMacro",encoding="utf-8").read().split("DOC, TEILE = bauen()")[0], globals())
doc, teile = bauen()
T = {n[-1]: f for n, f in teile.items()}
for n, f in sorted(T.items()):
    b=f.BoundBox; m=netz(f)
    print(n, f.isValid(), len(f.Solids), m.isSolid(), m.hasSelfIntersections(), f"{b.XLength:.0f}x{b.YLength:.0f}x{b.ZLength:.1f}")
print("Überschneidung", [(a,b) for a,b in itertools.combinations(sorted(T),2) if T[a].common(T[b]).Volume>1e-3])
def verschoben(f, v):
    g=f.copy(); g.translate(v); return g
namen=sorted(T); bad=[]
reihen=[namen[r*TEILE_JE_REIHE:(r+1)*TEILE_JE_REIHE] for r in range(len(namen)//TEILE_JE_REIHE)]
for r in reihen:
    for k in range(1,len(r)):
        links=Part.makeCompound([T[n] for n in r[:k]])
        for d in (0.6,1.2,3,8,20,40):
            v=verschoben(T[r[k]],V(d,0,0)).common(links).Volume
            if v>1e-3: bad.append((r[k],d,round(v,3)))
for k in range(1,len(reihen)):
    oben=Part.makeCompound([T[n] for r in reihen[:k] for n in r])
    for d in (0.6,1.2,3,8,20,40):
        v=Part.makeCompound([verschoben(T[n],V(0,d,0)) for n in reihen[k]]).common(oben).Volume
        if v>1e-3: bad.append(("Reihe",k,d,round(v,3)))
print("Steckweg blockiert:", bad or "nein")
# Zahnflanken beim Stecken in Reihen: Anzahl Federkanten je Fuge
