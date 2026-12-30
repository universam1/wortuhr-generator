# Vorschau aus den STL (Front, Steckplan, schräg von hinten): python3 cad/vorschau.py STL-ORDNER
import sys, glob, os
import numpy as np, matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.collections import PolyCollection
d = sys.argv[1]
def stl(p):
    t = np.dtype([("n","<f4",3),("v","<f4",(3,3)),("a","<u2")])
    return np.fromfile(p, dtype=t, offset=84)["v"].astype(float)
namen = sorted(os.path.basename(p)[:-4] for p in glob.glob(f"{d}/[tr]*_*.stl"))
teile = {n: stl(f"{d}/{n}.stl") for n in namen}
alle = np.concatenate([v.reshape(-1,3) for v in teile.values()])
B, H, T = alle.max(0) - alle.min(0)
pal = plt.get_cmap("tab20")
farbe = {n: np.array(pal((i*3) % 20)[:3]) for i,n in enumerate(namen)}
def zeichne(ax, netze, richtung=(0,0,1), oben=(0,1,0), vorn=False):
    w = np.array(richtung,float); w /= np.linalg.norm(w)
    r = np.cross(oben, w); r /= np.linalg.norm(r); u = np.cross(w, r)
    licht = np.array([-0.4,0.5,0.75]); licht /= np.linalg.norm(licht)
    polys, farben, tiefe = [], [], []
    for v, c in netze:
        n = np.cross(v[:,1]-v[:,0], v[:,2]-v[:,0]); n /= np.linalg.norm(n,axis=1)[:,None] + 1e-12
        sicht = (n[:,2] < -0.9) & (v[:,:,2].max(1) < 0.01) if vorn else n @ w > 0.02
        q = v[sicht]
        hell = np.ones(len(q)) if vorn else 0.35 + 0.5*np.clip(n[sicht]@licht,0,1) + 0.15*q[:,:,2].mean(1)/T
        polys += list(np.stack([q@r, q@u], axis=2)); farben += list(np.clip(c*hell[:,None],0,1)); tiefe += list((q@w).mean(1))
    o = np.argsort(tiefe)
    ax.add_collection(PolyCollection([polys[i] for i in o], facecolors=[farben[i] for i in o], edgecolors="face", linewidths=0.2))
    ax.autoscale(); ax.set_aspect("equal"); ax.axis("off")
grau = np.array((0.36,0.39,0.45))
fig, ax = plt.subplots(3,1,figsize=(11,11*H/B*3+2))
zeichne(ax[0], [(teile[n],farbe[n]*0.35+grau*0.65) for n in namen], richtung=(0,0,-1), oben=(0,-1,0), vorn=True)
ax[0].set_title(f"Von vorn: {B:.0f} x {H:.0f} mm", fontsize=16)
zeichne(ax[1], [(teile[n],farbe[n]) for n in namen])
for n in namen:
    m = teile[n].reshape(-1,3); c = (m.min(0)+m.max(0))/2
    ax[1].text(c[0], c[1], n.split("_")[1].lstrip("0"), ha="center", va="center", fontsize=18, weight="bold",
               bbox=dict(fc="white", ec="none", alpha=0.8))
ax[1].set_title("Rückseite oben (so wird gesteckt): Front Buchstaben, Rand Zahlen", fontsize=16)
zeichne(ax[2], [(teile[n],farbe[n]) for n in namen], richtung=(0.25,-0.6,0.75))
ax[2].set_title(f"Schräg von hinten: {T:.0f} mm tief", fontsize=16)
fig.tight_layout(); fig.savefig(f"{d}/vorschau.png", dpi=100)
