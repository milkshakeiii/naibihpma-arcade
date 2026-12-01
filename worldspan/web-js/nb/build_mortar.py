"""The four-facing mortar from nb-pixel's five-facing sheet (mortar_sheet.png, made by generate.py):
one shared base and three barrels, every pixel nb-pixel's except the filled opening and the
relit south muzzle ring.

The sheet's five towers (barrel up, up-right, right, down-right, down) are split apart and
bottom-aligned in a 22x29 frame with the base centred at column 10.5. The base is the up view's
body with its barrel removed and its opening closed (back rim edge, rim stones, dark well). The
barrels, cut out by per-row column masks: the up-right view's is east tilted for the lob (west
mirrors it), the up view's is north, the down view's (muzzle facing us) is south.
Writes mortar_base.png and cannon_n.png, cannon_e.png, cannon_s.png."""
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
H = 29
CLEAR = (0, 0, 0, 0)
C = lambda h: tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

sheet = Image.open(here / 'mortar_sheet.png').convert('RGBA')
cols = [any(sheet.getpixel((x, y))[3] for y in range(sheet.height)) for x in range(sheet.width)]
runs, x = [], 0
while x < sheet.width:
    if cols[x]:
        s = x
        while x < sheet.width and cols[x]:
            x += 1
        runs.append((s, x))
    else:
        x += 1
assert len(runs) == 5, runs
views = {}
for name, (a, b) in zip(['n', 'ne', 'e', 'se', 's'], runs):
    piece = sheet.crop((a, 0, b, sheet.height))
    views[name] = piece.crop(piece.getbbox())

def view(n):
    im = views[n]
    return im, H - im.height                      # row offset into the 29-row frame

base, _ = view('n')
base = base.copy()
R, X, c, a, b = C('000000'), C('9ca4a0'), C('a0a4a4'), C('383838'), C('343438')
for y in range(0, 5):                                                      # the north barrel
    for x in range(22):
        base.putpixel((x, y), CLEAR)
for x in range(8, 14):
    base.putpixel((x, 5), R)                                               # back rim's top edge
for x in range(9, 13):
    base.putpixel((x, 6), R)
for x, col in zip(range(7, 15), [X, c, X, c, c, X, c, X]):
    base.putpixel((x, 7), col)                                             # back rim stones
for y in range(8, 13):
    for x in range(7, 15):
        base.putpixel((x, y), a if y < 10 else b)                          # the dark well
for x in range(22):
    if base.getpixel((x, 5))[3] and not base.getpixel((x, 6))[3]:
        base.putpixel((x, 5), CLEAR)

def barrel(n, rows):
    im, off = view(n)
    out = Image.new('RGBA', (22, H), CLEAR)
    for r, (x0, x1) in rows.items():
        for x in range(x0, x1 + 1):
            p = im.getpixel((x, r))
            if p[3]:
                out.putpixel((x, r + off), p)
    return out

north = barrel('n', {0: (8, 13), 1: (7, 14), 2: (7, 14), 3: (8, 13), 4: (8, 13), 5: (8, 13), 6: (9, 12),
                     7: (7, 14), 8: (7, 14), 9: (7, 14), 10: (7, 14), 11: (7, 13), 12: (7, 14)})
east = barrel('ne', {0: (15, 17), 1: (14, 18), 2: (14, 19), 3: (13, 20), 4: (13, 20), 5: (11, 20), 6: (10, 19),
                     7: (9, 19), 8: (8, 17), 9: (7, 16), 10: (7, 15), 11: (7, 14)})
south = barrel('s', {2: (9, 12), 3: (8, 13), 4: (7, 14), 5: (7, 14), 6: (7, 14), 7: (7, 14), 8: (7, 14),
                     9: (7, 14), 10: (7, 14), 11: (7, 14), 12: (7, 14), 13: (8, 13), 14: (8, 11)})
# The south muzzle: its ring lit (the game's iron3, and nb's mid iron) so it reads as a mouth
# facing us, the bore left black.
LIGHT, MID = (0x9a, 0xa4, 0xb8, 255), (0x68, 0x70, 0x6c, 255)
for y in range(12, 18):
    for x in range(8, 14):
        p = south.getpixel((x, y))
        if p[3] and p[:3] != (0, 0, 0):
            south.putpixel((x, y), LIGHT if y <= 13 else MID)

for n, im in [('mortar_base', base), ('cannon_n', north), ('cannon_e', east), ('cannon_s', south)]:
    im.save(here / f'{n}.png')
print('wrote mortar_base.png, cannon_n.png, cannon_e.png, cannon_s.png')
