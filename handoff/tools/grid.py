# grid.py out.png cellw  row "label:path" ... with '/' separating rows
import sys
from PIL import Image, ImageDraw
out, cw, *rest = sys.argv[1:]; cw = int(cw)
rows, cur = [], []
for a in rest:
    if a == '/': rows.append(cur); cur = []
    else: cur.append(a)
if cur: rows.append(cur)
ims = []
for r in rows:
    line = []
    for a in r:
        lab, p = a.split(':', 1)
        im = Image.open(p).convert('RGB'); im = im.resize((cw, round(im.height * cw / im.width)), Image.LANCZOS)
        ImageDraw.Draw(im).text((4, 3), lab, fill=(180, 0, 0)); line.append(im)
    ims.append(line)
W = max(sum(i.width for i in l) for l in ims); H = sum(max(i.height for i in l) for l in ims)
g = Image.new('RGB', (W, H), 'white'); y = 0
for l in ims:
    x = 0
    for i in l: g.paste(i, (x, y)); x += i.width
    y += max(i.height for i in l)
g.save(out)
