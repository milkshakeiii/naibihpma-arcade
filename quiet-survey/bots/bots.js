// Bots that play Quiet Survey's real simulation headless, for the gates.
// They see only what a player sees: the map (planets, star, station), the job, and what they've
// heard of the hunters (W.known), never the hunters themselves.
//
//   node bots/bots.js                 write every trace to traces/ and print a summary
//   node bots/bots.js --summary       only the summary
'use strict';
const path = require('path');
const S = require('../web-js/sim.js');
const { Trace } = require('../../autopilot/gates/trace.js');

const { SUB, TICKS } = S;
const T = (W) => Math.round((W.t / TICKS) * 10) / 10;

// ---- what a player can read off the screen ----------------------------------------------------
function youPx(W) { return [S.px(W.you.x), S.px(W.you.y)]; }
function goal(W) {
  const j = W.job;
  if (!j) return null;
  if (j.kind === 'deliver') return { x: j.to[0], y: j.to[1], what: 'deliver' };
  if (j.crew) return { x: S.STATION.x, y: S.STATION.y, what: 'home' };
  if (j.found) return { x: j.wreck[0], y: j.wreck[1], what: 'wreck' };
  return { x: j.beacon[0], y: j.beacon[1], what: 'beacon' };
}
// Hunters heard in the last `secs` seconds, with where they were.
function threats(W, secs) {
  return W.known
    .map((k, i) => ({ i, x: S.px(k.x), y: S.px(k.y), age: (W.t - k.t) / TICKS, mode: k.mode, now: k.now, ring: S.px(k.ring) }))
    .filter((k) => k.age <= secs);
}
function distToSegment(px_, py, ax, ay, bx, by) {
  const dx = bx - ax, dy = by - ay;
  const len2 = dx * dx + dy * dy || 1;
  let t = ((px_ - ax) * dx + (py - ay) * dy) / len2;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(ax + t * dx - px_, ay + t * dy - py);
}
function travelTicks(d, level) {
  return Math.ceil((d * SUB) / S.SPEED[level]) + 14;
}
function deadlineLeft(W) { return W.job && W.job.left > 0 ? W.job.left : Infinity; }
// For a rescue, the time left has to cover the rest of the trip home too.
function remainingTrip(W, g) {
  const [x, y] = youPx(W);
  let d = Math.hypot(g.x - x, g.y - y);
  if (W.job.kind === 'rescue' && g.what !== 'home') d += Math.hypot(S.STATION.x - g.x, S.STATION.y - g.y) + (g.what === 'beacon' ? 40 : 0);
  return d;
}

// ---- the bots ------------------------------------------------------------------------------
// Each bot is a function (W, mem, tr, levers) called every tick; it acts by calling the sim's
// commands and records each choice in the trace.

function idleBot() {}

function randomBot(W, mem, tr) {
  if (W.t < (mem.next || 0)) return;
  const r = W.rand;
  mem.next = W.t + 30 + (r() % 90);
  const pick = r() % 5;
  const g = goal(W);
  const level = 1 + (r() % 3);
  if (pick === 0 && g) { S.plot(W, g.x, g.y, level); tr.decision(T(W), { choice: `goal-l${level}`, lever: 'speed', situation: 'random' }); }
  else if (pick === 1) { S.plot(W, 10 + (r() % 380), 20 + (r() % 250), level); tr.decision(T(W), { choice: `wander-l${level}`, lever: 'evade', situation: 'random' }); }
  else if (pick === 2) { S.ping(W); tr.decision(T(W), { choice: 'ping', lever: 'ping', situation: 'random' }); }
  else if (pick === 3) { S.drift(W); tr.decision(T(W), { choice: 'drift', lever: 'evade', situation: 'random' }); }
}

// One plan for every shift, at one speed: straight to wherever the job says, ping on arriving
// at a beacon, never react to hunters. One bot per speed (fixed-creep, fixed-cruise, fixed-flank):
// the gate holds the best of them to its bar.
function fixedPlan(level) {
  return function fixedBot(W, mem, tr) {
    const g = goal(W);
    if (!g) return;
    const key = `${W.jobIndex}:${g.what}`;
    if (mem.key !== key) {
      mem.key = key;
      S.plot(W, g.x, g.y, level);
      tr.decision(T(W), { choice: `go-${g.what}-l${level}`, lever: 'speed', situation: `${W.job.kind}:${g.what}` });
    }
    if (g.what === 'beacon' && !W.you.dest && !W.job.found && W.t >= (mem.pingAt || 0)) {
      if (S.ping(W)) tr.decision(T(W), { choice: 'ping', lever: 'ping', situation: 'beacon' });
      mem.pingAt = W.t + 60;
    }
  };
}

