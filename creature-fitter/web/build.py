"""Build the Creature Fitter playtest page.
  index.html  page.html with data.js, engine.js, teams.js, nb/nb_art.js, fitter.src.js and shell.js inlined
Run: python3 -I build.py"""
from pathlib import Path

here = Path(__file__).resolve().parent
page = (here / 'page.html').read_text()
for key, name in [('__DATA_JS__', 'data.js'), ('__ENGINE_JS__', 'engine.js'), ('__TEAMS_JS__', 'teams.js'), ('__ART_JS__', 'nb/nb_art.js'),
                  ('__FITTER_JS__', 'fitter.src.js'), ('__SHELL_JS__', 'shell.js')]:
    js = (here / name).read_text()
    assert '</script' not in js.lower(), name
    assert page.count(key) == 1, key
    page = page.replace(key, js)
(here / 'index.html').write_text(page)
print('index.html', len(page), 'bytes')
