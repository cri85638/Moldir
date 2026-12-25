"""Repara tramos del baile en los que el capturador perdio los brazos (ella da la espalda) y los paso por el pecho.
Uso: python3 tramos.py ../../extras/anime-editor/dance.json
Entre el primer y el ultimo cuadro de cada tramo los brazos van de una postura a la otra, con salida y llegada suaves.
Se puede repetir: los extremos no cambian."""
import json, sys
import numpy as np

TRAMOS = [("left", 340, 346), ("left", 347, 357), ("right", 347, 356)]  # lado, primer cuadro bueno, siguiente bueno
p = sys.argv[1]; d = json.load(open(p)); N = len(d["bones"]); T = np.array(d["turn"], float).reshape(-1, N, 4) / 10000
def entre(a, b, t):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); c = a @ b
    if c < 0: b, c = -b, -c
    if c > 0.9995: q = a + (b - a) * t
    else: w = np.arccos(c); q = (np.sin((1 - t) * w) * a + np.sin(t * w) * b) / np.sin(w)
    return q / np.linalg.norm(q)
for lado, a, b in TRAMOS:
    for h in ("Shoulder", "UpperArm", "LowerArm", "Hand"):
        i = d["bones"].index(lado + h); A, B = T[a, i].copy(), T[b, i].copy()
        for f in range(a + 1, b):
            t = (f - a) / (b - a); q = entre(A, B, t * t * (3 - 2 * t) * 0.5 + t * 0.5); T[f, i] = q if q @ T[f - 1, i] >= 0 else -q
        for f in range(b, len(T)):  # el signo sigue al del cuadro anterior: dance.js mezcla cuadros vecinos
            if T[f, i] @ T[f - 1, i] < 0: T[f, i] = -T[f, i]
d["turn"] = np.round(T * 10000).astype(int).ravel().tolist(); json.dump(d, open(p, "w"), separators=(",", ":"))