// Plays well: picks the quietest speed the deadline allows and a route clear of the hunters it
// has heard, pings at a beacon when no one is close enough to come before it's gone (or sweeps
// the beacon quietly when there's air to spare), slips away from the place it was heard, and
// when found, flees at flank and then goes dark. `levers` lists the levers it may use.
const THINK = 6; // ticks between looks at the screen

function pathCost(W, pts, level, hs) {
  let len = 0, risk = 0;
  for (let i = 1; i < pts.length; i++) {
    const [ax, ay] = pts[i - 1], [bx, by] = pts[i];
    len += Math.hypot(bx - ax, by - ay);
    if (distToSegment(S.STAR.x, S.STAR.y, ax, ay, bx, by) < S.STAR.r + 6) risk += 400;
    for (const k of hs) {
      const d = distToSegment(k.x, k.y, ax, ay, bx, by);
      const reach = S.PING_R + 12 + Math.min(80, k.age * 8);
      // a stretch a planet hides from it is safer
      const mx = (ax + bx) / 2, my = (ay + by) / 2;
      const hid = S.hidden(W, Math.round(mx * SUB), Math.round(my * SUB), k.x * SUB, k.y * SUB) ? 0.35 : 1;
      if (d < reach) risk += (reach - d) * 4 * (k.age < 8 ? 1 : 0.5) * hid;
    }
  }
  for (const [px_, py] of [pts[0], pts[pts.length - 1]]) {
    for (const k of hs) {
      const d = Math.hypot(k.x - px_, k.y - py);
      if (d < S.BURN_R[level] + 10 && !S.hidden(W, px_ * SUB, py * SUB, k.x * SUB, k.y * SUB)) risk += 60;
    }
  }
  return { len, risk };
}

function planLeg(W, mem, tr, has, g, why) {
  const [x, y] = youPx(W);
  const left = deadlineLeft(W);
  const hs = has('evade') ? threats(W, 25) : [];
  const extraTrip = remainingTrip(W, g) - Math.hypot(g.x - x, g.y - y);
  const routes = [[[x, y], [g.x, g.y]]];
  if (has('evade') && hs.length) {
    const lx = g.x - x, ly = g.y - y, ll = Math.hypot(lx, ly) || 1;
    for (const f of [0.3, 0.5, 0.7]) {
      for (const off of [-130, -90, -55, 55, 90, 130]) {
        const wx = x + lx * f - (ly / ll) * off, wy = y + ly * f + (lx / ll) * off;
        if (wy < S.TOP + 4 || wy > S.BOTTOM - 4 || wx < 10 || wx > 390) continue;
        routes.push([[x, y], [Math.round(wx), Math.round(wy)], [g.x, g.y]]);
      }
    }
  }
  const levels = has('speed') ? [1, 2, 3] : [2];
  const lh = W.lastHeardAt;
  // Hot: just heard close by, and the goal lies away from whoever heard us.
  const hk = lh ? W.known[lh.h] : null;
  const away = hk ? (g.x - x) * (x - S.px(hk.x)) + (g.y - y) * (y - S.px(hk.y)) > 0 : false;
  const hot = has('evade') && lh && W.t - lh.t < 75 && Math.hypot(lh.x - x, lh.y - y) < 110 && away;
  let best = null;
  for (const pts of routes) {
    for (const L of levels) {
      const { len, risk } = pathCost(W, pts, L, hs);
      const ticks = travelTicks(len + extraTrip, L) + (pts.length - 2) * 10;
      const late = left !== Infinity && ticks + 25 > left;
      // quieter is better; a later arrival costs a little; being late costs a lot. When we've
      // just been heard close by, getting away fast matters more than staying quiet.
      const cost = (hot ? risk * 0.3 : risk) + (late ? 1000 + ticks : 0) + L * (hot ? -40 : 25) + ticks * (hot ? 0.5 : 0.08);
      if (!best || cost < best.cost) best = { pts, L, cost, risk, late };
    }
  }
  const [wx, wy] = best.pts[1];
  S.plot(W, wx, wy, best.L);
  mem.route = best.pts.slice(2);
  mem.legLevel = best.L;
  mem.planned = W.t;
  mem.planRisk = best.risk;
  const how = best.pts.length > 2 ? 'dogleg' : 'straight';
  const slack = left === Infinity ? 'free' : best.late ? 'late' : best.L === 1 ? 'easy' : 'tight';
  const forced = !has('speed') && how === 'straight';
  tr.decision(T(W), { choice: `${g.what}-l${best.L}-${how}`, lever: how === 'dogleg' ? 'evade' : 'speed',
    situation: `${W.job.kind}:${g.what}:${slack}:${hs.length ? 'heard' : 'quiet'}:${why}`, forced });
}

