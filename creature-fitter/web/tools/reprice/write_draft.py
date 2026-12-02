"""Write the repriced points into data.js (a PRICES table) and design/points-draft-2.md.
Run after price.py and meta.js: python3 -I write_draft.py FINAL_PRICES.json CHECKS.md"""
import json, re, sys
from pathlib import Path

here = Path(__file__).resolve().parent
web = here.parent.parent
rep = json.loads((here / 'report.json').read_text())
start, hist = rep['start'], rep['history']
end = json.loads((here / sys.argv[1]).read_text())
last = hist[-1]

# data.js: one PRICES table applied over the item definitions
data = (web / 'data.js').read_text()
table = {'species': end['species'], 'items': end['items'], 'maxDiscount': end['maxDiscount']}
block = ("  // Point costs: simulation price draft 2 (Claude, from self-play, for Henry's review; see\n"
         "  // design/points-draft-2.md). The points in the item definitions above are draft 1.\n"
         "  const PRICES = " + json.dumps(table, separators=(',', ':')) + ";\n"
         "  for (const id in PRICES.items) for (const sz in PRICES.items[id]) byId[id].sizes[sz].points = PRICES.items[id][sz];\n"
         "  for (const id in PRICES.species) species[id].points = PRICES.species[id];\n")
data = re.sub(r"  // Point costs: simulation price draft 2.*?species\[id\]\.points = PRICES\.species\[id\];\n", '', data, flags=re.S)
anchor = "  for (const it of items) byId[it.id] = it;\n"
assert data.count(anchor) == 1
data = data.replace(anchor, anchor + block)
data = re.sub(r"budget: 850, maxDiscount: [0-9.]+,", "budget: 850, maxDiscount: PRICES.maxDiscount,", data)
(web / 'data.js').write_text(data)

# the document
names = {}
src = (web / 'data.js').read_text()
for m in re.finditer(r"item\('([a-z_]+)', \"?'?([^'\"]+)['\"]", src): names[m.group(1)] = m.group(2)
for m in re.finditer(r"(?:weapon|spell)\('([a-z_]+)', '([^']+)'", src): names[m.group(1)] = m.group(2)
for m in re.finditer(r"\['([a-z_]+)', '([A-Z][^']+)', '[a-z]+'\]", src): names.setdefault(m.group(1), m.group(2))
SZ = ['S', 'M', 'L', '-']
W = last['weights_in_points']; SE = last['weights_se_in_points']
lab = {'hp': '100 max HP', 'regen': '1 HP regen a second', 'dodge': '100 footprint-adjusted dodge, per 100 HP it protects',
       'drP': '10 physical DR, per 100 HP', 'drE': '10 elemental DR, per 100 HP', 'melee': '10 melee damage a second',
       'ranged': '10 ranged weapon damage a second', 'spell': '10 sustained spell damage a second (bolts, chain)',
       'splash': '10 area spell damage a second', 'burst': '100 spell damage in the first ten seconds',
       'control': 'a hold or mana flood', 'power': 'damage x health (10 dps x 100 HP), the Lanchester term',
       'speed': '1 tile a second of speed', 'aura': 'an aura (per 1% regen)', 'mana': '100 max mana',
       'heat': '10 heat a second', 'heatwait': '10 heat a second x 100 waiting points', 'wait': '100 points paid for waiting creatures'}
