# Drive the built page (../index.html) in headless Chromium as phones of several shapes, upright
# and sideways, and as a desktop: taps move and turn the mortar, the arrows, pause, and a note
# typed on the phone keyboard; then a phone rotated mid-game keeps its game. Screenshots go to
# shots/. Needs Python Playwright; set CHROME to use a particular Chrome.
#   python3 -I ../build.py && python3 -I test_page.py
import asyncio, json, os, sys
from pathlib import Path
from playwright.async_api import async_playwright

HERE = Path(__file__).resolve().parent
URL = (HERE.parent / 'index.html').as_uri() + '#debug'
SHOTS = HERE / 'shots'
SHOTS.mkdir(exist_ok=True)
LAUNCH = {'executable_path': os.environ['CHROME']} if os.environ.get('CHROME') else {}

async def frame(page):
    return await page.evaluate('ws.size()')

async def client_xy(page, lx, ly):
    L = await page.evaluate('wsLayout()')
    FB_W, FB_H = await frame(page)
    N, dpr, ox, oy = L['N'], L['dpr'], L['offX'], L['offY']
    sx, sy = lx * N + N // 2, ly * N + N // 2
    if L['turned']:
        dx, dy = FB_H * N - 1 - sy, sx
    else:
        dx, dy = sx, sy
    return (ox + dx) / dpr, (oy + dy) / dpr

async def state(page):
    return await page.evaluate('''() => { const g = ws.game; const t = g.world.towers[0];
      return {x: t.x, y: t.y, face: t.face, fb: g.feedback.k, text: g.feedback.s || '', touch: g.touch,
              paused: g.paused, wt: g.world.t, moved: g.moved, turned: g.turned}; }''')