function fleePoint(W, x, y, ks) {
  let ax = 0, ay = 0;
  for (const k of ks) { const d = Math.hypot(x - k.x, y - k.y) || 1; ax += (x - k.x) / d; ay += (y - k.y) / d; }
  const al = Math.hypot(ax, ay) || 1;
  ax /= al; ay /= al;
  const cands = [{ x: S.STATION.x, y: S.STATION.y, why: 'station' }];
  for (const p of W.planets) {
    const k = ks[0];
    const dx = p.x - k.x, dy = p.y - k.y, d = Math.hypot(dx, dy) || 1;
    cands.push({ x: p.x + (dx / d) * (p.r + 10), y: p.y + (dy / d) * (p.r + 10), why: 'shadow' });
  }
  for (let a = -2; a <= 2; a++) {
    const c = Math.cos(a * 0.45), s_ = Math.sin(a * 0.45);
    cands.push({ x: x + (ax * c - ay * s_) * 150, y: y + (ax * s_ + ay * c) * 150, why: 'away' });
  }
  let best = null;
  for (const c of cands) {
    c.x = Math.max(24, Math.min(376, c.x)); c.y = Math.max(S.TOP + 16, Math.min(S.BOTTOM - 16, c.y));
    const dMe = Math.hypot(c.x - x, c.y - y);
    // it must lie away from every hunter: we get there well before they do
    let margin = Infinity;
    for (const k of ks) margin = Math.min(margin, Math.hypot(c.x - k.x, c.y - k.y) - dMe);
    if (margin < 15) continue;
    const score = margin - dMe * 0.3 + (c.why === 'station' ? 60 : c.why === 'shadow' ? 70 : 0);
    if (!best || score > best.score) best = { x: Math.round(c.x), y: Math.round(c.y), score, why: c.why };
  }
  return best || { x: Math.round(Math.max(24, Math.min(376, x + ax * 150))), y: Math.round(Math.max(S.TOP + 16, Math.min(S.BOTTOM - 16, y + ay * 150))), why: 'away' };
}

