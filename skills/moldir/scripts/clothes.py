#!/usr/bin/env python3
"""Make clothes after a picture: measures neckline, sleeves, hems and colours, and copies what is drawn
on the cloth.

  python3 picture.py clothes PICTURE --chin x,y --shoulders x,y x,y --belt x,y --top WORD --bottom WORD
      [--who girl|boy|woman|man] [--box x,y,w,h] [--crotch x,y] [--knee x,y] [--sole x,y]
      [--arm x,y x,y x,y] [--hem x,y x,y] [--leg x,y x,y x,y] [--feet x,y] [--shoes WORD]
      [--skin x,y ...] [--hair x,y ...] [--cloth x,y ...] [--skip x,y,w,h ...] [--sleeves 0..1|none]
      [--trim x,y] [--neckwear bow|tie|scarf x,y]
      [--colors N] [--plain top|bottom|all] [--out clothes.sculta] [--show clothes.png]

All places are pixels of the picture (see `picture.py look`).
  --box         only this part of the picture, if others stand beside the figure
  --shoulders   the two shoulder joints, where the arms begin
  --belt        the middle of the upper edge of trousers or skirt; for a dress the waist
  --crotch, --knee, --sole   places on the legs, as far as the picture shows them: they set the lengths
  --arm         shoulder, elbow and wrist of the arm that shows best
  --hem         both ends of the hem of a skirt or dress
  --leg         hip, knee and ankle down the middle of one leg; --feet a place on a shoe
  --top         top (no collar), dress, shirt, tshirt, sweater, hoodie, blazer, sailor
  --bottom      pants, shorts, skirt (smooth), pleated; leave it out with a dress
  --skin        places on the skin, if the face is not enough; --hair places on hair that falls over
                the clothes; --cloth places on cloth that is taken for skin
  --skip        boxes to leave out: a bag, a tie, necklaces, hands
  --trim        a place on collar, cuffs or edging; --neckwear a bow, tie or scarf and its colour
  --colors      how many colours a pattern may have, 5 as usual; --plain leaves patterns out

Look at --show before using the result. Needs numpy, pillow and scikit-image.
"""
import math
import os
import sys

try:
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy import ndimage as nd
    from skimage import color, measure
except ImportError as e:
    sys.exit(f"ERR {e.name} is missing: pip install numpy pillow scikit-image")

from picture import load, numbers

# The bodies, in heights of the chin: way from the middle to the shoulder joint, length of the arm,
# height of the waistband; and half the width of the clothed trunk in ways to the shoulder, by height.
BODY = {
    "girl": (0.0829, 0.332, 0.722), "boy": (0.0973, 0.325, 0.688),
    "woman": (0.0793, 0.317, 0.722), "man": (0.0984, 0.312, 0.688),
}
WIDE = {
    True: [(0.56, 1.38), (0.62, 1.46), (0.68, 1.33), (0.74, 1.08), (0.77, 0.90), (0.80, 0.94), (0.83, 1.02), (0.87, 1.04), (0.95, 1.0)],
    False: [(0.56, 1.08), (0.62, 1.12), (0.68, 1.05), (0.74, 0.86), (0.77, 0.82), (0.80, 0.86), (0.83, 0.91), (0.87, 0.98), (0.95, 1.0)],
}
# Heights are counted as the parts of the model count them. Those run a little faster in some places
# than the way up from the sole to the chin, which is the second row.
COUNT = np.array([0, 0.08, 0.20, 0.30, 0.36, 0.45, 0.545, 0.60, 0.688, 0.722, 0.78, 0.80, 0.85, 0.90, 0.937, 0.96, 1.0])
HIGH = np.array([0, 0.1045, 0.2233, 0.3151, 0.3730, 0.4676, 0.5698, 0.6268, 0.7151, 0.7487, 0.8063, 0.8267, 0.8774, 0.9246, 0.9544, 0.9704, 1.0])
SHOULDER, CROTCH, KNEE = 0.916, 0.522, 0.371
TOPS = ("top", "dress", "shirt", "tshirt", "sweater", "hoodie", "blazer", "sailor")
BOTTOMS = ("pants", "shorts", "skirt", "pleated")
FLAT = np.array([0.55, 1.0, 1.0])  # shade changes how light a colour is much more than its hue


