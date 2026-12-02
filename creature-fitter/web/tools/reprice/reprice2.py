"""Reprice Creature Fitter from self-play, with a creature-value model.
Each round:
- random legal teams under the current prices fight on random maps (run.js, gen.js);
- a logistic regression weighs what the starting creatures bring (value.js: health, regen, dodge and
  damage reduction scaled by health, damage per second by kind, burst, health x damage, speed,
  mana, auras), plus each species, the points paid for waiting creatures, and the team's heat;
- each item-size is priced by the weighted gain it brings to random fits with room for it
  (itemvalues.js), each species by its own weight plus its speed;
- prices move part of the way there: at most 2x a round, with the total level kept so the
  850 budget keeps its meaning. Learning, Training and Discipline only make room for other
  items, so they keep their prices.
Run: python3 -I reprice2.py ROUNDS BATTLES [--resume]  (writes prices.json and report.json here)"""
import json, subprocess, sys
from pathlib import Path
import numpy as np

here = Path(__file__).resolve().parent
rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
battles = int(sys.argv[2]) if len(sys.argv) > 2 else 4000
FIXED = {'learning', 'training', 'discipline'}

def node(*args):
    return subprocess.run(['node', *args], cwd=here, check=True, capture_output=True, text=True).stdout

start = json.loads(node('-e', "process.stdout.write(JSON.stringify(require('./gen.js').currentPrices()))"))
resume = '--resume' in sys.argv and (here / 'prices.json').exists()
prices = json.loads((here / 'prices.json').read_text()) if resume else json.loads(json.dumps(start))
history = json.loads((here / 'report.json').read_text())['history'] if resume else []

def regress(rows):
    keys = sorted({k for r in rows for s in ('a', 'b') for k in r[s]})
    ix = {k: i for i, k in enumerate(keys)}
    X, y = [], []
    for r in rows:
        if r['w'] not in (0, 1): continue
        d = np.zeros(len(keys))
        for k, v in r['a'].items(): d[ix[k]] += v
        for k, v in r['b'].items(): d[ix[k]] -= v
        X += [d, -d]; y += [1.0 if r['w'] == 0 else 0.0, 0.0 if r['w'] == 0 else 1.0]
    X, y = np.array(X), np.array(y)
    beta = np.zeros(len(keys))
    for _ in range(40):
        p = 1 / (1 + np.exp(-X @ beta))
        H = (X * (p * (1 - p))[:, None]).T @ X + 1.0 * np.eye(len(keys))
        step = np.linalg.solve(H, X.T @ (p - y) + 1.0 * beta); beta -= step
        if np.abs(step).max() < 1e-7: break
    se = np.sqrt(np.diag(np.linalg.inv(H)))
    acc = np.mean(((X @ beta) > 0) == (y > 0.5))
    return {k: float(b) for k, b in zip(keys, beta)}, {k: float(e) for k, e in zip(keys, se)}, acc

for rnd in range(len(history), len(history) + rounds):
    (here / 'prices.json').write_text(json.dumps(prices))
    print(node('run.js', 'prices.json', f'/tmp/reprice2_{rnd}.json', str(battles), str(rnd + 11)).strip(), end='; ', flush=True)
    rows = json.loads(Path(f'/tmp/reprice2_{rnd}.json').read_text())
    W, SE, acc = regress(rows)
    hw = [r[s].get('wait', 0) for r in rows for s in ('a', 'b') if r[s].get('heat', 0) > 0]
    W['_waitAvg'] = float(np.mean(hw)) if hw else 0.0
    (here / 'weights.json').write_text(json.dumps(W))
    vals = json.loads(node('itemvalues.js', 'prices.json', 'weights.json'))
    # one logit of value is worth this many points: keep the usage-weighted price level
    used = [(k, v) for k, v in vals['items'].items() if v['use'] > 0 and k.split(':')[0] not in FIXED]
    old_level = sum(prices['items'][k.split(':')[0]][k.split(':')[1]] * v['use'] for k, v in used)
    val_level = sum(max(v['value'], 0) * v['use'] for k, v in used)
    pts = old_level / val_level
    report = {'weights_in_points': {k: round(b * pts, 1) for k, b in W.items() if not k.startswith('_')},
              'weights_se_in_points': {k: round(e * pts, 1) for k, e in SE.items()}, 'fit_accuracy': round(acc, 3), 'items': {}, 'species': {}}
    for k, v in vals['items'].items():
        iid, sz = k.split(':')
        old = prices['items'][iid][sz]
        if iid in FIXED: report['items'][k] = {'old': old, 'new': old, 'value': None}; continue
        target = max(1.0, v['value'] * pts)
        new = max(1, round(old * min(2.0, max(0.5, target / old)) ** 0.7))
        prices['items'][iid][sz] = new
        report['items'][k] = {'old': old, 'value': round(target, 1), 'new': new, 'n': v['n']}
    sp_level = sum(prices['species'].values())
    sp_val = {k: max(v * pts, 5.0) for k, v in vals['species'].items()}
    for k, v in sp_val.items():
        old = prices['species'][k]
        new = max(5, round(old * min(2.0, max(0.5, v / old)) ** 0.7))
        report['species'][k] = {'old': old, 'value': round(v, 1), 'new': new}
        prices['species'][k] = new
    # waiting points: value of 100 paid points of waiting creatures, with the team's heat at its average
    heat_avg = float(np.mean([r[s].get('heat', 0) for r in rows for s in ('a', 'b')]))
    rho = (W.get('wait', 0) + W.get('heatwait', 0) * heat_avg) * pts / 100
    md = prices['maxDiscount']
    md_target = min(0.8, max(0.3, 2 * (1 - max(0.05, rho) * (1 - md / 2))))
    prices['maxDiscount'] = round(md + 0.5 * (md_target - md), 3)
    report['waiting_value_per_point'] = round(rho, 2)
    report['maxDiscount'] = [md, prices['maxDiscount']]
    history.append(report)
    top = sorted(report['items'].items(), key=lambda kv: -abs(np.log(kv[1]['new'] / kv[1]['old'])))[:6]
    wp = report['weights_in_points']
    print(f"round {rnd + 1}: fit {acc:.2f}; 100 HP={wp.get('hp')}, 10 melee dps={wp.get('melee')}, 10 spell dps={wp.get('spell')}, "
          f"burst={wp.get('burst')}, power={wp.get('power')}; waiting pts worth {rho:.2f}; discount {md}->{prices['maxDiscount']}; "
          + ', '.join(f"{k} {v['old']}->{v['new']}" for k, v in top), flush=True)
    (here / 'prices.json').write_text(json.dumps(prices, indent=1))
    (here / 'report.json').write_text(json.dumps({'start': start, 'end': prices, 'history': history}, indent=1))