function goodBot(W, mem, tr, levers) {
  const g = goal(W);
  if (!g) return;
  if (W.t % THINK !== 0) return;
  const has = (l) => levers.includes(l);
  const [x, y] = youPx(W);
  const now = T(W);
  const key = `${W.jobIndex}:${g.what}`;
  const hs = threats(W, 25);

  if (has('evade')) {
    // Found: run at flank, away from it, then go dark once it can't hear us.
    const chasers = hs.filter((k) => k.now && k.mode === 'chase');
    if (mem.mode === 'flee' && mem.fleeTo !== 'station' && W.you.dest && S.speedOf(W.you) >= S.SPEED[3] - 8) {
      // At full speed: cut the drive and coast on, quiet.
      S.drift(W);
      mem.mode = 'dark';
      mem.until = W.t + 60;
      tr.decision(now, { choice: 'go-dark', lever: 'evade', situation: `fleeing:${g.what}` });
      return;
    }
    if (chasers.length) {
      if ((mem.mode !== 'flee' && mem.mode !== 'dark') || (mem.mode === 'dark' && !W.you.vx && !W.you.vy)) {
        const f = fleePoint(W, x, y, chasers.concat(hs.filter((k) => k.age < 10 && k.mode !== 'chase')));
        S.plot(W, f.x, f.y, 3);
        mem.fleeTo = f.why;
        mem.mode = 'flee';
        mem.fled = W.t;
        tr.decision(now, { choice: `flee-${f.why}`, lever: 'evade', situation: `found:${g.what}:${f.why}` });
      }
      return;
    }
    if (mem.mode === 'flee') {
      S.drift(W);
      mem.mode = 'dark';
      mem.until = W.t + 40;
      tr.decision(now, { choice: 'go-dark', lever: 'evade', situation: `lost-it:${g.what}` });
      return;
    }
    if (mem.mode === 'dark' && W.t < mem.until) return;
    const lh = W.lastHeardAt;
    // Heard while on a leg: replan it now (faster, away).
    if (lh && W.t - lh.t < 8 && W.t - (mem.replannedAt || -99) > 45 && mem.mode !== 'slip' && g.what !== 'beacon' && Math.hypot(lh.x - x, lh.y - y) < 110) {
      mem.replannedAt = W.t;
      mem.key = key;
      mem.mode = 'leg';
      planLeg(W, mem, tr, has, g, 'heard');
      return;
    }
  }
  if (mem.mode && mem.mode !== 'leg') { mem.mode = 'leg'; mem.key = null; }

  // ---- at a beacon: ping, sweep it quietly, or wait for a better moment
  const atBeacon = g.what === 'beacon' && Math.hypot(g.x - x, g.y - y) <= W.job.spread + 12;
  if (atBeacon && !W.job.found) {
    mem.key = key;
    if (!has('ping')) {
      // Without the ping: find the wreck by passing close to every part of the beacon.
      if (W.you.dest) return;
      if (!mem.sweepPts || !mem.sweepPts.length) {
        mem.sweepPts = [];
        for (let i = 0; i < 8; i++) mem.sweepPts.push([Math.round(g.x + Math.cos(i * 0.785) * 22), Math.round(g.y + Math.sin(i * 0.785) * 22)]);
      }
      const [sx, sy] = mem.sweepPts.shift();
      S.plot(W, sx, sy, 1);
      return;
    }
    const air = deadlineLeft(W);
    const homeTicks = travelTicks(Math.hypot(S.STATION.x - x, S.STATION.y - y), 2);
    const close = hs.filter((k) => Math.hypot(k.x - x, k.y - y) < S.PING_LOUD + Math.min(60, k.age * 6)
      && !S.hidden(W, W.you.x, W.you.y, k.x * SUB, k.y * SUB));
    if (!close.length || air < homeTicks + 90) {
      if (W.you.dest && !mem.shadowSpot) return;
      if (W.you.pingCool === 0 && S.ping(W)) tr.decision(now, { choice: close.length ? 'ping-anyway' : 'ping-clear', lever: 'ping', situation: `beacon:${close.length ? 'close' : 'clear'}` });
      return;
    }
    // Someone would hear a ping: ping from behind a planet if one hides us from them, else
    // keep clear and wait for them to move off.
    if (W.you.dest) return;
    let spot = null;
    for (let dy = -W.job.spread; dy <= W.job.spread && !spot; dy += 6) {
      for (let dx = -W.job.spread; dx <= W.job.spread; dx += 6) {
        const sx = g.x + dx, sy = g.y + dy;
        if (dx * dx + dy * dy > W.job.spread * W.job.spread) continue;
        if (close.every((k) => S.hidden(W, sx * SUB, sy * SUB, k.x * SUB, k.y * SUB))) { spot = [sx, sy]; break; }
      }
    }
    if (spot) {
      S.plot(W, spot[0], spot[1], 1);
      if (!mem.shadowSpot) tr.decision(now, { choice: 'shadow-spot', lever: 'ping', situation: 'beacon:close' });
      mem.shadowSpot = true;
      return;
    }
    const heardNow = hs.filter((k) => k.now && Math.hypot(k.x - x, k.y - y) < 90);
    if (heardNow.length) {
      const k = heardNow[0];
      const ax = x - k.x, ay = y - k.y, al = Math.hypot(ax, ay) || 1;
      const bx = Math.round(Math.max(12, Math.min(388, x + (ax / al) * 40))), by = Math.round(Math.max(S.TOP + 6, Math.min(S.BOTTOM - 6, y + (ay / al) * 40)));
      S.plot(W, bx, by, 1);
      tr.decision(now, { choice: 'back-off', lever: 'ping', situation: 'beacon:close' });
      mem.backedOff = true;
    } else if (mem.backedOff) {
      mem.backedOff = false;
      S.plot(W, g.x, g.y, 1);
    } else if (!mem.waiting) {
      mem.waiting = true;
      tr.decision(now, { choice: 'wait', lever: 'ping', situation: 'beacon:close' });
    }
    return;
  }
  mem.waiting = false;
  mem.shadowSpot = false;

  // ---- chart what's in reach when no one is near enough to come for us
  if (has('ping') && W.you.pingCool === 0 && W.t - (mem.charted || -999) > 75) {
    const inReach = W.blips.filter((bl) => !bl.charted && Math.hypot(bl.x - x, bl.y - y) <= S.PING_R - 4
      && !S.shadowedPx(W, x, y, bl.x, bl.y));
    const near = threats(W, 30).filter((k) => Math.hypot(k.x - x, k.y - y) < S.PING_LOUD + k.age * 8
      && !S.hidden(W, W.you.x, W.you.y, k.x * SUB, k.y * SUB));
    if (inReach.length && !near.length) {
      mem.charted = W.t;
      S.ping(W);
      tr.decision(now, { choice: 'ping-chart', lever: 'ping', situation: `chart:${inReach.length > 1 ? 'many' : 'one'}` });
      return;
    }
  }

  // ---- a leg toward the goal: new goal, a corner reached, or news that makes the route risky
  if (mem.key !== key) {
    mem.key = key;
    planLeg(W, mem, tr, has, g, 'new');
    return;
  }
  if (!W.you.dest) {
    if (mem.route && mem.route.length) {
      const [nx, ny] = mem.route.shift();
      S.plot(W, nx, ny, mem.legLevel);
    } else if (!(g.what === 'beacon' && atBeacon)) {
      planLeg(W, mem, tr, has, g, 'again');
    }
    return;
  }
  // News: a hunter heard just now, close to the route ahead.
  const fresh = hs.filter((k) => k.now);
  if (has('evade') && fresh.length && W.t - mem.planned > 30) {
    const d = W.you.dest;
    const pts = [[x, y], [S.px(d.x), S.px(d.y)], ...(mem.route || [])];
    const { risk } = pathCost(W, pts, mem.legLevel, fresh);
    if (risk > 120) planLeg(W, mem, tr, has, g, 'news');
  }
}

