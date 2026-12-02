// One battle in detail: node tests/diag.js "Team A" "Team B" [shape] [seed]
const D = require('../data.js'), E = require('../engine.js'), T = require('../teams.js');
const [a, b, shape = 'Open field', seed = '100'] = process.argv.slice(2);
const ta = T.teams.find((t) => t.name === a), tb = T.teams.find((t) => t.name === b);
const B = E.newBattle(E.makeMap(shape, 'M', 7), [ta, tb], +seed);
const deaths = [], counts = {};
while (!B.outcome) {
  E.step(B);
  for (const ev of B.events) {
    if (ev.k === 'death') deaths.push(`${(B.t / E.TPS).toFixed(0)}s ${ev.c.team}:${ev.c.label} ${ev.how}`);
    const key = ev.c.team + ':' + ev.c.label + ' ' + ev.k + (ev.act ? '/' + ev.act.name : '');
    if (ev.c) counts[key] = (counts[key] || 0) + 1;
  }
  B.events.length = 0;
}
console.log(B.outcome, 'stones', B.teams.map((t) => Math.round(t.stone.hp)), 'heat', B.teams.map((t) => Math.round(t.heat)));
for (const c of B.creatures) console.log(`${c.team} ${c.label.padEnd(22)} spot ${String(c.spot).padStart(3)} ${c.spawned ? '' : 'never came '}dealt ${Math.round(c.dealt)} kills ${c.kills} heat ${Math.round(c.heatMade)} ${c.alive ? 'alive hp ' + Math.round(c.hp) : c.dead ? c.deadHow : ''}`);
console.log(deaths.join('\n'));
console.log(Object.entries(counts).sort().map(([k, v]) => k + ' ' + v).join('\n'));
