#!/usr/bin/env python3
"""Make hair after a picture: finds the hair, its points and gaps, and writes every lock as a strand.

  python3 picture.py hair PICTURE --eyes x,y x,y --chin x,y --hair x,y [x,y ...] [--face face.sculta] [--shoulders x,y x,y] [--turn DEG] [--box x,y,w,h] [--not x,y ...]
                  [--erase x,y,w,h ...] [--tail x,y x,y [x,y ...]] [--part x,y] [--back LENGTH] [--wave 0..1] [--curls 0..1] [--out hair.sculta] [--show hair.png]

All places are pixels of the picture (see `picture.py look`).
  --eyes           both pupils (or one place between the eyes, if only one shows)
  --chin           the tip of the chin
  --hair           places on the hair, one in every tone it has: lit, shaded, a light, the far side
  --face           what `picture.py face` wrote: the turn of the head, and how high its eyes lie
  --turn           degrees the head is turned to the viewer's right, negative to the left; without it
                   and without --face the turn is measured on the hair, and printed
  --shoulders      the two joints of the shoulders, for hair that hangs down to them or further
  --box            only this part of the picture, if others stand beside the figure
  --not            places that look like hair and are not: a hat, clothes of the same colour
  --erase          boxes with something of the very colour of the hair: a brow that touches it, a beard
  --tail           a tied tail: its tie, places on the way if it bends, and its tip; once for each
  --part           where the hair parts or grows from, if that is not the middle of the crown
  --back           length of the back below the middle of the head, if the picture does not show it
  --wave, --curls  wavy hair, ringlets

Look at --show before using the result: the outline must hold the hair and nothing else, with a line
for every lock. Needs numpy, pillow and scikit-image (pip install numpy pillow scikit-image).
"""
import math
import os
import re
import sys

try:
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy import ndimage as nd
    from scipy import sparse
    from scipy.sparse import csgraph
    from skimage import color, graph, measure
except ImportError as e:
    sys.exit(f"ERR {e.name} is missing: pip install numpy pillow scikit-image")

from picture import load, numbers

UNIT = 480      # pixels to a head height, chin to crown, in the working picture
EYE = 0.395     # height of the eyes over the chin on the model, in head heights
EYES_APART = 0.360  # between the pupils of the model, in head heights
CROWN = 1.085   # least height of the hair at the crown
NECK = 0.375    # from the chin down to the joints of the shoulders
MIDDLE = 0.60   # height of the widest line of the head
CHIN_Z, MID_Z = 0.0, -0.335
THICK = 0.022      # what a lock adds to the outline by its own thickness


def opened(m, r):
    return grow(shrink(m, r), r)


def shrink(m, r):
    return nd.distance_transform_edt(np.pad(m, 1))[1:-1, 1:-1] > r * UNIT


def grow(m, r):
    return nd.distance_transform_edt(~m) <= r * UNIT if m.any() else m


