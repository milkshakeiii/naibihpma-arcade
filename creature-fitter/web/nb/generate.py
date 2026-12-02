"""Make the creature and stone sprites with nb-pixel (tools/nb-pixel) and Nano Banana 2.1, with the
prompts and settings the committed sheets came from. Generation isn't repeatable, so a new run gives
new pictures: look at them before keeping any. Needs GEMINI_API_KEY in the environment (never
stored) and puts this folder's gemini-api stand-in on PATH for nb-pixel.
  python3 -I generate.py small    -> small_sheet.png  (newt, axolotl, frog, olm)
  python3 -I generate.py medium   -> medium_sheet.png (toad, salamander)
  python3 -I generate.py large    -> large_sheet.png  (giant caecilian)
  python3 -I generate.py stone    -> stone_sheet.png  (the summoning stone)
Then pack.py cuts the sheets into nb_art.js."""
import os, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
NB = here.parent.parent.parent / 'tools' / 'nb-pixel' / 'nb_pixel.py'
STYLE = ('seen from directly above (top-down view), facing right, 1-pixel dark outline, bright readable colors, '
         'early 1990s VGA game sprite, 64-color VGA palette, plain empty background')
SMALL = ('sprite sheet: two rows of eight tiny separate amphibians, evenly spaced on a grid with wide empty gaps, '
         'each only about one twentieth of the image width; top row two each of: an orange newt with a long tail, a '
         'pink axolotl with frilly red gills, a green crouched frog, a pale pinkish-white long thin cave olm; bottom '
         'row the same eight again; ' + STYLE)
MEDIUM = ('sprite sheet: one row of four separate amphibians, evenly spaced with wide empty gaps, each about one '
          'tenth of the image width: two copies of a fat round brown warty toad with bulging yellow eyes, then two '
          'copies of a glossy black fire salamander with bright yellow spots and four splayed legs; ' + STYLE)
LARGE = ('sprite sheet: one row of three separate giant purple-grey caecilians, legless worm-like amphibians with '
         'ring-shaped segments, each coiled in a loose round spiral with its small blunt head at the outer end, evenly '
         'spaced with wide empty gaps, each about one sixth of the image width; ' + STYLE)
STONE = ('sprite sheet: one row of three separate round grey standing stones seen from directly above, each with a '
         'pale carved rune ring on its top, evenly spaced with wide gaps, each about one tenth of the image width, '
         '1-pixel dark outline, early 1990s VGA game sprite, 64-color VGA palette, plain empty background')
JOBS = {'small': (SMALL, '12x12', '32'), 'medium': (MEDIUM, '24x24', '32'), 'large': (LARGE, '24x24', '24'),
        'stone': (STONE, '24x24', '16')}

def generate(job):
    prompt, grid, colors = JOBS[job]
    (here / 'raw').mkdir(exist_ok=True)
    cmd = ['python3', '-I', str(NB), 'generate', prompt, '--grid-hint', grid, '--pad', '1', '--colors', colors,
           '--vga-6bit', '--mode', 'sprite', '--aspect-ratio', '21:9', '--keep-raw', str(here / 'raw' / f'{job}.jpg'),
           '-o', str(here / f'{job}_sheet.png')]
    subprocess.run(cmd, check=True, env={**os.environ, 'PATH': f'{here}:' + os.environ['PATH']})

for job in sys.argv[1:] or list(JOBS):
    generate(job)
