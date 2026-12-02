"""Cut the nb-pixel sheets into Creature Fitter's sprites and write nb_art.js.
Each creature is cut from its sheet and turned a quarter clockwise to face right (whole pixels).
- The portrait (fitting window, title) is the creature as drawn.
- The battle sprite is the portrait reduced offline by a whole factor: each k x k block becomes
  its most common colour (outlines aside), then gets a fresh 1-pixel ink outline. The battle
  tiles are 12 px, and Nano Banana draws these creatures at 25-70 px.
Colours are 6-bit VGA (channel & 0xFC) and become palette entries 70 and up.
Run: python3 -I pack.py"""
from collections import Counter
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
# sheet, crop box (as cut from the extracted sheet), battle reduction factor
CUTS = {
    'newt': ('small', (1, 2, 27, 60), 4), 'axolotl': ('small', (78, 3, 110, 59), 4),
    'frog': ('small', (159, 1, 189, 31), 2), 'olm': ('small', (245, 1, 262, 62), 4),
    'toad': ('medium', None, 2), 'salamander': ('medium', None, 3), 'caecilian': ('large', None, 2),
}
INK = (16, 16, 20)

def blobs(im):
    W, H = im.size; a = im.load(); seen = set(); out = []
    for y in range(H):
        for x in range(W):
            if a[x, y][3] and (x, y) not in seen:
                st = [(x, y)]; seen.add((x, y)); pts = []
                while st:
                    p = st.pop(); pts.append(p)
                    for dx in (-1, 0, 1):
                        for dy in (-1, 0, 1):
                            q = (p[0] + dx, p[1] + dy)
                            if 0 <= q[0] < W and 0 <= q[1] < H and q not in seen and a[q][3]:
                                seen.add(q); st.append(q)
                if len(pts) > 30:
                    xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
                    out.append((min(xs), min(ys), max(xs) + 1, max(ys) + 1))
    return sorted(out)

def reduce(im, k):
    W, H = im.size; ow, oh = (W + k - 1) // k, (H + k - 1) // k
    o = Image.new('RGBA', (ow, oh), (0, 0, 0, 0)); a = im.load(); b = o.load()
    dark = lambda c: sum(c[:3]) < 120
    for y in range(oh):
        for x in range(ow):
            cs = [a[x * k + i, y * k + j] for j in range(k) for i in range(k) if x * k + i < W and y * k + j < H]
            op = [c for c in cs if c[3]]
            if len(op) * 2 < len(cs): continue
            inner = [c[:3] for c in op if not dark(c)]
            col = Counter(inner or [c[:3] for c in op]).most_common(1)[0][0]
            b[x, y] = col + (255,)
    out = o.copy(); c = out.load()
    for y in range(oh):
        for x in range(ow):
            if b[x, y][3] == 0 and any(0 <= x + dx < ow and 0 <= y + dy < oh and b[x + dx, y + dy][3]
                                       for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                c[x, y] = INK + (255,)
    return out

sheets = {n: Image.open(here / f'{n}_sheet.png').convert('RGBA') for n in ('small', 'medium', 'large')}
first = {n: blobs(im) for n, im in sheets.items()}
picked = {'toad': first['medium'][0], 'salamander': first['medium'][2], 'caecilian': first['large'][0]}
palette = {(16, 16, 20): 1}
next_idx = 70
def index(rgb):
    global next_idx
    rgb = tuple(v & 0xFC for v in rgb)
    if rgb not in palette:
        assert next_idx < 256, 'palette full'
        palette[rgb] = next_idx; next_idx += 1
    return palette[rgb]
def grid(im):
    px = []
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            px.append(index(p[:3]) if p[3] else 0)
    return {'w': im.width, 'h': im.height, 'px': px}
sprites = {}
for name, (sheet, box, k) in CUTS.items():
    im = sheets[sheet].crop(box or picked[name])
    im = im.crop(im.getbbox()).rotate(-90, expand=True)
    sprites[name + '_big'] = grid(im)
    small = reduce(im, k)
    sprites[name] = grid(small.crop(small.getbbox()))
    print(f"{name:11} portrait {im.width}x{im.height}, battle {sprites[name]['w']}x{sprites[name]['h']} (1/{k})")
import json
pal = {i: '%02x%02x%02x' % rgb for rgb, i in palette.items() if i >= 70}
js = ('// nb-pixel art for Creature Fitter (made by nb/generate.py, cut by nb/pack.py). Palette entries from 70.\n'
      'const CF_ART = ' + json.dumps({'palette': pal, 'sprites': sprites}, separators=(',', ':')) + ';\n'
      "if (typeof module !== 'undefined') module.exports = CF_ART;\n")
(here / 'nb_art.js').write_text(js)
print('palette entries', len(pal), '; nb_art.js', len(js), 'bytes')
