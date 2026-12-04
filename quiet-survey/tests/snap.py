"""Screenshots of the guided first minute at real pixels, for looking at.
Run: python3 -I tests/snap.py <out-dir>"""
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
out = Path(sys.argv[1] if len(sys.argv) > 1 else here / 'snaps')
out.mkdir(parents=True, exist_ok=True)
url = (here / 'web-js' / 'index.html').as_uri() + '#debug'

def frame_px(page, x, y):
    l = page.evaluate('qsLayout()')
    return ((l['offX'] + x * l['N'] + l['N'] // 2) / l['dpr'], (l['offY'] + y * l['N'] + l['N'] // 2) / l['dpr'])

with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={'width': 1200, 'height': 900})
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(url)
    page.wait_for_timeout(200)
    page.evaluate('qsStep(2)')
    page.screenshot(path=str(out / '0-card.png'))
    page.mouse.click(*frame_px(page, 200, 150)); page.evaluate('qsStep(2)')
    page.screenshot(path=str(out / '1-start.png'))
    page.mouse.click(*frame_px(page, 118, 62)); page.evaluate('qsStep(20)')
    page.screenshot(path=str(out / '2-burn.png'))
    page.evaluate('qsStep(150)')
    page.screenshot(path=str(out / '3-arrived.png'))
    page.keyboard.press('s'); page.evaluate('qsStep(8)')
    page.screenshot(path=str(out / '4-ping.png'))
    page.evaluate('qsStep(20)')
    page.screenshot(path=str(out / '5-after-ping.png'))
    st = page.evaluate('qs.game.W.job.wreck')
    page.mouse.click(*frame_px(page, st[0], st[1])); page.evaluate('qsStep(60)')
    page.screenshot(path=str(out / '6-crew.png'))
    page.mouse.click(*frame_px(page, 30, 146)); page.evaluate('qsStep(60)')
    page.screenshot(path=str(out / '7-home.png'))
    page.evaluate('qsStep(200)')
    page.screenshot(path=str(out / '8-later.png'))
    print(page.evaluate('qs.state()'), 'teach', page.evaluate('qs.game.teach'))
    print('errors:', errors)
    b.close()

# a later shift, a minute in, played by nobody: what the field looks like with several hunters
with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={'width': 1200, 'height': 900})
    page.goto(url)
    page.wait_for_timeout(200)
    page.evaluate('qs.game.teach = 6; qs.game.start(3, false); qsStep(1)')
    page.mouse.click(*frame_px(page, 200, 200)); page.evaluate('qsStep(120)')
    page.keyboard.press('s'); page.evaluate('qsStep(6)')
    page.screenshot(path=str(out / '9-crossfire.png'))
    page.evaluate('qsStep(600)')
    page.screenshot(path=str(out / '10-result.png'))
    b.close()
