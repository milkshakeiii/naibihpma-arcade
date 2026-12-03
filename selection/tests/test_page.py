"""Selection's page in headless Chromium: the guided first minute by mouse, the note bar by keys,
and a phone held upright (the frame turned a quarter) played by taps.
Run: python3 -I tests/test_page.py"""
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
URL = (here / 'web-js' / 'index.html').as_uri() + '#debug'


def at(page, x, y):
    """Where frame pixel (x, y) is on the page, through the scale and the turn."""
    l = page.evaluate('selLayout()')
    n, d = l['N'], l['dpr']
    if not l['turned']:
        return ((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    return ((l['offX'] + (300 - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)


def guided_minute(page, tap):
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(URL)
    page.wait_for_timeout(100)
    step = lambda n: page.evaluate(f'selStep({n})')
    g = lambda expr: page.evaluate(f'sel.game.{expr}')
    tap(*at(page, 200, 150)); step(2)                       # the scenario card
    assert g('card') is None, 'the card should close on a click'
    assert g('teach') == 1
    t0 = g('W.t')
    step(30)
    assert g('W.t') == t0, 'the world waits for the lamp to move'
    hx = page.evaluate('Math.round(sel.game.W.herd.reduce((a, c) => a + c.x, 0) / sel.game.W.herd.length / 16)')
    tap(*at(page, hx, 150)); step(5)                        # click above the herd
    assert g('teach') == 2 and g('W.t') > t0, 'the world runs once the lamp moves'
    assert abs(g('W.lamp.target') - hx) <= 1
    step(60)
    assert g('W.herd.some((c) => c.eating)') or g('W.births') > 0, 'the herd feeds under the lamp'
    step(260)                                               # the stalkers come on day 3
    assert g('W.stalkers.length') > 0
    assert g('teach') in (4, 5)
    btn = [b for b in g('buttons()') if b['id'] == 'beam'][0]
    beam = g('W.lamp.beam')
    tap(*at(page, btn['x'] + 4, btn['y'] + 4)); step(2)
    assert g('W.lamp.beam') != beam, 'the beam button switches the beam'
    up = [b for b in g('buttons()') if b['id'] == 'up'][0]
    lvl = g('W.level')
    tap(*at(page, up['x'] + 4, up['y'] + 4)); step(2)
    assert g('W.level') == lvl + 1, 'the water button raises the water'
    for _ in range(40):
        step(30)
        if g('card'):
            break
    assert g('card') and g('card.kind') == 'result', 'the scenario ends on a result card'
    assert errors == [], errors


def keys(page):
    page.goto(URL)
    page.wait_for_timeout(100)
    step = lambda n: page.evaluate(f'selStep({n})')
    g = lambda expr: page.evaluate(f'sel.game.{expr}')
    page.keyboard.press('Enter'); step(2)
    assert g('card') is None
    x0 = g('W.lamp.target')
    page.keyboard.press('ArrowLeft'); step(2)
    assert g('W.lamp.target') == x0 - 24 and g('teach') == 2, 'arrow keys move the lamp'
    page.keyboard.press('b'); step(1)
    assert g('W.lamp.beam') == 1
    page.keyboard.press('ArrowUp'); step(1)
    assert g('W.level') == 2
    page.keyboard.press('t'); step(1)
    assert g('fast')
    page.keyboard.press('f'); step(1)
    assert g('feedback.mode') == 'menu'
    page.keyboard.press('n'); step(1)
    page.keyboard.type('the herd went fast'); step(1)
    assert g('feedback.text') == 'the herd went fast'
    page.keyboard.press('Enter'); step(2)
    assert g('feedback.mode') == 'sent'
    page.keyboard.press('Escape'); step(1)
    assert g('feedback') is None
    page.keyboard.press('F2'); step(1)
    assert g('scanlines') is False


with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={'width': 1200, 'height': 900})
    guided_minute(page, lambda x, y: page.mouse.click(x, y))
    keys(b.new_page(viewport={'width': 1200, 'height': 900}))
    phone = b.new_context(**p.devices['iPhone 13']).new_page()
    phone.goto(URL)
    phone.wait_for_timeout(100)
    assert phone.evaluate('selLayout().turned'), 'an upright phone turns the frame'
    guided_minute(phone, lambda x, y: phone.touchscreen.tap(x, y))
    b.close()
print('ok: guided minute by mouse, keys and the note bar, an upright phone by taps')
