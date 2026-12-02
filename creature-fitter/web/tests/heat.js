// How often each team's thermometer reaches 750 before its battle ends, over every opponent and map.
const D = require('../data.js'), E = require('../engine.js'), T = require('../teams.js');
const only = process.argv[2];
const early = {}, reach = {}, games = {}, wins = {}, lens = [], dpp = {}, cnt = {};
let n = 0;
for (let a = 0; a < T.teams.length; a++) for (let b = 0; b < T.teams.length; b++) if (a !== b) for (const shape of E.SHAPES) {
  if (only && T.teams[a].name !== only && T.teams[b].name !== only) continue;
  const B = E.newBattle(E.makeMap(shape, 'M', 7), [T.teams[a], T.teams[b]], 7 + n++);
  const at750 = [null, null];
  while (!B.outcome) { E.step(B); B.events.length = 0; B.teams.forEach((tm, i) => { if (at750[i] === null && tm.heat >= 750) at750[i] = B.t / E.TPS; }); }
  lens.push(B.outcome.t);
  [a, b].forEach((ti, side) => {
    const nm = T.teams[ti].name;
    games[nm] = (games[nm] || 0) + 1;
    if (at750[side] !== null) reach[nm] = (reach[nm] || 0) + 1;
    if (at750[side] !== null && at750[side] < E.OVERTIME_AT) early[nm] = (early[nm] || 0) + 1;
    if (B.outcome.winner === side) wins[nm] = (wins[nm] || 0) + 1;
  });
  for (const c of B.creatures) { dpp[c.label] = (dpp[c.label] || 0) + c.dealt / c.cost; cnt[c.label] = (cnt[c.label] || 0) + 1; }
}
lens.sort((x, y) => x - y);
for (const nm in games) console.log(nm.padEnd(10), 'reached 750 in', Math.round(100 * (reach[nm] || 0) / games[nm]) + '%', '(before overtime ' + Math.round(100 * (early[nm] || 0) / games[nm]) + '%)', ' won', Math.round(100 * (wins[nm] || 0) / games[nm]) + '%');
console.log('battle length p25/median/p75', [0.25, 0.5, 0.75].map((q) => Math.round(lens[Math.floor(q * lens.length)])));
console.log('dealt per point', Object.entries(dpp).map(([k, v]) => [k, +(v / cnt[k]).toFixed(1)]).sort((x, y) => y[1] - x[1]).map((x) => x.join(' ')).join(', '));
