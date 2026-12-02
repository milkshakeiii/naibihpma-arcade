// Headless checks: fits are legal, teams fit the budget, maps are passable, battles end.
const D = require('../data.js'), E = require('../engine.js'), T = require('../teams.js');
let bad = 0;
for (const [k, f] of Object.entries(T.fits)) {
  const s = E.computeStats(f);
  console.log(`${k.padEnd(11)} ${String(E.fitCost(f)).padStart(4)} pts  hp ${String(s.maxHp).padStart(4)} mana ${String(s.maxMana).padStart(4)} ` +
    `mind ${s.mindUsed}/${Math.round(s.mindMax)} body ${s.bodyUsed}/${Math.round(s.bodyMax)} dodge ${Math.round(s.dodge)} ` +
    `${s.ok ? '' : 'ERR ' + s.errors.join('; ')}`);
  if (!s.ok) bad++;
}
for (const t of T.teams) {
  const errs = E.teamErrors(t);
  console.log(`${t.name.padEnd(10)} ${t.creatures.length} creatures, ${E.teamCost(t)} of ${D.budget} ${errs.join('; ')}`);
  if (errs.length) bad++;
}
const showMaps = process.argv.includes('--maps');
for (const shape of E.SHAPES) for (const sz of ['S', 'M', 'L']) {
  const m = E.makeMap(shape, sz, 7);
  const ok = E.passable(m, 3);
  if (!ok) { console.log('NOT PASSABLE', shape, sz); bad++; }
  if (showMaps && sz === 'M') {
    console.log('\n' + shape);
    for (let y = 0; y < m.h; y++) { let r = ''; for (let x = 0; x < m.w; x++) r += m.g[y * m.w + x] ? '#' : (m.stones.some((s) => x >= s.x && x < s.x + 2 && y >= s.y && y < s.y + 2) ? 'S' : '.'); console.log(r); }
  }
}
const n = T.teams.length;
const wins = Array(n).fill(0), times = [];
const how = {};
const t0 = Date.now();
for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) {
  if (a === b) continue;
  let line = `${T.teams[a].name.padEnd(10)} v ${T.teams[b].name.padEnd(10)}`;
  for (const [si, shape] of ['Open field', '3 lanes', 'Rooms', 'Lake'].entries()) {
    const m = E.makeMap(shape, 'M', 7);
    const B = E.newBattle(m, [T.teams[a], T.teams[b]], 100 + si);
    const o = E.runToEnd(B);
    if (o.winner >= 0) wins[o.winner === 0 ? a : b]++;
    times.push(o.t);
    const key = o.how.split(',')[0]; how[key] = (how[key] || 0) + 1;
    line += `  ${o.winner === 0 ? 'W' : o.winner === 1 ? 'L' : 'D'}${Math.round(o.t)}s`;
  }
  console.log(line);
}
console.log('wins', T.teams.map((t, i) => t.name + ' ' + wins[i]).join(', '));
times.sort((x, y) => x - y);
console.log('median', times[times.length >> 1].toFixed(0), 's  endings', JSON.stringify(how), ' sim ms', Date.now() - t0);
process.exit(bad ? 1 : 0);
