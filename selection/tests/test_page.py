"""Selection's page in headless Chromium: the guided first scenario by mouse, the same by keys with
the note bar, and a phone held upright (the frame turned a quarter) played by taps.
Run: python3 -I tests/test_page.py"""
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
URL = (here / 'web-js' / 'index.html').as_uri() + '#debug'


def at(page, x, y, frame=False):
    """Where world pixel (x, y) (the 400x300 picture the game draws) is on the page, through the
    phone's cropped frame, the scale and the turn. frame=True: (x, y) is already a frame pixel."""
    l = page.evaluate('selLayout()')
    n, d = l['N'], l['dpr']
    if not frame and y >= 14:
        y -= l['cut']
    if not l['turned']:
        return ((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    return ((l['offX'] + (l['fh'] - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)


def press(page, tap, bid):
    """Tap a control: on a phone the column button, else the bottom-bar button."""
    if page.evaluate('!!sel.game.phone'):
        b = [b for b in page.evaluate('sel.game.colButtons()') if b['id'] == bid][0]
        tap(*at(page, b['x'] + b['w'] // 2, b['y'] + b['h'] // 2, frame=True))
    else:
        b = [b for b in page.evaluate('sel.game.buttons()') if b['id'] == bid][0]
        tap(*at(page, b['x'] + 4, b['y'] + 4))


def until_card(page, kind, frames=1200):
    for _ in range(frames // 20):
        page.evaluate('selStep(20)')
        if page.evaluate('sel.game.card && sel.game.card.kind') == kind:
            return
    raise AssertionError(f'no {kind} card')


def guided(page, tap):
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(URL)
    page.wait_for_timeout(100)
    step = lambda n: page.evaluate(f'selStep({n})')
    g = lambda expr: page.evaluate(f'sel.game.{expr}')
    slot = lambda i: page.evaluate(f'SelSim.slotMid({i})')
    tap(*at(page, 200, 150)); step(2)                       # the scenario card
    assert g('card') is None, 'the card should close on a click'
    assert g('teach') == 1 and g('W.phase') == 'layout'
    t0 = g('W.t')
    step(30)
    assert g('W.t') == t0, 'nothing runs while the floor is laid out'
    tap(*at(page, slot(3), 236)); step(2)                   # a plot where the arrow points
    assert g('W.layout[3]') == 1, 'a click on a slot puts the tool there'
    assert g('teach') == 2
    press(page, tap, 'go'); step(5)
    assert g('W.phase') == 'run' and g('W.t') > t0, 'GO starts the season'
    step(120)
    assert g('W.herd.some((c) => c.eating)') or g('W.births') > 0, 'the herd feeds on the plots'
    until_card(page, 'season')
    step(8)                                                 # a card ignores clicks for its first frames
    tap(*at(page, 200, 150)); step(8)
    assert g('card') is None and g('teach') == 4, 'the second season teaches the pool'
    press(page, tap, 'pool'); step(1)
    tap(*at(page, slot(6), 236)); step(2)
    assert g('W.layout[6]') == 3, 'the pool tool digs a pool'
    # past the budget: a fourth change is refused
    tap(*at(page, slot(1), 236)); step(1)
    tap(*at(page, slot(2), 236)); step(1)
    before = g('W.layout.join("")')
    tap(*at(page, slot(4), 236)); step(1)
    assert g('W.layout.join("")') == before, 'three changes a season, no more'
    press(page, tap, 'reset'); step(1)
    assert g('W.layout[6]') == 0 and g('W.layout[1]') == 0, 'reset puts the season back as it started'
    tap(*at(page, slot(6), 236)); step(1)
    press(page, tap, 'go'); step(100)
    assert g('W.stalkers.length') > 0, 'the stalkers come in'
    until_card(page, 'result')
    assert errors == [], errors


def keys(page):
    page.goto(URL)
    page.wait_for_timeout(100)
    step = lambda n: page.evaluate(f'selStep({n})')
    g = lambda expr: page.evaluate(f'sel.game.{expr}')
    page.keyboard.press('Enter'); step(8)
    assert g('card') is None
    page.keyboard.press('ArrowRight'); step(1)
    page.keyboard.press('ArrowRight'); step(1)
    assert g('cursor') == 1
    page.keyboard.press('2'); step(1)
    assert g('W.layout[1]') == 3, 'an arrow picks a slot, a number fills it'
    page.keyboard.press('3'); step(1)
    assert g('W.layout[1]') == 4, '3 plants pods'
    page.keyboard.press('1'); step(1)
    assert g('W.layout[1]') == 1
    page.keyboard.press('Backspace'); step(1)
    assert g('W.layout[1]') == 0, 'backspace resets the season'
    page.keyboard.press('f'); step(1)
    assert g('feedback.mode') == 'menu'
    page.keyboard.press('n'); step(1)
    page.keyboard.type('the herd went fast'); step(1)
    assert g('feedback.text') == 'the herd went fast'
    page.keyboard.press('Enter'); step(2)
    assert g('feedback.mode') == 'sent'
    page.keyboard.press('Escape'); step(1)
    assert g('feedback') is None
    page.keyboard.press('Enter'); step(2)
    assert g('W.phase') == 'run', 'Enter starts the season'
    page.keyboard.press('t'); step(1)
    assert g('fast')
    page.keyboard.press(' '); step(1)
    assert g('paused')
    page.keyboard.press('F2'); step(1)
    assert g('scanlines') is False


with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={'width': 1200, 'height': 900})
    guided(page, lambda x, y: page.mouse.click(x, y))
    keys(b.new_page(viewport={'width': 1200, 'height': 900}))
    phone = b.new_context(**p.devices['iPhone 13']).new_page()
    phone.goto(URL)
    phone.wait_for_timeout(100)
    l = phone.evaluate('selLayout()')
    assert l['turned'], 'an upright phone turns the frame'
    assert l['fw'] >= 480 and l['fh'] <= l['fw'] and l['N'] >= 3, f'the frame takes the phone\'s shape: {l}'
    guided(phone, lambda x, y: phone.touchscreen.tap(x, y))
    lines = phone.evaluate('sel.game.scanlines')
    press(phone, lambda x, y: phone.touchscreen.tap(x, y), 'lines'); phone.evaluate('selStep(1)')
    assert phone.evaluate('sel.game.scanlines') != lines, 'a phone has a button for the scanlines'
    b.close()
print('ok: guided scenario by mouse, keys and the note bar, an upright phone by taps')
