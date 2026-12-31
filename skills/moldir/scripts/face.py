#!/usr/bin/env python3
"""Make a face after a picture: finds eyes, irises, lashes, brows, mouth and the outline of the jaw, and
lets the engine search the measures of its own face that cover them best.

  python3 picture.py face PICTURE --eyes x,y x,y --chin x,y [--who girl|boy|woman|man] [--hair x,y ...]
      [--turn DEG] [--skin x,y ...] [--mouth x,y x,y] [--nose x,y] [--brow x,y x,y x,y ...]
      [--not x,y,w,h ...] [--closed left|right|both] [--marks none] [--out face.sculta] [--show face.png]

All places are pixels of the picture (see `picture.py look`); left and right are the viewer's.
  --eyes     the middle of both irises. For an eye that hair hides, the place where it must be
  --chin     the tip of the chin
  --who      the base the character starts from
  --hair     places on the hair, one in every tone, as for `picture.py hair`: what is hair is no brow
  --turn     degrees the head is turned to the viewer's right, negative to the left; measured without it
  --skin     places on the lit skin, if the middle of the face is not enough
  --mouth    both corners of the mouth, --nose its tip, if they were not found
  --brow     inner end, highest place and outer end of one brow; once for each that was not found
  --not      boxes to leave out: glasses, a hand, an ornament that hangs into the face
  --closed   eyes that are shut on the picture
  --marks    none: do not copy lips, moles, scars, freckles, paint or a beard

Look at --show before using the result. Needs numpy, pillow and scikit-image, and node for the engine.
"""
import io
import json
import math
import os
import subprocess
import sys
from contextlib import redirect_stdout

try:
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy import ndimage as nd
    from skimage import color, measure
except ImportError as e:
    sys.exit(f"ERR {e.name} is missing: pip install numpy pillow scikit-image")

from picture import load, numbers

HERE = os.path.dirname(os.path.abspath(__file__))
UNIT = 800      # pixels to a head height in the working picture
EYE = 0.395     # height of the eyes over the chin, by which picture and model are laid over each other
STEP = 0.005    # cells of the net the engine gets
LEFT, TOP, WIDE, HIGH = -0.45, 0.74, 180, 156
BASES = ("girl", "boy", "woman", "man")


class Picture:
    """The face in a fixed scale, eyes level."""

    def __init__(self, path, eyes, chin):
        im = load(path)
        (ax, ay), (bx, by) = eyes
        self.roll = math.degrees(math.atan2(by - ay, bx - ax))
        # Everything is turned about the chin until the eyes are level.
        s, c = math.sin(math.radians(self.roll)), math.cos(math.radians(self.roll))
        self.chin, self.turned = chin, (s, c)
        level = [self.level(p) for p in eyes]
        self.unit = (chin[1] - 0.5 * (level[0][1] + level[1][1])) / EYE
        if self.unit < 40:
            sys.exit("ERR the face is too small in this picture, or --eyes and --chin are mixed up")
        self.k = UNIT / self.unit
        self.w, self.h = int(1.24 * UNIT), int(1.16 * UNIT)
        self.cx, self.cy = 0.62 * UNIT, 0.98 * UNIT
        # From the working picture back to the given one.
        k = 1 / self.k
        self.im = im.transform((self.w, self.h), Image.AFFINE, (c * k, -s * k, chin[0] - (self.cx * c - self.cy * s) * k, s * k, c * k, chin[1] - (self.cx * s + self.cy * c) * k), Image.BICUBIC, fillcolor=(255, 255, 255))
        self.rgb = np.asarray(self.im, float) / 255
        self.lab = color.rgb2lab(self.rgb)
        # How far a line of the given picture is blurred here.
        self.soft = max(1.0, 0.5 * self.k)

    def level(self, p):
        s, c = self.turned
        x, y = p[0] - self.chin[0], p[1] - self.chin[1]
        return (self.chin[0] + x * c + y * s, self.chin[1] - x * s + y * c)

    def small(self, p):
        """Pixel of the given picture to pixel of the working one."""
        x, y = self.level(p)
        return ((x - self.chin[0]) * self.k + self.cx, (y - self.chin[1]) * self.k + self.cy)

    def given(self, u, v):
        """Head heights to a pixel of the given picture."""
        s, c = self.turned
        x, y = u * self.unit, -v * self.unit
        return (self.chin[0] + x * c - y * s, self.chin[1] + x * s + y * c)

    def head(self, x, y):
        return ((x - self.cx) / UNIT, (self.cy - y) / UNIT)

    def px(self, u, v):
        return (self.cx + u * UNIT, self.cy - v * UNIT)

    def tone(self, p, r=5):
        x, y = (int(round(c)) for c in self.small(p))
        if not (0 <= x < self.w and 0 <= y < self.h):
            sys.exit(f"ERR {p[0]:g},{p[1]:g} is too far from the face")
        return np.median(self.lab[max(0, y - r):y + r + 1, max(0, x - r):x + r + 1].reshape(-1, 3), axis=0)


def hexed(lab):
    r, g, b = (int(round(255 * min(1, max(0, c)))) for c in color.lab2rgb(np.array(lab, float)[None, None])[0, 0])
    return f"#{r:02x}{g:02x}{b:02x}"


def commonest(lab):
    q = np.round(lab / [4, 3, 3]).astype(int)
    u, n = np.unique(q, axis=0, return_counts=True)
    m = u[n.argmax()] * np.array([4.0, 3.0, 3.0])
    near = np.linalg.norm(lab - m, axis=1) < 9
    return np.median(lab[near], axis=0) if near.any() else m