// Plays the guided first minute as it teaches (plot to the beacon, ping, pick up the crew,
// go home), then plays like the good bot.
function newcomerBot(W, mem, tr, levers) {
  if (W.shiftIndex === 0 && W.jobIndex === 0 && !mem.taught) {
    const g = goal(W);
    if (!g) return;
    const [x, y] = youPx(W);
    mem.read = (mem.read || 0) + 1;
    if (mem.read < 45) return; // reading the screen
    if (mem.key !== g.what) {
      mem.key = g.what;
      S.plot(W, g.x, g.y, 2);
      tr.decision(T(W), { choice: `${g.what}-l2-straight`, lever: 'speed', situation: `rescue:${g.what}:teach` });
      if (g.what === 'home') mem.taught = true;
      return;
    }
    if (g.what === 'beacon' && !W.you.dest && !W.job.found && W.t >= (mem.pingAt || 0) && Math.hypot(g.x - x, g.y - y) < 30) {
      if (S.ping(W)) { mem.pinged = true; tr.decision(T(W), { choice: 'ping', lever: 'ping', situation: 'beacon:teach' }); }
      mem.pingAt = W.t + 60;
    }
    return;
  }
  if (mem.taught && !mem.handed) { mem.handed = true; mem.key = null; }
  goodBot(W, mem, tr, levers);
}

const BOTS = { idle: idleBot, random: randomBot, 'fixed-creep': fixedPlan(1), 'fixed-cruise': fixedPlan(2), 'fixed-flank': fixedPlan(3), good: goodBot, adaptive: goodBot, newcomer: newcomerBot };
const LEVERS = ['speed', 'ping', 'evade'];
const MECHANICS = ['shadow', 'afterglow', 'search', 'deadline'];

