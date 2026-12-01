// Replays an event script on the JS port; prints the same lines as the Rust harness.
const fs = require('fs');
const W = require('../worldspan.js');
const fnv = (b) => { let h = 0x811c9dc5; for (let i = 0; i < b.length; i++) { h ^= b[i]; h = Math.imul(h, 0x01000193) >>> 0; } return h >>> 0; };
const hex = (v) => (v >>> 0).toString(16).padStart(8, '0');
let api = W.create(1);
const out = [];
for (const line of fs.readFileSync(process.argv[2], 'utf8').split('\n')) {
  const p = line.trim().split(/\s+/);
  if (!p[0]) continue;
  const n = (i) => Number(p[i]);
  switch (p[0]) {
    case 'seed': api = W.create(n(1) >>> 0); break;
    case 'move': api.move(n(1), n(2)); break;
    case 'down': api.button(n(1), 1, n(2), n(3)); break;
    case 'up': api.button(n(1), 0, n(2), n(3)); break;
    case 'wheel': api.wheel(n(1)); break;
    case 'key': api.key(n(1), n(2)); break;
    case 'char': api.char(n(1)); break;
    case 'pause': api.pause(); break;
    case 'frames': for (let i = 0; i < n(1); i++) api.frame(); break;
    case 'check': {
      const g = api.game;
      const fh = fnv(g.fb.px);
      const p1 = fnv(api.present(1)), p2 = fnv(api.present(2)), p3 = fnv(api.present(3));
      const c = api.cursor(2);
      const c2 = (fnv(c.px) ^ (c.w << 8) ^ c.h) >>> 0;
      const sfx = api.takeSfx();
      const ob = api.takeOutbox();
      out.push(`${hex(fh)} ${hex(p1)} ${hex(p2)} ${hex(p3)} ${hex(c2)} sfx=${sfx} typing=${api.typing() ? 1 : 0} | ${g.stateLine()} | ${ob.join(' || ')}`);
      break;
    }
    case 'dump': fs.writeFileSync(p[1], api.game.fb.px); break;
    default: throw new Error('bad line ' + line);
  }
}
process.stdout.write(out.join('\n') + '\n');
