// node meta.js prices.json out.json ITER : the counter-the-meta pass.
// The strongest single-fit teams (every creature the same fit, all at heat 0, as many as the
// budget buys) are the purest form of "one thing runs over everything". Each iteration:
// - plays the example fits, the bolt kits and the best random fits found so far against a field
//   of single-fit teams;
// - raises the prices of the items in any build that wins over 65%, in proportion to how far over
//   it is, and lowers those in builds under 25% a little;
// - rescales every item price so the usage-weighted level stays where it was.
const fs = require('fs');
const D = require('../../data.js');
const E = require('../../engine.js');
const T = require('../../teams.js');
const G = require('./gen.js');
const [pricesFile, out, ITER] = process.argv.slice(2);
let P = JSON.parse(fs.readFileSync(pricesFile, 'utf8'));
G.applyPrices(P);
const FIXED = new Set(['learning', 'training', 'discipline']);
const v = (o) => JSON.parse(JSON.stringify(o));
const kit = [['shock_bolt', 'M', 'held'], ['heart', 'M', 'internal'], ['spirit', 'M', 'internal']];
const builds = Object.entries(T.fits).filter(([k]) => !['summoner', 'furnace', 'stoker'].includes(k)).map(([k, f]) => ({ name: k, fit: f }));
builds.push({ name: 'bolt frog', fit: { species: 'frog', items: v(kit).concat([['learning', '-', 'internal']]) } });
builds.push({ name: 'henry frog', fit: { species: 'frog', items: v(kit).concat([['learning', '-', 'internal'], ['greatsword', '-', 'held']]) } });
builds.push({ name: 'bolt salamander', fit: { species: 'salamander', items: v(kit) } });
const team = (f) => { const n = Math.max(1, Math.floor(D.budget / E.fitCost(f))); return { creatures: [...Array(n)].map(() => Object.assign(v(f), { spot: 0, label: 'x' })) }; };
let seed = 1;
function play(a, b, shapes) {
  let w = 0, n = 0;
  for (const shape of shapes) for (const side of [0, 1]) {
    const r = E.runToEnd(E.newBattle(E.makeMap(shape, 'M', 7), side ? [b, a] : [a, b], seed++));
    if (r.winner === side) w++; n++;
  }
  return [w, n];
}
const level = () => { let s = 0; for (const id in P.items) if (!FIXED.has(id)) for (const z in P.items[id]) s += P.items[id][z]; return s; };
const L0 = level();
// search: random fits, kept if they do well against the field
const r = E.rngFrom(5);
const field = () => builds.slice(0, 13).map((b) => team(b.fit));
let cand = [];
for (let i = 0; i < 120; i++) { const f = G.randomFit(r); if (f) cand.push({ name: 'random ' + i, fit: f }); }
const F0 = field();
cand = cand.map((c) => { const t = team(c.fit); let w = 0, n = 0; for (const o of F0) { const [a, b] = play(t, o, ['Open field']); w += a; n += b; } return Object.assign(c, { w: w / n }); })
  .sort((a, b) => b.w - a.w).slice(0, 8);
console.log('best random fits:', cand.map((c) => `${c.fit.species}[${c.fit.items.map((e) => e[0] + e[1]).join(',')}] ${Math.round(100 * c.w)}%`).join(' | '));
const all = builds.concat(cand);
for (let it = 0; it < +ITER; it++) {
  const teams = all.map((b) => team(b.fit));
  const res = all.map((b, i) => { let w = 0, n = 0; teams.forEach((o, j) => { if (i !== j) { const [a, c] = play(teams[i], o, ['Open field', 'Lake']); w += a; n += c; } }); return w / n; });
  const line = all.map((b, i) => [b.name, res[i]]).sort((a, b) => b[1] - a[1]);
  console.log(`iteration ${it + 1}: ` + line.map(([n, w]) => `${n} ${Math.round(100 * w)}%`).join(', '));
  const factor = {};
  all.forEach((b, i) => {
    const w = res[i], f = w > 0.65 ? 1 + 1.2 * (w - 0.65) : w < 0.25 ? 1 - 0.4 * (0.25 - w) : 1;
    if (f === 1) return;
    for (const [id, z] of b.fit.items) if (!FIXED.has(id)) { const k = id + ':' + z; factor[k] = (factor[k] || 1) * f; }
  });
  for (const k in factor) { const [id, z] = k.split(':'); P.items[id][z] = Math.max(1, P.items[id][z] * factor[k]); }
  const s = L0 / level();
  for (const id in P.items) if (!FIXED.has(id)) for (const z in P.items[id]) P.items[id][z] = Math.max(1, P.items[id][z] * s);
  for (const id in P.items) { const zs = ['S', 'M', 'L'].filter((z) => z in P.items[id]); for (let i = 1; i < zs.length; i++) P.items[id][zs[i]] = Math.max(P.items[id][zs[i]], P.items[id][zs[i - 1]]); }
  for (const id in P.items) for (const z in P.items[id]) P.items[id][z] = Math.round(P.items[id][z]);
  G.applyPrices(P);
}
fs.writeFileSync(out, JSON.stringify(P, null, 1));
