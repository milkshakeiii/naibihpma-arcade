// Plays random matches and reports what each side fielded and who won.
const { parentPort, workerData } = require('worker_threads');
const D = require('../../data.js');
const E = require('../../engine.js');
const G = require('./gen.js');
const V = require('./value.js');
G.applyPrices(workerData.prices);
const r = E.rngFrom(workerData.seed);
const rows = [];
const sizes = ['S', 'M', 'L'];
for (let i = 0; i < workerData.n; i++) {
  const a = G.randomTeam(r, D.budget), b = G.randomTeam(r, D.budget);
  if (E.teamErrors(a).length || E.teamErrors(b).length) continue;
  const map = E.makeMap(E.SHAPES[Math.floor(r() * E.SHAPES.length)], sizes[Math.floor(r() * 3)], 7);
  const o = E.runToEnd(E.newBattle(map, [a, b], 1 + Math.floor(r() * 1e9)));
  rows.push({ a: V.team(a), b: V.team(b), w: o.winner, t: Math.round(o.t) });
}
parentPort.postMessage(rows);
