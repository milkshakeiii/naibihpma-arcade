// Selection: the simulation. A side-view terrarium where a grazing line and a stalking line both
// really evolve. The player never touches a creature; they move the lamp (where food grows, and
// where stalkers can see), set its beam (wide and dim, or narrow and bright), and raise or lower
// the water (where long legs can stand and stalkers can't follow).
//
// Integer-only and deterministic: positions in 1/16 px, energy in tenths. Switches turn each
// mechanic off for the gates: sight, refuge, jaw, cold, inherit.
const SelSim = (() => {
  'use strict';
  const SUB = 16;
  const DAY = 120;               // steps in a day
  const STEPS = 2;               // steps per 15 FPS frame at normal speed (FAST is 6)
  const TICKS = 15 * STEPS;      // steps per second of play at normal speed
  const LEFT = 8, RIGHT = 392;   // where creatures can walk, in px
  const BANK = 214;              // the banks' surface
  const TOP = 16, FLOOR = 256;   // the tank's inside, in px
  const CELL = 4, NC = 100;      // plant cells across the tank
  const PLANT_MAX = 24;
  const MAXT = 7;                // traits run 0..7
  const HERD_CAP = 60, STALK_CAP = 6;
  const LAMP_Y = 24;
  const LAMP_SPEED = 3;          // px per step
  const WATER_LEVELS = 7;        // 0..6

  // ---- the scenarios ---------------------------------------------------------------------------
  // Each is a pressure the line has to live through. The goal is always: keep at least `target`
  // alive until the last day.
  const SCENARIOS = [
    { id: 'first-light', name: 'FIRST LIGHT', days: 10, target: 12, terrain: 'basin',
      herd: { n: 14, x: [30, 110], legs: [1, 3], bulk: [1, 3] }, lamp: { x: 300, beam: 0 }, water: 1,
      stalkers: [{ day: 3, n: 2, legs: [1, 2], jaw: [1, 1], from: 0 }] },
    { id: 'stalkers', name: 'STALKERS', days: 12, target: 14, terrain: 'basin',
      herd: { n: 20, x: [30, 130], legs: [1, 3], bulk: [1, 3] }, lamp: { x: 340, beam: 0 }, water: 3,
      stalkers: [{ day: 2, n: 2, legs: [2, 3], jaw: [1, 2], from: 1 }, { day: 2, n: 2, legs: [2, 3], jaw: [1, 2], from: 0 }] },
    { id: 'winter', name: 'WINTER', days: 14, target: 10, terrain: 'basin', winter: [6, 10],
      herd: { n: 20, x: [30, 130], legs: [1, 3], bulk: [1, 3] }, lamp: { x: 340, beam: 0 }, water: 3,
      stalkers: [{ day: 3, n: 3, legs: [2, 3], jaw: [3, 4], from: 0 }] },
    { id: 'flood', name: 'THE FLOOD', days: 13, target: 10, terrain: 'shelf', flood: [6, 9],
      herd: { n: 20, x: [30, 130], legs: [1, 3], bulk: [1, 3] }, lamp: { x: 340, beam: 0 }, water: 3,
      stalkers: [{ day: 1, n: 2, legs: [2, 3], jaw: [2, 3], from: 1 }] },
    { id: 'big-jaws', name: 'BIG JAWS', days: 14, target: 10, terrain: 'basin',
      herd: { n: 20, x: [30, 130], legs: [1, 3], bulk: [1, 3] }, lamp: { x: 340, beam: 0 }, water: 3,
      stalkers: [{ day: 5, n: 2, legs: [2, 3], jaw: [7, 7], from: 1 }, { day: 5, n: 2, legs: [2, 3], jaw: [7, 7], from: 0 }] },
  ];

  function rng(seed) {
    let s = (seed >>> 0) || 0x9e3779b9;
    return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s; };
  }
  const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
  const px = (v) => v >> 4;

  // ---- the ground ------------------------------------------------------------------------------
  function terrain(kind) {
    const g = new Int16Array(400);
    for (let x = 0; x < 400; x++) {
      let y = BANK;
      if (x >= 140 && x < 200) y = BANK + ((x - 140) >> 1);
      else if (x >= 200 && x < 260) y = BANK + 30 - ((x - 200) >> 1);
      if (kind === 'shelf') {
        if (x >= 296 && x < 314) y = BANK - (x - 296);
        else if (x >= 314) y = BANK - 18;
      }
      g[x] = y;
    }
    return g;
  }
  const waterYFor = (level) => 242 - level * 4;
  const FLOOD_Y = 198;

  // ---- creating a world ------------------------------------------------------------------------
  function create(scenario, seed, switches = {}) {
    const def = SCENARIOS[scenario];
    const r = rng(seed * 2654435761 + scenario * 97 + 13);
    const sw = { sight: true, refuge: true, jaw: true, cold: true, inherit: true, ...switches };
    const W = {
      def, scenarioIndex: scenario, seed, sw, rand: r,
      t: 0, day: 0, over: null, why: '',
      ground: terrain(def.terrain),
      level: def.water, waterY: waterYFor(def.water), waterTarget: waterYFor(def.water),
      lamp: { x: def.lamp.x, target: def.lamp.x, beam: def.lamp.beam },
      plants: new Uint8Array(NC), acc: new Uint16Array(NC),
      herd: [], stalkers: [], nextId: 1,
      events: [], deaths: { eaten: 0, starved: 0, drowned: 0, frozen: 0, old: 0 },
      births: 0, pending: 0, blocks: 0, kills: 0, maxGen: 0,
      winter: false, flooding: false, hold: false,
      spawned: def.stalkers.map(() => false),
      first: {},
    };
    // a little pasture where the lamp starts, so the first minute has something to show
    for (let c = 0; c < NC; c++) if (lightAt(W, c * CELL + 2) > 0) W.plants[c] = 6;
    const h = def.herd;
    for (let i = 0; i < h.n; i++) {
      const legs = h.legs[0] + (r() % (h.legs[1] - h.legs[0] + 1));
      const bulk = h.bulk[0] + (r() % (h.bulk[1] - h.bulk[0] + 1));
      const x = h.x[0] + (r() % (h.x[1] - h.x[0]));
      const g = grazer(W, x, legs, bulk, 0);
      g.e10 = maxE(g) - 10;
      g.age = r() % 300;
      W.herd.push(g);
    }
    return W;
  }
  function grazer(W, x, legs, bulk, gen) {
    return { id: W.nextId++, x: x * SUB, dir: W.rand() & 1 ? 1 : -1, legs, bulk, e10: 0, age: 0, gen,
      tx: -1, scan: W.rand() % 6, drown: 0, flee: 0, blocked: 0, eating: 0, balk: 0, life: 640 + (W.rand() % 320) };
  }
  function stalker(W, x, legs, jaw, gen) {
    return { id: W.nextId++, x: x * SUB, dir: -1, legs, jaw, e10: 6000, age: 0, gen, state: 'roam',
      target: null, t: 0, roamX: x, roamT: 0, scan: W.rand() % 4, seen: 0, drown: 0 };
  }
  const maxE = (g) => (300 + g.bulk * 100) * 10;          // tenths
  const STALK_MAX = 9000;
  const reachG = (g) => 3 + g.legs * 3;
  const reachS = (s) => 3 + s.legs * 2;
  const speedG = (g) => 8 + g.legs * 3;
  const speedS = (s) => 10 + s.legs * 3;

  // ---- light, water, plants --------------------------------------------------------------------
  function lightAt(W, x) {
    const d = Math.abs(x - W.lamp.x);
    let L;
    if (W.lamp.beam === 0) L = d < 36 ? 2 : d < 56 ? 1 : 0;  // wide and dim
    else L = d < 12 ? 5 : d < 22 ? 3 : d < 28 ? 1 : 0;      // narrow and bright
    if (W.winter && L > 0) L = (L + 1) >> 1;
    return L;
  }
  const depthAt = (W, x) => Math.max(0, W.ground[clamp(x, 0, 399)] - W.waterY);
  function sightOf(W, g) {
    const x = px(g.x);
    if (!W.sw.sight) {
      // without the rule, the dark hides nothing: they see everywhere as far as in the lamp's light
      let L = W.lamp.beam ? 5 : 2;
      if (W.winter) L = (L + 1) >> 1;
      return 10 + L * 16;
    }
    const L = lightAt(W, x);
    return L > 0 ? 10 + L * 16 : 4;
  }

  // ---- the player's three controls -------------------------------------------------------------
  function setLamp(W, x) { W.lamp.target = clamp(x | 0, LEFT, RIGHT); }
  function setBeam(W, beam) { W.lamp.beam = beam ? 1 : 0; }
  function setWater(W, level) {
    W.level = clamp(level | 0, 0, WATER_LEVELS - 1);
    if (!W.flooding) W.waterTarget = waterYFor(W.level);
  }

  function ev(W, e) { W.events.push(e); }
  function takeEvents(W) { return W.events.splice(0, W.events.length); }

  function mutate(W, v, lo, hi) {
    const k = W.rand() % 5;
    if (k === 0) return clamp(v - 1, 0, MAXT);
    if (k === 1) return clamp(v + 1, 0, MAXT);
    return v;
  }
  // Without inheritance a child is drawn from the starting spread, not from its parent.
  function childTrait(W, v, range) {
    if (!W.sw.inherit) return range[0] + (W.rand() % (range[1] - range[0] + 1));
    return mutate(W, v);
  }

  function kill(W, g, cause) {
    g.dead = cause;
    W.deaths[cause]++;
    ev(W, { k: 'death', cause, x: px(g.x), y: standY(W, g), legs: g.legs, bulk: g.bulk });
  }
  function standY(W, g) { return W.ground[clamp(px(g.x), 0, 399)]; }

  // ---- one step --------------------------------------------------------------------------------
  function step(W) {
    if (W.over || W.hold) return;
    const def = W.def;
    W.t++;
    const day = Math.floor(W.t / DAY);
    if (day !== W.day) { W.day = day; ev(W, { k: 'day', day }); }

    // pressures
    if (def.winter) {
      const on = day >= def.winter[0] && day < def.winter[1];
      if (on !== W.winter) { W.winter = on; ev(W, { k: on ? 'winter' : 'thaw' }); }
    }
    if (def.flood) {
      const on = day >= def.flood[0] && day < def.flood[1];
      if (on !== W.flooding) {
        W.flooding = on;
        W.waterTarget = on ? FLOOD_Y : waterYFor(W.level);
        ev(W, { k: on ? 'flood' : 'recede' });
      }
    }
    def.stalkers.forEach((s, i) => {
      if (!W.spawned[i] && W.t >= s.day * DAY) {
        W.spawned[i] = true;
        for (let k = 0; k < s.n; k++) {
          const legs = s.legs[0] + (W.rand() % (s.legs[1] - s.legs[0] + 1));
          const jaw = s.jaw[0] + (W.rand() % (s.jaw[1] - s.jaw[0] + 1));
          const x = s.from ? RIGHT - 4 - k * 10 : LEFT + 4 + k * 10;
          W.stalkers.push(stalker(W, x, legs, jaw, 0));
        }
        ev(W, { k: 'arrive', n: s.n, from: s.from });
      }
    });

    // the lamp slides to where it was sent; the water moves a pixel at a time
    const lx = W.lamp.x, lt = W.lamp.target;
    if (lx !== lt) W.lamp.x = lx + clamp(lt - lx, -LAMP_SPEED, LAMP_SPEED);
    if (W.t % (W.flooding ? 2 : 4) === 0 && W.waterY !== W.waterTarget) W.waterY += W.waterY < W.waterTarget ? 1 : -1;

    // plants grow in the light, wilt in the dark, and drown under water
    const grow = W.winter ? 1 : 2;
    for (let c = 0; c < NC; c++) {
      const x = c * CELL + 2;
      if (depthAt(W, x) > 0) { W.plants[c] = 0; W.acc[c] = 0; continue; }
      const L = lightAt(W, x);
      if (L > 0) {
        W.acc[c] += L * grow;
        while (W.acc[c] >= 16) { W.acc[c] -= 16; if (W.plants[c] < PLANT_MAX) W.plants[c]++; }
      } else if ((W.t + c) % 50 === 0 && W.plants[c] > 0) W.plants[c]--;
    }

    W.pending = 0;
    for (const g of W.herd) stepGrazer(W, g);
    for (const s of W.stalkers) stepStalker(W, s);
    const born = [];
    for (const g of W.herd) if (!g.dead && g.birth) { born.push(g.birth); g.birth = null; }
    for (const s of W.stalkers) if (!s.dead && s.birth) { born.push(s.birth); s.birth = null; }
    W.herd = W.herd.filter((g) => !g.dead);
    W.stalkers = W.stalkers.filter((s) => !s.dead);
    for (const b of born) (b.jaw !== undefined ? W.stalkers : W.herd).push(b);

    if (W.herd.length === 0) { W.over = 'loss'; W.why = 'extinct'; ev(W, { k: 'over', outcome: 'loss' }); return; }
    if (W.t >= def.days * DAY) {
      const ok = W.herd.length >= def.target;
      W.over = ok ? 'win' : 'loss';
      W.why = ok ? 'alive' : 'too-few';
      ev(W, { k: 'over', outcome: W.over });
    }
  }

  function moveToward(W, c, tx, spd, reach) {
    const x = c.x, d = tx - x;
    if (d === 0) return false;
    const stepv = clamp(d, -spd, spd);
    const nx = clamp(x + stepv, LEFT * SUB, RIGHT * SUB);
    c.dir = stepv > 0 ? 1 : -1;
    if (depthAt(W, px(nx)) > reach && depthAt(W, px(nx)) >= depthAt(W, px(x))) return false; // too deep ahead
    c.x = nx;
    return true;
  }

  function stepGrazer(W, g) {
    g.age++;
    if (g.age > g.life) return kill(W, g, 'old');
    const cold = W.winter && W.sw.cold ? Math.max(0, 4 - g.bulk) * 6 : 0;
    g.e10 -= 8 + g.legs * 2 + g.bulk * 2 + cold;
    if (g.e10 <= 0) return kill(W, g, W.winter && W.sw.cold && cold > 0 ? 'frozen' : 'starved');
    const x = px(g.x), reach = reachG(g), spd = speedG(g);
    const d = depthAt(W, x);
    if (d > reach) {
      // out of its depth: struggle toward the shallower side
      if (++g.drown > 45) return kill(W, g, 'drowned');
      const l = depthAt(W, x - 6), r = depthAt(W, x + 6);
      g.x = clamp(g.x + (l < r ? -spd : spd) / 2, LEFT * SUB, RIGHT * SUB);
      return;
    }
    g.drown = 0;
    if (g.blocked > 0) g.blocked--;
    if (g.balk > 0) g.balk--;
    // danger: a stalker hunting nearby
    let threat = null, td = 1e9;
    const starving = g.e10 < (maxE(g) * 4) / 10;
    for (const s of W.stalkers) {
      if (s.state !== 'hunt' && s.state !== 'roam') continue;
      if (W.sw.jaw && g.bulk > s.jaw) continue;   // too big for that mouth: it stands its ground
      const dd = Math.abs(px(s.x) - x);
      const near = s.state === 'hunt' ? (s.target === g ? 44 : 16) : 10;
      if (dd < (starving ? 12 : near) && dd < td) { td = dd; threat = s; }
    }
    if (threat) {
      g.eating = 0;
      if (!g.flee) { g.flee = 1; if (!W.first.flee) { W.first.flee = true; ev(W, { k: 'first', what: 'flee' }); } }
      const sx = px(threat.x), sr = reachS(threat);
      // somewhere to stand that it can't reach?
      let best = -1, bd = 1e9;
      for (let c = x - 64; c <= x + 64; c += 2) {
        if (c < LEFT || c > RIGHT) continue;
        const dc = depthAt(W, c);
        if (dc <= reach && dc > sr + 1 && Math.abs(c - x) < bd) {
          if ((c - x) * (sx - x) > 0 && Math.abs(sx - x) < Math.abs(c - x)) continue; // not past it
          bd = Math.abs(c - x); best = c;
        }
      }
      if (best >= 0) moveToward(W, g, best * SUB + 8, (spd * 3) >> 1, reach);
      else moveToward(W, g, g.x + (x < sx ? -1 : 1) * 64 * SUB, (spd * 3) >> 1, reach);
      return;
    }
    g.flee = 0;
    const mx = maxE(g);
    if (g.e10 >= (mx * 8) / 10 && g.age >= 100 && W.plants[x >> 2] >= 6 && W.herd.length + W.pending < HERD_CAP) {
      const h = W.def.herd;
      const child = grazer(W, clamp(x + (W.rand() % 5) - 2, LEFT, RIGHT), childTrait(W, g.legs, h.legs), childTrait(W, g.bulk, h.bulk), g.gen + 1);
      child.e10 = (maxE(child) * 35) / 100 | 0;
      g.e10 -= child.e10 + 400;
      g.birth = child;
      W.pending++;
      W.births++;
      if (child.gen > W.maxGen) W.maxGen = child.gen;
      ev(W, { k: 'birth', x: px(child.x), y: standY(W, child), gen: child.gen });
      return;
    }
    if (g.e10 < (mx * 9) / 10) {
      if (++g.scan >= 6) {
        g.scan = 0;
        let best = -1, bs = 0;
        for (let c = Math.max(0, ((x - 48) >> 2)); c <= Math.min(NC - 1, (x + 48) >> 2); c++) {
          const p = W.plants[c];
          if (!p) continue;
          const cx = c * CELL + 2;
          if (depthAt(W, cx) > 0) continue;
          const sc = p * 4 - Math.abs(cx - x);
          if (sc > bs) { bs = sc; best = cx; }
        }
        g.tx = best;
      }
      const c = x >> 2;
      if (W.plants[c] > 0 && (g.tx < 0 || Math.abs(g.tx - x) < 3 || W.plants[c] * 4 >= (W.plants[g.tx >> 2] || 0) * 4 - Math.abs(g.tx - x))) {
        // a bigger mouth takes more of a rich patch in one go
        const bite = Math.min(W.plants[c], 1 + (g.bulk >> 1));
        W.plants[c] -= bite;
        g.e10 += 130 * bite;
        g.eating = 4;
        return;
      }
      if (g.tx >= 0) { if (moveToward(W, g, g.tx * SUB + 8, spd, reach)) g.e10 -= g.bulk * 2; else if (depthAt(W, x + g.dir * 2) > reach) g.balk = 12; return; }
      // nothing in sight: head for the light
      if (Math.abs(W.lamp.x - x) < 160) {
        if (moveToward(W, g, W.lamp.x * SUB + (g.id % 9 - 4) * SUB * 3, spd, reach)) g.e10 -= g.bulk * 2;
        else if (depthAt(W, x + g.dir * 2) > reach) g.balk = 12;   // too deep to wade: it stops at the edge
      }
      return;
    }
    if (g.eating > 0) g.eating--;
    if ((W.t + g.id * 7) % 40 === 0) g.dir = -g.dir;
    if ((W.t + g.id) % 4 === 0) moveToward(W, g, g.x + g.dir * SUB, 4, reach);
  }

  function stepStalker(W, s) {
    s.age++;
    if (s.age > 1800) return killS(W, s, 'old');
    s.e10 -= 10 + s.legs + s.jaw + (W.winter && W.sw.cold ? 10 : 0);
    if (s.e10 <= 0) return killS(W, s, W.winter && W.sw.cold ? 'frozen' : 'starved');
    const x = px(s.x), reach = reachS(s), spd = speedS(s);
    if (W.sw.refuge && depthAt(W, x) > reach) {
      // out of its depth (a flood): struggle toward the shallower side
      if (++s.drown > 60) return killS(W, s, 'drowned');
      const l = depthAt(W, x - 6), r = depthAt(W, x + 6);
      s.x = clamp(s.x + (l < r ? -spd : spd) / 2, LEFT * SUB, RIGHT * SUB);
      s.state = 'roam'; s.target = null;
      return;
    }
    s.drown = 0;
    if (s.state === 'eat' || s.state === 'stun') {
      if (--s.t <= 0) s.state = 'roam';
      return;
    }
    if (s.e10 >= (STALK_MAX * 90) / 100 && s.age >= 360 && W.stalkers.length < STALK_CAP) {
      const child = stalker(W, x, mutate(W, s.legs), mutate(W, s.jaw), s.gen + 1);
      child.e10 = 4000;
      s.e10 -= 4500;
      child.dir = s.dir;
      s.birth = child;
      ev(W, { k: 'stalker-born', x });
    }
    // look for prey it can see and reach: ahead of it, as far as the light on the prey allows
    if (++s.scan >= 4) {
      s.scan = 0;
      let best = null, bd = 1e9;
      const canSee = (g) => {
        const gx = px(g.x), dd = Math.abs(gx - x);
        if (dd > 4 && (gx - x) * lookOf(s) < 0) return false;   // behind where it's looking
        return dd <= sightOf(W, g);
      };
      for (const g of W.herd) {
        if (g.dead) continue;
        const gx = px(g.x), dd = Math.abs(gx - x);
        if (dd > 100) continue;
        if (g.blockedBy === s.id && g.blocked > 0) continue;
        if (W.sw.refuge && depthAt(W, gx) > reach) continue;
        if (!canSee(g)) continue;
        if (dd < bd) { bd = dd; best = g; }
      }
      if (best && (!s.target || s.target.dead || s.target !== best)) {
        if (s.state !== 'hunt') ev(W, { k: 'spot', x, y: W.ground[x], to: px(best.x) });
        if (!W.first.spot) { W.first.spot = true; ev(W, { k: 'first', what: 'spot' }); }
      }
      // the one it was chasing slipped out of the light: it stops and looks about
      const was = s.target;
      if (!best && s.state === 'hunt' && was && !was.dead && W.sw.sight && !canSee(was)
          && !(W.sw.refuge && depthAt(W, px(was.x)) > reach)) {
        ev(W, { k: 'lost', id: s.id, x, to: px(was.x) });
        if (!W.first.lost) { W.first.lost = true; ev(W, { k: 'first', what: 'lost' }); }
      }
      s.target = best;
      s.state = best ? 'hunt' : 'roam';
    }
    if (s.state === 'hunt' && s.target && !s.target.dead) {
      const g = s.target, gx = px(g.x);
      const refR = W.sw.refuge ? reach : 99;
      const moved = moveToward(W, s, g.x, spd, refR);
      if (Math.abs(gx - px(s.x)) <= 3) {
        if (!W.sw.jaw || s.jaw >= g.bulk) {
          kill(W, g, 'eaten');
          W.kills++;
          s.e10 = Math.min(STALK_MAX, s.e10 + 2400 + g.bulk * 600);
          s.state = 'eat'; s.t = 60 + s.jaw * 5; s.target = null;
          ev(W, { k: 'kill', x: gx, jaw: s.jaw, bulk: g.bulk });
        } else {
          W.blocks++;
          g.blocked = 90; g.blockedBy = s.id;
          s.state = 'stun'; s.t = 30; s.target = null;
          ev(W, { k: 'block', x: gx, y: standY(W, g), jaw: s.jaw, bulk: g.bulk });
        }
      } else if (!moved) {
        // can't follow it into the water
        // it gives up and wanders off to the far end of its bank for a while
        if (W.sw.refuge) {
          ev(W, { k: 'refuge', x: px(s.x), y: W.waterY, to: gx });
          s.roamX = x < 200 ? LEFT + (W.rand() % 50) : RIGHT - (W.rand() % 50);
          s.roamT = 260;
          s.scan = -110;
          s.state = 'roam'; s.target = null;
        } else { s.state = 'roam'; s.target = null; s.roamT = 0; }
      }
      return;
    }
    // roam: hunters drift to where the light is, and wander
    if (--s.roamT <= 0 || Math.abs(s.roamX - x) < 3) {
      s.roamT = 200;
      s.roamX = (W.rand() % 5 !== 0) ? clamp(W.lamp.x + (W.rand() % 81) - 40, LEFT, RIGHT) : LEFT + (W.rand() % (RIGHT - LEFT));
    }
    moveToward(W, s, s.roamX * SUB, (spd * 2) / 3 | 0, W.sw.refuge ? reach : 99);
  }
  // Which way a stalker is looking: at its prey while hunting; otherwise mostly the way it walks,
  // with a glance back now and then.
  const LOOK_CYCLE = 80, LOOK_BACK = 34;
  function lookOf(s) {
    if (s.state === 'hunt') return s.dir;
    return ((s.age + s.id * 7) % LOOK_CYCLE) < LOOK_CYCLE - LOOK_BACK ? s.dir : -s.dir;
  }
  function killS(W, s, cause) {
    s.dead = cause;
    ev(W, { k: 'stalker-death', cause, x: px(s.x), y: standY(W, s) });
  }

  // ---- what the panels show --------------------------------------------------------------------
  function traits(W) {
    const legs = new Array(MAXT + 1).fill(0), bulk = new Array(MAXT + 1).fill(0);
    for (const g of W.herd) { legs[g.legs]++; bulk[g.bulk]++; }
    let sl = -1, sj = -1;
    for (const s of W.stalkers) { if (s.legs > sl) sl = s.legs; if (s.jaw > sj) sj = s.jaw; }
    return { legs, bulk, stalkLegs: sl, stalkJaw: sj };
  }
  function meanOf(list, key) { return list.length ? list.reduce((a, c) => a + c[key], 0) / list.length : 0; }

  const COLD_BULK = 4;  // from this bulk up, winter's cold costs nothing
  return {
    COLD_BULK, SUB, DAY, STEPS, TICKS, LEFT, RIGHT, BANK, TOP, FLOOR, CELL, NC, PLANT_MAX, MAXT, LAMP_Y, WATER_LEVELS, FLOOD_Y,
    SCENARIOS, create, step, takeEvents, setLamp, setBeam, setWater, lightAt, depthAt, waterYFor, sightOf,
    reachG, reachS, speedG, speedS, lookOf, maxE, traits, meanOf, px, standY,
  };
})();

if (typeof module !== 'undefined') module.exports = SelSim;