class Picture:
    """The part of the picture round the head, in a fixed scale. `px` and `head` change places."""

    def __init__(self, path, eyes, chin, turn, over=EYE):
        im = load(path)
        self.unit = (chin[1] - eyes[1]) / over
        if self.unit < 40:
            sys.exit("ERR the head is too small in this picture, or --eyes and --chin are mixed up")
        self.chin, self.turn = chin, math.radians(turn)
        x0, x1, y0, y1 = (chin[0] - 1.7 * self.unit, chin[0] + 1.7 * self.unit, chin[1] - 1.9 * self.unit, chin[1] + 2.6 * self.unit)
        box = [max(0, int(x0)), max(0, int(y0)), min(im.width, int(x1)), min(im.height, int(y1))]
        self.box, self.k = box, UNIT / self.unit
        crop = im.crop(box)
        self.im = crop.resize((max(8, round(crop.width * self.k)), max(8, round(crop.height * self.k))), Image.LANCZOS)
        self.lab = color.rgb2lab(np.asarray(self.im, float) / 255)
        self.lab = nd.gaussian_filter(self.lab, (0.8, 0.8, 0))
        self.h, self.w = self.lab.shape[:2]

    def given(self, u, v):
        """Head heights to a pixel of the picture."""
        return (self.chin[0] + u * self.unit, self.chin[1] - v * self.unit)

    def small(self, p):
        """Pixel of the picture to pixel of the working picture."""
        return ((p[0] - self.box[0]) * self.k, (p[1] - self.box[1]) * self.k)

    def head(self, x, y):
        """Pixel of the working picture to head heights from the chin."""
        cx, cy = self.small(self.chin)
        return ((x - cx) / UNIT, (cy - y) / UNIT)

    def px(self, u, v):
        cx, cy = self.small(self.chin)
        return (cx + u * UNIT, cy - v * UNIT)

    def tone(self, p):
        x, y = (int(round(c)) for c in self.small(p))
        if not (0 <= x < self.w and 0 <= y < self.h):
            sys.exit(f"ERR {p[0]:g},{p[1]:g} is too far from the head, or outside the picture")
        r = max(2, UNIT // 120)
        return np.median(self.lab[max(0, y - r):y + r + 1, max(0, x - r):x + r + 1].reshape(-1, 3), axis=0)

    def middle(self):
        """Where the axis of the head lies to the right of the chin."""
        return (MID_Z - CHIN_Z) * math.sin(self.turn)


def between(pic, seeds, tones):
    """The tones hair takes on its way from one marked place to the next, where it fades from colour
    to colour without a line."""
    out = []
    for i, p in enumerate(seeds):
        for j in range(i):
            (ax, ay), (bx, by) = pic.small(p), pic.small(seeds[j])
            long = math.hypot(bx - ax, by - ay) / UNIT
            if not 0.03 < long < 0.42 or np.linalg.norm(tones[i] - tones[j]) < 14:
                continue
            t = np.linspace(0, 1, max(8, int(long / 0.008)))
            # A little to both sides, so that single lines across the way do not count.
            nx, ny = (ay - by) / (long * UNIT), (bx - ax) / (long * UNIT)
            way = np.median([[nd.map_coordinates(pic.lab[..., c], [ay + t * (by - ay) + k * ny, ax + t * (bx - ax) + k * nx], order=1, mode="nearest") for c in range(3)] for k in (-7, -3, 0, 3, 7)], axis=0).T
            way = nd.median_filter(way, (5, 1))
            if np.linalg.norm(np.diff(way[:, 1:], axis=0), axis=1).max(initial=0) < 9 and np.abs(np.diff(way[:, 0])).max(initial=0) < 12:
                out += list(way[2:-2:4])
    return out


def cut_out(lab, like, sure):
    """Splits a picture along its edges: `like` is below zero where a place looks like what is wanted and
    above where not, `sure` is 1 or -1 where that is known. The cheapest cut through a net of cells."""
    h, w = like.shape
    n = h * w
    ids = np.arange(n).reshape(h, w)
    ours, theirs = np.where(like < 0, -like, 0), np.where(like > 0, like, 0)
    ours[sure > 0], theirs[sure < 0] = 50, 50
    ours[sure < 0], theirs[sure > 0] = 0, 0
    rows, cols, room = [], [], []
    for a, b, far in ((np.s_[:, :-1], np.s_[:, 1:], 1), (np.s_[:-1], np.s_[1:], 1), (np.s_[:-1, :-1], np.s_[1:, 1:], 1.41), (np.s_[:-1, 1:], np.s_[1:, :-1], 1.41)):
        step = np.linalg.norm(lab[a] - lab[b], axis=-1)
        k = (200 * (0.03 + 0.90 * np.exp(-(step / 7) ** 2)) / far).astype(np.int32).ravel()
        rows += [ids[a].ravel(), ids[b].ravel()]
        cols += [ids[b].ravel(), ids[a].ravel()]
        room += [k, k]
    rows += [np.full(n, n), ids.ravel()]
    cols += [ids.ravel(), np.full(n, n + 1)]
    room += [(200 * ours).astype(np.int32).ravel(), (200 * theirs).astype(np.int32).ravel()]
    net = sparse.csr_matrix((np.concatenate(room), (np.concatenate(rows), np.concatenate(cols))), shape=(n + 2, n + 2), dtype=np.int32)
    run = csgraph.maximum_flow(net, n, n + 1)
    left = net - (run.flow if hasattr(run, "flow") else run.residual)
    left.data = (left.data > 0).astype(np.int8)
    left.eliminate_zeros()
    out = np.zeros(n + 2, bool)
    out[csgraph.breadth_first_order(left, n, return_predecessors=False)] = True
    return out[:n].reshape(h, w)


def find_hair(pic, seeds, others):
    """Mask of the hair: what is nearer in colour to its places than to skin, ground and clothes, and
    the ink lines in between."""
    lab = pic.lab
    # Shade changes how light a colour is much more than its hue.
    flat = lab * [0.50, 1.0, 1.0]
    hair = [pic.tone(p) for p in seeds]
    ex, ey = pic.small(pic.eyes)
    cx, cy = pic.small(pic.chin)
    not_hair = [pic.tone(p) for p in others]
    named = len(not_hair)
    # Skin: the commonest tones between the eyes and the chin.
    y0, y1 = int(ey + 0.30 * (cy - ey)), int(ey + 0.85 * (cy - ey))
    x0, x1 = int(cx - 0.10 * UNIT), int(cx + 0.10 * UNIT)
    skin = lab[y0:y1, max(0, x0):x1].reshape(-1, 3)
    mid = np.median(skin, axis=0)
    not_hair += [mid, *(np.median(skin[s], axis=0) for s in (skin[:, 0] > mid[0] + 3, (skin[:, 0] < mid[0] - 6) & (skin[:, 0] > mid[0] - 30)) if s.sum() > 40)]
    # The same skin in shadow, as on the neck and round the ear. Pale skin is redder there.
    red = 1.0 + 0.9 * max(0.0, 1 - np.hypot(*mid[1:]) / 14)
    not_hair += [mid * k for k in ([0.80, red, 1.0], [0.62, 0.95 * red, 0.90])]
    # Clothes: what covers the middle of the chest, unless it looks like the hair that falls there.
    cy2 = int(cy + 0.42 * UNIT)
    chest = lab[cy2:cy2 + int(0.7 * UNIT), max(0, int(cx - 0.16 * UNIT)):int(cx + 0.16 * UNIT)].reshape(-1, 3)
    for _ in range(5):
        if len(chest) < 0.01 * UNIT ** 2:
            break
        c = np.median(chest, axis=0)
        near = np.linalg.norm(chest - c, axis=1) < 16
        c = np.median(chest[near], axis=0) if near.sum() > 20 else chest[0]
        near = np.linalg.norm(chest - c, axis=1) < 16
        if near.sum() > 0.004 * UNIT ** 2 and min(np.linalg.norm((c - h) * [0.7, 1, 1]) for h in hair) > 11:
            not_hair.append(c)
        chest = chest[~near] if near.any() else chest[1:]
    # Ground: what can be reached from the edge of the picture without crossing a line.
    edge = np.concatenate([lab[0], lab[:, 0], lab[:, -1]])
    ground = np.zeros(lab.shape[:2], bool)
    for _ in range(4):
        left = edge[np.min([np.linalg.norm(edge - g, axis=1) for g in getattr(pic, "grounds", [])], axis=0) > 12] if getattr(pic, "grounds", []) else edge
        if len(left) < 0.12 * len(edge):
            break
        c = np.median(left, axis=0)
        near = left[np.linalg.norm(left - c, axis=1) < 14]
        if len(near) < 0.08 * len(edge):
            break
        c = np.median(near, axis=0)
        pic.grounds = getattr(pic, "grounds", []) + [c]
        like = np.linalg.norm(lab - c, axis=2) < 9
        marks, _ = nd.label(like)
        rim = np.unique(np.concatenate([marks[0], marks[:, 0], marks[:, -1]]))
        ground |= np.isin(marks, rim[rim > 0])
    # What was marked as something else is none of it, up to its edge: a black clip has the colour of
    # the lines, and its blurred rim may have that of the hair.
    for p, t in zip(list(others), not_hair[:named]):
        x, y = (int(np.clip(round(c), 0, m - 1)) for c, m in zip(pic.small(p), (pic.w, pic.h)))
        marks, _ = nd.label(np.linalg.norm((lab - t) * [0.7, 1, 1], axis=2) < 11)
        own = marks == marks[y, x]
        if marks[y, x] and not any(own[int(np.clip(round(v), 0, pic.h - 1)), int(np.clip(round(u), 0, pic.w - 1))] for u, v in map(pic.small, seeds)):
            ground |= nd.binary_dilation(own, iterations=max(1, int(0.016 * UNIT)))
    # A place that slipped onto the skin would take all of it along.
    wrong = []
    for k, h in enumerate(hair):
        others = [np.linalg.norm((h - q) * [0.5, 1, 1]) for q in hair if q is not h]
        near = min(np.linalg.norm((h - t) * [0.5, 1, 1]) for t in not_hair)
        if len(others) - len(wrong) > 1 and near < 9 and near < 0.6 * min(others):
            wrong.append(k)
            print(f"WARN {seeds[k][0]:g},{seeds[k][1]:g} lies on skin or cloth and is left out")
    hair = [h for k, h in enumerate(hair) if k not in wrong]
    seeds = [p for k, p in enumerate(seeds) if k not in wrong]
    not_hair += [g for g in getattr(pic, "grounds", []) if min(np.linalg.norm((g - h) * [0.5, 1, 1]) for h in hair) > 8]
    fades = between(pic, seeds, hair)
    hair = hair + fades
    far = lambda tones: np.min([np.linalg.norm(flat - t * [0.50, 1.0, 1.0], axis=2) for t in tones], axis=0)
    a, b = far(hair), far(not_hair)
    darkest = min(h[0] for h in hair)
    ink = (lab[..., 0] < min(30, darkest - 12)) & ~ground
    if pic.only is not None:
        ground |= ~pic.only
    yes = (a < b) & (a < 24) & ~ink & ~ground
    # Where colour alone does not decide, the edges do: hair ends at a line or at a step of colour.
    q = 4
    small = lambda m: m[:m.shape[0] // q * q, :m.shape[1] // q * q].reshape(m.shape[0] // q, q, m.shape[1] // q, q, *m.shape[2:]).mean((1, 3))
    ys, xs = np.mgrid[0:pic.h // q, 0:pic.w // q] * q + q / 2
    u, v = pic.head(xs, ys)
    sa, sb = small(a), small(b)
    like = np.clip((sa - sb) / 12, -1, 1) * np.clip(2 - np.minimum(sa, sb) / 16, 0.2, 1)
    like[small(ink.astype(float)) > 0.5] = 0
    face = np.hypot(u / 0.235, (v - 0.235) / 0.235) < 1
    # Round the head what nothing is known of is likelier hair, on the neck and the chest it is not.
    like += np.where(face, 0.25, np.where(np.hypot(u / 0.62, (v - 0.55) / 0.66) < 1, -0.20, 0.10))
    like += 0.60 * ((np.abs(u) < 0.14) & (v < -0.01) & (v > -0.34)) + 0.30 * ((v < -0.34) & (sa > 7))
    # An eye may have the colour of the hair.
    for x, y in getattr(pic, "pupils", None) or [pic.given(side * 0.5 * EYES_APART, EYE) for side in (-1, 1)]:
        x, y = pic.small((x, y))
        like += 0.80 * (np.hypot((xs - x) / (0.080 * UNIT), (ys - y) / (0.052 * UNIT)) < 1)
    sure = np.zeros(like.shape, int)
    sure[(np.hypot(u / 0.08, (v - 0.20) / 0.09) < 1) & (sb < 10) & (sb < sa)] = -1
    sure[small(ground.astype(float)) > 0.6] = -1
    for t in not_hair[:named]:
        sure[(small(np.linalg.norm(flat - t * [0.50, 1.0, 1.0], axis=2)) < 6) & (sa > 6)] = -1
    for p in seeds:
        x, y = pic.small(p)
        sure[(np.hypot(xs - x, ys - y) < 0.012 * UNIT) & (sa < 12)] = 1
    whole = cut_out(small(lab), like, sure)
    whole = nd.zoom(whole.astype(float), q, order=1)
    whole = np.pad(whole, ((0, pic.h - whole.shape[0]), (0, pic.w - whole.shape[1])), mode="edge")
    yes = (yes & (whole > 0.02) | (whole > 0.5)) & ~ink & ~ground
    no = ~yes & ~ink
    pic.yes = yes
    # A line round the hair belongs to it, up to the middle where skin begins on its other side.
    to = nd.distance_transform_edt(~yes)
    mask = yes | (ink & (to < 0.022 * UNIT) & (to < 1.2 * nd.distance_transform_edt(~(no & ~ground))))
    mask = nd.gaussian_filter(mask.astype(float), 0.0025 * UNIT) > 0.5
    mask = grow(mask, 0.008) & ~ground
    mask = shrink(mask, 0.008) | (mask & yes)
    # Thin bridges, such as lashes and the outline of a shoulder, end a little way off the hair.
    solid = opened(mask, 0.011)
    marks, n = nd.label(solid)
    seeded = {marks[int(np.clip(round(y), 0, pic.h - 1)), int(np.clip(round(x), 0, pic.w - 1))] for x, y in map(pic.small, seeds)} - {0}
    if seeded:
        size = nd.sum(solid, marks, range(1, n + 1))
        # Other people may have such hair too: a loose piece lies near the head.
        far = lambda k: (lambda y, x: abs(pic.head(x, y)[0]) > 0.75 or pic.head(x, y)[1] < -0.35)(*nd.center_of_mass(solid, marks, k))
        face = lambda k: (lambda y, x: abs(pic.head(x, y)[0]) < 0.24 and -0.25 < pic.head(x, y)[1] < 0.45)(*nd.center_of_mass(solid, marks, k))
        # A smaller piece belongs to it if it has the very colour, but brows, eyes and a beard do not.
        main = [k for k in range(1, n + 1) if k in seeded or (size[k - 1] > 0.004 * UNIT ** 2 and np.median(a[marks == k]) < 9 and not face(k) and not far(k))]
        solid = np.isin(marks, main)
        # Thin points of hair have its colour, a line alone does not reach far.
        for k in range(int(0.16 * UNIT)):
            solid |= nd.binary_dilation(solid) & (mask if k < 0.018 * UNIT else mask & nd.binary_dilation(yes, iterations=2))
        mask = solid
    mask = opened(mask, 0.0028)
    marks, n = nd.label(mask)
    if not n:
        sys.exit("ERR no hair there: check --hair with `picture.py colors`")
    keep = set()
    for p in seeds:
        x, y = (int(round(c)) for c in pic.small(p))
        r = int(0.03 * UNIT)
        near = marks[max(0, y - r):y + r + 1, max(0, x - r):x + r + 1]
        keep |= set(np.unique(near[near > 0]))
    sizes = nd.sum(mask, marks, range(1, n + 1))
    mask = np.isin(marks, [k for k in range(1, n + 1) if sizes[k - 1] > (0.002 if k in keep else 0.004) * UNIT ** 2])
    if not mask.any():
        sys.exit("ERR no hair there: check --hair with `picture.py colors`")
    # Lights and small gaps between lines are hair as well, a gap that shows skin is none.
    holes, n = nd.label(~mask)
    for k, area in enumerate(nd.sum(~mask, holes, range(1, n + 1)), 1):
        if area < 0.0022 * UNIT ** 2 or (area < 0.03 * UNIT ** 2 and np.median(b[holes == k]) > 14):
            spot = holes == k
            if not (spot[0].any() or spot[:, 0].any() or spot[:, -1].any() or spot[-1].any()):
                mask |= spot
    return mask


def cut_tail(pic, mask, places):
    """The way of a tied tail through the hair and its width; its place in the mask is cleared."""
    pts = [tuple(int(round(c)) for c in pic.small(p)) for p in places]
    room = nd.distance_transform_edt(mask)
    cost = np.where(mask, 1 + 40 / (1 + room) ** 1.2, 400)
    way = []
    for a, b in zip(pts, pts[1:]):
        for p in (a, b):
            if not (0 <= p[0] < pic.w and 0 <= p[1] < pic.h):
                sys.exit("ERR a place of --tail is outside the picture or too far from the head")
        path, _ = graph.route_through_array(cost, a[::-1], b[::-1], fully_connected=True, geometric=True)
        way += path if not way else path[1:]
    way = np.array(way, float)
    k = max(3, int(0.05 * UNIT))
    soft = np.stack([nd.gaussian_filter1d(way[:, i], k, mode="nearest") for i in (0, 1)], 1)
    soft[0], soft[-1] = way[0], way[-1]
    wide = nd.gaussian_filter1d(room[way[:, 0].astype(int), way[:, 1].astype(int)], k, mode="nearest")
    # Where it meets the head the room is wide, the tail is not.
    wide = np.minimum(wide, 1.35 * np.median(wide[len(wide) // 4:]))
    # Everything beyond the tie that is nearer to this way than a little more than its width.
    body = np.ones(mask.shape, bool)
    for (y, x) in way[::4].astype(int):
        body[y, x] = False
    far, at = nd.distance_transform_edt(body, return_indices=True)
    table = np.zeros(mask.shape)
    table[way[::4, 0].astype(int), way[::4, 1].astype(int)] = wide[::4]
    near = far < 2.0 * table[at[0], at[1]] + 0.03 * UNIT
    # Nothing of the head itself, whose hair begins behind the tail.
    u, v = np.meshgrid(np.arange(pic.w), np.arange(pic.h))
    (cx, cy), across = pic.px(pic.middle(), MIDDLE), 0.40 * UNIT
    tie = np.hypot(u - cx, np.where(v < cy, v - cy, 0.95 * (v - cy))) < across
    pic.cut |= grow(near & mask, 0.04)
    mask &= ~(near & ~tie)
    # Beside it a thread may be left.
    mask &= ~(mask & ~opened(mask, 0.024) & grow(near & ~tie, 0.06))
    n = 8
    pick = np.linspace(0, len(soft) - 1, n).astype(int)
    return [(*pic.head(soft[i][1], soft[i][0]), max(0.02, wide[i] / UNIT)) for i in pick]


def measured_turn(pic, mask):
    """How far the head is turned, from where the mass of the hair lies over the chin."""
    core, sides = opened(mask, 0.06), []
    for y in np.arange(0.62, 0.86, 0.03):
        r = int(round(pic.px(0, y)[1]))
        xs = np.where(core[r])[0] if 0 <= r < pic.h else []
        if len(xs):
            l, h = pic.head(xs[0], 0)[0], pic.head(xs[-1], 0)[0]
            if h - l > 0.55:
                sides.append(0.5 * (l + h))
    if not sides:
        return 0.0
    s = max(-0.7, min(0.7, np.median(sides) / (MID_Z - CHIN_Z)))
    deg = math.degrees(math.asin(s))
    return 0.0 if abs(deg) < 4 else float(round(deg))


def covered_ears(pic, mask):
    """On which sides, -1 or 1, hair lies where the ear is."""
    out = set()
    for side in (-1, 1):
        # The ear sits at the widest place of the head, under its axis.
        x, y = pic.px(side * 0.355 * math.cos(pic.turn) - 0.33 * math.sin(pic.turn), 0.35)
        r = int(0.045 * UNIT)
        spot = mask[max(0, int(y) - r):int(y) + r, max(0, int(x) - r):max(0, int(x) + r)]
        if spot.size and spot.mean() > 0.80:
            out.add(side)
    return out


def beside_the_jaw(pic, volume, line):
    """Hair that comes from behind the ear and ends beside the jaw or the neck: it never lies on the
    face, nor on the ear."""
    turn = pic.turn
    if not -0.28 < line[-1][1] < 0.26 or math.copysign(1, line[-1][0] - volume.mid) in pic.ears:
        return False
    # Half the width of a face at heights over the chin, more of it on the near side.
    for p in line:
        if 0.04 < p[1] < 0.42:
            near = -math.copysign(1, p[0]) * math.sin(turn)
            if abs(p[0]) < np.interp(p[1], [0.04, 0.10, 0.20, 0.30, 0.42], [0.09, 0.15, 0.225, 0.265, 0.285]) + 0.10 * near:
                return False
    return True


class Flow:
    """Which way the hair runs at every place: the lines and shades of the picture tell, and where
    there are none, the way hair falls from the crown."""

    STEP = 4

    def __init__(self, pic, mask, volume, root):
        k = self.STEP
        self.pic, self.mask, self.volume = pic, mask, volume
        self.crown = np.array(root if root is not None else (volume.mid, volume.top - 0.03))
        ys, xs = np.mgrid[0:pic.h:k, 0:pic.w:k]
        cx, cy = pic.small(pic.chin)
        x, y = (xs - cx) / UNIT, (cy - ys) / UNIT
        # Over the dome outwards from the crown, below it straight down.
        mid, half = volume.at(MIDDLE)
        ax, ay = x - self.crown[0], np.minimum(y - self.crown[1], -0.02)
        over = np.clip((y - MIDDLE) / max(volume.top - MIDDLE, 0.2), 0, 1)
        ax = ax * over
        n = np.maximum(np.hypot(ax, ay), 1e-6)
        fall = np.stack([ax / n, ay / n], -1)
        # Lines in the picture: the way along which it changes least.
        inner = shrink(mask, 0.016)
        light = np.where(mask, pic.lab[..., 0], np.nan)
        light = np.where(np.isnan(light), np.nanmedian(light), light)
        gx, gy = nd.gaussian_filter(light, 1.4, order=(0, 1)), nd.gaussian_filter(light, 1.4, order=(1, 0))
        w = inner.astype(float)
        soft = lambda a: nd.gaussian_filter(a * w, 0.022 * UNIT)[::k, ::k]
        xx, yy, xy = soft(gx * gx), soft(gy * gy), soft(gx * gy)
        turn = 0.5 * np.arctan2(2 * xy, xx - yy) + math.pi / 2
        clear = np.sqrt((xx - yy) ** 2 + 4 * xy ** 2)
        clear = clear / (xx + yy + 1e-6) * np.minimum(1, (xx + yy) / (np.percentile((xx + yy)[mask[::k, ::k]], 60) + 1e-6))
        lines = np.stack([np.cos(turn), -np.sin(turn)], -1)
        dot = (lines * fall).sum(-1)
        lines *= np.where(dot < 0, -1, 1)[..., None]
        # Rings of light and the hem run across the hair: they say nothing.
        clear = clear * np.clip((np.abs(dot) - 0.42) / 0.25, 0, 1)
        both = lines * clear[..., None] * 1.6 + fall * 0.35
        m = mask[::k, ::k].astype(float)
        spread = lambda a: nd.gaussian_filter(a * m, 0.020 * UNIT / k)
        self.way = np.stack([spread(both[..., i]) for i in (0, 1)], -1)
        room = nd.distance_transform_edt(mask)
        self.room = room[::k, ::k] / UNIT
        push = np.stack([nd.gaussian_filter(self.room, 1.5, order=(0, 1)), -nd.gaussian_filter(self.room, 1.5, order=(1, 0))], -1)
        self.push = push / np.maximum(np.linalg.norm(push, axis=-1), 1e-6)[..., None]

    def at(self, grid, p):
        x, y = self.pic.px(*p)
        i, j = int(np.clip(round(y / self.STEP), 0, grid.shape[0] - 1)), int(np.clip(round(x / self.STEP), 0, grid.shape[1] - 1))
        return grid[i, j]

    def trace(self, p, sign, long=2.6, first=None):
        """Places along the hair from `p`, towards the tips (`sign` 1) or the crown (-1)."""
        step, p = 0.018, np.array(p, float)
        out, go = [p.copy()], None if first is None else np.array(first, float)
        for _ in range(int(long / step)):
            d = sign * self.at(self.way, p)
            n = np.linalg.norm(d)
            if n < 1e-6:
                break
            d = d / n
            # Round the face, not across it.
            room = self.at(self.room, p)
            push = self.at(self.push, p)
            # Only from a wall beside it: at the hem the hair just ends.
            if room < 0.030 and abs(push @ d) < 0.72:
                d = d + push * (0.030 - room) / 0.030 * 1.1
            go = d if go is None else 0.62 * go + 0.38 * d
            go = go / max(np.linalg.norm(go), 1e-6)
            q = p + go * step
            if self.at(self.room, q) <= 0:
                # One try straight back into the hair.
                q = p + push * step
                if abs(push @ go) > 0.72 or self.at(self.room, q) <= room:
                    break
            if len(out) > 12 and min(np.linalg.norm(q - o) for o in out[:-6]) < step:
                break
            p = q
            out.append(p.copy())
            if sign < 0 and (np.linalg.norm(p - self.crown) < 0.05 or p[1] > self.volume.top - 0.035):
                break
        return np.array(out)

    def from_crown(self, p, down=None):
        """The way of the hair from where it grows to `p`; none if it only leads round the neck."""
        up = self.trace(p, -1, first=None if down is None else -np.asarray(down))
        if len(up) < 6:
            return None
        k = 3
        soft = np.stack([nd.gaussian_filter1d(up[:, i], k, mode="nearest") for i in (0, 1)], 1)
        soft[0] = up[0]
        # Hair under the chin that never gets up to the head hangs down the back.
        if soft[:, 1].max() < 0.45:
            return None
        if soft[-1, 1] > self.volume.top - 0.12:
            soft = np.concatenate([soft, [[0.75 * self.crown[0] + 0.25 * soft[-1, 0], self.volume.top - 0.004]]])
        return soft[::-1]


class Volume:
    """The rounded mass of the hair as the engine will build it."""

    def __init__(self, pic, mask):
        ys = np.where(opened(mask, 0.05).any(1))[0]
        if not len(ys):
            sys.exit("ERR that is too little hair to measure")
        self.mid = pic.middle()
        self.top = pic.head(0, ys[0])[1] - THICK
        # Without points above the ears, with all that hangs below them.
        core, thin_too = opened(mask, 0.06), opened(mask, 0.016)
        rows = []
        for y in np.arange(min(self.top - 0.012, 1.6), -2.2, -0.035):
            r = int(round(pic.px(0, y)[1]))
            xs = np.where((core if y > 0.45 else thin_too)[r])[0] if 0 <= r < pic.h else []
            if len(xs):
                l, h = pic.head(xs[0], 0)[0], pic.head(xs[-1], 0)[0]
                rows.append([y, max(l + 0.6 * THICK, self.mid - 0.80), min(h - 0.6 * THICK, self.mid + 0.80)])
        rows = np.array(rows[::-1])
        for c in (1, 2):
            rows[:, c] = nd.gaussian_filter1d(rows[:, c], 1.6, mode="nearest")
        self.lift = max(1.0, (CROWN - MIDDLE) / (self.top - MIDDLE))
        self.raw, self.neck = rows, 1.0
        self.rows = self.round_the_skull(rows)

    def round_the_skull(self, rows):
        """The head of the model is there even where the hair of the picture lies closer or does not
        reach round it."""
        rows = rows.copy()
        y = np.where(rows[:, 0] > MIDDLE, MIDDLE + (rows[:, 0] - MIDDLE) * self.lift, rows[:, 0])
        skull = 0.375 * np.sqrt(np.clip(1 - np.clip((y - MIDDLE) / max(CROWN - MIDDLE, self.top - MIDDLE), 0, 1) ** 2, 0, 1)) + 0.030
        # Flat on top as it may be drawn, it closes in a dome.
        top = MIDDLE + (self.top - MIDDLE) * self.lift
        over = y > MIDDLE - 0.10
        dome = np.sqrt(1 - np.clip((y - MIDDLE) / (top - MIDDLE), 0, 1) ** 2.2)
        for c, s in ((1, -1), (2, 1)):
            most = max(0.371, np.max(s * (rows[over, c] - self.mid), initial=0)) * dome
            rows[:, c] = self.mid + s * np.minimum(s * (rows[:, c] - self.mid), most)
        there = np.clip((y - 0.28) / 0.17, 0, 1)
        # Low down the hair may lie closer to the neck, but not in front of it.
        low = np.where(rows[:, 0] < 0.28, 0.20, 0.0)
        rows[:, 1] = np.minimum(rows[:, 1], np.where(there > 0, self.mid - skull * there, self.mid - low))
        rows[:, 2] = np.maximum(rows[:, 2], np.where(there > 0, self.mid + skull * there, self.mid + low))
        return [list(r) for r in rows if r[0] < self.top - 0.01] + [[self.top, self.mid - 0.02, self.mid + 0.02]]

    def at(self, y, rows=None):
        r = np.array(self.rows if rows is None else rows)
        l, h = np.interp(y, r[:, 0], r[:, 1]), np.interp(y, r[:, 0], r[:, 2])
        return 0.5 * (l + h), 0.5 * (h - l)

    def edge(self, y, side, rows):
        """How far beside the middle the hair ends on that side."""
        c, s = (2, 1) if side > 0 else (1, -1)
        return float(np.mean([s * (np.interp(y + d, [r[0] for r in rows], [r[c] for r in rows]) - self.mid) for d in (-0.06, -0.03, 0, 0.03, 0.06)]))

    def wider(self, y, side, tip):
        """How far a place so far beside the middle moves out with the outline; `tip` 1 at the end of a lock."""
        new, old = (self.edge(y, side, rows) for rows in (self.rows, self.raw))
        far = abs(side)
        if far < old:
            to = far * new / max(old, 0.05)
        else:
            # A point stands off the model as far as off the picture; beside the ear thin hair lies
            # outside of the mass anyway.
            to = max(far, new) + min(0.07, far - old) * float(np.clip((y - 0.50) / 0.10, 0, 1)) * tip * (new > old)
        return math.copysign(1, side) * float(np.clip(to - far, -0.10, 0.16))

    def depth(self, p):
        """How far towards the viewer the hair lies at a place, from the middle of the head."""
        mid, half = self.at(max(p[1], 0.40))
        return half * math.sqrt(max(0.0, 1 - ((p[0] - mid) / max(half, 1e-6)) ** 2))


def outline(mask):
    c = max(measure.find_contours(np.pad(mask.astype(float), 2), 0.5), key=len) - 2
    c = c[:-1, ::-1]
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0, append=c[:1]), axis=1))]
    n = max(32, int(d[-1] / 2.0))
    at = np.linspace(0, d[-1], n, endpoint=False)
    ring = np.stack([np.interp(at, d, np.r_[c[:, i], c[0, i]]) for i in (0, 1)], 1)
    ring = np.stack([nd.gaussian_filter1d(ring[:, i], 1.1, mode="wrap") for i in (0, 1)], 1)
    area = 0.5 * np.sum(ring[:, 0] * np.roll(ring[:, 1], -1) - np.roll(ring[:, 0], -1) * ring[:, 1])
    return ring if area > 0 else ring[::-1]


def points(ring, step):
    """Places of the outline where it turns back on itself, as an index and how sharp: a point of hair."""
    n, best = len(ring), {}
    for reach, most in ((0.018, 96), (0.030, 100), (0.055, 96), (0.095, 84), (0.150, 66)):
        k = max(2, int(reach * UNIT / step))
        if 3 * k > n:
            continue
        a, b = np.roll(ring, k, 0) - ring, np.roll(ring, -k, 0) - ring
        turn = np.degrees(np.arctan2(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0], (a * b).sum(1)))
        # Counter-clockwise on the page, so hair lies to one side: a point is hair in a small angle.
        sharp = np.where((turn < 0) & (turn > -most), -turn, 999.0)
        for i in np.where(sharp < 900)[0]:
            around = sharp[np.arange(i - k, i + k + 1) % n]
            if sharp[i] <= around.min() + 1e-9:
                best.setdefault(int(i), (sharp[i], k))
    found = []
    for i, (s, k) in sorted(best.items(), key=lambda x: -x[1][1]):
        if all(min(abs(i - j), n - abs(i - j)) > max(3, 0.026 * UNIT / step) for j, _ in found):
            found.append((i, k))
    # A blunt point can turn in two places: one of them is enough.
    found = sorted(found)
    while len(found) > 2:
        flat = []
        for a in range(len(found)):
            (i, _), (j, _) = found[a], found[(a + 1) % len(found)]
            run = ring[np.arange(i, j if j > i else j + n) % n]
            d = ring[j] - ring[i]
            gap = np.abs(d[0] * (run[:, 1] - ring[i][1]) - d[1] * (run[:, 0] - ring[i][0])).max() / max(np.linalg.norm(d), 1e-9)
            flat.append(gap if len(run) * step < 0.12 * UNIT else 1e9)
        a = int(np.argmin(flat))
        if flat[a] > 0.013 * UNIT:
            break
        b = (a + 1) % len(found)
        found.pop(a if best[found[a][0]][0] > best[found[b][0]][0] else b)
    return found


def locks(pic, ring, tips, volume, root):
    """A lock for every point of the outline: its middle line between the two gaps beside it, then the
    way up to the crown."""
    n = len(ring)
    step = np.linalg.norm(ring - np.roll(ring, 1, 0), axis=1).mean()
    out = []
    crown = np.array(pic.px(volume.mid, volume.top) if root is None else pic.px(*root))
    for j, (i, _) in enumerate(tips):
        sides = []
        for way in (-1, 1):
            other = tips[(j + way) % len(tips)][0]
            span = (other - i) * way % n or n
            most = int(min(span, 0.75 * UNIT / step))
            run = ring[(i + way * np.arange(most + 1)) % n]
            # The gap is where the outline comes nearest to the crown before it goes out again.
            near = np.linalg.norm(run - crown, axis=1)
            sides.append(run[:max(3, int(np.argmin(near)) + 1)])
        a, b = sides
        long = [np.linalg.norm(np.diff(s, axis=0), axis=1).sum() for s in sides]
        # Both sides as far up as the shorter one, or a little more on an open side.
        far = min(max(long), max(1.25 * min(long), 0.10 * UNIT))
        rows = []
        m = max(4, int(far / (0.022 * UNIT)))
        for f in np.linspace(0, 1, m + 1):
            p, q = (s[min(len(s) - 1, int(f * far / step))] for s in sides)
            rows.append((*(0.5 * (p + q)), 0.5 * np.linalg.norm(p - q)))
        rows = np.array(rows)
        # Where the two sides run apart the lock is over.
        wide = rows[:, 2] / UNIT
        stop = next((k for k in range(2, len(rows)) if wide[k] > 0.115 or (k > 3 and wide[k] > 2.2 * max(wide[k // 2], 0.02))), len(rows) - 1)
        rows = rows[:stop + 1]
        size = np.linalg.norm(rows[-1, :2] - rows[0, :2]) / UNIT
        # A line of the clothes has no hair in it, and beside a tail that was taken out nothing ends.
        spots = [(int(np.clip(round(y), 0, pic.h - 1)), int(np.clip(round(x), 0, pic.w - 1))) for x, y, _ in rows[1:]]
        hairy = np.mean([pic.yes[max(0, y - 2):y + 3, max(0, x - 2):x + 3].any() for y, x in spots])
        if size < 0.022 or hairy < 0.55 or pic.cut[spots[0]]:
            continue
        out.append(rows)
    return out


def join(pic, rows, flow):
    """The whole strand, from the crown to the tip, as (x, y, half width) in head heights."""
    low = np.array([(*pic.head(x, y), w / UNIT) for x, y, w in rows])[::-1]
    down = low[min(3, len(low) - 1), :2] - low[0, :2]
    head = flow.from_crown(low[0, :2], down / max(np.linalg.norm(down), 1e-9))
    if head is None:
        return None
    # Above the gaps it spreads under its neighbours.
    w = min(max(1.25 * low[0, 2], 0.8 * low[:, 2].max(), 0.050), 0.110)
    head = np.c_[head, w * slender(np.linspace(0, 1, len(head)))]
    head[-1, 2] = 0.5 * (w + low[0, 2])
    line = np.concatenate([head[:-1], low])
    line[-1, 2] = 0.0
    return thin(line)


def slender(t):
    """Width of a lock on its way out of the crown."""
    return 0.16 + 0.84 * np.sin(np.clip(np.asarray(t) * 2.4, 0, 1) * math.pi / 2)


def thin(line):
    """The same strand in one smooth curve, by few places at even steps."""
    line = np.asarray(line, float)
    def steps(a, n):
        d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(a[:, :2], axis=0), axis=1))]
        return np.stack([np.interp(np.linspace(0, d[-1], n), d, a[:, i]) for i in range(a.shape[1])], 1), d[-1]
    fine, long = steps(line, 120)
    # Drawn out beyond both ends, or smoothing would pull them in.
    k = 6.0 * min(1.0, 0.5 / max(long, 0.1))
    ends = np.concatenate([2 * fine[0] - fine[30:0:-1], fine, 2 * fine[-1] - fine[-2:-32:-1]])
    soft = np.stack([nd.gaussian_filter1d(ends[:, i], k) for i in (0, 1)], 1)[30:-30]
    fine[:, :2] = soft
    out, _ = steps(fine, int(np.clip(round(long / 0.085), 6, 18)))
    out[-1, 2] = min(out[-1, 2], 0.004)
    return out


def lifted(volume, line, wide=1.0):
    """Places of the picture on the model, whose skull may be higher and wider than the one in the
    picture, and its eyes further apart."""
    line = np.array(line, float)
    for k, p in enumerate(line):
        far = abs(p[0])
        # Most beside the eyes, nothing at the outline.
        edge = max(0.30, volume.edge(p[1], p[0], volume.raw))
        more = min(wide - 1, 0.75 * (edge - 0.20) / 0.20)
        p[0] += math.copysign(min(far, 0.20) * max(0.0, 1 - max(0.0, far - 0.20) / (edge - 0.20)), p[0]) * more
        # What lay on the outline of the picture lies on that of the model.
        out = p[0] - volume.mid
        p[0] += volume.wider(p[1], out, float(np.clip((k / max(len(line) - 1, 1) - 0.6) / 0.4, 0, 1))) * min(1.0, max(0.0, (p[1] - 0.20) / 0.20)) 
        if p[1] > MIDDLE:
            p[1] = MIDDLE + (p[1] - MIDDLE) * volume.lift
        elif p[1] < 0:
            p[1] *= volume.neck
    return line


def undercoat(pic, mask, volume, flow):
    """Broad locks under the others, down to where the gaps between the points begin."""
    core = opened(mask, 0.030)
    if not core.any():
        return []
    ring = outline(core)
    ahead = np.roll(ring, -4, 0) - np.roll(ring, 4, 0)
    # Out of the hair.
    normal = np.stack([ahead[:, 1], ahead[:, 0]], 1) / np.maximum(np.linalg.norm(ahead, axis=1), 1e-9)[:, None]
    out, last = [], None
    for i in range(len(ring)):
        p = np.array(pic.head(*ring[i]))
        d = flow.at(flow.way, p)
        d = d / max(np.linalg.norm(d), 1e-9)
        if d @ normal[i] < 0.35 or p[1] > volume.top - 0.10:
            continue
        here = np.array([*p, volume.depth(p)])
        if last is not None and np.linalg.norm(here - last) < 0.078:
            continue
        last = here
        way = flow.from_crown(p - 0.010 * d)
        if way is None:
            continue
        t = np.linspace(0, 1, len(way))
        far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(way, axis=0), axis=1))]
        w = 0.074 * slender(t) * np.clip((far[-1] - far) / 0.13, 0.04, 1) ** 0.55
        out.append(thin(np.c_[way, w]))
    return out


