"""Hace cloth.json, el muestrario con que cloth.py reconoce telas, de los escaneos de Poly Haven y ambientCG (CC0), y mide cuanto acierta.

    python3 -I aprende.py CARPETA_CON_ESCANEOS cloth.json [CARPETA_ACG]

El acierto se mide dejando fuera cada vez un escaneo entero: con telas que no ha visto.
"""
import json, os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../skills/sculta-anime/scripts"))
from cloth import features, patch, FABRICS, SIDE

DE = {
    "stretch_poplin": "cotton", "gingham_check": None, "book_pattern": "cotton", "rough_linen": "linen", "hessian_230": "linen", "hessian_380": "linen",
    "denim_fabric": "denim", "denim_fabric_03": "denim", "denim_fabric_04": "denim", "denim_fabric_05": "denim", "denim_fabric_06": "denim", "denmin_fabric_02": "denim",
    "terlenka": "twill", "caban": "wool", "knitted_fleece": "knit", "ribbed_corduroy": "corduroy", "polar_fleece": "fleece", "curly_teddy_natural": "fleece", "terry_cloth": "fleece",
    "crepe_georgette": "silk", "crepe_satin": "satin", "velour_velvet": "velvet", "leather_white": "leather", "brown_leather": "leather", "fabric_leather_01": "leather", "fabric_leather_02": "leather",
    "cotton_jersey": "jersey", "jogging_melange": "sweat", "jersey_melange": "sweat", "poly_wool_herringbone": "tweed", "wool_boucle": "tweed", "scuba_suede": "suede", "bi_stretch": "lycra",
}
# Milimetros que mide cada escaneo y anchos de trozo que se miran, como quedan en fotos de cerca y de lejos.
MM = {"denim_fabric": 100, "denmin_fabric_02": 100, "brown_leather": 400, "fabric_leather_01": 400, "fabric_leather_02": 500, "wool_boucle": 330, "terry_cloth": 365, "curly_teddy_natural": 334}
ANCHOS = (14, 24, 40, 70)
ACG = {**dict.fromkeys("Fabric016 Fabric017 Fabric018 Fabric019 Fabric068 Fabric085".split(), "knit"), **dict.fromkeys("Fabric003 Fabric069 Fabric077".split(), "denim"),
       **dict.fromkeys("Fabric001 Fabric030 Fabric032 Fabric035 Fabric036 Fabric037 Fabric038 Fabric039 Fabric040 Fabric042 Fabric061 Fabric064 Fabric066 Fabric087".split(), "linen"), "Fabric067": "cotton", "Fabric044": "tweed", "Fabric034": "wool", "Fabric043": "wool", "Fabric084": "fleece", "Fabric070": "lycra",
       **{f"Leather0{n}": "leather" for n in "01 02 03 05 12 14 16 20 23 25 26 28 30 37".split()}}
# Lo que a simple vista tampoco se distingue de cerca cuenta como lo mismo al medir.
FAMILIA = {"cotton": "tejido", "linen": "tejido", "twill": "sarga", "denim": "sarga", "tweed": "lana", "wool": "lana", "fleece": "lana", "suede": "pelo", "velvet": "pelo", "silk": "liso", "satin": "liso", "lycra": "liso", "jersey": "liso"}


def trozos(im, mm, anchos, n, azar):
    k = im.width / mm
    for a in anchos:
        s = int(a * k)
        if s > im.width: continue
        for _ in range(n):
            x, y = azar.integers(s // 2, max(s // 2 + 1, im.width - s // 2)), azar.integers(s // 2, max(s // 2 + 1, im.height - s // 2))
            yield a, features(patch(im, int(x), int(y), s))


def main():
    azar = np.random.default_rng(4); todo = []
    for foto, tela in DE.items():
        p = f"{sys.argv[1]}/{foto}/Diffuse.jpg"
        if not tela or not os.path.exists(p): continue
        im = Image.open(p).convert("RGB")
        for a, f in trozos(im, MM.get(foto, 270), ANCHOS, 6, azar): todo.append((foto, tela, a, f))
    for foto, tela in ACG.items() if len(sys.argv) > 3 else ():
        im = Image.open(f"{sys.argv[3]}/{foto}.jpg").convert("RGB")
        for a, f in trozos(im, 1000, (170, 300, 500, 800), 6, azar): todo.append((foto, tela, dict(zip((170, 300, 500, 800), ANCHOS))[a], f))
    X = np.array([t[3] for t in todo]); mean, spread = X.mean(0), X.std(0) + 0.05; Z = (X - mean) / spread
    def filas(menos=None):
        out = []
        for foto in {t[0] for t in todo} - {menos}:
            for a in ANCHOS:
                i = [k for k, t in enumerate(todo) if t[0] == foto and t[2] == a]
                if i: out.append((todo[i[0]][1], Z[i].mean(0)))
        return out
    def mejor(z, fs):
        s = {}
        for n, r in fs: d = -((z - r) ** 2).sum(); s[n] = max(s.get(n, -1e9), d)
        return sorted(s, key=lambda n: -s[n])
    fam = lambda n: FAMILIA.get(n, n)
    many = {n: len({t[0] for t in todo if t[1] == n}) for n in FABRICS}; por = {}
    for foto in sorted({t[0] for t in todo if many[t[1]] > 1}):
        fs, tela = filas(foto), next(t[1] for t in todo if t[0] == foto); r = [mejor(Z[k], fs) for k, t in enumerate(todo) if t[0] == foto]; e = por.setdefault(tela, [0, 0, 0, 0])
        e[0] += len(r); e[1] += sum(x[0] == tela for x in r); e[2] += sum(fam(x[0]) == fam(tela) for x in r); e[3] += sum(tela in x[:3] for x in r)
    for tela, (n, a, b, c) in por.items(): print(f"  {tela:9} {many[tela]:2} escaneos: {100*a/n:3.0f} % exacta, {100*b/n:3.0f} % de su familia, {100*c/n:3.0f} % entre las tres")
    n, a, b, c = (sum(e[k] for e in por.values()) for k in range(4)); print(f"escaneos que no ha visto, {len({t[0] for t in todo if many[t[1]] > 1})}: {100*a/n:.0f} % exacta, {100*b/n:.0f} % de su familia, {100*c/n:.0f} % entre las tres")
    fs = filas()
    json.dump({"mean": [round(v, 3) for v in mean], "spread": [round(v, 3) for v in spread], "soft": 2.2, "rows": [[n, [round(float(v), 2) for v in r]] for n, r in sorted(fs, key=lambda f: f[0])]}, open(sys.argv[2], "w"), separators=(",", ":"))


main()
