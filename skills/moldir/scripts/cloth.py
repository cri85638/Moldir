#!/usr/bin/env python3
"""Tell what a garment in a picture is made of, by how its threads and its light look.

  python3 picture.py cloth PICTURE x,y[,size] [x,y[,size] ...] [--wear top|tshirt|shirt|sweater|hoodie|blazer|
      dress|skirt|pants|jacket|coat|cape|socks] [--tall PIXELS] [--metres 1.6]

  x,y      the middle of a flat, evenly lit piece of the cloth; size is how many pixels of it to look at
           (128 as usual), without seams, prints or folds if that can be had
  --wear   what the garment is: a sweater is more often knitted than woven
  --tall   how many pixels the whole figure is high, and --metres how tall it is: then threads that are too
           fine for the picture count for nothing

Prints the three likeliest fabrics for `fabric=` with how sure it is. A drawing seldom shows threads: then it
says so, and goes by the garment, its folds and its shine. Needs numpy and pillow.

What it compares with is in cloth.json: how 74 scans of cloth from Poly Haven and ambientCG (both CC0) look in
numbers. No picture of theirs is in it.
"""
import json
import math
import os
import sys

try:
    import numpy as np
    from PIL import Image
except ImportError as e:
    sys.exit(f"ERR {e.name} is missing: pip install numpy pillow")

FABRICS = ("cotton", "linen", "denim", "twill", "wool", "knit", "corduroy", "fleece", "silk", "satin", "velvet", "leather", "jersey", "sweat", "tweed", "suede", "lycra")
SIDE = 96
# How often each garment is made of what: the rest shares what is left.
USUAL = {
    "top": dict(cotton=4, jersey=4, silk=1, knit=1, linen=1, satin=1), "tshirt": dict(jersey=8, cotton=2), "shirt": dict(cotton=7, linen=2, silk=1, denim=1),
    "sweater": dict(knit=8, wool=2, fleece=1), "hoodie": dict(sweat=8, fleece=2, jersey=1), "blazer": dict(wool=5, tweed=3, twill=2, linen=1, velvet=1),
    "dress": dict(cotton=4, silk=2, satin=2, jersey=2, linen=1, velvet=1), "skirt": dict(twill=4, wool=2, denim=2, cotton=2, leather=1, satin=1, tweed=1),
    "pants": dict(twill=4, denim=5, cotton=1, wool=1, corduroy=1, sweat=1, leather=1), "jacket": dict(leather=3, denim=3, satin=2, wool=2, twill=1, suede=1),
    "coat": dict(wool=8, tweed=2, leather=1, twill=1), "cape": dict(wool=6, velvet=2, satin=1), "socks": dict(jersey=6, knit=3, wool=1),
}