def fill(pic, mask, volume, flow, strands):
    """Locks between the others, along the lines of the picture, until all of the hair is covered."""
    deep = lambda line: np.array([(x, y, volume.depth((x, y))) for x, y in line])
    even = lambda line: np.stack([np.interp(np.linspace(0, 1, 40), np.linspace(0, 1, len(line)), line[:, i]) for i in (0, 1)], 1)
    have = [deep(even(np.asarray(l)[:, :2])) for l, layer, _ in strands if layer]
    ys, xs = np.where(shrink(mask, 0.014)[::12, ::12])
    spots = np.array([pic.head(12 * x, 12 * y) for x, y in zip(xs, ys)])
    if not len(spots):
        return []
    # From the lowest upwards: long ones first.
    spots = deep(spots[np.lexsort((spots[:, 0], np.round(spots[:, 1] / 0.08)))])
    out, k = [], 0
    for p in spots:
        if have and min(np.linalg.norm(h - p, axis=1).min() for h in have[-90:]) < 0.074:
            continue
        up, low = flow.from_crown(p[:2]), flow.trace(p[:2], 1)
        if up is None or len(up) + len(low) < 14:
            have.append(p[None])
            continue
        line = np.concatenate([up, low[1:]])
        have.append(deep(even(line)))
        t = np.linspace(0, 1, len(line))
        far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
        k += 1
        w = [0.082, 0.058, 0.090, 0.066, 0.074][k % 5] * slender(t)
        # It runs out in a point over the last stretch.
        w = w * np.clip((far[-1] - far) / min(0.26, 0.5 * far[-1]), 0, 1) ** 0.75
        out.append((thin(np.c_[line, w]), 1 + k % 2, beside_the_jaw(pic, volume, line)))
        if len(out) > 70:
            break
    return out


