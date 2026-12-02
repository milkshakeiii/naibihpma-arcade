"""One-shot repricing from pooled self-play battles (see reprice2.py for how they were made).
- Fits the weights on every battle file given.
- Prices each item-size at the upper quartile of what it adds (itemvalues.js), keeping the
  usage-weighted price level of draft 1 and S <= M <= L.
- Keeps species at draft 1, since the model can't value a hull's slots, mind and body.
- Keeps Learning, Training and Discipline, which only make room.
- Sets the thermometer discount from what waiting points bought.
Run: python3 -I price.py /tmp/reprice2_0.json [...]  (writes prices.json, weights.json, report.json)"""
import json, subprocess, sys
from pathlib import Path
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parent))
here = Path(__file__).resolve().parent
FIXED = {'learning', 'training', 'discipline'}
node = lambda *a: subprocess.run(['node', *a], cwd=here, check=True, capture_output=True, text=True).stdout
start = json.loads(node('-e', "process.stdout.write(JSON.stringify(require('./gen.js').currentPrices()))"))
rows = [r for f in sys.argv[1:] for r in json.loads(Path(f).read_text())]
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
    H = (X * (p * (1 - p))[:, None]).T @ X + np.eye(len(keys))
    step = np.linalg.solve(H, X.T @ (p - y) + beta); beta -= step
    if np.abs(step).max() < 1e-7: break
se = np.sqrt(np.diag(np.linalg.inv(H)))
acc = float(np.mean(((X @ beta) > 0) == (y > 0.5)))
W = {k: float(b) for k, b in zip(keys, beta)}
hw = [r[s].get('wait', 0) for r in rows for s in ('a', 'b') if r[s].get('heat', 0) > 0]
W['_waitAvg'] = float(np.mean(hw))
(here / 'weights.json').write_text(json.dumps(W))
(here / 'start.json').write_text(json.dumps(start))
vals = json.loads(node('itemvalues.js', 'start.json', 'weights.json', '0.75'))['items']
used = [(k, v) for k, v in vals.items() if k.split(':')[0] not in FIXED]
level = sum(start['items'][k.split(':')[0]][k.split(':')[1]] * max(v['use'], 1) for k, v in used)
pts = level / sum(max(v['value'], 0) * max(v['use'], 1) for k, v in used)
prices = json.loads(json.dumps(start))
report = {'battles': len(rows), 'fit_accuracy': round(acc, 3), 'weights_in_points': {k: round(b * pts, 1) for k, b in W.items() if not k.startswith('_')},
          'weights_se_in_points': {k: round(e * pts, 1) for k, e in zip(keys, se)}, 'items': {}}
for iid, sizes in start['items'].items():
    if iid in FIXED: continue
    order = [s for s in ('S', 'M', 'L', '-') if s in sizes]
    t = [max(1.0, vals.get(f'{iid}:{s}', {'value': 0})['value'] * pts) for s in order]
    # pool adjacent violators: a bigger size never costs less
    blocks = [[v, 1] for v in t]
    i = 0
    while i < len(blocks) - 1:
        if blocks[i][0] > blocks[i + 1][0]:
            v = (blocks[i][0] * blocks[i][1] + blocks[i + 1][0] * blocks[i + 1][1]) / (blocks[i][1] + blocks[i + 1][1])
            blocks[i:i + 2] = [[v, blocks[i][1] + blocks[i + 1][1]]]; i = max(0, i - 1)
        else: i += 1
    t = [v for v, n in blocks for _ in range(n)]
    for s, v in zip(order, t):
        prices['items'][iid][s] = max(1, round(v))
        report['items'][f'{iid}:{s}'] = {'old': start['items'][iid][s], 'value': round(vals.get(f'{iid}:{s}', {'value': 0})['value'] * pts, 1), 'new': prices['items'][iid][s]}
heat_avg = float(np.mean([r[s].get('heat', 0) for r in rows for s in ('a', 'b')]))
rho = (W.get('wait', 0) + W.get('heatwait', 0) * heat_avg) * pts / 100
md = start['maxDiscount']
prices['maxDiscount'] = round(min(0.8, max(0.3, 2 * (1 - max(0.05, rho) * (1 - md / 2)))), 2)
report['waiting_value_per_point'] = round(rho, 2)
report['maxDiscount'] = [md, prices['maxDiscount']]
(here / 'prices.json').write_text(json.dumps(prices, indent=1))
(here / 'report.json').write_text(json.dumps({'start': start, 'end': prices, 'history': [report]}, indent=1))
wp = report['weights_in_points']
print(f"{len(rows)} battles, fit {acc:.2f}; waiting points worth {rho:.2f}; discount {md} -> {prices['maxDiscount']}")
print('weights (points):', ', '.join(f'{k} {v}' for k, v in wp.items() if not k.startswith('s:')))
