// Bots that play Selection's real simulation headless, for the gates. They see what a player
// sees through the glass: every creature, its shape (legs, bulk, jaw), the water and the lamp.
//
//   node bots/bots.js                 write every trace to traces/ and print a summary
//   node bots/bots.js --summary       only the summary
'use strict';
const path = require('path');
const S = require('../web-js/sim.js');
const { Trace } = require('../../autopilot/gates/trace.js');

const T = (W) => Math.round((W.t / S.TICKS) * 10) / 10;
const LEVERS = ['lamp', 'beam', 'water'];
const MECHANICS = ['sight', 'refuge', 'jaw', 'cold', 'inherit'];

// ---- what a player reads off the glass ---------------------------------------------------------
function median(a) { if (!a.length) return 0; const b = a.slice().sort((p, q) => p - q); return b[b.length >> 1]; }
function look(W) {
  const xs = W.herd.map((g) => S.px(g.x));
  const hx = median(xs);
  const reach = median(W.herd.map((g) => S.reachG(g)));
  const bulk = median(W.herd.map((g) => g.bulk));
  const full = median(W.herd.map((g) => (g.e10 * 100) / S.maxE(g)));
  const st = W.stalkers.map((s) => ({ x: S.px(s.x), reach: S.reachS(s), jaw: s.jaw, hunting: s.state === 'hunt' }));
  const near = st.filter((s) => Math.abs(s.x - hx) < 90);
  const killers = st.filter((s) => !W.sw.jaw || s.jaw >= bulk);
  const nearKillers = near.filter((s) => !W.sw.jaw || s.jaw >= bulk);
  const sReach = st.reduce((m, s) => Math.max(m, s.reach), 0);
  const day = W.t / S.DAY;
  const def = W.def;
  const winterSoon = def.winter && day >= def.winter[0] - 3 && day < def.winter[1];
  const floodSoon = def.flood && day >= def.flood[0] - 4 && day < def.flood[1];
  return { hx, reach, bulk, full, st, near, killers, nearKillers, sReach, day, winterSoon, floodSoon };
}
// The water level whose deepest point a stalker can't stand in, but the herd can.

// ---- the bots ----------------------------------------------------------------------------------
// Each is a function (W, mem, tr, levers) called every step; it acts through the sim's controls
// and records each choice in the trace.
function idleBot() {}

function randomBot(W, mem, tr) {
  if (W.t < (mem.next || 0)) return;
  const r = W.rand;
  mem.next = W.t + 60 + (r() % 240);
  const pick = r() % 3;
  if (pick === 0) { const x = S.LEFT + (r() % (S.RIGHT - S.LEFT)); S.setLamp(W, x); tr.decision(T(W), { choice: 'lamp-random', lever: 'lamp', situation: 'random' }); }
  else if (pick === 1) { S.setBeam(W, r() & 1); tr.decision(T(W), { choice: `beam-${W.lamp.beam}`, lever: 'beam', situation: 'random' }); }
  else { S.setWater(W, r() % S.WATER_LEVELS); tr.decision(T(W), { choice: `water-${W.level}`, lever: 'water', situation: 'random' }); }
}

// One plan, the same in every scenario, with one beam and one water level: the lamp either
// follows the herd or is set once on it and left there (Henry won Big Jaws that way, 2026-12-04).
// One bot for each simple plan the three controls allow; the gate holds the best of them.
function fixedPlan(beam, water, park = false) {
  return function fixedBot(W, mem, tr) {
    if (!mem.set) {
      mem.set = true;
      S.setBeam(W, beam);
      if (water !== null) S.setWater(W, water);
      tr.decision(T(W), { choice: `plan-b${beam}-w${water}`, lever: 'beam', situation: 'start' });
    }
    if (park) {
      if (!mem.parked && W.t >= 30) { mem.parked = true; S.setLamp(W, look(W).hx); }
    } else if (W.t % 15 === 0) {
      const { hx } = look(W);
      S.setLamp(W, hx);
    }
  };
}

