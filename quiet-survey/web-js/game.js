// Quiet Survey: the game around the simulation. It draws the 400x300 indexed frame, takes the
// player's input, runs the guided first minute, the shift cards and the feedback bar, and keeps
// the play log. The page (shell.js) does the screen, the clock, sounds and saving.
const QuietSurvey = (() => {
  'use strict';
  const S = (typeof QSim !== 'undefined') ? QSim : require('./sim.js');
  const FB_W = 400, FB_H = 300;
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const px = S.px;

  // ---- the palette (6-bit DAC precision) -------------------------------------------------------
  const PAL = new Uint32Array(256);
  const COLORS = {
    1: 0x080810, 2: 0x04060c, 3: 0xffffff, 4: 0xe0e8f0, 5: 0x7c88a0, 6: 0x0c1018, 7: 0x1c2434, 8: 0x34405c, 9: 0x5c6c8c,
    10: 0x1c2234, 11: 0x3c4864, 12: 0x8494b8,
    16: 0x5c2c08, 17: 0xa85c10, 18: 0xf0a030, 19: 0xffd870, 20: 0xfff4c8,
    24: 0x2c1410, 25: 0x5c2c1c, 26: 0x9c5434, 27: 0xd08c5c,
    28: 0x101c2c, 29: 0x24405c, 30: 0x4c7ca0, 31: 0x94c4e0,
    32: 0x141c10, 33: 0x2c4024, 34: 0x50703c, 35: 0x90b068,
    40: 0x0c3040, 41: 0x1c6c88, 42: 0x40b0d0, 43: 0xa0f0ff,
    44: 0x3c0c0c, 45: 0x801c18, 46: 0xd04030, 47: 0xff9070,
    48: 0x402808, 49: 0xa06810, 50: 0xf0b030, 51: 0xffe090,
    52: 0x0c2c14, 53: 0x1c6830, 54: 0x40b058, 55: 0xa0f0a0,
    56: 0x202830, 57: 0x485868, 58: 0x8090a8, 59: 0xc8d4e4,
    60: 0x101826,
  };
  for (const [i, c] of Object.entries(COLORS)) PAL[i] = c & 0xfcfcfc;
  const INK = 1, SPACE = 2, WHITE = 3, TEXT = 4, DIM = 5, UI0 = 6, UI1 = 7, UI2 = 8, UI3 = 9;
  const STARS = [10, 11, 12];
  const SUN = [16, 17, 18, 19, 20];
  const PLANET_RAMPS = [[24, 25, 26, 27], [28, 29, 30, 31], [32, 33, 34, 35]];
  const YOU = [40, 41, 42, 43], HUNT = [44, 45, 46, 47], AMBER = [48, 49, 50, 51], GREEN = [52, 53, 54, 55], GRAY = [56, 57, 58, 59];
  const ORBIT = 60;

  // ---- sprites, as text grids --------------------------------------------------------------------
  // k ink; a b c d a ramp, dark to light (which ramp is chosen when drawn); w white.
  function grid(rows) {
    const h = rows.length, w = rows[0].length;
    const px_ = new Uint8Array(w * h);
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const ch = rows[y][x];
        px_[y * w + x] = ch === 'k' ? 1 : ch === 'a' ? 2 : ch === 'b' ? 3 : ch === 'c' ? 4 : ch === 'd' ? 5 : ch === 'w' ? 6 : 0;
      }
    }
    return { w, h, px: px_ };
  }
  const rot = (s) => { // a quarter turn clockwise, whole pixels
    const o = new Uint8Array(s.w * s.h);
    for (let y = 0; y < s.h; y++) for (let x = 0; x < s.w; x++) o[x * s.h + (s.h - 1 - y)] = s.px[y * s.w + x];
    return { w: s.h, h: s.w, px: o };
  };
  const flipX = (s) => {
    const o = new Uint8Array(s.w * s.h);
    for (let y = 0; y < s.h; y++) for (let x = 0; x < s.w; x++) o[y * s.w + (s.w - 1 - x)] = s.px[y * s.w + x];
    return { w: s.w, h: s.h, px: o };
  };
  const flipY = (s) => {
    const o = new Uint8Array(s.w * s.h);
    for (let y = 0; y < s.h; y++) for (let x = 0; x < s.w; x++) o[(s.h - 1 - y) * s.w + x] = s.px[y * s.w + x];
    return { w: s.w, h: s.h, px: o };
  };
  // Eight headings from two drawings: east and north-east. 0 = east, clockwise.
  function eight(e, ne) {
    const se = flipY(ne), s = rot(e), sw = flipX(se), w = flipX(e), nw = flipX(ne), n = flipY(s);
    return [e, se, s, sw, w, nw, n, ne];
  }
  const SHIP = eight(grid([
    '.........',
    '.kk......',
    '.kakk....',
    '.kabbck..',
    '.kaabcddk',
    '.kabbck..',
    '.kakk....',
    '.kk......',
    '.........',
  ]), grid([
    '.........',
    '.....kkk.',
    '....kcdk.',
    '...kbcdk.',
    '.kkbbck..',
    '.kaabk...',
    '..kak....',
    '..kk.....',
    '.........',
  ]));
  const HUNTER = eight(grid([
    '.........',
    'kk.......',
    'kakk.....',
    '.kabbkk..',
    '.kabcdddk',
    '.kabbkk..',
    'kakk.....',
    'kk.......',
    '.........',
  ]), grid([
    '....kkkkk',
    '....kcddk',
    '.kk.kbcdk',
    'kakkbbck.',
    '.kabbck..',
    '..kabk...',
    '..kak....',
    '..kk.....',
    '.........',
  ]));
  const OUTPOST = grid([
    '...k...',
    '..kdk..',
    '.kcdck.',
    'kbcccbk',
    '.kbbbk.',
    '..kbk..',
    '...k...',
  ]);
  const WRECK = grid([
    '.kk....',
    'kbck.k.',
    '.kccdk.',
    '..kcck.',
    '.kdcbk.',
    '.kk.kk.',
    '.......',
  ]);
  const ROCK = grid(['.kkk.', 'kbcck', 'kabck', 'kaabk', '.kkk.']);
  const PROBE = grid(['k...k', '.kdk.', '.kck.', '.kbk.', 'k...k']);
  const HULK = grid(['kk.kk', 'kcbdk', '.kbk.', 'kabck', 'kk.kk']);
  const CREW = grid(['.kkk.', 'kdddk', 'kcwck', 'kbbbk', '.kkk.']);
  const POINTER = grid([
    'k.......',
    'kk......',
    'kwk.....',
    'kwwk....',
    'kwwwk...',
    'kwwwwk..',
    'kwwwwwk.',
    'kwwwkkkk',
    'kwkwk...',
    'kk.kwk..',
    '....kk..',
  ]);
  function blit(fb, s, x, y, ramp, ghost) {
    const map = [0, INK, ramp[0], ramp[1], ramp[2], ramp[3], WHITE];
    for (let sy = 0; sy < s.h; sy++) {
      for (let sx = 0; sx < s.w; sx++) {
        const c = s.px[sy * s.w + sx];
        if (c && (!ghost || ((x + sx + y + sy) & 1) === 0)) fb.pset(x + sx, y + sy, map[c]);
      }
    }
  }

  // ---- the 5x7 font ------------------------------------------------------------------------------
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
    '?': [0x0e, 0x11, 0x01, 0x06, 0x04, 0x00, 0x04], '(': [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
    ')': [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08], '>': [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
    '<': [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02], '=': [0x00, 0x00, 0x1f, 0x00, 0x1f, 0x00, 0x00],
    '%': [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03], '"': [0x0a, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00],
    ';': [0x00, 0x0c, 0x0c, 0x00, 0x0c, 0x04, 0x08], '*': [0x00, 0x04, 0x15, 0x0e, 0x15, 0x04, 0x00],
    '_': [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1f],
  };
  const glyph = (c) => GLYPHS[c.toUpperCase()] || [0, 0, 0, 0, 0, 0, 0];
  const textWidth = (s) => Math.max(0, Array.from(s).length * 6 - 1);

  // ---- the framebuffer ---------------------------------------------------------------------------
  class Fb {
    constructor() { this.px = new Uint8Array(FB_W * FB_H); }
    pset(x, y, c) { if (x >= 0 && y >= 0 && x < FB_W && y < FB_H) this.px[y * FB_W + x] = c; }
    get(x, y) { return x >= 0 && y >= 0 && x < FB_W && y < FB_H ? this.px[y * FB_W + x] : 0; }
    rect(x, y, w, h, c) {
      const x0 = Math.max(x, 0), x1 = Math.min(x + w, FB_W);
      if (x1 <= x0) return;
      for (let yy = Math.max(y, 0); yy < Math.min(y + h, FB_H); yy++) this.px.fill(c, yy * FB_W + x0, yy * FB_W + x1);
    }
    frame(x, y, w, h, c) { this.rect(x, y, w, 1, c); this.rect(x, y + h - 1, w, 1, c); this.rect(x, y, 1, h, c); this.rect(x + w - 1, y, 1, h, c); }
    bevel(x, y, w, h, fill, hi, lo) {
      this.rect(x, y, w, h, INK);
      this.rect(x + 1, y + 1, w - 2, h - 2, fill);
      this.rect(x + 1, y + 1, w - 2, 1, hi);
      this.rect(x + 1, y + 1, 1, h - 2, hi);
      this.rect(x + 1, y + h - 2, w - 2, 1, lo);
      this.rect(x + w - 2, y + 1, 1, h - 2, lo);
    }
    // A 50% checkerboard of one colour: a dim panel without blending.
    dither(x, y, w, h, c) {
      for (let yy = Math.max(y, 0); yy < Math.min(y + h, FB_H); yy++) {
        for (let xx = Math.max(x, 0); xx < Math.min(x + w, FB_W); xx++) if (((xx + yy) & 1) === 0) this.px[yy * FB_W + xx] = c;
      }
    }
    line(x0, y0, x1, y1, c, gap = 1, phase = 0) {
      const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
      const sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
      let x = x0, y = y0, err = dx + dy, k = phase;
      for (;;) {
        if (k % gap === 0) this.pset(x, y, c);
        k++;
        if (x === x1 && y === y1) break;
        const e2 = 2 * err;
        if (e2 >= dy) { err += dy; x += sx; }
        if (e2 <= dx) { err += dx; y += sy; }
      }
    }
    text(s, x, y, c) {
      let cx = x;
      for (const ch of Array.from(s)) {
        const g = glyph(ch);
        for (let row = 0; row < 7; row++) for (let bit = 0; bit < 5; bit++) if (g[row] & (0x10 >> bit)) this.pset(cx + bit, y + row, c);
        cx += 6;
      }
    }
    textShadow(s, x, y, c) { this.text(s, x + 1, y + 1, INK); this.text(s, x, y, c); }
    textCenter(s, cx, y, c) { this.textShadow(s, cx - (textWidth(s) >> 1), y, c); }
    // Expand to (400 n) x (300 n) RGBA words, every pixel an n x n block; with scanlines
    // (n >= 2) the bottom row of each block is about 22% darker.
    present(out32, n, scanlines) {
      const w = FB_W * n;
      const lut = new Uint32Array(256), dim = new Uint32Array(256);
      const d = (v) => ((v * 200) >> 8) & 0xfc;
      for (let i = 0; i < 256; i++) {
        const c = PAL[i], r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
        lut[i] = ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
        dim[i] = ((255 << 24) | (d(b) << 16) | (d(g) << 8) | d(r)) >>> 0;
      }
      const lines = scanlines && n >= 2;
      for (let y = 0; y < FB_H; y++) {
        const row0 = y * n * w, src = y * FB_W;
        for (let x = 0; x < FB_W; x++) { const c = lut[this.px[src + x]], o = row0 + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; }
        const full = lines ? n - 1 : n;
        for (let sub = 1; sub < full; sub++) out32.copyWithin(row0 + sub * w, row0, row0 + w);
        if (lines) {
          const last = row0 + (n - 1) * w;
          for (let x = 0; x < FB_W; x++) { const c = dim[this.px[src + x]], o = last + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; }
        }
      }
    }
  }

  // Integer circle points (midpoint), in order around, for rings that a planet can cut.
  const circleCache = new Map();
  function circlePts(r) {
    if (circleCache.has(r)) return circleCache.get(r);
    const oct = [];
    let x = r, y = 0, err = 1 - r;
    while (x >= y) { oct.push([x, y]); y++; if (err < 0) err += 2 * y + 1; else { x--; err += 2 * (y - x) + 1; } }
    const pts = [];
    const add = (a, b) => pts.push([a, b]);
    for (const [a, b] of oct) add(a, b);
    for (let i = oct.length - 1; i >= 0; i--) add(oct[i][1], oct[i][0]);
    const q = pts.slice();
    for (const [a, b] of q) pts.push([-b, a]);
    for (const [a, b] of q) pts.push([-a, -b]);
    for (const [a, b] of q) pts.push([b, -a]);
    if (circleCache.size > 400) circleCache.clear();
    circleCache.set(r, pts);
    return pts;
  }

  // ---- the backdrop: stars, painted once ---------------------------------------------------------
  function hash(x, y, s) {
    let h = (x * 374761393 + y * 668265263 + s * 2147483647) >>> 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
    return (h ^ (h >>> 16)) >>> 0;
  }
  function backdrop(seed) {
    const b = new Uint8Array(FB_W * FB_H).fill(SPACE);
    for (let y = 0; y < FB_H; y++) {
      for (let x = 0; x < FB_W; x++) {
        const h = hash(x, y, seed) % 1000;
        if (h < 6) b[y * FB_W + x] = STARS[0];
        else if (h < 8) b[y * FB_W + x] = STARS[1];
        else if (h < 9 && (x + y) % 3 === 0) b[y * FB_W + x] = STARS[2];
      }
    }
    return b;
  }

  const SFX = { CLICK: 1, BURN: 2, PING: 4, HEARD: 8, FOUND: 16, CHART: 32, CREW: 64, DONE: 128, CAUGHT: 256, THEIR_PING: 512, FAIL: 1024 };
  const LEVEL_NAMES = ['', 'CREEP', 'CRUISE', 'FLANK'];

  // ---- the game -----------------------------------------------------------------------------------
  class Game {
    constructor(seed) {
      this.seed = seed >>> 0;
      this.fb = new Fb();
      this.back = backdrop(7);
      this.queue = [];
      this.mouse = [-1, -1];
      this.scanlines = true;
      this.touch = false;
      this.sfx = 0;
      this.outbox = [];     // feedback entries for the page to save
      this.log = [];        // play log events for the page to save
      this.feedback = null; // the bar: null, or { mode: 'menu' | 'note' | 'sent', text }
      this.frameNo = 0;
      this.shift = 0;
      this.results = [];
      this.level = 1;
      this.teach = 0;       // the guided first minute's step
      this.marks = [];      // short-lived marks on the map: {x, y, kind, t}
      this.start(0, true);
    }

    start(shift, card) {
      this.shift = shift;
      this.W = S.create(shift, (this.seed + shift * 31 + this.results.length * 7) >>> 0);
      S.takeEvents(this.W);
      this.level = shift === 0 ? 2 : this.level;
      this.paused = false;
      this.card = card ? { kind: 'shift' } : null;
      this.marks = [];
      this.failedJobs = [];
      this.dest = null;
      this.flash = 0;
      if (shift === 0 && this.teach < 6) this.teach = 1;
      this.logEvent({ what: 'shift', shift: this.W.def.id });
    }

    logEvent(e) { this.log.push({ t: Math.round(this.W ? this.W.t / 1.5 : 0) / 10, ...e }); }

    push(ev) { this.queue.push(ev); }
    typing() { return !!(this.feedback && this.feedback.mode === 'note'); }

    // The guided first minute holds the world still until its step is done.
    holding() {
      return this.shift === 0 && this.teach >= 1 && this.teach <= 2 && !this.card;
    }

    // ---- buttons along the bottom -----------------------------------------------------------------
    buttons() {
      const list = [];
      let x = 4;
      const y = 284, h = 13;
      const add = (id, label, key) => {
        const w = textWidth(label) + 8;
        list.push({ id, label, key, x, y, w, h });
        x += w + 3;
      };
      add('l1', '1 CREEP', '1');
      add('l2', '2 CRUISE', '2');
      add('l3', '3 FLANK', '3');
      x += 4;
      add('ping', 'S PING', 's');
      add('cut', 'X CUT', 'x');
      x += 4;
      add('pause', this.paused ? 'SPC GO' : 'SPC PAUSE', ' ');
      add('note', 'F NOTE', 'f');
      return list;
    }
    buttonAt(x, y) {
      for (const b of this.buttons()) if (x >= b.x - 1 && x < b.x + b.w + 1 && y >= b.y - 2 && y < b.y + b.h + 2) return b;
      return null;
    }

    // ---- input ----------------------------------------------------------------------------------
    handle(ev) {
      if (ev.t === 'move') { this.mouse = [ev.x, ev.y]; return; }
      if (this.feedback) return this.handleBar(ev);
      if (ev.t === 'key' && ev.code === 9) { this.scanlines = !this.scanlines; return; } // F2
      if (this.card) return this.handleCard(ev);
      if (ev.t === 'down' && ev.b === 0) {
        const b = this.buttonAt(ev.x, ev.y);
        if (b) return this.press(b.id);
        if (ev.y >= S.TOP - 4 && ev.y <= S.BOTTOM + 4) return this.plotTo(ev.x, ev.y);
      }
      if (ev.t === 'down' && ev.b === 2) return this.press('cut');
      if (ev.t === 'char') {
        const c = ev.c.toLowerCase();
        const map = { 1: 'l1', 2: 'l2', 3: 'l3', s: 'ping', x: 'cut', ' ': 'pause', f: 'note', p: 'pause' };
        if (map[c]) this.press(map[c]);
      }
    }
    press(id) {
      this.sfx |= SFX.CLICK;
      const W = this.W;
      if (id === 'l1' || id === 'l2' || id === 'l3') {
        this.level = +id[1];
        if (W.you.dest) S.setLevel(W, this.level);
        this.logEvent({ what: 'speed', level: this.level, moving: !!W.you.dest });
      } else if (id === 'ping') {
        if (this.holding() && this.teach === 1) return;
        if (S.ping(W)) {
          this.sfx |= SFX.PING;
          this.logEvent({ what: 'ping', job: W.job ? W.job.kind : '-' });
          if (this.teach === 2) this.teach = 3;
        }
      } else if (id === 'cut') {
        if (W.you.dest) { S.drift(W); this.dest = null; this.logEvent({ what: 'cut' }); }
      } else if (id === 'pause') {
        this.paused = !this.paused;
      } else if (id === 'note') {
        this.feedback = { mode: 'menu', text: '' };
      }
    }
    plotTo(x, y) {
      const W = this.W;
      if (W.over) return;
      if (this.teach === 2) return; // the lesson here is the ping
      x = clamp(x, 6, FB_W - 6);
      y = clamp(y, S.TOP, S.BOTTOM);
      S.plot(W, x, y, this.level);
      this.dest = [x, y];
      this.sfx |= SFX.CLICK;
      this.logEvent({ what: 'plot', x, y, level: this.level, job: W.job ? W.job.kind : '-' });
      if (this.teach === 1) this.teach = 1.5;
    }
    handleCard(ev) {
      const go = (ev.t === 'down' && ev.b === 0) || (ev.t === 'key' && ev.code === 2) || (ev.t === 'char' && ev.c === ' ');
      const retry = ev.t === 'char' && ev.c.toLowerCase() === 'r';
      if (ev.t === 'char' && ev.c.toLowerCase() === 'f') { this.feedback = { mode: 'menu', text: '' }; return; }
      const c = this.card;
      if (c.kind === 'end') {
        if (ev.t === 'char') {
          const k = ev.c.toLowerCase();
          if (k === 'k' || k === 'c' || k === 'd') this.sendFeedback({ k: 'keep', c: 'change', d: 'drop' }[k], '');
          if (k === 'n') this.feedback = { mode: 'note', text: '' };
        }
        if (ev.t === 'down' && ev.b === 0) {
          for (const b of this.endButtons()) {
            if (ev.x >= b.x && ev.x < b.x + b.w && ev.y >= b.y && ev.y < b.y + b.h) {
              if (b.id === 'note') this.feedback = { mode: 'note', text: '' };
              else if (b.id === 'again') { this.results = []; this.start(0, true); }
              else this.sendFeedback(b.id, '');
            }
          }
        }
        return;
      }
      if (c.kind === 'shift') {
        if (go) { this.card = null; this.sfx |= SFX.CLICK; }
        return;
      }
      if (c.kind === 'result') {
        if (ev.t === 'down' && ev.b === 0) {
          for (const b of this.resultButtons()) {
            if (ev.x >= b.x && ev.x < b.x + b.w && ev.y >= b.y && ev.y < b.y + b.h) return this.resultChoice(b.id);
          }
          return;
        }
        if (retry) return this.resultChoice('retry');
        if ((ev.t === 'key' && ev.code === 2)) return this.resultChoice('next');
      }
    }
    resultChoice(id) {
      this.sfx |= SFX.CLICK;
      if (id === 'retry') return this.start(this.shift, true);
      const next = this.shift + 1;
      if (next >= S.SHIFTS.length) { this.card = { kind: 'end' }; this.logEvent({ what: 'end' }); return; }
      this.start(next, true);
    }
    resultButtons() {
      const ok = this.W.over === 'win';
      const last = this.shift + 1 >= S.SHIFTS.length;
      const list = [];
      const y = 176;
      if (!ok) list.push({ id: 'retry', label: 'R TRY AGAIN', x: 84, y, w: 96, h: 15 });
      list.push({ id: 'next', label: last ? 'ENTER: END' : 'ENTER: NEXT SHIFT', x: ok ? 136 : 188, y, w: 128, h: 15 });
      return list;
    }
    endButtons() {
      const y = 196;
      return [
        { id: 'keep', label: 'K KEEP', x: 66, y, w: 52, h: 15 },
        { id: 'change', label: 'C CHANGE', x: 124, y, w: 64, h: 15 },
        { id: 'drop', label: 'D DROP', x: 194, y, w: 52, h: 15 },
        { id: 'note', label: 'N NOTE', x: 252, y, w: 52, h: 15 },
        { id: 'again', label: 'PLAY AGAIN', x: 140, y: 222, w: 120, h: 15 },
      ];
    }

    // ---- the feedback bar ---------------------------------------------------------------------------
    handleBar(ev) {
      const f = this.feedback;
      if (ev.t === 'key' && ev.code === 3) { this.feedback = null; return; }
      if (f.mode === 'sent') { if (ev.t === 'key' || ev.t === 'char' || ev.t === 'down') this.feedback = null; return; }
      if (f.mode === 'menu') {
        if (ev.t === 'char') {
          const k = ev.c.toLowerCase();
          if (k === 'k') this.sendFeedback('keep', '');
          else if (k === 'c') this.sendFeedback('change', '');
          else if (k === 'd') this.sendFeedback('drop', '');
          else if (k === 'n') f.mode = 'note';
        }
        if (ev.t === 'down' && ev.b === 0) {
          for (const b of this.barButtons()) {
            if (ev.x >= b.x && ev.x < b.x + b.w && ev.y >= b.y && ev.y < b.y + b.h) {
              if (b.id === 'note') f.mode = 'note';
              else if (b.id === 'back') this.feedback = null;
              else this.sendFeedback(b.id, '');
            }
          }
        }
        return;
      }
      // typing a note
      if (ev.t === 'char') { if (f.text.length < 200) f.text += ev.c; }
      else if (ev.t === 'key' && ev.code === 4) f.text = f.text.slice(0, -1);
      else if (ev.t === 'key' && ev.code === 2) { if (f.text.trim()) this.sendFeedback('note', f.text.trim()); else this.feedback = null; }
    }
    barButtons() {
      const y = 22;
      return [
        { id: 'keep', label: 'K KEEP', x: 102, y, w: 44, h: 13 },
        { id: 'change', label: 'C CHANGE', x: 150, y, w: 56, h: 13 },
        { id: 'drop', label: 'D DROP', x: 210, y, w: 44, h: 13 },
        { id: 'note', label: 'N NOTE', x: 258, y, w: 44, h: 13 },
        { id: 'back', label: 'ESC', x: 306, y, w: 26, h: 13 },
      ];
    }
    setNote(text) { if (this.feedback) { this.feedback.mode = 'note'; this.feedback.text = String(text).slice(0, 200); } }
    sendFeedback(kind, text) {
      const W = this.W;
      this.outbox.push({ kind, text, shift: W.def.id, state: this.stateLine() });
      this.feedback = { mode: 'sent', text: kind === 'note' ? 'NOTE SAVED' : kind.toUpperCase() + ' SAVED', failed: false };
      this.sfx |= SFX.CLICK;
    }
    stateLine() {
      const W = this.W;
      return `${W.def.id} t${Math.round(W.t / 15)} job${W.jobIndex}${W.job ? ':' + W.job.kind : ''} done${W.done} failed${W.failed} charted${W.charted}${W.over ? ' ' + W.over : ''}`;
    }

    // ---- one 15 FPS frame ---------------------------------------------------------------------------
    frame() {
      this.frameNo++;
      for (const ev of this.queue.splice(0, this.queue.length)) this.handle(ev);
      const W = this.W;
      const run = !this.paused && !this.card && !this.feedback && !W.over;
      if (run) {
        W.hold = this.holding();
        S.step(W);
        this.react(S.takeEvents(W));
      }
      if (this.flash > 0) this.flash--;
      this.marks = this.marks.filter((m) => this.frameNo - m.t < m.life);
      this.draw();
    }

    react(events) {
      const W = this.W;
      for (const e of events) {
        switch (e.k) {
          case 'burn': if (this.frameNo % 4 === 0) this.sfx |= SFX.BURN; break;
          case 'search':
            this.marks.push({ x: e.x, y: e.y, kind: 'heard', t: this.frameNo, life: 120 });
            this.sfx |= SFX.HEARD;
            this.logEvent({ what: 'heard', by: e.h });
            break;
          case 'chase': this.sfx |= SFX.FOUND; this.logEvent({ what: 'found', by: e.h }); break;
          case 'found': this.marks.push({ x: px(W.you.x), y: px(W.you.y), kind: 'found', t: this.frameNo, life: 30 }); break;
          case 'hunter-ping': this.sfx |= SFX.THEIR_PING; break;
          case 'charted': this.sfx |= SFX.CHART; this.marks.push({ x: W.blips[e.i].x, y: W.blips[e.i].y, kind: 'charted', star: true, t: this.frameNo, life: 24 }); break;
          case 'wreck': this.sfx |= SFX.CHART; this.marks.push({ x: e.x, y: e.y, kind: 'charted', t: this.frameNo, life: 30 }); if (this.teach >= 1 && this.teach < 4) this.teach = 4; break;
          case 'crew': this.sfx |= SFX.CREW; this.logEvent({ what: 'crew' }); if (this.teach === 4) this.teach = 5; break;
          case 'done': this.sfx |= SFX.DONE; this.flash = 20; this.logEvent({ what: 'job-done', job: e.job.kind, left: Math.round(e.job.left / 15) }); if (this.teach === 5) this.teach = 6; break;
          case 'failed': this.sfx |= SFX.FAIL; this.failedJobs.push(e.job.index); this.logEvent({ what: 'job-failed', job: e.job.kind }); break;
          case 'dock': this.dest = null; break;
          case 'caught': this.sfx |= SFX.CAUGHT; break;
          default: break;
        }
      }
      if (W.you.arrived) {
        this.dest = null;
        if (this.teach === 1.5 && W.job && W.job.kind === 'rescue' && !W.job.found) this.teach = 2;
      }
      if (this.teach === 1.5 && !W.you.dest && W.job && !W.job.found
        && Math.hypot(W.job.beacon[0] - px(W.you.x), W.job.beacon[1] - px(W.you.y)) < W.job.spread) this.teach = 2;
      if (this.teach === 1.5 && !W.you.dest) this.teach = 1;
      if (W.over && !this.card) {
        const r = { shift: W.def.id, outcome: W.over, done: W.done, failed: W.failed, charted: W.charted, caught: W.caughtBy >= 0, t: Math.round(W.t / 15) };
        this.results.push(r);
        this.logEvent({ what: 'result', ...r });
        this.card = { kind: 'result', at: this.frameNo };
        if (this.teach < 6 && W.over === 'win') this.teach = 6;
      }
    }

    // ---- drawing --------------------------------------------------------------------------------------
    ring(cx, cy, r, color, every, phase, shadowFrom) {
      if (r <= 0) return;
      const pts = circlePts(r);
      const W = this.W;
      for (let i = 0; i < pts.length; i++) {
        if (every > 1 && (i + phase) % every !== 0) continue;
        const x = cx + pts[i][0], y = cy + pts[i][1];
        if (y < S.TOP - 4 || y > S.BOTTOM + 6) continue;
        if (shadowFrom && S.shadowedPx(W, cx, cy, x, y)) continue;
        this.fb.pset(x, y, color);
      }
    }
    disc(cx, cy, r, ramp, lx, ly) {
      // a lit sphere: shade by how much each point faces the light (lx, ly), integer math
      const fb = this.fb;
      const ll = Math.max(1, Math.round(Math.hypot(lx, ly)));
      for (let y = -r; y <= r; y++) {
        for (let x = -r; x <= r; x++) {
          const d2 = x * x + y * y;
          if (d2 > r * r) continue;
          const edge = d2 > (r - 1) * (r - 1);
          if (edge) { fb.pset(cx + x, cy + y, INK); continue; }
          // how much this point faces the light, -100..100, then a 2x2 Bayer dither between shades
          const dot = Math.round(((x * lx + y * ly) * 100) / (ll * r));
          const t4 = ((dot + 100) * 3 * 4) / 200 + (d2 * 2 > r * r ? -1 : 0);
          const bayer = [0, 2, 3, 1][((cx + x) & 1) + 2 * ((cy + y) & 1)];
          const k = clamp(Math.floor((t4 + bayer) / 4), 0, 3);
          fb.pset(cx + x, cy + y, ramp[k]);
        }
      }
    }

    draw() {
      const fb = this.fb, W = this.W;
      fb.px.set(this.back);
      // orbits
      for (const p of W.planets) this.ring(S.STAR.x, S.STAR.y, p.orbit, ORBIT, 3, 0, false);
      // the star and its corona
      const st = S.STAR;
      for (let r = st.r + 4; r > st.r; r--) this.ring(st.x, st.y, r, r > st.r + 2 ? SUN[1] : SUN[2], r > st.r + 2 ? 2 : 1, r, false);
      for (let y = -st.r; y <= st.r; y++) {
        for (let x = -st.r; x <= st.r; x++) {
          const d2 = x * x + y * y;
          if (d2 > st.r * st.r) continue;
          const k = d2 < 16 ? 4 : d2 < 49 ? 3 : d2 < 110 ? 2 : 1;
          fb.pset(st.x + x, st.y + y, SUN[k]);
        }
      }
      // planets, lit from the star
      W.planets.forEach((p, i) => this.disc(p.x, p.y, p.r, PLANET_RAMPS[i % 3], st.x - p.x, st.y - p.y));
      this.drawStation();
      this.drawJob();
      // blips
      for (const b of W.blips) {
        if (!b.charted) {
          fb.pset(b.x, b.y, TEXT); fb.pset(b.x - 1, b.y, UI3); fb.pset(b.x + 1, b.y, UI3); fb.pset(b.x, b.y - 1, UI3); fb.pset(b.x, b.y + 1, UI3);
        } else {
          const spr = [ROCK, PROBE, HULK][b.kind], ramp = [GRAY, YOU, GRAY][b.kind];
          blit(fb, spr, b.x - 2, b.y - 2, ramp);
        }
      }
      // waves
      for (const w of W.waves) {
        const mine = w.owner < 0;
        const far = w.r > S.PING_R;
        const col = mine ? (far ? YOU[1] : YOU[3]) : (far ? HUNT[1] : HUNT[3]);
        this.ring(w.x, w.y, w.r, col, far ? 3 : 1, 0, true);
        if (!far && w.r > 3) this.ring(w.x, w.y, w.r - 2, mine ? YOU[1] : HUNT[1], 2, 1, true);
      }
      this.drawHunters();
      this.drawMarks();
      this.drawYou();
      this.drawTeach();
      this.drawHud();
      if (this.card) this.drawCard();
      if (this.feedback) this.drawBar();
    }

    drawStation() {
      const fb = this.fb, { x, y } = S.STATION;
      const W = this.W;
      const home = W.job && W.job.kind === 'rescue' && W.job.crew;
      // the safe zone hunters keep out of
      this.ring(x, y, S.SAFE, home ? GREEN[1] : UI1, 4, 0, false);
      this.ring(x, y, 6, GRAY[1], 1, 0, false);
      this.ring(x, y, 5, GRAY[2], 1, 0, false);
      this.ring(x, y, 7, INK, 1, 0, false);
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        for (let k = 7; k <= 10; k++) fb.pset(x + dx * k, y + dy * k, k === 10 ? GRAY[3] : GRAY[1]);
      }
      fb.rect(x - 1, y - 1, 3, 3, home ? GREEN[3] : GRAY[3]);
      fb.pset(x, y, YOU[3]);
    }

    drawJob() {
      const fb = this.fb, W = this.W, j = W.job;
      // outposts: every delivery stop of the shift, the current one lit
      W.def.jobs.forEach((jj, i) => {
        if (jj.kind !== 'deliver') return;
        const cur = j && j.index === i;
        blit(fb, OUTPOST, jj.to[0] - 3, jj.to[1] - 3, cur ? GREEN : GRAY, !cur && i < W.jobIndex);
        if (cur) this.ring(jj.to[0], jj.to[1], 7 + ((this.frameNo >> 3) & 1), GREEN[2], 2, this.frameNo >> 2, false);
      });
      if (!j || j.kind !== 'rescue') return;
      if (!j.found) {
        const [bx, by] = j.beacon;
        this.ring(bx, by, j.spread, AMBER[1], 3, this.frameNo >> 2, false);
        // the beacon's call: a small cross at its middle (the wreck is somewhere in the circle)
        const on = ((this.frameNo >> 3) & 3) === 0;
        for (const [dx, dy] of [[-2, 0], [2, 0], [0, -2], [0, 2]]) fb.pset(bx + dx, by + dy, on ? AMBER[2] : AMBER[1]);
      } else if (!j.crew) {
        blit(fb, WRECK, j.wreck[0] - 3, j.wreck[1] - 3, AMBER);
        this.ring(j.wreck[0], j.wreck[1], 6, AMBER[2], 2, this.frameNo >> 2, false);
      }
    }

    drawHunters() {
      const fb = this.fb, W = this.W;
      W.known.forEach((k, i) => {
        const h = W.hunters[i];
        if (k.now) {
          const x = px(h.x), y = px(h.y);
          this.ring(x, y, px(h.ring), h.burning ? HUNT[2] : HUNT[1], h.burning ? 2 : 4, this.frameNo, true);
          blit(fb, HUNTER[h.heading], x - 4, y - 4, HUNT);
          if (h.mode === 'chase') {
            // after you: a line to you
            fb.line(x, y, px(W.you.x), px(W.you.y), HUNT[2], 3, this.frameNo);
            fb.text('!', x - 2, y - 13, HUNT[3]);
          } else if (h.mode === 'investigate' || h.mode === 'search') {
            fb.text('?', x - 2, y - 13, HUNT[2]);
          }
        } else if (k.ever || k.t === 0) {
          // where it was last heard, and how far it could have gone since
          const x = px(k.x), y = px(k.y);
          const age = (W.t - k.t) / 15;
          const r = Math.min(90, 4 + Math.floor(age * 5));
          this.ring(x, y, r, HUNT[1], 6, 0, false);
          blit(fb, HUNTER[px(k.x) < S.STAR.x ? 0 : 4], x - 4, y - 4, [HUNT[0], HUNT[1], HUNT[1], HUNT[2]]);
        }
      });
    }

    drawMarks() {
      const fb = this.fb;
      for (const m of this.marks) {
        const age = this.frameNo - m.t;
        if (m.kind === 'heard') {
          const c = age < 30 ? HUNT[3] : age < 70 ? HUNT[2] : HUNT[1];
          for (let k = -3; k <= 3; k++) { fb.pset(m.x + k, m.y + k, c); fb.pset(m.x + k, m.y - k, c); }
        } else if (m.kind === 'found') {
          this.ring(m.x, m.y, 4 + age, HUNT[3], 1, 0, false);
        } else if (m.kind === 'charted') {
          this.ring(m.x, m.y, 3 + (age >> 1), age < 10 ? YOU[3] : YOU[2], 2, 0, false);
          if (m.star) fb.textShadow('+*', m.x - 5, m.y - 12 - (age >> 2), YOU[3]);
        }
      }
    }

    drawYou() {
      const fb = this.fb, W = this.W, y_ = W.you;
      const x = px(y_.x), y = px(y_.y);
      const r = px(y_.ring);
      const cool = !y_.burning && r > S.HULL_R;
      this.ring(x, y, r, y_.burning ? YOU[3] : cool ? YOU[2] : YOU[1], y_.burning ? 1 : cool ? 2 : 3, 0, true);
      // the plotted course
      if (y_.dest) {
        const dx = px(y_.dest.x), dy = px(y_.dest.y);
        fb.line(x, y, dx, dy, YOU[1], 3, this.frameNo >> 1);
        fb.pset(dx, dy, YOU[3]);
        fb.pset(dx - 2, dy, YOU[2]); fb.pset(dx + 2, dy, YOU[2]); fb.pset(dx, dy - 2, YOU[2]); fb.pset(dx, dy + 2, YOU[2]);
      }
      // the engine
      if (y_.burning) {
        const v = S.speedOf(y_) || 1;
        // flame opposite the thrust: use the velocity change toward the goal; behind the hull
        const hx = [1, 1, 0, -1, -1, -1, 0, 1][y_.heading], hy = [0, 1, 1, 1, 0, -1, -1, -1][y_.heading];
        const flick = this.frameNo & 1;
        fb.pset(x - hx * 5, y - hy * 5, flick ? SUN[4] : SUN[3]);
        fb.pset(x - hx * 6, y - hy * 6, flick ? SUN[2] : SUN[3]);
        if (y_.level >= 2) fb.pset(x - hx * 7, y - hy * 7, SUN[1]);
        if (y_.level >= 3) fb.pset(x - hx * 8, y - hy * 8, flick ? SUN[1] : SUN[0]);
        void v;
      }
      blit(fb, SHIP[y_.heading], x - 4, y - 4, [YOU[1], YOU[2], YOU[3], WHITE]);
      if (W.job && W.job.crew) blit(fb, CREW, x + 5, y - 9, AMBER);
    }

    // The guided first minute: words for the goal and the controls only.
    drawTeach() {
      if (this.shift !== 0 || this.card) return;
      const fb = this.fb, W = this.W, j = W.job;
      const bob = (this.frameNo >> 3) & 1;
      const label = (s, x, y, c) => {
        const w = textWidth(s) + 6;
        const lx = clamp(x - (w >> 1), 2, FB_W - w - 2);
        fb.rect(lx, y - 2, w, 11, UI0);
        fb.frame(lx, y - 2, w, 11, c === AMBER[3] ? AMBER[1] : YOU[1]);
        fb.text(s, lx + 3, y, c);
      };
      if (this.teach === 1 && j && j.kind === 'rescue') {
        label(this.touch ? 'TAP HERE' : 'CLICK HERE', j.beacon[0], j.beacon[1] - j.spread - 14 - bob, AMBER[3]);
      } else if (this.teach === 2) {
        label(this.touch ? 'TAP PING' : 'S: PING', px(W.you.x), px(W.you.y) + 12 + bob, YOU[3]);
      } else if (this.teach === 4 && j && j.found && !j.crew) {
        label(this.touch ? 'TAP THE WRECK' : 'CLICK THE WRECK', j.wreck[0], j.wreck[1] - 18 - bob, AMBER[3]);
      } else if (this.teach === 5 && j && j.crew && !W.you.dest && !W.docked) {
        label(this.touch ? 'TAP THE STATION' : 'CLICK THE STATION', S.STATION.x + 30, S.STATION.y - 22 - bob, YOU[3]);
      }
    }

    goalText() {
      const W = this.W, j = W.job;
      if (!j) return W.over === 'win' ? 'SHIFT DONE' : '';
      if (j.kind === 'deliver') return 'DELIVER TO THE LIT OUTPOST';
      if (j.crew) return 'BRING THE CREW HOME';
      if (j.found) return 'PICK UP THE CREW';
      return 'FIND THE WRECK';
    }

    drawHud() {
      const fb = this.fb, W = this.W;
      fb.rect(0, 0, FB_W, 13, UI0);
      fb.rect(0, 13, FB_W, 1, UI1);
      const n = W.def.jobs.length;
      const ji = Math.min(W.jobIndex + 1, n);
      fb.textShadow(`${this.shift + 1}/${S.SHIFTS.length} ${W.def.name}`, 4, 3, DIM);
      // job pips: done green, failed red, current lit
      let x = 4 + textWidth(`${this.shift + 1}/${S.SHIFTS.length} ${W.def.name}`) + 8;
      for (let i = 0; i < n; i++) {
        const c = i < W.jobIndex ? (this.jobFailed(i) ? HUNT[2] : GREEN[2]) : i === W.jobIndex ? (this.flash & 2 ? WHITE : AMBER[2]) : UI2;
        fb.rect(x, 4, 5, 5, INK);
        fb.rect(x + 1, 5, 3, 3, c);
        x += 7;
      }
      x += 4;
      const goal = this.goalText();
      fb.textShadow(goal, x, 3, ji && W.job ? TEXT : GREEN[3]);
      // time left on the job, counting game time
      const j = W.job;
      let rx = FB_W - 4;
      const star = `*${W.charted}`;
      rx -= textWidth(star);
      fb.textShadow(star, rx, 3, YOU[2]);
      if (j && j.left > 0) {
        const s = Math.ceil(j.left / 15);
        const t = `${j.kind === 'rescue' ? 'AIR' : 'DUE'} ${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
        rx -= textWidth(t) + 10;
        fb.textShadow(t, rx, 3, s <= 10 ? HUNT[3] : s <= 20 ? AMBER[3] : TEXT);
      }
      // the bottom bar
      fb.rect(0, 280, FB_W, 20, UI0);
      fb.rect(0, 280, FB_W, 1, UI1);
      const hover = this.touch ? null : this.buttonAt(this.mouse[0], this.mouse[1]);
      for (const b of this.buttons()) {
        const on = (b.id === 'l1' && this.level === 1) || (b.id === 'l2' && this.level === 2) || (b.id === 'l3' && this.level === 3)
          || (b.id === 'pause' && this.paused);
        const hint = (this.teach === 2 && b.id === 'ping' && ((this.frameNo >> 4) & 1) === 0);
        const cool = b.id === 'ping' && W.you.pingCool > 0;
        const fill = on ? UI3 : hint ? AMBER[1] : hover && hover.id === b.id ? UI2 : UI1;
        fb.bevel(b.x, b.y, b.w, b.h, fill, on ? 12 : UI2, INK);
        fb.text(b.label, b.x + 4, b.y + 3, cool ? DIM : on ? WHITE : TEXT);
      }
      if (this.paused) fb.textCenter('PAUSED', FB_W >> 1, 270, AMBER[3]);
    }
    jobFailed(i) { return this.failedJobs.includes(i); }

    panel(x, y, w, h) {
      this.fb.dither(0, 14, FB_W, 266, INK);
      this.fb.bevel(x, y, w, h, UI0, UI2, UI1);
    }
    drawCard() {
      const fb = this.fb, W = this.W, c = this.card;
      const cx = FB_W >> 1;
      if (c.kind === 'shift') {
        this.panel(90, 92, 220, 92);
        fb.textCenter(this.shift === 0 ? 'QUIET SURVEY' : `SHIFT ${this.shift + 1}`, cx, 102, this.shift === 0 ? YOU[3] : DIM);
        fb.textCenter(W.def.name, cx, 118, TEXT);
        const jobs = W.def.jobs.map((j) => (j.kind === 'rescue' ? 'RESCUE' : 'DELIVERY')).join(' + ');
        fb.textCenter(jobs, cx, 136, AMBER[3]);
        fb.textCenter(this.touch ? 'TAP TO START' : 'CLICK OR ENTER TO START', cx, 162, DIM);
        return;
      }
      if (c.kind === 'result') {
        const ok = W.over === 'win';
        this.panel(64, 96, 272, 102);
        const head = ok ? 'SHIFT DONE' : W.caughtBy >= 0 ? 'CAUGHT' : W.over === 'timeout' ? 'SHIFT OVER' : 'A JOB FAILED';
        fb.textCenter(head, cx, 108, ok ? GREEN[3] : HUNT[3]);
        fb.textCenter(`JOBS ${W.done}/${W.def.jobs.length}   CHARTED ${W.charted}`, cx, 128, TEXT);
        if (W.caughtBy >= 0) { blit(fb, HUNTER[4], cx - 12, 144, HUNT); blit(fb, SHIP[0], cx + 4, 144, YOU); }
        else blit(fb, SHIP[0], cx - 4, 144, YOU);
        const hover = this.touch ? null : this.mouse;
        for (const b of this.resultButtons()) {
          const on = hover && hover[0] >= b.x && hover[0] < b.x + b.w && hover[1] >= b.y && hover[1] < b.y + b.h;
          fb.bevel(b.x, b.y, b.w, b.h, on ? UI2 : UI1, UI2, INK);
          fb.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + 4, TEXT);
        }
        return;
      }
      if (c.kind === 'end') {
        this.panel(50, 70, 300, 178);
        fb.textCenter('END OF THE DEMO', cx, 80, YOU[3]);
        let y = 98;
        for (const r of this.lastResults()) {
          const name = S.SHIFTS.find((s) => s.id === r.shift).name;
          const res = r.outcome === 'win' ? 'DONE' : r.caught ? 'CAUGHT' : 'FAILED';
          fb.text(name, 80, y, TEXT);
          fb.text(res, 220, y, r.outcome === 'win' ? GREEN[3] : HUNT[3]);
          fb.text(`*${r.charted}`, 290, y, YOU[2]);
          y += 11;
        }
        fb.textCenter('KEEP IT, CHANGE IT OR DROP IT?', cx, 180, DIM);
        const hover = this.touch ? null : this.mouse;
        for (const b of this.endButtons()) {
          const on = hover && hover[0] >= b.x && hover[0] < b.x + b.w && hover[1] >= b.y && hover[1] < b.y + b.h;
          fb.bevel(b.x, b.y, b.w, b.h, on ? UI2 : UI1, UI2, INK);
          fb.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + 4, TEXT);
        }
      }
    }
    lastResults() {
      const by = new Map();
      for (const r of this.results) by.set(r.shift, r);
      return Array.from(by.values());
    }
    drawBar() {
      const fb = this.fb, f = this.feedback;
      fb.bevel(40, 16, 320, 26, UI0, UI2, INK);
      if (f.mode === 'menu') {
        fb.text('FEEDBACK', 48, 25, DIM);
        for (const b of this.barButtons()) {
          fb.bevel(b.x, b.y, b.w, b.h, UI1, UI2, INK);
          fb.text(b.label, b.x + 4, b.y + 3, TEXT);
        }
      } else if (f.mode === 'note') {
        const shown = f.text.length > 44 ? f.text.slice(-44) : f.text;
        fb.text('NOTE:', 48, 25, DIM);
        fb.text(shown + ((this.frameNo >> 3) & 1 ? '_' : ' '), 84, 25, TEXT);
        fb.text(this.touch ? '' : 'ENTER', 320, 33, DIM);
      } else {
        fb.text(f.failed ? 'NOT SAVED (KEPT IN THIS BROWSER)' : f.text, 48, 25, f.failed ? HUNT[3] : GREEN[3]);
      }
    }
  }
  function create(seed) {
    const g = new Game(seed >>> 0);
    let out = null, outN = 0;
    return {
      game: g,
      FB_W, FB_H,
      move: (x, y) => g.push({ t: 'move', x, y }),
      button: (b, down, x, y) => g.push({ t: down ? 'down' : 'up', b, x, y }),
      key: (code) => g.push({ t: 'key', code }),
      char: (code) => { if (code <= 0x10ffff && !(code >= 0xd800 && code <= 0xdfff)) g.push({ t: 'char', c: String.fromCodePoint(code) }); },
      frame: () => g.frame(),
      present: (n) => {
        n = Math.max(1, n);
        if (!out || outN !== n) { out = new Uint8ClampedArray(FB_W * n * FB_H * n * 4); outN = n; }
        g.fb.present(new Uint32Array(out.buffer), n, g.scanlines);
        return out;
      },
      cursor: (n) => {
        const s = POINTER, w = s.w * n, h = s.h * n;
        const px_ = new Uint8ClampedArray(w * h * 4);
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            const c = s.px[Math.floor(y / n) * s.w + Math.floor(x / n)];
            if (!c) continue;
            const v = PAL[c === 1 ? INK : WHITE], o = (y * w + x) * 4;
            px_[o] = (v >> 16) & 255; px_[o + 1] = (v >> 8) & 255; px_[o + 2] = v & 255; px_[o + 3] = 255;
          }
        }
        return { px: px_, w, h };
      },
      pause: () => { if (!g.card && !g.feedback) g.paused = true; },
      typing: () => g.typing(),
      setNote: (t) => g.setNote(t),
      setTouch: (on) => { g.touch = !!on; },
      takeSfx: () => { const s = g.sfx; g.sfx = 0; return s; },
      takeOutbox: () => g.outbox.splice(0, g.outbox.length),
      takeLog: () => g.log.splice(0, g.log.length),
      noteFailed: () => { if (g.feedback && g.feedback.mode === 'sent') g.feedback.failed = true; },
      state: () => g.stateLine(),
    };
  }

  return { create, SFX, FB_W, FB_H };
})();

if (typeof module !== 'undefined') module.exports = QuietSurvey;
