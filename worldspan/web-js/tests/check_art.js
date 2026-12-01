// The four-facing mortar, in Node: tapping the tower turns it a quarter at a time; every base
// pixel no barrel covers is the same in all four facings; each facing's cannonball starts at its
// barrel's mouth.   node check_art.js   (after python3 -I ../build.py)
const vm = require('vm'), fs = require('fs'), path = require('path');
const dir = path.join(__dirname, '..');
const ctx = { console, TextEncoder, module: {} };
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(path.join(dir, 'worldspan.js'), 'utf8') + '\n' + fs.readFileSync(path.join(dir, 'nb', 'nb_art.js'), 'utf8') +
  '\nthis.W = Worldspan; this.ART = NB_ART;', ctx);
const W = ctx.W; W.useArt(ctx.ART);
const api = W.create(5, { w: 426, h: 234 }); const g = api.game;
// Quarter turns only: tap the tower four times, the arrows each way.
const seen = [g.world.towers[0].face];
const t0 = g.world.towers[0];
for (let i = 0; i < 4; i++) { api.move(t0.x, t0.y - 4); api.button(0, 1, t0.x, t0.y - 4); api.button(0, 0, t0.x, t0.y - 4); api.frame(); seen.push(g.world.towers[0].face); }
console.log('facings after taps:', seen.join(' -> '));
// Draw the tower alone at each facing, still (no kick), and compare base pixels where no barrel is.
const base = ART('mortar_base');
function ART(n) { return ctx.ART.sprites[n]; }
const shots = {};
for (const face of [0, 2, 4, 6]) {
  g.world.towers[0].face = face; g.world.towers[0].kick = 0; g.world.discs = []; g.world.dents = []; g.world.puffs = [];
  g.paused = true; g.moved = g.turned = true; g.mouse = [-100, -100]; g.frame();
  const t = g.world.towers[0], bx = t.x - 12, by = t.y + 6 - 29, px = [];
  for (let y = 0; y < 29; y++) for (let x = 0; x < 24; x++) px.push(g.fb.px[(by + y) * 426 + bx + x]);
  shots[face] = px;
}
const covered = (face, i) => { const [n, flip] = { 0: ['cannon_n', 0], 2: ['cannon_e', 0], 4: ['cannon_s', 0], 6: ['cannon_e', 1] }[face];
  const s = ART(n), y = Math.floor(i / 24), x = i % 24; return s.px[y * 24 + (flip ? 23 - x : x)] !== 0; };
let basePx = 0, diff = 0;
for (let i = 0; i < 24 * 29; i++) {
  if (base.px[i] === 0) continue;
  const free = [0, 2, 4, 6].filter((f) => !covered(f, i));
  if (free.length < 2) continue;
  basePx++;
  if (new Set(free.map((f) => shots[f][i])).size > 1) diff++;
}
console.log(`base pixels compared across facings: ${basePx}, differing: ${diff}`);
if (diff || seen.join() !== '2,4,6,0,2') process.exitCode = 1;
// Discs leave from the drawn mouth: launch, and report the disc's first screen position per facing.
for (const face of [0, 2, 4, 6]) {
  const tw = g.world.towers[0]; tw.face = face; tw.reload = 1; g.world.discs = []; g.paused = false; g.frame();
  const d = g.world.discs[g.world.discs.length - 1];
  const gx = d.x0, gy = d.y0, h = d.h0;
  console.log(`face ${face}: cannonball starts ${gx - tw.x},${gy - h - tw.y} from the base point (height ${h})`);
}