// The adapting bot reads the glass and the forecast of arrivals. It walls stalkers off with deep
// water when they're across the pool, leads the herd across (water down, lamp ahead) before a
// wave lands on its side, draws stalkers off with the light when they're among the herd, narrows
// the beam for winter, and moves the herd onto high ground before a flood.
function maxDepth(level) { return 2 + 4 * level; }
function wallLevel(reach) { for (let l = 0; l < S.WATER_LEVELS; l++) if (maxDepth(l) > reach + 1) return l; return S.WATER_LEVELS - 1; }
function pct(a, q) { if (!a.length) return 0; const b = a.slice().sort((p, r) => p - r); return b[Math.min(b.length - 1, Math.floor(b.length * q))]; }
function goodBot(W, mem, tr, levers) {
  const has = (l) => levers.includes(l);
  if (W.t % 15 !== 0) return;
  const L = look(W);
  const side = (x) => (x < 200 ? 0 : 1);
  const herdSide = side(L.hx);
  const def = W.def;
  const pending = def.stalkers.filter((s, i) => !W.spawned[i]);
  const soon = pending.filter((s) => s.day - L.day <= 2.5).filter((s) => !W.sw.jaw || s.jaw[1] >= L.bulk);
  const hereK = L.killers.filter((s) => side(s.x) === herdSide);
  const thereK = L.killers.filter((s) => side(s.x) !== herdSide);
  const soonHere = soon.filter((s) => s.from === herdSide);
  const reachAll = Math.max(L.sReach, ...soon.map((s) => 3 + 2 * s.legs[1]), 0);
  const reaches = W.herd.map((g) => S.reachG(g));
  const tallReach = pct(reaches, 0.6);
  const tall = tallReach > L.sReach + 2;
  // what's coming that only a trait can answer
  const bigJawsAhead = pending.some((s) => s.jaw[0] >= 6) ;
  const winterAhead = def.winter && L.day < def.winter[0];
  let mode, lampX = L.hx, beam = W.lamp.beam, water = W.level;
  // the dim beam hides the herd only if stalkers hunt by the light; otherwise feed them well
  const hide = W.sw.sight ? 0 : 1;
  const shelf = def.terrain === 'shelf';
  const lead = (to) => (L.full < 30 ? L.hx : to > L.hx ? Math.min(to, L.hx + 40) : Math.max(to, L.hx - 40));
  if (L.floodSoon && shelf && thereK.length && herdSide === 0) {
    mode = 'wall'; water = wallLevel(reachAll); beam = 1;   // starve them out before crossing
  } else if (L.floodSoon && shelf) {
    const onShelf = W.herd.filter((g) => S.px(g.x) >= 300).length;
    if (onShelf * 3 < W.herd.length * 2) { mode = 'cross-shelf'; lampX = lead(350); water = 0; beam = 1; }
    else { mode = 'shelf'; lampX = 350; beam = 1; if (!W.flooding) water = thereK.length ? wallLevel(reachAll) : 2; }
  } else if (hereK.length && L.killers.every((s) => s.jaw <= L.bulk + 1) && !bigJawsAhead) {
    // small jaws: feed rich and bright so the bigger ones breed; they shrug the bites off
    mode = 'outgrow'; beam = 1;
  } else if (hereK.length && thereK.length || (hereK.length && tall)) {
    // among stalkers: stand where they can't, keep the light dim
    mode = 'refuge'; beam = hide;
    lampX = herdSide ? 272 : 128;   // feed them beside the deep water
    water = wallLevel(L.sReach);
    if (S.WATER_LEVELS - 1 > water && maxDepth(water) <= L.sReach + 3) water++;
  } else if (soonHere.length && !hereK.length && !thereK.length && !bigJawsAhead) {
    mode = 'cross'; lampX = lead(herdSide ? 80 : 320); water = 0; beam = 1;
  } else if (thereK.length && !hereK.length) {
    mode = 'wall'; water = wallLevel(reachAll); beam = 1;
  } else if (hereK.length) {
    const near = hereK.filter((s) => Math.abs(s.x - L.hx) < 90);
    if (near.length && L.full > 35 && W.sw.sight) {
      mode = 'lure';
      const sx = median(near.map((s) => s.x));
      const dir = sx >= L.hx ? 1 : -1;
      lampX = Math.max(S.LEFT, Math.min(S.RIGHT, sx + dir * 70));
      if (Math.abs(lampX - L.hx) < 60) lampX = L.hx - dir * 100;
    } else mode = 'feed-wary';
    beam = hide;
  } else if (bigJawsAhead) {
    // breed legs: light on the far bank, water just deep enough that only the taller ones wade
    // across to it; once most are over and fed, do it again the other way, a little deeper
    mode = 'breed-legs';
    if (mem.breedTo === undefined) { mem.breedTo = herdSide ? 0 : 1; mem.breedLevel = 2; }
    const over = W.herd.filter((g) => side(S.px(g.x)) === mem.breedTo);
    const overFull = median(over.map((g) => (g.e10 * 100) / S.maxE(g)));
    if (over.length * 10 >= W.herd.length * 7 && overFull > 60 && L.day < 4) {
      mem.breedTo = 1 - mem.breedTo;
      mem.breedLevel = Math.min(S.WATER_LEVELS - 1, mem.breedLevel + 1);
    }
    water = mem.breedLevel;
    beam = 1;
    const stay = W.herd.filter((g) => side(S.px(g.x)) !== mem.breedTo);
    const edge = mem.breedTo ? 132 : 268, far = mem.breedTo ? 270 : 130;
    const stayX = median(stay.map((g) => S.px(g.x)));
    if (L.full < 35 && stay.length > over.length) { lampX = L.hx; mode = 'breed-legs:feed'; }
    else if (stay.length > over.length && Math.abs(stayX - edge) > 30) { lampX = lead(edge); mode = 'breed-legs:to-edge'; }
    else { lampX = over.length >= 3 ? Math.max(far - 20, Math.min(far + 20, median(over.map((g) => S.px(g.x))))) : far; mode = `breed-legs:across-${mem.breedTo}`; }
  } else if (winterAhead || W.winter) {
    mode = 'breed-bulk'; beam = 1; water = Math.min(water, 3);
  } else {
    mode = 'feed'; beam = 1;
  }
  const situation = `${def.id}:${mode}:${W.winter ? 'winter' : W.flooding ? 'flood' : 'plain'}:${tall ? 'tall' : 'short'}`;
  const arrived = W.spawned.filter(Boolean).length;
  const fresh = arrived !== (mem.arrived || 0);
  mem.arrived = arrived;
  if (has('lamp')) {
    if (mode !== mem.mode || fresh) tr.decision(T(W), { choice: `lamp-${mode}`, lever: 'lamp', situation });
    else if (Math.abs(lampX - W.lamp.target) > 8) tr.decision(T(W), { choice: 'lamp-follow', lever: 'lamp', situation, forced: true });
    S.setLamp(W, lampX);
  }
  mem.mode = mode;
  // a plan playing out with nothing to adjust: the player watches the line change
  mem.watching = ['feed', 'outgrow', 'wall', 'breed-bulk', 'shelf', 'refuge'].includes(mode);
  if (has('beam') && beam !== W.lamp.beam) { S.setBeam(W, beam); tr.decision(T(W), { choice: `beam-${beam ? 'narrow' : 'wide'}`, lever: 'beam', situation }); }
  if (has('water') && water !== W.level) { S.setWater(W, water); tr.decision(T(W), { choice: `water-${water}`, lever: 'water', situation }); }
}

