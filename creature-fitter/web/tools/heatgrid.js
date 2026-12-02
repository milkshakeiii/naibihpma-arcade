// node tools/heatgrid.js MULT DISCOUNT ACCEL : thermometer teams against all-at-heat-0 rushes.
// The thermometer teams (Kiln, Furnace) are refilled to the budget at the given discount by adding
// copies of their waiting creatures high on the thermometer.
const D = require('../data.js'), E = require('../engine.js'), T = require('../teams.js');
const [mult, disc, accel] = process.argv.slice(2).map(Number);
D.heatMult = mult; D.maxDiscount = disc; D.heatAccel = accel;
const v = (o) => JSON.parse(JSON.stringify(o));
function fillUp(t) {
  t = v(t);
  const waiting = t.creatures.filter((c) => c.spot > 0);
  for (let k = 0, spot = 900; k < 20; k++) {
    const c = Object.assign(v(waiting[k % waiting.length]), { spot });
    if (E.teamCost(t) + E.placedCost(c) > D.budget) { spot -= 100; if (spot < 500) break; continue; }
    t.creatures.push(c);
  }
  return t;
}
const thermo = ['Kiln', 'Furnace'].map((n) => fillUp(T.teams.find((t) => t.name === n)));
const rush = ['archer', 'skirmisher', 'firemage', 'wall'].map((k) => { const f = T.fits[k], n = Math.floor(D.budget / E.fitCost(f)); return { name: k, creatures: [...Array(n)].map(() => Object.assign(v(f), { spot: 0 })) }; });
const frog = { species: 'frog', label: 'FROG', items: [['greatsword', '-', 'held'], ['heart', 'M', 'internal'], ['spirit', 'M', 'internal'], ['learning', '-', 'internal'], ['shock_bolt', 'M', 'held']] };
rush.push({ name: 'frogs', creatures: [...Array(Math.floor(D.budget / E.fitCost(frog)))].map(() => Object.assign(v(frog), { spot: 0 })) });
let w = 0, n = 0, reach = 0, seed = 1;
const per = {};
for (const t of thermo) for (const r of rush) for (const shape of ['Open field', 'Rooms', 'Lake']) for (const side of [0, 1]) {
  const B = E.newBattle(E.makeMap(shape, 'M', 7), side ? [r, t] : [t, r], seed++);
  let hit = false;
  while (!B.outcome) { E.step(B); B.events.length = 0; if (B.teams[side].heat >= 750) hit = true; }
  n++; if (hit) reach++;
  if (B.outcome.winner === side) { w++; per[t.name] = (per[t.name] || 0) + 1; }
}
console.log(`heat x${mult}, discount ${disc}, accel ${accel}: thermometer teams beat rushes ${Math.round(100 * w / n)}% (Kiln ${per.Kiln || 0}/${n / 2}, Furnace ${per.Furnace || 0}/${n / 2}); reached 750 in ${Math.round(100 * reach / n)}%; sizes ${thermo.map((t) => t.creatures.length).join('/')}`);