async def phone(p, name, w, h, errors):
    b = await p.chromium.launch(args=['--no-sandbox'], **LAUNCH)
    ctx = await b.new_context(viewport={'width': w, 'height': h}, device_scale_factor=3, is_mobile=True, has_touch=True)
    page = await ctx.new_page()
    page.on('console', lambda m: errors.append(f'{name} console {m.type}: {m.text}') if m.type == 'error' else None)
    page.on('pageerror', lambda e: errors.append(f'{name} pageerror: {e}'))
    await page.goto(URL)
    await page.wait_for_timeout(1500)
    L = await page.evaluate('wsLayout()')
    s0 = await state(page)
    print(name, 'layout', L, 'touch', s0['touch'], 'world tick', s0['wt'])
    await page.screenshot(path=f'{SHOTS}/{name}-0-start.png')
    tap = lambda lx, ly: client_xy(page, lx, ly)
    FB_W, FB_H = await frame(page)
    print(name, 'frame', FB_W, 'x', FB_H, 'black (css px): x', round(2 * L['offX'] / 3, 1), 'y', round(2 * L['offY'] / 3, 1))
    GX, GY = int(FB_W * 0.7), int(FB_H * 0.45)
    # tap the ground: the tower moves there
    await page.evaluate('ws.pause(); ws.game.paused = false')
    x, y = await tap(GX, GY); await page.touchscreen.tap(x, y); await page.wait_for_timeout(200)
    s = await state(page); print(name, 'after ground tap', s['x'], s['y'], 'face', s['face'])
    assert (s['x'], s['y']) == (GX, GY), s
    # tap the tower: it turns clockwise
    f0 = s['face']
    x, y = await tap(GX, GY - 4); await page.touchscreen.tap(x, y); await page.wait_for_timeout(200)
    s = await state(page); assert s['face'] == (f0 + 2) % 8, s
    # the turn arrows
    x, y = await tap(FB_W - 78 + 18, FB_H - 40 + 18); await page.touchscreen.tap(x, y); await page.wait_for_timeout(200)
    s = await state(page); assert s['face'] == f0, ('turnL', s)
    x, y = await tap(FB_W - 40 + 18, FB_H - 40 + 18); await page.touchscreen.tap(x, y); await page.touchscreen.tap(x, y); await page.wait_for_timeout(200)
    s = await state(page); assert s['face'] == (f0 + 4) % 8, ('turnR', s)
    await page.wait_for_timeout(2600)
    await page.screenshot(path=f'{SHOTS}/{name}-1-aimed.png')
    # pause and go
    x, y = await tap(FB_W - 54 + 12, 4 + 12); await page.touchscreen.tap(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert s['paused'], s
    await page.screenshot(path=f'{SHOTS}/{name}-2-paused.png')
    await page.touchscreen.tap(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert not s['paused'], s
    # a note: open the bar, tap NOTE, type, return
    x, y = await tap(FB_W - 28 + 12, 4 + 12); await page.touchscreen.tap(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert s['fb'] == 'open', s
    await page.screenshot(path=f'{SHOTS}/{name}-3-bar.png')
    x, y = await tap(FB_W // 2 - 170 + 8 + 3 * 66 + 30, 34 + 28 + 10); await page.touchscreen.tap(x, y); await page.wait_for_timeout(200)
    s = await state(page); assert s['fb'] == 'typing', s
    focused = await page.evaluate('document.activeElement && document.activeElement.id')
    print(name, 'note box focused:', focused)
    await page.keyboard.type('Disc feels "slow" \\ ok')
    await page.wait_for_timeout(200)
    s = await state(page); print(name, 'typed:', s['text'])
    await page.screenshot(path=f'{SHOTS}/{name}-4-typing.png')
    await page.keyboard.press('Enter'); await page.wait_for_timeout(300)
    s = await state(page); print(name, 'after return:', s['fb'])
    await page.screenshot(path=f'{SHOTS}/{name}-5-saved.png')
    kept = await page.evaluate("localStorage.getItem('worldspan-feedback')")
    print(name, 'kept locally:', kept and json.loads(kept)[-1])
    # tap outside the bar while typing goes back to the bar
    x, y = await tap(FB_W - 28 + 12, 4 + 12); await page.touchscreen.tap(x, y)
    x, y = await tap(FB_W // 2 - 170 + 8 + 3 * 66 + 30, 34 + 28 + 10); await page.touchscreen.tap(x, y)
    x, y = await tap(FB_W // 3, FB_H - 50); await page.touchscreen.tap(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert s['fb'] == 'open', s
    x, y = await tap(FB_W // 2 - 170 + 8 + 4 * 66 + 30, 34 + 28 + 10); await page.touchscreen.tap(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert s['fb'] == 'closed', s
    await b.close()

async def desktop(p, errors):
    b = await p.chromium.launch(args=['--no-sandbox'], **LAUNCH)
    ctx = await b.new_context(viewport={'width': 1920, 'height': 1080}, device_scale_factor=1)
    page = await ctx.new_page()
    page.on('pageerror', lambda e: errors.append(f'desktop pageerror: {e}'))
    page.on('console', lambda m: errors.append(f'desktop console: {m.text}') if m.type == 'error' else None)
    await page.goto(URL); await page.wait_for_timeout(1200)
    L = await page.evaluate('wsLayout()'); s = await state(page)
    print('desktop layout', L, 'touch', s['touch'])
    FB_W, FB_H = await frame(page); print('desktop frame', FB_W, FB_H)
    X, Y = int(FB_W * 0.6), int(FB_H * 0.6)
    x, y = await client_xy(page, X, Y); await page.mouse.click(x, y); await page.wait_for_timeout(150)
    s = await state(page); assert (s['x'], s['y']) == (X, Y), s
    await page.mouse.move(*(await client_xy(page, X, Y - 4))); await page.keyboard.press('q'); await page.wait_for_timeout(150)
    await page.mouse.wheel(0, 100); await page.wait_for_timeout(150)
    s = await state(page); print('desktop face after q + wheel', s['face'])
    await page.wait_for_timeout(1500)
    await page.screenshot(path=f'{SHOTS}/desktop.png')
    await b.close()

async def rotate(p, errors):
    b = await p.chromium.launch(args=['--no-sandbox'], **LAUNCH)
    ctx = await b.new_context(viewport={'width': 390, 'height': 710}, device_scale_factor=3, is_mobile=True, has_touch=True)
    page = await ctx.new_page()
    page.on('pageerror', lambda e: errors.append(f'rotate pageerror: {e}'))
    await page.goto(URL); await page.wait_for_timeout(1500)
    look = '({size: ws.size(), t: ws.game.world.t, tower: [ws.game.world.towers[0].x, ws.game.world.towers[0].y]})'
    before = await page.evaluate(look)
    await page.set_viewport_size({'width': 844, 'height': 340}); await page.wait_for_timeout(800)
    after = await page.evaluate(look)
    assert after['tower'] == before['tower'] and after['t'] > before['t'] and after['size'] != before['size'], (before, after)
    print('rotate: frame', before['size'], '->', after['size'], 'tower kept at', after['tower'])
    await b.close()

async def main():
    errors = []
    async with async_playwright() as p:
        await phone(p, 'upright', 390, 844, errors)
        await phone(p, 'sideways', 844, 390, errors)
        await phone(p, 'small-sideways', 667, 300, errors)
        await phone(p, 'se-upright', 375, 560, errors)
        await phone(p, 'in-app-sideways', 844, 340, errors)
        await phone(p, 'in-app-upright', 390, 710, errors)
        await desktop(p, errors)
        await rotate(p, errors)
    print('ERRORS:', errors or 'none')
    sys.exit(1 if errors else 0)
asyncio.run(main())
