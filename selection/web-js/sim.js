// Selection: the simulation. A side-view terrarium where a grazing line and a stalking line both
// really evolve. The player never touches a creature. Before each season they lay out the tank's
// floor, a few slots at a time (food plots, rocks the small can hide under, pools only long legs
// can wade), and then watch the season run: who eats, who hides, who is caught, who breeds.
//
// Integer-only and deterministic: positions in 1/16 px. Switches turn each mechanic off for the
// gates: hide, wade, jaw, cold, inherit, reach, water, drink. Reeds (`reeds`, food in a pool only
// long legs reach) are off: no fresh player tied them to legs, and pools lowering a flood (`drink`)
// answered the flood better.
const SelSim = (() => {
  'use strict';
  const SUB = 16;
  const STEPS = 2;               // steps per 15 FPS frame at normal speed (FAST is 6)
  const TICKS = 15 * STEPS;      // steps per second of play at normal speed
  const SEASON = 720;            // steps in a season: 24 s at normal speed
  const LEFT = 8, RIGHT = 392;   // where creatures can walk, in px
  const BANK = 214;              // the floor's surface
  const TOP = 16, FLOOR = 256;
  const SLOTS = 8, SLOT_W = 48;  // the floor is laid out in eight slots
  const CELL = 4, NC = 100;      // plant cells across the tank
  const PLANT_MAX = 16, GRASS_MAX = 3;
  const MAXT = 7;                // traits run 0..7
  const HERD_CAP = 48, STALK_CAP = 8;
  const POOL_D = 10;             // a pool's depth in its middle
  const FLOOD_H = 7;             // how far a flood lifts the water over the floor (without the drink rule)
  const FLOOD_MAX = 11;          // with it: how far a flood lifts the water with no pool dug
  const DRINK = 2;               // how much lower each pool keeps it (the flood fills the pools first)
  const FLOOD_MIN = 3;           // however many pools
  const HIDE_SIZE = 2;           // the biggest body that fits under a rock
  const ROCK_ROOM = 8;           // how many fit under one rock
  const CHANGES = 3;             // slots the player may change before each season
  const COLD_SIZE = 4;           // from this size up, winter's cold costs nothing
  const PODS_GROW = 10;           // steps per plant unit on a pod cane (a plot takes 7)
  const TALL_SIZE = 4;           // from this size up, a grazer reaches the heads of tall stalks
  const WET = 1;                 // a pool waters the slots beside it: green through a drought, rotting in a flood
  const ROT = 24;                // in a flood, steps per plant unit a waterlogged plant loses
  const REED_D = 8;              // reeds grow where a pool is at least this deep: only legs 3+ stand there
  const REED_GROW = 8;           // steps per plant unit on a reed
  const SCARED = 150;            // steps a grazer stays scared after a stalker came at it
  const KINDS = ['empty', 'plot', 'rock', 'pool', 'tall'];
  const E = 0, P = 1, R = 2, W_ = 3, T = 4;
  const grows = (k) => k === P || k === T;

  // ---- the scenarios ---------------------------------------------------------------------------
  // Each is a run of seasons with a known forecast. A season is calm, winter, a flood or a
  // drought, and may bring stalkers in from one side. The goal: at least `target` alive at the
  // end of the last season. `layout` is the floor at the start, one letter a slot.
  // The stalker lines: a jaw (what size it can eat) and legs (how deep it can wade).
  const LINES = {
    snappers: { legs: 1, jaw: 3 },   // small mouths on short legs
    waders: { legs: 5, jaw: 3 },     // small mouths on long legs: they walk through pools
    jaws: { legs: 1, jaw: 7 },       // big mouths on short legs
    stilts: { legs: 5, jaw: 7 },     // big mouths on long legs
  };
  const line = (name, n, from) => ({ ...LINES[name], line: name, n, from });
  const SCENARIOS = [
    // the guided level: played exactly as taught (one plot, then one pool) it wins 37 of 40
    { id: 'first-light', name: 'FIRST LIGHT', target: 12, layout: 'P.......',
      herd: { n: 12, size: [1, 4], legs: [1, 4] },
      seasons: [
        { kind: 'calm' },
        { kind: 'calm', stalkers: [line('snappers', 2, 1)] },
      ] },
    // ends on a flood: pods beside the pools that walled the jaws out rot, and the more pools, the
    // lower it rises (a pods-inside-two-pools layout set once had won it with a winter). The jaws
    // come from both sides: from one side only, plots everywhere set once won half the games.
    { id: 'jaws', name: 'JAWS', target: 27, layout: 'P..T..P.',
      herd: { n: 16, size: [1, 4], legs: [1, 4] },
      seasons: [
        { kind: 'calm' },
        { kind: 'calm', stalkers: [line('jaws', 2, 0), line('jaws', 2, 1)] },
        { kind: 'calm', stalkers: [line('waders', 3, 0)] },
        { kind: 'flood' },
      ] },
    { id: 'winter', name: 'LONG WINTER', target: 27, layout: 'P..P..P.',
      herd: { n: 16, size: [1, 4], legs: [1, 4] },
      seasons: [
        { kind: 'calm', stalkers: [line('jaws', 2, 0), line('jaws', 2, 1)] },
        { kind: 'calm' },
        { kind: 'winter' },
        { kind: 'winter' },
      ] },
    { id: 'flood', name: 'HIGH WATER', target: 18, layout: 'P..P..P.',
      herd: { n: 16, size: [1, 4], legs: [1, 4] },
      seasons: [
        { kind: 'calm', stalkers: [line('jaws', 3, 0)] },
        { kind: 'winter' },
        { kind: 'flood' },
        { kind: 'drought' },
      ] },
    { id: 'big-jaws', name: 'BIG JAWS', target: 13, layout: 'P..P..P.',
      herd: { n: 16, size: [1, 4], legs: [1, 4] },
      seasons: [
        { kind: 'calm' },
        { kind: 'winter' },
        { kind: 'drought', stalkers: [line('jaws', 2, 0), line('jaws', 2, 1)] },
        { kind: 'flood', stalkers: [line('waders', 3, 1)] },
      ] },
  ];

  function rnd(W) {
    let s = W.rs >>> 0;
    s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0;
    W.rs = s;
    return s;
  }
  const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
  const px = (v) => v >> 4;
  const slotOf = (x) => clamp(Math.floor((x - LEFT) / SLOT_W), 0, SLOTS - 1);
  const slotX = (i) => LEFT + i * SLOT_W;
  const slotMid = (i) => LEFT + i * SLOT_W + (SLOT_W >> 1);
  const parseLayout = (s) => Array.from(s).map((c) => (c === 'P' ? P : c === 'R' ? R : c === 'W' ? W_ : c === 'T' ? T : E));
  const layoutString = (L) => L.map((k) => '.PRWT'[k]).join('');

  // ---- the floor -------------------------------------------------------------------------------
  function buildGround(W) {
    const g = W.ground;
    for (let x = 0; x < 400; x++) g[x] = BANK;
    for (let i = 0; i < SLOTS; i++) {
      if (W.layout[i] !== W_) continue;
      for (let u = 0; u < SLOT_W; u++) {
        const d = Math.min(POOL_D, Math.min(u + 1, SLOT_W - u) - 1);
        g[slotX(i) + u] = BANK + Math.max(0, d);
      }
    }
    // which plant cells a pool keeps watered through a drought: every cell of the slots beside it
    for (let c = 0; c < NC; c++) {
      const x = c * CELL + 2;
      W.wet[c] = x >= LEFT && x < RIGHT && slotWet(W, slotOf(x)) ? 1 : 0;
    }
  }
  // Is slot i watered through a drought (a pool in it or beside it)?
  function slotWet(W, i) {
    for (let j = Math.max(0, i - WET); j <= Math.min(SLOTS - 1, i + WET); j++) if (W.layout[j] === W_) return true;
    return false;
  }
  // Which slots only long legs reach: the floor between pools splits into runs, and a run the
  // herd mostly isn't in can be reached only by wading a pool (legs that stand in POOL_D).
  function fenced(W) {
    const run = new Array(SLOTS).fill(-1);
    let r = -1;
    for (let i = 0; i < SLOTS; i++) { if (W.layout[i] === W_) continue; if (i === 0 || W.layout[i - 1] === W_) r++; run[i] = r; }
    const count = new Array(r + 1).fill(0);
    for (const g of W.herd) { const k = run[slotOf(px(g.x))]; if (k >= 0) count[k]++; }
    let main = 0;
    for (let k = 1; k <= r; k++) if (count[k] > count[main]) main = k;
    return run.map((k) => k >= 0 && k !== main);
  }
  // How far the coming (or running) flood lifts the water over the floor: every pool on the floor
  // takes some of it, so the more pools, the lower it rises.
  function floodH(W) {
    if (!W.sw.drink) return FLOOD_H;
    let n = 0;
    for (let i = 0; i < SLOTS; i++) if (W.layout[i] === W_) n++;
    return Math.max(FLOOD_MIN, FLOOD_MAX - DRINK * n);
  }
  const depthAt = (W, x) => Math.max(0, W.ground[clamp(x, 0, 399)] - W.waterY);
  // the deepest water between two points (what a walker must wade through)
  function deepest(W, a, b) {
    let m = 0;
    const lo = Math.min(a, b), hi = Math.max(a, b);
    for (let x = lo; x <= hi; x++) { const d = depthAt(W, x); if (d > m) m = d; }
    return m;
  }

  // ---- creating a world ------------------------------------------------------------------------
  function create(scenario, seed, switches = {}) {
    const def = SCENARIOS[scenario];
    const sw = { hide: true, wade: true, jaw: true, cold: true, inherit: true, reach: true, water: true, reeds: false, drink: true, ...switches };
    const W = {
      def, scenarioIndex: scenario, seed, sw, rs: ((seed * 2654435761) ^ (scenario * 97 + 13)) >>> 0 || 1,
      t: 0, season: 0, st: 0, phase: 'layout', over: null, why: '',
      layout: parseLayout(def.layout), start: parseLayout(def.layout),
      ground: new Int16Array(400), waterY: BANK, waterBase: BANK, floodH: FLOOD_H,
      plants: new Uint8Array(NC), acc: new Uint8Array(NC), wet: new Uint8Array(NC),
      herd: [], stalkers: [], nextId: 1,
      events: [], deaths: { eaten: 0, starved: 0, drowned: 0, frozen: 0, old: 0 },
      seasonDeaths: { eaten: 0, starved: 0, drowned: 0, frozen: 0, old: 0 },
      births: 0, blocks: 0, hides: 0, kills: 0, maxGen: 0, pending: 0, seasonAfraid: 0,
      history: [], first: {},
    };
    W.cur = current(W);
    for (let i = 0; i < 4; i++) rnd(W);
    buildGround(W);
    for (let c = 0; c < NC; c++) W.plants[c] = grows(cellKind(W, c)) ? 8 : cellKind(W, c) === E ? 2 : 0;
    const h = def.herd;
    for (let i = 0; i < h.n; i++) {
      const size = h.size[0] + (rnd(W) % (h.size[1] - h.size[0] + 1));
      const legs = h.legs[0] + (rnd(W) % (h.legs[1] - h.legs[0] + 1));
      const x = 40 + (rnd(W) % 320);
      const g = grazer(W, x, size, legs, 0);
      g.e = (maxE(g) * 9) / 10 | 0;
      g.age = rnd(W) % 300;
      W.herd.push(g);
    }
    settle(W);
    return W;
  }
  function grazer(W, x, size, legs, gen) {
    return { id: W.nextId++, x: x * SUB, dir: rnd(W) & 1 ? 1 : -1, size, legs, e: 0, age: 0, gen,
      tx: -1, scan: rnd(W) % 6, drown: 0, flee: 0, blocked: 0, blockedBy: 0, eating: 0, bite: 0, hidden: -1, calm: 0, scared: 0,
      life: 1100 + (rnd(W) % 500) };
  }
  function stalker(W, x, legs, jaw, gen) {
    return { id: W.nextId++, x: x * SUB, dir: x < 200 ? 1 : -1, legs, jaw, e: 4200, age: 0, gen, state: 'roam',
      target: null, t: 0, roamX: x, roamT: 0, scan: rnd(W) % 4, drown: 0, misses: 0, exit: 0 };
  }
  const maxE = (g) => 1500 + g.size * 300;
  const STALK_MAX = 6000;
  const reachOf = (c) => 3 + c.legs * 2;
  const speedG = (g) => 8 + g.legs * 2;
  const speedS = (s) => 18 + s.legs;
  const upkeepG = (W, g) => 3 + g.size + g.legs + (W.cur.kind === 'winter' && W.sw.cold ? Math.max(0, COLD_SIZE - g.size) * 5 : 0);
  const cellKind = (W, c) => { const x = c * CELL + 2; return x < LEFT || x >= RIGHT ? -1 : W.layout[slotOf(x)]; };
  // Reeds: in the deep middle of a pool, where only long legs can stand to graze them.
  const reedCell = (W, c) => W.sw.reeds && cellKind(W, c) === W_ && W.ground[c * CELL + 2] - BANK >= REED_D;
  // Tall stalks hold their heads up where only a big body reaches.
  const canEat = (W, g, c) => !(W.sw.reach && g.size < TALL_SIZE && cellKind(W, c) === T);

  // ---- the player's layout ---------------------------------------------------------------------
  // How many slots differ from the layout the season started with.
  function changes(W) { let n = 0; for (let i = 0; i < SLOTS; i++) if (W.layout[i] !== W.start[i]) n++; return n; }
  // The first layout of a scenario is free; after that, CHANGES slots a season.
  const budget = (W) => (W.season === 0 ? SLOTS : CHANGES);
  // Set a slot. Refused when it would go over the budget, or outside the layout phase.
  function setSlot(W, i, kind) {
    if (W.phase !== 'layout' || i < 0 || i >= SLOTS) return false;
    const was = W.layout[i];
    if (was === kind) return true;
    W.layout[i] = kind;
    if (changes(W) > budget(W)) { W.layout[i] = was; return false; }
    buildGround(W);
    return true;
  }
  // The layout as close to `target` as the change budget allows, slot by slot from the left.
  function applyLayout(W, target) {
    const T = typeof target === 'string' ? parseLayout(target) : target;
    for (let i = 0; i < SLOTS; i++) if (T[i] !== W.layout[i]) setSlot(W, i, T[i]);
  }
  function current(W) { return W.def.seasons[Math.min(W.season, W.def.seasons.length - 1)]; }

  // Start the season with the layout as it stands.
  function begin(W) {
    if (W.phase !== 'layout' || W.over) return;
    buildGround(W);
    for (let c = 0; c < NC; c++) {
      const k = cellKind(W, c);
      // a pool kept from last season keeps its reeds; a pool just dug starts bare
      const keep = reedCell(W, c) && W.start[slotOf(c * CELL + 2)] === W_;
      if (keep) continue;
      if (!grows(k) && W.plants[c] > GRASS_MAX) W.plants[c] = k === E ? GRASS_MAX : 0;
      if (k === R || k === W_) W.plants[c] = 0;
    }
    settle(W);
    W.cur = current(W);
    W.floodH = floodH(W);
    W.phase = 'run';
    W.st = 0;
    W.seasonDeaths = { eaten: 0, starved: 0, drowned: 0, frozen: 0, old: 0 };
    W.seasonAfraid = 0;
    W.arrived = false;
    W.seasonStart = { n: W.herd.length, size: meanOf(W.herd, 'size'), legs: meanOf(W.herd, 'legs'), births: W.births };
    ev(W, { k: 'season', season: W.season, kind: W.cur.kind });
    if (W.cur.kind === 'drought' && W.sw.water) {
      let dry = 0, wet = 0;
      for (let c = 0; c < NC; c++) if (grows(cellKind(W, c))) { if (W.wet[c]) wet++; else dry++; }
      if (dry) ev(W, { k: 'dry', dry, wet });
    }
    if (W.cur.kind === 'flood' && W.sw.drink && W.floodH < FLOOD_MAX) ev(W, { k: 'drink', h: W.floodH });
    if (W.cur.kind === 'flood' && W.sw.water) {
      let soaked = 0;
      for (let c = 0; c < NC; c++) if (grows(cellKind(W, c)) && W.wet[c]) soaked++;
      if (soaked) ev(W, { k: 'soak', soaked });
    }
  }
  // Creatures left standing where a pool was dug walk out to where they can stand.
  function settle(W) {
    for (const c of [...W.herd, ...W.stalkers]) {
      const x = px(c.x);
      if (depthAt(W, x) <= reachOf(c)) continue;
      for (let d = 1; d < 60; d++) {
        for (const nx of [x - d, x + d]) if (nx >= LEFT && nx <= RIGHT && depthAt(W, nx) <= reachOf(c)) { c.x = nx * SUB; d = 99; break; }
      }
    }
  }

  function ev(W, e) { W.events.push(e); }
  function takeEvents(W) { return W.events.splice(0, W.events.length); }
  function firstTime(W, what, e) { if (!W.first[what]) { W.first[what] = true; ev(W, { k: 'first', what, ...(e || {}) }); } }

  function mutate(W, v, lo = 0, hi = MAXT) {
    const k = rnd(W) % 5;
    if (k === 0) return clamp(v - 1, lo, hi);
    if (k === 1) return clamp(v + 1, lo, hi);
    return v;
  }
  // Without inheritance a child is drawn from the starting spread, not from its parent.
  function childTrait(W, v, range) {
    if (!W.sw.inherit) return range[0] + (rnd(W) % (range[1] - range[0] + 1));
    return mutate(W, v);
  }

  function kill(W, g, cause) {
    g.dead = cause;
    W.deaths[cause]++;
    W.seasonDeaths[cause]++;
    // starved while a stalker kept it off the food
    const afraid = cause === 'starved' && g.scared > 0;
    if (afraid) W.seasonAfraid++;
    ev(W, { k: 'death', cause, x: px(g.x), y: standY(W, g), size: g.size, legs: g.legs, afraid });
  }
  function standY(W, c) { return W.ground[clamp(px(c.x), 0, 399)]; }

  // ---- one step --------------------------------------------------------------------------------
  function step(W) {
    if (W.over || W.phase !== 'run') return;
    const cur = W.cur;
    W.t++;
    W.st++;

    // the water: a flood rises over the first quarter, holds, and falls away at the end
    let wy = BANK;
    if (cur.kind === 'flood') {
      const fh = W.floodH;
      const rise = Math.min(fh, Math.floor((W.st * fh * 4) / SEASON));
      const fall = Math.max(0, Math.floor(((W.st - (SEASON * 4) / 5) * fh * 5) / SEASON));
      wy = BANK - Math.max(0, rise - fall);
    }
    if (wy !== W.waterY) { if (wy < W.waterY && !W.first.flood) firstTime(W, 'flood'); W.waterY = wy; }

    // stalkers come in a little way into the season, so the player sees them arrive
    if (!W.arrived && W.st >= 60) {
      W.arrived = true;
      for (const a of cur.stalkers || []) {
        for (let k = 0; k < a.n; k++) {
          // they climb in over the glass on their side, onto the first ground they can stand on
          let x = a.from ? RIGHT - 4 - k * 12 : LEFT + 4 + k * 12;
          while (W.sw.wade && x > LEFT && x < RIGHT && depthAt(W, x) > reachOf({ legs: a.legs })) x += a.from ? -2 : 2;
          W.stalkers.push(stalker(W, x, a.legs, a.jaw, 0));
        }
        ev(W, { k: 'arrive', n: a.n, from: a.from, jaw: a.jaw });
      }
    }

    // plants grow on plots, a little grass on bare floor
    // a drought dries out every plant a pool doesn't water (without that rule, all grow slowly);
    // a flood waterlogs the plants a pool waters, so they rot while the rest keep growing
    const dry = cur.kind === 'drought';
    const soak = cur.kind === 'flood' && W.sw.water;
    const slow = cur.kind === 'winter' ? 4 : dry && !W.sw.water ? 3 : 1;
    for (let c = 0; c < NC; c++) {
      const k = cellKind(W, c);
      if (grows(k)) {
        if (depthAt(W, c * CELL + 2) > W.floodH) continue;
        if (dry && W.sw.water && !W.wet[c]) continue;
        if (soak && W.wet[c]) { if (++W.acc[c] >= ROT) { W.acc[c] = 0; if (W.plants[c]) W.plants[c]--; } continue; }
        // pods grow slower than a plot in spring, but the frost doesn't slow them
        // a plot frosts over in winter and grows nothing; pods keep growing through it
        if (slow === 4 && !(k === T && W.sw.reach)) continue;
        const per = k === T && W.sw.reach ? (slow === 4 ? 10 : PODS_GROW * (slow === 3 ? 2 : 1)) : 7 * slow;
        if (++W.acc[c] >= per) { W.acc[c] = 0; if (W.plants[c] < PLANT_MAX) W.plants[c]++; }
      } else if (reedCell(W, c)) {
        // reeds stand in their own pool: a drought doesn't touch them, a flood drowns them
        if (W.waterY < BANK) continue;
        const per = REED_GROW * (slow === 4 ? 4 : 1);
        if (++W.acc[c] >= per) { W.acc[c] = 0; if (W.plants[c] < PLANT_MAX) W.plants[c]++; }
      } else if (k === E) {
        if (dry && W.sw.water && !W.wet[c]) continue;
        if (++W.acc[c] >= 50 * slow) { W.acc[c] = 0; if (W.plants[c] < GRASS_MAX) W.plants[c]++; }
      }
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
    // a rock's room is counted again each step
    if (W.herd.length === 0) { W.over = 'loss'; W.why = 'extinct'; endSeason(W); ev(W, { k: 'over', outcome: 'loss' }); return; }
    if (W.st >= SEASON) endSeason(W);
  }

  function endSeason(W) {
    W.history.push({ season: W.season, kind: W.cur.kind, layout: layoutString(W.layout), n: W.herd.length,
      size: meanOf(W.herd, 'size'), legs: meanOf(W.herd, 'legs'), deaths: { ...W.seasonDeaths }, afraid: W.seasonAfraid, start: W.seasonStart,
      born: W.births - W.seasonStart.births });
    if (W.over) return;
    W.season++;
    if (W.season >= W.def.seasons.length) {
      const ok = W.herd.length >= W.def.target;
      W.over = ok ? 'win' : 'loss';
      W.why = ok ? 'alive' : 'too-few';
      ev(W, { k: 'over', outcome: W.over });
      return;
    }
    W.phase = 'layout';
    W.start = W.layout.slice();
    // the season's stalkers climb back out of the tank
    if (W.stalkers.length) ev(W, { k: 'leave', n: W.stalkers.length });
    W.stalkers = [];
    W.waterY = BANK;
    for (const g of W.herd) { g.hidden = -1; g.flee = 0; }
    ev(W, { k: 'season-end', season: W.season - 1 });
  }

  function moveToward(W, c, tx, spd) {
    const x = c.x, d = tx - x;
    if (d === 0) return false;
    const stepv = clamp(d, -spd, spd);
    const nx = clamp(x + stepv, LEFT * SUB, RIGHT * SUB);
    c.dir = stepv > 0 ? 1 : -1;
    if (W.sw.wade) {
      const dn = depthAt(W, px(nx));
      if (dn > reachOf(c) && dn >= depthAt(W, px(x))) return false; // too deep ahead
    }
    c.x = nx;
    return true;
  }
  const canReach = (W, c, from, to) => !W.sw.wade || deepest(W, from, to) <= reachOf(c);

  const BIRTH_FOOD = 14, CROWD = 2;
  // how many others graze within a body's length
  function crowd(W, g, x) { let n = 0; for (const o of W.herd) if (o !== g && !o.dead && Math.abs(px(o.x) - x) < 10) n++; return n; }
  function rockRoom(W, i) { let n = 0; for (const g of W.herd) if (g.hidden === i && !g.dead) n++; return ROCK_ROOM - n; }

  function stepGrazer(W, g) {
    g.age++;
    if (g.age > g.life) return kill(W, g, 'old');
    const cold = W.cur.kind === 'winter' && W.sw.cold && g.size < COLD_SIZE;
    // lying still under a rock costs half as much
    g.e -= g.hidden >= 0 ? (upkeepG(W, g) + 1) >> 1 : upkeepG(W, g);
    if (g.e <= 0) return kill(W, g, cold ? 'frozen' : 'starved');
    const x = px(g.x), reach = reachOf(g), spd = speedG(g);
    const d = depthAt(W, x);
    if (d > reach && W.sw.wade) {
      // out of its depth: struggle toward the shallower side
      if (++g.drown > 50) return kill(W, g, 'drowned');
      if (!W.first.drown) firstTime(W, 'drown', { x });
      const l = depthAt(W, x - 8), r = depthAt(W, x + 8);
      g.x = clamp(g.x + (l < r ? -spd : spd) / 2, LEFT * SUB, RIGHT * SUB);
      g.hidden = -1;
      return;
    }
    g.drown = 0;
    if (g.blocked > 0) g.blocked--;
    // danger: a stalker that could eat it, close or coming for it
    let threat = null, td = 1e9;
    for (const s of W.stalkers) {
      if (s.state !== 'hunt' && s.state !== 'roam') continue;
      if (W.sw.jaw && g.size > s.jaw) continue;   // too big for that mouth: it stands its ground
      const dd = Math.abs(px(s.x) - x);
      const near = s.state !== 'hunt' ? 12 : s.target === g ? 60 : W.sw.hide && g.size <= HIDE_SIZE ? 40 : 20;
      if (dd < near && dd < td) { td = dd; threat = s; }
    }
    if (g.hidden >= 0) {
      // under a rock: stay until nothing has come near for a while
      g.eating = 0;
      if (threat) g.calm = 0; else if (++g.calm > 45) { g.hidden = -1; g.calm = 0; }
      return;
    }
    if (threat) {
      g.eating = 0;
      g.scared = SCARED;
      if (!g.flee) g.flee = 1;
      const sx = px(threat.x), sr = reachOf(threat);
      const notPast = (c) => !((c - x) * (sx - x) > 0 && Math.abs(sx - x) <= Math.abs(c - x) + 4);
      // a rock to get under?
      if (W.sw.hide && g.size <= HIDE_SIZE) {
        let best = -1, bd = 1e9;
        for (let i = 0; i < SLOTS; i++) {
          if (W.layout[i] !== R) continue;
          const c = slotMid(i), dc = Math.abs(c - x);
          if (dc > 80 || !notPast(c) || !canReach(W, g, x, c) || rockRoom(W, i) <= 0) continue;
          if (dc < bd) { bd = dc; best = i; }
        }
        if (best >= 0) {
          const c = slotMid(best);
          if (Math.abs(c - x) <= 6) {
            g.hidden = best; g.calm = 0; W.hides++;
            ev(W, { k: 'hide', x: c, id: g.id });
            return;
          }
          moveToward(W, g, c * SUB, (spd * 3) >> 1);
          return;
        }
      }
      // water it can stand in and the stalker can't?
      if (W.sw.wade) {
        let best = -1, bd = 1e9;
        for (let c = x - 80; c <= x + 80; c += 2) {
          if (c < LEFT || c > RIGHT) continue;
          const dc = depthAt(W, c);
          if (dc <= reach && dc > sr && Math.abs(c - x) < bd && notPast(c) && canReach(W, g, x, c)) { bd = Math.abs(c - x); best = c; }
        }
        if (best >= 0) { moveToward(W, g, best * SUB + 8, (spd * 3) >> 1); return; }
      }
      moveToward(W, g, g.x + (x < sx ? -1 : 1) * 64 * SUB, (spd * 3) >> 1);
      return;
    }
    g.flee = 0;
    if (g.scared > 0) g.scared--;
    const mx = maxE(g);
    // births only on rich, uncrowded pasture: a grazed-down or crowded patch stops breeding
    // before its young would starve
    if (g.e >= (mx * 85) / 100 && g.age >= 180 && W.plants[x >> 2] >= BIRTH_FOOD && canEat(W, g, x >> 2)
      && W.herd.length + W.pending < HERD_CAP && crowd(W, g, x) < CROWD) {
      const h = W.def.herd;
      const child = grazer(W, clamp(x + (rnd(W) % 5) - 2, LEFT, RIGHT), childTrait(W, g.size, h.size), childTrait(W, g.legs, h.legs), g.gen + 1);
      // born in the reeds with legs too short for them: it wades to the nearest ground it can stand on
      if (W.sw.wade && depthAt(W, px(child.x)) > reachOf(child)) {
        const cx = px(child.x);
        for (let d = 1; d < 60; d++) {
          const nx = [cx - d, cx + d].find((v) => v >= LEFT && v <= RIGHT && depthAt(W, v) <= reachOf(child));
          if (nx !== undefined) { child.x = nx * SUB; break; }
        }
      }
      child.e = (maxE(child) * 60) / 100 | 0;
      g.e -= child.e + 300;
      g.birth = child;
      W.pending++;
      W.births++;
      if (child.gen > W.maxGen) W.maxGen = child.gen;
      if (W.sw.inherit && (child.size !== g.size || child.legs !== g.legs)) firstTime(W, 'mutation');
      ev(W, { k: 'birth', x: px(child.x), y: standY(W, child), gen: child.gen });
      return;
    }
    if (g.e < (mx * 9) / 10) {
      if (++g.scan >= 6) {
        g.scan = 0;
        let best = -1, bs = 0;
        for (let c = Math.max(0, ((x - 96) >> 2)); c <= Math.min(NC - 1, (x + 96) >> 2); c++) {
          const p = W.plants[c];
          if (p < 2) continue;
          if (!canEat(W, g, c)) {
            // rich stalks overhead it can't reach: it stretches up for them
            if (p >= 6 && Math.abs(c * CELL + 2 - x) < 24) {
              if (!g.stretch) { ev(W, { k: 'stretch', x, size: g.size }); firstTime(W, 'stretch', { x }); }
              g.stretch = 12;
            }
            continue;
          }
          const cx = c * CELL + 2;
          if (W.sw.wade && depthAt(W, cx) > reach) continue;
          const sc = p * 6 - Math.abs(cx - x);
          if (sc > bs && canReach(W, g, x, cx)) { bs = sc; best = cx; }
        }
        g.tx = best;
        if (best < 0) {
          // nothing in reach: does it see food over water it can't wade?
          for (let c = Math.max(0, ((x - 96) >> 2)); c <= Math.min(NC - 1, (x + 96) >> 2); c++) {
            if (W.plants[c] >= 6 && !canReach(W, g, x, c * CELL + 2)) { g.balk = 12; break; }
          }
        }
      }
      if (g.balk > 0) g.balk--;
      if (g.stretch > 0) g.stretch--;
      const c = x >> 2;
      if (W.plants[c] > 0 && canEat(W, g, c) && (g.tx < 0 || Math.abs(g.tx - x) < 3 || W.plants[c] * 6 >= (W.plants[g.tx >> 2] || 0) * 6 - Math.abs(g.tx - x))) {
        // a bigger mouth takes more of a rich patch in one go
        if (++g.bite >= 3) {
          g.bite = 0;
          const take = Math.min(W.plants[c], 1 + (g.size >> 1));
          W.plants[c] -= take;
          g.e += 55 * take;
          if (reedCell(W, c)) { ev(W, { k: 'reed', x, legs: g.legs }); firstTime(W, 'reed', { x }); }
        }
        g.eating = 4;
        return;
      }
      if (g.tx >= 0) { moveToward(W, g, g.tx * SUB + 8, spd); return; }
      // nothing in sight: wander toward the middle of the tank
      if ((W.t + g.id) % 3 === 0) moveToward(W, g, (g.dir > 0 ? RIGHT : LEFT) * SUB, spd);
      if ((W.t + g.id * 7) % 90 === 0) g.dir = -g.dir;
      return;
    }
    if (g.eating > 0) g.eating--;
    if ((W.t + g.id * 7) % 40 === 0) g.dir = -g.dir;
    if ((W.t + g.id) % 4 === 0) moveToward(W, g, g.x + g.dir * SUB, 4);
  }

  function stepStalker(W, s) {
    s.age++;
    if (s.age > 2400) return killS(W, s, 'old');
    s.e -= 5 + s.legs + (s.jaw >> 1) + (W.cur.kind === 'winter' && W.sw.cold ? 4 : 0);
    if (s.e <= 0) return killS(W, s, W.cur.kind === 'winter' && W.sw.cold ? 'frozen' : 'starved');
    const x = px(s.x), reach = reachOf(s), spd = speedS(s);
    if (depthAt(W, x) > reach && W.sw.wade) {
      if (++s.drown > 60) return killS(W, s, 'drowned');
      const l = depthAt(W, x - 8), r = depthAt(W, x + 8);
      s.x = clamp(s.x + (l < r ? -spd : spd) / 2, LEFT * SUB, RIGHT * SUB);
      s.state = 'roam'; s.target = null;
      return;
    }
    s.drown = 0;
    if (s.state === 'leave') {
      // it has given up on this tank: it walks to the nearer side and climbs out
      const ex = s.exit;
      if (!moveToward(W, s, ex * SUB, spd) || Math.abs(px(s.x) - ex) <= 2) { s.dead = 'left'; ev(W, { k: 'climb-out', x: px(s.x) }); }
      return;
    }
    if (s.state === 'eat' || s.state === 'stun') {
      if (--s.t <= 0) s.state = 'roam';
      return;
    }
    if (s.e >= 5000 && s.age >= 300 && W.stalkers.length < STALK_CAP) {
      const child = stalker(W, x, mutate(W, s.legs, 0, MAXT), mutate(W, s.jaw, 1, MAXT), s.gen + 1);
      child.e = 3000;
      s.e -= 3400;
      child.dir = s.dir;
      s.birth = child;
      ev(W, { k: 'stalker-born', x });
    }
    if (++s.scan >= 4) {
      s.scan = 0;
      let best = null, bd = 1e9;
      for (const g of W.herd) {
        if (g.dead || g.hidden >= 0) continue;
        const gx = px(g.x), dd = Math.abs(gx - x);
        if (dd > 80) continue;
        if (g.blockedBy === s.id && g.blocked > 0) continue;
        if (W.sw.wade && depthAt(W, gx) > reach) continue;
        if (dd < bd) { bd = dd; best = g; }
      }
      if (best && s.state !== 'hunt') ev(W, { k: 'spot', x, to: px(best.x) });
      s.target = best;
      s.state = best ? 'hunt' : 'roam';
    }
    if (s.state === 'hunt' && s.target && !s.target.dead) {
      const g = s.target, gx = px(g.x);
      if (g.hidden >= 0) {
        // it got under a rock: the stalker stops at the rock and gives up
        ev(W, { k: 'balked', x, to: gx, why: 'rock' });
        if (W.sw.hide) firstTime(W, 'hide-save', { x: gx });
        s.state = 'roam'; s.target = null;
        s.roamX = gx < 200 ? RIGHT - (rnd(W) % 60) : LEFT + (rnd(W) % 60);
        s.roamT = 220; s.scan = -90;
        miss(W, s);
        return;
      }
      const moved = moveToward(W, s, g.x, spd);
      if (Math.abs(gx - px(s.x)) <= 3) {
        if (!W.sw.jaw || s.jaw >= g.size) {
          kill(W, g, 'eaten');
          W.kills++;
          s.e = Math.min(STALK_MAX, s.e + 1000 + g.size * 150);
          s.state = 'eat'; s.t = 30 + s.jaw * 2; s.target = null;
          ev(W, { k: 'kill', x: gx, jaw: s.jaw, size: g.size });
        } else {
          W.blocks++;
          g.blocked = 90; g.blockedBy = s.id;
          s.state = 'stun'; s.t = 30; s.target = null;
          miss(W, s);
          ev(W, { k: 'block', x: gx, y: standY(W, g), jaw: s.jaw, size: g.size });
          firstTime(W, 'block', { x: gx });
        }
      } else if (!moved) {
        // can't follow it into the water: it gives up for a while
        ev(W, { k: 'refuge', x: px(s.x), y: W.waterY, to: gx });
        firstTime(W, 'wade-save', { x: gx });
        s.roamX = x < 200 ? LEFT + (rnd(W) % 60) : RIGHT - (rnd(W) % 60);
        s.roamT = 200;
        s.scan = -60;
        miss(W, s);
        s.state = 'roam'; s.target = null;
      }
      return;
    }
    // roam: stalkers drift to where the herd feeds, and wander
    if (--s.roamT <= 0 || Math.abs(s.roamX - x) < 3) {
      s.roamT = 160;
      const plots = [];
      for (let i = 0; i < SLOTS; i++) if (grows(W.layout[i])) plots.push(slotMid(i));
      s.roamX = plots.length && rnd(W) % 4 ? plots[rnd(W) % plots.length] + (rnd(W) % 41) - 20 : LEFT + (rnd(W) % (RIGHT - LEFT));
    }
    moveToward(W, s, s.roamX * SUB, (spd * 2) / 3 | 0);
  }
  // Three misses (prey under a rock, in water it can't wade, too big to bite) and it gives up.
  const GIVE_UP = 5;
  function miss(W, s) {
    if (++s.misses >= GIVE_UP && s.state !== 'leave') {
      s.state = 'leave'; s.target = null;
      s.exit = px(s.x) < 200 ? LEFT : RIGHT;
      ev(W, { k: 'give-up', x: px(s.x) });
      firstTime(W, 'give-up');
    }
  }
  function killS(W, s, cause) {
    s.dead = cause;
    ev(W, { k: 'stalker-death', cause, x: px(s.x), y: standY(W, s) });
  }

  // ---- what the panels show --------------------------------------------------------------------
  function traits(W) {
    const legs = new Array(MAXT + 1).fill(0), size = new Array(MAXT + 1).fill(0);
    for (const g of W.herd) { legs[g.legs]++; size[g.size]++; }
    let sl = -1, sj = -1;
    for (const s of W.stalkers) { if (s.legs > sl) sl = s.legs; if (s.jaw > sj) sj = s.jaw; }
    return { legs, size, stalkLegs: sl, stalkJaw: sj };
  }
  function meanOf(list, key) { return list.length ? list.reduce((a, c) => a + c[key], 0) / list.length : 0; }

  // A copy of the world for looking ahead (the bots use it); events are not copied.
  function clone(W) {
    const map = new Map();
    const cp = (c) => { const n = { ...c }; map.set(c, n); return n; };
    const herd = W.herd.map(cp), stalkers = W.stalkers.map(cp);
    for (const s of stalkers) if (s.target) s.target = map.get(s.target) || null;
    return { ...W, layout: W.layout.slice(), start: W.start.slice(), ground: W.ground.slice(), plants: W.plants.slice(), acc: W.acc.slice(), wet: W.wet.slice(),
      herd, stalkers, events: [], deaths: { ...W.deaths }, seasonDeaths: { ...W.seasonDeaths }, history: W.history.slice(), first: { ...W.first } };
  }

  return {
    SUB, STEPS, TICKS, SEASON, LEFT, RIGHT, BANK, TOP, FLOOR, SLOTS, SLOT_W, CELL, NC, PLANT_MAX, GRASS_MAX, MAXT,
    POOL_D, FLOOD_H, HIDE_SIZE, ROCK_ROOM, CHANGES, COLD_SIZE, TALL_SIZE, WET, KINDS, EMPTY: E, PLOT: P, ROCK: R, POOL: W_, TALL: T,
    SCENARIOS, LINES, floodH, FLOOD_MAX, DRINK, FLOOD_MIN, budget, create, step, begin, setSlot, applyLayout, changes, current, takeEvents, depthAt, clone, rnd,
    REED_D, SCARED, reedCell,
    reachOf, speedG, speedS, maxE, grows, canEat, cellKind, traits, meanOf, px, standY, slotOf, slotX, slotMid, parseLayout, layoutString, rockRoom, slotWet, fenced,
  };
})();

if (typeof module !== 'undefined') module.exports = SelSim;