class Skin:
    """The skin in light and shade: the same hue, more or less of it."""

    def __init__(self, pic, eyes, given):
        xs = [pic.small(e)[0] for e in eyes]
        y0, y1 = int(pic.px(0, 0.33)[1]), int(pic.px(0, 0.12)[1])
        box = pic.lab[y0:y1, max(0, int(min(xs) - 0.02 * UNIT)):int(max(xs) + 0.02 * UNIT)].reshape(-1, 3)
        self.tone = np.median([pic.tone(p) for p in given], axis=0) if given else commonest(box)
        self.chroma = float(np.hypot(*self.tone[1:]))
        self.near = min(11.0, max(6.0, 0.18 * self.tone[0]))
        # Shade that is painted in one tone of its own.
        self.shades = []
        rest = pic.lab[int(pic.px(0, 0.60)[1]):int(pic.px(0, -0.12)[1]), int(pic.cx - 0.30 * UNIT):int(pic.cx + 0.30 * UNIT)].reshape(-1, 3)[::3]
        for _ in range(3):
            rest = rest[(self.far(rest) > self.near) & self.alike(rest)]
            if len(rest) < 0.006 * 0.6 * 0.72 * UNIT ** 2 / 3:
                break
            self.shades.append(commonest(rest))

    def alike(self, lab):
        """Of the hue of the skin, a little darker or lighter."""
        c = np.hypot(lab[..., 1], lab[..., 2])
        turn = np.arctan2(lab[..., 2], lab[..., 1]) - math.atan2(self.tone[2], self.tone[1])
        turn = np.abs((turn + math.pi) % (2 * math.pi) - math.pi)
        low = max(0.52 * self.tone[0], self.tone[0] - 26)
        return (turn < 0.55) & (c > 0.45 * self.chroma) & (c < 2.6 * self.chroma + 4) & (lab[..., 0] > low) & (lab[..., 0] < self.tone[0] + 14)

    def far(self, lab):
        out = np.linalg.norm(lab - self.tone, axis=-1)
        for k in (0.93, 0.86, 0.78, 0.70):
            out = np.minimum(out, 1.05 * np.linalg.norm(lab - self.tone * [k, 1.06, 1.0], axis=-1))
        for s in self.shades:
            out = np.minimum(out, np.linalg.norm(lab - s, axis=-1))
        return out


def hair_of(pic, path, eyes, chin, seeds):
    """The mask of the hair in the working picture: what hangs together with the top of the head."""
    if not seeds:
        return np.zeros((pic.h, pic.w), bool)
    import hair
    p = hair.Picture(path, [0.5 * (eyes[0][0] + eyes[1][0]), 0.5 * (eyes[0][1] + eyes[1][1])], chin, 0.0)
    p.eyes, p.pupils, p.only = [0.5 * (eyes[0][0] + eyes[1][0]), 0.5 * (eyes[0][1] + eyes[1][1])], eyes, None
    with redirect_stdout(io.StringIO()):
        found = hair.find_hair(p, seeds, [])
    s, c = pic.turned
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    x, y = (xs - pic.cx) / pic.k, (ys - pic.cy) / pic.k
    i = np.round((chin[1] + x * s + y * c - p.box[1]) * p.k).astype(int)
    j = np.round((chin[0] + x * c - y * s - p.box[0]) * p.k).astype(int)
    inside = (i >= 0) & (i < p.h) & (j >= 0) & (j < p.w)
    out = np.zeros((pic.h, pic.w), bool)
    out[inside] = found[i[inside], j[inside]]
    # Brows and a beard have its colour, but they do not hang on it.
    marks, n = nd.label(nd.binary_opening(out, iterations=max(1, int(0.004 * UNIT))))
    top = int(pic.px(0, 0.70)[1])
    rim = set(np.unique(marks[:top])) | set(np.unique(marks[:, : int(0.10 * UNIT)])) | set(np.unique(marks[:, -int(0.10 * UNIT):]))
    core = np.isin(marks, [k for k in rim if k])
    return out & nd.binary_dilation(core, iterations=int(0.012 * UNIT))


def labels(pic, skin, hair):
    """s skin, w pale, d dark, c coloured, h hair, ? nothing certain, for every pixel."""
    lab = pic.lab
    light, chroma = lab[..., 0], np.hypot(lab[..., 1], lab[..., 2])
    far = skin.far(lab)
    own = far < skin.near
    dark = light < min(0.62 * skin.tone[0] - 2, 42)
    pale = ((light > skin.tone[0] - 6) & (chroma < 0.55 * skin.chroma + 1.5)) | ((light > 70) & (chroma < min(10, 0.62 * skin.chroma + 1)))
    pale &= ~(own & (far < 0.6 * np.linalg.norm(lab - [100, 0, 0], axis=-1)))
    out = np.full(light.shape, "c")
    out[own | skin.alike(lab)] = "s"
    out[pale] = "w"
    out[dark] = "d"
    # A thin rim between two others is only blur.
    c = out == "c"
    r = max(2, int(round(1.2 * pic.soft)))
    core = nd.binary_dilation(nd.binary_opening(c, iterations=r), iterations=r + 1) & c
    out[c & ~core] = "?"
    out[hair] = "h"
    return out


def between(lab, a, b):
    """How far colours lie on the way from `a` to `b`, and how far beside it."""
    way = np.asarray(b) - a
    t = ((lab - a) * way).sum(-1) / max(1.0, float((way * way).sum()))
    return t, np.linalg.norm(lab - a - t[..., None] * way, axis=-1)


def inside_eyes(pic, skin, lab, eyes):
    """What only an eye has: `p` the dark of pupil and iris, `c` the iris, `l` the light on it. Beside
    the iris only lines, white and skin are left. Returns where the eyes are."""
    whole = np.zeros(lab.shape, bool)
    # Lines that almost meet close an eye in.
    marks, n = nd.label((lab == "s") & ~nd.binary_closing(lab == "d", iterations=int(0.008 * UNIT)))
    face = nd.sum(lab == "s", marks, range(1, n + 1)).argmax() + 1 if n else 0
    # Paper behind the head is as white as an eye.
    paper, n = nd.label(lab == "w")
    big = [k for k, size in enumerate(np.bincount(paper.ravel())) if k and size > 0.02 * UNIT ** 2]
    paper = np.isin(paper, big + [k for k in np.unique(np.concatenate([paper[0], paper[-1], paper[:, 0], paper[:, -1]])) if k])
    for e in eyes:
        x, y = (int(round(c)) for c in pic.small(e))
        r = int(0.17 * UNIT)
        y0, x0 = max(0, y - r), max(0, x - r)
        cut = np.s_[y0:y + r, x0:x + r]
        if lab[cut].shape[0] > 1.5 * r and lab[cut].shape[1] > 1.5 * r:
            lab[cut][paper[cut]] = "h"
            whole[cut] |= one_eye(pic, skin, lab[cut], np.where(marks[cut] == face, 0, marks[cut]), pic.lab[cut], x - x0, y - y0)
    return whole


