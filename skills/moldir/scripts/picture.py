#!/usr/bin/env python3
"""Measure a picture of a character instead of guessing, and lay the model beside it.

  python3 picture.py look PICTURE [x,y,w,h] [--out crop.png]
      an enlarged crop with rulers in pixels of the picture, to read points off
  python3 picture.py colors PICTURE x,y [x,y ...]
      the exact colour at each point, as "#rrggbb"
  python3 picture.py face PICTURE --eyes x,y x,y --chin x,y [--who girl|boy|woman|man] [more: picture.py face]
      the face of the picture: skin, eyes, irises, lashes, brows, mouth, jaw and what is painted on it
  python3 picture.py hair PICTURE --eyes x,y x,y --chin x,y --hair x,y [x,y ...] [more: picture.py hair]
      the hair of the picture as locks for the recipe, and a picture of what was found
  python3 picture.py clothes PICTURE --chin x,y --shoulders x,y x,y --belt x,y --top WORD [more: picture.py clothes]
      the clothes of the picture: cut, lengths, colours and what is drawn on them
  python3 picture.py cloth PICTURE x,y[,size] ... [--wear WORD] [more: picture.py cloth]
      what a garment is made of, by its threads and its light, as `fabric=`
  python3 picture.py compare PICTURE RECIPE.sculta --eyes x,y --chin x,y [--turn DEG] [--crop x,y,w,h] [--out compare.png]
      picture, model and both mixed, at the same scale and place. --eyes is the point between the
      eyes, --chin the tip of the chin; --turn is how far the figure is turned to the viewer's right

Needs pillow (pip install pillow). `compare` also needs node for the engine.
"""
import os
import subprocess
import sys
import tempfile

try:
    from PIL import Image, ImageDraw, ImageFont, ImageOps
except ImportError:
    sys.exit("ERR this needs pillow: pip install pillow")

HERE = os.path.dirname(os.path.abspath(__file__))
INK, PAPER = (225, 30, 60), (255, 255, 255)


def load(path):
    """The picture as it is meant to be seen: turned upright, on white where it is transparent."""
    im = ImageOps.exif_transpose(Image.open(path)).convert("RGBA")
    return Image.alpha_composite(Image.new("RGBA", im.size, "white"), im).convert("RGB")


def numbers(text, count):
    try:
        out = [float(v) for v in text.split(",")]
    except ValueError:
        out = []
    if len(out) != count:
        sys.exit(f"ERR expected {count} numbers with commas between them, got {text!r}")
    return out


def font(size):
    try:
        return ImageFont.load_default(size)
    except TypeError:  # pillow before 10.1 has one size only
        return ImageFont.load_default()


def label(draw, at, text, size=20, anchor="la"):
    box = draw.textbbox(at, text, font=font(size), anchor=anchor)
    draw.rectangle([box[0] - 3, box[1] - 2, box[2] + 3, box[3] + 2], fill=PAPER)
    draw.text(at, text, font=font(size), fill=INK, anchor=anchor)


