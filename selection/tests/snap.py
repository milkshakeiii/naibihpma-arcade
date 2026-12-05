"""Screenshots of Selection at real pixels, for looking at: the guided first scenario (laying out,
watching, the season card), then later scenarios mid-season.
Run: python3 -I tests/snap.py <out-dir> [--phone]"""
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
args = [a for a in sys.argv[1:] if not a.startswith('--')]
out = Path(args[0] if args else here / 'snaps')
out.mkdir(parents=True, exist_ok=True)
url = (here / 'web-js' / 'index.html').as_uri() + '#debug'
phone = '--phone' in sys.argv


def at(page, x, y):
    """Where world pixel (x, y) is on the page, through the phone's cropped frame and turn."""
    l = page.evaluate('selLayout()')
    n, d = l['N'], l['dpr']
    if y >= 14:
        y -= l['cut']
    if not l['turned']:
        return ((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    return ((l['offX'] + (l['fh'] - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)


def press(page, tap, bid):
    if page.evaluate('!!sel.game.phone'):
        b = [b for b in page.evaluate('sel.game.colButtons()') if b['id'] == bid][0]
        l = page.evaluate('selLayout()')
        n, d = l['N'], l['dpr']
        x, y = b['x'] + b['w'] // 2, b['y'] + b['h'] // 2
        if l['turned']:
            tap((l['offX'] + (l['fh'] - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)
        else:
            tap((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    else:
        b = [b for b in page.evaluate('sel.game.buttons()') if b['id'] == bid][0]
        tap(*at(page, b['x'] + 4, b['y'] + 4))


with sync_playwright() as p:
    b = p.chromium.launch()
    ctx = b.new_context(**p.devices['Pixel 7']) if phone else b.new_context(viewport={'width': 1200, 'height': 900})
    page = ctx.new_page()
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(url)
    page.wait_for_timeout(200)
    step = lambda n: page.evaluate(f'selStep({n})')
    tap = (lambda x, y: page.touchscreen.tap(x, y)) if phone else (lambda x, y: page.mouse.click(x, y))
    slot = lambda i: page.evaluate(f'SelSim.slotMid({i})')
    step(2)
    page.screenshot(path=str(out / '0-card.png'))
    tap(*at(page, 200, 150)); step(2)
    page.screenshot(path=str(out / '1-layout.png'))
    tap(*at(page, slot(3), 230)); step(2)
    tap(*at(page, slot(5), 230)); step(2)
    page.screenshot(path=str(out / '2-placed.png'))
    press(page, tap, 'go'); step(60)
    page.screenshot(path=str(out / '3-season.png'))
    step(300)
    page.screenshot(path=str(out / '4-season-later.png'))
    for _ in range(30):
        step(20)
        if page.evaluate('sel.game.card && sel.game.card.kind') == 'season':
            break
    page.screenshot(path=str(out / '5-season-card.png'))
    tap(*at(page, 200, 150)); step(2)
    page.screenshot(path=str(out / '6-layout-2.png'))
    press(page, tap, 'pool'); step(1)
    tap(*at(page, slot(6), 230)); step(2)
    press(page, tap, 'go'); step(110)
    page.screenshot(path=str(out / '7-stalkers.png'))
    step(60)
    page.screenshot(path=str(out / '8-stalkers-later.png'))
    for _ in range(40):
        step(20)
        if page.evaluate('sel.game.card && sel.game.card.kind') == 'result':
            break
    page.screenshot(path=str(out / '9-result.png'))
    print(page.evaluate('sel.state()'), 'teach', page.evaluate('sel.game.teach'))
    # later scenarios, laid out by hand and run part way
    for sc, lay, steps, name in [(2, 'PWPPPPWP', 120, 'a-winter-jaws'), (1, 'PPPPPPWP', 0, 'b-jaws-layout'), (3, 'PWPPPPPP', 0, 'c-flood-forecast')]:
        page.evaluate(f'sel.game.teach = 6; sel.game.start({sc}, false); SelSim.applyLayout(sel.game.W, "{lay}"); selStep(1)')
        if steps:
            page.evaluate('sel.game.press("go")')
            step(steps)
        page.screenshot(path=str(out / f'{name}.png'))
    # winter and the flood, mid-season
    page.evaluate('sel.game.start(2, false); const W = sel.game.W; for (let s = 0; s < 2; s++) { SelSim.applyLayout(W, "PWPPPPWP"); SelSim.begin(W); while (W.phase === "run") SelSim.step(W); } SelSim.applyLayout(W, "PPPPPPPP"); selStep(1); sel.game.card = null; sel.game.press("go"); for (let i = 0; i < 300; i++) SelSim.step(W); SelSim.takeEvents(W); selStep(3)')
    page.screenshot(path=str(out / 'd-winter.png'))
    page.evaluate('sel.game.start(3, false); const W = sel.game.W; for (let s = 0; s < 2; s++) { SelSim.applyLayout(W, "PWPWPWPP"); SelSim.begin(W); while (W.phase === "run") SelSim.step(W); } selStep(1); sel.game.card = null; sel.game.press("go"); for (let i = 0; i < 300; i++) SelSim.step(W); SelSim.takeEvents(W); selStep(3)')
    page.screenshot(path=str(out / 'e-flood.png'))
    print('errors:', errors)
    b.close()
