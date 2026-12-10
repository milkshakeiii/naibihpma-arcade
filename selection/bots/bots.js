// Bots that play Selection's real simulation headless, for the gates. Before each season a bot
// lays out the floor (at most three slots changed), then the season runs with no input, as it
// does for the player.
//
//   node bots/bots.js                 write every trace to traces/ and print a summary
//   node bots/bots.js --summary       only the summary
//   node bots/bots.js --part=0/2      run every other game (for two processes at once)
//   node bots/bots.js --scenarios=4 --keep   replay one scenario's games, keeping the rest
'use strict';
const path = require('path');
const S = require('../web-js/sim.js');
const { Trace } = require('../../autopilot/gates/trace.js');

const LEVERS = ['plot', 'pool', 'tall'];
const MECHANICS = ['wade', 'jaw', 'cold', 'inherit', 'reach', 'water', 'reeds', 'drink'];
const KIND_OF = { plot: S.PLOT, rock: S.ROCK, pool: S.POOL, tall: S.TALL };
const LETTER = { plot: 'P', rock: 'R', pool: 'W', tall: 'T' };
// Seconds a player spends laying out a season, for the trace's clock: the season itself is
// timed by the simulation.
const LAYOUT_S = 8;
// How many seasons the adapting bot plays ahead on a copy of the tank.
const HORIZON = +(process.env.HORIZON || 2);

// Simple layouts, one letter a slot: plots (P), tall stalks (T), rocks (R), pools (W), bare floor (.).
const ARCH = ['PPPPPPPP', 'P.P.P.P.', 'PPWPPWPP', 'WPPPPPPW', 'PWPWPWPW', 'PPPWWPPP', 'PWPPPPWP', 'WWPPPPWW',
  'PPPPPPWW', 'WWPPPPPP', 'PWPPWPPW', 'PPP..PPP',
  'TTTTTTTT', 'PWTTTTWP', 'TWTTTTWT', 'TTPPPPTT', 'PPTTTTPP', 'PWPTTPWP', 'TWPPPPWT', 'PTWPPWTP', 'PPWTTWPP', 'TWTWTWTW',
  'WWWPPPPP', 'PPPPPWWW', 'WWWWPPPP', 'PPPPWWWW', 'WWPPPPPW', 'WWTTTTWW', 'WWWTTTTT'];

function runSeason(W) { S.begin(W); while (W.phase === 'run' && !W.over) S.step(W); }

// What a season is about, as a player reads it off the forecast.
function seasonKey(def, i) {
  const s = def.seasons[i];
  if (!s) return 'end';
  const lines = (s.stalkers || []).map((a) => `${a.line}${a.from ? 'R' : 'L'}`).join('+');
  return s.kind + (lines ? '+' + lines : '');
}

// ---- the bots ----------------------------------------------------------------------------------
// Each returns the layout it wants this season (a string); the harness applies it within the
// change budget.
function idleBot(W) { return S.layoutString(W.layout); }

function randomBot(W) {
  const L = W.layout.slice();
  for (let k = 0; k < S.CHANGES; k++) L[S.rnd(W) % S.SLOTS] = [S.EMPTY, S.PLOT, S.POOL, S.TALL][S.rnd(W) % 4];
  return S.layoutString(L);
}

// One layout, aimed at from the start and then left alone.
function fixedPlan(target) { return () => target; }

// Looks ahead: for each simple layout (and the one in place), plays this season and the next on a
// copy of the tank with fresh dice, and keeps the one that leaves the most alive. It sees what a
// player sees: the herd, the floor and the forecast.
function adaptiveBot(W, mem, levers) {
  const allowed = (s) => Array.from(s).every((c, i) => c === '.' || W.layout[i] === S.parseLayout(c)[0] || LEVERS.some((l) => levers.includes(l) && LETTER[l] === c));
  const here = S.layoutString(W.layout);
  const seen = new Set();
  let best = here, bv = -1e9;
  for (const c of [here, ...ARCH]) {
    if (!allowed(c)) continue;
    const X0 = S.clone(W);
    S.applyLayout(X0, c);
    const reached = S.layoutString(X0.layout);
    if (seen.has(reached)) continue;
    seen.add(reached);
    let v = 0;
    for (let r = 0; r < 2; r++) {
      const X = S.clone(W);
      X.rs = (W.rs ^ (0x9e3779b9 * (r + 1 + W.season * 7))) >>> 0 || 1;
      for (let h = 0; h < HORIZON && !X.over; h++) { S.applyLayout(X, c); runSeason(X); }
      v += X.why === 'extinct' ? -50 : X.herd.length;
    }
    if (v > bv) { bv = v; best = reached; }
  }
  return best;
}

