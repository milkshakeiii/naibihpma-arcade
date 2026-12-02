// Random legal fits and teams under the current prices, and what each team fields, for repricing.
const D = require('../../data.js');
const E = require('../../engine.js');

const POOLS = {
  melee: ['short_sword', 'longsword', 'greatsword', 'spear', 'rapier', 'glaive'],
  ranged: ['slingshot', 'bow'],
  caster: ['frost_bolt', 'fire_bolt', 'shock_bolt', 'acid_splash', 'fireball', 'chain_lightning', 'energy_ballista'],
  control: ['hold', 'mana_flood'],
  heat: ['staff', 'stance'],
};
const MANA = ['spirit', 'deep_spirit', 'arcane_focus', 'focus'];
const STAT = D.items.filter((it) => it.kind === 'stat' || it.kind === 'aura').map((it) => it.id);
const ARCH = ['melee', 'melee', 'ranged', 'caster', 'caster', 'control', 'heat', 'hybrid'];

function applyPrices(P) {
  for (const id in P.items) for (const sz in P.items[id]) D.byId[id].sizes[sz].points = P.items[id][sz];
  for (const id in P.species) D.species[id].points = P.species[id];
  if (P.maxDiscount != null) D.maxDiscount = P.maxDiscount;
}
function currentPrices() {
  const items = {};
  for (const it of D.items) { items[it.id] = {}; for (const sz in it.sizes) items[it.id][sz] = it.sizes[sz].points; }
  const species = {};
  for (const id in D.species) species[id] = D.species[id].points;
  return { items, species, maxDiscount: D.maxDiscount };
}

function tryAdd(fit, id, size) {
  if (!D.byId[id] || !D.byId[id].sizes[size]) return false;
  const slot = E.freeSlotFor(fit, id);
  if (!slot) return false;
  const next = { species: fit.species, items: fit.items.concat([[id, size, slot]]) };
  const st = E.computeStats(next);
  if (st.mindUsed > st.mindMax + 1e-9 || st.bodyUsed > st.bodyMax + 1e-9) return false;
  fit.items = next.items;
  return true;
}
const pick = (r, a) => a[Math.floor(r() * a.length)];
const sizeOf = (r, id) => pick(r, Object.keys(D.byId[id].sizes));

function randomFit(r) {
  for (let attempt = 0; attempt < 30; attempt++) {
    const species = pick(r, Object.keys(D.species));
    const fit = { label: species, species, items: [] };
    const arch = pick(r, ARCH);
    tryAdd(fit, r() < 0.8 ? 'heart' : 'great_heart', sizeOf(r, 'heart'));
    const pool = arch === 'hybrid' ? POOLS.melee.concat(POOLS.caster) : POOLS[arch];
    const n = 1 + Math.floor(r() * 2);
    let got = 0;
    for (let k = 0; k < 12 && got < n; k++) { const id = pick(r, pool); if (tryAdd(fit, id, sizeOf(r, id))) got++; }
    if (!got) continue;
    if (arch !== 'melee' && arch !== 'ranged') for (let k = 0; k < 3; k++) { const id = pick(r, MANA); tryAdd(fit, id, sizeOf(r, id)); }
    for (let k = 0; k < 40; k++) { const id = pick(r, STAT); tryAdd(fit, id, sizeOf(r, id)); }
    const st = E.computeStats(fit);
    if (st.ok && st.actions.length) return fit;
  }
  return null;
}
function randomTeam(r, budget) {
  const t = { name: 'random', creatures: [] };
  const startShare = 0.3 + 0.7 * r();
  let spent = 0;
  for (let k = 0; k < 40; k++) {
    const f = randomFit(r); if (!f) continue;
    const c = E.fitCost(f);
    if (spent + c > budget * startShare && t.creatures.length) break;
    if (spent + c > budget) continue;
    f.spot = 0; t.creatures.push(f); spent += c;
  }
  for (let k = 0; k < 30 && spent < budget - 20; k++) {
    const f = randomFit(r); if (!f) continue;
    f.spot = 50 * (2 + Math.floor(r() * 17));
    const c = E.placedCost(f);
    if (spent + c > budget) continue;
    t.creatures.push(f); spent += c;
  }
  return t;
}
// What a team fields: species and item-sizes of its starting creatures, plus the points it pays for waiting ones.
function features(team) {
  const f = {};
  const add = (k, v) => { f[k] = (f[k] || 0) + v; };
  for (const c of team.creatures) {
    if ((c.spot || 0) === 0) {
      add('s:' + c.species, 1);
      for (const [id, sz] of c.items) add('i:' + id + ':' + sz, 1);
    } else add('wait', E.placedCost(c) / 100);
  }
  return f;
}
module.exports = { applyPrices, currentPrices, randomFit, randomTeam, features, tryAdd };