class Figure:
    """Where places of the body lie in the picture."""

    def __init__(self, path, opt):
        self.im = load(path)
        one = lambda k: np.array(numbers(opt[k][0], 2)) if k in opt else None
        self.who = opt.get("who", ["girl"])[0]
        if self.who not in BODY:
            sys.exit(f"ERR --who is one of {', '.join(BODY)}")
        self.joint, self.reach, self.band = BODY[self.who]
        self.wide = np.array(WIDE[self.who in ("girl", "woman")])
        self.chin = one("chin")
        a, b = sorted((numbers(p, 2) for p in opt["shoulders"]), key=lambda p: p[0])
        self.half = 0.5 * (b[0] - a[0])
        if self.half < 12:
            sys.exit("ERR --shoulders takes the two joints, and they lie almost on each other")
        mid = np.array([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])])
        marks = [(1.0, self.chin), (SHOULDER, mid)]
        for key, share in (("belt", self.band), ("crotch", CROTCH), ("knee", KNEE), ("sole", 0.0)):
            if one(key) is not None:
                marks.append((share, one(key)))
        ys = [p[1] for _, p in marks]
        if any(y1 <= y0 for y0, y1 in zip(ys, ys[1:])):
            sys.exit("ERR chin, shoulders, belt, crotch, knee and sole have to lie below each other")
        marks = [(float(np.interp(s, COUNT, HIGH)), p) for s, p in marks]
        self.marks = marks
        # Pixels to a height of the chin, for what lies beyond the last mark.
        (s0, p0), (s1, p1) = marks[1], marks[-1]
        self.scale = (p1[1] - p0[1]) / (s0 - s1) if len(marks) > 2 else self.half / self.joint
        # The middle of the body: down from between the shoulders. The knee is off it.
        line = [(p[1], p[0]) for s, p in marks if 0.5 < s < 0.99]
        self.line = np.array(line)
        k = 1.5
        lab = color.rgb2lab(np.asarray(self.im, float) / 255)
        r = max(0.6, self.half / 130)
        self.lab = nd.gaussian_filter(lab, (r, r, 0)) * FLAT
        self.h, self.w = self.lab.shape[:2]
        box = numbers(opt["box"][0], 4) if "box" in opt else None
        # Ground: what is reached from the edge of the picture without crossing a line. By its colour
        # alone a white shirt on white paper would be ground as well.
        edge = np.concatenate([self.lab[0], self.lab[:, 0], self.lab[:, -1]])
        ground = np.median(edge, axis=0)
        self.ground, self.paper = np.zeros((self.h, self.w), bool), None
        if np.mean(np.linalg.norm(edge - ground, axis=1) < 6) > 0.35:
            self.paper = ground
            like = np.linalg.norm(self.lab - ground, axis=2) < 4.5
            marks, _ = nd.label(like)
            # A patch of its colour is cloth only if it lies across the middle of the body: the others
            # are gaps beside an arm or between the legs.
            y = np.linspace(self.y(0.90), self.y(self.band + 0.02), 40)
            x = self.middle(y)
            mine = [marks[int(np.clip(b, 0, self.h - 1)), int(np.clip(a + k * self.half, 0, self.w - 1))] for a, b in zip(x, y) for k in (-0.15, 0, 0.15)]
            rim = np.unique(np.concatenate([marks[0], marks[:, 0], marks[:, -1]]))
            self.ground = like & ~np.isin(marks, list(set(mine) - {0} - set(rim)))

        if box:
            inside = np.zeros_like(self.ground)
            inside[max(0, int(box[1])):int(box[1] + box[3]), max(0, int(box[0])):int(box[0] + box[2])] = True
            self.ground |= ~inside

    def y(self, share):
        s, y = np.array([(-m[0], m[1][1]) for m in self.marks]).T
        high = -np.interp(share, COUNT, HIGH)
        return np.where(high > s[-1], y[-1] + (high - s[-1]) * self.scale, np.interp(high, s, y))

    def share(self, y):
        s, ys = np.array([(m[0], m[1][1]) for m in self.marks]).T
        y = np.asarray(y, float)
        return np.interp(np.where(y > ys[-1], s[-1] - (y - ys[-1]) / self.scale, np.interp(y, ys, s)), HIGH, COUNT)

    def middle(self, y):
        return np.interp(y, self.line[:, 0], self.line[:, 1])

    def width(self, share):
        return self.half * np.interp(np.interp(share, COUNT, HIGH), self.wide[:, 0], self.wide[:, 1])

    def at(self, x, y):
        """Colours at places, and which of them lie in the picture."""
        i, j = np.round(np.asarray(y)).astype(int), np.round(np.asarray(x)).astype(int)
        good = (i >= 0) & (i < self.h) & (j >= 0) & (j < self.w)
        i, j = np.clip(i, 0, self.h - 1), np.clip(j, 0, self.w - 1)
        return self.lab[i, j], good & ~self.ground[i, j]

    def tone(self, p, r=None):
        r = r or max(2, int(self.half / 40))
        x, y = (int(round(c)) for c in p)
        if not (0 <= x < self.w and 0 <= y < self.h):
            sys.exit(f"ERR {p[0]:g},{p[1]:g} lies outside the picture")
        return np.median(self.lab[max(0, y - r):y + r + 1, max(0, x - r):x + r + 1].reshape(-1, 3), axis=0)


