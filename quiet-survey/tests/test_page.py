"""Quiet Survey's page in headless Chromium: the guided first minute by mouse, the feedback bar
by keys, and a phone held upright (the frame turned a quarter) played by taps.
Run: python3 -I tests/test_page.py"""
from pathlib import Path
from playwright.sync_api import sync_playwright

here = Path(__file__).resolve().parent.parent
URL = (here / 'web-js' / 'index.html').as_uri() + '#debug'


def at(page, x, y):
    """Where frame pixel (x, y) is on the page, through the scale and the turn."""
    l = page.evaluate('qsLayout()')
    n, d = l['N'], l['dpr']
    if not l['turned']:
        return ((l['offX'] + x * n + n // 2) / d, (l['offY'] + y * n + n // 2) / d)
    # turned a quarter clockwise: frame (x, y) lands at screen (H*n - 1 - y*n, x*n)
    return ((l['offX'] + (300 - 1 - y) * n + n // 2) / d, (l['offY'] + x * n + n // 2) / d)


def guided_minute(page, tap):
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(URL)
    page.wait_for_timeout(100)
    step = lambda n: page.evaluate(f'qsStep({n})')
    g = lambda expr: page.evaluate(f'qs.game.{expr}')
    tap(*at(page, 200, 150)); step(2)                 # the shift card
    assert g('card') is None, 'the card should close on a click'
    assert g('teach') == 1
    t0 = page.evaluate('qs.game.W.t')
    step(30)
    assert page.evaluate('qs.game.W.t') == t0, 'the world waits for the first click'
    bx, by = g('W.job.beacon')
    tap(*at(page, bx, by)); step(200)                # plot to the beacon and arrive
    assert g('teach') == 2, f"should be waiting for a ping, teach={g('teach')}"
    ping = [b for b in g('buttons()') if b['id'] == 'ping'][0]
    tap(*at(page, ping['x'] + 4, ping['y'] + 4)); step(25)  # the ping button
    assert g('W.job.found'), 'the ping finds the wreck'
    step(30)
    assert page.evaluate("qs.game.W.hunters[0].mode") in ('investigate', 'search'), 'the ping was heard: a hunter comes'
    wx, wy = g('W.job.wreck')
    tap(*at(page, wx, wy)); step(80)
    assert g('W.job.crew'), 'picked up the crew'
    tap(*at(page, 30, 146)); step(250)
    assert g('W.done') == 1, f"crew home: {page.evaluate('qs.state()')}"
    assert not errors, errors
    return page


def test_desktop():
    with sync_playwright() as p:
        b = p.chromium.launch()
        page = b.new_page(viewport={'width': 1280, 'height': 960})
        guided_minute(page, page.mouse.click)
        l = page.evaluate('qsLayout()')
        assert l['N'] == 3 and not l['turned'], l
        # the feedback bar by keys: F, N, a note, Enter
        page.keyboard.press('f'); page.evaluate('qsStep(1)')
        assert page.evaluate('qs.game.feedback.mode') == 'menu'
        page.keyboard.press('n'); page.keyboard.type('quiet is good'); page.keyboard.press('Enter'); page.evaluate('qsStep(2)')
        assert page.evaluate('qs.game.feedback.mode') == 'sent'
        page.keyboard.press('Escape'); page.evaluate('qsStep(1)')
        assert page.evaluate('qs.game.feedback') is None
        # scanlines off and on with F2
        page.keyboard.press('F2'); page.evaluate('qsStep(1)')
        assert page.evaluate('qs.game.scanlines') is False
        b.close()


def test_phone_upright():
    with sync_playwright() as p:
        b = p.chromium.launch()
        ctx = b.new_context(**p.devices['iPhone 13'])
        page = ctx.new_page()
        guided_minute(page, lambda x, y: page.touchscreen.tap(x, y))
        l = page.evaluate('qsLayout()')
        assert l['turned'], l
        b.close()


if __name__ == '__main__':
    test_desktop()
    test_phone_upright()
    print('page tests pass')