// Plays the guided first season as it teaches (a plot where the arrow points), then plays on.
function newcomerBot(W, mem, levers) {
  if (W.scenarioIndex === 0 && W.season === 0) return 'PP.P.P..';
  if (W.scenarioIndex === 0 && W.season === 1) return 'PP.P.PW.';
  return adaptiveBot(W, mem, levers);
}

const FIXED = {};
for (const a of ARCH) FIXED[`fixed-once-${a.replace(/\./g, '_')}`] = fixedPlan(a);
const BOTS = { idle: idleBot, random: randomBot, ...FIXED, adaptive: adaptiveBot, newcomer: newcomerBot };

// ---- one game --------------------------------------------------------------------------------
function play(bot, scenario, seed, { leversOff = [], mechanicsOff = [] } = {}) {
  const switches = {};
  for (const m of mechanicsOff) switches[m] = false;
  const W = S.create(scenario, seed, switches);
  const def = W.def;
  const tr = new Trace({ game: 'selection', bot, seed, scenario: def.id, levers_off: leversOff, mechanics_off: mechanicsOff });
  const levers = LEVERS.filter((l) => !leversOff.includes(l));
  const mem = {};
  const seen = new Set();
  let core = false;
  let laid = 0;   // layout phases so far
  const T = () => Math.round(((W.t / S.TICKS) + laid * LAYOUT_S) * 10) / 10;
  const rule = (name) => { if (!seen.has('r:' + name)) { seen.add('r:' + name); tr.rule(T(), name); } };
  const mech = (name) => { const k = 'm:' + name + ':' + (W.t >> 6); if (!seen.has(k)) { seen.add(k); tr.mechanic(T(), name); } };
  const plan = [];
  while (!W.over) {
    // the layout phase: read the forecast and the herd, change up to three slots
    const t0 = T();
    const before = W.layout.slice();
    let want = BOTS[bot](W, mem, levers);
    // a lever taken away: those slots can't be placed
    want = Array.from(want).map((c, i) => (LEVERS.some((l) => !levers.includes(l) && LETTER[l] === c) && before[i] !== S.parseLayout(c)[0] ? '.PRWT'[before[i]] : c)).join('');
    S.applyLayout(W, want);
    const situation = `${def.id}:${seasonKey(def, W.season)}>${seasonKey(def, W.season + 1)}`;
    // one decision per kind of feature placed this season (where the plots go, where the pools go)
    const placed = {};
    for (let i = 0; i < S.SLOTS; i++) {
      if (W.layout[i] === before[i]) continue;
      (placed[S.KINDS[W.layout[i]]] ||= []).push(i);
    }
    let n = 0;
    for (const [kind, slots] of Object.entries(placed)) {
      n++;
      tr.decision(t0 + n * 2, { choice: `${kind}@${slots.join('')}`, lever: kind === 'empty' ? 'clear' : kind, situation });
    }
    if (!n) tr.decision(t0 + 2, { choice: 'keep', lever: 'keep', situation });
    plan.push(S.layoutString(W.layout));
    laid++;
    // the season: nothing to do but watch
    tr.watch(T(), 'start');
    S.begin(W);
    while (W.phase === 'run' && !W.over) {
      S.step(W);
      for (const e of S.takeEvents(W)) {
        if (e.k === 'birth') { rule('young-like-parents'); if (e.gen >= 2) mech('inherit'); if (!core) { core = true; tr.core(T()); } }
        if (e.k === 'spot') rule('stalkers-hunt');
        if (e.k === 'hide') mech('hide');
        if (e.k === 'block') mech('jaw');
        if (e.k === 'refuge') mech('wade');
        if (e.k === 'death' && e.cause === 'frozen') mech('cold');
        if (e.k === 'stretch') mech('reach');
        if (e.k === 'dry' || e.k === 'soak') mech('water');
        if (e.k === 'reed') mech('reeds');
        if (e.k === 'drink') mech('drink');
      }
      for (const g of W.herd) if (g.eating && !seen.has('r:plots-grow-food')) rule('plots-grow-food');
    }
    tr.watch(T(), 'end');
  }
  const outcome = W.over === 'win' ? 'win' : 'loss';
  tr.result(T(), outcome, { score: W.herd.length, why: W.why, gen: W.maxGen, deaths: W.deaths, plan: plan.join('>'),
    legs: +S.meanOf(W.herd, 'legs').toFixed(2), size: +S.meanOf(W.herd, 'size').toFixed(2), stalkers: W.stalkers.length });
  return { tr, W, plan };
}