class Tones:
    """Tells skin, hair and ground from cloth."""

    def __init__(self, fig, opt):
        many = lambda k: [fig.tone(numbers(p, 2)) for p in opt.get(k, [])]
        up = 0.22 * (fig.y(SHOULDER) - fig.chin[1]) + 0.35 * fig.half
        face = [fig.tone((fig.chin[0] + dx * fig.half, fig.chin[1] - up * k)) for dx, k in ((-0.18, 0.5), (0.18, 0.5), (0.0, 0.35))]
        self.skin = many("skin") or [np.median(face, axis=0)]
        # The same in shadow and in the light.
        self.skin = [t * k for t in self.skin for k in ([1, 1, 1], [0.84, 1.02, 1.0], [1.06, 0.8, 0.85])]
        self.hair, self.cloth = many("hair"), many("cloth")

    def kind(self, lab):
        """0 cloth, 1 skin, 2 hair, for an array of colours."""
        far = lambda tones, most: np.min([np.linalg.norm(lab - t, axis=-1) for t in tones], axis=0) / most if tones else np.full(lab.shape[:-1], 9.0)
        d = np.stack([np.ones(lab.shape[:-1]), far(self.skin, 13.0), far(self.hair, 15.0)], -1)
        if self.cloth:
            near = np.min([np.linalg.norm(lab - t, axis=-1) for t in self.cloth], axis=0)
            d[..., 0] = np.minimum(1.0, near / 13.0)
        return d.argmin(-1)


def hexed(lab):
    r, g, b = (int(round(255 * min(1, max(0, c)))) for c in color.lab2rgb((np.array(lab, float) / FLAT)[None, None])[0, 0])
    return f"#{r:02x}{g:02x}{b:02x}"


def lit(tones):
    """The colour of cloth in the light: folds and shade are painted again on the model."""
    tones = np.asarray(tones)
    cut = np.percentile(tones[:, 0], 40)
    return np.median(tones[tones[:, 0] >= cut], axis=0)


def shaded(tone, base):
    """How much light is left if `tone` is only `base` with less light on it; 0 if it is not."""
    dim = tone[0] / max(base[0], 1e-6)
    if dim >= 1:
        return 0.0
    return dim if min(np.linalg.norm(tone[1:] - base[1:] * f) for f in (1, dim, dim * dim)) < 9 else 0.0


def groups(tones, most):
    """The colours of a pattern, the commonest first, without those that are only its shade."""
    rng = np.random.default_rng(7)
    some = tones[rng.choice(len(tones), min(len(tones), 6000), replace=False)]
    seeds = [np.median(some, axis=0)]
    while len(seeds) < most + 3:
        far = np.min([np.linalg.norm(some - s, axis=1) for s in seeds], axis=0)
        # Not the furthest one, which is a speck, but one that has company.
        pick = some[np.argsort(far)[int(0.985 * len(far))]]
        if np.min([np.linalg.norm(pick - s) for s in seeds]) < 7:
            break
        seeds.append(pick)
    seeds = np.array(seeds)
    for _ in range(12):
        who = np.linalg.norm(some[:, None] - seeds[None], axis=2).argmin(1)
        seeds = np.array([np.median(some[who == k], axis=0) if (who == k).any() else seeds[k] for k in range(len(seeds))])
    share = np.bincount(np.linalg.norm(some[:, None] - seeds[None], axis=2).argmin(1), minlength=len(seeds)) / len(some)
    order = np.argsort(-share)
    kept = []
    for k in order:
        if share[k] < 0.006:
            continue
        near = [j for j, (t, _) in enumerate(kept) if np.linalg.norm(seeds[k] - t) < 8 or (np.linalg.norm(seeds[k][1:] - t[1:]) < 5 and abs(seeds[k][0] - t[0]) < 9) or shaded(seeds[k], t) > 0.68 or shaded(t, seeds[k]) > 0.68]
        if near:
            kept[near[0]] = (kept[near[0]][0], kept[near[0]][1] + share[k])
        elif len(kept) < most:
            kept.append((seeds[k], share[k]))
    return [t for t, _ in kept]


