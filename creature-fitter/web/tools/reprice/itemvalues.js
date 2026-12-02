// node itemvalues.js prices.json weights.json : what each item-size adds, under fitted weights.
// Each item-size is added to 2500 random legal fits (taking out random items until it fits), and
// its value is the upper quartile of the gain in the creature's weighted numbers: what it adds
// where a player would use it, not on an average fit. Heat counts at the average waiting points
// of teams with heat.
const fs = require('fs');
const D = require('../../data.js');
const E = require('../../engine.js');
const G = require('./gen.js');
const V = require('./value.js');
G.applyPrices(JSON.parse(fs.readFileSync(process.argv[2], 'utf8')));
const W = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
const Q = +(process.argv[4] || 0.75);
const heatW = (W.heat || 0) + (W.heatwait || 0) * (W._waitAvg || 0);
const value = (fit) => { const c = V.creature(fit); let v = 0; for (const k in c) v += (k === 'heat' ? heatW : W[k] || 0) * c[k]; return v; };
const r = E.rngFrom(99);
const acc = {}, use = {};
for (let i = 0; i < 2500; i++) {
  const f = G.randomFit(r); if (!f) continue;
  for (const [id, sz] of f.items) use[id + ':' + sz] = (use[id + ':' + sz] || 0) + 1;
  for (const it of D.items) for (const sz in it.sizes) {
    let base = { species: f.species, items: f.items.slice() };
    let g = { species: base.species, items: base.items.slice() };
    for (let k = 0; k < 6 && !G.tryAdd(g, it.id, sz); k++) {
      if (!base.items.length) break;
      base.items.splice(Math.floor(r() * base.items.length), 1);
      g = { species: base.species, items: base.items.slice() };
    }
    if (g.items.length === base.items.length || !E.computeStats(base).ok) continue;
    (acc[it.id + ':' + sz] = acc[it.id + ':' + sz] || []).push(value(g) - value(base));
  }
}
const items = {};
for (const k in acc) { const a = acc[k].sort((x, y) => x - y); items[k] = { value: a[Math.floor(Q * (a.length - 1))], mean: a.reduce((x, y) => x + y, 0) / a.length, n: a.length, use: use[k] || 0 }; }
process.stdout.write(JSON.stringify({ items }));
