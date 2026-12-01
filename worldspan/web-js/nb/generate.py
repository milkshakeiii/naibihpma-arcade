"""Remake the source art with nb-pixel (tools/nb-pixel) and Nano Banana 2.1, with the prompts and
settings the committed PNGs came from. Generation isn't repeatable, so a new run gives new
pictures: look at them before keeping any. Needs GEMINI_API_KEY in the environment (never
stored) and puts this folder's gemini-api stand-in on PATH for nb-pixel.
  python3 -I generate.py mortar   -> mortar_sheet.png (the five-facing sheet; then build_mortar.py)
  python3 -I generate.py ball     -> cannonball.png (the first ball of a sheet of eight)"""
import os, subprocess, sys
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
NB = here.parent.parent.parent / 'tools' / 'nb-pixel' / 'nb_pixel.py'
STYLE = 'grey fitted stone blocks, one bright blue painted band, 1-pixel dark outline, 64-color VGA palette'
MORTAR = ('sprite sheet: one row of five small separate views, each tower only about one ninth of the image width, '
          'of the same squat round stone mortar tower, evenly spaced with wide empty gaps between them, seen from a '
          'high three-quarter top-down view, each with a short fat dark iron mortar barrel on its top; left to right '
          'the barrel points straight up away from the viewer, up and to the right, to the right, down and to the '
          'right toward the viewer (its open round muzzle seen at the lower right of the tower top), straight down '
          'toward the viewer (its open round muzzle facing us). Identical tower in every view, ' + STYLE +
          ', every base on the same baseline')
BALL = ('sprite sheet: one row of eight tiny separate copies of a round dark iron cannonball with a small bright '
        'highlight at its upper left and a darker lower right, evenly spaced with wide empty gaps, each ball only '
        'about one twentieth of the image width, 1-pixel dark outline, 64-color VGA palette')
JOBS = {'mortar': (MORTAR, '16x16', '24', 'mortar_sheet.png'), 'ball': (BALL, '8x8', '12', 'ball_sheet.png')}

def generate(job):
    prompt, grid, colors, out = JOBS[job]
    (here / 'raw').mkdir(exist_ok=True)
    cmd = ['python3', '-I', str(NB), 'generate', prompt, '--grid-hint', grid, '--pad', '1', '--colors', colors,
           '--vga-6bit', '--mode', 'sprite', '--aspect-ratio', '21:9', '--keep-raw', str(here / 'raw' / f'{job}.jpg'),
           '-o', str(here / out)]
    subprocess.run(cmd, check=True, env={**os.environ, 'PATH': f'{here}:' + os.environ['PATH']})
    if job == 'ball':                               # keep the sheet's first ball, cropped
        sheet = Image.open(here / out).convert('RGBA')
        x = next(x for x in range(sheet.width) if any(sheet.getpixel((x, y))[3] for y in range(sheet.height)))
        end = next(e for e in range(x, sheet.width + 1)
                   if e == sheet.width or not any(sheet.getpixel((e, y))[3] for y in range(sheet.height)))
        piece = sheet.crop((x, 0, end, sheet.height))
        piece.crop(piece.getbbox()).save(here / 'cannonball.png')
        (here / out).unlink()

for job in sys.argv[1:] or ['mortar', 'ball']:
    generate(job)