def far_side(pic, volume, line):
    """Whether the other side of the head has a place like this that the picture does not show."""
    x, y, _ = line[int(len(line) * 0.7)]
    mid, half = volume.at(max(y, 0.35))
    b = math.asin(max(-1.0, min(1.0, (x - mid) / half)))
    return abs(-(b - pic.turn) + pic.turn) > math.radians(80) and abs(b - pic.turn) > math.radians(48)


def hexed(lab):
    r, g, b = (int(round(255 * min(1, max(0, c)))) for c in color.lab2rgb(np.array(lab, float)[None, None])[0, 0])
    return f"#{r:02x}{g:02x}{b:02x}"


def tones(pic, mask):
    """Colour of the hair in the light, and towards the tips."""
    inner = shrink(mask, 0.010)
    inner = inner if inner.sum() > 200 else mask
    ys = np.where(inner)[0]
    lab = pic.lab[inner]
    lo, hi = np.percentile(lab[:, 0], [35, 80])
    base = np.median(lab[(lab[:, 0] >= lo) & (lab[:, 0] <= hi)], axis=0)
    low = lab[(ys > np.percentile(ys, 82)) & (lab[:, 0] >= lo)]
    tip = np.median(low, axis=0) if len(low) > 50 else base
    tip = tip if np.linalg.norm(tip[1:] - base[1:]) > 12 else base + [4, 0, 0]
    light = np.mean(lab[:, 0] > base[0] + 11)
    return hexed(base), hexed(tip), round(float(min(1.0, 0.45 + 4 * light)), 2)