def patch(picture, x, y, size):
    """A square of the picture as light (0 to 1, even) and colour, `SIDE` pixels wide."""
    w, h = picture.size
    r = max(8, size // 2)
    x, y = min(max(x, r), w - r), min(max(y, r), h - r)
    a = np.asarray(picture.crop((x - r, y - r, x + r, y + r)).convert("RGB").resize((SIDE, SIDE), Image.LANCZOS if 2 * r > SIDE else Image.BICUBIC), np.float64) / 255
    return a


def blur(z, s):
    """Evened out over `s` pixels, by a Gauss that goes on beyond the edge as a mirror."""
    n = int(3 * s + 1)
    k = np.exp(-0.5 * (np.arange(-n, n + 1) / s) ** 2)
    k /= k.sum()
    for axis in (0, 1):
        p = np.pad(z, [(n, n) if i == axis else (0, 0) for i in (0, 1)], mode="reflect")
        z = np.apply_along_axis(lambda v: np.convolve(v, k, "valid"), axis, p)
    return z


def features(a):
    """What a piece of cloth looks like, in numbers that do not depend on its colour or how bright it is."""
    light = a @ [0.2126, 0.7152, 0.0722]
    z = np.log(light + 0.03)
    broad = blur(z, 14)
    t = z - broad
    grain = float(t.std())
    w = np.hanning(SIDE)[:, None] * np.hanning(SIDE)
    f = np.abs(np.fft.fftshift(np.fft.fft2(t * w))) ** 2
    c = SIDE // 2
    yy, xx = np.mgrid[:SIDE, :SIDE] - c
    r, way = np.hypot(xx, yy), np.arctan2(yy, xx)
    total = f[(r > 1.5) & (r < c)].sum() + 1e-12
    bands = [f[(r >= lo) & (r < hi)].sum() / total for lo, hi in ((1.5, 4), (4, 8), (8, 14), (14, 24), (24, 36), (36, c))]
    # Even weaves have sharp peaks, grid by grid; ribs have them in one direction only.
    ring = (r > 4) & (r < c - 1)
    own = f * ring
    top = np.unravel_index(np.argmax(own), own.shape)
    peak = float(own[max(0, top[0] - 1):top[0] + 2, max(0, top[1] - 1):top[1] + 2].sum() / (own.sum() + 1e-12))
    turn = float(way[top]) % math.pi
    aside = np.abs((way - turn + math.pi / 2) % math.pi - math.pi / 2)
    line = float(own[aside < 0.35].sum() / (own.sum() + 1e-12))
    across = float(own[aside > math.pi / 2 - 0.35].sum() / (own.sum() + 1e-12))
    slant = min(abs(turn - k * math.pi / 2) for k in range(3)) / (math.pi / 4)
    n = (t - t.mean()) / (t.std() + 1e-9)
    hue = a - a.mean(2, keepdims=True)
    mean = a.reshape(-1, 3).mean(0)
    blue = float(np.clip((mean[2] - max(mean[0], 0.9 * mean[1])) / (mean.max() + 0.05), -0.3, 0.6))
    mixed = float(np.linalg.norm(hue.reshape(-1, 3).std(0)))
    return np.array([math.log(grain + 0.004), *[math.log(b + 0.004) for b in bands], 2.2 * math.sqrt(peak), 1.5 * line, 1.5 * across, slant * min(1.0, 4 * peak), 0.5 * np.clip((n ** 3).mean(), -2, 2), 0.35 * np.clip((n ** 4).mean() - 3, -2, 4), 1.4 * blue, 6 * min(mixed, 0.15), 1.2 * float(broad.std())])


def rank(f, wear=None, fine=False):
    """Shares of likelihood of every fabric; `fine` says that threads are too fine to be seen."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "cloth.json")) as g:
        known = json.load(g)
    at, spread = np.array(known["mean"]), np.array(known["spread"])
    score = {}
    for name, row in known["rows"]:
        d = (((f - at) / spread - np.array(row)) ** 2).sum()
        score[name] = max(score.get(name, -1e9), -0.5 * d / known["soft"])
    usual = USUAL.get(wear, {})
    much = 0.15 if fine else 1.0
    s = np.array([score.get(n, -1e9) * much + math.log(usual.get(n, 0.25) if usual else 1.0) for n in FABRICS])
    p = np.exp(s - s.max())
    return dict(zip(FABRICS, p / p.sum()))


def main(args):
    opt, rest, it = {}, [], iter(args)
    for a in it:
        if a.startswith("--"):
            if a[2:] not in ("wear", "tall", "metres"):
                sys.exit(f"ERR no such option: {a}\n\n{__doc__.strip()}")
            opt[a[2:]] = next(it, None) or sys.exit(f"ERR {a} needs a value")
        else:
            rest.append(a)
    if len(rest) < 2 or not os.path.exists(rest[0]):
        sys.exit(__doc__.strip())
    if opt.get("wear") and opt["wear"] not in USUAL:
        sys.exit(f"ERR --wear takes {'|'.join(USUAL)}")
    picture = Image.open(rest[0]).convert("RGB")
    for place in rest[1:]:
        n = [int(float(v)) for v in place.split(",")]
        if len(n) not in (2, 3):
            sys.exit(f"ERR {place}: x,y or x,y,size")
        size = n[2] if len(n) == 3 else 128
        a = patch(picture, n[0], n[1], size)
        f = features(a)
        # Metres of cloth to a pixel of the patch: finer than the threads of a sweater nothing is seen.
        dot = float(opt.get("metres", 1.6)) / float(opt["tall"]) * size / SIDE if opt.get("tall") else None
        plain = math.exp(f[0]) - 0.004 < 0.016 or (dot is not None and dot > 0.0022)
        p = rank(f, opt.get("wear"), plain)
        best = sorted(p.items(), key=lambda e: -e[1])[:3]
        say = "no threads to be seen, so by garment, folds and shine" if plain else "by its threads"
        print(f"{place}: " + ", ".join(f'{n} {100 * v:.0f}%' for n, v in best) + f"  ({say})")
        print(f'   fabric="{best[0][0]}"' + ("   not sure: look at it, or ask" if best[0][1] < 0.45 else ""))


if __name__ == "__main__":
    main(sys.argv[1:])