module.exports = { play, BOTS, LEVERS, MECHANICS, ARCH };

// ---- all the traces the gates read -----------------------------------------------------------
if (require.main === module) {
  const summaryOnly = process.argv.includes('--summary');
  const only = process.argv.find((a) => a.startsWith('--bots='));
  const part = (process.argv.find((a) => a.startsWith('--part=')) || '--part=0/1').slice(7).split('/').map(Number);
  const out = path.join(__dirname, '..', 'traces');
  const fs = require('fs');
  if (!summaryOnly && part[0] === 0 && !process.argv.includes('--keep')) { fs.rmSync(out, { recursive: true, force: true }); }
  fs.mkdirSync(out, { recursive: true });
  const SEEDS = +(process.env.SEEDS || 12);
  // --scenarios=4 replays only those scenarios (with --keep, the others' traces stay)
  const scArg = process.argv.find((a) => a.startsWith('--scenarios='));
  const onlySc = scArg ? scArg.slice(12).split(',').map(Number) : null;
  const runs = [];
  const add = (bot, opts = {}, seeds = SEEDS) => {
    for (let sc = 0; sc < S.SCENARIOS.length; sc++) if (!onlySc || onlySc.includes(sc)) for (let seed = 1; seed <= seeds; seed++) runs.push({ bot, sc, seed, opts });
  };
  const bots = only ? only.slice(7).split(',') : ['idle', 'random', ...Object.keys(FIXED), 'adaptive', 'newcomer'];
  for (const bot of bots) add(bot);
  if (!only || process.argv.includes('--switches')) {
    for (const l of LEVERS) add('adaptive', { leversOff: [l] });
    for (const m of MECHANICS) add('adaptive', { mechanicsOff: [m] });
  }
  const table = {};
  runs.forEach((r, k) => {
    if (k % part[1] !== part[0]) return;
    if (r.bot === 'newcomer' && r.sc > 0) return;
    const { tr, W } = play(r.bot, r.sc, r.seed, r.opts);
    const label = r.bot + (r.opts.leversOff ? ' -' + r.opts.leversOff.join(',') : '') + (r.opts.mechanicsOff ? ' ~' + r.opts.mechanicsOff.join(',') : '');
    const row = (table[label] ||= S.SCENARIOS.map(() => ({ win: 0, n: 0, score: 0, ext: 0, legs: 0, size: 0 })));
    const c = row[r.sc];
    c.n++; c.score += W.herd.length;
    if (W.over === 'win') c.win++;
    if (W.why === 'extinct') c.ext++;
    c.legs += S.meanOf(W.herd, 'legs'); c.size += S.meanOf(W.herd, 'size');
    if (!summaryOnly) {
      const file = (lab) => path.join(out, `${lab.replace(/[ ,~]+/g, '_')}-${S.SCENARIOS[r.sc].id}-${r.seed}.jsonl`);
      tr.save(file(label));
      // the adapting bot is also the "good" bot the lever and mechanic checks compare against
      if (r.bot === 'adaptive') {
        tr.events[0].bot = 'good';
        tr.save(file(label.replace(/^adaptive/, 'good')));
      }
    }
  });
  console.log(''.padEnd(30), S.SCENARIOS.map((s) => s.id.padEnd(20)).join(''));
  for (const [label, row] of Object.entries(table)) {
    console.log(label.padEnd(30), row.map((c) => (c.n ? `${c.win}/${c.n} x${c.ext} s${Math.round(c.score / c.n)} L${(c.legs / c.n).toFixed(1)} Z${(c.size / c.n).toFixed(1)}` : '-').padEnd(20)).join(''));
  }
}
