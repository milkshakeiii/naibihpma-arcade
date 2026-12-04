// Quiet Survey: the simulation. Integer-only and deterministic, with no drawing, so the page
// and the headless bots run exactly the same thing.
//
// Every ship (yours and the hunters) has a ring: how far away it can be heard. Coasting, the
// ring is small. A burn swells it, and afterwards it cools back down. A ping swells it most and
// sends out a wave that charts whatever it reaches. A ship inside another's ring hears it,
// unless a planet or the star is in the way. Hunters go to where they last heard you and ping.
(function (root) {
  'use strict';

  const SUB = 256;                       // sub-pixels per pixel
  const FW = 400, FH = 300;              // the frame; the world is drawn 1:1 in it
  const TOP = 16, BOTTOM = 276;          // the band ships can use (the HUD sits outside it)
  const SPEED = [0, 128, 240, 416];      // sub-px per tick: creep, cruise, flank
  const HUNTER_SPEED = [0, 110, 180, 260]; // hunters are heavier: you can outrun one at flank
  const HUNTER_HULL_R = 100;             // px: hunters run warm
  const ACCEL = [0, 16, 32, 48];
  const BURN_R = [0, 30, 64, 110];       // px: how far each burn is heard
  const HULL_R = 12;                     // px: a coasting hull
  const COOL = 256;                      // sub-px a tick the ring cools after a burn
  const PING_R = 72;                     // px: how far a ping's wave charts things
  const PING_LOUD = 150;                 // px: how far hunters hear your ping
  const EARS = 260;                      // px: how far you hear a hunter's ping (a survey ship has good ears)
  const PING_SPEED = 8;                  // px a tick
  const PING_COOLDOWN = 45;
  const SIGHT = 18;                      // px: seen without any noise
  const CATCH = 7;
  const DOCK = 10;
  const SAFE = 44;                       // hunters keep this far from the station
  const LOCK = 20;                       // ticks a chasing hunter tracks you without hearing you
  const TICKS = 15;                      // per second

  // ---- small integer helpers -----------------------------------------------------------------
  function isqrt(n) {
    if (n <= 0) return 0;
    let x = Math.floor(Math.sqrt(n));
    while (x * x > n) x--;
    while ((x + 1) * (x + 1) <= n) x++;
    return x;
  }
  function rng(seed) {
    let s = seed >>> 0;
    return function () {
      s = (s + 0x6d2b79f5) >>> 0;
      let t = s;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0);
    };
  }
  const SIN = new Int32Array(1024);
  for (let i = 0; i < 1024; i++) SIN[i] = Math.round(Math.sin((i * 2 * Math.PI) / 1024) * 4096);
  const sin = (a) => SIN[a & 1023];
  const cos = (a) => SIN[(a + 256) & 1023];
  const px = (v) => (v >= 0 ? v >> 8 : -((-v) >> 8));
  function dist(ax, ay, bx, by) {
    const dx = ax - bx, dy = ay - by;
    return isqrt(dx * dx + dy * dy);
  }

  // Does the segment a-b (px) pass through a circle (px)? Not when a or b is inside it.
  function cuts(ax, ay, bx, by, cx, cy, r) {
    const r2 = r * r;
    if ((ax - cx) ** 2 + (ay - cy) ** 2 <= r2 || (bx - cx) ** 2 + (by - cy) ** 2 <= r2) return false;
    const dx = bx - ax, dy = by - ay;
    const len2 = dx * dx + dy * dy;
    if (len2 === 0) return false;
    let t = (cx - ax) * dx + (cy - ay) * dy;
    if (t <= 0 || t >= len2) return false;
    // squared distance from c to the line, times len2
    const cr = (cx - ax) * dy - (cy - ay) * dx;
    return cr * cr <= r2 * len2;
  }

  // ---- the shifts ----------------------------------------------------------------------------
  // Positions in px. A planet: orbit radius, body radius, start angle (1/1024 turn), ticks per
  // orbit (negative: the other way). A hunter: patrol route, and which stops it pings at.
  const STAR = { x: 214, y: 146, r: 13 };
  const STATION = { x: 30, y: 146 };
  const SHIFTS = [
    {
      id: 'first-watch', name: 'FIRST WATCH',
      planets: [{ orbit: 58, r: 14, a: 700, period: 5400 }, { orbit: 112, r: 22, a: 380, period: -9000 }],
      hunters: [{ route: [[226, 40], [292, 70], [304, 150], [262, 214], [250, 110]], ping: [2], look: 1, chase: 2, wait: 30 }],
      jobs: [
        { kind: 'rescue', beacon: [118, 62], spread: 30, air: 0 },
        { kind: 'deliver', to: [368, 252], due: 70 },
      ],
      blips: 4, limit: 300,
    },
    {
      id: 'long-haul', name: 'LONG HAUL',
      planets: [{ orbit: 50, r: 14, a: 100, period: 4800 }, { orbit: 96, r: 20, a: 560, period: -7200 }, { orbit: 124, r: 16, a: 880, period: 10800 }],
      hunters: [
        { route: [[190, 40], [250, 60], [230, 110], [170, 70]], ping: [1], look: 2, chase: 3, wait: 20 },
        { route: [[200, 250], [280, 210], [330, 250], [240, 270]], ping: [2], look: 2, chase: 3, wait: 20 },
      ],
      jobs: [
        { kind: 'deliver', to: [372, 36], due: 34 },
        { kind: 'deliver', to: [372, 258], due: 30 },
        { kind: 'deliver', to: [40, 146], due: 40 },
      ],
      blips: 5, limit: 300,
    },
    {
      id: 'deep-beacon', name: 'DEEP BEACON',
      planets: [{ orbit: 54, r: 15, a: 300, period: -5400 }, { orbit: 104, r: 23, a: 100, period: 9000 }],
      hunters: [
        { route: [[296, 52], [368, 130], [340, 226], [250, 190]], ping: [0], look: 2, chase: 3, wait: 26 },
        { route: [[120, 30], [180, 26], [160, 60]], ping: [1], look: 2, chase: 3, wait: 30 },
      ],
      jobs: [
        { kind: 'rescue', beacon: [312, 160], spread: 30, air: 75 },
        { kind: 'deliver', to: [150, 262], due: 40 },
      ],
      blips: 5, limit: 300,
    },
    {
      id: 'crossfire', name: 'CROSSFIRE',
      planets: [{ orbit: 48, r: 14, a: 512, period: 4200 }, { orbit: 90, r: 20, a: 0, period: -6600 }, { orbit: 122, r: 18, a: 300, period: 9600 }],
      hunters: [
        { route: [[196, 172], [250, 200], [232, 232], [176, 204]], ping: [0, 2], look: 2, chase: 3, wait: 22 },
        { route: [[334, 36], [364, 100], [310, 104]], ping: [1], look: 2, chase: 3, wait: 22 },
        { route: [[150, 232], [200, 258], [176, 206]], ping: [0], look: 2, chase: 3, wait: 22 },
      ],
      jobs: [
        { kind: 'deliver', to: [360, 196], due: 36 },
        { kind: 'rescue', beacon: [258, 54], spread: 26, air: 32 },
        { kind: 'deliver', to: [96, 264], due: 40 },
      ],
      blips: 6, limit: 300,
    },
  ];

  // Switches, so the gates can run the game with one mechanic off.
  const DEFAULT_SWITCHES = { shadow: true, afterglow: true, search: true, deadline: true };

  // ---- ships -----------------------------------------------------------------------------------
  function makeShip(x, y) {
    return {
      x: x * SUB, y: y * SUB, vx: 0, vy: 0, dest: null, level: 2,
      burning: false, ring: HULL_R * SUB, arrived: false, heading: 0, pingCool: 0, speeds: SPEED, hull: HULL_R,
    };
  }
  function speedOf(s) { return isqrt(s.vx * s.vx + s.vy * s.vy); }

  // One tick of flight: burn toward the plotted point at the chosen level, brake to a stop on
  // it, and coast when the velocity is already right. Burning makes the ring big; when the burn
  // stops, the ring cools back down (afterglow) unless that switch is off.
  function fly(s, afterglow) {
    let burning = false;
    s.arrived = false;
    if (s.dest) {
      const dx = s.dest.x - s.x, dy = s.dest.y - s.y;
      const d = isqrt(dx * dx + dy * dy);
      const v = speedOf(s);
      const a = ACCEL[s.level];
      if (d <= SUB && v <= 2 * a + 32) {
        if (v > 32) burning = true;
        s.x = s.dest.x; s.y = s.dest.y; s.vx = 0; s.vy = 0; s.dest = null; s.arrived = true;
      } else {
        const want = Math.min(s.speeds[s.level], isqrt(2 * a * d));
        const tvx = d ? Math.trunc((dx * want) / d) : 0, tvy = d ? Math.trunc((dy * want) / d) : 0;
        const ex = tvx - s.vx, ey = tvy - s.vy;
        const e = isqrt(ex * ex + ey * ey);
        if (e > (s.burning ? 0 : 32)) {
          if (e <= a) { s.vx = tvx; s.vy = tvy; } else { s.vx += Math.trunc((ex * a) / e); s.vy += Math.trunc((ey * a) / e); }
          burning = true;
        }
      }
    }
    s.x += s.vx; s.y += s.vy;
    const x0 = 6 * SUB, x1 = (FW - 6) * SUB, y0 = TOP * SUB, y1 = BOTTOM * SUB;
    if (s.x < x0 || s.x > x1) { s.x = Math.max(x0, Math.min(x1, s.x)); s.vx = 0; }
    if (s.y < y0 || s.y > y1) { s.y = Math.max(y0, Math.min(y1, s.y)); s.vy = 0; }
    if (s.vx || s.vy) s.heading = headingOf(s.vx, s.vy);
    s.burning = burning;
    const target = (burning ? BURN_R[s.level] : s.hull) * SUB;
    if (target >= s.ring) s.ring = target;
    else s.ring = afterglow ? Math.max(target, s.ring - COOL) : target;
    if (s.pingCool > 0) s.pingCool--;
  }
  // Eight headings, 0 = east, counting clockwise (screen y grows down).
  function headingOf(vx, vy) {
    const ax = Math.abs(vx), ay = Math.abs(vy);
    if (ay * 5 < ax * 2) return vx > 0 ? 0 : 4;
    if (ax * 5 < ay * 2) return vy > 0 ? 2 : 6;
    if (vx > 0) return vy > 0 ? 1 : 7;
    return vy > 0 ? 3 : 5;
  }

  // ---- the world -------------------------------------------------------------------------------
  function create(shiftIndex, seed, switches) {
    const sw = { ...DEFAULT_SWITCHES, ...(switches || {}) };
    const def = SHIFTS[shiftIndex];
    const r = rng((seed * 7919 + shiftIndex * 104729 + 17) >>> 0);
    const W = {
      def, shiftIndex, seed, sw, t: 0, events: [],
      planets: def.planets.map((p) => ({ ...p, a: (p.a + (r() % 60) - 30) & 1023, acc: 0, x: 0, y: 0 })),
      you: makeShip(STATION.x, STATION.y),
      docked: true,
      hunters: [],
      known: [],          // what you know of each hunter: {x, y, t, now, ring, mode}
      waves: [],          // pings travelling out: {x, y, r, owner}
      blips: [],
      jobIndex: -1, job: null, done: 0, failed: 0, charted: 0, score: 0,
      over: null,         // 'win' | 'loss' | 'timeout'
      caughtBy: -1,
      heardBy: [],        // per hunter: did it hear you this tick
      lastHeardAt: null,  // where a hunter last heard you (shown as a mark)
    };
    W.you.level = 1;
    placePlanets(W);
    def.hunters.forEach((h, i) => {
      const start = shiftIndex === 0 ? 0 : r() % h.route.length;
      const [x, y] = h.route[start];
      const s = makeShip(x, y);
      s.level = 1;
      s.speeds = HUNTER_SPEED;
      s.hull = HUNTER_HULL_R;
      s.ring = HUNTER_HULL_R * SUB;
      W.hunters.push({ ...s, i, route: h.route, pingAt: h.ping, look: h.look, chase: h.chase, waitTicks: h.wait,
        mode: 'patrol', wp: (start + 1) % h.route.length, wait: 10 + (r() % 30), target: null, search: [], lock: 0,
        lastYou: null, pinged: false });
      // The station's last word on each hunter: where it was when the shift began.
      W.known.push({ x: x * SUB, y: y * SUB, t: 0, now: false, ring: 0, mode: 'patrol', ever: false });
      W.heardBy.push(false);
    });
    // Blips: uncharted things (rocks, old probes) scattered in the dark, away from the station.
    for (let i = 0; i < def.blips; i++) {
      for (let tries = 0; tries < 50; tries++) {
        const x = 70 + (r() % 310), y = TOP + 14 + (r() % (BOTTOM - TOP - 28));
        if (dist(x, y, STAR.x, STAR.y) < 30) continue;
        if (W.blips.some((b) => dist(b.x, b.y, x, y) < 40)) continue;
        W.blips.push({ x, y, kind: r() % 3, charted: false });
        break;
      }
    }
    W.rand = r;
    nextJob(W);
    return W;
  }

  function placePlanets(W) {
    for (const p of W.planets) {
      p.x = STAR.x + ((p.orbit * cos(p.a)) >> 12);
      p.y = STAR.y + ((p.orbit * sin(p.a)) >> 12);
    }
  }
  function movePlanets(W) {
    for (const p of W.planets) {
      p.acc += 1024;
      const per = Math.abs(p.period);
      while (p.acc >= per) { p.acc -= per; p.a = (p.a + (p.period > 0 ? 1 : -1)) & 1023; }
    }
    placePlanets(W);
  }

  // Is the line between two points (sub-px) hidden by a planet or the star?
  function hidden(W, ax, ay, bx, by) {
    if (!W.sw.shadow) return false;
    const x0 = px(ax), y0 = px(ay), x1 = px(bx), y1 = px(by);
    if (cuts(x0, y0, x1, y1, STAR.x, STAR.y, STAR.r + 3)) return true;
    for (const p of W.planets) if (cuts(x0, y0, x1, y1, p.x, p.y, p.r + 2)) return true;
    return false;
  }
  // The same, for drawing: is the pixel (x, y) shadowed from (sx, sy)? (px)
  function shadowedPx(W, sx, sy, x, y) {
    if (!W.sw.shadow) return false;
    if (cuts(sx, sy, x, y, STAR.x, STAR.y, STAR.r + 3)) return true;
    for (const p of W.planets) if (cuts(sx, sy, x, y, p.x, p.y, p.r + 2)) return true;
    return false;
  }

  function nextJob(W) {
    W.jobIndex++;
    const j = W.def.jobs[W.jobIndex];
    if (!j) {
      W.job = null;
      W.over = W.failed === 0 ? 'win' : 'loss';
      W.events.push({ k: 'shift-over', outcome: W.over });
      return;
    }
    const job = { ...j, index: W.jobIndex, left: 0, found: false, crew: false, wreck: null };
    if (j.kind === 'rescue') {
      const r = W.rand;
      // (the first wreck of all lies on the far side of its beacon, so the first lesson is a ping)
      const ang = W.shiftIndex === 0 && W.jobIndex === 0 ? (832 + (r() % 128)) & 1023 : r() % 1024;
      const rad = SIGHT + 4 + (r() % Math.max(1, j.spread - SIGHT - 3));
      job.wreck = [j.beacon[0] + ((rad * cos(ang)) >> 12), j.beacon[1] + ((rad * sin(ang)) >> 12)];
      job.left = j.air && W.sw.deadline ? j.air * TICKS : 0;
    } else {
      job.left = W.sw.deadline ? j.due * TICKS : 0;
    }
    W.job = job;
    W.events.push({ k: 'job', job });
  }

  // ---- commands ------------------------------------------------------------------------------
  function plot(W, x, y, level) {
    if (W.over) return;
    x = Math.max(6, Math.min(FW - 6, x));
    y = Math.max(TOP, Math.min(BOTTOM, y));
    W.you.dest = { x: x * SUB, y: y * SUB };
    if (level) W.you.level = level;
    W.docked = false;
    W.events.push({ k: 'plot', x, y, level: W.you.level });
  }
  function setLevel(W, level) { W.you.level = level; }
  function drift(W) {
    if (W.over || !W.you.dest) return;
    W.you.dest = null;
    W.events.push({ k: 'drift' });
  }
  function ping(W) {
    const y = W.you;
    if (W.over || y.pingCool > 0) return false;
    y.pingCool = PING_COOLDOWN;
    y.ring = Math.max(y.ring, BURN_R[2] * SUB);
    W.waves.push({ x: px(y.x), y: px(y.y), r: 0, owner: -1, hit: new Set() });
    W.events.push({ k: 'ping', x: px(y.x), y: px(y.y) });
    return true;
  }

  // ---- hunters -------------------------------------------------------------------------------
  function keepOut(x, y) {
    const d = dist(x, y, STATION.x, STATION.y);
    if (d >= SAFE) return [x, y];
    if (d === 0) return [STATION.x + SAFE, y];
    return [STATION.x + Math.trunc(((x - STATION.x) * SAFE) / d), STATION.y + Math.trunc(((y - STATION.y) * SAFE) / d)];
  }
  function goTo(h, x, y, level) {
    [x, y] = keepOut(x, y);
    x = Math.max(6, Math.min(FW - 6, x));
    y = Math.max(TOP, Math.min(BOTTOM, y));
    h.dest = { x: x * SUB, y: y * SUB };
    h.level = level;
  }

  function hunterHears(W, h, x, y, vx, vy, how) {
    const youPx = [px(x), px(y)];
    if (h.mode === 'chase') { h.lock = LOCK; h.lastYou = { x: youPx[0], y: youPx[1], vx, vy }; return; }
    if (!W.sw.search && how !== 'ping-hit') {
      // With search off, a hunter only reacts when you're right next to it.
      if (dist(px(h.x), px(h.y), youPx[0], youPx[1]) > SIGHT) return;
    }
    if (how === 'ping-hit' || dist(px(h.x), px(h.y), youPx[0], youPx[1]) <= SIGHT) {
      h.mode = 'chase';
      h.lock = LOCK;
      h.lastYou = { x: youPx[0], y: youPx[1], vx, vy };
      W.events.push({ k: 'chase', h: h.i });
      return;
    }
    const fresh = h.mode !== 'investigate' || !h.target || dist(h.target[0], h.target[1], youPx[0], youPx[1]) > 12;
    h.mode = 'investigate';
    h.target = youPx;
    h.lastYou = { x: youPx[0], y: youPx[1], vx, vy };
    h.search = [];
    h.pinged = false;
    h.wait = 0;
    W.lastHeardAt = { x: youPx[0], y: youPx[1], t: W.t, h: h.i };
    if (fresh) W.events.push({ k: 'search', h: h.i, x: youPx[0], y: youPx[1] });
  }

  function hunterPing(W, h) {
    if (h.pingCool > 0) return;
    h.pingCool = PING_COOLDOWN;
    h.ring = Math.max(h.ring, BURN_R[2] * SUB);
    W.waves.push({ x: px(h.x), y: px(h.y), r: 0, owner: h.i, hit: new Set() });
    W.events.push({ k: 'hunter-ping', h: h.i });
  }

  function think(W, h) {
    const you = W.you;
    if (h.mode === 'chase') {
      if (h.lock > 0) {
        h.lock--;
        // It heads for where you'll be, going by what it last heard.
        const ly = h.lastYou;
        goTo(h, ly.x + px(ly.vx * 8), ly.y + px(ly.vy * 8), h.chase);
      } else {
        h.mode = 'investigate';
        h.target = [h.lastYou.x, h.lastYou.y];
        h.search = [];
        h.pinged = false;
        h.wait = 0;
      }
      return;
    }
    if (h.mode === 'investigate' || h.mode === 'search') {
      const [tx, ty] = h.target;
      if (!h.pinged) {
        goTo(h, tx, ty, h.mode === 'investigate' ? h.look : 1);
        if (!h.dest || dist(px(h.x), px(h.y), ...keepOut(tx, ty)) <= 2) {
          h.wait++;
          if (h.wait >= 8) { hunterPing(W, h); h.pinged = true; h.wait = 0; }
        }
        return;
      }
      h.wait++;
      if (h.wait < 20) return;  // let the wave go out
      if (h.mode === 'investigate') {
        // Fan out along the way you were last heard going.
        const ly = h.lastYou || { x: tx, y: ty, vx: 0, vy: 0 };
        let ang;
        if (ly.vx || ly.vy) ang = Math.round((Math.atan2(ly.vy, ly.vx) * 512) / Math.PI) & 1023;
        else ang = W.rand() % 1024;
        h.search = [ang + 100, ang - 100].map((a) => [tx + ((64 * cos(a)) >> 12), ty + ((64 * sin(a)) >> 12)]);
        if (h.i % 2) h.search.reverse();
      }
      if (h.search.length) {
        h.mode = 'search';
        h.target = h.search.shift();
        h.pinged = false;
        h.wait = 0;
        return;
      }
      h.mode = 'patrol';
      h.wait = 0;
      // back to the nearest stop of its route
      let best = 0, bd = 1e9;
      h.route.forEach(([x, y], k) => { const d = dist(x, y, px(h.x), px(h.y)); if (d < bd) { bd = d; best = k; } });
      h.wp = best;
      return;
    }
    // patrol
    const [x, y] = h.route[h.wp];
    if (h.wait > 0) {
      h.wait--;
      if (h.wait === Math.floor(h.waitTicks / 2) && h.pingAt.includes(h.wp)) hunterPing(W, h);
      if (h.wait === 0) h.wp = (h.wp + 1) % h.route.length;
      return;
    }
    goTo(h, x, y, 1);
    if (h.arrived || (!h.dest && dist(px(h.x), px(h.y), ...keepOut(x, y)) <= 2)) h.wait = h.waitTicks;
  }

  // ---- one tick --------------------------------------------------------------------------------
  function step(W) {
    if (W.over) return;
    // While held (the guided minute waits for the player), only your ship moves.
    const hold = !!W.hold;
    if (!hold) { W.t++; movePlanets(W); }
    const you = W.you;
    fly(you, W.sw.afterglow);
    if (W.you.burning && W.t % 2 === 0) W.events.push({ k: 'burn' });
    if (!hold) {
      for (const h of W.hunters) {
        think(W, h);
        fly(h, W.sw.afterglow);
      }
    }
    const yx = px(you.x), yy = px(you.y);

    // Docking and safety.
    const atStation = dist(yx, yy, STATION.x, STATION.y) <= DOCK && speedOf(you) <= 64 && !you.dest;
    if (atStation && !W.docked) { W.docked = true; W.events.push({ k: 'dock' }); }

    // Hearing, both ways.
    W.known.forEach((k) => { k.now = false; });
    for (const h of W.hunters) {
      const hx = px(h.x), hy = px(h.y);
      const d = dist(yx, yy, hx, hy);
      const blocked = hidden(W, you.x, you.y, h.x, h.y);
      W.heardBy[h.i] = false;
      if (d <= px(you.ring) && !W.docked) {
        if (!blocked) {
          W.heardBy[h.i] = true;
          if (!you.burning && you.ring > HULL_R * SUB) W.events.push({ k: 'afterglow', h: h.i });
          hunterHears(W, h, you.x, you.y, you.vx, you.vy, 'ring');
        } else if (W.t % 15 === 0) {
          W.events.push({ k: 'shadow', h: h.i });
        }
      }
      if ((d <= px(h.ring) && !blocked) || d <= SIGHT) {
        const k = W.known[h.i];
        if (!k.ever) W.events.push({ k: 'first-heard', h: h.i });
        Object.assign(k, { x: h.x, y: h.y, t: W.t, now: true, ring: h.ring, mode: h.mode, ever: true });
      }
    }

    // Pings travel out.
    for (const w of W.waves) {
      const r0 = w.r;
      w.r += PING_SPEED;
      const reach = (x, y, lim) => {
        const d = dist(w.x, w.y, x, y);
        return d > r0 - 1 && d <= w.r && d <= lim && !shadowedPx(W, w.x, w.y, x, y);
      };
      if (w.owner < 0) {
        W.blips.forEach((b, i) => {
          if (!b.charted && reach(b.x, b.y, PING_R)) { b.charted = true; W.charted++; W.events.push({ k: 'charted', i }); }
        });
        const j = W.job;
        if (j && j.kind === 'rescue' && !j.found && reach(j.wreck[0], j.wreck[1], PING_R)) {
          j.found = true;
          W.events.push({ k: 'wreck', x: j.wreck[0], y: j.wreck[1] });
        }
        for (const h of W.hunters) {
          // a ping is heard much farther than it charts
          const hx = px(h.x), hy = px(h.y);
          if (!w.hit.has(h.i) && reach(hx, hy, PING_LOUD)) {
            w.hit.add(h.i);
            hunterHears(W, h, w.x * SUB, w.y * SUB, you.vx, you.vy, 'ping');
            if (dist(w.x, w.y, hx, hy) <= PING_R) {
              const k = W.known[h.i];
              Object.assign(k, { x: h.x, y: h.y, t: W.t, now: true, ring: h.ring, mode: h.mode, ever: true });
            }
          }
        }
      } else {
        const h = W.hunters[w.owner];
        if (!w.hit.has('you') && !W.docked && reach(yx, yy, PING_R)) {
          w.hit.add('you');
          W.events.push({ k: 'found', h: h.i });
          hunterHears(W, h, you.x, you.y, you.vx, you.vy, 'ping-hit');
        }
        if (!w.hit.has('heard') && reach(yx, yy, EARS)) {
          w.hit.add('heard');
          const k = W.known[h.i];
          Object.assign(k, { x: h.x, y: h.y, t: W.t, now: true, ring: h.ring, mode: h.mode, ever: true });
        }
      }
    }
    W.waves = W.waves.filter((w) => w.r <= (w.owner < 0 ? PING_LOUD : EARS));

    // Seeing things nearby, quietly.
    W.blips.forEach((b, i) => {
      if (!b.charted && dist(yx, yy, b.x, b.y) <= SIGHT) { b.charted = true; W.charted++; W.events.push({ k: 'charted', i }); }
    });

    // The job.
    const j = W.job;
    if (j) {
      if (j.kind === 'rescue') {
        if (!j.found && dist(yx, yy, j.wreck[0], j.wreck[1]) <= SIGHT) { j.found = true; W.events.push({ k: 'wreck', x: j.wreck[0], y: j.wreck[1] }); }
        if (j.found && !j.crew && dist(yx, yy, j.wreck[0], j.wreck[1]) <= 8 && speedOf(you) <= 96) {
          j.crew = true;
          W.events.push({ k: 'crew' });
        }
        if (j.crew && W.docked) finishJob(W, j);
      } else if (dist(yx, yy, j.to[0], j.to[1]) <= DOCK && speedOf(you) <= 96) {
        finishJob(W, j);
      }
      if (W.job === j && j.left > 0 && !hold) {
        j.left--;
        if (j.left === 0) {
          W.failed++;
          W.events.push({ k: 'failed', job: j });
          nextJob(W);
        }
      }
    }

    // Caught?
    if (!W.over && !W.docked) {
      for (const h of W.hunters) {
        if (dist(yx, yy, px(h.x), px(h.y)) <= CATCH) {
          W.over = 'loss';
          W.caughtBy = h.i;
          W.events.push({ k: 'caught', h: h.i });
          break;
        }
      }
    }
    if (!W.over && W.t >= W.def.limit * TICKS) {
      W.over = 'timeout';
      W.events.push({ k: 'shift-over', outcome: 'timeout' });
    }
    W.score = W.done * 100 + W.charted * 10 + (W.bonus || 0);
  }

  function finishJob(W, j) {
    W.done++;
    W.bonus = (W.bonus || 0) + Math.floor(j.left / TICKS);
    W.events.push({ k: 'done', job: j });
    nextJob(W);
  }

  function takeEvents(W) { return W.events.splice(0, W.events.length); }

  const api = {
    SUB, FW, FH, TOP, BOTTOM, SPEED, ACCEL, BURN_R, HULL_R, PING_R, PING_LOUD, EARS, SIGHT, CATCH, SAFE, DOCK, TICKS,
    STAR, STATION, SHIFTS, isqrt, dist, px, sin, cos, rng,
    create, step, plot, setLevel, drift, ping, takeEvents, hidden, shadowedPx, speedOf,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.QSim = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
