#!/usr/bin/env python3
"""Trace hair from a picture into a Sculta recipe: python3 scripts/trace_hair.py picture.png plan.json > hair.sculta

The plan holds what only an eye can tell; every ink line, shadow and light inside the outlines is
taken from the picture itself. All its points are pixels of the picture (after `origin`/`zoom`, for
points read off an enlarged crop):

  chin      where the chin is; it becomes (0, 0)
  unit      pixels from the chin to the crown of the skull, without hair
  colors    base, light, inside, ink as "#rrggbb"
  panels    masses of hair: {"side": "front|back|free", "points": [...], "lift", "puff", "depth", "color"}
  mass      rows [y, left, right] of the hair without stray tips, from the top down
  marks     lines the picture does not show, such as on the back: {"side", "points": [[x, y, half width], ...]}
  line      width of the ink line round the masses, in pixels

Needs numpy, pillow and scikit-image (pip install). Compare the result with the picture (see skills/sculta-anime).
"""
import json, sys

try:
    import numpy as np
    from PIL import Image
    from skimage import draw, filters, measure, morphology
except ImportError as e:
    sys.exit(f"ERR {e.name} is missing: pip install numpy pillow scikit-image")

FINE = 4  # samples per pixel


def smooth(pts, corner=42):
    """Round the outline between its corners: more points on a curve through the given ones."""
    p = np.array(pts, float)
    n = len(p)
    d = np.roll(p, -1, 0) - p
    turn = np.abs(np.degrees([np.arctan2(d[i - 1][0] * d[i][1] - d[i - 1][1] * d[i][0], d[i - 1] @ d[i]) for i in range(n)]))
    ln = np.linalg.norm(d, axis=1)
    tan = [None if turn[i] > corner else (p[(i + 1) % n] - p[i - 1]) / (ln[i - 1] + ln[i]) for i in range(n)]
    out = []
    for i in range(n):
        j = (i + 1) % n
        a = tan[i] if tan[i] is not None else d[i] / ln[i]
        b = tan[j] if tan[j] is not None else d[i] / ln[i]
        for t in np.linspace(0, 1, 4)[:-1]:
            out.append(tuple((2*t**3 - 3*t*t + 1) * p[i] + (t**3 - 2*t*t + t) * ln[i] * a + (3*t*t - 2*t**3) * p[j] + (t**3 - t*t) * ln[i] * b))
    return out