def dyed(pic, mask):
    """Colours that follow one another down the hair: rows (height, colour), none if it is of one."""
    inner = shrink(mask, 0.008)
    ys, xs = np.nonzero(inner)
    u, v = pic.head(xs, ys)
    lab = pic.lab[ys, xs]
    rows = []
    for top in np.arange(1.05, v.min() if len(v) else 1.05, -0.05):
        here = (v <= top) & (v > top - 0.05)
        # Beside the face, where there is any: a fringe ends before the colour changes.
        side = here & (np.abs(u - np.median(u)) > 0.22)
        here = side if side.sum() > 0.4 * here.sum() else here
        if here.sum() < 0.0012 * UNIT ** 2:
            continue
        c = lab[here]
        lo, hi = np.percentile(c[:, 0], [35, 88])
        c = c[(c[:, 0] >= lo) & (c[:, 0] <= hi)]
        # Lines and lights make a strong colour greyer than it is.
        mid = np.median(c, axis=0)
        if np.hypot(*mid[1:]) > 18:
            turn = np.arctan2(c[:, 2], c[:, 1]) - math.atan2(mid[2], mid[1])
            same = c[np.abs((turn + math.pi) % (2 * math.pi) - math.pi) < 0.45]
            strong = np.hypot(same[:, 1], same[:, 2])
            c = same[strong >= np.percentile(strong, 55)]
        rows.append([top - 0.025, *np.median(c, axis=0)])
    if len(rows) < 5:
        return []
    rows = np.array(rows)
    rows[:, 1:] = nd.median_filter(rows[:, 1:], (3, 1), mode="nearest")
    top = rows[rows[:, 0] > MIDDLE]
    base = np.median(top if len(top) else rows[:2], axis=0)[1:]
    off = np.linalg.norm((rows[:, 1:] - base) * [0.35, 1, 1], axis=1)
    if np.sort(off)[-2] < 15:
        return []

    def keep(a, b):
        """The rows between two others that a straight way from one to the other does not meet."""
        if b - a < 2:
            return []
        t = (rows[a, 0] - rows[a + 1:b, 0]) / (rows[a, 0] - rows[b, 0])
        d = np.linalg.norm((rows[a + 1:b, 1:] - rows[a, 1:] - t[:, None] * (rows[b, 1:] - rows[a, 1:])) * [0.5, 1, 1], axis=1)
        k = a + 1 + int(d.argmax())
        return keep(a, k) + [k] + keep(k, b) if d.max() > 9 else []

    # All above the change is one colour, with its lights and shades.
    first = max(0, int(np.argmax(off > 10)) - 1)
    ways = [first, *keep(first, len(rows) - 1), len(rows) - 1]
    return [(float(rows[k, 0]), hexed(base if k == first else rows[k, 1:])) for k in ways[:10]]


