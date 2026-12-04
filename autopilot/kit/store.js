// Where a demo page saves Henry's feedback and its play log, so the next autopilot run can read
// them. Include it in a game's page before the game's shell (the page build inlines it).
//
//   const store = ArcadeStore.create({ game: 'echo-raid', build: 'echo-raid 3f2a1c0' });
//   store.feedback({ kind: 'keep' });                    // keep | change | drop | note (+ text)
//   store.play({ t: 12.4, what: 'run', run: 2, role: 'decoy' });  // one event of the play log
//   store.flush();                                       // at a natural break (a level ends)
//
// It tries, in order:
//   1. the artifact's store (when the page is published as an artifact that declares db):
//      feedback/<id> one document per entry; plays/<session>-<n> one document per batch
//   2. the local demo server (scripts/demo_server.py), which appends to <game>/feedback.jsonl
//   3. the browser's own storage, so nothing is lost; the game shows NOT SAVED for feedback
// The play log is what the deepen lane reads to aim new content at the plan Henry wins with:
// log his decisions and outcomes (choices, builds, results), never keystrokes.
(function (root) {
  const BATCH = 200;  // play events per document; keeps the store well under its document cap

  function create({ game, build, onFail } = {}) {
    if (!game) throw new Error('ArcadeStore needs the game id');
    const session = new Date().toISOString().replace(/[^0-9]/g, '').slice(0, 14) + '-' + Math.random().toString(36).slice(2, 6);
    let batchNo = 0;
    let pending = [];
    const db = (root.claude && typeof root.claude.use === 'function')
      ? root.claude.use('db').catch(() => null)
      : Promise.resolve(null);

    async function toStore(path, body) {
      const d = await db;
      if (!d) return false;
      try { await d.doc(path).set(body); return true; } catch (e) {
        if (e && e.code === 'unavailable') {
          await new Promise((r) => setTimeout(r, 500 + Math.random() * 800));
          try { await d.doc(path).set(body); return true; } catch (_) {}
        }
        return false;
      }
    }
    async function toServer(body) {
      if (typeof fetch !== 'function' || !root.location || !/^https?:$/.test(root.location.protocol)) return false;
      try { const r = await fetch('/feedback', { method: 'POST', body: JSON.stringify(body) }); return r.ok; } catch (_) { return false; }
    }
    function toBrowser(body) {
      try {
        const k = 'arcade-' + game;
        const kept = JSON.parse(root.localStorage.getItem(k) || '[]');
        kept.push(body);
        root.localStorage.setItem(k, JSON.stringify(kept.slice(-500)));
      } catch (_) {}
    }
    const id = () => new Date().toISOString().replace(/[^0-9]/g, '') + '-' + Math.random().toString(36).slice(2, 8);

    async function save(path, body) {
      if (await toStore(path, body)) return true;
      if (await toServer(body)) return true;
      toBrowser(body);
      return false;
    }

    return {
      session,
      // Feedback from the in-game bar. Resolves true when it reached the store or the server.
      async feedback(entry) {
        if (!['keep', 'change', 'drop', 'note'].includes(entry.kind)) throw new Error('kind must be keep, change, drop or note');
        const body = { ...entry, game, build, session, at: new Date().toISOString() };
        const ok = await save('feedback/' + id(), body);
        if (!ok && onFail) onFail(body);
        return ok;
      },
      play(event) {
        pending.push(event);
        if (pending.length >= BATCH) this.flush();
      },
      async flush() {
        if (!pending.length) return true;
        const events = pending;
        pending = [];
        const body = { kind: 'play', game, build, session, batch: batchNo, at: new Date().toISOString(), events };
        return save(`plays/${session}-${batchNo++}`, body);
      },
    };
  }

  const api = { create };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.ArcadeStore = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
