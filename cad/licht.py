# Monte-Carlo der Ausleuchtung (doppeltes Raster): 2 Lambert-LEDs, diffuse Wände, nur Buchstabenflächen.
# Aufruf: python3 cad/licht.py MAKRO.FCMacro BILD.png
import sys, numpy as np, matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.path import Path

macro, out = sys.argv[1], sys.argv[2]
ns = {}
exec(open(macro, encoding="utf-8").read().split("# Baut die Front-Puzzleteile")[0], ns)
CW, CH = ns["ZELLE_B"], ns["ZELLE_H"]
W, H = CW - 1.2, CH - 1.2            # Innenmaß zwischen den Stegen
RES = 0.5
nx, ny = int(W / RES), int(H / RES)
xs = (np.arange(nx) + 0.5) * W / nx - W / 2
ys = (np.arange(ny) + 0.5) * H / ny - H / 2
gx, gy = np.meshgrid(xs, ys)
pts = np.c_[gx.ravel(), gy.ravel()]

masken = {}
for col, row, c, zuege, stege in ns["BUCHSTABEN"]:
    if c in masken:
        continue
    mx, my = (col + 0.5) * CW, (row + 0.5) * CH
    wind = np.zeros(len(pts), int)
    for z in zuege:
        p = np.array(z) - (mx, my)
        fl = np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])
        wind += Path(p).contains_points(pts) * (1 if fl > 0 else -1)
    m = wind != 0
    for x, y, b, h in stege:
        m &= ~((pts[:, 0] >= x - mx) & (pts[:, 0] < x - mx + b) & (pts[:, 1] >= y - my) & (pts[:, 1] < y - my + h))
    masken[c] = m.reshape(ny, nx)
anzahl = {}
for *_, c, _z, _s in ns["BUCHSTABEN"]:
    anzahl[c] = anzahl.get(c, 0) + 1

rng = np.random.default_rng(1)
def lambert(n, achse, vz):
    r1, r2 = rng.random(n), 2 * np.pi * rng.random(n)
    v = np.empty((n, 3)); o = [i for i in range(3) if i != achse]
    v[:, o[0]] = np.sqrt(r1) * np.cos(r2); v[:, o[1]] = np.sqrt(r1) * np.sin(r2); v[:, achse] = vz * np.sqrt(1 - r1)
    return v

def feld(d, wand, papier, n=2_000_000, runden=4):
    lo, hi = np.array([-W / 2, -H / 2, 0.0]), np.array([W / 2, H / 2, d])
    bild = np.zeros((ny, nx))
    for _ in range(runden):
        p = np.zeros((n, 3))
        r, a = 2.0 * np.sqrt(rng.random(n)), 2 * np.pi * rng.random(n)   # Leuchtfläche 4 mm rund
        p[:, 0] = r * np.cos(a); p[:, 1] = r * np.sin(a) + rng.choice([-1000 / 120, 1000 / 120], n)
        v = lambert(n, 2, 1)
        for _b in range(15):
            if not len(p):
                break
            with np.errstate(divide="ignore", invalid="ignore"):
                t = np.where(v > 0, (hi - p) / v, np.where(v < 0, (lo - p) / v, np.inf))
            ax = t.argmin(1); p = p + v * t[np.arange(len(p)), ax][:, None]
            vorn = (ax == 2) & (v[:, 2] > 0); hinten = (ax == 2) & ~vorn
            bild += np.histogram2d(p[vorn, 1], p[vorn, 0], bins=(ny, nx), range=[[-H/2, H/2], [-W/2, W/2]])[0]
            # hinten: nur die 10 mm breite Platine wirft zurück, daneben ist offen
            rho = np.where(vorn, papier, np.where(hinten, np.where(np.abs(p[:, 0]) < 5, 0.5, 0.0), wand))
            bleibt = rng.random(len(p)) < rho
            p, v, ax = p[bleibt], v[bleibt], ax[bleibt]
            neu = np.empty_like(v)
            for achse in range(3):
                for vz in (-1, 1):
                    m = (ax == achse) & (np.sign(v[:, achse]) == vz)
                    neu[m] = lambert(m.sum(), achse, -vz)
            v = neu
    bild = (bild + bild[::-1] + bild[:, ::-1] + bild[::-1, ::-1]) / 4   # Zelle ist spiegelsymmetrisch
    return bild

def mass(bild):
    w = {c: np.percentile(bild[m], 5) / np.percentile(bild[m], 95) for c, m in masken.items()}
    mittel = sum(w[c] * anzahl[c] for c in w) / sum(anzahl.values())
    schlecht = min(w, key=w.get)
    return mittel, w[schlecht], schlecht

D = [6, 8, 10, 11, 12, 14, 16, 18, 20]
FAELLE = [("weiße Wände", 0.8, 0.0, "#257de0"), ("weiße Wände + Papier wirft 40 % zurück", 0.8, 0.4, "#f47230"),
          ("schwarze Wände", 0.08, 0.0, "#00b894")]
erg, bilder = {}, {}
for name, wand, papier, _ in FAELLE:
    print(name)
    erg[name] = []
    for d in D:
        b = feld(d, wand, papier)
        m, s, c = mass(b)
        erg[name].append((m, s))
        if name == "weiße Wände":
            bilder[d] = b
        print(f"  d={d:2d} mm  Mittel {m:.2f}  schlechtester {c} {s:.2f}", flush=True)

fig = plt.figure(figsize=(10, 9), facecolor="#fcfcfb")
gs = fig.add_gridspec(2, 4, height_ratios=[1.3, 1])
ax = fig.add_subplot(gs[0, :], facecolor="#fcfcfb")
for name, _w, _p, farbe in FAELLE:
    ax.plot(D, [100 * m for m, _ in erg[name]], color=farbe, lw=2, marker="o", ms=6, label=name)
    ax.annotate(f"{100 * erg[name][-1][0]:.0f} %", (D[-1], 100 * erg[name][-1][0]), textcoords="offset points",
                xytext=(8, -3), color="#333")
ax.set(xlabel="Abstand LED-Fläche bis Papier (mm)", ylim=(0, 100), xticks=D, xlim=(5.5, 21.5))
ax.set_title("Gleichmäßigkeit auf den Buchstabenflächen (dunkel / hell, P5/P95)", color="#111")
ax.grid(axis="y", color="#e5e5e2"); ax.spines[["top", "right"]].set_visible(False)
ax.legend(frameon=False, loc="upper left")
for k, d in enumerate([8, 11, 14, 18]):
    a = fig.add_subplot(gs[1, k])
    bild = bilder[d] / np.percentile(bilder[d][masken["W"]], 95)
    a.imshow(np.where(masken["W"], np.clip(bild, 0, 1), np.nan), cmap="gray", vmin=0, vmax=1)
    a.set_facecolor("#c8c8c4"); a.set_xticks([]); a.set_yticks([])
    a.set_title(f"W bei {d} mm", color="#111")
fig.text(0.5, 0.01, "Simuliert (Monte-Carlo). Unten: Helligkeit im Buchstaben W, weiße Wände. Ohne Streuung im Papier.",
         ha="center", color="#555")
fig.tight_layout(rect=(0, 0.03, 1, 1))
fig.savefig(out, dpi=110)