def look(picture, box, out):
    im = load(picture)
    x, y, w, h = numbers(box, 4) if box else (0, 0, *im.size)
    x, y = max(0, int(x)), max(0, int(y))
    w, h = min(int(w), im.width - x), min(int(h), im.height - y)
    if w < 4 or h < 4:
        sys.exit(f"ERR that crop is outside the picture, which is {im.width} x {im.height}")
    zoom = min(1100 / w, 1100 / h)
    crop = im.crop((x, y, x + w, y + h)).resize((round(w * zoom), round(h * zoom)), Image.LANCZOS)
    draw = ImageDraw.Draw(crop, "RGBA")
    # A step that gives six to twelve lines, in round numbers.
    step = next(s for s in (1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 5000) if max(w, h) / s <= 12)
    for k in range(int(x // step), int((x + w) // step) + 2):
        px = (k * step - x) * zoom
        if 0 <= px <= crop.width:
            draw.line([(px, 0), (px, crop.height)], fill=(*INK, 90))
            label(draw, (px + 3, 3), str(k * step), 17)
    for k in range(int(y // step), int((y + h) // step) + 2):
        py = (k * step - y) * zoom
        if 0 <= py <= crop.height:
            draw.line([(0, py), (crop.width, py)], fill=(*INK, 90))
            label(draw, (3, py + 3), str(k * step), 17)
    crop.save(out)
    print(f"{out}: {w} x {h} from ({x},{y}) of a picture of {im.width} x {im.height}, lines every {step} pixels")


def colors(picture, points):
    im = load(picture)
    r = max(1, round(min(im.size) / 300))
    for p in points:
        x, y = (int(v) for v in numbers(p, 2))
        if not (0 <= x < im.width and 0 <= y < im.height):
            print(f"{p}: outside, the picture is {im.width} x {im.height}")
            continue
        near = [im.getpixel((i, j)) for i in range(max(0, x - r), min(im.width, x + r + 1)) for j in range(max(0, y - r), min(im.height, y + r + 1))]
        mid = [sorted(c[k] for c in near)[len(near) // 2] for k in range(3)]
        spread = max(max(c[k] for c in near) - min(c[k] for c in near) for k in range(3))
        note = "" if spread < 60 else "   (on an edge: two colours meet here, take a point beside it)"
        print(f"{p}: #{mid[0]:02x}{mid[1]:02x}{mid[2]:02x}{note}")


def compare(picture, recipe, opt):
    im = load(picture)
    (ex, ey), (cx, cy) = numbers(opt["eyes"], 2), numbers(opt["chin"], 2)
    if cy - ey < 8:
        sys.exit("ERR the chin has to lie below the eyes, at least 8 pixels")
    with tempfile.TemporaryDirectory() as d:
        shot = os.path.join(d, "model.png")
        cmd = ["node", os.path.join(HERE, "anime.mjs"), "frame", recipe, "--photo", f"{im.width}x{im.height}", "--eyes", f"{ex},{ey}", "--chin", f"{cx},{cy}", "--turn", opt.get("turn", "0"), "--out", shot]
        try:
            run = subprocess.run(cmd, capture_output=True, text=True)
        except FileNotFoundError:
            sys.exit("ERR compare needs node on the PATH")
        if run.returncode:
            sys.exit(run.stderr.strip() or run.stdout.strip())
        model = Image.open(shot).convert("RGB").resize(im.size, Image.LANCZOS)
    x, y, w, h = numbers(opt["crop"], 4) if "crop" in opt else (0, 0, *im.size)
    box = (int(x), int(y), int(x + w), int(y + h))
    zoom = min(1000 / h, 660 / w)
    size = (round(w * zoom), round(h * zoom))
    parts = [i.crop(box).resize(size, Image.LANCZOS) for i in (im, model, Image.blend(im, model, 0.5))]
    sheet = Image.new("RGB", (size[0] * 3 + 16, size[1]), PAPER)
    draw = ImageDraw.Draw(sheet, "RGBA")
    for k, (p, name) in enumerate(zip(parts, ("picture", "model", "both"))):
        left = k * (size[0] + 8)
        sheet.paste(p, (left, 0))
        # The same two heights through all three: what else is off shows against them.
        for gy in (ey, cy):
            t = (gy - y) * zoom
            draw.line([(left, t), (left + size[0], t)], fill=(*INK, 110))
        label(draw, (left + 6, size[1] - 28), name, 18)
    sheet.save(opt["out"])
    print(f"{opt['out']}: picture, model, both mixed; the red lines are the eyes and the chin")


def main(args):
    if args and args[0] == "face":
        import face
        return face.main(args[1:])
    if args and args[0] == "hair":
        import hair
        return hair.main(args[1:])
    if args and args[0] == "clothes":
        import clothes
        return clothes.main(args[1:])
    if args and args[0] == "cloth":
        import cloth
        return cloth.main(args[1:])
    opt, rest = {}, []
    it = iter(args)
    for a in it:
        if a.startswith("--"):
            opt[a[2:]] = next(it, None) or sys.exit(f"ERR {a} needs a value")
        else:
            rest.append(a)
    if len(rest) < 2 or rest[0] not in ("look", "colors", "compare"):
        sys.exit(__doc__.strip())
    if not os.path.exists(rest[1]):
        sys.exit(f"ERR no such picture: {rest[1]}")
    if rest[0] == "look":
        look(rest[1], rest[2] if len(rest) > 2 else None, opt.get("out", "look.png"))
    elif rest[0] == "colors":
        colors(rest[1], rest[2:]) if len(rest) > 2 else sys.exit("ERR which points? x,y x,y ...")
    else:
        if len(rest) < 3 or not {"eyes", "chin"} <= opt.keys():
            sys.exit("ERR compare PICTURE RECIPE.sculta --eyes x,y --chin x,y")
        compare(rest[1], rest[2], {"out": "compare.png", **opt})


if __name__ == "__main__":
    main(sys.argv[1:])
