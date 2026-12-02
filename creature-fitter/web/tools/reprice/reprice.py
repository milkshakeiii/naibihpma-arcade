"""Reprice Creature Fitter from self-play.
Each round:
- builds random legal teams under the current prices (gen.js) and fights them on random maps (run.js);
- fits a logistic regression of who won on the difference between what the two teams field: the
  species and item-sizes of their starting creatures, and the points paid for waiting ones;
- moves each price toward its estimated value. The total price level stays the same, so the
  850 budget keeps its meaning. Rare items move less, and no price moves more than 2x a round.
Run: python3 -I reprice.py ROUNDS BATTLES [--resume]  (writes prices.json and report.json here)"""
import json, subprocess, sys
from pathlib import Path
import numpy as np

here = Path(__file__).resolve().parent
rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 4
battles = int(sys.argv[2]) if len(sys.argv) > 2 else 4000

def node(*args):
    return subprocess.run(['node', *args], cwd=here, check=True, capture_output=True, text=True).stdout

start = json.loads(node('-e', "process.stdout.write(JSON.stringify(require('./gen.js').currentPrices()))"))
resume = '--resume' in sys.argv and (here / 'prices.json').exists()
prices = json.loads((here / 'prices.json').read_text()) if resume else json.loads(json.dumps(start))
history = json.loads((here / 'report.json').read_text())['history'] if resume and (here / 'report.json').exists() else []

def price_of(k, P):
    if k == 'wait': return 100.0
    if k.startswith('s:'): return float(P['species'][k[2:]])
    _, iid, sz = k.split(':'); return float(P['items'][iid][sz])

def fit(rows):
    keys = sorted({k for r in rows for side in ('a', 'b') for k in r[side]})
    ix = {k: i for i, k in enumerate(keys)}
    X, y = [], []
    for r in rows:
        if r['w'] not in (0, 1): continue
        d = np.zeros(len(keys))
        for k, v in r['a'].items(): d[ix[k]] += v
        for k, v in r['b'].items(): d[ix[k]] -= v
        X += [d, -d]; y += [1.0 if r['w'] == 0 else 0.0, 0.0 if r['w'] == 0 else 1.0]
    X, y = np.array(X), np.array(y)
    beta, lam = np.zeros(len(keys)), 2.0
    for _ in range(30):                                   # Newton steps, L2-regularised
        p = 1 / (1 + np.exp(-X @ beta))
        g = X.T @ (p - y) + lam * beta
        H = (X * (p * (1 - p))[:, None]).T @ X + lam * np.eye(len(keys))
        step = np.linalg.solve(H, g); beta -= step
        if np.abs(step).max() < 1e-6: break
    n = {k: sum(r[s].get(k, 0) for r in rows for s in ('a', 'b')) for k in keys}
    return keys, beta, n

first = len(history)
for rnd in range(first, first + rounds):
    (here / 'prices.json').write_text(json.dumps(prices))
    print(node('run.js', 'prices.json', f'/tmp/reprice_{rnd}.json', str(battles), str(rnd + 1)).strip(), end='; ')
    rows = json.loads(Path(f'/tmp/reprice_{rnd}.json').read_text())
    keys, beta, n = fit(rows)
    B = dict(zip(keys, beta))
    unit = [k for k in keys if k != 'wait']
    per_point = sum(B[k] * n[k] for k in unit) / sum(price_of(k, prices) * n[k] for k in unit)
    report = {}
    for k in unit:
        p = price_of(k, prices)
        target = B[k] / per_point
        ratio = min(2.0, max(0.5, target / p)) if target > 0 else 0.5
        w = n[k] / (n[k] + 150)
        new = max(1, round(p * ratio ** (0.7 * w)))
        report[k] = {'old': p, 'value': round(target, 1), 'n': n[k], 'new': new}
        if k.startswith('s:'): prices['species'][k[2:]] = new
        else: _, iid, sz = k.split(':'); prices['items'][iid][sz] = new
    rho = B.get('wait', 0) / (per_point * 100)              # value per point paid for waiting creatures
    md = prices['maxDiscount']
    q = 1 - md * 0.5                                          # waiting creatures sit at heat 500 on average
    md_new = min(0.75, max(0.3, 2 * (1 - max(0.05, rho) * q)))
    prices['maxDiscount'] = round(md + 0.5 * (md_new - md), 3)
    moved = sorted(report.items(), key=lambda kv: -abs(np.log(kv[1]['new'] / kv[1]['old'])))
    print(f"round {rnd + 1}: waiting points worth {rho:.2f} of their price, max discount {md} -> {prices['maxDiscount']}; "
          f"biggest moves: " + ', '.join(f"{k[2:]} {v['old']:.0f}->{v['new']}" for k, v in moved[:8]), flush=True)
    history.append({'round': rnd + 1, 'rho': rho, 'report': report})
(here / 'prices.json').write_text(json.dumps(prices, indent=1))
(here / 'report.json').write_text(json.dumps({'start': start, 'end': prices, 'history': history}, indent=1))