def show(pic, mask, strands, tails, path):
    im = pic.im.copy().convert("RGB")
    veil = np.asarray(im, float)
    veil[~mask] = 0.45 * veil[~mask] + 0.55 * 255
    im = Image.fromarray(veil.astype("uint8")).resize((im.width * 2, im.height * 2), Image.LANCZOS)
    d = ImageDraw.Draw(im)
    for c in measure.find_contours(np.pad(mask.astype(float), 1), 0.5):
        d.line([((x - 1) * 2, (y - 1) * 2) for y, x in c], fill=(225, 30, 60), width=3)
    hues = [(20, 90, 220), (0, 150, 90), (200, 90, 0), (150, 40, 190)]
    for k, (line, layer, _) in enumerate(strands):
        if layer == 0:
            continue
        p = [tuple(2 * c for c in pic.px(x, y)) for x, y, _ in line]
        d.line(p, fill=hues[k % 4], width=4)
        d.ellipse([p[-1][0] - 6, p[-1][1] - 6, p[-1][0] + 6, p[-1][1] + 6], fill=hues[k % 4])
    for line in tails:
        d.line([tuple(2 * c for c in pic.px(x, y)) for x, y, _ in line], fill=(0, 0, 0), width=6)
    ys, xs = np.where(mask)
    m = int(0.12 * UNIT)
    im.crop((2 * max(0, xs.min() - m), 2 * max(0, ys.min() - m), 2 * min(pic.w, xs.max() + m), 2 * min(pic.h, max(ys.max(), pic.small(pic.chin)[1]) + m))).save(path)


