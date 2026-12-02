// node validate.js [prices.json] : how the teams from the playtest fare under a price list.
// Teams over budget are trimmed (dropping creatures from the top of the thermometer down).
const fs = require('fs');
const D = require('../../data.js');
const E = require('../../engine.js');
const T = require('../../teams.js');
const G = require('./gen.js');
if (process.argv[2]) G.applyPrices(JSON.parse(fs.readFileSync(process.argv[2], 'utf8')));
const v = (o) => JSON.parse(JSON.stringify(o));
const frog = { label: 'FROG', species: 'frog', spot: 0, items: [['greatsword', '-', 'held'], ['heart', 'M', 'internal'], ['spirit', 'M', 'internal'], ['learning', '-', 'internal'], ['shock_bolt', 'M', 'held']] };
const boltFrog = Object.assign(v(frog), { items: frog.items.filter((e) => e[0] !== 'greatsword') });
function trim(t) {
  t = v(t);
  while (E.teamCost(t) > D.budget && t.creatures.length > 1) {
    let k = 0; t.creatures.forEach((c, i) => { if (c.spot >= t.creatures[k].spot) k = i; });
    t.creatures.splice(k, 1);
  }
  return t;
}
const fill = (f, name) => { const c = E.fitCost(f), n = Math.max(1, Math.floor(D.budget / c)); return { name: `${name} x${n}`, creatures: [...Array(n)].map(() => Object.assign(v(f), { spot: 0 })) }; };
const henry = trim({ name: "Henry's frogs", creatures: [...Array(6)].map(() => v(frog)).concat([Object.assign(v(T.fits.stoker), { spot: 0 })]) });
const examples = T.teams.map(trim);
console.log('fit costs:', Object.entries(Object.assign({ henryFrog: frog, boltFrog }, T.fits)).map(([k, f]) => `${k} ${E.fitCost(f)}`).join(', '));
console.log(`Henry's team: ${henry.creatures.length} creatures, ${E.teamCost(henry)} pts`);
function rate(team, opps, shapes) {
  let w = 0, n = 0;
  for (const o of opps) for (const shape of shapes) for (const side of [0, 1]) {
    const r = E.runToEnd(E.newBattle(E.makeMap(shape, 'M', 7), side ? [o, team] : [team, o], 7 + n++));
    if (r.winner === side) w++;
  }
  return Math.round(100 * w / n);
}
const shapes = ['Open field', '3 lanes', 'Rooms', 'Lake', 'Single choke point'];
console.log(`Henry's frogs vs the example teams: wins ${rate(henry, examples, shapes)}%`);
const monos = [fill(frog, 'henry frog'), fill(boltFrog, 'bolt frog')].concat(Object.entries(T.fits).filter(([k]) => !['summoner', 'furnace', 'stoker'].includes(k)).map(([k, f]) => fill(f, k)));
const res = monos.map((m) => [m.name, rate(m, monos.filter((o) => o !== m), ['Open field', 'Rooms', 'Lake'])]).sort((a, b) => b[1] - a[1]);
console.log('single-fit teams, wins against each other:', res.map(([n, w]) => `${n} ${w}%`).join(', '));
const ex = examples.map((t) => [t.name, E.teamCost(t), t.creatures.length, rate(t, examples.filter((o) => o !== t), shapes)]);
console.log('example teams against each other:', ex.map(([n, c, k, w]) => `${n} (${k}, ${c}) ${w}%`).join(', '));
