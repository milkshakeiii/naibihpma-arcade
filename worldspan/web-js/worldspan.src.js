// Worldspan, the reset (one mortar on plain dirt), ported from the Rust in worldspan/src at
// f6d5bcd (sim.rs, game.rs, draw.rs, fb.rs, art.rs) for a page with no WebAssembly. Line for
// line: integer-only, deterministic, and checked frame by frame against the Rust build.
//
// The one addition is touch play (`game.touch`), off unless the page turns it on: turn arrows,
// tap wording, a hover point that stays where the finger was, and the note bar at the top.
const Worldspan = (() => {
  'use strict';

  // ---- integer helpers: Rust's semantics ------------------------------------------------------
  const idiv = (a, b) => Math.trunc(a / b); // i32 division, truncating toward zero
  const divE = (a, b) => Math.floor(a / b); // div_euclid for b > 0
  const remE = (a, b) => ((a % b) + b) % b; // rem_euclid for b > 0
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const signum = (v) => (v > 0) - (v < 0);
  const chars = (s) => Array.from(s); // Rust's chars(): code points
  const asciiUpper = (c) => (c >= 'a' && c <= 'z' ? c.toUpperCase() : c);
  const asciiLower = (c) => (c >= 'A' && c <= 'Z' ? c.toLowerCase() : c);
  const utf8len = (s) => new TextEncoder().encode(s).length;

  // ==== art.rs ==================================================================================
  const INK = 1, WHITE = 3, TEXT = 4, DIM = 5, YELLOW = 6, RED = 7, GREEN = 8, UI0 = 9, UI1 = 10, UI2 = 11;
  const DIRT = [16, 17, 18, 19, 20];
  const DUST = 21, DUST_LIGHT = 22;
  const IRON = [28, 29, 30, 31];

  const PALETTE = `__PALETTE__`;
  const SPRITES = `__SPRITES__`;
  // Touch play only: the turn arrows (same characters as sprites.txt).
  const TOUCH_SPRITES = `__TOUCH_SPRITES__`;

  function team(p) {
    return p === 0 ? [32, 33, 34] : [35, 36, 37];
  }

  function teamMap(p) {
    const m = new Uint8Array(256);
    for (let i = 0; i < 256; i++) m[i] = i;
    const a = team(0), b = team(p);
    for (let k = 0; k < 3; k++) m[a[k]] = b[k];
    return m;
  }

  // Art the page may swap in (nb-pixel sprites): extra palette entries, sprites by name, and
  // where the drum's socket sits. Without it, everything is the Rust build's.
  let EXTRA = null;
  let SOCKET_DRAW = 9;
  // Page options (all off for the Rust build): bigger buttons and icons, a ground painted
  // from a fixed 1024x1024 span so resizing the frame only shows more or less of it, and a
  // tower drawn per facing whose muzzle and edge margins come with its art.
  let BIG_UI = false, GROUND_SPAN = 0;
  // Four-facing mortar: turns go a quarter at a time, and each facing has its own muzzle
  // (ground pixels out along the facing, and height), to match where its barrel is drawn.
  let TURN_STEP = 1, MUZZLES = null;
  function useArt(a) {
    EXTRA = a;
    SOCKET_DRAW = a && a.socketH ? a.socketH : 9;
    BIG_UI = !!(a && a.bigUi);
    GROUND_SPAN = (a && a.groundSpan) || 0;
    [MUZZLE, MUZZLE_H] = a && a.muzzle ? a.muzzle : [8, 13];
    EDGE = a && a.edge ? a.edge : [11, 16, 11, 6];
    TURN_STEP = (a && a.turnStep) || 1;
    MUZZLES = (a && a.muzzles) || null;
    PAL = null;
    ART = null;
  }

  let PAL = null;
  function palette() {
    if (PAL) return PAL;
    const pal = new Array(256).fill(0);
    if (EXTRA) for (const k in EXTRA.palette) pal[+k] = (parseInt(EXTRA.palette[k], 16) & 0xfcfcfc) >>> 0;
    for (let line of PALETTE.split('\n')) {
      line = line.trim();
      if (line === '' || line.startsWith('#')) continue;
      const it = line.split(/\s+/);
      pal[parseInt(it[0], 10)] = (parseInt(it[1], 16) & 0xfcfcfc) >>> 0;
    }
    PAL = pal;
    return pal;
  }

  function key(ch) {
    switch (ch) {
      case 'o': return INK;
      case 'w': return TEXT;
      case 'W': return WHITE;
      case 'Y': return YELLOW;
      case 'a': return 24;
      case 'b': return 25;
      case 'c': return 26;
      case 'd': return 27;
      case 'i': return 28;
      case 'j': return 29;
      case 'k': return 30;
      case 'l': return 31;
      case 'p': return 32;
      case 'q': return 33;
      case 'r': return 34;
      case 'x': return 40;
      case 'y': return 41;
      case 'z': return 42;
    }
    if (ch >= '1' && ch <= '7') return 16 + (ch.charCodeAt(0) - 49);
    return 0;
  }

  function parseSprites(text, out) {
    const lines = text.split('\n');
    let li = 0;
    while (li < lines.length) {
      const line = lines[li++].trim();
      if (!line.startsWith('sprite ')) continue;
      const it = line.slice(7).trim().split(/\s+/);
      const name = it[0] || '?';
      let w = 8, h = 8;
      if (it[1] && it[1].includes('x')) {
        const [a, b] = it[1].split('x');
        w = parseInt(a, 10) || 8;
        h = parseInt(b, 10) || 8;
      }
      const s = { w, h, px: new Uint8Array(w * h) };
      let y = 0;
      while (li < lines.length) {
        const row = lines[li++].trim();
        if (row === 'end') break;
        chars(row).forEach((ch, x) => {
          if (x < w && y < h) s.px[y * w + x] = key(ch);
        });
        y++;
      }
      out[name] = s;
    }
    return out;
  }

  let ART = null;
  function art() {
    if (!ART) {
      ART = parseSprites(TOUCH_SPRITES, parseSprites(SPRITES, {}));
      if (EXTRA) for (const k in EXTRA.sprites) {
        const e = EXTRA.sprites[k];
        ART[k] = { w: e.w, h: e.h, px: Uint8Array.from(e.px) };
      }
    }
    return ART;
  }
  function sprite(name) {
    const s = art()[name];
    if (!s) throw new Error('no sprite ' + name);
    return s;
  }

  // ==== fb.rs ===================================================================================
  let FB_W = 640, FB_H = 360;

  const GLYPHS = {
    A: [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11], B: [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
    C: [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e], D: [0x1c, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1c],
    E: [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f], F: [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
    G: [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0e], H: [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
    I: [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e], J: [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0c],
    K: [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11], L: [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
    M: [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11], N: [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
    O: [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e], P: [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
    Q: [0x0e, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0d], R: [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
    S: [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e], T: [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
    U: [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e], V: [0x11, 0x11, 0x11, 0x11, 0x0a, 0x0a, 0x04],
    W: [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11], X: [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11],
    Y: [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04], Z: [0x1f, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f],
    0: [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e], 1: [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
    2: [0x0e, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1f], 3: [0x0e, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0e],
    4: [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02], 5: [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e],
    6: [0x07, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e], 7: [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    8: [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e], 9: [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x1c],
    ':': [0x00, 0x0c, 0x0c, 0x00, 0x0c, 0x0c, 0x00], '.': [0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x0c],
    ',': [0x00, 0x00, 0x00, 0x00, 0x0c, 0x04, 0x08], '!': [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
    '-': [0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x00], '+': [0x00, 0x04, 0x04, 0x1f, 0x04, 0x04, 0x00],
    '/': [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10], "'": [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
    'x': [0x00, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x00], '×': [0x00, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x00],
    '?': [0x0e, 0x11, 0x01, 0x06, 0x04, 0x00, 0x04], '(': [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
    ')': [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08], '>': [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
    '<': [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02], '=': [0x00, 0x00, 0x1f, 0x00, 0x1f, 0x00, 0x00],
    '%': [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03], '"': [0x0a, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00],
    ';': [0x00, 0x0c, 0x0c, 0x00, 0x0c, 0x04, 0x08],
  };
  const BLANK = [0, 0, 0, 0, 0, 0, 0];
  function glyph(ch) {
    const c = asciiUpper(ch);
    // The Rust arm 'x' | '×' only ever sees '×': a lowercase x was made uppercase first.
    if (c === 'x') return BLANK;
    return GLYPHS[c] || BLANK;
  }

  class Fb {
    constructor() {
      this.px = new Uint8Array(FB_W * FB_H);
    }
    pset(x, y, col) {
      if (x >= 0 && y >= 0 && x < FB_W && y < FB_H) this.px[y * FB_W + x] = col;
    }
    get(x, y) {
      return x >= 0 && y >= 0 && x < FB_W && y < FB_H ? this.px[y * FB_W + x] : 0;
    }
    rect(x, y, w, h, col) {
      const x0 = Math.max(x, 0), x1 = Math.min(x + w, FB_W);
      if (x1 <= x0) return;
      for (let py = Math.max(y, 0); py < Math.min(y + h, FB_H); py++) {
        this.px.fill(col, py * FB_W + x0, py * FB_W + x1);
      }
    }
    frame(x, y, w, h, col) {
      this.rect(x, y, w, 1, col);
      this.rect(x, y + h - 1, w, 1, col);
      this.rect(x, y, 1, h, col);
      this.rect(x + w - 1, y, 1, h, col);
    }
    bevel(x, y, w, h, fill, hi, lo) {
      this.rect(x, y, w, h, INK);
      this.rect(x + 1, y + 1, w - 2, h - 2, fill);
      this.rect(x + 1, y + 1, w - 2, 1, hi);
      this.rect(x + 1, y + 1, 1, h - 2, hi);
      this.rect(x + 1, y + h - 2, w - 2, 1, lo);
      this.rect(x + w - 2, y + 1, 1, h - 2, lo);
    }
    lineDotted(x0, y0, x1, y1, col, gap, phase) {
      const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
      const sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
      let x = x0, y = y0, err = dx + dy, k = phase;
      for (;;) {
        if (k % gap === 0) this.pset(x, y, col);
        k++;
        if (x === x1 && y === y1) break;
        const e2 = 2 * err;
        if (e2 >= dy) { err += dy; x += sx; }
        if (e2 <= dx) { err += dx; y += sy; }
      }
    }
    blit(s, x, y) {
      for (let sy = 0; sy < s.h; sy++) {
        for (let sx = 0; sx < s.w; sx++) {
          const c = s.px[sy * s.w + sx];
          if (c !== 0) this.pset(x + sx, y + sy, c);
        }
      }
    }
    blitMap(s, x, y, map, flip, ghost) {
      for (let sy = 0; sy < s.h; sy++) {
        for (let sx = 0; sx < s.w; sx++) {
          const c = s.px[sy * s.w + (flip ? s.w - 1 - sx : sx)];
          if (c !== 0 && (!ghost || ((x + sx + y + sy) & 1) === 0)) this.pset(x + sx, y + sy, map[c]);
        }
      }
    }
    text(s, x, y, col, scale) {
      let cx = x;
      for (const ch of chars(s)) {
        const g = glyph(ch);
        for (let row = 0; row < 7; row++) {
          for (let bit = 0; bit < 5; bit++) {
            if (g[row] & (0x10 >> bit)) this.rect(cx + bit * scale, y + row * scale, scale, scale, col);
          }
        }
        cx += 6 * scale;
      }
    }
    textShadow(s, x, y, col, scale) {
      this.text(s, x + Math.max(scale, 1), y + Math.max(scale, 1), INK, scale);
      this.text(s, x, y, col, scale);
    }
    static textWidth(s, scale) {
      return (chars(s).length * 6 - 1) * scale;
    }
    textCentered(s, cx, y, col, scale) {
      this.textShadow(s, cx - idiv(Fb.textWidth(s, scale), 2), y, col, scale);
    }
    // Expand into an exact (640 n) x (360 n) RGBA image (as 32-bit words, little-endian), every
    // logical pixel an n x n block; with scanlines (n >= 2) the bottom row of each is ~22% darker.
    present(out32, n, scanlines, pal) {
      n = Math.max(n, 1);
      const w = FB_W * n;
      const lut = new Uint32Array(256), dim = new Uint32Array(256);
      const d = (v) => ((v * 200) >> 8) & 0xfc;
      for (let i = 0; i < 256; i++) {
        const c = pal[i] & 0xfcfcfc;
        const r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
        lut[i] = ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
        dim[i] = ((255 << 24) | (d(b) << 16) | (d(g) << 8) | d(r)) >>> 0;
      }
      const lines = scanlines && n >= 2;
      const px = this.px;
      for (let y = 0; y < FB_H; y++) {
        const row0 = y * n * w, src = y * FB_W;
        for (let x = 0; x < FB_W; x++) {
          const c = lut[px[src + x]];
          const o = row0 + x * n;
          for (let k = 0; k < n; k++) out32[o + k] = c;
        }
        const full = lines ? n - 1 : n;
        for (let sub = 1; sub < full; sub++) out32.copyWithin(row0 + sub * w, row0, row0 + w);
        if (lines) {
          const last = row0 + (n - 1) * w;
          for (let x = 0; x < FB_W; x++) {
            const c = dim[px[src + x]];
            const o = last + x * n;
            for (let k = 0; k < n; k++) out32[o + k] = c;
          }
        }
      }
    }
  }

  // ==== sim.rs ==================================================================================
  let FIELD_W = 640, FIELD_H = 360;
  // Where the first mortar stands, and how many pebbles and cracks the dirt gets.
  let START = [160, 184], PEBBLES = 220, CRACKS = 16;

  // The page may pick a smaller frame for bigger pixels: the field shrinks with it, and the
  // start point and the dirt's pebbles and cracks keep their proportions. 640x360 is the
  // Rust build's, which the parity check runs at.
  function setSize(w, h) {
    FB_W = FIELD_W = w;
    FB_H = FIELD_H = h;
    START = [Math.round((160 * w) / 640), Math.round((184 * h) / 360)];
    const area = (w * h) / (640 * 360);
    PEBBLES = Math.round(220 * area);
    CRACKS = Math.round(16 * area);
    if (GROUND_SPAN) {
      const span = (GROUND_SPAN * GROUND_SPAN) / (640 * 360);
      PEBBLES = Math.round(220 * span);
      CRACKS = Math.round(16 * span);
    }
  }
  const RELOAD = 45, FIRST_SHOT = 12, RANGE = 120, FLIGHT = 75, PEAK = 32;
  let MUZZLE = 8, MUZZLE_H = 13;
  const KICK = 3;
  const DENT_TICKS = 150, PUFF_TICKS = 12;
  const DIRS = [[0, -1000], [707, -707], [1000, 0], [707, 707], [0, 1000], [-707, 707], [-1000, 0], [-707, -707]];

  function roundDiv(a, b) {
    return a >= 0 ? idiv(a + idiv(b, 2), b) : -idiv(-a + idiv(b, 2), b);
  }
  function along(face, len) {
    const [dx, dy] = DIRS[face & 7];
    return [roundDiv(dx * len, 1000), roundDiv(dy * len, 1000)];
  }

  class Tower {
    constructor(teamId, x, y, face) {
      this.team = teamId;
      this.x = x;
      this.y = y;
      this.face = face & 7;
      this.reload = FIRST_SHOT;
      this.kick = 0;
    }
    clone() {
      const t = new Tower(this.team, this.x, this.y, this.face);
      t.reload = this.reload;
      t.kick = this.kick;
      return t;
    }
    muzzle() {
      const [dx, dy] = along(this.face, MUZZLES ? MUZZLES[this.face & 7][0] : MUZZLE);
      return [this.x + dx, this.y + dy];
    }
    landing() {
      const [mx, my] = this.muzzle();
      const [dx, dy] = along(this.face, RANGE);
      return [mx + dx, my + dy];
    }
  }

  function discGround(d) {
    const [dx, dy] = DIRS[d.face];
    const f = (v) => roundDiv(v * RANGE * d.t, 1000 * FLIGHT);
    return [d.x0 + f(dx), d.y0 + f(dy)];
  }
  function discHeight(d) {
    const t = d.t, f = FLIGHT, h0 = d.h0 === undefined ? MUZZLE_H : d.h0;
    return idiv(h0 * (f - t), f) + idiv(4 * PEAK * t * (f - t), f * f);
  }

  let EDGE = [11, 16, 11, 6];
  function clampToField(x, y) {
    const [l, t, r, b] = EDGE;
    return [clamp(x, l, FIELD_W - 1 - r), clamp(y, t, FIELD_H - 1 - b)];
  }

  class World {
    constructor(towers) {
      this.t = 0;
      this.towers = towers || [new Tower(0, START[0], START[1], 2)];
      this.discs = [];
      this.dents = [];
      this.puffs = [];
      this.events = [];
    }
    apply(o) {
      const tw = this.towers[o.i];
      if (!tw) return;
      if (o.kind === 'turn') tw.face = remE(tw.face + o.by, 8);
      else [tw.x, tw.y] = clampToField(o.x, o.y);
    }
    step() {
      this.t = (this.t + 1) >>> 0;
      this.towers.forEach((tw, i) => {
        tw.kick = Math.max(tw.kick - 1, 0);
        tw.reload -= 1;
        if (tw.reload <= 0) {
          tw.reload = RELOAD;
          tw.kick = KICK;
          const [x0, y0] = tw.muzzle();
          const disc = { team: tw.team, x0, y0, face: tw.face, t: 0 };
          if (MUZZLES) disc.h0 = MUZZLES[tw.face & 7][1];
          this.discs.push(disc);
          this.events.push({ kind: 'launch', i });
        }
      });
      for (const m of this.dents) m.age += 1;
      for (const m of this.puffs) m.age += 1;
      this.dents = this.dents.filter((m) => m.age < DENT_TICKS);
      this.puffs = this.puffs.filter((m) => m.age < PUFF_TICKS);
      for (const d of this.discs) d.t += 1;
      const landed = this.discs.filter((d) => d.t >= FLIGHT);
      this.discs = this.discs.filter((d) => d.t < FLIGHT);
      for (const d of landed) {
        const [x, y] = discGround(d);
        this.dents.push({ x, y, age: 0 });
        this.puffs.push({ x, y, age: 0 });
        this.events.push({ kind: 'land', x, y });
      }
    }
  }

  // ==== game.rs =================================================================================
  const SFX = { CLICK: 1, LAUNCH: 2, LAND: 4, TURN: 8, MOVE: 16 };
  // [button, x, y, size]. The turn arrows are touch play's own.
  const BUTTONS = () => BIG_UI
    ? [['pause', FB_W - 54, 4, 24], ['note', FB_W - 28, 4, 24]]
    : [['pause', FB_W - 42, 4, 18], ['note', FB_W - 22, 4, 18]];
  const TURN_BUTTONS = () => BIG_UI
    ? [['turnL', FB_W - 78, FB_H - 40, 36], ['turnR', FB_W - 40, FB_H - 40, 36]]
    : [['turnL', FB_W - 66, FB_H - 34, 30], ['turnR', FB_W - 34, FB_H - 34, 30]];
  // A finger is wider than a pointer: touch hits reach this far past a button's edge.
  const TOUCH_SLOP = 4;

  class Game {
    constructor(seed) {
      this.world = new World();
      this.fb = new Fb();
      this.t = 0;
      this.mouse = [-100, -100];
      this.paused = false;
      this.scanlines = true;
      this.sfx = 0;
      this.outbox = [];
      this.feedback = { k: 'closed' };
      this.orders = [];
      this.moved = false;
      this.turned = false;
      this.seed = seed >>> 0;
      this.ground = paintGround(this.seed);
      this.touch = false;
    }

    // A new frame size: the field follows it, the dirt is repainted (with a ground span it
    // doesn't move), and towers step inside the new edges. Nothing else resets.
    resize(w, h) {
      if (w === FB_W && h === FB_H) return;
      setSize(w, h);
      this.fb = new Fb();
      this.ground = paintGround(this.seed);
      for (const t of this.world.towers) [t.x, t.y] = clampToField(t.x, t.y);
    }

    running() {
      return !this.paused && (this.feedback.k === 'closed' || this.feedback.k === 'sent');
    }

    frame() {
      this.t += 1;
      if (this.running()) {
        const orders = this.orders;
        this.orders = [];
        for (const o of orders) this.world.apply(o);
        this.world.step();
        const events = this.world.events;
        this.world.events = [];
        for (const e of events) this.sfx |= e.kind === 'launch' ? SFX.LAUNCH : SFX.LAND;
      }
      if (this.feedback.k === 'sent') {
        this.feedback.n -= 1;
        if (this.feedback.n <= 0) this.feedback = { k: 'closed' };
      }
      draw(this);
    }

    // The tower as it will be once the waiting orders apply.
    tower(i) {
      const w = new World(this.world.towers.map((t) => t.clone()));
      for (const o of this.orders) w.apply(o);
      return w.towers[i] || null;
    }

    order(o) {
      if (o.kind === 'turn' && TURN_STEP !== 1) o = { kind: 'turn', i: o.i, by: o.by * TURN_STEP };
      if (o.kind === 'turn') {
        this.turned = true;
        this.sfx |= SFX.TURN;
      } else {
        this.moved = true;
        this.sfx |= SFX.MOVE;
      }
      this.orders.push(o);
      if (!this.running()) {
        const orders = this.orders;
        this.orders = [];
        for (const q of orders) this.world.apply(q);
      }
    }

    push(i) {
      if (i.t === 'move') this.mouse = [i.x, i.y];
      if (this.feedbackInput(i)) return;
      switch (i.t) {
        case 'down':
          if (i.b === 0) this.click(i.x, i.y);
          break;
        case 'wheel':
          if (i.d !== 0) this.order({ kind: 'turn', i: 0, by: signum(i.d) });
          break;
        case 'key':
          if (i.code === 9) this.scanlines = !this.scanlines;
          else if (i.code === 16) this.press('note');
          break;
        case 'char':
          if (i.c === ' ') this.press('pause');
          else if (i.c === 'q') this.order({ kind: 'turn', i: 0, by: 1 });
          else if (i.c === 'Q') this.order({ kind: 'turn', i: 0, by: -1 });
          break;
      }
    }

    towerAt(x, y) {
      for (let i = this.world.towers.length - 1; i >= 0; i--) {
        const tw = this.tower(i);
        const ts = towerSprite(tw);
        const s = ts ? ts.s : sprite('drum'), left = tw.x - (s.w >> 1);
        if (x >= left && x < left + s.w && y >= tw.y + 5 - s.h && y < tw.y + 6) return i;
      }
      return null;
    }

    buttons() {
      return this.touch ? BUTTONS().concat(TURN_BUTTONS()) : BUTTONS();
    }

    buttonAt(x, y) {
      const m = this.touch ? TOUCH_SLOP : 0;
      const hit = this.buttons().find(([, bx, by, s]) => x >= bx - m && y >= by - m && x < bx + s + m && y < by + s + m);
      return hit ? hit[0] : null;
    }

    click(x, y) {
      const b = this.buttonAt(x, y);
      if (b !== null) {
        this.press(b);
        if (this.touch) {
          // A finger doesn't hover. After a turn arrow, rest on the tower so its aim shows the
          // new facing; after any other button, rest nowhere.
          const tw = b === 'turnL' || b === 'turnR' ? this.tower(0) : null;
          this.mouse = tw ? [tw.x, tw.y - 4] : [-100, -100];
        }
        return;
      }
      const i = this.towerAt(x, y);
      if (i !== null) this.order({ kind: 'turn', i, by: 1 });
      else this.order({ kind: 'move', i: 0, x, y });
    }

    press(b) {
      this.sfx |= SFX.CLICK;
      if (b === 'pause') this.paused = !this.paused;
      else if (b === 'note') this.feedback = { k: 'open' };
      else if (b === 'turnL') this.order({ kind: 'turn', i: 0, by: -1 });
      else if (b === 'turnR') this.order({ kind: 'turn', i: 0, by: 1 });
    }

    // ---- feedback ----
    feedbackInput(i) {
      const f = this.feedback;
      if (f.k === 'closed' || f.k === 'sent') return false;
      if (f.k === 'open') {
        if (i.t === 'char') {
          const c = asciiLower(i.c);
          if (c === 'k') this.sendFeedback('keep', '');
          else if (c === 'c') this.sendFeedback('change', '');
          else if (c === 'd') this.sendFeedback('drop', '');
          else if (c === 'n') this.feedback = { k: 'typing', s: '' };
        } else if (i.t === 'key' && i.code === 3) {
          this.feedback = { k: 'closed' };
        } else if (i.t === 'down' && i.b === 0) {
          const b = feedbackButton(this, i.x, i.y);
          if (b === 0) this.sendFeedback('keep', '');
          else if (b === 1) this.sendFeedback('change', '');
          else if (b === 2) this.sendFeedback('drop', '');
          else if (b === 3) this.feedback = { k: 'typing', s: '' };
          else if (b !== null) this.feedback = { k: 'closed' };
        }
        return true;
      }
      // Typing.
      let s = f.s;
      if (i.t === 'char' && utf8len(s) < 300) {
        this.feedback = { k: 'typing', s: s + i.c };
      } else if (i.t === 'key' && i.code === 4) {
        const cs = chars(s);
        cs.pop();
        this.feedback = { k: 'typing', s: cs.join('') };
      } else if (i.t === 'key' && i.code === 2) {
        this.sendFeedback('note', s);
      } else if (i.t === 'key' && i.code === 3) {
        this.feedback = { k: 'open' };
      } else if (this.touch && i.t === 'down' && i.b === 0 && !inBar(this, i.x, i.y)) {
        // Touch play has no Esc: a tap outside the bar goes back.
        this.feedback = { k: 'open' };
      }
      return true;
    }

    // Touch play: the page's own text box holds the note; it hands the whole text over.
    setNote(text) {
      if (this.feedback.k !== 'typing') return;
      let s = '';
      for (const c of chars(text)) {
        if (utf8len(s) >= 300) break;
        s += c;
      }
      this.feedback = { k: 'typing', s };
    }

    sendFeedback(kind, text) {
      let esc = '';
      for (const c of chars(text)) {
        if (c === '"') esc += '\\"';
        else if (c === '\\') esc += '\\\\';
        else if (c.codePointAt(0) < 32) esc += ' ';
        else esc += c;
      }
      this.outbox.push(`{"kind":"${kind}","text":"${esc}","state":"${this.stateLine()}"}`);
      this.feedback = { k: 'sent', n: 30 };
      this.sfx |= SFX.CLICK;
    }

    stateLine() {
      const w = this.world;
      const towers = w.towers.map((t) => `(${t.x},${t.y}) facing ${t.face}`);
      return `tick ${w.t} towers ${towers.join(' ')} discs in the air ${w.discs.length}`;
    }

    typing() {
      return this.feedback.k === 'typing';
    }
  }

  // ==== draw.rs =================================================================================
  function hash(x, y, seed) {
    let h = (Math.imul(x, 0x8da6b343) ^ Math.imul(y, 0xd8163841) ^ Math.imul(seed, 0xcb1ab31f)) >>> 0;
    h = (h ^ (h >>> 13)) >>> 0;
    h = Math.imul(h, 0x5bd1e995) >>> 0;
    return (h ^ (h >>> 15)) >>> 0;
  }

  function noise(x, y, cell, seed) {
    const cx = divE(x, cell), cy = divE(y, cell);
    const fx = remE(x, cell), fy = remE(y, cell);
    const v = (i, j) => hash(cx + i, cy + j, seed) & 255;
    const top = v(0, 0) * (cell - fx) + v(1, 0) * fx;
    const bot = v(0, 1) * (cell - fx) + v(1, 1) * fx;
    return idiv(top * (cell - fy) + bot * fy, cell * cell);
  }

  function paintGround(seed) {
    const fb = new Fb();
    for (let y = 0; y < FB_H; y++) {
      for (let x = 0; x < FB_W; x++) {
        const n = idiv(noise(x, y, 96, seed) * 2 + noise(x, y, 32, (seed ^ 0x55) >>> 0), 3);
        const light = clamp(idiv((n - 90) * 3, 4), 10, 70);
        const dark = clamp(idiv((170 - n) * 3, 4), 10, 70);
        const r = hash(x, y, (seed ^ 0xa5a5) >>> 0) & 255;
        let c;
        if (r < light) c = r < Math.floor(light / 8) ? DIRT[4] : DIRT[3];
        else if (r > 255 - dark) c = DIRT[1];
        else c = DIRT[2];
        fb.pset(x, y, c);
      }
    }
    for (let k = 0; k < CRACKS; k++) {
      let x = hash(k, 1, seed) % (GROUND_SPAN || FB_W), y = hash(k, 2, seed) % (GROUND_SPAN || FB_H);
      const [dx, dy] = [[1, 0], [1, 1], [0, 1], [1, -1]][hash(k, 3, seed) % 4];
      const steps = 6 + (hash(k, 4, seed) % 10);
      for (let s = 0; s < steps; s++) {
        fb.pset(x, y, DIRT[0]);
        const j = hash(k, 10 + s, seed) % 3;
        x += dx + (dy !== 0 && j === 1 ? 1 : 0);
        y += dy + (dx !== 0 && j === 2 ? 1 : 0);
      }
    }
    for (let k = 0; k < PEBBLES; k++) {
      const x = hash(k, 5, seed) % (GROUND_SPAN || FB_W);
      const y = hash(k, 6, seed) % (GROUND_SPAN || FB_H);
      const kind = hash(k, 7, seed) % 9;
      if (kind === 0) {
        fb.rect(x, y, 3, 2, DIRT[4]);
        fb.pset(x - 1, y + 1, DIRT[4]);
        fb.pset(x, y, DUST);
        fb.pset(x + 1, y + 1, DIRT[3]);
        fb.pset(x + 2, y + 1, DIRT[3]);
        fb.rect(x, y + 2, 3, 1, DIRT[0]);
        fb.pset(x + 3, y + 1, DIRT[0]);
      } else if (kind <= 3) {
        fb.pset(x, y, DIRT[4]);
        fb.pset(x + 1, y, DIRT[3]);
        fb.pset(x + 1, y + 1, DIRT[0]);
      } else {
        fb.pset(x, y, DIRT[4]);
        fb.pset(x + 1, y + 1, DIRT[0]);
      }
    }
    return fb.px;
  }

  function draw(g) {
    const fb = g.fb;
    fb.px.set(g.ground);
    const w = g.world;

    for (const m of w.dents) dent(fb, m.x, m.y, m.age);
    for (const d of w.discs) {
      const [x, y] = discGround(d);
      shadow(fb, x, y, discHeight(d));
    }

    const towers = [];
    for (let i = 0; i < w.towers.length; i++) {
      const t = g.tower(i);
      if (t) towers.push(t);
    }
    towers.sort((a, b) => a.y - b.y);
    const hover = g.feedback.k === 'closed' ? g.towerAt(g.mouse[0], g.mouse[1]) : null;
    if (hover !== null) {
      const t = g.tower(hover);
      if (t) aim(fb, t);
    }
    for (const t of towers) tower(fb, t);

    const discs = w.discs.slice().sort((a, b) => discGround(a)[1] - discGround(b)[1]);
    for (const d of discs) {
      const [x, y] = discGround(d);
      const s = sprite(idiv(d.t, 2) % 2 === 0 ? 'disc0' : 'disc1');
      fb.blit(s, x - (s.w >> 1), y - discHeight(d) - (s.h >> 1));
    }
    for (const m of w.puffs) puff(fb, m.x, m.y, m.age);

    controls(fb, g);
    feedbackBar(fb, g);
  }

  function dent(fb, x, y, age) {
    const fading = age > idiv(DENT_TICKS * 2, 3);
    const put = (px, py, c) => {
      if (!fading || ((px + py) & 1) === 0) fb.pset(px, py, c);
    };
    for (let dx = -3; dx <= 3; dx++) {
      put(x + dx, y - 2, Math.abs(dx) === 3 ? DIRT[1] : DIRT[0]);
      put(x + dx, y + 1, DIRT[4]);
    }
    for (let dx = -4; dx <= 4; dx++) {
      const c = Math.abs(dx) === 4 ? DIRT[1] : DIRT[0];
      put(x + dx, y - 1, c);
      put(x + dx, y, dx >= 2 ? DIRT[3] : c);
    }
    put(x - 2, y + 2, DIRT[4]);
    put(x + 2, y + 2, DIRT[4]);
    if (!fading) {
      for (const [dx, dy] of [[-7, -2], [6, -3], [8, 1], [-6, 2], [1, -4], [-2, 4], [4, 3], [-9, 0]]) {
        fb.pset(x + dx, y + dy, DIRT[4]);
      }
    }
  }

  function shadow(fb, x, y, h) {
    const r = Math.round((4 * sprite('disc0').w) / 11);
    const rows = h < 20 ? [[-1, r - 1], [0, r], [1, r - 1]] : [[0, r - 1], [1, r - 2]];
    for (const [dy, r] of rows) {
      for (let dx = -r; dx <= r; dx++) {
        const c = fb.get(x + dx, y + dy);
        fb.pset(x + dx, y + dy, darker(c));
      }
    }
  }

  function darker(c) {
    const i = DIRT.indexOf(c);
    if (i >= 2) return DIRT[i - 2];
    if (i >= 0) return INK;
    if (c === DUST || c === DUST_LIGHT) return DIRT[2];
    return c;
  }

  function aim(fb, t) {
    const [mx, my] = t.muzzle();
    const [lx, ly] = t.landing();
    fb.lineDotted(mx, my, lx, ly, DIRT[4], 4, 0);
    for (const [dx, dy] of [[-4, 0], [4, 0], [-3, -1], [3, -1], [-3, 1], [3, 1], [-1, -2], [1, -2], [-1, 2], [1, 2]]) {
      fb.pset(lx + dx, ly + dy, YELLOW);
    }
    fb.pset(lx, ly, YELLOW);
  }

  // The facing's sprite and whether it is mirrored, when the art draws the whole mortar.
  const FACING = [['tower_n', false], ['tower_ne', false], ['tower_e', false], ['tower_se', false],
    ['tower_s', false], ['tower_se', true], ['tower_e', true], ['tower_ne', true]];
  // The four-facing mortar: one base for every facing (never mirrored), and the facing's barrel.
  const BARREL = { 0: ['cannon_n', false], 2: ['cannon_e', false], 4: ['cannon_s', false], 6: ['cannon_e', true] };
  function towerSprite(t) {
    if (art().mortar_base) return { s: sprite('mortar_base'), flip: false };
    if (!art().tower_e) return null;
    const [name, flip] = FACING[t.face & 7];
    return { s: sprite(name), flip };
  }

  function tower(fb, t) {
    if (art().mortar_base) {
      const base = sprite('mortar_base');
      const bx = t.x - (base.w >> 1), by = t.y + 6 - base.h;
      fb.blitMap(base, bx, by, teamMap(t.team), false, false);
      const [name, flip] = BARREL[t.face & 6] || BARREL[2];
      // Recoil: a shot knocks the barrel (only) a pixel back from where it points.
      const [dx, dy] = DIRS[t.face & 7];
      const kx = t.kick > 0 ? -signum(dx) : 0, ky = t.kick > 0 ? -signum(dy) : 0;
      fb.blitMap(sprite(name), bx + kx, by + ky, teamMap(t.team), flip, false);
      return;
    }
    const ts = towerSprite(t);
    if (ts) {
      // Recoil: a shot knocks the mortar a pixel back from where it points.
      const [dx, dy] = DIRS[t.face & 7];
      const kx = t.kick > 0 ? -signum(dx) : 0, ky = t.kick > 0 ? -signum(dy) : 0;
      fb.blitMap(ts.s, t.x - (ts.s.w >> 1) + kx, t.y + 6 - ts.s.h + ky, teamMap(t.team), ts.flip, false);
      return;
    }
    const drum = sprite('drum');
    fb.blitMap(drum, t.x - (drum.w >> 1), t.y + 6 - drum.h, teamMap(t.team), false, false);
    const len = t.kick > 0 ? MUZZLE - 3 : MUZZLE;
    const [gx, gy] = along(t.face, len);
    const lift = idiv((MUZZLE_H - SOCKET_DRAW) * len, MUZZLE);
    const x0 = t.x, y0 = t.y - SOCKET_DRAW;
    const x1 = x0 + gx, y1 = y0 + gy - lift;
    const pts = linePoints(x0, y0, x1, y1);
    for (const [px, py] of pts) {
      for (let dy = -4; dy <= 3; dy++) {
        for (let dx = -4; dx <= 3; dx++) {
          const corner = (dx === -4 || dx === 3) && (dy === -4 || dy === 3);
          if (!corner) fb.pset(px + dx, py + dy, INK);
        }
      }
    }
    for (const [px, py] of pts) fb.rect(px - 3, py - 3, 6, 6, IRON[0]);
    for (const [px, py] of pts) fb.rect(px - 3, py - 3, 5, 5, IRON[1]);
    for (const [px, py] of pts) {
      fb.rect(px - 2, py - 3, 3, 1, IRON[2]);
      fb.rect(px - 3, py - 2, 1, 2, IRON[2]);
    }
    fb.rect(x1 - 2, y1 - 2, 4, 3, IRON[0]);
    fb.rect(x1 - 1, y1 - 1, 2, 2, INK);
    fb.rect(x1 - 1, y1 - 3, 2, 1, IRON[3]);
  }

  function linePoints(x0, y0, x1, y1) {
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
    const sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let x = x0, y = y0, err = dx + dy;
    const out = [];
    for (;;) {
      out.push([x, y]);
      if (x === x1 && y === y1) return out;
      const e2 = 2 * err;
      if (e2 >= dy) { err += dy; x += sx; }
      if (e2 <= dx) { err += dx; y += sy; }
    }
  }

  const RING = [
    [1000, 0], [901, 434], [623, 782], [223, 975], [-223, 975], [-623, 782], [-901, 434],
    [-1000, 0], [-901, -434], [-623, -782], [-223, -975], [223, -975], [623, -782], [901, -434],
  ];
  const RISE = [0, 2, 4, 5, 6, 6, 5, 4, 3, 2, 1, 0];

  function puff(fb, x, y, age) {
    if (age < 2) {
      for (let dy = -1; dy <= 1; dy++) {
        const r = 5 - Math.abs(dy) * 2 + age * 2;
        fb.rect(x - r, y + dy, 2 * r + 1, 1, age === 0 ? DUST_LIGHT : DUST);
      }
    }
    RING.forEach(([ux, uy], k) => {
      const speed = 3 + ((k * 7) % 3);
      const r = 4 + idiv(age * speed, 2);
      const rise = RISE[clamp(age, 0, 11)] * (1 + (k % 2));
      const px = x + idiv(ux * r, 1000);
      const py = y + idiv(uy * r, 2200) - idiv(rise, 2);
      const col = age < 4 ? DUST_LIGHT : age < 8 ? DUST : DIRT[4];
      if (age < 5) fb.rect(px, py, 2, 2, col);
      else fb.pset(px, py, col);
    });
  }

  const ICONS = { turnL: 'icon_turn_l', turnR: 'icon_turn_r' };

  function controls(fb, g) {
    const over = g.feedback.k === 'closed' ? g.buttonAt(g.mouse[0], g.mouse[1]) : null;
    for (const [b, x, y, size] of g.buttons()) {
      const lit = over === b || (b === 'pause' && g.paused);
      fb.bevel(x, y, size, size, lit ? UI2 : UI1, UI2, UI0);
      const L = BIG_UI ? '_l' : '';
      const icon = b === 'pause' ? (g.paused ? 'icon_play' + L : 'icon_pause' + L) : b === 'note' ? 'icon_note' + L : ICONS[b];
      const s = sprite(icon);
      fb.blit(s, x + idiv(size - s.w, 2), y + idiv(size - s.h, 2));
    }
    if (over !== null && !g.touch) {
      const tip = over === 'pause' ? (g.paused ? 'GO  SPACE' : 'PAUSE  SPACE') : 'NOTE  F9';
      fb.textShadow(tip, FB_W - 6 - Fb.textWidth(tip, 1), BIG_UI ? 32 : 26, TEXT, 1);
    }
    if (g.paused) fb.textShadow('PAUSED', idiv(FB_W, 2) - idiv(Fb.textWidth('PAUSED', 1), 2), 8, TEXT, 1);
    if (!(g.moved && g.turned)) {
      const s = g.touch
        ? 'TAP GROUND: MOVE    TAP THE TOWER OR AN ARROW: TURN'
        : 'CLICK GROUND: MOVE    Q, WHEEL OR CLICK THE TOWER: TURN';
      // Where the turn arrows would cover it, the guide goes on two lines.
      const room = g.touch ? TURN_BUTTONS()[0][1] - 4 : FB_W;
      const lines = 8 + Fb.textWidth(s, 1) <= room ? [s] : s.split('    ');
      lines.forEach((l, i) => fb.textShadow(l, 8, FB_H - 14 - 10 * (lines.length - 1 - i), DIM, 1));
    }
  }

  // The note bar. Touch play puts it near the top, clear of the phone's keyboard.
  function barRect(g) {
    return [idiv(FB_W, 2) - 170, g.touch ? 34 : idiv(FB_H, 2) - 30, 340, 60];
  }
  function inBar(g, x, y) {
    const [bx, by, bw, bh] = barRect(g);
    return x >= bx && y >= by && x < bx + bw && y < by + bh;
  }

  function feedbackButton(g, x, y) {
    const [bx, by] = barRect(g);
    for (let i = 0; i < 5; i++) {
      const x0 = bx + 8 + i * 66, y0 = by + 28;
      if (x >= x0 && y >= y0 && x < x0 + 60 && y < y0 + 20) return i;
    }
    return null;
  }

  function feedbackBar(fb, g) {
    const [bx, by, bw, bh] = barRect(g);
    const f = g.feedback;
    if (f.k === 'sent') {
      const failed = f.failed === true;
      fb.rect(bx + 100, by + 20, 140, 16, UI0);
      fb.frame(bx + 100, by + 20, 140, 16, failed ? RED : GREEN);
      fb.textCentered(failed ? 'NOT SAVED' : 'SAVED', idiv(FB_W, 2), by + 25, failed ? RED : GREEN, 1);
    } else if (f.k === 'open') {
      fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
      fb.textCentered('THIS GAME:', idiv(FB_W, 2), by + 8, TEXT, 1);
      const labels = g.touch ? ['KEEP', 'CHANGE', 'DROP', 'NOTE', 'CLOSE'] : ['K KEEP', 'C CHANGE', 'D DROP', 'N NOTE', 'ESC'];
      labels.forEach((l, i) => {
        const x0 = bx + 8 + i * 66;
        fb.bevel(x0, by + 28, 60, 20, UI1, UI2, UI0);
        fb.textCentered(l, x0 + 30, by + 34, YELLOW, 1);
      });
    } else if (f.k === 'typing') {
      fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
      fb.text(g.touch ? 'NOTE (RETURN SAVES, TAP OUTSIDE: BACK):' : 'NOTE (ENTER SAVES, ESC BACK):', bx + 8, by + 8, TEXT, 1);
      const cs = chars(f.s);
      const shown = cs.slice(Math.max(0, cs.length - 52)).join('');
      fb.text(shown, bx + 8, by + 28, YELLOW, 1);
      fb.rect(bx + 8 + Fb.textWidth(shown, 1) + 2, by + 28, 5, 7, YELLOW);
    }
  }

  // ==== web/src/lib.rs: the page's way in ======================================================
  function create(seed, size) {
    setSize(size ? size.w : 640, size ? size.h : 360);
    const g = new Game(seed >>> 0);
    let out = null, outN = 0;
    return {
      game: g,
      FB_W,
      FB_H,
      move: (x, y) => g.push({ t: 'move', x, y }),
      button: (b, down, x, y) => g.push({ t: down ? 'down' : 'up', b: clamp(b, 0, 2), x, y }),
      wheel: (d) => g.push({ t: 'wheel', d }),
      key: (code, shift) => g.push({ t: 'key', code, shift: !!shift }),
      char: (code) => {
        if (code > 0x10ffff || (code >= 0xd800 && code <= 0xdfff)) return;
        g.push({ t: 'char', c: String.fromCodePoint(code) });
      },
      frame: () => g.frame(),
      // The frame as RGBA bytes at exact integer scale n: (640 n) x (360 n).
      present: (n) => {
        n = Math.max(n, 1);
        if (!out || outN !== n || out.length !== FB_W * n * FB_H * n * 4) {
          out = new Uint8ClampedArray(FB_W * n * FB_H * n * 4);
          outN = n;
        }
        g.fb.present(new Uint32Array(out.buffer), n, g.scanlines, palette());
        return out;
      },
      cursor: (n) => {
        n = Math.max(n, 1);
        const s = sprite('pointer'), pal = palette();
        const w = s.w * n, h = s.h * n;
        const px = new Uint8ClampedArray(w * h * 4);
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            const c = s.px[Math.floor(y / n) * s.w + Math.floor(x / n)];
            if (c !== 0) {
              const v = pal[c], o = (y * w + x) * 4;
              px[o] = (v >> 16) & 255;
              px[o + 1] = (v >> 8) & 255;
              px[o + 2] = v & 255;
              px[o + 3] = 255;
            }
          }
        }
        return { px, w, h };
      },
      pause: () => { g.paused = true; },
      typing: () => g.typing(),
      takeSfx: () => {
        const s = g.sfx;
        g.sfx = 0;
        return s;
      },
      takeOutbox: () => g.outbox.splice(0, g.outbox.length),
      // Touch play.
      setTouch: (on) => { g.touch = !!on; },
      resize: (fw, fh) => g.resize(fw, fh),
      size: () => [FB_W, FB_H],
      setNote: (text) => g.setNote(text),
      buttonAt: (x, y) => g.buttonAt(x, y),
      noteFailed: () => {
        if (g.feedback.k === 'sent') g.feedback.failed = true;
      },
    };
  }

  return { create, useArt, SFX };
})();

if (typeof module !== 'undefined') module.exports = Worldspan;