def make(picture, opt):
    stem = lambda path: os.path.splitext(os.path.abspath(path))[0]
    if stem(opt.get("out", ["hair.sculta"])[0]) == stem(picture) or os.path.abspath(opt.get("show", ["hair.png"])[0]) == os.path.abspath(picture):
        sys.exit("ERR choose another name with --out and --show: this one would write over your picture")
    both = [numbers(p, 2) for p in opt["eyes"]]
    eyes, chin = [float(np.mean([p[i] for p in both])) for i in (0, 1)], numbers(opt["chin"][0], 2)
    over = EYE
    if "face" in opt:
        # What the face found: how high its eyes lie, and the turn of the head.
        with open(opt["face"][0]) as f:
            said = re.search(r"eyes ([\d.]+) over the chin, turned (-?[\d.]+)", f.read())
        if not said:
            sys.exit(f"ERR {opt['face'][0]} was not written by picture.py face")
        over = float(said[1])
        opt.setdefault("turn", [said[2]])
    pic = Picture(picture, eyes, chin, float(opt.get("turn", ["0"])[0]), over)
    pic.pupils = both if len(both) == 2 else None
    pic.eyes, pic.only = eyes, None
    if "box" in opt:
        x, y, w, h = numbers(opt["box"][0], 4)
        (a, b), (c, d) = pic.small((x, y)), pic.small((x + w, y + h))
        pic.only = np.zeros((pic.h, pic.w), bool)
        pic.only[max(0, int(b)):max(0, int(d)), max(0, int(a)):max(0, int(c))] = True
    whole = find_hair(pic, [numbers(p, 2) for p in opt["hair"]], [numbers(p, 2) for p in opt.get("not", [])])
    for box in opt.get("erase", []):
        x, y, w, h = numbers(box, 4)
        (a, b), (c, d) = pic.small((x, y)), pic.small((x + w, y + h))
        whole[max(0, int(b)):max(0, int(d)), max(0, int(a)):max(0, int(c))] = False
    mask = whole.copy()
    pic.cut = np.zeros(mask.shape, bool)
    tails = [cut_tail(pic, mask, [numbers(p, 2) for p in t]) for t in opt.get("tails", [])]
    marks, n = nd.label(mask)
    if n > 1:
        size = nd.sum(mask, marks, range(1, n + 1))
        mask = np.isin(marks, [k for k in range(1, n + 1) if size[k - 1] > 0.012 * UNIT ** 2])
    if "turn" not in opt:
        pic.turn = math.radians(measured_turn(pic, mask))
    volume = Volume(pic, mask)
    if "shoulders" in opt:
        # So that long hair ends at the same place of the body, however long the neck is drawn.
        below = -np.mean([pic.head(*pic.small(numbers(p, 2)))[1] for p in opt["shoulders"]])
        volume.neck = float(np.clip(NECK / max(below, 0.05), 0.7, 2.4))
    root = pic.head(*pic.small(numbers(opt["part"][0], 2))) if "part" in opt else None
    pic.ears = covered_ears(pic, mask)
    flow = Flow(pic, mask, volume, root)
    strands = [(l, 0, beside_the_jaw(pic, volume, l)) for l in undercoat(pic, mask, volume, flow)]
    marks, n = nd.label(mask)
    for k in range(1, n + 1):
        ring = outline(marks == k)
        step = np.linalg.norm(ring - np.roll(ring, 1, 0), axis=1).mean()
        tips = points(ring, step)
        for j, rows in enumerate(locks(pic, ring, tips, volume, root)):
            line = join(pic, rows, flow)
            if line is not None:
                strands.append((line, 1 + j % 2, beside_the_jaw(pic, volume, line)))
    points_found = sum(1 for s in strands if s[1])
    # Points that stand off the outline over the ears: such hair is spiky behind as well.
    off = sum(1 for line, layer, _ in strands if layer and line[-1][1] > 0.36 and abs(line[-1][0] - volume.at(line[-1][1])[0]) > 0.97 * volume.at(line[-1][1], volume.raw)[1])
    spiky = min(0.6, 0.12 * off) if off > 1 else 0.0
    strands += fill(pic, mask, volume, flow, strands)
    base, tip, shine = tones(pic, whole)
    # Eyes further apart or closer than those of the model: what hangs beside them goes along.
    wide = 1.0
    if len(both) == 2:
        gap = abs(both[0][0] - both[1][0]) / pic.unit / max(0.6, math.cos(pic.turn))
        wide = min(1.90, max(0.85, EYES_APART / max(gap, 0.05)))
    ys = np.where(opened(mask, 0.020).any(1))[0]
    low = pic.head(0, ys[-1])[1]
    low *= volume.neck if low < 0 else 1
    back = float(opt["back"][0]) if "back" in opt else min(4.5, max(0.42, MIDDLE - low - (0.04 if low < 0.2 else 0.0)))
    turn = round(math.degrees(pic.turn), 1)
    extra = "".join(f"{k}={float(opt[k][0]):g}, " for k in ("wave", "curls") if k in opt)
    num = lambda v: f"{v:.3f}".rstrip("0").rstrip(".") if abs(v) >= 0.0005 else "0"
    row = lambda r: "(" + ",".join(num(c) for c in r) + ")"
    fades = dyed(pic, whole)
    if fades:
        base = fades[0][1]
    ends = "" if fades else f' tips="{tip}",'
    out = [f'hair("drawn", color="{base}",{ends} shine={shine:g}, spiky={spiky:g}, {extra}turn={turn:g},', "    mass=[" + ",".join(row((lifted(volume, [[0, r[0]]])[0][1], *r[1:])) for r in volume.rows) + "]),", f"hairback(length={back:.2f}),"]
    out += [f'dye(y={num(lifted(volume, [[0, y]])[0][1])}, color="{c}"),' for y, c in fades]
    for line, layer, where in strands:
        twin = ", mirror=true" if far_side(pic, volume, line) else ""
        out.append(f'strand(points=[{",".join(row(p) for p in lifted(volume, line, wide))}], layer={[1, 2, 2][layer]}, lift={[0.012, 0.022, 0.034][layer]}{twin}{", behind=true" if where else ""}),')
    for line in tails:
        out.append(f'strand("tail", points=[{",".join(row(p) for p in lifted(volume, line, wide))}]),')
    name = opt.get("out", ["hair.sculta"])[0]
    with open(name, "w") as f:
        f.write("_hair = [\n  " + "\n  ".join(out) + "\n]\n")
    picture_of = opt.get("show", ["hair.png"])[0]
    show(pic, mask | (whole if tails else mask), strands, tails, picture_of)
    print(f"{name}: {points_found} locks with a point, {len(strands) - points_found} beside and under them, {len(tails)} tails; colour {' to '.join([base, *(c for _, c in fades[1:])])}, head turned {turn:g} degrees\n{picture_of}: look at it before you go on")


def main(args):
    opt, rest, key = {}, [], None
    for a in args:
        if a.startswith("--"):
            key = a[2:]
            if key not in ("eyes", "chin", "hair", "face", "turn", "box", "shoulders", "not", "erase", "tail", "part", "back", "wave", "curls", "out", "show"):
                sys.exit(f"ERR no such option: {a}\n\n{__doc__.strip()}")
            if key == "tail":
                opt.setdefault("tails", []).append([])
            else:
                opt.setdefault(key, [])
        elif key is None:
            rest.append(a)
        elif key == "tail":
            opt["tails"][-1].append(a)
        else:
            opt[key].append(a)
    if len(rest) != 1 or not all(opt.get(k) for k in ("eyes", "chin", "hair")):
        sys.exit(__doc__.strip())
    if any(len(t) < 2 for t in opt.get("tails", [])):
        sys.exit("ERR --tail takes the tie and the tip, and places between them if it bends")
    make(rest[0], opt)


if __name__ == "__main__":
    main(sys.argv[1:])
