// Write a bot's game as a gate trace (JSON Lines; the format is in README.md).
// Works in Node (bots run headless there) and in a page (the guided-minute test).
//
//   const { Trace } = require('../../autopilot/gates/trace.js');
//   const tr = new Trace({ game: 'lost-wing', bot: 'adaptive', seed: 3, scenario: 'sortie-4' });
//   tr.decision(t, { choice: 'lance@nose', lever: 'fit', situation: 'gunboats' });
//   tr.mechanic(t, 'armor-bounce');
//   tr.result(t, 'win', { score: 120, build: 'lance+spread' });
//   tr.save('traces/adaptive-3-sortie-4.jsonl');   // Node only
//
// Times are seconds of play (ticks / 15), not wall-clock time.
(function (root) {
  class Trace {
    constructor(header) {
      if (!header || !header.game || !header.bot) throw new Error('a trace needs game and bot');
      this.events = [{ type: 'game', levers_off: [], mechanics_off: [], ...header }];
      this.done = false;
    }
    push(ev) {
      if (this.done) throw new Error('trace already has its result');
      this.events.push(ev);
      return this;
    }
    // A choice. forced: true when there was only one sensible option (it doesn't count as a
    // real decision). situation: a short key for the kind of moment, used to spot repeats.
    decision(t, { choice, lever, situation, forced = false, options } = {}) {
      return this.push({ type: 'decision', t, choice, lever, situation, forced, options });
    }
    // A mechanic doing something visible (a shot bouncing off plate, a lantern lighting).
    mechanic(t, name) { return this.push({ type: 'mechanic', t, name }); }
    // A rule the player meets for the first time, and the moment the core idea is happening.
    rule(t, name) { return this.push({ type: 'rule', t, name }); }
    core(t) { return this.push({ type: 'core', t }); }
    // A stretch where the player watches (a fight running, a plan executing).
    watch(t, edge) { return this.push({ type: 'phase', t, name: 'watch', edge }); }
    result(t, outcome, extra = {}) {
      if (!['win', 'loss', 'timeout'].includes(outcome)) throw new Error('outcome must be win, loss or timeout');
      this.push({ type: 'result', t, outcome, ...extra });
      this.done = true;
      return this;
    }
    text() { return this.events.map((e) => JSON.stringify(e)).join('\n') + '\n'; }
    save(path) {
      const fs = require('fs');
      const p = require('path');
      fs.mkdirSync(p.dirname(path), { recursive: true });
      fs.writeFileSync(path, this.text());
    }
  }
  if (typeof module !== 'undefined' && module.exports) module.exports = { Trace };
  else root.Trace = Trace;
})(typeof globalThis !== 'undefined' ? globalThis : this);
