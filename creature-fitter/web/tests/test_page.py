# Drive the built page (../index.html) in headless Chromium as phones (upright and sideways) and
# a desktop: through the title, team pick, scouting and map choice, a battle (inspecting a
# creature), the results, and a note. Screenshots go to shots/. Needs Python Playwright.
#   python3 -I ../build.py && python3 -I test_page.py
import asyncio, os
from pathlib import Path
from playwright.async_api import async_playwright

HERE = Path(__file__).resolve().parent
URL = (HERE.parent / 'index.html').as_uri() + '#debug'
SHOTS = HERE / 'shots'
SHOTS.mkdir(exist_ok=True)
LAUNCH = {'executable_path': os.environ['CHROME']} if os.environ.get('CHROME') else {}

async def client_xy(page, lx, ly):
    L = await page.evaluate('cfLayout()')
    N, dpr, ox, oy, FB_H = L['N'], L['dpr'], L['offX'], L['offY'], L['FB_H']
    sx, sy = lx * N + N // 2, ly * N + N // 2
    dx, dy = (FB_H * N - 1 - sy, sx) if L['turned'] else (sx, sy)
    return (ox + dx) / dpr, (oy + dy) / dpr

async def tap(page, touch, lx, ly):
    x, y = await client_xy(page, lx, ly)
    if touch: await page.touchscreen.tap(x, y)
    else: await page.mouse.click(x, y)
    await page.wait_for_timeout(150)
    await page.evaluate('cfStep(1)')

async def press(page, touch, bid):
    b = await page.evaluate(f'(() => {{ const b = cf.game.buttons.find((b) => b.id === "{bid}"); return b && [b.x + (b.w >> 1), b.y + (b.h >> 1)]; }})()')
    assert b, f'no button {bid} on {await page.evaluate("cf.game.screen")}'
    await tap(page, touch, *b)