def one_eye(pic, skin, spot, shut, tone, x, y):
    """Tells the parts of the eye apart whose iris is marked at `x`, `y` of this cutout. `shut` numbers
    the skin that is closed in. Returns where the eye is."""
    ys, xs = np.mgrid[0:spot.shape[0], 0:spot.shape[1]]
    ys, xs = (ys - y) / UNIT, (xs - x) / UNIT
    near, far = np.hypot(xs, ys), skin.far(tone)
    # What is only much like skin is none here: an amber or a brown iris.
    spot[(spot == "s") & (far >= skin.near) & (near < 0.08)] = "c"
    for k in np.unique(shut[(near < 0.06) & (shut > 0)]):
        g = shut == k
        # A piece of the forehead between hair and lashes is closed in too.
        if (near[g] < 0.062).mean() > 0.6 and abs(ys[g].mean()) < 0.035 and (np.median(far[g]) > 2.5 or near[g].min() < 0.012):
            spot[g] = "c"
    # A grey iris is darker than the white around it, and round the middle.
    pale = spot == "w"
    if pale.any():
        white = np.percentile(tone[pale][:, 0], 85)
        grey, m = nd.label(pale & (tone[..., 0] < white - 11))
        for k in range(1, m + 1):
            g = grey == k
            if g.sum() > 0.0004 * UNIT ** 2 and np.percentile(np.abs(xs[g]), 85) < 0.062 and np.percentile(np.abs(ys[g]), 85) < 0.075:
                spot[g] = "c"
    # From the middle to both sides, how far the iris goes on, with the lights on it.
    full = np.isin(spot, ["d", "c", "?"])
    full = nd.binary_fill_holes(full & (near < 0.13)) | full
    ends = []
    for row in range(-6, 7, 3):
        for part in (full[y + row, x:], full[y + row, x::-1]):
            stop = np.where(nd.minimum_filter1d((~part).astype(int), 5, origin=-2) > 0)[0]
            ends.append((stop[0] if len(stop) else len(part)) / UNIT)
    half = float(np.median(ends))
    # Lashes are thin beside it.
    iris = np.zeros(spot.shape, bool)
    if half > 0.012:
        r = max(2, int(0.42 * min(half, 0.07) * UNIT))
        ball = np.hypot(*np.mgrid[-r:r + 1, -r:r + 1]) <= r
        thick, _ = nd.label(nd.binary_opening(full, ball))
        k = thick[y, x]
        if not k and (thick[near < half] > 0).any():
            k = np.bincount(thick[near < half])[1:].argmax() + 1
        if k:
            iris = nd.binary_dilation(thick == k, iterations=2) & full
    spot[iris & (spot == "w")] = "l"
    spot[iris & (spot == "d")] = "p"
    spot[iris & (spot == "?")] = "c"
    # White between two places of the iris is light on it.
    cols = np.arange(spot.shape[1])
    for j in np.where(iris.any(1))[0]:
        on = np.where(iris[j])[0]
        spot[j, (spot[j] == "w") & (cols > on[0]) & (cols < on[-1])] = "l"
    # The rest is line, or the blur beside one.
    dark = tone[near < 0.12]
    ink = np.median(dark[dark[:, 0] <= np.percentile(dark[:, 0], 4)], axis=0)
    rest = np.isin(spot, ["c", "?"]) & ~iris
    t, off = between(tone, skin.tone, ink)
    s, beside = between(tone, np.array([98.0, 0.0, 0.0]), ink)
    spot[rest] = "?"
    # In a small picture a line is thinner than a pixel, and so mixed with the skin on both sides.
    low = float(np.interp(pic.k, [2.0, 6.0], [0.50, 0.24]))
    thin = (t > low) & (t - nd.uniform_filter(np.clip(t, 0, 1), int(0.055 * UNIT)) > 0.05)
    spot[rest & ((((t > 0.50) | thin) & (off < 16)) | ((s > 0.55) & (beside < 14)))] = "d"
    # Lashes lie before the iris: a dark run from its upper edge down that is as thick as a line.
    if (spot == "d").any() and iris.any():
        ink_ = np.median(tone[(spot == "d") & (near < 0.13)], axis=0) if ((spot == "d") & (near < 0.13)).sum() > 40 else ink
        inky = np.linalg.norm(tone - ink_, axis=-1) < 13
        runs = {}
        for c in np.where(iris.any(0))[0]:
            first = int(iris[:, c].argmax())
            stop = np.where(~inky[first + 2:, c])[0]
            runs[c] = (first, (2 + int(stop[0]) if len(stop) else 999) if inky[first:first + 3, c].any() else 0)
        thin = [r for _, r in runs.values() if 0 < r < 0.045 * UNIT]
        usual = int(np.median(thin)) if len(thin) > 0.3 * len(runs) else 0
        for c, (first, r) in runs.items():
            n = r if r < 0.045 * UNIT else usual
            cut = spot[first:first + n, c]
            cut[np.isin(cut, ["p", "c"])] = "d"
    # All that hangs together with the iris: whites, lashes, a fold that touches them.
    parts, _ = nd.label(nd.binary_dilation(np.isin(spot, ["w", "d", "p", "c", "l"]), iterations=int(2 + pic.soft)) & (np.abs(ys) < 0.12) & (spot != "h"))
    k = np.bincount(parts[iris])[1:].argmax() + 1 if (parts[iris] > 0).any() else 0
    eye = parts == k if k else near < 0.09
    # And white beside it, even if a brown iris keeps them apart.
    whites, m = nd.label(spot == "w")
    for k in range(1, m + 1):
        g = whites == k
        if ((np.abs(xs[g]) < 0.11) & (np.abs(ys[g]) < 0.055)).mean() > 0.7:
            eye |= g
    # From corner to corner a row is nothing but eye.
    for j in np.where((np.abs(ys[:, 0]) < 0.075))[0]:
        on = np.where(eye[j] & np.isin(spot[j], ["w", "p", "c", "l"]) & (np.abs(xs[j]) < 0.12))[0]
        if len(on) > 0.4 * (on[-1:].sum() - on[:1].sum() + 1) > 1:
            gap = (cols > on[0]) & (cols < on[-1]) & np.isin(spot[j], ["s", "?"])
            spot[j, gap & (np.abs(xs[j]) < max(half, 0.03))] = "c"
            spot[j, gap & (spot[j] == "s")] = "?"
            eye[j, on[0]:on[-1] + 1] = True
    return nd.binary_dilation(eye, iterations=int(0.008 * UNIT))


def cells(pic, lab, tones=False):
    """The labels on the net of the engine, and the colours of each cell."""
    n = int(round(STEP * UNIT))
    x0, y0 = (int(round(c)) for c in pic.px(LEFT, TOP))
    x0, y0 = max(0, x0), max(0, y0)
    part = lab[y0:y0 + n * HIGH, x0:x0 + n * WIDE]
    if part.shape != (n * HIGH, n * WIDE):
        part = np.pad(part, ((0, n * HIGH - part.shape[0]), (0, n * WIDE - part.shape[1])), constant_values="?")
    share = {k: (part == k).reshape(HIGH, n, WIDE, n).mean((1, 3)) for k in "swldpchb?"}
    names = np.array(list(share))
    out = names[np.stack(list(share.values())).argmax(0)]
    # Lines are thin: a third of a cell is enough.
    out[(share["d"] > 0.34) & ~np.isin(out, ["h", "b", "p"])] = "d"
    out[share["b"] > 0.34] = "b"
    rgb = pic.rgb[y0:y0 + n * HIGH, x0:x0 + n * WIDE]
    if rgb.shape[:2] != (n * HIGH, n * WIDE):
        rgb = np.pad(rgb, ((0, n * HIGH - rgb.shape[0]), (0, n * WIDE - rgb.shape[1]), (0, 0)), constant_values=1.0)
    mean = (255 * rgb.reshape(HIGH, n, WIDE, n, 3).mean((1, 3))).round().astype(int)
    return ["".join(r) for r in out], ["".join("%02x%02x%02x" % tuple(c) for c in r) for r in mean]