// ---- one game --------------------------------------------------------------------------------
function play(bot, shift, seed, { leversOff = [], mechanicsOff = [] } = {}) {
  const switches = {};
  for (const m of mechanicsOff) switches[m] = false;
  const W = S.create(shift, seed, switches);
  const tr = new Trace({ game: 'quiet-survey', bot, seed, scenario: S.SHIFTS[shift].id, levers_off: leversOff, mechanics_off: mechanicsOff });
  const levers = LEVERS.filter((l) => !leversOff.includes(l));
  const mem = {};
  const seen = new Set();
  let core = false, coasting = false;
  const rule = (name) => { if (!seen.has('r:' + name)) { seen.add('r:' + name); tr.rule(T(W), name); } };
  const mech = (name) => { if (!seen.has('m:' + name + W.t)) { seen.add('m:' + name + W.t); tr.mechanic(T(W), name); } };
  while (!W.over) {
    // The page holds the world still in the guided minute until the first ping; so does this.
    if (bot === 'newcomer' && shift === 0) W.hold = !mem.pinged && W.jobIndex === 0 && !W.job.found;
    BOTS[bot](W, mem, tr, levers);
    S.step(W);
    // Watching: coasting with nothing heard and nothing to do.
    const quiet = !W.you.burning && !!W.you.dest && W.known.every((k) => !k.now);
    if (quiet !== coasting) { tr.watch(T(W), quiet ? 'start' : 'end'); coasting = quiet; }
    for (const e of S.takeEvents(W)) {
      if (e.k === 'plot' || e.k === 'burn') rule('ring');
      if (e.k === 'ping') rule('ping');
      if (e.k === 'first-heard') rule('heard');
      if (e.k === 'search' || e.k === 'chase') {
        if (!core) { core = true; tr.core(T(W)); }
        mech('search');
      }
      if (e.k === 'shadow') mech('shadow');
      if (e.k === 'afterglow') mech('afterglow');
      if (e.k === 'job' && e.job.left > 0) mech('deadline');
      if (e.k === 'failed') mech('deadline');
    }
  }
  if (coasting) tr.watch(T(W), 'end');
  const outcome = W.over === 'win' ? 'win' : W.over === 'timeout' ? 'timeout' : 'loss';
  tr.result(T(W), outcome, { score: W.score, caught: W.caughtBy >= 0, failed: W.failed, done: W.done, charted: W.charted });
  return { tr, W };
}

module.exports = { play, BOTS, LEVERS, MECHANICS };

// ---- all the traces the gates read -----------------------------------------------------------
if (require.main === module) {
  const summaryOnly = process.argv.includes('--summary');
  const out = path.join(__dirname, '..', 'traces');
  const fs = require('fs');
  if (!summaryOnly) { fs.rmSync(out, { recursive: true, force: true }); fs.mkdirSync(out, { recursive: true }); }
  const SEEDS = +(process.env.SEEDS || 24);
  const runs = [];
  const add = (bot, opts = {}) => {
    for (let shift = 0; shift < S.SHIFTS.length; shift++) {
      for (let seed = 1; seed <= SEEDS; seed++) runs.push({ bot, shift, seed, opts });
    }
  };
  for (const bot of ['idle', 'random', 'fixed-creep', 'fixed-cruise', 'fixed-flank', 'good', 'adaptive', 'newcomer']) add(bot);
  for (const l of LEVERS) add('good', { leversOff: [l] });
  for (const m of MECHANICS) add('good', { mechanicsOff: [m] });
  const table = {};
  for (const r of runs) {
    if (r.bot === 'newcomer' && r.shift > 0) continue;
    const { tr, W } = play(r.bot, r.shift, r.seed, r.opts);
    const label = r.bot + (r.opts.leversOff ? ' -' + r.opts.leversOff.join(',') : '') + (r.opts.mechanicsOff ? ' ~' + r.opts.mechanicsOff.join(',') : '');
    const row = (table[label] ||= S.SHIFTS.map(() => ({ win: 0, n: 0, caught: 0, failed: 0, timeout: 0, score: 0 })));
    const c = row[r.shift];
    c.n++; c.score += W.score;
    if (W.over === 'win') c.win++;
    if (W.caughtBy >= 0) c.caught++;
    if (W.failed) c.failed++;
    if (W.over === 'timeout') c.timeout++;
    if (!summaryOnly) tr.save(path.join(out, `${label.replace(/[ ,~]+/g, '_')}-${S.SHIFTS[r.shift].id}-${r.seed}.jsonl`));
  }
  for (const [label, row] of Object.entries(table)) {
    console.log(label.padEnd(22), row.map((c) => c.n ? `${c.win}/${c.n} c${c.caught} f${c.failed} t${c.timeout} s${Math.round(c.score / c.n)}` : '-').join(' | '));
  }
}
