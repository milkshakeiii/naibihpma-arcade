"""Build Quiet Survey's page: index.html, one self-contained file with the store kit, the
simulation, the game and the shell inlined.
Run: python3 -I build.py"""
import subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parent.parent
try:
    rev = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=root, capture_output=True, text=True).stdout.strip() or 'dev'
except OSError:
    rev = 'dev'
parts = {
    '__STORE_JS__': (root / 'autopilot' / 'kit' / 'store.js').read_text(),
    '__SIM_JS__': (here / 'sim.js').read_text(),
    '__GAME_JS__': (here / 'game.js').read_text(),
    '__SHELL_JS__': (here / 'shell.js').read_text().replace('__BUILD__', rev),
}
page = (here / 'page.html').read_text()
for key, js in parts.items():
    assert '</script' not in js.lower(), key
    assert page.count(key) == 1, key
    page = page.replace(key, js)
(here / 'index.html').write_text(page)
print('index.html', len(page), 'bytes')
