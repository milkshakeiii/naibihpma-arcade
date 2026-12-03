"""Screenshots of Selection at real pixels, for looking at: the guided first minute, then a later
scenario a few days in.
Run: python3 -I tests/snap.py <out-dir> [--phone]"""
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
args = [a for a in sys.argv[1:] if not a.startswith('--')]
out = Path(args[0] if args else here / 'snaps')
out.mkdir(parents=True, exist_ok=True)
url = (here / 'web-js' / 'index.html').as_uri() + '#debug'


def at(page, x, y):
    l = page.evaluate('selLayout()')
    n, d = l['N'], l['dpr']
    if not l['turned']:
        return ((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    return ((l['offX'] + (300 - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)


with sync_playwright() as p:
    b = p.chromium.launch()
    if '--phone' in sys.argv:
        ctx = b.new_context(**p.devices['iPhone 13'])
    else:
        ctx = b.new_context(viewport={'width': 1200, 'height': 900})
    page = ctx.new_page()
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(url)
    page.wait_for_timeout(200)
    step = lambda n: page.evaluate(f'selStep({n})')
    tap = (lambda x, y: page.touchscreen.tap(x, y)) if '--phone' in sys.argv else (lambda x, y: page.mouse.click(x, y))
    step(2)
    page.screenshot(path=str(out / '0-card.png'))
    tap(*at(page, 200, 150)); step(2)
    page.screenshot(path=str(out / '1-start.png'))
    hx = page.evaluate('Math.round(sel.game.W.herd.reduce((a, g) => a + g.x, 0) / sel.game.W.herd.length / 16)')
    tap(*at(page, hx, 150)); step(40)
    page.screenshot(path=str(out / '2-lamp.png'))
    step(120)
    page.screenshot(path=str(out / '3-grazing.png'))
    step(90)
    page.screenshot(path=str(out / '4-stalkers.png'))
    step(60)
    page.screenshot(path=str(out / '5-hunt.png'))
    step(300)
    page.screenshot(path=str(out / '6-result.png'))
    print(page.evaluate('sel.state()'), 'teach', page.evaluate('sel.game.teach'))
    # a later scenario, played by a crude hand: lamp on the herd, narrow, a few days in
    page.evaluate('sel.game.teach = 5; sel.game.start(4, false); selStep(1)')
    page.evaluate('sel.game.press("beam")')
    for _ in range(14):
        hx = page.evaluate('Math.round(sel.game.W.herd.reduce((a, g) => a + g.x, 0) / Math.max(1, sel.game.W.herd.length) / 16)')
        page.evaluate(f'sel.game.lampTo({hx}, false)')
        step(30)
    page.screenshot(path=str(out / '7-big-jaws.png'))
    page.evaluate('sel.game.start(2, false); selStep(1)')
    page.evaluate('for (let i = 0; i < 7 * 120; i++) SelSim.step(sel.game.W); SelSim.takeEvents(sel.game.W); selStep(3)')
    page.screenshot(path=str(out / '8-winter.png'))
    page.evaluate('sel.game.start(3, false); selStep(1)')
    page.evaluate('for (let i = 0; i < Math.round(6.6 * 120); i++) SelSim.step(sel.game.W); SelSim.takeEvents(sel.game.W); selStep(3)')
    page.screenshot(path=str(out / '9-flood.png'))
    print('errors:', errors)
    b.close()