L = ['# Creature Fitter: points draft 2 (from self-play)', '',
     "Henry's all-frog team won every playtest battle. Henry: \"Do the repricing\" (2026-12-01). "
     "This is Claude's draft for Henry's review, and the playtest page uses it now. "
     "The first draft, priced by hand, is [`points-draft.md`](points-draft.md).", '',
     '## How it was priced', '',
     'The tools are in [`../web/tools/reprice/`](../web/tools/reprice/). There were two passes.', '',
     f"**1. What things add (`reprice2.py`, `price.py`).** {last['battles']} battles between random legal teams under the draft 1 prices, on random maps.", '',
     '- A regression weighs what the starting creatures fielded:',
     '  - health and regen;',
     '  - dodge and damage reduction, scaled by the health they protect;',
     '  - damage per second by kind, and early spell burst;',
     '  - damage times health, speed, mana and auras;',
     "  - each species, the points paid for waiting creatures, and the team's heat.",
     "- Each item-size's price is what it adds to random fits with room for it, taken where it helps most (the upper quartile).",
     '- The scale keeps the overall price level, and S ≤ M ≤ L.',
     f"- The weights called {round(last['fit_accuracy'] * 100)}% of battles right from team contents alone.", '',
     '**2. Countering the meta (`meta.js`).** Random teams almost never stack one strong kit, so pass 1 could not see your frogs. Each of 8 iterations:',
     '- plays the strongest single-fit teams (one fit, as many as the budget buys, all at heat 0) against each other. These are the example fits, the bolt kits, and the best of 120 random fits.',
     '- raises the prices of the items in any build that wins over 65%, and lowers them a little in builds under 25%;',
     '- rescales so the budget keeps its meaning.', '',
     'Species prices are unchanged: the model can\'t value a hull\'s slots, mind and body. Learning, Training and Discipline keep their prices because they only make room.', '',
     '## What things are worth (pass 1, in points)', '', '| Thing | Points | ± |', '|---|---|---|']
for k in ['hp', 'regen', 'dodge', 'drP', 'drE', 'melee', 'ranged', 'spell', 'splash', 'burst', 'power', 'control', 'speed', 'mana', 'aura', 'heat', 'heatwait', 'wait']:
    if k in W: L.append(f"| {lab[k]} | {W[k]} | {SE.get(k, '')} |")
L += ['', 'The weights overlap: sustained spell damage, burst and damage × health move together. So read a single weight with care; the item prices are what they add up to.', '',
      'Pass 2 then moved the items in the strongest builds further.', '',
      '## The thermometer', '',
      f"Points paid for waiting creatures bought about {last['waiting_value_per_point']} of their price in value, so waiting was overpriced. "
      f"The maximum discount moved from {start['maxDiscount']} to {end['maxDiscount']} (at heat 1000).", '',
      'This mostly reflects random teams, whose heat makers are random too. A team built around heat (the Kiln, the Furnace) gets far more from its waiting creatures. The flat price can\'t tell those apart.', '',
      '## Species', '', '| Species | Draft 1 | Draft 2 |', '|---|---|---|']
for k in start['species']:
    L.append(f"| {k.capitalize()} | {start['species'][k]} | {end['species'][k]} |")
L += ['', '## Items', '', 'Points per size, draft 1 → draft 2. Items at 1 or 2 points added almost nothing in the simulations.', '', '| Item | S | M | L | One size |', '|---|---|---|---|---|']
for iid in start['items']:
    cells = []
    for sz in SZ:
        if sz in start['items'][iid]:
            a, b = start['items'][iid][sz], end['items'][iid][sz]
            cells.append(f"{a} → **{b}**" if a != b else f"{a}")
        else: cells.append('')
    L.append(f"| {names.get(iid, iid)} | " + ' | '.join(cells) + ' |')
if len(sys.argv) > 2:
    L += ['', '## Checks', '', Path(sys.argv[2]).read_text().strip()]
L += ['', '## Limits', '',
      '- Random teams aren\'t good teams. The prices say what things add to an average fit, not to the best one.',
      '- The model adds creatures up. It can\'t see a combination that is worth more than its parts (a heat engine with a high thermometer, a flooder with a burst caster) beyond the few products it has (damage × health, heat × waiting points).',
      '- The solver plays both sides, so anything it plays badly comes out underpriced. That likely includes speed (Feet), Fervor and accuracy.',
      '- Pass 2 only saw single-fit teams. Mixed teams can still find a combination it missed.']
(here.parent.parent.parent / 'design' / 'points-draft-2.md').write_text('\n'.join(L) + '\n')
print('wrote data.js PRICES and design/points-draft-2.md')