def main(picture, plan):
    plan = json.load(open(plan))
    (ox, oy), zoom = plan.get("origin", [0, 0]), plan.get("zoom", 1)
    (cx, cy), unit = plan["chin"], plan["unit"]
    pixel = lambda p: (ox + p[0] / zoom, oy + p[1] / zoom)
    head = lambda p: (round((p[0] - cx) / unit, 4), round((cy - p[1]) / unit, 4))
    show = lambda pts: "[" + ",".join(f"({x:g},{y:g})" for x, y in pts) + "]"
    rgb = {k: np.array([int(v[i:i + 2], 16) for i in (1, 3, 5)], float) for k, v in plan["colors"].items()}
    outlines = [(p, smooth([pixel(q) for q in p["points"]])) for p in plan["panels"]]
    mass = sorted([(cy - pixel((0, y))[1]) / unit, (pixel((l, 0))[0] - cx) / unit, (pixel((r, 0))[0] - cx) / unit] for y, l, r in plan["mass"])

    seen = [q for p, pts in outlines if p["side"] != "back" for q in pts]
    x0, y0 = (int(min(q[i] for q in seen)) - 4 for i in (0, 1))
    x1, y1 = (int(max(q[i] for q in seen)) + 5 for i in (0, 1))
    im = Image.open(picture).convert("RGBA")
    im = Image.alpha_composite(Image.new("RGBA", im.size, "white"), im).convert("RGB").crop((x0, y0, x1, y1))
    px = np.asarray(im.resize((im.width * FINE, im.height * FINE), Image.LANCZOS), float)
    lum = filters.gaussian(px @ [.3, .59, .11], 1.6, preserve_range=True)
    level = {k: float(c @ [.3, .59, .11]) for k, c in rgb.items()}
    inside = np.zeros(lum.shape, bool)
    for p, pts in outlines:
        if p["side"] != "back":
            q = (np.array(pts) - [x0, y0]) * FINE
            inside |= draw.polygon2mask(lum.shape, q[:, ::-1])
    # Where the front curves round to the side a line would smear: the ink line round the mass draws it.
    ys, xs = np.mgrid[0:lum.shape[0], 0:lum.shape[1]]
    hy = (cy - (y0 + ys[:, 0] / FINE)) / unit
    m = np.array(mass)
    left, right = np.interp(hy, m[:, 0], m[:, 1])[:, None], np.interp(hy, m[:, 0], m[:, 2])[:, None]
    hx = (x0 + xs / FINE - cx) / unit
    near_side = np.minimum(np.abs(hx - left), np.abs(hx - right)) < 0.075
    edge_on = np.minimum(np.abs(hx - left), np.abs(hx - right)) < 0.030
    rim = morphology.disk(int(plan.get("rim", 3) * FINE))
    side = near_side & ~morphology.erosion(inside, rim)
    # The outline runs down the middle of its ink line, which the engine draws.
    side |= edge_on | ~morphology.erosion(inside, morphology.disk(int(plan.get("border", 1.6) * FINE)))

    out = [f'hair("traced", color="{plan["colors"]["base"]}", inside="{plan["colors"]["inside"]}", ink="{plan["colors"]["ink"]}", line={plan.get("line", 1.8) / unit:.4f},',
           "  mass=[" + ",".join(f"({y:.3f},{l:.3f},{r:.3f})" for y, l, r in mass) + "]),"]
    for p, pts in outlines:
        keys = "".join(f', {k}={json.dumps(p[k])}' for k in ("lift", "puff", "depth", "color") if k in p)
        out.append(f'panel("{p["side"]}", points={show(map(head, pts))}{keys}),')

    def shapes(field, cut, color, smallest):
        """Outlines of `field > cut`, large ones first; holes are painted back in what shows there."""
        found = []
        for c in measure.find_contours(np.pad(field, 2, constant_values=-1e3), cut):
            c = measure.approximate_polygon(c - 2, 0.45 * FINE / 2)[:-1]
            if len(c) < 3:
                continue
            a = 0.5 * float(np.sum(c[:, 1] * np.roll(c[:, 0], -1) - np.roll(c[:, 1], -1) * c[:, 0]))
            if abs(a) < smallest * FINE * FINE:
                continue
            found.append((abs(a), a, c))
        sign = np.sign(max(found, key=lambda f: f[0])[1]) if found else 1
        for _, a, c in sorted(found, key=lambda f: -f[0]):
            pts = [head((x0 + x / FINE, y0 + y / FINE)) for y, x in c]
            hue = color
            if np.sign(a) != sign:
                seen = np.median(lum[draw.polygon2mask(lum.shape, c)])
                hue = plan["colors"]["inside" if seen < 0.5 * (level["base"] + level["inside"]) else "base"]
            out.append(f'mark("front", points={show(pts)}, color="{hue}"),')

    keep = inside & ~side
    # The soft edge of an ink line looks like shadow: shadows are what is left away from the ink.
    edge = level["ink"] + plan.get("ink_cut", 0.38) * (level["base"] - level["ink"])
    ink = keep & (lum < edge)
    shade = keep & (lum < level["base"] - 0.40 * (level["base"] - level["inside"]))
    core = morphology.remove_small_objects(shade & ~morphology.dilation(ink, morphology.disk(int(1.1 * FINE))), max_size=int(1.2 * FINE * FINE))
    shade &= morphology.dilation(core, morphology.disk(int(1.2 * FINE)))
    shapes(filters.gaussian(shade.astype(float), 1.8), 0.5, plan["colors"]["inside"], 2.0)
    shapes(filters.gaussian(ink.astype(float), 1.3), 0.5, plan["colors"]["ink"], 2.5)
    # Lights: nearer to the light colour than to the hair, and lying on hair rather than on skin.
    near = np.linalg.norm(px - rgb["base"], axis=2) - np.linalg.norm(px - rgb["light"], axis=2)
    lit = np.where(inside & (np.linalg.norm(px - rgb["light"], axis=2) < 45) & ((cy - y0 - ys / FINE) / unit > plan.get("light_from", 0.7)), near, -99)
    shapes(lit, 0, plan["colors"]["light"], 0.8)

    for k in plan.get("marks", []):
        pts = np.array([[*head(pixel(q)), q[2] / zoom / unit] for q in k["points"]])
        d = np.gradient(pts[:, :2], axis=0)
        n = np.stack([-d[:, 1], d[:, 0]], 1) / np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
        ring = np.concatenate([pts[:, :2] + n * pts[:, 2:], (pts[:, :2] - n * pts[:, 2:])[::-1]])
        out.append(f'mark("{k["side"]}", points={show([(round(x, 4), round(y, 4)) for x, y in ring])}, color="{k.get("color", plan["colors"]["ink"])}"),')
    print("_hair = [\n  " + "\n  ".join(out) + "\n]")


if __name__ == "__main__":
    main(*sys.argv[1:3])