// Plays the guided first minute as it teaches (move the lamp onto the herd), then plays on.
function newcomerBot(W, mem, tr, levers) {
  if (W.scenarioIndex === 0 && !mem.taught) {
    mem.read = (mem.read || 0) + 1;
    if (mem.read < 90) return; // reading the screen
    const { hx } = look(W);
    S.setLamp(W, hx);
    tr.decision(T(W), { choice: 'lamp-onto-herd', lever: 'lamp', situation: 'teach' });
    mem.taught = true;
    return;
  }
  goodBot(W, mem, tr, levers);
}

const FIXED = {
  'fixed-wide': fixedPlan(0, null), 'fixed-narrow': fixedPlan(1, null),
  'fixed-wide-deep': fixedPlan(0, 6), 'fixed-narrow-deep': fixedPlan(1, 6),
  'fixed-wide-dry': fixedPlan(0, 0), 'fixed-narrow-dry': fixedPlan(1, 0),
  'fixed-once-wide': fixedPlan(0, null, true), 'fixed-once-narrow': fixedPlan(1, null, true),
  'fixed-once-wide-deep': fixedPlan(0, 6, true), 'fixed-once-narrow-deep': fixedPlan(1, 6, true),
  'fixed-once-wide-dry': fixedPlan(0, 0, true), 'fixed-once-narrow-dry': fixedPlan(1, 0, true),
};
const BOTS = { idle: idleBot, random: randomBot, ...FIXED, good: goodBot, adaptive: goodBot, newcomer: newcomerBot };