def neckline(fig, tones, opt):
    """Height of the edge of the cloth by how far it lies to the side, both sides taken together."""
    found = {}
    top = fig.chin[1] + 0.10 * (fig.y(SHOULDER) - fig.chin[1])
    low = fig.y(0.80)
    ys = np.arange(top, low, max(1.0, fig.half / 160))
    run = max(3, int(0.055 * fig.half / (ys[1] - ys[0])))
    for side in np.arange(-1.0, 1.001, 0.05):
        x = fig.middle(ys) + side * fig.half
        lab, good = fig.at(x, ys)
        # A necklace lies on skin.
        kind = np.where(good, np.where(skipped(x, ys, opt), 1, tones.kind(lab)), 3)
        cloth = nd.uniform_filter1d((kind == 0).astype(float), run, origin=-(run // 2)) > 0.85
        if not cloth.any():
            continue
        k = int(np.argmax(cloth))
        if (kind[:k] == 1).sum() < 0.35 * max(k, 1) or (kind[:k] == 1).sum() * (ys[1] - ys[0]) < 0.05 * fig.half:
            continue
        # Hair hides where it begins.
        if (kind[max(0, k - 2 * run):k] == 2).mean() > 0.4:
            continue
        found.setdefault(round(abs(side), 2), []).append(float(fig.share(ys[k])))
    if len(found) < 3:
        return None, []
    line = [(x, float(np.median(s))) for x, s in sorted(found.items())]
    # From the middle outwards it only rises, up to the first place without skin over the cloth.
    out, high = [], 0.0
    for (x, s) in line:
        if out and x - out[-1][0] > 0.21:
            break
        high = max(high, s)
        out.append((x, high))
    if out[0][0] > 0.16 or len(out) < 3:
        return None, out
    if out[0][1] > 0.918:
        return "crew", out
    even = nd.gaussian_filter1d(np.array([s for _, s in out]), 1.0, mode="nearest")
    out = [(x, float(s)) for (x, _), s in zip(out, np.maximum.accumulate(even))]
    out[0] = (0.0, out[0][1])
    end = min(0.95, max(0.50, out[-1][0] + 0.03))
    out = [p for p in out if p[0] < end - 0.02]
    keep = [out[0]] + [p for i, p in enumerate(out[1:], 1) if i % 2 == 0 or i == len(out) - 1]
    return keep + [(end, max(0.985, keep[-1][1] + 0.01))], out


def skipped(x, y, opt):
    out = np.zeros(np.broadcast(x, y).shape, bool)
    for box in opt.get("skip", []):
        a, b, w, h = numbers(box, 4)
        out |= (x >= a) & (x <= a + w) & (y >= b) & (y <= b + h)
    return out


def along(points, t):
    """Places along shoulder, elbow and wrist (0, 0.5, 1), and across the way there."""
    p = np.array(points, float)
    s = np.interp(t, [0, 0.5, 1], [0, 1, 2])
    at = np.stack([np.interp(s, [0, 1, 2], p[:, i]) for i in (0, 1)], 1)
    d = np.where((s < 1)[:, None], p[1] - p[0], p[2] - p[1])
    d = d / np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
    return at, np.stack([-d[:, 1], d[:, 0]], 1)


def limb(fig, tones, points, opt, wide):
    """What a limb wears on its way: kinds and colours at each step."""
    t = np.linspace(0.0, 1.0, 101)
    at, side = along(points, t)
    off = np.linspace(-wide, wide, 9)[None, :] * fig.half
    x, y = at[:, None, 0] + side[:, None, 0] * off, at[:, None, 1] + side[:, None, 1] * off
    lab, good = fig.at(x, y)
    kind = np.where(good & ~skipped(x, y, opt), tones.kind(lab), 3)
    skin = nd.median_filter(((kind == 1).sum(1) > (kind == 0).sum(1)).astype(int), 7)
    return t, skin, lab, kind


def one_side(p, k):
    """The part of a shape that lies on the right (`k` 1) or the left of the middle line."""
    out = []
    for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1]):
        if k * x0 >= 0:
            out.append([x0, y0])
        if (k * x0 >= 0) != (k * x1 >= 0):
            out.append([0.0, y0 + (y1 - y0) * x0 / (x0 - x1)])
    return out


def spread(fig, tones, opt, shares, garment, ends_at=None):
    """The cloth of trunk or skirt laid out flat: rows by height, columns by degrees round the body."""
    turn = np.arange(-86, 87, 1.0)
    ys = fig.y(shares)
    mid = fig.middle(ys)
    half = fig.width(shares)
    if ends_at is not None:
        half = np.interp(shares, [ends_at[2], fig.band], [ends_at[1], ends_at[0]]) * 0.97
    else:
        # As wide as the cloth is drawn, where its edge can be seen.
        for k, (y, m, w) in enumerate(zip(ys, mid, half)):
            reach = np.linspace(0.62, 1.35, 70) * w
            ends = []
            for s in (-1, 1):
                lab, good = fig.at(m + s * reach, np.full(len(reach), y))
                off = np.where(good, tones.kind(lab), 3) != 0
                ends.append(reach[np.argmax(off)] if off.any() else np.nan)
            if not np.isnan(ends).all():
                half[k] = np.nanmin(ends) if np.isnan(ends).any() or max(ends) > 1.3 * min(ends) else np.mean(ends)
        # An arm across the body is no waist, and straight things stay straight.
        # A sleeve of the same colour is no part of the trunk.
        if garment == "top":
            half = np.minimum(half, 1.08 * fig.width(shares))
        half = nd.gaussian_filter1d(nd.median_filter(half, 25, mode="nearest"), 10, mode="nearest")
    x = mid[:, None] + half[:, None] * np.sin(np.radians(turn))[None]
    y = np.repeat(ys[:, None], len(turn), 1)
    lab, good = fig.at(x, y)
    kind = np.where(good & ~skipped(x, y, opt), tones.kind(lab), 3)
    return turn, lab, kind, half


