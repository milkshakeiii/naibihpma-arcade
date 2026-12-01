"""Build the JavaScript Worldspan.
  worldspan.js  the port (worldspan.src.js) with ../art's palette and sprite grids and
                touch_sprites.txt embedded verbatim; the parity check and tests load it
  index.html    the self-contained page: page.html with the port, nb/nb_art.js and shell.js
Run: python3 -I build.py"""
from pathlib import Path

here = Path(__file__).resolve().parent
art = here.parent / 'art'

src = (here / 'worldspan.src.js').read_text()
for key, path in [('__PALETTE__', art / 'palette.txt'), ('__SPRITES__', art / 'sprites.txt'),
                  ('__TOUCH_SPRITES__', here / 'touch_sprites.txt')]:
    text = path.read_text()
    assert '`' not in text and '${' not in text and '\\' not in text, path
    assert src.count(key) == 1, key
    src = src.replace(key, text)
(here / 'worldspan.js').write_text(src)

page = (here / 'page.html').read_text()
nb_art = (here / 'nb' / 'nb_art.js').read_text()
shell = (here / 'shell.js').read_text()
for js in (src, nb_art, shell):
    assert '</script' not in js.lower()
page = page.replace('__WORLDSPAN_JS__', src).replace('__NB_ART__', nb_art).replace('__SHELL_JS__', shell)
(here / 'index.html').write_text(page)
print('worldspan.js', len(src), 'bytes; index.html', len(page), 'bytes')