// ---- one game --------------------------------------------------------------------------------
function play(bot, scenario, seed, { leversOff = [], mechanicsOff = [] } = {}) {
  const switches = {};
  for (const m of mechanicsOff) switches[m] = false;
  const W = S.create(scenario, seed, switches);
  const tr = new Trace({ game: 'selection', bot, seed, scenario: S.SCENARIOS[scenario].id, levers_off: leversOff, mechanics_off: mechanicsOff });
  const levers = LEVERS.filter((l) => !leversOff.includes(l));
  const mem = {};
  const seen = new Set();
  let core = false;
  const rule = (name) => { if (!seen.has('r:' + name)) { seen.add('r:' + name); tr.rule(T(W), name); } };
  const mech = (name) => { const k = 'm:' + name + ':' + (W.t >> 5); if (!seen.has(k)) { seen.add(k); tr.mechanic(T(W), name); } };
  let grew = false, watching = false;
  while (!W.over) {
    // The page holds the world still in the guided minute until the lamp first moves.
    if (bot === 'newcomer' && scenario === 0) W.hold = !mem.taught;
    BOTS[bot](W, mem, tr, levers);
    if (!!mem.watching !== watching) { watching = !!mem.watching; tr.watch(T(W), watching ? 'start' : 'end'); }
    S.step(W);
    if (!grew && !W.hold) {
      for (const g of W.herd) if (g.eating) { grew = true; rule('light-grows-food'); break; }
    }
    for (const e of S.takeEvents(W)) {
      if (e.k === 'birth') { rule('young-like-parents'); if (e.gen >= 2) mech('inherit'); }
      if (e.k === 'spot') { rule('stalkers-hunt'); mech('sight'); if (!core) { core = true; tr.core(T(W)); } }
      if (e.k === 'block') mech('jaw');
      if (e.k === 'refuge') mech('refuge');
      if (e.k === 'death' && e.cause === 'frozen') mech('cold');
    }
  }
  if (watching) tr.watch(T(W), 'end');
  const outcome = W.over === 'win' ? 'win' : 'loss';
  const tl = S.traits(W);
  tr.result(T(W), outcome, { score: W.herd.length, why: W.why, gen: W.maxGen, deaths: W.deaths,
    legs: +S.meanOf(W.herd, 'legs').toFixed(2), bulk: +S.meanOf(W.herd, 'bulk').toFixed(2), stalkers: W.stalkers.length, stalkJaw: tl.stalkJaw });
  return { tr, W };
}

module.exports = { play, BOTS, LEVERS, MECHANICS, look };

// ---- all the traces the gates read -----------------------------------------------------------
if (require.main === module) {
  const summaryOnly = process.argv.includes('--summary');
  const only = process.argv.find((a) => a.startsWith('--bots='));
  const out = path.join(__dirname, '..', 'traces');
  const fs = require('fs');
  if (!summaryOnly) { fs.rmSync(out, { recursive: true, force: true }); fs.mkdirSync(out, { recursive: true }); }
  const SEEDS = +(process.env.SEEDS || 16);
  const runs = [];
  const add = (bot, opts = {}) => {
    for (let sc = 0; sc < S.SCENARIOS.length; sc++) for (let seed = 1; seed <= SEEDS; seed++) runs.push({ bot, sc, seed, opts });
  };
  const bots = only ? only.slice(7).split(',') : ['idle', 'random', ...Object.keys(FIXED), 'good', 'adaptive', 'newcomer'];
  for (const bot of bots) add(bot);
  if (!only || process.argv.includes('--switches')) {
    for (const l of LEVERS) add('good', { leversOff: [l] });
    for (const m of MECHANICS) add('good', { mechanicsOff: [m] });
  }
  const table = {};
  for (const r of runs) {
    if (r.bot === 'newcomer' && r.sc > 0) continue;
    const { tr, W } = play(r.bot, r.sc, r.seed, r.opts);
    const label = r.bot + (r.opts.leversOff ? ' -' + r.opts.leversOff.join(',') : '') + (r.opts.mechanicsOff ? ' ~' + r.opts.mechanicsOff.join(',') : '');
    const row = (table[label] ||= S.SCENARIOS.map(() => ({ win: 0, n: 0, score: 0, ext: 0, legs: 0, bulk: 0 })));
    const c = row[r.sc];
    c.n++; c.score += W.herd.length;
    if (W.over === 'win') c.win++;
    if (W.why === 'extinct') c.ext++;
    c.legs += S.meanOf(W.herd, 'legs'); c.bulk += S.meanOf(W.herd, 'bulk');
    if (!summaryOnly) tr.save(path.join(out, `${label.replace(/[ ,~]+/g, '_')}-${S.SCENARIOS[r.sc].id}-${r.seed}.jsonl`));
  }
  console.log(''.padEnd(24), S.SCENARIOS.map((s) => s.id.padEnd(22)).join(''));
  for (const [label, row] of Object.entries(table)) {
    console.log(label.padEnd(24), row.map((c) => (c.n ? `${c.win}/${c.n} x${c.ext} s${Math.round(c.score / c.n)} L${(c.legs / c.n).toFixed(1)} B${(c.bulk / c.n).toFixed(1)}` : '-').padEnd(22)).join(''));
  }
}
