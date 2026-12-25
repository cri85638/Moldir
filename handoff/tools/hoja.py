# hoja.py out.png dir kind_ang cols cellw y0 y1 title  name=label ...   Contact sheet of eye views, cropped to y0..y1 of the height.
import sys
from PIL import Image, ImageDraw, ImageFont
out, d, view, cols, cw, y0, y1, title, *names = sys.argv[1:]
cols, cw, y0, y1 = int(cols), int(cw), float(y0), float(y1)
def font(n):
    for p in ('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', '/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf'):
        try: return ImageFont.truetype(p, n)
        except OSError: pass
    return ImageFont.load_default(n)
F, T = font(min(34, max(18, cw // 16))), font(min(60, max(28, cw // 9))); bar = F.size + 14; top = T.size + 30 if title else 0
cells = []
for n in names:
    n, lab = n.split('=', 1); lab = lab.replace('~', ' ')
    views = view.split('+'); parts = []
    for v in views:
        im = Image.open(f'{d}/{n}_{v}.png').convert('RGB'); parts.append(im.crop((0, int(y0 * im.height), im.width, int(y1 * im.height))))
    w = sum(p.width for p in parts); im = Image.new('RGB', (w, parts[0].height)); x = 0
    for p in parts: im.paste(p, (x, 0)); x += p.width
    cells.append((lab, im.resize((cw, round(im.height * cw / im.width)), Image.LANCZOS)))
ch = cells[0][1].height + bar; rows = -(-len(cells) // cols)
g = Image.new('RGB', (cols * (cw + 8) + 8, top + rows * (ch + 8) + 8), 'white'); D = ImageDraw.Draw(g)
if title: D.text((16, 14), title, fill=(40, 40, 60), font=T)
for i, (lab, im) in enumerate(cells):
    x, y = 8 + (i % cols) * (cw + 8), top + 8 + (i // cols) * (ch + 8)
    g.paste(im, (x, y)); D.text((x + cw // 2, y + im.height + bar // 2), lab, fill=(40, 40, 60), font=F, anchor='mm')
g.save(out); print(out, g.size)
