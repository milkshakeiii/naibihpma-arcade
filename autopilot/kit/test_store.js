// node autopilot/kit/test_store.js : the store saves to the artifact store first, falls back to
// browser storage, batches the play log, and refuses unknown feedback kinds.
const assert = require('assert');
const path = require('path');

async function withRoot(root, fn) {
  const saved = {};
  for (const k of Object.keys(root)) { saved[k] = globalThis[k]; globalThis[k] = root[k]; }
  delete require.cache[path.join(__dirname, 'store.js')];
  try { await fn(require('./store.js')); } finally { for (const k of Object.keys(root)) globalThis[k] = saved[k]; }
}

(async () => {
  // 1. With an artifact store.
  const docs = new Map();
  const db = { doc: (p) => ({ set: async (b) => { docs.set(p, b); } }) };
  await withRoot({ claude: { use: async () => db } }, async (S) => {
    const s = S.create({ game: 'g', build: 'b1' });
    assert.strictEqual(await s.feedback({ kind: 'keep' }), true);
    for (let i = 0; i < 205; i++) s.play({ t: i, what: 'x' });
    await new Promise((r) => setTimeout(r, 10));
    await s.flush();
    const fb = [...docs].filter(([k]) => k.startsWith('feedback/'));
    const plays = [...docs].filter(([k]) => k.startsWith('plays/')).map(([, v]) => v);
    assert.strictEqual(fb.length, 1);
    assert.strictEqual(fb[0][1].game, 'g');
    assert.strictEqual(plays.length, 2);
    assert.deepStrictEqual(plays.map((p) => p.events.length).sort((a, b) => a - b), [5, 200]);
    await assert.rejects(s.feedback({ kind: 'love' }));
  });

  // 2. Without a store or a server: kept in browser storage, reported as not saved.
  const ls = new Map();
  const localStorage = { getItem: (k) => ls.get(k) || null, setItem: (k, v) => ls.set(k, v) };
  await withRoot({ claude: undefined, localStorage, location: { protocol: 'file:' } }, async (S) => {
    let failed = null;
    const s = S.create({ game: 'g', onFail: (b) => { failed = b; } });
    assert.strictEqual(await s.feedback({ kind: 'note', text: 'hi' }), false);
    assert.strictEqual(failed.text, 'hi');
    assert.strictEqual(JSON.parse(ls.get('arcade-g')).length, 1);
  });
  console.log('store.js: ok');
})().catch((e) => { console.error(e); process.exit(1); });