def shapes(turn, shares, lab, kind, most, plain, paper=None, tones_of=None):
    """Main colour of a garment, and outlines of what else is drawn on it."""
    cloth = kind == 0
    if cloth.sum() < 60:
        return None, []
    smooth = nd.median_filter(lab, (3, 3, 1))
    inner = nd.binary_erosion(cloth, iterations=2) if cloth.mean() > 0.3 else cloth
    inner = inner if inner.sum() > 60 else cloth
    # Far round the side everything is squeezed together and says little.
    inner &= np.abs(turn)[None] < 72
    tones = groups(smooth[inner], most)
    who = np.linalg.norm(smooth[:, :, None] - np.array(tones)[None, None], axis=3).argmin(2)
    base = lit(lab[inner & (who == 0)])
    if plain or len(tones) == 1:
        return base, []
    out = []
    step = shares[0] - shares[1]
    for k in range(1, len(tones)):
        mask = (who == k) & cloth & (np.abs(turn)[None] < 84)
        mask = nd.binary_opening(nd.binary_closing(mask, iterations=1), iterations=1)
        size = mask.sum()
        if size < 0.010 * cloth.sum():
            continue
        tone = lit(lab[mask])
        # The same colour with less light on it: a fold, or the side that turns away.
        shade = shaded(tone, base)
        if shade > 0.72:
            continue
        marks, n = nd.label(mask)
        for j, area in enumerate(nd.sum(mask, marks, range(1, n + 1)), 1):
            if area < max(12, 0.0006 * cloth.sum()):
                continue
            spot = marks == j
            # A corner of the garment below, or an edge that has a little skin in it.
            if (spot[-3:].any() and not spot[:-14].any()) or (area < 0.02 * cloth.sum() and tones_of is not None and tones_of.kind(tone) == 1):
                continue
            aside = np.abs(turn[np.where(spot)[1]]).mean() > 46
            # At the edge ground and outline mix with the cloth: only what shows in front as well is real.
            if np.abs(turn[np.where(spot)[1]]).min() > 60:
                continue
            if np.abs(turn[np.where(spot)[1]]).mean() > 55 and ((who == k) & cloth)[:, np.abs(turn) < 50].sum() < 0.008 * cloth.sum():
                continue
            # The line round the cloth, and the shade under a chin or a collar.
            if (aside and not nd.binary_erosion(spot, iterations=2).any()) or (shade and (spot & nd.binary_dilation(kind == 1, iterations=9)).sum() > 0.5 * spot.sum()):
                continue
            if aside and paper is not None and tone[0] > base[0] and np.linalg.norm(tone[1:] - paper[1:]) < 9 and abs(tone[0] - paper[0]) < 14:
                continue
            if (shade and aside) or (tone[0] < base[0] and np.linalg.norm(tone[1:]) < 12 and not nd.binary_erosion(spot, iterations=2).any()):
                continue
            soft = nd.gaussian_filter(np.pad((marks == j).astype(float), 3, mode="constant"), 0.8)
            for c in measure.find_contours(soft, 0.5):
                c = measure.approximate_polygon(c, 0.55)[:-1] - 3
                if len(c) < 3:
                    continue
                a = 0.5 * abs(np.sum(c[:, 0] * np.roll(c[:, 1], -1) - np.roll(c[:, 0], -1) * c[:, 1]))
                if a < 10:
                    continue
                inside = Image.new("1", mask.shape[::-1])
                ImageDraw.Draw(inside).polygon([(q[1], q[0]) for q in c], fill=1)
                hole = (marks == j)[np.asarray(inside)].mean() < 0.5
                pts = [[turn[0] + q[1], shares[0] - q[0] * step] for q in c]
                # What runs out at the side goes on round the back.
                full = c[:, 1].min() < 5 and c[:, 1].max() > len(turn) - 6
                if full and np.ptp(c[:, 0]) * step < 0.06:
                    pts = [[-181 if p[0] < turn[0] + 5 else 181 if p[0] > turn[-1] - 5 else p[0], p[1]] for p in pts]
                out.append((a, pts, hexed(base if hole else tone)))
    out.sort(key=lambda s: -s[0])
    return base, [(p[:200], c) for _, p, c in out[:130]]


