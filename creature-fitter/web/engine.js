// Creature Fitter: fitting rules, creature stats, the battle simulation and the first solver.
// Deterministic for a given seed. 30 simulation ticks per second; the page draws at 15 FPS.
const CF_ENGINE = (() => {
  'use strict';
  const D = typeof CF_DATA !== 'undefined' ? CF_DATA : require('./data.js');
  const TPS = 30;
  const STACK = [1, 1, 0.3, 0.1];            // the 1st and 2nd of an item stack fully, then severe diminishing returns
  const stackFactor = (k) => (k < STACK.length ? STACK[k] : STACK[STACK.length - 1]);
  const OVERTIME_AT = 150, TIME_LIMIT = 300; // seconds
  const REACTION_CD = 2;                     // seconds between attacks of opportunity
  const START_MANA = 0.25;                   // creatures arrive with a quarter of their mana (Henry, 2026-12-01)

  // ---- fitting -----------------------------------------------------------------------------
  // A fit is { species, spot, items: [[itemId, size, slot]] } where slot is the slot type the item sits in.
  function itemSize(id, size) {
    const it = D.byId[id];
    return it && it.sizes[size];
  }
  // Which slot types an item may use on a species, and how many of each it takes.
  function slotOptions(specId, it) {
    const sp = specId;
    if (it.slot === 'held+worn') {
      const opts = [{ held: 1, worn: 1 }];
      if (sp === 'caecilian') opts.push({ worn: 2 });
      return opts;
    }
    if (it.slot === 'held2') return [{ held: 2 }];
    const opts = [{ [it.slot]: 1 }];
    if (it.slot === 'held' && sp === 'olm' && it.spell) opts.push({ worn: 1 });
    if (it.slot === 'held' && sp === 'caecilian' && it.weapon) opts.push({ worn: 1 });
    return opts;
  }
  // The slots an item takes on a species: entry[2] names a slot type it uses; among the ways that
  // include it, the first the species has room for in principle.
  function slotUse(specId, entry) {
    const it = D.byId[entry[0]];
    const have = D.species[specId].slots;
    const opts = slotOptions(specId, it).filter((o) => o[entry[2]]);
    const all = opts.length ? opts : slotOptions(specId, it);
    return all.find((o) => Object.keys(o).every((k) => o[k] <= have[k])) || all[0];
  }
  // Where a new item would go on a fit: the first way that fits the free slots, or null.
  function freeSlotFor(fit, id) {
    const it = D.byId[id], have = D.species[fit.species].slots;
    const used = { held: 0, worn: 0, internal: 0 };
    for (const e of fit.items) { const u = slotUse(fit.species, e); for (const k in u) used[k] += u[k]; }
    for (const o of slotOptions(fit.species, it)) if (Object.keys(o).every((k) => used[k] + o[k] <= have[k])) return Object.keys(o)[0];
    return null;
  }
  function fitCost(fit) {
    let pts = D.species[fit.species].points;
    for (const [id, size] of fit.items) pts += itemSize(id, size).points;
    return pts;
  }
  function placedCost(fit) {
    return Math.round(fitCost(fit) * (1 - D.maxDiscount * (fit.spot || 0) / D.heatMax));
  }
  function teamCost(team) {
    return team.creatures.reduce((a, f) => a + placedCost(f), 0);
  }

  // Stats from a fit: everything comes from items except base speed; species passives apply.
  function computeStats(fit) {
    const sp = D.species[fit.species];
    const s = {
      mindMax: sp.mind, bodyMax: sp.body, mindUsed: 0, bodyUsed: 0,
      maxHp: 0, hpRegen: 0, maxMana: 0, manaRegen: 0, dodge: 0, dodgeMult: 1,
      accPct: 0, weaponPct: 0, spellPct: 0, atkSpeedPct: 0, speed: sp.speed,
      dr: {}, poisonOnHit: 0, fervorPct: 0, actions: [], auras: [],
      slots: { held: 0, worn: 0, internal: 0 }, errors: [],
    };
    const count = {};
    const internalHp = { hp: 0, mana: 0 };
    for (const entry of fit.items) {
      const [id, size] = entry;
      const it = D.byId[id], v = itemSize(id, size);
      if (!it || !v) { s.errors.push('unknown item ' + id + ' ' + size); continue; }
      const use = slotUse(fit.species, entry);
      for (const k in use) s.slots[k] += use[k];
      s.mindUsed += v.mind; s.bodyUsed += v.body;
      const k = (count[id] = (count[id] || 0) + 1) - 1;
      const f = stackFactor(k);
      const st = v.stats || {};
      const inInternal = (use.internal || 0) > 0;
      for (const key in st) {
        if (key === 'dr') {
          for (const t in st.dr) s.dr[t] = (s.dr[t] || 0) + st.dr[t] * f;
        } else if (key === 'dodgeMult') {
          s.dodgeMult *= st.dodgeMult;
        } else if (key === 'mind') {
          s.mindMax += st.mind * f;
        } else if (key === 'body') {
          s.bodyMax += st.body * f;
        } else if (key === 'dodge') {
          s.dodge += st.dodge * f * (fit.species === 'newt' && inInternal ? 1.25 : 1);
        } else if (key === 'maxHp' || key === 'maxMana') {
          s[key] += st[key] * f;
          if (inInternal) internalHp[key === 'maxHp' ? 'hp' : 'mana'] += st[key] * f;
        } else {
          s[key] += st[key] * f;
        }
      }
      if (v.action) s.actions.push(Object.assign({ itemId: id, size, name: it.name }, v.action));
      if (v.aura) s.auras.push(Object.assign({ itemId: id, size }, v.aura));
    }
    if (fit.species === 'caecilian') { s.maxHp += internalHp.hp * 0.3; s.maxMana += internalHp.mana * 0.3; }
    if (fit.species === 'toad') s.hpRegen *= 1.2;
    if (fit.species === 'salamander') s.dr.fire = (s.dr.fire || 0) + 5;
    s.dodge *= s.dodgeMult;
    s.maxHp = Math.round(s.maxHp); s.maxMana = Math.round(s.maxMana);
    for (const k of ['held', 'worn', 'internal']) {
      if (s.slots[k] > sp.slots[k]) s.errors.push(`too many ${k} items (${s.slots[k]} of ${sp.slots[k]})`);
    }
    if (s.mindUsed > s.mindMax + 1e-9) s.errors.push(`over mind (${s.mindUsed} of ${Math.round(s.mindMax)})`);
    if (s.bodyUsed > s.bodyMax + 1e-9) s.errors.push(`over body (${s.bodyUsed} of ${Math.round(s.bodyMax)})`);
    if (s.maxHp < 1) s.errors.push('no health: fit a heart or another item with max HP');
    s.ok = s.errors.length === 0;
    return s;
  }
  function teamErrors(team) {
    const errs = [];
    const cost = teamCost(team);
    if (cost > D.budget) errs.push(`over budget (${cost} of ${D.budget})`);
    if (!team.creatures.some((f) => (f.spot || 0) === 0)) errs.push('no starting creature (one needs to sit at the bottom of the thermometer)');
    team.creatures.forEach((f, i) => {
      const s = computeStats(f);
      for (const e of s.errors) errs.push(`${i + 1}. ${D.species[f.species].name}: ${e}`);
    });
    return errs;
  }

  // ---- maps ---------------------------------------------------------------------------------
  const SHAPES = ['Open field', '2 lanes', '3 lanes', 'S shape', 'Rooms', 'Dense spotted', 'Light spotted',
    'Single choke point', 'Lake', 'C shape', 'Manhattan blocks', 'Few 4x1 walls', 'Arena'];
  const MAP_SIZES = { S: [22, 11], M: [26, 13], L: [30, 15] };
  function rngFrom(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  // Maps are mirrored left to right (the S shape is turned half around instead); the stones sit at the
  // left and right middles. Every passage is at least three tiles wide so the biggest creatures get through.
  function makeMap(shape, sizeKey, seed) {
    // Random shapes retry until the biggest creature can cross.
    for (let k = 0; k < 40; k++) {
      const m = buildMap(shape, sizeKey, (seed || 7) + k * 101);
      if (passable(m, 3) || k === 39) return m;
    }
  }
  function buildMap(shape, sizeKey, seed) {
    const [w, h] = MAP_SIZES[sizeKey];
    const g = new Uint8Array(w * h);
    const rnd = rngFrom(seed || 7);
    const half = Math.ceil(w / 2);
    let turned = false;
    const put = (x, y) => { if (x >= 0 && y >= 0 && x < w && y < h) g[y * w + x] = 1; };
    const set = (x, y) => { put(x, y); if (turned) put(w - 1 - x, h - 1 - y); else put(w - 1 - x, y); };
    const rect = (x, y, rw, rh) => { for (let j = y; j < y + rh; j++) for (let i = x; i < x + rw; i++) set(i, j); };
    const cy = Math.floor(h / 2), mid = Math.floor(w / 2);
    switch (shape) {
      case 'Open field': break;
      case '2 lanes': rect(6, cy, half - 6, 1); break;
      case '3 lanes': { const a = Math.floor(h / 3), b = h - 1 - Math.floor(h / 3); rect(6, a, half - 6, 1); rect(6, b, half - 6, 1); break; }
      case 'S shape': turned = true; rect(Math.floor(w / 3), 0, 2, h - 4); break;
      case 'Rooms': {
        const a = Math.floor(w * 0.3), t = Math.floor(h / 3), u = h - 1 - Math.floor(h / 3);
        for (let y = 0; y < h; y++) if (Math.abs(y - cy) > 1) set(a, y);
        for (let x = a; x < half; x++) if (x < mid - 1 || x > mid + 1) { set(x, t); set(x, u); }
        break;
      }
      case 'Dense spotted': case 'Light spotted': {
        const n = shape === 'Dense spotted' ? 9 : 4;
        for (let k = 0; k < n; k++) {
          const x = 5 + Math.floor(rnd() * (half - 6)), y = Math.floor(rnd() * h);
          set(x, y); if (shape === 'Dense spotted' || rnd() < 0.5) set(x + 1, y);
        }
        break;
      }
      case 'Single choke point': for (let y = 0; y < h; y++) if (Math.abs(y - cy) > 1) { set(mid - 1, y); } break;
      case 'Lake': {
        const r = cy - 3.5; // at least four open rows above and below
        for (let y = 0; y < h; y++) for (let x = 0; x < half; x++) if ((x - mid + 0.5) ** 2 / 3 + (y - cy) ** 2 <= r * r) set(x, y);
        break;
      }
      case 'C shape': // the field bends around a wall hanging from the top edge
        rect(mid - 1, 0, 1, h - 4); rect(mid - 4, h - 5, 3, 1);
        break;
      case 'Manhattan blocks':
        for (let by = 1; by < h - 1; by += 5) for (let bx = 5; bx < half - 1; bx += 5) rect(bx, by, 2, 2);
        break;
      case 'Few 4x1 walls': {
        rect(7, 2, 4, 1); rect(Math.floor(w * 0.36), cy + 2, 1, 4); rect(Math.floor(w * 0.3), h - 3, 4, 1); rect(mid - 2, Math.floor(h / 4), 1, 2);
        break;
      }
      case 'Arena': {
        for (let y = 0; y < h; y++) for (let x = 0; x < half; x++) {
          const e = ((x - mid + 0.5) / (mid + 0.5)) ** 2 + ((y - cy) / (cy + 0.6)) ** 2;
          if (e > 1) set(x, y);
        }
        rect(mid - 4, cy - 2, 1, 1); rect(mid - 4, cy + 2, 1, 1);
        break;
      }
    }
    // Stones and starting zones stay clear.
    const stones = [{ x: 1, y: cy - 1 }, { x: w - 3, y: cy - 1 }];
    for (const st of stones) for (let j = st.y - 3; j <= st.y + 4; j++) for (let i = st.x - 1; i <= st.x + 4; i++) {
      if (i >= 0 && j >= 0 && i < w && j < h) { g[j * w + i] = 0; }
    }
    return { shape, sizeKey, w, h, g, stones };
  }
  // Can a 3x3 creature get from one stone to the other?
  function passable(map, size) {
    const { w, h, g } = map;
    const ok = (x, y) => { if (x < 0 || y < 0 || x + size > w || y + size > h) return false;
      for (let j = 0; j < size; j++) for (let i = 0; i < size; i++) if (g[(y + j) * w + x + i]) return false; return true; };
    const start = [map.stones[0].x + 2, Math.max(0, map.stones[0].y - 1)];
    let sx = -1, sy = -1;
    for (let y = 0; y < h && sx < 0; y++) for (let x = 0; x < 6 && sx < 0; x++) if (ok(x, y)) { sx = x; sy = y; }
    if (sx < 0) return false;
    const seen = new Uint8Array(w * h); const q = [[sx, sy]]; seen[sy * w + sx] = 1;
    while (q.length) {
      const [x, y] = q.shift();
      if (x + size >= w - 5) return true;
      for (const [dx, dy] of DIR8) {
        const nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h || seen[ny * w + nx] || !ok(nx, ny)) continue;
        if (dx && dy && (!ok(x + dx, y) || !ok(x, y + dy))) continue;
        seen[ny * w + nx] = 1; q.push([nx, ny]);
      }
    }
    return false;
  }
  const DIR8 = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];

  // ---- battle -------------------------------------------------------------------------------
  function gap(a, b) {
    const dx = Math.max(0, b.x - (a.x + a.s - 1), a.x - (b.x + b.s - 1));
    const dy = Math.max(0, b.y - (a.y + a.s - 1), a.y - (b.y + b.s - 1));
    return Math.max(dx, dy);
  }
  function center(a) { return [a.x + (a.s - 1) / 2, a.y + (a.s - 1) / 2]; }

  function newBattle(map, teams, seed) {
    const B = {
      map, t: 0, rng: rngFrom(seed || 1), events: [], outcome: null, log: [],
      teams: teams.map((tm, ti) => ({ name: tm.name, heat: 0, stone: { team: ti, x: map.stones[ti].x, y: map.stones[ti].y, s: 2, hp: D.stoneHp, maxHp: D.stoneHp, isStone: true } })),
      creatures: [],
    };
    let id = 0;
    teams.forEach((tm, ti) => {
      tm.creatures.forEach((fit) => {
        const st = computeStats(fit);
        B.creatures.push({
          id: id++, team: ti, species: fit.species, s: D.species[fit.species].size, fit, st, cost: fitCost(fit), spot: fit.spot || 0,
          spawned: false, alive: false, dead: false, deadHow: null, x: -9, y: -9, hp: st.maxHp, mana: 0,
          cds: st.actions.map(() => 0), heldUntil: 0, inStance: false, reactionAt: 0, moveAcc: 0, path: null, pathAt: -1,
          goalKey: '', dealt: 0, kills: 0, heatMade: 0, label: fit.label || D.species[fit.species].name,
        });
      });
    });
    spawnReady(B);
    return B;
  }
  const occupied = (B, x, y, except) => B.creatures.some((c) => c.alive && c !== except && x >= c.x && x < c.x + c.s && y >= c.y && y < c.y + c.s);
  const isWall = (B, x, y) => x < 0 || y < 0 || x >= B.map.w || y >= B.map.h || B.map.g[y * B.map.w + x] === 1;
  const stoneAt = (B, x, y) => B.teams.some((tm) => x >= tm.stone.x && x < tm.stone.x + 2 && y >= tm.stone.y && y < tm.stone.y + 2);
  function fits(B, c, x, y, ignoreCreatures) {
    for (let j = 0; j < c.s; j++) for (let i = 0; i < c.s; i++) {
      const tx = x + i, ty = y + j;
      if (isWall(B, tx, ty) || stoneAt(B, tx, ty)) return false;
      if (!ignoreCreatures && occupied(B, tx, ty, c)) return false;
    }
    return true;
  }
  function spawnReady(B) {
    for (const c of B.creatures) {
      if (c.spawned) continue;
      const tm = B.teams[c.team];
      if (tm.heat < c.spot) continue;
      // nearest free spot to the stone
      const st = tm.stone;
      let best = null;
      for (let r = 1; r < 12 && !best; r++) {
        for (let y = st.y - r - c.s + 1; y <= st.y + 1 + r && !best; y++) for (let x = st.x - r - c.s + 1; x <= st.x + 1 + r && !best; x++) {
          const d = gap({ x, y, s: c.s }, st);
          if (d === r && fits(B, c, x, y, false)) best = [x, y];
        }
      }
      if (!best) continue;
      c.x = best[0]; c.y = best[1]; c.spawned = true; c.alive = true;
      c.hp = c.st.maxHp; c.mana = c.st.maxMana * START_MANA;
      B.events.push({ k: 'spawn', c });
    }
  }
  function enemiesOf(B, c) { return B.creatures.filter((o) => o.alive && o.team !== c.team); }
  function los(B, a, b) {
    let [x0, y0] = center(a), [x1, y1] = center(b);
    x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let err = dx + dy, x = x0, y = y0;
    for (;;) {
      if (B.map.g[y * B.map.w + x] === 1) return false;
      if (x === x1 && y === y1) return true;
      const e2 = 2 * err;
      if (e2 >= dy) { err += dy; x += sx; }
      if (e2 <= dx) { err += dx; y += sy; }
    }
  }
  const area = (c) => c.s * c.s;
  const isPhysical = (t) => t === 'slashing' || t === 'piercing' || t === 'bludgeoning';
  function overtimeMult(B) {
    const sec = B.t / TPS;
    return sec > OVERTIME_AT ? 1 + 0.02 * (sec - OVERTIME_AT) : 1;
  }
  // Damage after DR (and the salamander's fire bonus on the attacker's side, applied by the caller).
  function applyDamage(B, src, tgt, dmg, type) {
    if (tgt.isStone) {
      const d = Math.max(0, dmg);
      tgt.hp -= d; if (src) src.dealt += d;
      return d;
    }
    const dr = tgt.st.dr[type] || 0;
    const d = Math.max(0, dmg - dr);
    if (d <= 0) return 0;
    tgt.hp -= d;
    if (src) src.dealt += d;
    if (tgt.species === 'toad') tgt.mana = Math.min(tgt.st.maxMana, tgt.mana + d * 0.1);
    if (tgt.st.fervorPct) addHeat(B, tgt.team, d * tgt.st.fervorPct / 100, tgt);
    if (tgt.hp <= 0 && tgt.alive) kill(B, tgt, src, 'killed');
    return d;
  }
  function kill(B, c, src, how) {
    c.alive = false; c.dead = true; c.deadHow = how; c.inStance = false;
    if (src) src.kills++;
    B.events.push({ k: 'death', c, how });
  }
  // Heat from creatures and items: scaled by the data's heat multiplier, and faster the fuller the
  // thermometer is (heatAccel: at the top, heat comes in 1 + heatAccel times as fast).
  function addHeat(B, team, h, src) {
    const tm = B.teams[team];
    const before = tm.heat;
    const k = (D.heatMult || 1) * (1 + (D.heatAccel || 0) * tm.heat / D.heatMax);
    tm.heat = Math.min(D.heatMax, tm.heat + h * k);
    if (src) src.heatMade += tm.heat - before;
  }
  function hitChance(c, act, tgt) {
    const acc = act.acc * (1 + c.st.accPct / 100);
    const dodge = tgt.isStone ? 0 : tgt.st.dodge / area(tgt);
    return acc / (acc + dodge);
  }
  function dmgMult(c, act, type) {
    let m = (act.kind === 'attack' ? 1 + c.st.weaponPct / 100 : 1 + c.st.spellPct / 100);
    if (c.species === 'salamander' && type === 'fire') m *= 1.3;
    return m * 1;
  }
  function meleeHeat(B, attacker) {
    for (const w of B.creatures) {
      if (!w.alive) continue;
      for (const au of w.st.auras) if (au.kind === 'meleeHeat' && gap(w, attacker) <= au.radius) addHeat(B, w.team, au.heat, w);
    }
  }
  function attackOnce(B, c, act, tgt, isAoO) {
    const melee = !act.range;
    if (melee) meleeHeat(B, c);
    const hit = B.rng() < hitChance(c, act, tgt);
    if (!hit) { B.events.push({ k: 'miss', c, tgt, act }); return 0; }
    let d = applyDamage(B, c, tgt, act.dmg * dmgMult(c, act, act.type) * overtimeMult(B), act.type);
    if (c.st.poisonOnHit && isPhysical(act.type) && (tgt.alive || tgt.isStone)) d += applyDamage(B, c, tgt, c.st.poisonOnHit * overtimeMult(B), 'poison');
    B.events.push({ k: 'hit', c, tgt, act, d, aoo: !!isAoO });
    return d;
  }
  function spellifyAt(c) { return Math.max(2 * c.st.maxMana, 40); }

  function execute(B, c, i, plan) {
    const act = c.st.actions[i];
    const sec = TPS;
    switch (act.kind) {
      case 'attack':
        attackOnce(B, c, act, plan.tgt);
        c.cds[i] = B.t + Math.round(act.every / (1 + c.st.atkSpeedPct / 100) * sec);
        break;
      case 'bolt': {
        spend(c, act.mana);
        const hit = B.rng() < hitChance(c, act, plan.tgt);
        if (hit) { const d = applyDamage(B, c, plan.tgt, act.dmg * dmgMult(c, act, act.type) * overtimeMult(B), act.type); B.events.push({ k: 'hit', c, tgt: plan.tgt, act, d, spell: true }); }
        else B.events.push({ k: 'miss', c, tgt: plan.tgt, act, spell: true });
        c.cds[i] = B.t + act.cd * sec;
        break;
      }
      case 'area': {
        spend(c, act.mana);
        const r = (act.area - 1) / 2, [px, py] = plan.at;
        const box = { x: px - r, y: py - r, s: act.area };
        const victims = B.creatures.filter((o) => o.alive && gap(o, box) === 0);
        const stones = B.teams.map((tm) => tm.stone).filter((st) => gap(st, box) === 0);
        for (const v of victims.concat(stones)) {
          const scale = v.isStone ? 1 : act.acc * (1 + c.st.accPct / 100) / (act.acc * (1 + c.st.accPct / 100) + v.st.dodge / area(v));
          applyDamage(B, c, v, act.dmg * dmgMult(c, act, act.type) * scale * overtimeMult(B), act.type);
        }
        B.events.push({ k: 'area', c, box, act });
        c.cds[i] = B.t + act.cd * sec;
        break;
      }
      case 'chain': {
        spend(c, act.mana);
        const first = plan.tgt;
        const hitT = [first];
        const fire = (tgt, dmg) => {
          const hit = B.rng() < hitChance(c, act, tgt);
          if (hit) { const d = applyDamage(B, c, tgt, dmg * dmgMult(c, act, act.type) * overtimeMult(B), act.type); B.events.push({ k: 'hit', c, tgt, act, d, spell: true }); }
          else B.events.push({ k: 'miss', c, tgt, act, spell: true });
        };
        fire(first, act.dmg);
        let from = first;
        for (let j = 0; j < act.jumps; j++) {
          const next = enemiesOf(B, c).filter((o) => !hitT.includes(o) && gap(o, from) <= act.jumpRange)
            .sort((a, b) => gap(a, from) - gap(b, from) || a.id - b.id)[0];
          if (!next) break;
          hitT.push(next); B.events.push({ k: 'chain', from, to: next });
          fire(next, act.jumpDmg); from = next;
        }
        c.cds[i] = B.t + act.cd * sec;
        break;
      }
      case 'hold': {
        spend(c, act.mana);
        if (B.rng() < hitChance(c, act, plan.tgt)) { plan.tgt.heldUntil = B.t + act.dur * sec; plan.tgt.path = null; B.events.push({ k: 'hold', c, tgt: plan.tgt }); }
        else B.events.push({ k: 'miss', c, tgt: plan.tgt, act, spell: true });
        c.cds[i] = B.t + act.cd * sec;
        break;
      }
      case 'flood': {
        spend(c, act.mana);
        const t = plan.tgt;
        if (t.team === c.team) {
          t.mana = Math.min(t.st.maxMana, t.mana + act.amount / 2);
          B.events.push({ k: 'flood', c, tgt: t, ally: true });
        } else if (B.rng() < hitChance(c, act, t)) {
          t.mana += act.amount;
          B.events.push({ k: 'flood', c, tgt: t });
          if (t.mana >= spellifyAt(t) && t.alive) kill(B, t, c, 'spellified');
        } else B.events.push({ k: 'miss', c, tgt: t, act, spell: true });
        c.cds[i] = B.t + act.cd * sec;
        break;
      }
      case 'heat':
        spend(c, act.mana);
        addHeat(B, c.team, act.heat, c);
        B.events.push({ k: 'heat', c, h: act.heat });
        c.cds[i] = B.t + act.cd * sec;
        break;
      case 'stance':
        c.inStance = !c.inStance;
        c.path = null;
        B.events.push({ k: c.inStance ? 'stanceOn' : 'stanceOff', c });
        c.cds[i] = B.t + Math.round(0.5 * sec);
        break;
    }
  }
  function spend(c, mana) {
    c.mana -= mana;
    if (c.species === 'axolotl') c.hp = Math.min(c.st.maxHp, c.hp + mana * 0.25);
  }

  // ---- the solver (first version): score every ready action against every target --------------
  function threat(B, o) {
    if (o.isStone) return 0;
    let dps = 0;
    for (const a of o.st.actions) {
      if (a.kind === 'attack') dps += a.dmg / a.every * (1 + o.st.weaponPct / 100) * (1 + o.st.atkSpeedPct / 100);
      else if (a.kind === 'bolt' || a.kind === 'chain') dps += a.dmg / Math.max(a.cd, a.mana / Math.max(0.5, o.st.manaRegen));
      else if (a.kind === 'area') dps += a.dmg * 1.5 / Math.max(a.cd, a.mana / Math.max(0.5, o.st.manaRegen));
      else if (a.kind === 'heat' || a.kind === 'stance') dps += 4;
      else if (a.kind === 'hold' || a.kind === 'flood') dps += 6;
    }
    return dps;
  }
  function expectedDamage(B, c, act, tgt, dmg) {
    const p = hitChance(c, act, tgt);
    const raw = dmg * dmgMult(c, act, act.type) * overtimeMult(B);
    const after = tgt.isStone ? raw : Math.max(0, raw - (tgt.st.dr[act.type] || 0));
    let poison = 0;
    if (act.kind === 'attack' && c.st.poisonOnHit && !tgt.isStone) poison = Math.max(0, c.st.poisonOnHit - (tgt.st.dr.poison || 0));
    return p * (after + poison);
  }
  function damageValue(B, c, tgt, ed) {
    if (tgt.isStone) {
      const defenders = B.creatures.filter((o) => o.alive && o.team === tgt.team).length;
      return ed * (defenders ? 0.7 : 2.5);
    }
    const kill = ed >= tgt.hp ? tgt.cost * 0.6 : 0;
    return ed * (1 + 3 * threat(B, tgt) / Math.max(20, tgt.hp)) + kill;
  }
  function inReach(B, c, act, tgt) {
    if (act.range) return gap(c, tgt) <= act.range && los(B, c, tgt);
    return gap(c, tgt) <= (act.reach || 1);
  }
  // What a point of heat is worth now: the points still waiting on the thermometer, spread over
  // the heat it takes to bring them all in (at least 200 degrees' worth).
  function pendingSpawnValue(B, team) {
    const tm = B.teams[team];
    let pts = 0, top = 0;
    for (const o of B.creatures) if (o.team === team && !o.spawned) { pts += o.cost; top = Math.max(top, o.spot); }
    if (!pts) return 0;
    return Math.min(4, 2 * pts / Math.max(200, top - tm.heat));
  }
  function planAction(B, c) {
    let best = null;
    const foes = enemiesOf(B, c).concat([B.teams[1 - c.team].stone]);
    const friends = B.creatures.filter((o) => o.alive && o.team === c.team);
    // A creature that can make heat while creatures are waiting saves its mana for that.
    const heatAct = c.st.actions.find((a) => a.kind === 'heat');
    const reserve = heatAct && pendingSpawnValue(B, c.team) > 0 ? heatAct.mana : 0;
    c.st.actions.forEach((act, i) => {
      if (B.t < c.cds[i]) return;
      if (act.mana && c.mana < act.mana + (act.kind === 'heat' ? 0 : reserve)) return;
      if (c.inStance && act.kind !== 'stance') return;
      const consider = (u, plan) => { if (u > 0 && (!best || u > best.u)) best = Object.assign({ u, i }, plan); };
      const manaCost = (act.mana || 0) * 0.15;
      switch (act.kind) {
        case 'attack':
          for (const t of foes) if (inReach(B, c, act, t)) consider(damageValue(B, c, t, expectedDamage(B, c, act, t, act.dmg)), { tgt: t });
          break;
        case 'bolt':
          for (const t of foes) if (inReach(B, c, act, t)) consider(damageValue(B, c, t, expectedDamage(B, c, act, t, act.dmg)) - manaCost, { tgt: t });
          break;
        case 'chain':
          for (const t of foes) if (!t.isStone && inReach(B, c, act, t)) {
            const extra = enemiesOf(B, c).filter((o) => o !== t && gap(o, t) <= act.jumpRange).length;
            consider(damageValue(B, c, t, expectedDamage(B, c, act, t, act.dmg)) + Math.min(2, extra) * act.jumpDmg * 0.6 - manaCost, { tgt: t });
          }
          break;
        case 'area': {
          const r = (act.area - 1) / 2;
          for (const t of foes) {
            const [tx, ty] = center(t);
            const at = [Math.round(tx), Math.round(ty)];
            const probe = { x: at[0], y: at[1], s: 1 };
            if (gap(c, probe) > act.range || !los(B, c, probe)) continue;
            const box = { x: at[0] - r, y: at[1] - r, s: act.area };
            let u = -manaCost;
            for (const o of B.creatures.filter((q) => q.alive && gap(q, box) === 0)) {
              const sc = act.acc / (act.acc + o.st.dodge / area(o));
              const ed = Math.max(0, act.dmg * dmgMult(c, act, act.type) * sc - (o.st.dr[act.type] || 0));
              u += o.team === c.team ? -1.6 * ed - (ed >= o.hp ? o.cost : 0) : damageValue(B, c, o, ed);
            }
            if (t.isStone) u += act.dmg * 0.7;
            consider(u, { at });
          }
          break;
        }
        case 'hold':
          for (const t of enemiesOf(B, c)) if (inReach(B, c, act, t) && t.heldUntil <= B.t && !t.inStance) {
            consider(hitChance(c, act, t) * threat(B, t) * act.dur * 2.5 - manaCost, { tgt: t });
          }
          break;
        case 'flood':
          for (const t of enemiesOf(B, c)) if (inReach(B, c, act, t)) {
            const p = hitChance(c, act, t);
            const left = spellifyAt(t) - t.mana;
            const u = act.amount >= left ? p * (t.cost * 1.2 + 20) : p * (act.amount / left) * t.cost * 0.5;
            consider(u - manaCost, { tgt: t });
          }
          for (const t of friends) if (t !== c && gap(c, t) <= act.range && t.st.maxMana > 0 && t.mana < t.st.maxMana * 0.4 &&
            t.st.actions.some((a) => a.mana)) consider(Math.min(act.amount / 2, t.st.maxMana - t.mana) * 0.2 - manaCost * 0.5, { tgt: t });
          break;
        case 'heat': {
          const v = pendingSpawnValue(B, c.team);
          consider(act.heat * v - manaCost, {});
          break;
        }
        case 'stance': {
          // Step out only to do something else useful, or before the stance's drain gets dangerous.
          const other = c.st.actions.some((a) => a.kind !== 'stance' && a.kind !== 'heat');
          const near = other && enemiesOf(B, c).some((o) => gap(o, c) <= 2);
          if (c.inStance) { if (near || c.hp < c.st.maxHp * 0.25 || pendingSpawnValue(B, c.team) === 0) consider(50, {}); }
          else if (!near && c.hp > c.st.maxHp * 0.4 && pendingSpawnValue(B, c.team) > 0) consider(act.heat * 3 * pendingSpawnValue(B, c.team), {});
          break;
        }
      }
    });
    return best;
  }
  // Where the creature wants to stand, as a test on positions, and what it's going for.
  function goalFor(B, c) {
    const acts = c.st.actions;
    const dmgActs = acts.filter((a) => a.kind === 'attack' || a.kind === 'bolt' || a.kind === 'chain' || a.kind === 'area' || a.kind === 'hold' || a.kind === 'flood');
    const foes = enemiesOf(B, c);
    const stone = B.teams[1 - c.team].stone, home = B.teams[c.team].stone;
    if (!dmgActs.length || (acts.some((a) => a.kind === 'heat') && pendingSpawnValue(B, c.team) > 0)) {
      // support: stay near home, out of reach of enemies
      return { key: 'home', test: (x, y) => gap({ x, y, s: c.s }, home) <= 3, tgt: home };
    }
    const meleeActs = dmgActs.filter((a) => a.kind === 'attack' && !a.range);
    const reach = meleeActs.length ? Math.max(...meleeActs.map((a) => a.reach || 1)) : 0;
    const range = Math.max(0, ...dmgActs.filter((a) => a.range).map((a) => a.range));
    // choose a target: value against distance
    let tgt = null, bestScore = -1;
    for (const t of foes.concat([stone])) {
      const dist = gap(c, t);
      const base = t.isStone ? (foes.length ? 25 : 1e6) : (10 + 40 * threat(B, t) / Math.max(20, t.hp) + t.cost * 0.1);
      const score = base / (3 + dist);
      if (score > bestScore) { bestScore = score; tgt = t; }
    }
    if (!tgt) tgt = stone;
    if (reach && (!range || reach >= range || c.hp > c.st.maxHp * 0.5)) {
      return { key: 'm' + (tgt.isStone ? 's' : tgt.id), test: (x, y) => gap({ x, y, s: c.s }, tgt) <= reach, tgt };
    }
    // ranged: within range and line of sight, at least 2 tiles from any enemy melee
    const keep = Math.min(2, Math.max(0, range - 1));
    return {
      key: 'r' + (tgt.isStone ? 's' : tgt.id),
      test: (x, y) => {
        const p = { x, y, s: c.s };
        if (gap(p, tgt) > range || !los(B, p, tgt)) return false;
        return !foes.some((o) => o.st.actions.some((a) => a.kind === 'attack' && !a.range) && gap(p, o) < keep);
      },
      tgt,
    };
  }
  function findPath(B, c, test, ignoreCreatures) {
    const { w, h } = B.map;
    const prev = new Int32Array(w * h).fill(-1);
    const seen = new Uint8Array(w * h);
    const start = c.y * w + c.x;
    const q = [start]; seen[start] = 1;
    const leap = c.species === 'frog';
    let head = 0, found = -1, steps = 0;
    while (head < q.length && steps < 2000) {
      const cur = q[head++]; steps++;
      const x = cur % w, y = (cur / w) | 0;
      if (test(x, y) && (cur === start || fits(B, c, x, y, false))) { found = cur; break; }
      for (const [dx, dy] of DIR8) {
        const nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
        const ni = ny * w + nx;
        if (seen[ni]) continue;
        if (!fits(B, c, nx, ny, ignoreCreatures || leap)) continue;
        if (dx && dy && (!fits(B, c, x + dx, y, true) || !fits(B, c, x, y + dy, true))) continue;
        seen[ni] = 1; prev[ni] = cur; q.push(ni);
      }
    }
    if (found < 0) return null;
    const path = [];
    for (let p = found; p !== start; p = prev[p]) path.push(p);
    return path.reverse().map((p) => [p % w, (p / w) | 0]);
  }
  function stepTo(B, c, nx, ny) {
    // attacks of opportunity: leaving an enemy's melee reach
    if (c.species !== 'frog') {
      for (const e of enemiesOf(B, c)) {
        if (e.heldUntil > B.t || e.inStance || B.t < e.reactionAt) continue;
        const melee = e.st.actions.filter((a) => a.kind === 'attack' && !a.range);
        if (!melee.length) continue;
        const r = Math.max(...melee.map((a) => a.reach || 1));
        if (gap(e, c) <= r && gap(e, { x: nx, y: ny, s: c.s }) > r) {
          const a = melee.reduce((p, q) => (q.dmg > p.dmg ? q : p));
          attackOnce(B, e, a, c, true);
          e.reactionAt = B.t + REACTION_CD * TPS;
          if (!c.alive) return;
        }
      }
    }
    c.x = nx; c.y = ny;
  }
  function think(B, c) {
    if (c.heldUntil > B.t) return;
    const plan = planAction(B, c);
    if (plan) { execute(B, c, plan.i, plan); return; }
    if (c.inStance) return;
    // hold position while trading blows in melee (stepping away would provoke and look like dancing)
    const goal = goalFor(B, c);
    if (goal.test(c.x, c.y)) { c.path = null; return; }
    const meleeEngaged = c.st.actions.some((a) => a.kind === 'attack' && !a.range) &&
      enemiesOf(B, c).some((o) => gap(o, c) <= 1);
    if (meleeEngaged && c.hp > c.st.maxHp * 0.25) return;
    c.moveAcc += c.st.speed / TPS;
    if (c.moveAcc < 1) return;
    if (!c.path || !c.path.length || c.goalKey !== goal.key || B.t - c.pathAt > TPS / 2) {
      c.path = findPath(B, c, goal.test, false) || findPath(B, c, goal.test, true);
      c.pathAt = B.t; c.goalKey = goal.key;
    }
    if (!c.path || !c.path.length) { c.moveAcc = Math.min(c.moveAcc, 1); return; }
    const [nx, ny] = c.path[0];
    if (!fits(B, c, nx, ny, c.species === 'frog')) { c.path = null; c.moveAcc = Math.min(c.moveAcc, 1); return; }
    c.path.shift();
    c.moveAcc -= 1;
    stepTo(B, c, nx, ny);
  }

  function step(B) {
    if (B.outcome) return;
    B.t++;
    const sec = B.t / TPS;
    // regeneration, auras, stances
    const alive = B.creatures.filter((c) => c.alive);
    for (const c of alive) {
      let hpR = c.st.hpRegen, mpR = c.st.manaRegen;
      const pcts = [];
      for (const w of alive) if (w.team === c.team) for (const au of w.st.auras) if (au.kind === 'regen' && gap(w, c) <= au.radius) pcts.push(au.pct);
      pcts.sort((a, b) => b - a).forEach((p, k) => {
        const f = stackFactor(k);
        hpR += c.st.maxHp * p / 100 * f * (c.species === 'toad' ? 1.2 : 1);
        mpR += c.st.maxMana * p / 100 * f;
      });
      c.hp = Math.min(c.st.maxHp, c.hp + hpR / TPS);
      if (c.mana < c.st.maxMana) c.mana = Math.min(c.st.maxMana, c.mana + mpR / TPS);
      if (c.inStance) {
        const act = c.st.actions.find((a) => a.kind === 'stance');
        c.hp -= act.hpLoss / TPS;
        addHeat(B, c.team, act.heat / TPS, c);
        if (c.hp <= 0) kill(B, c, null, 'killed');
      }
    }
    if (sec > OVERTIME_AT) for (const tm of B.teams) tm.heat = Math.min(D.heatMax, tm.heat + 5 / TPS);
    spawnReady(B);
    // creatures act, alternating which team goes first
    const order = B.creatures.filter((c) => c.alive).sort((a, b) => ((a.team + B.t) % 2) - ((b.team + B.t) % 2) || a.id - b.id);
    for (const c of order) if (c.alive) think(B, c);
    // the end
    const dead = B.teams.map((tm) => tm.stone.hp <= 0);
    if (dead[0] || dead[1]) {
      B.outcome = dead[0] && dead[1] ? tiebreak(B, 'both stones fell') : { winner: dead[0] ? 1 : 0, how: 'stone destroyed' };
    } else if (sec >= TIME_LIMIT) {
      B.outcome = tiebreak(B, 'time limit');
    }
    if (B.outcome) B.outcome.t = sec;
  }
  function strength(B, team) {
    let s = B.teams[team].stone.hp / D.stoneHp * 300;
    for (const c of B.creatures) if (c.team === team && c.alive) s += c.cost * c.hp / c.st.maxHp;
    return s;
  }
  function tiebreak(B, why) {
    const a = strength(B, 0), b = strength(B, 1);
    return { winner: a === b ? -1 : a > b ? 0 : 1, how: why + ', remaining strength ' + Math.round(a) + ' to ' + Math.round(b) };
  }
  function runToEnd(B, maxSec) {
    while (!B.outcome && B.t < (maxSec || TIME_LIMIT + 1) * TPS) { step(B); B.events.length = 0; }
    return B.outcome;
  }

  return {
    TPS, SHAPES, MAP_SIZES, computeStats, slotUse, freeSlotFor, fitCost, placedCost, teamCost, teamErrors, slotOptions,
    makeMap, passable, newBattle, step, runToEnd, gap, hitChance, spellifyAt, threat, rngFrom, OVERTIME_AT, TIME_LIMIT,
  };
})();
if (typeof module !== 'undefined') module.exports = CF_ENGINE;
