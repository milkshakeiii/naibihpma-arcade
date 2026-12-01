"""Pack the mortar (mortar_base.png and the cannon_*.png barrels) and cannonball.png into
nb_art.js, the art the page hands to the game (Worldspan.useArt). Everything sits in a 24x29
frame with the base centred between columns 11 and 12. The blue band goes onto the game's
team-colour ramp (32-34) so a red team would still remap it; every other colour gets a palette
index from 64 up. Page options ride along: four facings (quarter turns), each facing's muzzle,
edge margins, big buttons, and a ground painted from a fixed 1024x1024 span."""
import json
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
TEAM = [(32, 0x1c4c8c), (33, 0x3c8ce0), (34, 0x9cd4ff)]
lum = lambda v: 0.299 * (v >> 16) + 0.587 * ((v >> 8) & 255) + 0.114 * (v & 255)
pal, idx = {}, {}

def index(c):
    v = int(c, 16)
    r, g, b = v >> 16, (v >> 8) & 255, v & 255
    if b > r + 40 and b > g + 20:
        return min(TEAM, key=lambda t: abs(lum(t[1]) - lum(v)))[0]
    if c not in idx:
        idx[c] = 64 + len(idx)
        pal[idx[c]] = c
    return idx[c]

def grid(im, pad_left=0, width=None):
    width = width or im.width
    canvas = Image.new('RGBA', (width, im.height), (0, 0, 0, 0))
    canvas.paste(im, (pad_left, 0))
    w, h = canvas.size
    return {'w': w, 'h': h, 'px': [0 if canvas.getpixel((x, y))[3] == 0 else index('%02x%02x%02x' % canvas.getpixel((x, y))[:3])
                                   for y in range(h) for x in range(w)]}

sprites = {n: grid(Image.open(here / f'{n}.png').convert('RGBA'), 1, 24)
           for n in ['mortar_base', 'cannon_n', 'cannon_e', 'cannon_s']}
# The projectile: an iron cannonball. A ball doesn't spin visibly, so both flight frames match.
ball = Image.open(here / 'cannonball.png').convert('RGBA')
ball = ball.crop(ball.getbbox())
sprites['disc0'] = grid(ball)
sprites['disc1'] = sprites['disc0']
# Where each barrel's mouth is drawn, as (ground px out along the facing, height): N, E, S, W.
m = {0: [2, 20], 2: [6, 20], 4: [12, 20], 6: [6, 20]}
muzzles = [m[f] if f in m else [6, 20] for f in range(8)]
art = {'palette': {str(k): v for k, v in pal.items()}, 'sprites': sprites, 'muzzles': muzzles, 'turnStep': 2,
       'edge': [12, 23, 12, 6], 'bigUi': True, 'groundSpan': 1024,
       'source': 'nb-pixel (Nano Banana 2.1): base and barrels from mortar sheet fix_a (base from the north view with its barrel removed; barrels from the up-right, up and facing-us views), cannonball ball_a'}
assert max(pal) < 256
(here / 'nb_art.js').write_text('const NB_ART = ' + json.dumps(art, separators=(',', ':')) + ';\n')
print('nb_art.js: palette entries', len(pal), 'sprites', {k: (v['w'], v['h']) for k, v in sprites.items()})
