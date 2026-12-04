// Selection: the game around the simulation. It draws the 400x300 indexed frame (the tank, the
// lamp, the creatures, the trait bars), takes the player's input, runs the guided first minute,
// the scenario cards and the feedback bar, and keeps the play log. The page (shell.js) does the
// screen, the clock, sounds and saving.
const Selection = (() => {
  'use strict';
  const S = (typeof SelSim !== 'undefined') ? SelSim : require('./sim.js');
  const FB_W = 400, FB_H = 300;
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const px = S.px;
  const TANK_TOP = 14, TANK_BOT = 257;
  const RAIL_Y = 16;

  // ---- the palette (6-bit DAC precision) -------------------------------------------------------
  const PAL = new Uint32Array(256);
  const COLORS = {
    1: 0x080810, 2: 0x04080a, 3: 0xffffff, 4: 0xe0e8f0, 5: 0x7c88a0, 6: 0x0c1018, 7: 0x1c2434, 8: 0x34405c, 9: 0x5c6c8c,
    10: 0x06100c, 11: 0x0c2016, 12: 0x163424, 13: 0x245034, 14: 0x2c3c44, 15: 0x58707c,
    16: 0x1c1008, 17: 0x3a2412, 18: 0x5c3a1c, 19: 0x80562c, 20: 0x2c4a1c, 21: 0x4c7428,
    24: 0x14381c, 25: 0x24642c, 26: 0x40a040, 27: 0x90e070, 28: 0x405048, 29: 0x8098a0,
    30: 0x0c2c48, 31: 0x14486c, 32: 0x2878a0, 33: 0x80c8e8,
    40: 0x0c3c30, 41: 0x1c7c5c, 42: 0x40c090, 43: 0xa0f0c8,
    44: 0x3c0c0c, 45: 0x801c18, 46: 0xd04030, 47: 0xff9070,
    48: 0x402808, 49: 0xa06810, 50: 0xf0b030, 51: 0xffe090,
    52: 0xe8f0ff, 53: 0xa0b8d8,
    56: 0x202830, 57: 0x485868, 58: 0x8090a8, 59: 0xc8d4e4,
  };
  for (const [i, c] of Object.entries(COLORS)) PAL[i] = c & 0xfcfcfc;
  const INK = 1, WHITE = 3, TEXT = 4, DIM = 5, UI0 = 6, UI1 = 7, UI2 = 8, UI3 = 9;
  const BACK = [10, 11, 12, 13], GLASS = [14, 15];
  const SOIL = [16, 17, 18, 19], MOSS = [20, 21];
  const PLANT = [24, 25, 26, 27], FROST = [28, 29];
  const WATER = [30, 31, 32, 33];
  const YOU = [40, 41, 42, 43], HUNT = [44, 45, 46, 47], AMBER = [48, 49, 50, 51], SNOW = 52, ICE = 53;
  const GRAY = [56, 57, 58, 59];
  const BAYER = [0, 2, 3, 1];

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
    '*': [0x00, 0x04, 0x15, 0x0e, 0x15, 0x04, 0x00], '_': [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1f],
    '←': [0x00, 0x04, 0x08, 0x1f, 0x08, 0x04, 0x00], '→': [0x00, 0x04, 0x02, 0x1f, 0x02, 0x04, 0x00],
    '↑': [0x04, 0x0e, 0x15, 0x04, 0x04, 0x04, 0x00], '↓': [0x00, 0x04, 0x04, 0x04, 0x15, 0x0e, 0x04],
  };
  const glyph = (c) => GLYPHS[c.toUpperCase()] || GLYPHS[c] || [0, 0, 0, 0, 0, 0, 0];
  const textWidth = (s) => Math.max(0, Array.from(s).length * 6 - 1);

  // ---- the framebuffer ---------------------------------------------------------------------------
  class Fb {
    constructor(w = FB_W, h = FB_H) { this.w = w; this.h = h; this.px = new Uint8Array(w * h); }
    pset(x, y, c) { if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.px[y * this.w + x] = c; }
    get(x, y) { return x >= 0 && y >= 0 && x < this.w && y < this.h ? this.px[y * this.w + x] : 0; }
    rect(x, y, w, h, c) {
      const W_ = this.w, x0 = Math.max(x, 0), x1 = Math.min(x + w, W_);
      if (x1 <= x0) return;
      for (let yy = Math.max(y, 0); yy < Math.min(y + h, this.h); yy++) this.px.fill(c, yy * W_ + x0, yy * W_ + x1);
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
    dither(x, y, w, h, c) {
      for (let yy = Math.max(y, 0); yy < Math.min(y + h, this.h); yy++) {
        for (let xx = Math.max(x, 0); xx < Math.min(x + w, this.w); xx++) if (((xx + yy) & 1) === 0) this.px[yy * this.w + xx] = c;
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
    // the font at twice the size: 2-pixel strokes, for icons on touch buttons
    text2(s, x, y, c) {
      let cx = x;
      for (const ch of Array.from(s)) {
        const g = glyph(ch);
        for (let row = 0; row < 7; row++) for (let bit = 0; bit < 5; bit++) if (g[row] & (0x10 >> bit)) this.rect(cx + bit * 2, y + row * 2, 2, 2, c);
        cx += 12;
      }
    }
    textCenter(s, cx, y, c) { this.textShadow(s, cx - (textWidth(s) >> 1), y, c); }
    present(out32, n, scanlines) {
      const FW = this.w, FH = this.h;
      const w = FW * n;
      const lut = new Uint32Array(256), dim = new Uint32Array(256);
      const d = (v) => ((v * 200) >> 8) & 0xfc;
      for (let i = 0; i < 256; i++) {
        const c = PAL[i], r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
        lut[i] = ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
        dim[i] = ((255 << 24) | (d(b) << 16) | (d(g) << 8) | d(r)) >>> 0;
      }
      const lines = scanlines && n >= 2;
      for (let y = 0; y < FH; y++) {
        const row0 = y * n * w, src = y * FW;
        for (let x = 0; x < FW; x++) { const c = lut[this.px[src + x]], o = row0 + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; }
        const full = lines ? n - 1 : n;
        for (let sub = 1; sub < full; sub++) out32.copyWithin(row0 + sub * w, row0, row0 + w);
        if (lines) {
          const last = row0 + (n - 1) * w;
          for (let x = 0; x < FW; x++) { const c = dim[this.px[src + x]], o = last + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; }
        }
      }
    }
  }

  // ---- small sprites, as text grids (k ink, a b c d a ramp dark to light, w white) -----------------
  function grid(rows) {
    const h = rows.length, w = rows[0].length;
    const p = new Uint8Array(w * h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const ch = rows[y][x];
      p[y * w + x] = ch === 'k' ? 1 : ch === 'a' ? 2 : ch === 'b' ? 3 : ch === 'c' ? 4 : ch === 'd' ? 5 : ch === 'w' ? 6 : 0;
    }
    return { w, h, px: p };
  }
  function blit(fb, s, x, y, ramp, flip) {
    const map = [0, INK, ramp[0], ramp[1], ramp[2], ramp[3], WHITE];
    for (let sy = 0; sy < s.h; sy++) for (let sx = 0; sx < s.w; sx++) {
      const c = s.px[sy * s.w + (flip ? s.w - 1 - sx : sx)];
      if (c) fb.pset(x + sx, y + sy, map[c]);
    }
  }
  const LAMP = grid([
    '....kkkkkkk....',
    '...kbbbbbbbk...',
    '..kbccccccdbk..',
    '.kbccccccccdbk.',
    'kkkkkkkkkkkkkkk',
    '.kdddddddddddk.',
  ]);
  const SKULL = grid(['.ccccc.', 'cdddddc', 'dkdkdkd', 'cdddddc', '.cdcdc.', '..c.c..', '.......']);
  const BONE = grid(['dd...dd', 'dcd.dcd', '.dcdcd.', '..dcd..', '.dcdcd.', 'dcd.dcd', 'dd...dd']);
  const FLAKE = grid(['d..d..d', '.c.d.c.', '..cdc..', 'ddddddd', '..cdc..', '.c.d.c.', 'd..d..d']);
  const BUBBLE = grid(['.ddd...', 'd..cd..', 'd...d..', '.ddd.c.', '....cdc', '..c..c.', '.cdc...']);
  const MINI_STALKER = grid(['..k.k.kkk.', '.kkkkkkcck', 'kccccckddk', 'kbbbbbkwkw', '.k.k..k.k.', '.k.k..k.k.']);
  const HERD_ICON = grid(['.....kk.', '.kkkkdck', 'kddddcwk', 'kccccck.', '.kbbbk..', '.b..b...', '.b..b...', '.b..b...']);
  const POINTER = grid([
    'k.......', 'kk......', 'kwk.....', 'kwwk....', 'kwwwk...', 'kwwwwk..', 'kwwwwwk.',
    'kwwwkkkk', 'kwkwk...', 'kk.kwk..', '....kk..',
  ]);

  // The back wall of the tank: rocks and fern fronds, a shade lighter than the wall (1), and a few
  // glints on the glass (2). Painted once; the lamp lights them like everything else.
  function hash(a, b) {
    let h = (a * 374761393 + b * 668265263) >>> 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
    return (h ^ (h >>> 16)) >>> 0;
  }
  function paintDecor(ground, seed) {
    const d = new Uint8Array(FB_W * FB_H);
    const set = (x, y, v) => { if (x >= 2 && x < FB_W - 2 && y > TANK_TOP + 12 && y < ground[x]) d[y * FB_W + x] = v; };
    for (let k = 0; k < 7; k++) {
      const cx = 20 + (hash(k, seed + 1) % 360), w = 18 + (hash(k, seed + 2) % 34), h = 12 + (hash(k, seed + 3) % 30);
      for (let x = cx - w; x <= cx + w; x++) {
        const t = 1 - ((x - cx) * (x - cx)) / (w * w);
        if (t <= 0 || x < 0 || x >= FB_W) continue;
        const top = ground[x] - Math.round(h * Math.sqrt(t)) - (hash(x, k) % 3);
        for (let y = top; y < ground[x]; y++) set(x, y, 1);
      }
    }
    for (let k = 0; k < 9; k++) {
      let x = 10 + (hash(k, seed + 7) % 380);
      const base = ground[Math.min(399, x)];
      const h = 30 + (hash(k, seed + 8) % 60);
      const lean = (hash(k, seed + 9) & 1) ? 1 : -1;
      for (let i = 0; i < h; i++) {
        const xx = x + Math.round((lean * i * i) / (h * 3));
        set(xx, base - i, 1);
        if (i > 6 && i % 4 === 0) {
          const leaf = 2 + ((h - i) >> 3);
          for (let j = 1; j <= leaf; j++) { set(xx - j, base - i + (j >> 1), 1); set(xx + j, base - i + (j >> 1), 1); }
        }
      }
    }
    return d;
  }

  const SFX = { CLICK: 1, BIRTH: 2, EATEN: 4, BLOCK: 8, SPOT: 16, REFUGE: 32, DROWN: 64, FROZEN: 128, WIN: 256, LOSE: 512, WAVE: 1024, WINTER: 2048, FLOOD: 4096 };
  const SPEEDS = [S.STEPS, S.STEPS * 3];

  // ---- the game -----------------------------------------------------------------------------------
  class Game {
    constructor(seed) {
      this.seed = seed >>> 0;
      this.fb = new Fb();
      this.queue = [];
      this.mouse = [-1, -1];
      this.drag = false;
      this.scanlines = true;
      this.touch = false;
      this.sfx = 0;
      this.outbox = [];
      this.log = [];
      this.feedback = null;
      this.frameNo = 0;
      this.results = [];
      this.teach = 0;
      this.fast = false;
      this.phone = null;   // { fw, fh, cut, fb }: the phone's frame (AGENTS.md rule 7), or null for 400x300
      this.cut = 0;        // rows of empty sky hidden at the top of the tank on a phone
      this.start(0, true);
    }
    get railY() { return RAIL_Y + this.cut; }

    // A phone gets a frame of its own shape: the HUD and tank on the left (the sky cropped to fit),
    // the trait panel under them, and a column of big buttons on the right.
    setFrame(f) {
      if (!f) { this.phone = null; this.cut = 0; return; }
      const cut = clamp(280 - f.fh, 0, 124);
      this.phone = { fw: f.fw, fh: f.fh, cut, fb: new Fb(f.fw, f.fh) };
      this.cut = cut;
    }
    frameSize() { return this.phone ? [this.phone.fw, this.phone.fh] : [FB_W, FB_H]; }
    // frame pixel -> world pixel (the 400x300 picture the game draws), or a column button
    toWorld(x, y) {
      const P = this.phone;
      if (!P) return { x, y };
      if (x >= FB_W) return { x: -1, y: -1, col: this.colButtonAt(x, y) };
      if (y < 14) return { x, y };
      const panelTop = 14 + 244 - P.cut;
      if (y >= panelTop) return { x, y: 258 + (y - panelTop) };
      return { x, y: y + P.cut };
    }
    colButtons() {
      const P = this.phone;
      const x0 = FB_W + 4, cw = P.fw - FB_W - 8, half = (cw - 4) >> 1;
      const tall = P.fh >= 200;
      const big = tall ? 36 : 30, small = 24;
      const W = this.W;
      const list = [];
      let y = 16;
      list.push({ id: 'left', icon: '\u2190', x: x0, y, w: half, h: big }, { id: 'right', icon: '\u2192', x: x0 + half + 4, y, w: half, h: big });
      y += big + 5;
      list.push({ id: 'beam', label: W.lamp.beam ? 'NARROW' : 'WIDE', x: x0, y, w: cw, h: small, on: !!W.lamp.beam });
      y += small + 5;
      if (tall) y += 10;
      this.waterLabelY = y - 10;
      list.push({ id: 'up', icon: '\u2191', x: x0, y, w: half, h: big }, { id: 'down', icon: '\u2193', x: x0 + half + 4, y, w: half, h: big });
      y += big + 5;
      list.push({ id: 'pause', label: this.paused ? 'GO' : 'PAUSE', x: x0, y, w: half, h: small, on: this.paused },
        { id: 'fast', label: 'FAST', x: x0 + half + 4, y, w: half, h: small, on: this.fast });
      y += small + 5;
      list.push({ id: 'note', label: 'NOTE', x: x0, y, w: half, h: small },
        { id: 'lines', label: 'LINES', x: x0 + half + 4, y, w: half, h: small, on: this.scanlines });
      return list;
    }
    colButtonAt(x, y) {
      // 4 px of slop around each touch button
      for (const b of this.colButtons()) if (x >= b.x - 4 && x < b.x + b.w + 4 && y >= b.y - 4 && y < b.y + b.h + 4) return b.id;
      return null;
    }
    compose() {
      const P = this.phone;
      if (!P) return this.fb;
      const f = P.fb, src = this.fb.px, dst = f.px, FW = P.fw;
      dst.fill(UI0);
      const copyRow = (sy, dy) => { if (dy >= 0 && dy < P.fh) dst.set(src.subarray(sy * FB_W, sy * FB_W + FB_W), dy * FW); };
      for (let y = 0; y < 14; y++) copyRow(y, y);
      for (let y = 14 + P.cut; y <= TANK_BOT; y++) copyRow(y, y - P.cut);
      const panelTop = 14 + 244 - P.cut;
      for (let y = 258; y < 280; y++) copyRow(y, panelTop + (y - 258));
      // the button column
      f.rect(FB_W, 0, 1, P.fh, UI1);
      const teachFlash = this.teach === 4 && ((this.frameNo >> 3) & 1) === 0;
      for (const b of this.colButtons()) {
        const fill = b.on ? UI3 : UI1;
        f.bevel(b.x, b.y, b.w, b.h, fill, b.on ? 12 : UI2, INK);
        if (teachFlash && ['beam', 'up', 'down'].includes(b.id)) f.frame(b.x - 1, b.y - 1, b.w + 2, b.h + 2, AMBER[3]);
        if (b.icon) f.text2(b.icon, b.x + ((b.w - 10) >> 1), b.y + ((b.h - 14) >> 1), b.on ? WHITE : TEXT);
        else f.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + ((b.h - 7) >> 1), b.on ? WHITE : TEXT);
      }
      if (P.fh >= 200) {
        const lab = 'WATER', x = FB_W + 4;
        f.text(lab, x, this.waterLabelY, DIM);
        for (let l = 0; l < S.WATER_LEVELS; l++) f.rect(x + textWidth(lab) + 4 + l * 4, this.waterLabelY + 2, 3, 4, l <= this.W.level ? WATER[3] : UI2);
      }
      f.text('LAMP', FB_W + 4, 5, DIM);
      return f;
    }

    start(sc, card) {
      this.scenario = sc;
      this.W = S.create(sc, (this.seed + sc * 31 + this.results.length * 7) >>> 0);
      S.takeEvents(this.W);
      this.paused = false;
      this.card = card ? { kind: 'scenario' } : null;
      this.marks = [];
      this.lastX = new Map();
      this.lost = new Map();
      this.startTraits = { legs: S.meanOf(this.W.herd, 'legs'), bulk: S.meanOf(this.W.herd, 'bulk') };
      this.decor = paintDecor(this.W.ground, sc);
      this.lastLampLog = -99;
      if (sc === 0 && this.teach < 5) { this.teach = 1; this.teachT = 0; }
      this.logEvent({ what: 'scenario', scenario: this.W.def.id });
    }

    logEvent(e) { this.log.push({ t: Math.round((this.W ? this.W.t : 0) / S.TICKS * 10) / 10, ...e }); }
    push(ev) { this.queue.push(ev); }
    typing() { return !!(this.feedback && this.feedback.mode === 'note'); }
    holding() { return this.scenario === 0 && this.teach === 1 && !this.card; }

    // ---- buttons along the bottom -----------------------------------------------------------------
    buttons() {
      const list = [];
      let x = 4;
      const y = 284, h = 13;
      const add = (id, label, gap = 3, wide = 0) => {
        const w = Math.max(wide, textWidth(label) + 8);
        list.push({ id, label, x, y, w, h });
        x += w + gap;
      };
      add('left', '←');
      add('right', '→', 6);
      add('beam', this.W.lamp.beam ? 'B NARROW' : 'B WIDE', 6, 55);
      add('up', '↑ WATER');
      add('down', '↓ WATER', 6);
      add('pause', this.paused ? 'SPC GO' : 'SPC PAUSE', 3, 61);
      add('fast', this.fast ? 'T FAST' : 'T NORMAL', 3, 55);
      add('note', 'F NOTE');
      return list;
    }
    buttonAt(x, y) {
      for (const b of this.buttons()) if (x >= b.x - 1 && x < b.x + b.w + 1 && y >= b.y - 2 && y < b.y + b.h + 2) return b;
      return null;
    }

    // ---- input ----------------------------------------------------------------------------------
    handle(ev) {
      if (ev.t === 'move') {
        this.mouse = [ev.x, ev.y];
        if (this.drag && !this.card && !this.feedback) this.lampTo(ev.x, false);
        return;
      }
      if (ev.t === 'up') { this.drag = false; return; }
      if (ev.col) {
        if (ev.col === 'lines') { this.scanlines = !this.scanlines; return; }
        if (!this.card && !this.feedback) this.press(ev.col);
        return;
      }
      if (this.feedback) return this.handleBar(ev);
      if (ev.t === 'key' && ev.code === 9) { this.scanlines = !this.scanlines; return; } // F2
      if (this.card) return this.handleCard(ev);
      if (ev.t === 'down' && ev.b === 0) {
        const b = this.buttonAt(ev.x, ev.y);
        if (b) return this.press(b.id);
        if (ev.y >= TANK_TOP && ev.y <= TANK_BOT) { this.drag = true; this.lampTo(ev.x, true); }
        return;
      }
      if (ev.t === 'key') {
        const map = { 5: 'left', 6: 'right', 7: 'up', 8: 'down' };
        if (map[ev.code]) this.press(map[ev.code]);
        return;
      }
      if (ev.t === 'char') {
        const c = ev.c.toLowerCase();
        const map = { b: 'beam', ' ': 'pause', p: 'pause', t: 'fast', f: 'note', a: 'left', d: 'right', w: 'up', s: 'down' };
        if (map[c]) this.press(map[c]);
      }
    }
    lampTo(x, click) {
      const W = this.W;
      S.setLamp(W, clamp(x, S.LEFT, S.RIGHT));
      if (click) this.sfx |= SFX.CLICK;
      this.afterLamp();
    }
    afterLamp() {
      if (this.teach === 1) { this.teach = 2; this.teachT = this.frameNo; }
      const W = this.W;
      if (W.t - this.lastLampLog > S.TICKS) { this.lastLampLog = W.t; this.logEvent({ what: 'lamp', x: W.lamp.target }); }
    }
    press(id) {
      const W = this.W;
      this.sfx |= SFX.CLICK;
      if (id === 'left' || id === 'right') {
        S.setLamp(W, W.lamp.target + (id === 'left' ? -24 : 24));
        this.afterLamp();
      } else if (id === 'beam') {
        S.setBeam(W, W.lamp.beam ? 0 : 1);
        this.logEvent({ what: 'beam', beam: W.lamp.beam ? 'narrow' : 'wide' });
      } else if (id === 'up' || id === 'down') {
        S.setWater(W, W.level + (id === 'up' ? 1 : -1));
        this.logEvent({ what: 'water', level: W.level });
      } else if (id === 'pause') {
        this.paused = !this.paused;
      } else if (id === 'fast') {
        this.fast = !this.fast;
      } else if (id === 'note') {
        this.feedback = { mode: 'menu', text: '' };
      }
    }
    handleCard(ev) {
      const go = (ev.t === 'down' && ev.b === 0) || (ev.t === 'key' && ev.code === 2) || (ev.t === 'char' && ev.c === ' ');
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
      if (c.kind === 'scenario') {
        if (go) { this.card = null; this.sfx |= SFX.CLICK; }
        return;
      }
      if (c.kind === 'result') {
        if (this.frameNo - c.at < 8) return; // a click meant for the tank shouldn't skip the card
        if (ev.t === 'down' && ev.b === 0) {
          for (const b of this.resultButtons()) {
            if (ev.x >= b.x && ev.x < b.x + b.w && ev.y >= b.y && ev.y < b.y + b.h) return this.resultChoice(b.id);
          }
          return;
        }
        if (ev.t === 'char' && ev.c.toLowerCase() === 'r') return this.resultChoice('retry');
        if (ev.t === 'key' && ev.code === 2) return this.resultChoice('next');
      }
    }
    resultChoice(id) {
      this.sfx |= SFX.CLICK;
      if (id === 'retry') return this.start(this.scenario, true);
      const next = this.scenario + 1;
      if (next >= S.SCENARIOS.length) { this.card = { kind: 'end' }; this.logEvent({ what: 'end' }); return; }
      this.start(next, true);
    }
    resultButtons() {
      const ok = this.W.over === 'win';
      const last = this.scenario + 1 >= S.SCENARIOS.length;
      const list = [];
      const y = this.touch ? 190 : 196, h = this.touch ? 24 : 15;
      if (!ok) list.push({ id: 'retry', label: this.touch ? 'TRY AGAIN' : 'R TRY AGAIN', x: 78, y, w: 100, h });
      list.push({ id: 'next', label: this.touch ? (last ? 'END' : 'NEXT') : last ? 'ENTER: END' : 'ENTER: NEXT', x: ok ? 140 : 188, y, w: 120, h });
      return list;
    }
    endButtons() {
      const t = this.touch, y = t ? 198 : 204, h = t ? 24 : 15;
      return [
        { id: 'keep', label: t ? 'KEEP' : 'K KEEP', x: 66, y, w: 52, h },
        { id: 'change', label: t ? 'CHANGE' : 'C CHANGE', x: 124, y, w: 64, h },
        { id: 'drop', label: t ? 'DROP' : 'D DROP', x: 194, y, w: 52, h },
        { id: 'note', label: t ? 'NOTE' : 'N NOTE', x: 252, y, w: 52, h },
        { id: 'again', label: 'PLAY AGAIN', x: 140, y: y + h + 4, w: 120, h },
      ];
    }

    // ---- the feedback bar -------------------------------------------------------------------------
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
      if (ev.t === 'char') { if (f.text.length < 200) f.text += ev.c; }
      else if (ev.t === 'key' && ev.code === 4) f.text = f.text.slice(0, -1);
      else if (ev.t === 'key' && ev.code === 2) { if (f.text.trim()) this.sendFeedback('note', f.text.trim()); else this.feedback = null; }
    }
    barButtons() {
      const t = this.touch, y = 112, h = t ? 24 : 13;
      return [
        { id: 'keep', label: t ? 'KEEP' : 'K KEEP', x: 102, y, w: 44, h },
        { id: 'change', label: t ? 'CHANGE' : 'C CHANGE', x: 150, y, w: 56, h },
        { id: 'drop', label: t ? 'DROP' : 'D DROP', x: 210, y, w: 44, h },
        { id: 'note', label: 'NOTE', x: 258, y, w: 44, h },
        { id: 'back', label: t ? 'BACK' : 'ESC', x: 306, y, w: t ? 34 : 26, h },
      ];
    }
    setNote(text) { if (this.feedback) { this.feedback.mode = 'note'; this.feedback.text = String(text).slice(0, 200); } }
    sendFeedback(kind, text) {
      this.outbox.push({ kind, text, scenario: this.W.def.id, state: this.stateLine() });
      this.feedback = { mode: 'sent', text: kind === 'note' ? 'NOTE SAVED' : kind.toUpperCase() + ' SAVED', failed: false };
      this.sfx |= SFX.CLICK;
    }
    stateLine() {
      const W = this.W;
      return `${W.def.id} day${W.day} herd${W.herd.length} stalkers${W.stalkers.length} legs${S.meanOf(W.herd, 'legs').toFixed(1)} bulk${S.meanOf(W.herd, 'bulk').toFixed(1)} gen${W.maxGen} lamp${W.lamp.x}/${W.lamp.beam ? 'narrow' : 'wide'} water${W.level}${W.over ? ' ' + W.over : ''}`;
    }

    // ---- one 15 FPS frame ---------------------------------------------------------------------------
    frame() {
      this.frameNo++;
      for (const ev of this.queue.splice(0, this.queue.length)) this.handle(ev);
      const W = this.W;
      const run = !this.paused && !this.card && !this.feedback && !W.over;
      if (run) {
        W.hold = this.holding();
        const n = this.fast ? SPEEDS[1] : SPEEDS[0];
        for (let i = 0; i < n && !W.over; i++) { S.step(W); this.react(S.takeEvents(W)); }
      }
      if (this.teach === 2 && this.frameNo - this.teachT > 75) this.teach = 3;
      if (this.teach === 4 && this.frameNo - this.teachT > 120) this.teach = 5;
      this.marks = this.marks.filter((m) => this.frameNo - m.t < m.life);
      this.draw();
    }

    react(events) {
      const W = this.W;
      for (const e of events) {
        switch (e.k) {
          case 'birth':
            this.sfx |= SFX.BIRTH;
            if (this.marks.length < 120) this.marks.push({ kind: 'birth', x: e.x, y: e.y - 6, t: this.frameNo, life: 10 });
            break;
          case 'death':
            if (e.cause === 'eaten') this.sfx |= SFX.EATEN;
            else if (e.cause === 'drowned') this.sfx |= SFX.DROWN;
            else if (e.cause === 'frozen') this.sfx |= SFX.FROZEN;
            if (e.cause !== 'old') this.marks.push({ kind: e.cause, x: e.x, y: e.y, t: this.frameNo, life: 40 });
            break;
          case 'stalker-death':
            if (e.cause !== 'old') this.marks.push({ kind: e.cause, x: e.x, y: e.y, red: true, t: this.frameNo, life: 40 });
            break;
          case 'block': {
            this.sfx |= SFX.BLOCK;
            const word = !this.marks.some((m) => m.kind === 'block' && m.word && Math.abs(m.x - e.x) < 40);
            this.marks.push({ kind: 'block', x: e.x, y: e.y - 14, word, t: this.frameNo, life: 18 });
            break;
          }
          case 'spot': this.sfx |= SFX.SPOT; break;
          case 'lost': this.lost.set(e.id, this.frameNo); break;
          case 'refuge': this.sfx |= SFX.REFUGE; this.marks.push({ kind: 'refuge', x: e.x, y: e.y, to: e.to, t: this.frameNo, life: 24 }); break;
          case 'arrive':
            this.sfx |= SFX.WAVE;
            this.logEvent({ what: 'arrive', n: e.n, from: e.from ? 'right' : 'left' });
            if (this.scenario === 0 && this.teach === 3) { this.teach = 4; this.teachT = this.frameNo; }
            break;
          case 'winter': this.sfx |= SFX.WINTER; break;
          case 'flood': this.sfx |= SFX.FLOOD; break;
          case 'over': {
            const r = {
              scenario: W.def.id, outcome: W.over, why: W.why, herd: W.herd.length, target: W.def.target, gen: W.maxGen,
              legs: +S.meanOf(W.herd, 'legs').toFixed(1), bulk: +S.meanOf(W.herd, 'bulk').toFixed(1), deaths: { ...W.deaths },
            };
            this.results.push(r);
            this.logEvent({ what: 'result', ...r });
            this.sfx |= W.over === 'win' ? SFX.WIN : SFX.LOSE;
            this.card = { kind: 'result', at: this.frameNo };
            this.drag = false;
            if (this.teach < 5) this.teach = 5;
            break;
          }
          default: break;
        }
      }
    }

    // ---- drawing --------------------------------------------------------------------------------------
    draw() {
      this.drawTank();
      if (!this.card) this.drawForecast();
      this.drawTeach();
      this.drawHud();
      this.drawPanel();
      if (this.card) this.drawCard();
      if (this.feedback) this.drawBar();
    }

    drawTank() {
      const fb = this.fb, W = this.W;
      const RAIL = this.railY, lx = W.lamp.x, top = RAIL + 9;
      const g = W.ground;
      // the back wall, lit where the beam falls (dithered between shades; no blending)
      for (let x = 0; x < FB_W; x++) {
        const gy = g[x];
        for (let y = TANK_TOP; y < gy; y++) {
          let shade = 0;
          if (y > top) {
            const px0 = lx + Math.trunc(((x - lx) * (S.BANK - top)) / Math.max(y - top, 3));
            const L = S.lightAt(W, px0);
            // L 0..5 -> 0..6 half-steps of shade
            const h = L === 0 ? 0 : L === 1 ? 2 : L === 2 ? 3 : L === 3 ? 4 : 6;
            const b = BAYER[(x & 1) + 2 * (y & 1)];
            shade = clamp((h + (b >= 2 ? 1 : 0)) >> 1, 0, 3);
          }
          const dv = this.decor[y * FB_W + x];
          if (dv === 1) shade = Math.min(3, shade + 1);
          fb.px[y * FB_W + x] = dv === 2 && shade === 0 ? GLASS[0] : BACK[shade];
        }
        // the soil, with moss on top where it's dry
        for (let y = gy; y <= TANK_BOT; y++) {
          const d = y - gy;
          let c;
          if (d === 0) c = INK;
          else if (d <= 2 && gy < W.waterY + 1) c = d === 1 ? MOSS[1] : MOSS[0];
          else c = d < 6 ? SOIL[2] : d < 14 ? SOIL[1] : SOIL[0];
          if (d > 2 && ((x * 13 + y * 7) % 23) === 0) c = SOIL[3];
          fb.px[y * FB_W + x] = c;
        }
      }
      // plants
      const winter = W.winter;
      for (let c = 0; c < S.NC; c++) {
        const b = W.plants[c];
        if (!b) continue;
        const x = c * S.CELL;
        const gy = g[x + 2];
        const h = 1 + Math.floor((b * 9) / S.PLANT_MAX);
        const ramp = winter ? [FROST[0], FROST[0], FROST[1], FROST[1]] : PLANT;
        for (const [ox, k] of [[1, 0], [3, 1]]) {
          const hh = Math.max(1, h - k * 2 + ((c + ox) & 1));
          for (let i = 1; i <= hh; i++) fb.pset(x + ox, gy - i, i === hh ? ramp[3] : i > hh - 3 ? ramp[2] : ramp[1]);
          if (hh >= 4) fb.pset(x + ox + (k ? -1 : 1), gy - hh + 2, ramp[2]);
        }
      }
      // the water body, drawn before the creatures
      const wy = W.waterY;
      for (let x = 0; x < FB_W; x++) {
        if (g[x] <= wy) continue;
        for (let y = wy + 1; y < g[x]; y++) fb.px[y * FB_W + x] = (y - wy) > 12 && ((x + y) & 1) ? WATER[0] : WATER[1];
      }
      // what each stalker can see, drawn under the creatures
      for (const s of W.stalkers) this.drawGaze(s);
      // creatures
      for (const gz of W.herd) this.drawGrazer(gz);
      for (const s of W.stalkers) this.drawStalker(s);
      // the water over anything standing in it (a checkerboard of water, no blending)
      for (let x = 0; x < FB_W; x++) {
        if (g[x] <= wy) continue;
        for (let y = wy + 1; y < g[x]; y++) {
          const i = y * FB_W + x;
          const v = fb.px[i];
          if (v !== WATER[0] && v !== WATER[1] && ((x + y) & 1) === 0) fb.px[i] = WATER[1];
        }
        fb.px[wy * FB_W + x] = ((x + (this.frameNo >> 2)) % 9) === 0 ? WHITE : WATER[3];
        if (wy + 1 < g[x]) fb.px[(wy + 1) * FB_W + x] = WATER[2];
      }
      // weather
      if (W.winter) {
        for (let i = 0; i < 70; i++) {
          const x = (i * 97 + ((this.frameNo * (1 + (i & 1))) >> 1) * (i % 3 - 1)) % FB_W;
          const y = TANK_TOP + ((i * 53 + this.frameNo * (1 + (i % 2))) % (TANK_BOT - TANK_TOP));
          const xx = (x + FB_W) % FB_W;
          if (y < g[xx]) fb.pset(xx, y, i % 4 ? SNOW : ICE);
        }
      }
      if (W.flooding || (W.def.flood && W.day === W.def.flood[0] - 1)) {
        for (let i = 0; i < 60; i++) {
          const x = (i * 131 + this.frameNo * 2) % FB_W;
          const y = TANK_TOP + ((i * 71 + this.frameNo * 9) % (TANK_BOT - TANK_TOP));
          if (y < Math.min(g[x], W.waterY)) { fb.pset(x, y, WATER[3]); fb.pset(x - 1, y - 1, WATER[2]); }
        }
      }
      this.drawMarks();
      // the lamp and its rail
      fb.rect(0, RAIL, FB_W, 1, GLASS[0]);
      fb.rect(0, RAIL + 1, FB_W, 1, INK);
      blit(fb, LAMP, lx - 7, RAIL + 1, W.winter ? [GRAY[1], GRAY[2], AMBER[1], AMBER[2]] : [GRAY[1], GRAY[2], AMBER[2], AMBER[3]]);
      if (W.lamp.beam) { fb.pset(lx - 1, RAIL + 6, WHITE); fb.pset(lx, RAIL + 6, WHITE); fb.pset(lx + 1, RAIL + 6, WHITE); }
      if (W.lamp.target !== lx) {
        const tx = W.lamp.target;
        for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1], [0, 0]]) fb.pset(tx + dx, RAIL + dy, AMBER[3]);
      }
      // the glass
      fb.rect(0, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[1]);
      fb.rect(1, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[0]);
      fb.rect(FB_W - 1, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[1]);
      fb.rect(FB_W - 2, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[0]);
    }

    moving(c) {
      const last = this.lastX.get(c.id);
      this.lastX.set(c.id, c.x);
      return last !== undefined && last !== c.x;
    }
    drawGrazer(gz) {
      const fb = this.fb, W = this.W;
      const x = clamp(px(gz.x) + ((gz.id * 5) % 7) - 3, 2, FB_W - 3), foot = W.ground[clamp(px(gz.x), 0, 399)];
      // legs as long as the water it can stand in; body as wide as its bulk
      const legH = 2 + gz.legs * 3, bw = 8 + gz.bulk, bh = 5 + (gz.bulk >> 1);
      const by = foot - legH;
      const x0 = x - (bw >> 1);
      const walk = this.moving(gz) && (this.frameNo & 2);
      const hungry = gz.e10 * 4 < S.maxE(gz);
      const lit = S.lightAt(W, px(gz.x)) > 0;
      let ramp = hungry ? [GRAY[0], GRAY[1], GRAY[2], GRAY[3]] : YOU;
      // out of the light it is a shadow with a glint of eye: nothing hunting can see it there
      if (!lit) ramp = [ramp[0], ramp[1], ramp[0], ramp[1]];
      for (const [lx, lift] of [[x0 + 2, walk ? 1 : 0], [x0 + bw - 3, walk ? 0 : 1]]) {
        for (let y = by; y < foot - (lift ? 1 : 0); y++) { fb.pset(lx, y, ramp[1]); fb.pset(lx + 1, y, INK); }
        fb.pset(lx, foot - 1 - (lift ? 1 : 0), ramp[2]);
      }
      for (let yy = 0; yy < bh; yy++) {
        const y = by - bh + yy;
        const inset = (yy === 0 || yy === bh - 1) ? 1 : 0;
        for (let xx = inset; xx < bw - inset; xx++) {
          const edge = xx === inset || xx === bw - 1 - inset || yy === 0 || yy === bh - 1;
          fb.pset(x0 + xx, y, edge ? INK : yy === 1 ? ramp[3] : yy >= bh - 2 ? ramp[1] : ramp[2]);
        }
      }
      // head on the side it faces, lowered while eating
      const f = gz.dir > 0;
      const hx = f ? x0 + bw - 2 : x0 - 2;
      const hy = by - bh - 1 + (gz.eating ? 3 : 0);
      fb.rect(hx, hy, 4, 4, INK);
      fb.rect(hx + 1, hy + 1, 2, 2, ramp[2]);
      fb.pset(f ? hx + 2 : hx + 1, hy + 1, WHITE);
      if (gz.flee && !gz.eating) { fb.pset(x, by - bh - 4, ramp[3]); fb.pset(x, by - bh - 5, ramp[3]); }
      if (gz.balk) {
        // stopped at water too deep for its legs: a little wave over its head
        const wy = by - bh - 5, wx = x - 3;
        for (let i = 0; i < 7; i++) fb.pset(wx + i, wy + ((i + (this.frameNo >> 2)) % 4 < 2 ? 0 : 1), WATER[3]);
      }
    }
    drawStalker(s) {
      const fb = this.fb, W = this.W;
      const x = px(s.x), foot = W.ground[clamp(x, 0, 399)];
      const lying = s.state === 'eat';
      const legH = lying ? 1 : 2 + s.legs * 2;
      const bw = 14, bh = 5;
      const by = foot - legH;
      const x0 = x - (bw >> 1);
      const walk = this.moving(s) && (this.frameNo & 2);
      const R = S.lightAt(W, x) > 0 ? HUNT : [HUNT[0], HUNT[0], HUNT[1], HUNT[2]];
      for (const [lx, lift] of [[x0 + 1, walk ? 1 : 0], [x0 + 4, walk ? 0 : 1], [x0 + bw - 5, walk ? 1 : 0], [x0 + bw - 2, walk ? 0 : 1]]) {
        for (let y = by; y < foot - (lift && legH > 2 ? 1 : 0); y++) fb.pset(lx, y, R[1]);
      }
      for (let yy = 0; yy < bh; yy++) {
        const y = by - bh + yy;
        for (let xx = 0; xx < bw; xx++) {
          const edge = xx === 0 || xx === bw - 1 || yy === 0 || yy === bh - 1;
          fb.pset(x0 + xx, y, edge ? INK : yy === 1 ? R[3] : yy === bh - 2 ? R[1] : R[2]);
        }
      }
      // a ridge of spines
      for (let xx = 2; xx < bw - 2; xx += 3) fb.pset(x0 + xx, by - bh - 1, INK);
      // the head and its jaw: the jaw grows with the trait, and opens while hunting; the head
      // turns the way it is looking
      const f = S.lookOf(s) > 0 ? 1 : -1;
      const hx = f > 0 ? x0 + bw - 1 : x0 - 4;
      const hy = by - bh - 2;
      fb.rect(hx, hy, 5, 5, INK);
      fb.rect(hx + 1, hy + 1, 3, 3, R[2]);
      fb.pset(f > 0 ? hx + 3 : hx + 1, hy + 1, WHITE);
      const jl = 2 + s.jaw;
      const open = s.state === 'hunt' && (this.frameNo & 4) ? 2 : 0;
      for (let i = 0; i < jl; i++) {
        const jx = f > 0 ? hx + 1 + i : hx + 3 - i;
        fb.pset(jx, hy + 5 + open, INK);
        fb.pset(jx, hy + 4 + open, i & 1 ? WHITE : HUNT[1]);
        if (i >= 3) fb.pset(jx, hy + 4, INK);
      }
      if (s.state === 'hunt' && s.target && !s.target.dead) {
        // its line of sight to the one it has picked out
        const tx = px(s.target.x), ty = W.ground[clamp(tx, 0, 399)] - 6 - s.target.legs * 3;
        const n = Math.max(1, Math.abs(tx - hx) >> 1);
        for (let i = 2; i < n; i += 2) {
          const lx = hx + 2 + Math.round(((tx - hx - 2) * i) / n), ly = hy + 2 + Math.round(((ty - hy - 2) * i) / n);
          if (((i >> 1) + (this.frameNo >> 1)) % 3) fb.pset(lx, ly, HUNT[2]);
        }
      }
      if (s.state === 'hunt') fb.textShadow('!', x - 2, hy - 11, HUNT[3]);
      else if (s.state === 'stun') fb.textShadow('*', x - 2, hy - 11, WHITE);
      else if (s.state === 'roam' && (s.scan < 0 || this.frameNo - (this.lost.get(s.id) ?? -99) < 24)) fb.textShadow('?', x - 2, hy - 11, HUNT[2]);
    }

    // A stalker's sight: a cone from its eye along the way it is looking. It reaches only as far
    // as the light on the ground lets it see (in the dark, barely past its nose), so the cone is
    // cut where the lamp's light ends and picks up again on any lit ground within reach.
    drawGaze(s) {
      if (s.state !== 'roam' && s.state !== 'hunt') return;
      const fb = this.fb, W = this.W;
      const x = px(s.x), foot = W.ground[clamp(x, 0, 399)];
      const eyeY = foot - (2 + s.legs * 2) - 5;
      const f = S.lookOf(s) > 0 ? 1 : -1;
      const see = (i) => { const L = S.lightAt(W, x + f * i); return i <= (L > 0 ? 10 + L * 16 : 4); };
      // how far it could see if everything ahead were lit as brightly as the lamp's middle
      const far = 10 + S.lightAt(W, W.lamp.x) * 16;
      for (let i = 5; i <= far; i++) {
        const gx = x + f * i;
        if (gx < 2 || gx > FB_W - 3) break;
        const top = eyeY - 2 - (i >> 2);
        if (!see(i)) {
          // in the dark it looks but sees nothing: only the faint edge of its gaze
          if (i % 3 === 0) fb.pset(gx, top, HUNT[1]);
          continue;
        }
        const bot = Math.min(W.ground[gx], W.waterY + 1) - 1;
        const edge = !see(i + 1) || !see(i - 1) || i === far;
        for (let y = top; y <= bot; y++) {
          const b = BAYER[(gx & 1) + 2 * (y & 1)];
          if (y === top) fb.pset(gx, y, HUNT[2]);
          else if (edge) { if (b < 2) fb.pset(gx, y, HUNT[2]); }
          else if (b === 0) fb.pset(gx, y, HUNT[1]);
        }
      }
    }

    drawMarks() {
      const fb = this.fb;
      for (const m of this.marks) {
        const age = this.frameNo - m.t;
        const rise = age >> 2;
        if (m.kind === 'birth') {
          const c = age < 5 ? YOU[3] : YOU[2];
          const yy = m.y - 10 - rise;
          fb.pset(m.x, yy, c); fb.pset(m.x - 1, yy, c); fb.pset(m.x + 1, yy, c); fb.pset(m.x, yy - 1, c); fb.pset(m.x, yy + 1, c);
        } else if (m.kind === 'eaten') blit(fb, BONE, m.x - 3, m.y - 14 - rise, [HUNT[1], HUNT[2], HUNT[3], HUNT[3]]);
        else if (m.kind === 'starved') blit(fb, SKULL, m.x - 3, m.y - 14 - rise, m.red ? [HUNT[0], HUNT[1], HUNT[2], HUNT[3]] : GRAY);
        else if (m.kind === 'frozen') blit(fb, FLAKE, m.x - 3, m.y - 14 - rise, [ICE, ICE, SNOW, SNOW]);
        else if (m.kind === 'drowned') blit(fb, BUBBLE, m.x - 3, m.y - 14 - rise * 2, [WATER[2], WATER[2], WATER[3], WATER[3]]);
        else if (m.kind === 'block') {
          const c = age < 8 ? WHITE : GRAY[3];
          for (const [dx, dy] of [[-3, 0], [3, 0], [0, -3], [-2, -2], [2, -2], [-2, 2], [2, 2]]) fb.pset(m.x + dx, m.y - 8 + dy, c);
          if (age < 16 && m.word) fb.textShadow('BLOCK', clamp(m.x - 14, 4, FB_W - 34), m.y - 40, c);
        } else if (m.kind === 'refuge') {
          const r = 2 + (age >> 2);
          for (let dx = -r; dx <= r; dx += 2) fb.pset(m.to !== undefined ? m.to + dx : m.x + dx, m.y, WATER[3]);
        }
      }
    }

    drawForecast(x0 = 6, y0 = this.railY + 12) {
      const fb = this.fb, W = this.W, def = W.def;
      const items = [];
      def.stalkers.forEach((s, i) => { if (!W.spawned[i]) items.push({ day: s.day, kind: 'wave', s }); });
      if (def.winter && W.day < def.winter[1]) items.push({ day: def.winter[0], kind: 'winter', end: def.winter[1] });
      if (def.flood && W.day < def.flood[1]) items.push({ day: def.flood[0], kind: 'flood', end: def.flood[1] });
      items.sort((a, b) => a.day - b.day);
      let y = y0;
      for (const it of items.slice(0, 4)) {
        const now = it.kind !== 'wave' && W.day >= it.day;
        const soon = !now && it.day - W.t / S.DAY <= 1;
        const c = now ? WHITE : soon ? AMBER[3] : DIM;
        let x = x0;
        const head = now ? 'NOW' : `DAY ${it.day}`;
        fb.textShadow(head, x, y, c);
        x += textWidth(head) + 5;
        if (it.kind === 'wave') {
          const arrow = it.s.from ? '←' : '→';
          // which side they come in from, how many, how big a mouth
          fb.textShadow(it.s.from ? `${arrow}` : `${arrow}`, x, y, HUNT[3]);
          x += 8;
          for (let k = 0; k < it.s.n; k++) {
            blit(fb, MINI_STALKER, x, y + 1, HUNT, !!it.s.from);
            const jaw = it.s.jaw[1];
            for (let j = 0; j < (jaw >> 1); j++) { const jx = it.s.from ? x - 1 - j : x + 10 + j; fb.pset(jx, y + 4, WHITE); fb.pset(jx, y + 5, INK); }
            x += 13 + (jaw >> 1);
          }
          fb.textShadow(it.s.from ? 'RIGHT' : 'LEFT', x + 2, y, DIM);
        } else {
          fb.textShadow(it.kind === 'winter' ? 'WINTER' : 'FLOOD', x, y, it.kind === 'winter' ? SNOW : WATER[3]);
        }
        y += 10;
      }
    }

    // The guided first minute: words name the goal and the controls only.
    drawTeach() {
      if (this.scenario !== 0 || this.card) return;
      const fb = this.fb, W = this.W;
      const bob = (this.frameNo >> 3) & 1;
      const label = (s, x, y, c) => {
        const w = textWidth(s) + 6;
        const lx = clamp(x - (w >> 1), 2, FB_W - w - 2);
        fb.rect(lx, y - 2, w, 11, UI0);
        fb.frame(lx, y - 2, w, 11, AMBER[1]);
        fb.text(s, lx + 3, y, c);
      };
      if (this.teach === 1) {
        const hx = Math.round(S.meanOf(W.herd, 'x') / S.SUB);
        label(this.touch ? 'TAP HERE' : 'CLICK HERE', hx, 150 + bob, AMBER[3]);
        for (let i = 0; i < 5; i++) { fb.pset(hx - 4 + i, 164 + bob + i, AMBER[3]); fb.pset(hx + 4 - i, 164 + bob + i, AMBER[3]); }
        label(this.touch ? 'TAP THE TANK: MOVE THE LAMP' : 'CLICK THE TANK OR ← →: MOVE THE LAMP', 200, this.railY + 44, TEXT);
      } else if (this.teach === 4 && !this.phone) {
        label(this.touch ? 'B: BEAM   ↑ ↓: WATER' : 'B: BEAM   ↑ ↓: WATER', 120, 270 - bob, TEXT);
      }
    }

    goalText() {
      const W = this.W, d = W.def;
      return `KEEP ${d.target} ALIVE TO DAY ${d.days}`;
    }

    drawHud() {
      const fb = this.fb, W = this.W;
      fb.rect(0, 0, FB_W, 13, UI0);
      fb.rect(0, 13, FB_W, 1, UI1);
      const left = `${this.scenario + 1}/${S.SCENARIOS.length} ${W.def.name}`;
      fb.textShadow(left, 4, 3, DIM);
      fb.textShadow(this.goalText(), 4 + textWidth(left) + 10, 3, TEXT);
      const day = `DAY ${Math.min(W.day, W.def.days)}/${W.def.days}`;
      const herd = `${W.herd.length}`;
      let rx = FB_W - 4 - textWidth(day);
      fb.textShadow(day, rx, 3, W.winter ? SNOW : TEXT);
      rx -= textWidth(herd) + 12;
      fb.textShadow(herd, rx, 3, W.herd.length >= W.def.target ? YOU[3] : HUNT[3]);
      // a tiny grazer beside the count
      blit(fb, HERD_ICON, rx - 11, 2, YOU);
      // the bottom bar
      fb.rect(0, 280, FB_W, 20, UI0);
      fb.rect(0, 280, FB_W, 1, UI1);
      const hover = this.touch ? null : this.buttonAt(this.mouse[0], this.mouse[1]);
      for (const b of this.buttons()) {
        const on = (b.id === 'pause' && this.paused) || (b.id === 'fast' && this.fast) || (b.id === 'beam' && W.lamp.beam);
        const fill = on ? UI3 : hover && hover.id === b.id ? UI2 : UI1;
        fb.bevel(b.x, b.y, b.w, b.h, fill, on ? 12 : UI2, INK);
        fb.text(b.label, b.x + 4, b.y + 3, on ? WHITE : TEXT);
      }
      // the water level, as a little gauge beside its buttons
      const up = this.buttons().find((b) => b.id === 'up');
      if (up) {
        const gx = up.x - 4;
        for (let l = 0; l < S.WATER_LEVELS; l++) fb.pset(gx, 295 - l * 2, l <= W.level ? WATER[3] : UI2);
      }
      if (this.paused && !this.card) fb.textCenter('PAUSED', FB_W >> 1, 120 + this.cut, AMBER[3]);
    }

    drawPanel() {
      const fb = this.fb, W = this.W;
      const y0 = 258;
      fb.rect(0, y0, FB_W, 22, UI0);
      fb.rect(0, y0, FB_W, 1, UI1);
      const tr = S.traits(W);
      const hist = (label, x, counts, jawLine, ticks, snow = -1) => {
        fb.text(label, x, y0 + 4, DIM);
        const bx = x + textWidth(label) + 4;
        const max = Math.max(4, ...counts);
        for (let v = 0; v <= S.MAXT; v++) {
          const h = counts[v] ? Math.max(1, Math.round((counts[v] * 14) / max)) : 0;
          const xx = bx + v * 5;
          fb.rect(xx, y0 + 18, 4, 1, UI1);
          if (h) {
            const red = jawLine >= 0 && v <= jawLine, ice = !red && snow >= 0 && v < snow;
            fb.rect(xx, y0 + 18 - h, 4, h, red ? HUNT[1] : ice ? WATER[1] : YOU[2]);
            fb.rect(xx, y0 + 18 - h, 4, 1, red ? HUNT[3] : ice ? ICE : YOU[3]);
          }
          if (ticks === v) { fb.rect(xx, y0 + 1, 4, 3, INK); fb.rect(xx + 1, y0 + 1, 2, 2, HUNT[2]); fb.pset(xx + 3, y0 + 3, WHITE); }
          if (snow === v) { fb.pset(xx + 1, y0 + 1, SNOW); fb.pset(xx + 2, y0 + 2, SNOW); fb.pset(xx + 1, y0 + 3, SNOW); fb.pset(xx, y0 + 2, SNOW); fb.pset(xx + 2, y0 + 1, ICE); fb.pset(xx, y0 + 3, ICE); }
        }
        return bx + (S.MAXT + 1) * 5;
      };
      // bars at or under a danger line are drawn dark: under the biggest stalker jaw, and (in or
      // just before winter) under the bulk the cold spares
      const cold = W.def.winter && W.t / S.DAY >= W.def.winter[0] - 3 && W.day < W.def.winter[1];
      let x = hist('LEGS', 4, tr.legs, -1, tr.stalkLegs);
      x = hist('BULK', x + 8, tr.bulk, W.sw.jaw ? tr.stalkJaw : -1, W.sw.jaw ? tr.stalkJaw : -1, cold ? S.COLD_BULK : -1);
      // deaths, by cause
      x += 10;
      const d = W.deaths;
      const tally = [[SKULL, GRAY, d.starved], [BONE, [HUNT[1], HUNT[2], HUNT[3], HUNT[3]], d.eaten], [BUBBLE, [WATER[2], WATER[2], WATER[3], WATER[3]], d.drowned], [FLAKE, [ICE, ICE, SNOW, SNOW], d.frozen]];
      for (const [spr, ramp, n] of tally) {
        blit(fb, spr, x, y0 + 4, ramp);
        const s = String(n);
        fb.text(s, x + 9, y0 + 4, n ? TEXT : UI2);
        x += 11 + textWidth(s) + 6;
      }
      const gen = `GEN ${W.maxGen}`;
      fb.text(gen, FB_W - 4 - textWidth(gen), y0 + 4, DIM);
      const st = `${W.stalkers.length}`;
      const sx = FB_W - 4 - textWidth(gen) - 12 - textWidth(st);
      blit(fb, MINI_STALKER, sx - 13, y0 + 5, HUNT);
      fb.text(st, sx, y0 + 4, W.stalkers.length ? HUNT[3] : UI2);
    }

    panel(x, y, w, h) {
      this.fb.dither(0, 14, FB_W, 244, INK);
      this.fb.bevel(x, y, w, h, UI0, UI2, UI1);
    }
    drawCard() {
      const fb = this.fb, W = this.W, c = this.card;
      const cx = FB_W >> 1;
      if (c.kind === 'scenario') {
        const n = W.def.stalkers.length + (W.def.winter ? 1 : 0) + (W.def.flood ? 1 : 0);
        const h = 92 + n * 10;
        this.panel(70, 80, 260, h);
        fb.textCenter(this.scenario === 0 ? 'SELECTION' : `${this.scenario + 1}/${S.SCENARIOS.length}`, cx, 90, this.scenario === 0 ? YOU[3] : DIM);
        fb.textCenter(W.def.name, cx, 106, TEXT);
        fb.textCenter(this.goalText(), cx, 122, AMBER[3]);
        this.drawForecast(96, 140);
        fb.textCenter(this.touch ? 'TAP TO START' : 'CLICK OR ENTER TO START', cx, 80 + h - 18, DIM);
        return;
      }
      if (c.kind === 'result') {
        const ok = W.over === 'win';
        this.panel(60, 82, 280, 136);
        const head = ok ? 'THE LINE LIVES' : W.why === 'extinct' ? 'THE LINE IS GONE' : 'TOO FEW LEFT';
        fb.textCenter(head, cx, 92, ok ? YOU[3] : HUNT[3]);
        fb.textCenter(`${W.herd.length} ALIVE, ${W.def.target} NEEDED   GEN ${W.maxGen}`, cx, 108, TEXT);
        // how the line changed: start -> end
        const a = this.startTraits;
        const legs = S.meanOf(W.herd, 'legs'), bulk = S.meanOf(W.herd, 'bulk');
        const fmt = (v) => v.toFixed(1);
        fb.text('LEGS', 96, 126, DIM); fb.text(`${fmt(a.legs)} → ${W.herd.length ? fmt(legs) : '-'}`, 128, 126, TEXT);
        fb.text('BULK', 210, 126, DIM); fb.text(`${fmt(a.bulk)} → ${W.herd.length ? fmt(bulk) : '-'}`, 242, 126, TEXT);
        // deaths by cause
        const d = W.deaths;
        let x = 92;
        for (const [spr, ramp, n] of [[SKULL, GRAY, d.starved], [BONE, [HUNT[1], HUNT[2], HUNT[3], HUNT[3]], d.eaten], [BUBBLE, [WATER[2], WATER[2], WATER[3], WATER[3]], d.drowned], [FLAKE, [ICE, ICE, SNOW, SNOW], d.frozen]]) {
          blit(fb, spr, x, 146, ramp);
          fb.text(String(n), x + 8, 145, n ? TEXT : UI2);
          x += 56;
        }
        const hover = this.touch ? null : this.mouse;
        for (const b of this.resultButtons()) {
          const on = hover && hover[0] >= b.x && hover[0] < b.x + b.w && hover[1] >= b.y && hover[1] < b.y + b.h;
          fb.bevel(b.x, b.y, b.w, b.h, on ? UI2 : UI1, UI2, INK);
          fb.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + ((b.h - 7) >> 1), TEXT);
        }
        return;
      }
      if (c.kind === 'end') {
        this.panel(50, 62, 300, 192);
        fb.textCenter('END OF THE DEMO', cx, 72, YOU[3]);
        let y = 90;
        for (const r of this.lastResults()) {
          const name = S.SCENARIOS.find((s) => s.id === r.scenario).name;
          fb.text(name, 70, y, TEXT);
          fb.text(r.outcome === 'win' ? 'LIVED' : r.why === 'extinct' ? 'GONE' : 'TOO FEW', 174, y, r.outcome === 'win' ? YOU[3] : HUNT[3]);
          fb.text(`L${r.legs.toFixed(1)} B${r.bulk.toFixed(1)}`, 250, y, DIM);
          y += 11;
        }
        fb.textCenter('KEEP IT, CHANGE IT OR DROP IT?', cx, 188, DIM);
        const hover = this.touch ? null : this.mouse;
        for (const b of this.endButtons()) {
          const on = hover && hover[0] >= b.x && hover[0] < b.x + b.w && hover[1] >= b.y && hover[1] < b.y + b.h;
          fb.bevel(b.x, b.y, b.w, b.h, on ? UI2 : UI1, UI2, INK);
          fb.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + ((b.h - 7) >> 1), TEXT);
        }
      }
    }
    lastResults() {
      const by = new Map();
      for (const r of this.results) by.set(r.scenario, r);
      return Array.from(by.values());
    }
    drawBar() {
      const fb = this.fb, f = this.feedback;
      fb.bevel(40, 106, 320, this.touch ? 34 : 26, UI0, UI2, INK);
      if (f.mode === 'menu') {
        fb.text('FEEDBACK', 48, 115, DIM);
        for (const b of this.barButtons()) {
          fb.bevel(b.x, b.y, b.w, b.h, UI1, UI2, INK);
          fb.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + ((b.h - 7) >> 1), TEXT);
        }
      } else if (f.mode === 'note') {
        const shown = f.text.length > 44 ? f.text.slice(-44) : f.text;
        fb.text('NOTE:', 48, 115, DIM);
        fb.text(shown + ((this.frameNo >> 3) & 1 ? '_' : ' '), 84, 115, TEXT);
        fb.text(this.touch ? '' : 'ENTER', 320, 123, DIM);
      } else {
        fb.text(f.failed ? 'NOT SAVED (KEPT IN THIS BROWSER)' : f.text, 48, 115, f.failed ? HUNT[3] : YOU[3]);
      }
    }
  }

  function create(seed) {
    const g = new Game(seed >>> 0);
    let out = null, outN = 0;
    return {
      game: g,
      FB_W, FB_H,
      move: (x, y) => { const p = g.toWorld(x, y); g.push({ t: 'move', x: p.x, y: p.y }); },
      button: (b, down, x, y) => { const p = g.toWorld(x, y); g.push({ t: down ? 'down' : 'up', b, x: p.x, y: p.y, col: down ? p.col : null }); },
      setFrame: (f) => g.setFrame(f),
      frameSize: () => g.frameSize(),
      key: (code) => g.push({ t: 'key', code }),
      char: (code) => { if (code <= 0x10ffff && !(code >= 0xd800 && code <= 0xdfff)) g.push({ t: 'char', c: String.fromCodePoint(code) }); },
      frame: () => g.frame(),
      present: (n) => {
        n = Math.max(1, n);
        const f = g.compose();
        const len = f.w * n * f.h * n * 4;
        if (!out || outN !== n || out.length !== len) { out = new Uint8ClampedArray(len); outN = n; }
        f.present(new Uint32Array(out.buffer), n, g.scanlines);
        return out;
      },
      cursor: (n) => {
        const s = POINTER, w = s.w * n, h = s.h * n;
        const p = new Uint8ClampedArray(w * h * 4);
        for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
          const c = s.px[Math.floor(y / n) * s.w + Math.floor(x / n)];
          if (!c) continue;
          const v = PAL[c === 1 ? INK : WHITE], o = (y * w + x) * 4;
          p[o] = (v >> 16) & 255; p[o + 1] = (v >> 8) & 255; p[o + 2] = v & 255; p[o + 3] = 255;
        }
        return { px: p, w, h };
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

if (typeof module !== 'undefined') module.exports = Selection;