def show(fig, opt, neck, sleeve, rows, half, flat, path):
    im = fig.im.copy()
    d = ImageDraw.Draw(im)
    w = max(2, int(fig.half / 45))
    red, blue = (225, 30, 60), (20, 90, 220)
    ys = fig.y(np.linspace(1.0, 0.45, 40))
    d.line([(float(fig.middle(y)), float(y)) for y in ys if y < fig.h], fill=blue, width=w)
    for s, name in ((SHOULDER, "shoulder"), (fig.band, "belt"), (CROTCH, "crotch"), (KNEE, "knee"), (0.0, "sole")):
        y = float(fig.y(s))
        if y < fig.h:
            m = float(fig.middle(y))
            d.line([(m - 1.5 * fig.half, y), (m + 1.5 * fig.half, y)], fill=blue, width=max(1, w // 2))
            d.text((m + 1.5 * fig.half + 4, y - 6), name, fill=blue)
    for side in (-1, 1):
        d.line([(float(fig.middle(fig.y(s)) + side * h), float(fig.y(s))) for s, h in zip(rows, half)], fill=(0, 150, 90), width=w)
        if neck:
            d.line([(float(fig.middle(fig.y(s)) + side * x * fig.half), float(fig.y(s))) for x, s in neck], fill=red, width=2 * w)
    if "arm" in opt and sleeve is not None:
        at, across = along([numbers(p, 2) for p in opt["arm"]], np.array([min(max(sleeve, 0.0), 1.0)]))
        d.line([tuple(at[0] - across[0] * 0.45 * fig.half), tuple(at[0] + across[0] * 0.45 * fig.half)], fill=red, width=2 * w)
    m = fig.middle(fig.y(0.8))
    box = [int(max(0, m - 3.2 * fig.half)), int(max(0, fig.chin[1] - 1.6 * fig.half)), int(min(fig.w, m + 3.2 * fig.half)), int(min(fig.h, float(fig.y(0.0)) + 0.3 * fig.half))]
    im = im.crop(box)
    k = 900 / im.height
    im = im.resize((max(1, round(im.width * k)), 900), Image.LANCZOS)
    sheet = Image.new("RGB", (im.width + 380 * len(flat), 900), "white")
    sheet.paste(im, (0, 0))
    for i, (turn, shares, base, prints) in enumerate(flat):
        if base is None:
            continue
        tile = Image.new("RGB", (360, 440), hexed(base))
        e = ImageDraw.Draw(tile)
        for pts, c in prints:
            e.polygon([((a + 90) * 2, (shares[0] - s) / (shares[0] - shares[-1]) * 440) for a, s in pts], fill=c)
        sheet.paste(tile, (im.width + 10 + 380 * i, 20))
    sheet.save(path)


def make(picture, opt):
    name, view = opt.get("out", ["clothes.sculta"])[0], opt.get("show", ["clothes.png"])[0]
    stem = lambda p: os.path.splitext(os.path.abspath(p))[0]
    if stem(name) == stem(picture) or os.path.abspath(view) == os.path.abspath(picture):
        sys.exit("ERR choose another name with --out and --show: this one would write over your picture")
    top, bottom = opt.get("top", ["top"])[0], opt.get("bottom", [None])[0]
    if top not in TOPS or (bottom and bottom not in BOTTOMS):
        sys.exit(f"ERR --top is one of {', '.join(TOPS)}; --bottom one of {', '.join(BOTTOMS)}")
    fig = Figure(picture, opt)
    tones = Tones(fig, opt)
    plain, most = opt.get("plain", [""])[0], int(opt.get("colors", ["5"])[0])
    num = lambda v, n=3: (f"{v:.{n}f}".rstrip("0").rstrip(".") if abs(v) >= 0.5 * 10 ** -n else "0")
    row = lambda pts, n=3: "[" + ",".join("(" + ",".join(num(c, n) for c in p) + ")" for p in pts) + "]"
    said, out, prints, flat = [], [], [], []

    # Sleeves: down the arm as far as there is cloth.
    sleeve, words = None, None
    if "sleeves" in opt:
        words = opt["sleeves"][0]
        sleeve = 0.0 if words == "none" else float(words)
    elif "arm" in opt:
        if len(opt["arm"]) != 3:
            sys.exit("ERR --arm takes shoulder, elbow and wrist")
        t, skin, _, _ = limb(fig, tones, [numbers(p, 2) for p in opt["arm"]], opt, 0.20)
        bare = np.where((skin[12:] == 1) & (nd.uniform_filter1d(skin.astype(float), 15)[12:] > 0.6))[0]
        sleeve = 1.0 if not len(bare) else float(t[12 + bare[0]])
        sleeve = 0.0 if sleeve < 0.14 else 0.97 if sleeve > 0.88 else max(0.2, sleeve)
    if sleeve is not None:
        words = '"none"' if sleeve <= 0.0 else '"long"' if sleeve > 0.9 else num(sleeve, 2)
        if sleeve <= 0.0 and top not in ("top", "dress", "shirt", "tshirt"):
            said.append(f"a {top} has sleeves: use top or shirt for one without")
            words = "0.2"

    # The trunk laid flat, from under the neck to where the other garment begins.
    whole = top == "dress"
    neck, seen = neckline(fig, tones, opt) if top in ("top", "dress") else (None, [])
    low = fig.band + 0.012
    rows = np.arange(0.925, low, -0.0022)
    turn, lab, kind, half = spread(fig, tones, opt, rows, "top")
    base, found = shapes(turn, rows, lab, kind, most, plain in ("top", "all"), fig.paper, tones)
    if base is None:
        sys.exit("ERR no cloth on the trunk: look at the picture again, or give places on it with --cloth")
    flat.append((turn, rows, base, found))
    keys = [f'color="{hexed(base)}"']
    if top not in ("top", "dress"):
        keys.append(f'trim="{hexed(base)}"' if top in ("tshirt", "hoodie") else None)
    if "trim" in opt:
        keys = [k for k in keys if k and not k.startswith("trim")] + [f'trim="{hexed(fig.tone(numbers(opt["trim"][0], 2)))}"']
    if words:
        keys.append(f"sleeves={words}")
    if neck == "crew":
        keys.append('neckline="crew"')
    elif neck:
        keys.append(f"neckline={row(neck)}")
    elif top in ("top", "dress"):
        said.append('the neckline does not show: choose a word, neckline="scoop|v|boat|square|straps|crew"')
    # On the model the top ends a little below the belt, as cloth does that hangs over it; the picture
    # is drawn out to its hem, and what reaches the edges goes on past them.
    end = fig.band - 0.020
    if not whole and not (top == "shirt"):
        keys.append(f"hem={num(end)}")
    def drawn_out(p):
        edge_low, edge_high = rows[-1] + 0.008, rows[0] - 0.008
        if np.ptp([h for _, h in p]) < 0.07:
            return p
        return [[a, 0.56 if h < edge_low else 0.99 if h > edge_high else h] for a, h in p]
    prints += [("top", drawn_out(p) if not whole else p, c) for p, c in found]

    # A skirt: its length and how far it opens.
    def skirt(on):
        if "hem" not in opt or len(opt["hem"]) != 2:
            said.append(f"give both ends of the hem with --hem for the length of the {on}")
            return [], None
        a, b = (np.array(numbers(p, 2)) for p in opt["hem"])
        hem = float(np.clip(fig.share(0.5 * (a[1] + b[1])), 0.04, 0.51))
        tall = fig.band - hem
        # Against its width at the belt, or the skirt of a slender drawing would be a tube.
        waist = float(np.median(half[-8:])) / fig.half
        slope = (0.5 * abs(b[0] - a[0]) / fig.half / min(waist, 1.22) - 1.0) * 1.22 * fig.joint / tall
        k = (0.25 / max(tall, 0.25)) ** 0.65
        f = (max(slope, 0.0) / k - 0.02) / 0.36
        f = max(f, 0.0)
        flare = float(np.clip(math.sqrt(f) if f < 1 else f, 0.3, 2.0))
        return [f"hem={num(hem)}", f"flare={num(flare, 2)}"], (float(np.median(half[-8:])), 0.5 * abs(b[0] - a[0]), hem)

    leg = None
    if "leg" in opt:
        if len(opt["leg"]) != 3:
            sys.exit("ERR --leg takes hip, knee and ankle")
        leg = limb(fig, tones, [numbers(p, 2) for p in opt["leg"]], opt, 0.16)

    def lower(cut):
        rows = np.arange(fig.band - 0.012, max((cut[2] if cut else 0.47) + 0.006, float(fig.share(fig.h - 2))), -0.0032)
        if len(rows) < 12:
            return None, []
        turn, lab, kind, _ = spread(fig, tones, opt, rows, "bottom", cut)
        base, found = shapes(turn, rows, lab, kind, most, plain in ("bottom", "all"), fig.paper, tones)
        flat.append((turn, rows, base, found))
        return base, found

    if whole:
        more, hem = skirt("dress")
        out.append(f'wear("dress", {", ".join(k for k in keys + more if k)}),')
        if hem is not None:
            _, found = lower(hem)
            prints += [("bottom", p, c) for p, c in found]
    else:
        out.append(f'wear("{top}", {", ".join(k for k in keys if k)}),')
    if bottom and not whole:
        if bottom in ("skirt", "pleated"):
            more, hem = skirt("skirt")
            base, found = lower(hem)
            c = [f'color="{hexed(base)}"'] if base is not None else []
            if bottom == "skirt":
                out.append(f'wear("skirt", pleats=false, {", ".join(c + more)}),')
                prints += [("bottom", p, k) for p, k in found]
            else:
                out.append(f'wear("skirt", {", ".join(c + more)}),')
        else:
            y = np.linspace(fig.y(fig.band - 0.03), min(fig.y(0.47), fig.h - 2), 60)
            lab, good = fig.at(fig.middle(y)[:, None] + np.linspace(-0.8, 0.8, 21)[None] * fig.half, np.repeat(y[:, None], 21, 1))
            cloth = lab[good & (tones.kind(lab) == 0)]
            more = [f'color="{hexed(lit(cloth))}"'] if len(cloth) > 30 else []
            if bottom == "pants" and leg is not None:
                # Width of one leg above the shoe, against that of the usual cut.
                at, side = along([numbers(p, 2) for p in opt["leg"]], np.array([0.90, 0.93, 0.96]))
                off = np.linspace(0, 1.2, 60) * fig.half
                ends = []
                for q, d in zip(at, side):
                    # Towards the other leg there may be no edge to see.
                    both = []
                    for k in (-1, 1):
                        c, ok = fig.at(q[0] + k * d[0] * off, q[1] + k * d[1] * off)
                        out_of = np.where(ok, tones.kind(c), 3) != 0
                        both.append(off[np.argmax(out_of)] if out_of.any() else off[-1])
                    ends.append(np.mean(both) if max(both) < 2.4 * min(both) and max(both) < off[-1] else 1.1 * min(both))
                usual = 0.50 if fig.who in ("girl", "woman") else 0.44
                more.append(f"flare={num(float(np.clip(1 + (np.median(ends) / fig.half - usual) / 0.17, 0.5, 3.0)), 2)}")
            if bottom == "shorts" and leg is not None:
                t, skin, _, _ = leg
                bare = np.where(skin == 1)[0]
                if len(bare):
                    # Half the way down the leg is the knee.
                    more.append(f"hem={num(float(np.clip(np.interp(t[bare[0]], [0, 0.5, 1], [0.616, KNEE, 0.055]), 0.08, 0.51)))}")
            out.append(f'wear("{bottom}", {", ".join(more)}),')

    # Socks begin where the skin of the leg ends again.
    if leg is not None and bottom != "pants":
        t, skin, lab, kind = leg
        share = np.interp(t, [0, 0.5, 1], [0.616, KNEE, 0.055])
        bare = np.where(skin == 1)[0]
        begin = bare[-1] + 1 if len(bare) else None
        if begin is not None and begin < 96:
            tone = lab[begin + 2:][kind[begin + 2:] == 0]
            if len(tone) > 10:
                out.append(f'wear("socks", height={num(float(share[begin]))}, color="{hexed(lit(tone))}"),')
        elif begin is not None:
            out.append('wear("socks", height="none"),')
        elif bottom in ("skirt", "pleated", "shorts") or whole:
            tone = lab[70:95][kind[70:95] == 0]
            if len(tone) > 10:
                out.append(f'wear("socks", height="tights", color="{hexed(lit(tone))}"),')
    if bottom == "pants" and "feet" in opt and opt.get("shoes", ["loafers"])[0] in ("loafers", "turnshoes"):
        # Skin between the trousers and a low shoe: no socks.
        (x, y), wide = numbers(opt["feet"][0], 2), 0.35 * fig.half
        xx, yy = np.meshgrid(np.linspace(x - wide, x + wide, 30), np.linspace(y - 2 * wide, y, 40))
        lab, good = fig.at(xx, yy)
        if np.mean(good & (tones.kind(lab) == 1)) > 0.06:
            out.append('wear("socks", height="none"),')
    if "neckwear" in opt:
        c = f', color="{hexed(fig.tone(numbers(opt["neckwear"][1], 2)))}"' if len(opt["neckwear"]) > 1 else ""
        out.append(f'wear("{opt["neckwear"][0]}"{c}),')
    elif top in ("sailor", "sweater", "blazer"):
        out.append('wear("no_neckwear"),')
    if "feet" in opt or "shoes" in opt:
        c = f', color="{hexed(fig.tone(numbers(opt["feet"][0], 2)))}"' if "feet" in opt else ""
        out.append(f'wear("{opt.get("shoes", ["loafers"])[0]}"{c}),')
    # A pattern all over goes on behind and on the sleeves; a picture on the chest does not.
    for on in ("top", "bottom"):
        mine = [(p, c) for o, p, c in prints if o == on]
        if not mine:
            continue
        a, h = np.concatenate([np.array(p)[:, 0] for p, _ in mine]), np.concatenate([np.array(p)[:, 1] for p, _ in mine])
        tall = 0.925 - fig.band if on == "top" else 0.2
        if min(a.max(), 90) - max(a.min(), -90) > 70 and h.max() - h.min() > 0.45 * tall:
            turned = []
            for p, c in mine:
                # The trimming of the neckline stays in front.
                if on == "top" and max(y for _, y in p) > 0.86 and min(abs(x) for x, _ in p) < 14 and len(mine) < 90 and np.ptp(np.array(p)[:, 1]) > 0.03:
                    continue
                turned += [(on, [[k * 180 - x, y] for x, y in half][::-1], c) for k in (-1, 1) for half in [one_side(p, k)] if len(half) > 2]
            if on == "top" and len(mine) >= 8 and (sleeve is None or sleeve > 0.15):
                small = [(p, c) for p, c in mine if np.ptp(np.array(p)[:, 1]) < 0.09 and max(abs(x) for x, _ in p) < 75]
                turned += [("sleeves", [[(0.925 - y) * 2.6, 90 + 1.15 * x] for x, y in p], c) for p, c in small]
            prints += turned
    prints = prints[:290]
    # What is drawn on the clothes.
    for on, pts, c in prints:
        out.append(f'print("{on}", points={row(pts, 3)}, color="{c}"),')
    with open(name, "w") as f:
        f.write("_clothes = [\n  " + "\n  ".join(out) + "\n]\n")
    show(fig, opt, neck if isinstance(neck, list) else seen, sleeve, rows, half, flat, view)
    print("\n".join(o for o in out if o.startswith("wear")))
    print(f"{name}: {len(prints)} shapes drawn on the cloth\n{view}: look at it before you go on")
    for s in said:
        print("NOTE " + s)


def main(args):
    known = ("chin", "box", "shoulders", "belt", "crotch", "knee", "sole", "arm", "hem", "leg", "feet", "shoes", "who", "top", "bottom", "skin", "hair", "cloth", "skip", "sleeves", "trim", "neckwear", "colors", "plain", "out", "show")
    opt, rest, key = {}, [], None
    for a in args:
        if a.startswith("--"):
            key = a[2:]
            if key not in known:
                sys.exit(f"ERR no such option: {a}\n\n{__doc__.strip()}")
            opt.setdefault(key, [])
        elif key is None:
            rest.append(a)
        else:
            opt[key].append(a)
    if len(rest) != 1 or not opt.get("chin") or len(opt.get("shoulders", [])) != 2:
        sys.exit(__doc__.strip())
    if not os.path.exists(rest[0]):
        sys.exit(f"ERR no such picture: {rest[0]}")
    make(rest[0], opt)


if __name__ == "__main__":
    main(sys.argv[1:])