async def run(p, name, ctxargs, touch, errors):
    b = await p.chromium.launch(args=['--no-sandbox'], **LAUNCH)
    ctx = await b.new_context(**ctxargs)
    page = await ctx.new_page()
    page.on('console', lambda m: errors.append(f'{name} console {m.type}: {m.text}') if m.type == 'error' else None)
    page.on('pageerror', lambda e: errors.append(f'{name} pageerror: {e}'))
    await page.goto(URL)
    await page.wait_for_timeout(800)
    L = await page.evaluate('cfLayout()')
    print(name, 'frame', L['FB_W'], 'x', L['FB_H'], 'N', L['N'], 'turned', L['turned'], 'black', L['offX'], L['offY'])
    await page.screenshot(path=f'{SHOTS}/{name}-1-title.png')
    await press(page, touch, 'play')
    assert await page.evaluate('cf.game.screen') == 'pick'
    await page.screenshot(path=f'{SHOTS}/{name}-2-pick.png')
    await press(page, touch, 'team1')
    assert await page.evaluate('cf.game.screen') == 'scout'
    await press(page, touch, 'shape8')
    await press(page, touch, 'sizeL')
    await page.screenshot(path=f'{SHOTS}/{name}-3-scout.png')
    await press(page, touch, 'fight')
    assert await page.evaluate('cf.game.screen') == 'battle'
    await page.evaluate('cf.game.battle.seed')
    await page.evaluate('cfStep(330)')
    # tap the first living creature on the blue side
    pos = await page.evaluate('''(() => { const g = cf.game, v = g.view; const c = g.battle.creatures.find((c) => c.alive && c.team === 0);
      const p = v.pos.get(c.id); return [v.x0 + p[0] + c.s * 6, v.y0 + p[1] + c.s * 6]; })()''')
    await tap(page, touch, *pos)
    sel = await page.evaluate('cf.game.sel && cf.game.sel.label')
    print(name, 'inspecting', sel)
    assert sel, 'tap did not select a creature'
    await page.screenshot(path=f'{SHOTS}/{name}-4-battle.png')
    await tap(page, touch, *pos)
    await press(page, touch, 'spd4')
    await page.evaluate('cfStep(60)')
    await page.screenshot(path=f'{SHOTS}/{name}-5-fast.png')
    await press(page, touch, 'end')
    await page.evaluate('cfStep(2)')
    assert await page.evaluate('cf.game.screen') == 'results'
    out = await page.evaluate('cf.game.battle.outcome')
    print(name, 'outcome', out)
    await page.screenshot(path=f'{SHOTS}/{name}-6-results.png')
    # a note
    await press(page, touch, 'note')
    assert await page.evaluate('cf.typing()')
    if touch:
        await page.keyboard.type('Frogs feel strong')
    else:
        await page.keyboard.type('Frogs feel strong')
    await page.evaluate('cfStep(1)')
    await page.screenshot(path=f'{SHOTS}/{name}-7-note.png')
    await press(page, touch, 'noteSave')
    await page.evaluate('cfStep(1)')
    kept = await page.evaluate("localStorage.getItem('creature-fitter-feedback')")
    print(name, 'note kept on device (no store in a file page):', bool(kept and 'Frogs feel strong' in kept))
    assert kept and 'Frogs feel strong' in kept
    # build a team: copy an example, move a creature up the thermometer, refit it, add a new fit
    await page.evaluate("cf.game.screen = 'title'; cfStep(1)")
    await press(page, touch, 'build')
    await page.screenshot(path=f'{SHOTS}/{name}-8-teams.png')
    await press(page, touch, 'ex1')
    await press(page, touch, 'row2')
    await press(page, touch, 'heat+50')
    await page.screenshot(path=f'{SHOTS}/{name}-9-team.png')
    await press(page, touch, 'editFit')
    await page.screenshot(path=f'{SHOTS}/{name}-10-fit.png')
    await press(page, touch, 'tabinternal')
    await press(page, touch, 'itemspirit')
    await page.screenshot(path=f'{SHOTS}/{name}-11-item.png')
    await press(page, touch, 'pickX')
    await press(page, touch, 'slotheld:0')
    await page.screenshot(path=f'{SHOTS}/{name}-12-slot.png')
    await press(page, touch, 'slotRemove')
    await press(page, touch, 'fitDone')
    await press(page, touch, 'add')
    await page.screenshot(path=f'{SHOTS}/{name}-13-library.png')
    await press(page, touch, 'newFit')
    await page.screenshot(path=f'{SHOTS}/{name}-14-species.png')
    await press(page, touch, 'sp6')
    await press(page, touch, 'tabworn')
    await press(page, touch, 'itemarmor')
    await press(page, touch, 'pickFit')
    await press(page, touch, 'tabinternal')
    await press(page, touch, 'itemheart')
    await press(page, touch, 'pszL')
    await press(page, touch, 'pickFit')
    await page.screenshot(path=f'{SHOTS}/{name}-15-newfit.png')
    await press(page, touch, 'fitDone')
    n = await page.evaluate('cf.game.edit.creatures.length')
    team = await page.evaluate('cf.game.edit.name')
    print(name, 'team', team, 'has', n, 'creatures; errors', await page.evaluate('CF_ENGINE.teamErrors(cf.game.edit)'))
    await press(page, touch, 'back')
    await page.evaluate('cfStep(2)')
    # the team is kept: it's there after a reload
    await page.reload()
    await page.wait_for_timeout(800)
    mine = await page.evaluate('cf.game.lib.teams.map((t) => t.name + ":" + t.creatures.length)')
    print(name, 'after reload, my teams:', mine)
    assert any(m.startswith(team + ':') for m in mine)
    await b.close()

async def main():
    errors = []
    async with async_playwright() as p:
        await run(p, 'iphone-upright', dict(viewport={'width': 393, 'height': 852}, device_scale_factor=3, is_mobile=True, has_touch=True), True, errors)
        await run(p, 'iphone-sideways', dict(viewport={'width': 852, 'height': 393}, device_scale_factor=3, is_mobile=True, has_touch=True), True, errors)
        await run(p, 'small-android', dict(viewport={'width': 360, 'height': 780}, device_scale_factor=3, is_mobile=True, has_touch=True), True, errors)
        await run(p, 'desktop', dict(viewport={'width': 1440, 'height': 900}, device_scale_factor=1), False, errors)
    for e in errors: print('ERROR', e)
    assert not errors

asyncio.run(main())