def jaw(pic, skin, lab, hair):
    """The outline of the lower face, from the chin up both sides: place, how sure, and whether hair
    hides what lies beyond."""
    # Along rays from the middle of the face: where skin ends, or a line runs across it.
    mid = pic.px(0, 0.26)
    light = nd.gaussian_filter(pic.lab[..., 0], 0.6 * pic.soft)
    own = (lab == "s").astype(float)
    turns = np.radians(np.arange(-112, 113, 2.0))
    radii = np.arange(0.12, 0.47, 0.0025) * UNIT
    x = mid[0] + np.sin(turns)[:, None] * radii
    y = mid[1] + np.cos(turns)[:, None] * radii
    at = lambda a: nd.map_coordinates(a, [y, x], order=1, mode="nearest")
    l, s, h = at(light), at(own), at(hair.astype(float))
    n = 8
    back = lambda a, k: np.concatenate([np.repeat(a[:, :1], k, 1), a[:, :-k]], 1)
    ahead = lambda a, k: np.concatenate([a[:, k:], np.repeat(a[:, -1:], k, 1)], 1)
    before = sum(back(s, k) for k in range(3, 3 + n)) / n
    after = sum(ahead(s, k) for k in range(3, 3 + n)) / n
    around = np.minimum(back(l, 6), ahead(l, 6))
    line = np.clip((around - l) / 14, 0, 1.2)
    step = np.clip((back(l, 4) - ahead(l, 4)) / 16, 0, 1)
    edge = before * (0.8 * np.clip(before - after, 0, 1) + 0.9 * line + 0.35 * step)
    # The way round the chin that keeps to the edges and does not jump.
    chin = np.linalg.norm(np.array(pic.px(0, 0)) - mid)
    usual = np.interp(np.abs(np.degrees(turns)), [0, 25, 50, 75, 95, 112], [chin / UNIT, 0.262, 0.268, 0.290, 0.300, 0.305]) * UNIT
    cost = -edge + 0.55 * ((radii[None] - usual[:, None]) / (0.085 * UNIT)) ** 2
    cost[len(turns) // 2] += np.abs(radii - chin) / (0.004 * UNIT)
    best, came = cost.copy(), np.zeros(cost.shape, int)
    reach = 9
    for i in range(1, len(turns)):
        prev = np.full((2 * reach + 1, len(radii)), np.inf)
        for d in range(-reach, reach + 1):
            j = np.arange(len(radii)) + d
            ok = (j >= 0) & (j < len(radii))
            prev[d + reach, ok] = best[i - 1, j[ok]] + 0.020 * d * d
        came[i] = prev.argmin(0) - reach
        best[i] = cost[i] + prev.min(0)
    k = int(best[-1].argmin())
    way = [k]
    for i in range(len(turns) - 1, 0, -1):
        k = int(np.clip(k + came[i, k], 0, len(radii) - 1))
        way.append(k)
    way = np.array(way[::-1])
    out = []
    for i, k in enumerate(way):
        u, v = pic.head(x[i, k], y[i, k])
        if v < 0.012 or v > 0.42:
            continue
        beyond = h[i, k:k + 12].mean() if k + 2 < len(radii) else 1.0
        sure = float(np.clip(1.3 * edge[i, k], 0, 1))
        # Beside the cheek hair lies before the face more often than behind it.
        hidden = beyond > 0.5 and v > 0.10
        if sure > 0.18:
            out.append([round(u, 4), round(v, 4), round(sure * (0.5 if hidden else 1.0), 3), int(hidden)])
    return out


def pieces(mask, least):
    """The connected pieces of a mask with their size, box (u0, v0, u1, v1) and pixels."""
    marks, n = nd.label(mask)
    if not n:
        return []
    size = nd.sum(mask, marks, range(1, n + 1))
    return [(int(size[k]), nd.find_objects(marks)[k], marks == k + 1) for k in range(n) if size[k] >= least * UNIT ** 2]


def span(pic, box):
    (u0, v1), (u1, v0) = pic.head(box[1].start, box[0].start), pic.head(box[1].stop, box[0].stop)
    return u0, v0, u1, v1


def find_brows(pic, lab, eyes, hair, given):
    """Marks the brows with a label of their own. Returns the pixels of each side."""
    out = [None, None]
    rim, shade = nd.binary_dilation(hair, iterations=int(0.009 * UNIT)), nd.binary_dilation(hair, iterations=int(0.028 * UNIT))
    lines = [[pic.small(p) for p in b] for b in given]
    for side in (0, 1):
        ex, ey = pic.head(*pic.small(eyes[side]))
        mine = next((b for b in lines if abs(pic.head(*b[1])[0] - ex) < 0.17), None)
        if mine:
            (ax, ay), (bx, by), (cx, cy) = mine
            t = np.linspace(0, 1, 60)
            # A curve through all three places, thickest in its middle.
            k = np.hypot(bx - ax, by - ay) / max(1, np.hypot(bx - ax, by - ay) + np.hypot(cx - bx, cy - by))
            mx, my = [(m - (1 - k) ** 2 * a - k ** 2 * c) / (2 * k * (1 - k)) for m, a, c in ((bx, ax, cx), (by, ay, cy))]
            x, y = [(1 - t) ** 2 * a + 2 * t * (1 - t) * m + t ** 2 * c for a, m, c in ((ax, mx, cx), (ay, my, cy))]
            im = Image.new("L", (pic.w, pic.h))
            ImageDraw.Draw(im).line(list(zip(x, y)), fill=255, width=int(0.045 * UNIT))
            near = np.asarray(im) > 0
            mask = near & np.isin(lab, ["d", "c", "h", "?"])
            out[side] = mask if mask.sum() > 0.0002 * UNIT ** 2 else near & nd.binary_erosion(near, iterations=int(0.016 * UNIT))
            continue
        ys, xs = np.mgrid[0:pic.h, 0:pic.w]
        u, v = pic.head(xs, ys)
        band = (np.abs(u - ex) < 0.175) & (v > ey - 0.05) & (v < ey + 0.30)
        # Hair has an outline too, and what hangs together with the eye is its lid.
        some = np.isin(lab, ["d", "c", "p", "l"]) & band & ~rim
        some = nd.binary_closing(some, iterations=2) & band & ~rim
        best = None
        for size, box, mask in pieces(some, 0.00012):
            u0, v0, u1, v1 = span(pic, box)
            wide, high = u1 - u0, v1 - v0
            thick = size / UNIT ** 2 / max(math.hypot(wide, high), 1e-6)
            ys, xs = np.nonzero(mask)
            ub, vb = pic.head(xs, ys)
            low = float(np.median(vb)) - ey
            # What comes down to the iris is the lid.
            if low < 0.05 or ((np.abs(ub - ex) < 0.05) & (vb < ey + 0.045)).any() or wide < 0.045 or wide < 1.1 * high or thick > 0.055:
                continue
            # A short thin line close over the lashes is the fold of the lid.
            if thick < 0.0085 and low < 0.095 and wide < 0.125:
                continue
            # The outline of a fringe runs along the hair.
            along = float(shade[mask].mean())
            score = wide + 1.2 * thick + 0.35 * min(low, 0.14) - 0.5 * max(0.0, low - 0.17) - 0.3 * abs(0.5 * (u0 + u1) - ex) - 0.16 * along
            if best is None or score > best[0]:
                best = (score, mask)
        if best:
            out[side] = best[1]
    # A brow that differs much from the other is something else.
    if out[0] is not None and out[1] is not None:
        a, b = (m.sum() for m in out)
        if min(a, b) < 0.18 * max(a, b):
            out[0 if a < b else 1] = None
    for m in out:
        if m is not None:
            lab[m] = "b"
    return out


def find_mouth(pic, skin, lab, given, axis):
    """Corners, height of its middle, and what kind of mouth: line, open or lips."""
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    u, v = pic.head(xs, ys)
    if given:
        a, b = sorted((pic.head(*pic.small(p)) for p in given), key=lambda p: p[0])
        zone = (u > a[0] - 0.01) & (u < b[0] + 0.01) & (v > min(a[1], b[1]) - 0.08) & (v < max(a[1], b[1]) + 0.05)
    else:
        zone = (np.abs(u - axis(v)) < 0.165) & (v > 0.050) & (v < 0.235)
    # Lines on the mouth are fainter than others: anything clearly off the skin.
    off = nd.gaussian_filter(skin.far(pic.lab), 0.5 * pic.soft)
    some = zone & ((np.isin(lab, ["d", "c", "w"])) | (off > 0.62 * skin.near) & (lab != "h"))
    some = nd.binary_closing(some, iterations=int(0.006 * UNIT)) & zone
    # A faint line on a small or soft drawing: darker than what lies over and under it.
    l = nd.gaussian_filter(pic.lab[..., 0], 0.4 * pic.soft)
    faint = (nd.grey_closing(l, size=(int(0.05 * UNIT), 3)) - l) * (zone & (lab != "h"))
    mid = zone & (np.abs(u - axis(v)) < 0.055) & (v > 0.075) & (v < 0.205)
    faint = nd.binary_closing(faint > max(2.5, 0.40 * faint[mid].max(initial=0.0)), np.ones((5, int(0.055 * UNIT)))) & zone
    best = None
    for mask_ in (some, faint):
        for size, box, mask in pieces(mask_, 0.00004):
            u0, v0, u1, v1 = span(pic, box)
            wide, high = u1 - u0, v1 - v0
            off_ = 0.5 * (u0 + u1) - float(axis(0.5 * (v0 + v1)))
            if not given and (wide < 0.035 or abs(off_) > 0.075 or wide < 0.9 * high):
                continue
            score = wide - 0.7 * abs(off_) + 0.4 * min(high, 0.08) - 0.6 * abs(0.5 * (v0 + v1) - 0.135)
            if best is None or score > best[0]:
                best = (score, size, (u0, v0, u1, v1), mask)
        if best:
            break
    if best is None:
        if not given:
            return None
        return {"a": a, "b": b, "v": 0.5 * (a[1] + b[1]), "kind": "line", "smile": 0.0, "mask": None, "high": 0.0}
    _, size, (u0, v0, u1, v1), mask = best
    cols = np.where(mask.any(0))[0]
    top = np.array([np.where(mask[:, c])[0][0] for c in cols])
    low = np.array([np.where(mask[:, c])[0][-1] for c in cols])
    x = (cols - cols.mean()) / max(1.0, 0.5 * np.ptp(cols))
    ends, mids = np.abs(x) > 0.78, np.abs(x) < 0.30
    line = 0.5 * (top + low)
    high = float(np.median((low - top)[mids])) / UNIT
    a = pic.head(cols[0], line[x < -0.85].mean())
    b = pic.head(cols[-1], line[x > 0.85].mean())
    inside = nd.binary_erosion(mask, iterations=2)
    tone = np.median(pic.lab[inside if inside.sum() > 30 else mask], axis=0)
    # The upper lip bends over an open mouth, the line between the lips runs through closed ones.
    smile = float((line[mids].mean() - line[ends].mean()) / UNIT)
    # Down through its middle: a dark line between two lips, or one dark or red place.
    x = cols[mids]
    down = np.array([[np.median(pic.lab[np.clip(np.round(t + q * (b - t)).astype(int) + k, 0, pic.h - 1), x], axis=0) for k in (0, 1)] for t, b, q in ((top[mids], low[mids], q) for q in np.linspace(0, 1, 17))]).mean(1)
    lum = down[:, 0]
    k = 2 + int(lum[2:14].argmin())
    dip = min(lum[max(0, k - 6):k].max(), lum[k + 1:k + 7].max()) - lum[k]
    kind = "line"
    if high > 0.018 + 2 * pic.soft / UNIT:
        beside = np.concatenate([down[2:max(3, k - 1)], down[min(k + 2, 14):15]])
        own = skin.far(beside) > 1.2 * skin.near
        redder = np.median(beside[own][:, 1]) - skin.tone[1] if own.sum() > 2 else 0.0
        # The tongue lies lighter under the dark of an open mouth.
        tongue = np.median(lum[min(k + 2, 13):14]) - np.median(lum[2:max(3, k - 1)]) > 12 and k > 4 and high > 0.05
        if dip > 9 and high < 0.10 and not tongue:
            kind = "lips" if redder > 3.5 else "line"
        elif skin.far(down[2:15]).mean() > skin.near:
            kind = "open"
    if kind == "lips":
        # Their colour lies beside the line, not in it, and not where the skin begins.
        flesh = pic.lab[inside]
        flesh = flesh[(skin.far(flesh) > skin.near) & (flesh[:, 0] > lum[k] + 6)]
        tone = np.median(flesh, axis=0) if len(flesh) > 30 else tone
    v_mid = pic.head(0, line[mids].mean())[1]
    if kind == "open":
        v_mid = pic.head(0, top[mids].mean())[1] - 0.008
    elif kind == "lips":
        v_mid = pic.head(0, (top + (low - top) * k / 16)[mids].mean())[1]
    return {"a": a, "b": b, "v": v_mid, "kind": kind, "smile": smile, "mask": mask, "high": high, "tone": tone}


def find_nose(pic, skin, lab, axis, mouth):
    """Its tip: the lowest mark between eyes and mouth near the middle of the face."""
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    u, v = pic.head(xs, ys)
    over = max(0.165, (mouth["v"] + 0.035 + (0.5 * mouth["high"] if mouth["kind"] != "open" else 0.0)) if mouth else 0.0)
    off = nd.gaussian_filter(skin.far(pic.lab), 0.5 * pic.soft)
    zone = (np.abs(u - axis(v)) < 0.115) & (v > over) & (v < 0.335)
    # Drawn lines say more than a shade.
    for some in (np.isin(lab, ["d", "c"]), off > 0.75 * skin.near):
        found = [(span(pic, box), mask) for _, box, mask in pieces(zone & some, 0.00001)]
        found = [(s, m) for s, m in found if s[3] - s[1] < 0.17 and s[2] - s[0] < 0.13]
        if found:
            break
    else:
        return None
    # Its point is where the mark sticks out, a little over its lower end. Nostrils lie on both sides.
    low = min(s[1] for s, _ in found)
    near = [np.nonzero(m) for s, m in found if s[1] < low + 0.030]
    x, y = np.concatenate([n[1] for n in near]), np.concatenate([n[0] for n in near])
    tip = x[pic.head(0, y)[1] < low + 0.030]
    return 0.5 * (pic.head(tip.min(), 0)[0] + pic.head(tip.max(), 0)[0]), low + 0.010


def polygon(pic, mask, least=0.0010):
    """The outline of a mask in head heights, with as few points as it needs."""
    c = max(measure.find_contours(nd.gaussian_filter(np.pad(mask.astype(float), 3), 1.0), 0.5), key=len, default=None)
    if c is None or len(c) < 6:
        return None
    c = measure.approximate_polygon(c - 3, least * UNIT)[:-1]
    if len(c) < 3:
        return None
    if len(c) > 120:
        c = c[np.linspace(0, len(c) - 1, 120).astype(int)]
    return [[round(q, 4) for q in pic.head(x, y)] for y, x in c]


def find_marks(pic, skin, lab, hair, eyes, lids, brows, mouth, outline, axis):
    """What else is on the face: moles, freckles, scars, paint, as outlines with their colour."""
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    u, v = pic.head(xs, ys)
    # Inside the outline of the face, a little off it.
    left = sorted((p[1], p[0]) for p in outline if p[0] < 0)
    right = sorted((p[1], p[0]) for p in outline if p[0] >= 0)
    if len(left) < 4 or len(right) < 4:
        return []
    side = lambda pts: np.interp(v, [p[0] for p in pts], [p[1] for p in pts])
    inside = (v > 0.018) & (v < 0.62) & (u > side(left) + 0.012) & (u < side(right) - 0.012)
    free = inside & ~nd.binary_dilation(hair, iterations=int(0.010 * UNIT)) & ~lids
    for m in brows:
        if m is not None:
            free &= ~nd.binary_dilation(m, iterations=int(0.012 * UNIT))
    if mouth and mouth["mask"] is not None:
        free &= ~nd.binary_dilation(mouth["mask"], iterations=int(0.018 * UNIT))
    free &= ~((np.abs(u - axis(v)) < 0.10) & (v > 0.165) & (v < 0.42))
    some = free & np.isin(lab, ["d", "c", "w"]) & ~skin.alike(pic.lab)
    # What a line runs out of the face with is hair or an ornament.
    border = nd.binary_dilation(~free, iterations=1) & free
    by_hair = nd.binary_dilation(hair, iterations=int(0.075 * UNIT))
    out = []
    for size, box, mask in pieces(some, 0.000025):
        u0, v0, u1, v1 = span(pic, box)
        wide, high, area = u1 - u0, v1 - v0, size / UNIT ** 2
        if area > 0.05 or (mask & border).sum() > 0.25 * math.sqrt(size):
            continue
        core = nd.binary_erosion(mask, iterations=1)
        tone = np.median(pic.lab[core if core.sum() > 8 else mask], axis=0)
        # Lines of the drawing are thin for their length and black; a scar has a colour.
        fat = 2 * nd.distance_transform_edt(np.pad(mask[box], 1)).max() / UNIT / max(wide, high)
        # In a small picture lines are blurred: grey, and lighter than ink.
        inky = math.hypot(tone[1], tone[2]) < 16 and tone[0] < (38 if tone[0] < 38 or math.hypot(tone[1], tone[2]) > 13 else 66)
        if fat < 0.05 or (inky and fat < 0.45) or (area < 0.00016 and fat < 0.45):
            continue
        # A small picture does not show a small thing well enough to copy it.
        if pic.k > 3 and area < 0.0008 and np.linalg.norm(tone - skin.tone) < 45:
            continue
        # On the forehead a loose lock is likelier than a mark.
        if 0.5 * (v0 + v1) > EYE + 0.08 and (fat < 0.40 or (mask & by_hair).any()):
            continue
        p = polygon(pic, mask, 0.0008 if area < 0.0006 else 0.0015)
        if p:
            out.append({"color": hexed(tone), "points": p, "area": area})
    out.sort(key=lambda m: -m["area"])
    return out[:60]


def beard(pic, skin, lab, seeds, outline):
    """Hair on chin and jaw."""
    if not seeds:
        return []
    tones = [pic.tone(p) for p in seeds if 0 <= round(pic.small(p)[0]) < pic.w and 0 <= round(pic.small(p)[1]) < pic.h]
    if not tones:
        return []
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    u, v = pic.head(xs, ys)
    far = np.min([np.linalg.norm((pic.lab - t) * [0.6, 1, 1], axis=-1) for t in tones], axis=0)
    some = (far < 13) & (skin.far(pic.lab) > skin.near) & (np.abs(u) < 0.26) & (v > -0.02) & (v < 0.26)
    some = nd.binary_opening(some, iterations=2)
    all_ = np.zeros(some.shape, bool)
    for size, box, mask in pieces(some, 0.0006):
        u0, v0, u1, v1 = span(pic, box)
        # On the chin, or beside the mouth, not hair that hangs there.
        if u0 > 0.10 or u1 < -0.10 or v1 > 0.25:
            continue
        all_ |= mask
    if not (all_ & (np.abs(u) < 0.10) & (v < 0.09)).any():
        return []
    # One of our own: it goes round the chin, where a picture from in front shows only a rim.
    wide = float(np.ptp(np.percentile(u[all_], [2, 98])))
    word = "beard" if wide > 0.34 and np.percentile(v[all_], 95) > 0.13 else "goatee"
    return [f'mark("{word}", color="{hexed(np.median(pic.lab[all_], axis=0))}", size={min(1.14, max(0.8, wide / (0.42 if word == "beard" else 0.20))):.2f})']


def engine(seen):
    """The engine searches the face. Runs through node, as everything of the skill does."""
    try:
        run = subprocess.run(["node", os.path.join(HERE, "anime.mjs"), "read", "-"], input=json.dumps(seen), capture_output=True, text=True)
    except FileNotFoundError:
        sys.exit("ERR this needs node on the PATH")
    if run.returncode:
        sys.exit(run.stderr.strip() or run.stdout.strip())
    return json.loads(run.stdout)


def fill(pic, shapes):
    im = Image.new("L", (pic.w, pic.h))
    d = ImageDraw.Draw(im)
    for s in shapes:
        d.polygon([pic.px(*p) for p in s], fill=255)
    return np.asarray(im) > 0


def show(pic, got, path, name):
    """The picture, and over it what the engine found: lids, irises, lashes, brows, jaw and mouth."""
    x0, y0 = (int(c) for c in pic.px(-0.45, 0.72))
    x1, y1 = (int(c) for c in pic.px(0.45, -0.06))
    big = pic.im.convert("RGB")
    left = big.crop((max(0, x0), max(0, y0), x1, y1))
    over = Image.blend(big, Image.new("RGB", big.size, "white"), 0.35)
    veil = np.asarray(over).copy()
    lash, brow = fill(pic, got["draw"]["lash"]), fill(pic, got["draw"]["brow"])
    veil[lash] = (0.35 * veil[lash] + 0.65 * np.array([60, 60, 200])).astype("uint8")
    veil[brow] = (0.35 * veil[brow] + 0.65 * np.array([200, 90, 0])).astype("uint8")
    over = Image.fromarray(veil)
    d = ImageDraw.Draw(over)
    for key, tint, closed in (("jaw", (0, 140, 70), False), ("lids", (225, 30, 60), True), ("iris", (150, 40, 190), True)):
        for s in got["draw"][key]:
            p = [pic.px(*q) for q in s]
            d.line(p + p[:1] if closed else p, fill=tint, width=3)
    right = over.crop((max(0, x0), max(0, y0), x1, y1))
    out = Image.new("RGB", (left.width + right.width + 10, left.height), "white")
    out.paste(left, (0, 0))
    out.paste(right, (left.width + 10, 0))
    out.save(path)


def expression(mouth, closed):
    """Which face of the engine comes nearest to what the picture does."""
    if closed == "both":
        return "happy" if mouth and mouth["kind"] == "open" else "blink"
    if not mouth:
        return "calm"
    if mouth["kind"] == "open":
        return "aa" if mouth["smile"] < 0.004 else "laugh"
    if mouth["smile"] > 0.012:
        return "smile"
    if mouth["smile"] < -0.008:
        return "sad"
    return "calm"


def make(picture, opt):
    stem = lambda path: os.path.splitext(os.path.abspath(path))[0]
    out, view = opt.get("out", ["face.sculta"])[0], opt.get("show", ["face.png"])[0]
    if stem(out) == stem(picture) or os.path.abspath(view) == os.path.abspath(picture):
        sys.exit("ERR choose another name with --out and --show: this one would write over your picture")
    if len(opt["eyes"]) != 2:
        sys.exit("ERR --eyes takes both eyes; for one that is hidden the place where it must be")
    eyes = sorted((numbers(p, 2) for p in opt["eyes"]), key=lambda p: p[0])
    chin = numbers(opt["chin"][0], 2)
    who = opt.get("who", ["girl"])[0]
    if who not in BASES:
        sys.exit(f"ERR --who is one of {', '.join(BASES)}")
    closed = opt.get("closed", [""])[0]
    pic = Picture(picture, eyes, chin)
    seeds = [numbers(p, 2) for p in opt.get("hair", [])]
    skin = Skin(pic, eyes, [numbers(p, 2) for p in opt.get("skin", [])])
    hair = hair_of(pic, picture, eyes, chin, seeds)
    lab = labels(pic, skin, hair)
    for box in opt.get("not", []):
        x, y, w, h = numbers(box, 4)
        (a, b), (c, d) = pic.small((x, y)), pic.small((x + w, y + h))
        lab[max(0, int(min(b, d))):int(max(b, d)), max(0, int(min(a, c))):int(max(a, c))] = "?"
    lids = inside_eyes(pic, skin, lab, eyes)
    outline = jaw(pic, skin, lab, hair)
    # The middle of the face runs from the chin to between the eyes.
    mids = [pic.head(*pic.small(e)) for e in eyes]
    between = 0.5 * (mids[0][0] + mids[1][0])
    axis = lambda v: between * np.clip(np.asarray(v) / EYE, 0, 1.2)
    given = [opt["brow"][i:i + 3] for i in range(0, len(opt.get("brow", [])), 3)]
    if any(len(b) != 3 for b in given):
        sys.exit("ERR --brow takes three places for each brow")
    brows = find_brows(pic, lab, eyes, hair, [[numbers(p, 2) for p in b] for b in given])
    mouth = find_mouth(pic, skin, lab, [numbers(p, 2) for p in opt.get("mouth", [])], axis)
    nose = pic.head(*pic.small(numbers(opt["nose"][0], 2))) if "nose" in opt else find_nose(pic, skin, lab, axis, mouth)
    # How much of each eye shows.
    clear = []
    for k, (u, v) in enumerate(mids):
        x, y = pic.px(u, v)
        r = (int(0.065 * UNIT), int(0.045 * UNIT))
        spot = lab[max(0, int(y) - r[1]):int(y) + r[1], max(0, int(x) - r[0]):int(x) + r[0]]
        shows = 1 - float(np.isin(spot, ["h", "?"]).mean()) if spot.size else 0.0
        clear.append(0.0 if closed in ("both", ("left", "right")[k]) else round(shows if shows > 0.45 else 0.0, 3))
    hairy = [] if opt.get("marks", [""])[0] == "none" else beard(pic, skin, lab, seeds, outline)
    marks = [] if opt.get("marks", [""])[0] == "none" else find_marks(pic, skin, lab, hair, eyes, lids, brows, mouth, outline, axis)
    # Round the eyes only what belongs to them counts.
    ys, xs = np.mgrid[0:pic.h, 0:pic.w]
    u, v = pic.head(xs, ys)
    for ex, ey in mids:
        lab[(np.abs(u - ex) < 0.175) & (np.abs(v - ey) < 0.14) & ~lids & np.isin(lab, ["w", "d", "p", "c", "l"])] = "?"
    rows, tones = cells(pic, lab)
    seen = {
        "who": who,
        "turn": float(opt["turn"][0]) if "turn" in opt else None,
        "net": {"step": STEP, "left": LEFT, "top": TOP, "rows": rows, "tones": tones},
        "eyes": [[round(c, 4) for c in m] for m in mids],
        "clear": clear,
        "jaw": outline,
        "nose": nose and [round(c, 4) for c in nose],
        "mouth": None if not mouth else [[round(c, 4) for c in mouth["a"]], [round(c, 4) for c in mouth["b"]], round(mouth["v"], 4)],
        "marks": [{"color": m["color"], "points": m["points"]} for m in marks],
    }
    if "json" in opt:
        with open(opt["json"][0], "w") as f:
            json.dump(seen, f)
    got = engine(seen)
    parts = [f'body(skin="{hexed(skin.tone)}")', *got["parts"]]
    # The skull ends a little under the top of the hair.
    if hair.any():
        x, y = pic.px(0, 0.5)
        column = np.where(hair[:, int(x - 0.12 * UNIT):int(x + 0.12 * UNIT)].any(1))[0]
        if len(column) and column[0] > 2:
            k = got["over"] / EYE
            top = pic.head(0, column[0])[1] * k - 0.075
            crown = min(1.04, max(0.91, (top - got["over"]) / (1 - got["over"])))
            if abs(crown - 1) > 0.015:
                k = next((i for i, p in enumerate(parts) if p.startswith("head(")), None)
                if k is None:
                    parts.insert(1, f"head(crown={crown:.2f})")
                else:
                    parts[k] = parts[k][:-1] + f", crown={crown:.2f})"
    # Lines take the colour they have on the picture.
    lash = fill(pic, got["draw"]["lash"]) & (lab == "d")
    if lash.sum() > 60:
        own = pic.lab[lash]
        tone = np.median(own[own[:, 0] <= np.percentile(own[:, 0], 35)], axis=0)
        # What the small size of a picture took from them they get back.
        tone = skin.tone + (tone - skin.tone) * float(np.interp(pic.k, [2.0, 7.0], [1.0, 1.35]))
        tone = hexed(np.array([max(6.0, tone[0]), *tone[1:]]))
        parts = [p.replace("lashes(", "lashes(", 1)[:-1] + f', color="{tone}")' if p.startswith("lashes(") else p for p in parts]
    both = [m for m in brows if m is not None]
    if both:
        all_ = np.any(both, axis=0)
        core = nd.binary_erosion(all_, iterations=2)
        tone = hexed(np.median(pic.lab[core if core.sum() > 40 else all_], axis=0))
        parts = [p[:-1] + f', color="{tone}")' if p.startswith("brows(") else p for p in parts]
    if mouth and mouth["kind"] == "lips" and opt.get("marks", [""])[0] != "none":
        # Ours are a third as high as they are wide before they are told how full to be.
        full = min(1.8, max(0.6, (mouth["high"] - 0.004) / (0.0264 * EYE / got["over"])))
        k = next((i for i, p in enumerate(parts) if p.startswith("mouth(")), None)
        lips = f'lips="{hexed(mouth["tone"])}", full={full:.2f}'
        if k is None:
            parts.append(f"mouth({lips})")
        else:
            parts[k] = parts[k][:-1] + f", {lips})"
    # Colour in the cheeks.
    red = []
    for u in (mids[0][0] - 0.03, mids[1][0] + 0.03):
        x, y = pic.px(u, 0.255)
        r = int(0.030 * UNIT)
        spot, own = pic.lab[max(0, int(y) - r):int(y) + r, max(0, int(x) - r):int(x) + r], lab[max(0, int(y) - r):int(y) + r, max(0, int(x) - r):int(x) + r]
        near = np.isin(own, ["s", "c", "?"])
        if near.mean() > 0.6:
            red.append(float(np.median(spot[near][:, 1])) - skin.tone[1])
    blush = float(np.clip(0.10 + 0.075 * max(red), 0.0, 1.0)) if red else None
    if blush is not None:
        k = next((i for i, p in enumerate(parts) if p.startswith("head(")), None)
        if k is None:
            parts.insert(1, f"head(blush={blush:.2f})")
        else:
            parts[k] = parts[k][:-1] + f", blush={blush:.2f})"
    face = expression(mouth, closed)
    parts += hairy
    with open(out, "w") as f:
        # Read by the other tools: how high the eyes lie over the chin on this model, and its turn.
        f.write(f"# face of {who}: eyes {got['over']:.4f} over the chin, turned {got['turn']:g}, tilted {pic.roll:.1f}\n")
        f.write("_face = [\n  " + ",\n  ".join(parts) + ",\n]\n")
    show(pic, got, view, who)
    score = ", ".join(f"{k} {100 * v:.0f}%" for k, v in got["score"].items())
    print(f"{out}: turned {got['turn']:g} degrees; covered: {score or 'no open eye'}")
    print(f'the picture looks like face="{face}"')
    said = []
    if not outline:
        said.append("the outline of the jaw does not show")
    if closed != "both" and "eyes" not in got["score"]:
        said.append("no open eye was found: check --eyes, or use --closed")
    if not both:
        said.append("no brow was found: give three places with --brow, or choose one")
    if mouth is None:
        said.append("no mouth was found: give both corners with --mouth")
    for s in said:
        print(f"NOTE {s}")
    print(f"{view}: look at it before you go on")


KNOWN = ("eyes", "chin", "who", "hair", "turn", "skin", "mouth", "nose", "brow", "not", "closed", "marks", "out", "show", "json")


def main(args):
    opt, rest, key = {}, [], None
    for a in args:
        if a.startswith("--"):
            key = a[2:]
            if key not in KNOWN:
                sys.exit(f"ERR no such option: {a}\n\n{__doc__.strip()}")
            opt.setdefault(key, [])
        elif key is None:
            rest.append(a)
        else:
            opt[key].append(a)
    if len(rest) != 1 or not all(opt.get(k) for k in ("eyes", "chin")):
        sys.exit(__doc__.strip())
    empty = [k for k, v in opt.items() if not v]
    if empty:
        sys.exit(f"ERR --{empty[0]} needs a value")
    make(rest[0], opt)


if __name__ == "__main__":
    main(sys.argv[1:])
