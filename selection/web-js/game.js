// Selection: the game around the simulation. It draws the 400x300 indexed frame (the tank and its
// floor slots, the creatures, the forecast, the trait bars), takes the player's layout before each
// season, runs the guided first season, the cards and the feedback bar, and keeps the play log.
// The page (shell.js) does the screen, the clock, sounds and saving.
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
  const ROT = [GRAY[0], GRAY[1], GRAY[2], SOIL[3]];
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
  // the same sprite at a whole multiple of its size (each pixel an exact k x k block)
  function blitK(fb, s, x, y, ramp, k) {
    const map = [0, INK, ramp[0], ramp[1], ramp[2], ramp[3], WHITE];
    for (let sy = 0; sy < s.h; sy++) for (let sx = 0; sx < s.w; sx++) {
      const c = s.px[sy * s.w + sx];
      if (c) fb.rect(x + sx * k, y + sy * k, k, k, map[c]);
    }
  }
  const LAMP = grid([
    '...kkkkk...',
    '..kbbbbbk..',
    '.kbccccdbk.',
    'kkkkkkkkkkk',
    '.kdddddddk.',
  ]);
  const ROCK = grid([
    '..........kkkkkkkk..........',
    '......kkkkcccddcccbkkk......',
    '....kkccccddddcccccbbbkk....',
    '...kcccddcccccccccbbbbbbk...',
    '..kccccccccccbbbbbbbbbabbk..',
    '.kbcccccccbbbbbbbbbbbbaabbk.',
    '.kbbcccbbbbbbbbbaaabbbbaabk.',
    'kbbbbbbbbbbbbbaaaaabbbbaaabk',
    'kabbbbbkkkkkkkkkkkkkbbbaaaak',
    'kaaabkk............kkbaaaaak',
    'kaaak................kaaaak.',
    '.kak..................kaak..',
    '.kk....................kk...',
  ]);
  const SKULL = grid(['.ccccc.', 'cdddddc', 'dkdkdkd', 'cdddddc', '.cdcdc.', '..c.c..', '.......']);
  const BONE = grid(['dd...dd', 'dcd.dcd', '.dcdcd.', '..dcd..', '.dcdcd.', 'dcd.dcd', 'dd...dd']);
  const GRAVE = grid(['..ddd..', '.dcccd.', '.dckcd.', '.dcccd.', '.dckcd.', '.dcccd.', 'kkkkkkk']);
  const FLAKE = grid(['d..d..d', '.c.d.c.', '..cdc..', 'ddddddd', '..cdc..', '.c.d.c.', 'd..d..d']);
  const BUBBLE = grid(['.ddd...', 'd..cd..', 'd...d..', '.ddd.c.', '....cdc', '..c..c.', '.cdc...']);
  const LEAF = grid(['....dd.', '..dddc.', '.dddcc.', '.ddcc..', 'dcc....', 'c......', '.......']);
  const WAVE = grid(['.......', '.dd....', 'd..d..d', '....dd.', '.dd....', 'd..d..d', '....dd.']);
  const DROP = grid(['..k..', '.kdk.', '.kdk.', 'kdcdk', 'kcwck', 'kcccb', '.kkk.']);
  const DRY = grid(['k.k.k', '.kdk.', 'kdcdk', '.kdk.', 'k.k.k']);
  const SUN = grid(['d..d..d', '.d.d.d.', '..ddd..', 'dddcddd', '..ddd..', '.d.d.d.', 'd..d..d']);
  const HERD_ICON = grid(['.....kk.', '.kkkkdck', 'kddddcwk', 'kccccck.', '.kbbbk..', '.b..b...', '.b..b...', '.b..b...']);
  const POINTER = grid([
    'k.......', 'kk......', 'kwk.....', 'kwwk....', 'kwwwk...', 'kwwwwk..', 'kwwwwwk.',
    'kwwwkkkk', 'kwkwk...', 'kk.kwk..', '....kk..',
  ]);

  // The back wall of the tank: rocks and fern fronds a shade lighter than the wall. Painted once.
  function hash(a, b) {
    let h = (a * 374761393 + b * 668265263) >>> 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
    return (h ^ (h >>> 16)) >>> 0;
  }
  function paintDecor(seed) {
    const d = new Uint8Array(FB_W * FB_H);
    const G = S.BANK;
    const set = (x, y, v) => { if (x >= 2 && x < FB_W - 2 && y > TANK_TOP + 40 && y < G) d[y * FB_W + x] = v; };
    for (let k = 0; k < 7; k++) {
      const cx = 20 + (hash(k, seed + 1) % 360), w = 18 + (hash(k, seed + 2) % 34), h = 12 + (hash(k, seed + 3) % 30);
      for (let x = cx - w; x <= cx + w; x++) {
        const t = 1 - ((x - cx) * (x - cx)) / (w * w);
        if (t <= 0 || x < 0 || x >= FB_W) continue;
        const top = G - Math.round(h * Math.sqrt(t)) - (hash(x, k) % 3);
        for (let y = top; y < G; y++) set(x, y, 1);
      }
    }
    for (let k = 0; k < 9; k++) {
      const x = 10 + (hash(k, seed + 7) % 380);
      const h = 30 + (hash(k, seed + 8) % 60);
      const lean = (hash(k, seed + 9) & 1) ? 1 : -1;
      for (let i = 0; i < h; i++) {
        const xx = x + Math.round((lean * i * i) / (h * 3));
        set(xx, G - i, 1);
        if (i > 6 && i % 4 === 0) {
          const leaf = 2 + ((h - i) >> 3);
          for (let j = 1; j <= leaf; j++) { set(xx - j, G - i + (j >> 1), 1); set(xx + j, G - i + (j >> 1), 1); }
        }
      }
    }
    return d;
  }

  const SFX = { CLICK: 1, BIRTH: 2, EATEN: 4, BLOCK: 8, SPOT: 16, REFUGE: 32, DROWN: 64, FROZEN: 128, WIN: 256, LOSE: 512, WAVE: 1024, WINTER: 2048, FLOOD: 4096, HIDE: 8192, PLACE: 16384, NOPE: 32768 };
  const SPEEDS = [S.STEPS, S.STEPS * 3];
  const TOOLS = [
    { id: 'plot', kind: S.PLOT, key: '1', label: 'PLOT' },
    { id: 'pool', kind: S.POOL, key: '2', label: 'POOL' },
    { id: 'pods', kind: S.TALL, key: '3', label: 'PODS' },
    { id: 'clear', kind: S.EMPTY, key: '4', label: 'CLEAR' },
  ];
  // each cause of death: its mark and its name
  const DEATH = {
    starved: [SKULL, GRAY], eaten: [BONE, [HUNT[1], HUNT[2], HUNT[3], HUNT[3]]], drowned: [BUBBLE, [WATER[2], WATER[2], WATER[3], WATER[3]]],
    frozen: [FLAKE, [ICE, ICE, SNOW, SNOW]], old: [GRAVE, GRAY],
  };
  const DEATH_NAME = { starved: 'STARVED', eaten: 'EATEN', drowned: 'DROWNED', frozen: 'FROZEN', old: 'OLD AGE' };
  const CAUSES = ['starved', 'eaten', 'drowned', 'frozen', 'old'];
  const KIND_NAME = { calm: 'SPRING', winter: 'WINTER', flood: 'FLOOD', drought: 'DROUGHT' };
  // Where the teaching points: a plot in the middle, then a pool on the side the stalkers come from.
  const TEACH_PLOT = 3, TEACH_POOL = 6;

  // ---- the game -----------------------------------------------------------------------------------
  class Game {
    constructor(seed) {
      this.seed = seed >>> 0;
      this.fb = new Fb();
      this.queue = [];
      this.mouse = [-1, -1];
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
      this.tool = S.PLOT;
      this.cursor = -1;     // the slot the keys point at, once an arrow key is pressed
      this.phone = null;    // { fw, fh, cut, fb }: the phone's frame (AGENTS.md rule 7), or null for 400x300
      this.cut = 0;         // rows of empty sky hidden at the top of the tank on a phone
      this.decor = paintDecor(7);
      this.start(0, true);
    }
    get railY() { return RAIL_Y + this.cut; }

    // A phone gets a frame of its own shape: the HUD and tank on the left (the sky cropped to fit),
    // the trait panel under them, and a column of big buttons on the right.
    setFrame(f) {
      if (!f) { this.phone = null; this.cut = 0; return; }
      const cut = clamp(280 - f.fh, 0, 110);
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
      const big = tall ? 36 : 28, small = 24;
      const list = [];
      let y = 16;
      if (this.W.phase === 'layout' && !this.W.over) {
        for (let i = 0; i < 4; i++) {
          const t = TOOLS[i];
          list.push({ id: t.id, label: t.label, x: x0 + (i & 1) * (half + 4), y, w: half, h: big, on: this.tool === t.kind });
          if (i & 1) y += big + 4;
        }
        list.push({ id: 'reset', label: 'RESET', x: x0, y, w: cw, h: small });
        y += small + 5;
        list.push({ id: 'go', label: 'GO', x: x0, y, w: cw, h: big, hot: true });
        y += big + 5;
      } else if (!this.W.over) {
        list.push({ id: 'pause', label: this.paused ? 'GO' : 'PAUSE', x: x0, y, w: cw, h: big, on: this.paused });
        y += big + 5;
        list.push({ id: 'fast', label: 'FAST', x: x0, y, w: cw, h: big, on: this.fast });
        y += big + 5;
      }
      const by = Math.max(y, P.fh - small - 4);
      list.push({ id: 'note', label: 'NOTE', x: x0, y: by, w: half, h: small },
        { id: 'lines', label: 'LINES', x: x0 + half + 4, y: by, w: half, h: small, on: this.scanlines });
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
      f.rect(FB_W, 0, 1, P.fh, UI1);
      const flash = ((this.frameNo >> 3) & 1) === 0;
      for (const b of this.colButtons()) {
        const fill = b.on ? UI3 : b.hot ? 12 : UI1;
        f.bevel(b.x, b.y, b.w, b.h, fill, b.on ? 12 : UI2, INK);
        if (flash && this.teachButton() === b.id) f.frame(b.x - 1, b.y - 1, b.w + 2, b.h + 2, AMBER[3]);
        f.text(b.label, b.x + ((b.w - textWidth(b.label)) >> 1), b.y + ((b.h - 7) >> 1), b.on || b.hot ? WHITE : TEXT);
      }
      if (this.W.phase === 'layout' && !this.W.over) this.drawBudget(f, FB_W + 4, 5);
      else f.text(this.W.over ? 'OVER' : `SEASON ${this.W.season + 1}`, FB_W + 4, 5, DIM);
      return f;
    }

    start(sc, card) {
      this.scenario = sc;
      // the same herd and the same dice on every try of a scenario, so a layout can be compared with the last
      this.W = S.create(sc, (this.seed + sc * 31) >>> 0);
      S.takeEvents(this.W);
      this.paused = false;
      this.card = card ? { kind: 'scenario' } : null;
      this.marks = [];
      this.lastX = new Map();
      this.puzzled = new Map();
      this.named = new Set();
      this.tool = S.PLOT;
      this.cursor = -1;
      this.startTraits = { legs: S.meanOf(this.W.herd, 'legs'), size: S.meanOf(this.W.herd, 'size') };
      if (sc === 0 && this.teach < 6) this.teach = 1;
      this.logEvent({ what: 'scenario', scenario: this.W.def.id });
    }

    logEvent(e) { this.log.push({ t: Math.round((this.W ? this.W.t : 0) / S.TICKS * 10) / 10, ...e }); }
    push(ev) { this.queue.push(ev); }
    typing() { return !!(this.feedback && this.feedback.mode === 'note'); }
    layingOut() { return this.W.phase === 'layout' && !this.W.over && !this.card; }
    // which button the guided first season points at, if any
    teachButton() {
      if (this.scenario !== 0 || this.card) return null;
      if (this.teach === 1) return this.tool === S.PLOT ? null : 'plot';
      if (this.teach === 4) return this.tool === S.POOL ? null : 'pool';
      if (this.teach === 2 || this.teach === 5) return 'go';
      return null;
    }

    // ---- buttons along the bottom -----------------------------------------------------------------
    buttons() {
      const list = [];
      let x = 4;
      const y = 284, h = 13;
      const add = (id, label, gap = 3, wide = 0, extra = {}) => {
        const w = Math.max(wide, textWidth(label) + 8);
        list.push({ id, label, x, y, w, h, ...extra });
        x += w + gap;
      };
      if (this.W.phase === 'layout' && !this.W.over) {
        for (const t of TOOLS) add(t.id, `${t.key} ${t.label}`, 3, 0, { on: this.tool === t.kind });
        x += 10;
        add('reset', '⌫ RESET', 4);
        add('go', 'ENTER GO', 4, 0, { hot: true });
        add('note', 'F NOTE');
      } else {
        // once the scenario is over, only the note is left down here
        if (!this.W.over) {
          add('pause', this.paused ? 'SPC GO' : 'SPC PAUSE', 3, 61, { on: this.paused });
          add('fast', this.fast ? 'T FAST' : 'T NORMAL', 3, 55, { on: this.fast });
        }
        x = FB_W - 4 - (textWidth('F NOTE') + 8);
        add('note', 'F NOTE');
      }
      return list;
    }
    buttonAt(x, y) {
      for (const b of this.buttons()) if (x >= b.x - 1 && x < b.x + b.w + 1 && y >= b.y - 2 && y < b.y + b.h + 2) return b;
      return null;
    }
    slotAt(x, y) {
      if (y < TANK_TOP + 60 + 0 || y > TANK_BOT || x < S.LEFT || x >= S.RIGHT) return -1;
      return S.slotOf(x);
    }

    // ---- input ----------------------------------------------------------------------------------
    handle(ev) {
      if (ev.t === 'move') { this.mouse = [ev.x, ev.y]; return; }
      if (ev.t === 'up') return;
      if (ev.col) {
        if (ev.col === 'lines') { this.scanlines = !this.scanlines; return; }
        if (this.feedback) return;
        if (this.card) return this.handleCard({ t: 'key', code: 2 });
        this.press(ev.col);
        return;
      }
      if (this.feedback) return this.handleBar(ev);
      if (ev.t === 'key' && ev.code === 9) { this.scanlines = !this.scanlines; return; } // F2
      if (this.card) return this.handleCard(ev);
      if (ev.t === 'down' && ev.b === 0) {
        const b = this.buttonAt(ev.x, ev.y);
        if (b) return this.press(b.id);
        const i = this.slotAt(ev.x, ev.y);
        if (i >= 0 && this.layingOut()) { this.cursor = -1; this.place(i, this.tool); }
        return;
      }
      if (ev.t === 'key') {
        if (ev.code === 2) return this.press(this.layingOut() ? 'go' : 'pause');
        if (ev.code === 4) return this.press('reset');
        if (this.layingOut() && (ev.code === 5 || ev.code === 6)) {
          this.cursor = this.cursor < 0 ? (ev.code === 5 ? S.SLOTS - 1 : 0) : clamp(this.cursor + (ev.code === 5 ? -1 : 1), 0, S.SLOTS - 1);
          this.sfx |= SFX.CLICK;
        }
        return;
      }
      if (ev.t === 'char') {
        const c = ev.c.toLowerCase();
        const tool = TOOLS.find((t) => t.key === c);
        if (tool) return this.press(tool.id);
        const map = { ' ': this.layingOut() ? 'place' : 'pause', p: 'pause', t: 'fast', f: 'note', g: 'go' };
        if (map[c]) this.press(map[c]);
      }
    }
    press(id) {
      const W = this.W;
      this.sfx |= SFX.CLICK;
      const tool = TOOLS.find((t) => t.id === id);
      if (tool) {
        if (!this.layingOut()) return;
        this.tool = tool.kind;
        // with the keys: the number puts it straight into the slot they point at
        if (this.cursor >= 0) this.place(this.cursor, tool.kind);
        return;
      }
      if (id === 'place') { if (this.cursor >= 0) this.place(this.cursor, this.tool); return; }
      if (id === 'reset') {
        if (!this.layingOut()) return;
        S.applyLayout(W, W.start);
        return;
      }
      if (id === 'go') {
        if (!this.layingOut()) return;
        this.logEvent({ what: 'layout', season: W.season, layout: S.layoutString(W.layout), herd: W.herd.length,
          size: +S.meanOf(W.herd, 'size').toFixed(2), legs: +S.meanOf(W.herd, 'legs').toFixed(2) });
        S.begin(W);
        this.react(S.takeEvents(W));
        this.paused = false;
        this.cursor = -1;
        if (this.teach === 2 || this.teach === 1) this.teach = 3;
        else if (this.teach === 5 || this.teach === 4) this.teach = 6;
        return;
      }
      if (id === 'pause') { if (W.phase === 'run') this.paused = !this.paused; return; }
      if (id === 'fast') { this.fast = !this.fast; return; }
      if (id === 'note') this.feedback = { mode: 'menu', text: '' };
    }
    place(i, kind) {
      const W = this.W;
      if (W.layout[i] === kind) return;
      const fh0 = S.floodH(W);
      if (S.setSlot(W, i, kind)) {
        this.sfx |= SFX.PLACE;
        this.marks.push({ kind: 'placed', x: S.slotMid(i), y: S.BANK, t: this.frameNo, life: 8 });
        const fl = S.current(W).kind === 'flood' || this.nextKind() === 'flood';
        if (fl && W.sw.drink && W.sw.wade && fh0 !== S.floodH(W)) {
          this.marks = this.marks.filter((m) => m.kind !== 'flood-shift');
          this.marks.push({ kind: 'flood-shift', up: S.floodH(W) > fh0, x: S.slotMid(i), t: this.frameNo, life: 16 });
        }
        if (this.teach === 1 && kind === S.PLOT) this.teach = 2;
        if (this.teach === 4 && kind === S.POOL) this.teach = 5;
      } else {
        // out of changes for this season: the budget shakes
        this.sfx |= SFX.NOPE;
        this.nope = this.frameNo;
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
      if (c.kind === 'scenario' || c.kind === 'season') {
        if (go && this.frameNo - (c.at ?? -99) >= 6) { this.card = null; this.sfx |= SFX.CLICK; if (this.teach === 3 && this.W.season === 1) this.teach = 4; }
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
      const y = this.touch ? 196 : 202, h = this.touch ? 24 : 15;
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
      return `${W.def.id} season${W.season + 1}/${W.def.seasons.length} ${W.phase} layout${S.layoutString(W.layout)} herd${W.herd.length} stalkers${W.stalkers.length} size${S.meanOf(W.herd, 'size').toFixed(1)} legs${S.meanOf(W.herd, 'legs').toFixed(1)} gen${W.maxGen}${W.over ? ' ' + W.over : ''}`;
    }

    // ---- one 15 FPS frame ---------------------------------------------------------------------------
    frame() {
      this.frameNo++;
      for (const ev of this.queue.splice(0, this.queue.length)) this.handle(ev);
      const W = this.W;
      const run = !this.paused && !this.card && !this.feedback && !W.over && W.phase === 'run';
      if (run) {
        const n = this.fast ? SPEEDS[1] : SPEEDS[0];
        for (let i = 0; i < n && !W.over && W.phase === 'run'; i++) { S.step(W); this.react(S.takeEvents(W)); }
      }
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
            {
              // the first death of each cause in a scenario is named where it happens; the first
              // that starves while a stalker keeps it off the food is named for that
              const key = e.afraid ? 'afraid' : e.cause;
              const word = !this.named.has(key);
              if (word) this.named.add(key);
              this.marks.push({ kind: e.cause, x: e.x, y: e.y, t: this.frameNo, life: word ? 45 : e.cause === 'old' ? 24 : 40, word,
                text: e.afraid ? 'TOO SCARED TO EAT' : null });
            }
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
          case 'hide': this.sfx |= SFX.HIDE; this.marks.push({ kind: 'hide', x: e.x, y: S.BANK - 6, t: this.frameNo, life: 10 }); break;
          case 'spot': this.sfx |= SFX.SPOT; break;
          case 'balked': this.puzzled.set(this.stalkerNear(e.x), this.frameNo); break;
          case 'refuge':
            this.sfx |= SFX.REFUGE;
            this.puzzled.set(this.stalkerNear(e.x), this.frameNo);
            this.marks.push({ kind: 'refuge', x: e.x, y: e.y, to: e.to, t: this.frameNo, life: 24 });
            break;
          case 'arrive': this.sfx |= SFX.WAVE; break;
          case 'first':
            // the first grazer out in the reeds: only long legs stand there
            if (e.what === 'reed' && !this.named.has('reed')) {
              this.named.add('reed');
              this.marks.push({ kind: 'word', text: 'LONG LEGS ONLY', x: e.x, y: S.BANK - 34, t: this.frameNo, life: 50 });
            }
            break;
          case 'soak': {
            // the first flood of a scenario names what it does to the plants beside a pool
            if (this.named.has('rot')) break;
            this.named.add('rot');
            for (let i = 0; i < S.SLOTS; i++) {
              if (!S.grows(W.layout[i]) || !S.slotWet(W, i)) continue;
              this.marks.push({ kind: 'rot', x: S.slotMid(i), y: S.BANK - 26, t: this.frameNo, life: 60 });
              break;
            }
            break;
          }
          case 'season':
            if (e.kind === 'winter') this.sfx |= SFX.WINTER;
            if (e.kind === 'flood') this.sfx |= SFX.FLOOD;
            break;
          case 'season-end': {
            const h = W.history[W.history.length - 1];
            this.logEvent({ what: 'season', season: h.season, kind: h.kind, layout: h.layout, herd: h.n, deaths: h.deaths,
              size: +h.size.toFixed(2), legs: +h.legs.toFixed(2) });
            this.card = { kind: 'season', at: this.frameNo };
            break;
          }
          case 'over': {
            const h = W.history[W.history.length - 1];
            if (h) this.logEvent({ what: 'season', season: h.season, kind: h.kind, layout: h.layout, herd: h.n, deaths: h.deaths, size: +h.size.toFixed(2), legs: +h.legs.toFixed(2) });
            const r = {
              scenario: W.def.id, outcome: W.over, why: W.why, herd: W.herd.length, target: W.def.target, gen: W.maxGen,
              legs: +S.meanOf(W.herd, 'legs').toFixed(1), size: +S.meanOf(W.herd, 'size').toFixed(1), deaths: { ...W.deaths },
              plan: W.history.map((x) => x.layout).join('>'),
            };
            this.results.push(r);
            this.logEvent({ what: 'result', ...r });
            this.sfx |= W.over === 'win' ? SFX.WIN : SFX.LOSE;
            this.card = { kind: 'result', at: this.frameNo };
            if (this.teach < 6) this.teach = 6;
            break;
          }
          default: break;
        }
      }
    }
    stalkerNear(x) {
      let best = null, bd = 1e9;
      for (const s of this.W.stalkers) { const d = Math.abs(px(s.x) - x); if (d < bd) { bd = d; best = s.id; } }
      return best;
    }

    // ---- drawing --------------------------------------------------------------------------------------
    draw() {
      this.drawTank();
      if (this.card?.kind !== 'scenario') this.drawForecast(6, this.railY + 12, false);
      this.drawTeach();
      this.drawHud();
      this.drawPanel();
      if (this.card) this.drawCard();
      if (this.feedback) this.drawBar();
    }

    lampOn(i) { return S.grows(this.W.layout[i]); }
    // How high the flood rises over the floor: the running one, or, while laying out, the one the
    // pools on the floor now would leave.
    floodNow() { const W = this.W; return W.phase === 'run' ? W.floodH : S.floodH(W); }
    // The kind of the season after the one being laid out, or '' at the last.
    nextKind() {
      const W = this.W, s = W.over ? null : W.def.seasons[W.season + 1];
      return s ? s.kind : '';
    }
    drawTank() {
      const fb = this.fb, W = this.W;
      const RAIL = this.railY, top = RAIL + 7;
      const g = W.ground;
      const lay = this.layingOut();
      // while laying out, the floor already shows the coming season: frosted plots before a
      // winter, before a drought every plant no pool waters browning, and before a flood every
      // plant a pool waters rotting
      const kind = W.over ? '' : W.phase === 'run' ? W.cur.kind : S.current(W).kind;
      const winter = kind === 'winter', dry = kind === 'drought', flood = kind === 'flood';
      const running = W.phase === 'run';
      // the back wall, lit in a cone under each plot's lamp (dithered between shades; no blending)
      for (let x = 0; x < FB_W; x++) {
        const gy = g[x];
        const slot = x >= S.LEFT && x < S.RIGHT ? S.slotOf(x) : -1;
        const wet = W.sw.water && W.wet[x >> 2] && slot >= 0 && W.layout[slot] !== S.POOL;
        for (let y = TANK_TOP; y < gy; y++) {
          let shade = 0;
          if (y > top) {
            // which lamp's cone covers this point?
            for (let i = 0; i < S.SLOTS; i++) {
              if (!this.lampOn(i)) continue;
              const lx = S.slotMid(i);
              const half = 4 + (((y - top) * 22) / (S.BANK - top) | 0);
              if (Math.abs(x - lx) <= half) { shade = winter || dry ? 1 : 2; break; }
            }
            const b = BAYER[(x & 1) + 2 * (y & 1)];
            if (shade && b < 1) shade--;
          }
          const dv = this.decor[y * FB_W + x];
          if (dv === 1) shade = Math.min(3, shade + 1);
          fb.px[y * FB_W + x] = BACK[shade];
        }
        // the soil, with moss on top (frost in winter, cracked in a drought)
        for (let y = gy; y <= TANK_BOT; y++) {
          const d = y - gy;
          let c;
          if (d === 0) c = INK;
          else if (d <= 2 && gy <= S.BANK) c = winter ? (d === 1 ? FROST[1] : FROST[0]) : dry && !wet ? (d === 1 ? SOIL[3] : SOIL[2]) : d === 1 ? MOSS[1] : MOSS[0];
          else c = d < 6 ? SOIL[2] : d < 14 ? SOIL[1] : SOIL[0];
          if (d > 2 && ((x * 13 + y * 7) % 23) === 0) c = SOIL[3];
          if (slot >= 0 && S.grows(W.layout[slot]) && d > 0 && d <= 3 && gy <= S.BANK) c = d === 1 ? (dry && !wet ? SOIL[3] : MOSS[1]) : SOIL[2];
          // the damp a pool spreads into the soil beside it (what stays green in a drought)
          if (wet && gy <= S.BANK && d >= 4 && d <= 9 && ((x + y * 3) & 3) === 0) c = WATER[1];
          fb.px[y * FB_W + x] = c;
        }
      }
      // plants
      for (let c = 0; c < S.NC; c++) {
        const b = W.plants[c];
        if (!b) continue;
        const x = c * S.CELL;
        const gy = g[x + 2];
        const parched = dry && !(W.sw.water && W.wet[c]);
        const soaked = flood && W.sw.water && W.wet[c] && S.grows(S.cellKind(W, c));
        if (S.cellKind(W, c) === S.TALL) { this.drawPods(c, x, gy, b, winter, parched, soaked); continue; }
        if (S.reedCell(W, c)) { this.drawReeds(c, x, gy, b, winter); continue; }
        const h = 1 + Math.floor((b * 9) / S.PLANT_MAX);
        const ramp = winter ? [FROST[0], FROST[0], FROST[1], FROST[1]] : parched ? [SOIL[2], SOIL[3], AMBER[1], AMBER[2]] : soaked ? ROT : PLANT;
        for (const [ox, k] of [[1, 0], [3, 1]]) {
          const hh = Math.max(1, h - k * 2 + ((c + ox) & 1));
          for (let i = 1; i <= hh; i++) fb.pset(x + ox, gy - i, i === hh ? ramp[3] : i > hh - 3 ? ramp[2] : ramp[1]);
          if (hh >= 4) fb.pset(x + ox + (k ? -1 : 1), gy - hh + 2, ramp[2]);
        }
      }
      // rocks: hidden creatures show as eyes in the hollow underneath
      const hidden = new Array(S.SLOTS).fill(0);
      for (const gz of W.herd) if (gz.hidden >= 0) hidden[gz.hidden]++;
      // the water body, drawn before the creatures
      const wy = W.waterY;
      for (let x = 0; x < FB_W; x++) {
        if (g[x] <= wy) continue;
        for (let y = wy + 1; y < g[x]; y++) fb.px[y * FB_W + x] = (y - wy) > 7 && ((x + y) & 1) ? WATER[0] : WATER[1];
      }
      for (let i = 0; i < S.SLOTS; i++) {
        if (W.layout[i] !== S.ROCK) continue;
        const rx = S.slotMid(i) - 14, ry = S.BANK - ROCK.h + 1;
        blit(fb, ROCK, rx, ry, winter ? [GRAY[1], GRAY[2], GRAY[3], SNOW] : GRAY);
        for (let k = 0; k < hidden[i]; k++) {
          const ex = rx + 8 + k * 3, ey = S.BANK - 2 - (k & 1);
          fb.pset(ex, ey, ((this.frameNo + k * 5) % 23) ? YOU[3] : INK);
          fb.pset(ex + 1, ey, ((this.frameNo + k * 5) % 23) ? YOU[3] : INK);
        }
      }
      // creatures
      for (const gz of W.herd) if (gz.hidden < 0) this.drawGrazer(gz);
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
      if (winter && running) {
        for (let i = 0; i < 70; i++) {
          const x = (i * 97 + ((this.frameNo * (1 + (i & 1))) >> 1) * (i % 3 - 1)) % FB_W;
          const y = TANK_TOP + 30 + ((i * 53 + this.frameNo * (1 + (i % 2))) % (TANK_BOT - TANK_TOP - 30));
          const xx = (x + FB_W) % FB_W;
          if (y < g[xx] && y > this.railY + 40) fb.pset(xx, y, i % 4 ? SNOW : ICE);
        }
      }
      if (W.phase === 'run' && W.cur.kind === 'flood' && W.st < S.SEASON * 0.8) {
        for (let i = 0; i < 60; i++) {
          const x = (i * 131 + this.frameNo * 2) % FB_W;
          const y = TANK_TOP + ((i * 71 + this.frameNo * 9) % (TANK_BOT - TANK_TOP));
          if (y < Math.min(g[x], W.waterY) && y > this.railY + 40) { fb.pset(x, y, WATER[3]); fb.pset(x - 1, y - 1, WATER[2]); }
        }
      }
      // while a flood rises, it pours into the pools first
      if (running && flood && W.sw.drink && W.st < S.SEASON / 4) {
        for (let i = 0; i < S.SLOTS; i++) {
          if (W.layout[i] !== S.POOL) continue;
          const mx = S.slotMid(i);
          for (const ox of [-9, -3, 3, 9]) {
            const ph = (this.frameNo * 2 + ox * 3 + i * 5) & 7;
            for (let y = this.railY + 40 + ph; y < S.BANK; y += 8) { fb.pset(mx + ox, y, WATER[3]); fb.pset(mx + ox, y - 1, WATER[2]); }
          }
        }
      }
      // plants a pool waters rot under a flood: bubbles of rot rise off them
      if (running && flood && W.sw.water) {
        for (let c = 0; c < S.NC; c++) {
          if (!W.plants[c] || !W.wet[c] || !S.grows(S.cellKind(W, c))) continue;
          const ph = (this.frameNo + c * 7) % 24;
          if (ph >= 12 || (c % 3)) continue;
          const y = g[c * S.CELL + 2] - 2 - ph;
          if (y > W.waterY) fb.pset(c * S.CELL + 1 + (ph & 1), y, ph < 4 ? SOIL[3] : GRAY[2]);
        }
      }
      if (lay) this.drawOutlook(kind, this.nextKind());
      this.drawMarks();
      // the lid, with a lamp over each plot
      fb.rect(0, RAIL, FB_W, 1, GLASS[0]);
      fb.rect(0, RAIL + 1, FB_W, 1, INK);
      for (let i = 0; i < S.SLOTS; i++) {
        if (!this.lampOn(i)) continue;
        blit(fb, LAMP, S.slotMid(i) - 5, RAIL + 1, winter || dry ? [GRAY[1], GRAY[2], AMBER[1], AMBER[2]] : [GRAY[1], GRAY[2], AMBER[2], AMBER[3]]);
      }
      // the slots: notches along the floor's edge always; while laying out, each slot is framed
      for (let i = 1; i < S.SLOTS; i++) { const x = S.slotX(i); fb.pset(x, S.BANK + 4, SOIL[3]); fb.pset(x, S.BANK + 5, SOIL[3]); }
      if (lay) this.drawSlots();
      // the glass
      fb.rect(0, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[1]);
      fb.rect(1, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[0]);
      fb.rect(FB_W - 1, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[1]);
      fb.rect(FB_W - 2, TANK_TOP, 1, TANK_BOT - TANK_TOP + 1, GLASS[0]);
    }

    // While laying out: what the coming season will do, shown on the tank itself. Before a flood,
    // the line the water will rise to, and a bubble over every grazer whose legs are too short to
    // stand in it; before a winter, a flake over every grazer too small to keep warm.
    // The season after it shows too, fainter (a dim flake, a dim bubble, a sparse water line), so a
    // herd can be bred for a winter or a flood a season ahead.
    drawOutlook(kind, next) {
      const fb = this.fb, W = this.W;
      const floodLine = (dim) => {
        const fy = S.BANK - this.floodNow();
        for (let x = 2; x < FB_W - 2; x++) {
          if (W.ground[x] <= fy) continue;
          if (dim ? ((x + (this.frameNo >> 2)) % 8) === 0 : ((x + (this.frameNo >> 2)) % 4) < 2) fb.pset(x, fy, dim ? WATER[2] : WATER[3]);
          if (!dim) for (let y = fy + 2; y < W.ground[x]; y += 2) if (((x + y) & 3) === 0 && fb.px[y * FB_W + x] !== INK) fb.pset(x, y, WATER[1]);
        }
        blit(fb, WAVE, 4, fy - 9, dim ? WATER : [WATER[2], WATER[2], WATER[3], WATER[3]]);
        if (!dim) {
          // which legs stand in it: the shorter ones drown. Under it, the two numbers the layout
          // trades: how many of the herd drown, and how many food slots rot beside the pools.
          const fh = this.floodNow(), need = Math.max(0, Math.ceil((fh - 3) / 2));
          const t = need ? `LEGS ${need}+` : 'ALL STAND';
          fb.textShadow(t, 4, fy - 20, WATER[3]);
          const nd = W.herd.filter((gz) => S.reachOf(gz) < fh).length;
          let nr = 0, nf = 0;
          for (let i = 0; i < S.SLOTS; i++) if (S.grows(W.layout[i])) { nf++; if (W.sw.water && S.slotWet(W, i)) nr++; }
          fb.textShadow(`${nd} DROWN`, 4, fy - 29, nd ? WATER[3] : TEXT);
          if (W.sw.water) fb.textShadow(`${nr} OF ${nf} FOOD ROTS`, 4, fy - 38, nr ? SOIL[3] : TEXT);
        }
        // the flood fills the pools first: water pours down into each one from the line
        if (W.sw.drink) for (let i = 0; i < S.SLOTS; i++) {
          if (W.layout[i] !== S.POOL) continue;
          const mx = S.slotMid(i);
          for (const ox of [-9, -3, 3, 9]) {
            const ph = (this.frameNo + ox * 3 + i * 5) & 7;
            for (let y = fy + 1 + ph; y < S.BANK + 4; y += 8) { fb.pset(mx + ox, y, dim ? WATER[2] : WATER[3]); if (!dim) fb.pset(mx + ox, y - 1, WATER[2]); }
          }
        }
      };
      if (kind === 'flood' && W.sw.wade) floodLine(false);
      else if (next === 'flood' && W.sw.wade) floodLine(true);
      // the coming season's stalkers wait at the glass on the side they climb in from
      const side = [0, 0];
      for (const a of S.current(W).stalkers || []) {
        const k = a.from ? 1 : 0, w = 18;
        const x = a.from ? S.RIGHT - 16 - side[k] * w : S.LEFT + 2 + side[k] * w;
        side[k]++;
        this.lineIcon(fb, a, x, S.BANK - 8, !!a.from);
        const label = a.from ? `←${a.n}` : `${a.n}→`;
        fb.textShadow(label, x + (a.from ? -4 : 2), S.BANK - 30, HUNT[3]);
      }
      // over each plant slot, high on the tank where the plants and the herd don't cover it: what the
      // coming season does to it, twice the size, and beside it what the season after does, small
      {
        const my = S.BANK - 66;
        for (let i = 0; i < S.SLOTS; i++) {
          if (!S.grows(W.layout[i])) continue;
          const wet = S.slotWet(W, i), mx = S.slotMid(i);
          const mark = (k, big) => {
            if (k === 'drought' && W.sw.water) return wet ? [DROP, big ? [WATER[1], WATER[2], WATER[3], WATER[3]] : [WATER[0], WATER[1], WATER[2], WATER[2]]]
              : [DRY, big ? [SOIL[2], AMBER[1], AMBER[2], AMBER[3]] : [SOIL[1], SOIL[2], SOIL[3], SOIL[3]]];
            // a plot frosts over in a winter and grows nothing; pods keep growing
            if (k === 'winter' && W.layout[i] === S.PLOT && W.sw.cold) return [FLAKE, big ? [ICE, ICE, SNOW, SNOW] : [FROST[0], FROST[0], FROST[1], FROST[1]]];
            return null;
          };
          const a = mark(kind, true), b = kind !== next ? mark(next, false) : null;
          if (a) blitK(fb, a[0], mx - a[0].w - (b ? 4 : 0) + 0, my, a[1], 2);
          if (b) {
            const bx = a ? mx + a[0].w - 2 : mx - (b[0].w >> 1);
            blit(fb, b[0], bx, my + (a ? 7 : 4), b[1]);
          }
          if (a) {
            // a thin dotted line down to the slot, so the mark reads as belonging to it
            for (let y = my + a[0].h * 2 + 2; y < S.BANK - 20; y += 3) fb.pset(mx, y, a[0] === DROP ? WATER[2] : a[0] === DRY ? AMBER[1] : a[0] === FLAKE ? ICE : GRAY[2]);
          }
        }
      }
      const fh = this.floodNow();
      const drowns = (gz) => W.sw.wade && S.reachOf(gz) < fh;
      const freezes = (gz) => W.sw.cold && gz.size < S.COLD_SIZE;
      // the marks over the herd thin out over a crowd, so the count is a number at the glass:
      // the coming season's, and the season after's, dimmer
      {
        const ly = S.BANK - 112;
        const count = (k) => W.herd.filter(k === 'winter' ? freezes : drowns).length;
        if (kind === 'winter' && W.sw.cold) {
          blit(fb, FLAKE, 4, ly - 1, [ICE, ICE, SNOW, SNOW]);
          fb.textShadow(`SIZE ${S.COLD_SIZE}+ WARM`, 13, ly, ICE);
          const n = count('winter');
          fb.textShadow(`${n} COLD`, 13, ly + 9, n ? SNOW : TEXT);
        }
        if (kind !== next && (next === 'winter' && W.sw.cold || next === 'flood' && W.sw.wade)) {
          const n = count(next), y = kind === 'winter' ? ly + 20 : ly;
          fb.textShadow(next === 'winter' ? `NEXT WINTER: ${n} COLD` : `NEXT FLOOD: ${n} DROWN`, 4, y, DIM);
        }
      }
      // over a crowded herd one mark stands for the few around it, so they don't blur together
      const marked = [];
      for (const gz of W.herd) {
        const x = clamp(px(gz.x) + ((gz.id * 5) % 7) - 3, 2, FB_W - 3), foot = W.ground[clamp(px(gz.x), 0, 399)];
        const top = foot - (2 + gz.legs * 2) - (4 + (gz.size >> 1));
        if (!(kind === 'flood' && drowns(gz)) && !(kind === 'winter' && freezes(gz)) && !(next === 'flood' && drowns(gz)) && !(next === 'winter' && freezes(gz))) continue;
        if (marked.some(([mx, my]) => Math.abs(mx - x) < 7 && Math.abs(my - top) < 8)) continue;
        marked.push([x, top]);
        if (kind === 'flood' && drowns(gz)) blit(fb, BUBBLE, x - 3, top - 10, [WATER[2], WATER[2], WATER[3], WATER[3]]);
        else if (kind === 'winter' && freezes(gz)) blit(fb, FLAKE, x - 3, top - 10, [ICE, ICE, SNOW, SNOW]);
        else if (next === 'flood' && drowns(gz)) blit(fb, BUBBLE, x - 3, top - 10, [WATER[1], WATER[1], WATER[2], WATER[2]]);
        else if (next === 'winter' && freezes(gz)) blit(fb, FLAKE, x - 3, top - 10, [FROST[0], FROST[0], FROST[1], FROST[1]]);
      }
    }

    // A pod bush: a woody stem with hard pods on it, as many as the cell holds. Only a big mouth
    // cracks them. They keep through the frost; a drought browns them unless a pool waters them.
    drawPods(c, x, gy, b, winter, parched, soaked) {
      const fb = this.fb;
      if (soaked) parched = true;
      // a cane every other cell, as tall as a big body's head; its leaves at the top
      const h = 10 + Math.floor((b * 6) / S.PLANT_MAX) + (c % 3 === 0 ? 1 : 0);
      const stem = parched ? SOIL[2] : SOIL[3];
      const sx = x + 1 + ((c >> 1) & 1);
      if (c & 1) {
        for (let i = 1; i <= h - 3; i++) fb.pset(sx, gy - i, i < 3 ? SOIL[3] : stem);
        return;
      }
      for (let i = 1; i <= h; i++) fb.pset(sx, gy - i, i > h - 3 ? (parched ? SOIL[3] : PLANT[2]) : i < 3 ? SOIL[3] : stem);
      fb.pset(sx - 1, gy - h + 1, parched ? SOIL[3] : PLANT[1]); fb.pset(sx + 1, gy - h + 2, parched ? SOIL[3] : PLANT[1]);
      // hard pods hang off the top of the cane: one for every few plant units
      const pods = Math.min(3, b >> 2);
      const pod = soaked ? [GRAY[0], GRAY[1], GRAY[2]] : parched ? [SOIL[2], SOIL[3], AMBER[1]] : [AMBER[0], AMBER[2], AMBER[3]];
      for (let k = 0; k < pods; k++) {
        const py = gy - h + 2 + k * 3, left = (k & 1) === 0;
        const px0 = left ? sx - 3 : sx + 1;
        fb.pset(px0, py, INK); fb.pset(px0 + 1, py, pod[1]); fb.pset(px0 + 2, py, INK);
        fb.pset(px0, py + 1, pod[1]); fb.pset(px0 + 1, py + 1, pod[2]); fb.pset(px0 + 2, py + 1, pod[1]);
        fb.pset(px0 + 1, py + 2, pod[0]);
      }
      if (winter) { fb.pset(sx, gy - h - 1, SNOW); fb.pset(sx - 1, gy - h, SNOW); }
    }

    // Reeds in the deep middle of a pool: stems up out of the water, a brown head on each. Only a
    // grazer whose legs stand in that depth gets to them.
    drawReeds(c, x, gy, b, winter) {
      const fb = this.fb;
      const h = (gy - S.BANK) + 2 + Math.floor((b * 7) / S.PLANT_MAX);
      for (const [ox, k] of [[0, 0], [2, 1]]) {
        const hh = h - k * 2 - ((c + ox) % 3 === 0 ? 1 : 0);
        if (hh < 2) continue;
        for (let i = 1; i <= hh; i++) fb.pset(x + ox, gy - i, i > hh - 3 ? (winter ? FROST[1] : PLANT[3]) : PLANT[1 + (i & 1)]);
        if (b >= 6 && !k) {
          // the seed head
          const hy = gy - hh - 3;
          fb.pset(x + ox, hy, INK); fb.pset(x + ox, hy + 1, SOIL[3]); fb.pset(x + ox, hy + 2, SOIL[3]);
          fb.pset(x + ox + 1, hy + 1, SOIL[2]); fb.pset(x + ox + 1, hy + 2, SOIL[2]);
        }
      }
    }

    drawSlots() {
      const fb = this.fb, W = this.W;
      const hover = this.touch ? -1 : this.slotAt(this.mouse[0], this.mouse[1]);
      const y0 = S.BANK + 7, y1 = TANK_BOT - 2;
      const dry = S.current(W).kind === 'drought', flood = S.current(W).kind === 'flood';
      const next = this.nextKind();
      const fence = S.fenced(W);
      for (let i = 0; i < S.SLOTS; i++) {
        const x0 = S.slotX(i) + 1, x1 = S.slotX(i + 1) - 2;
        const changed = W.layout[i] !== W.start[i];
        const sel = i === hover || i === this.cursor;
        const teachHere = this.scenario === 0 && ((this.teach === 1 && i === TEACH_PLOT && W.layout[i] !== S.PLOT) || (this.teach === 4 && i === TEACH_POOL && W.layout[i] !== S.POOL));
        const c = sel ? AMBER[3] : teachHere ? (((this.frameNo >> 3) & 1) ? AMBER[3] : AMBER[1]) : changed ? AMBER[1] : UI2;
        for (let x = x0; x <= x1; x += 2) { fb.pset(x, y0, c); fb.pset(x, y1, c); }
        for (let y = y0; y <= y1; y += 2) { fb.pset(x0, y, c); fb.pset(x1, y, c); }
        // what's in the slot, named; where the pointer is, what the tool would make it, above
        const NAMES = ['BARE', 'PLOT', 'ROCK', 'POOL', 'PODS'];
        const name = W.layout[i] === S.EMPTY && !sel ? '' : NAMES[W.layout[i]];
        if (name) fb.text(name, S.slotMid(i) - (textWidth(name) >> 1), y0 + 15, sel ? TEXT : changed ? TEXT : DIM);
        if (sel && this.tool !== W.layout[i]) {
          const t = '→' + NAMES[this.tool];
          fb.text(t, S.slotMid(i) - (textWidth(t) >> 1), y0 + 5, AMBER[3]);
        }
        if (changed) { fb.rect(x1 - 4, y0 + 2, 3, 3, AMBER[2]); fb.pset(x1 - 3, y0 + 3, WHITE); }
        const grows = S.grows(W.layout[i]);
        // what the coming season does to the food in this slot, in a word
        const wet = S.slotWet(W, i);
        const fate = !grows ? null
          : flood && wet && W.sw.water ? ['ROTS', SOIL[3]]
          : dry && W.sw.water ? (wet ? ['WATERED', WATER[3]] : ['DRIES', AMBER[2]])
          : S.current(W).kind === 'winter' && W.layout[i] === S.PLOT && W.sw.cold ? ['FROSTS', ICE] : null;
        if (fate) {
          fb.text(fate[0], S.slotMid(i) - (textWidth(fate[0]) >> 1), y0 + 25, fate[1]);
        } else if (grows && fence[i] && W.sw.wade) {
          // food only long legs reach: across a pool from where the herd is, or the reeds in a pool
          const t = 'LEGS 4+';
          fb.text(t, S.slotMid(i) - (textWidth(t) >> 1), y0 + 25, WATER[3]);
        } else if (W.layout[i] === S.POOL && W.sw.reeds && W.sw.wade) {
          const t = 'LEGS 3+';
          fb.text(t, S.slotMid(i) - (textWidth(t) >> 1), y0 + 25, WATER[3]);
        }
      }
    }

    moving(c) {
      const last = this.lastX.get(c.id);
      this.lastX.set(c.id, c.x);
      return last !== undefined && last !== c.x;
    }
    drawGrazer(gz) {
      const fb = this.fb, W = this.W;
      const x = clamp(px(gz.x) + ((gz.id * 5) % 7) - 3, 2, FB_W - 3), foot = W.ground[clamp(px(gz.x), 0, 399)];
      // legs as long as the water it can stand in; body as wide as its size
      // hungry and scared off its food by a stalker: it cowers low, sweating
      const cower = gz.scared > 0 && !gz.eating && gz.e * 2 < S.maxE(gz) && !gz.drown;
      const legH = Math.max(2, 2 + gz.legs * 2 - (cower ? 3 : 0)), bw = 6 + gz.size * 2, bh = 4 + (gz.size >> 1);
      const by = foot - legH;
      const x0 = x - (bw >> 1);
      const walk = this.moving(gz) && (this.frameNo & 2);
      const hungry = gz.e * 4 < S.maxE(gz);
      const ramp = hungry ? [GRAY[0], GRAY[1], GRAY[2], GRAY[3]] : YOU;
      // in its last stretch of life, its back goes grey
      const old = gz.age > gz.life - 160;
      for (const [lx, lift] of [[x0 + 2, walk ? 1 : 0], [x0 + bw - 3, walk ? 0 : 1]]) {
        for (let y = by; y < foot - (lift ? 1 : 0); y++) { fb.pset(lx, y, ramp[1]); fb.pset(lx + 1, y, INK); }
        fb.pset(lx, foot - 1 - (lift ? 1 : 0), ramp[2]);
      }
      for (let yy = 0; yy < bh; yy++) {
        const y = by - bh + yy;
        const inset = (yy === 0 || yy === bh - 1) ? 1 : 0;
        for (let xx = inset; xx < bw - inset; xx++) {
          const edge = xx === inset || xx === bw - 1 - inset || yy === 0 || yy === bh - 1;
          fb.pset(x0 + xx, y, edge ? INK : yy === 1 ? (old && (xx & 1) ? GRAY[3] : ramp[3]) : yy >= bh - 2 ? ramp[1] : ramp[2]);
        }
      }
      // head on the side it faces, lowered while eating; a big body has a big mouth, which is what
      // cracks a pod
      const f = gz.dir > 0;
      const big = gz.size >= S.TALL_SIZE;
      const hw = big ? 6 : 4, hh = big ? 5 : 4;
      const hx = f ? x0 + bw - 2 : x0 - hw + 2;
      const hy = by - bh - 1 + (gz.eating ? 3 : 0) - (big ? 1 : 0);
      fb.rect(hx, hy, hw, hh, INK);
      fb.rect(hx + 1, hy + 1, hw - 2, hh - 2, ramp[2]);
      fb.pset(f ? hx + hw - 2 : hx + 1, hy + 1, WHITE);
      if (big) for (let i = 1; i < hw - 1; i++) fb.pset(hx + i, hy + hh - 2, (i & 1) ? WHITE : ramp[1]);
      if (gz.flee && !gz.eating) { fb.pset(x, by - bh - 4, ramp[3]); fb.pset(x, by - bh - 5, ramp[3]); }
      if (cower) {
        // a drop of sweat off the back of its head, and its eye wide on the danger
        const sx = f ? hx - 2 : hx + hw + 1, sy = hy + ((this.frameNo >> 2) % 3);
        fb.pset(sx, sy, WATER[3]); fb.pset(sx, sy + 1, WATER[2]);
        fb.pset(f ? hx + hw - 3 : hx + 2, hy + 1, WHITE);
      }
      if (gz.stretch && !gz.balk) {
        // pods overhead its little mouth can't crack: a pod over its head
        const py = by - bh - 8 + (((this.frameNo >> 2) & 1) ? 0 : 1);
        fb.rect(x - 2, py, 4, 3, INK);
        fb.rect(x - 1, py, 2, 2, AMBER[2]);
        fb.pset(x - 1, py, AMBER[3]);
      }
      if (gz.balk) {
        // food across water too deep for its legs: a little wave over its head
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
      const R = HUNT;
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
      for (let xx = 2; xx < bw - 2; xx += 3) fb.pset(x0 + xx, by - bh - 1, INK);
      // the head and its jaw: the jaw grows with the trait, and opens while hunting
      const f = s.dir > 0 ? 1 : -1;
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
      if (s.state === 'hunt') fb.textShadow('!', x - 2, hy - 11, HUNT[3]);
      else if (s.state === 'stun') fb.textShadow('*', x - 2, hy - 11, WHITE);
      else if (this.frameNo - (this.puzzled.get(s.id) ?? -99) < 30) fb.textShadow('?', x - 2, hy - 11, HUNT[2]);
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
        } else if (DEATH[m.kind]) {
          const [spr, ramp] = DEATH[m.kind];
          const y = m.y - 14 - (m.kind === 'drowned' ? rise * 2 : rise);
          blit(fb, spr, m.x - 3, y, m.red && m.kind === 'starved' ? [HUNT[0], HUNT[1], HUNT[2], HUNT[3]] : ramp);
          if (m.word && age < 36) {
            const w = m.text || DEATH_NAME[m.kind];
            fb.textShadow(w, clamp(m.x - (textWidth(w) >> 1), 4, FB_W - 4 - textWidth(w)), y - 10, ramp[3] === GRAY[3] ? TEXT : ramp[3]);
          }
        } else if (m.kind === 'block') {
          const c = age < 8 ? WHITE : GRAY[3];
          for (const [dx, dy] of [[-3, 0], [3, 0], [0, -3], [-2, -2], [2, -2], [-2, 2], [2, 2]]) fb.pset(m.x + dx, m.y - 8 + dy, c);
          if (age < 16 && m.word) fb.textShadow('TOO BIG', clamp(m.x - 20, 4, FB_W - 46), m.y - 22, c);
        } else if (m.kind === 'refuge') {
          const r = 2 + (age >> 2);
          for (let dx = -r; dx <= r; dx += 2) fb.pset(m.to !== undefined ? m.to + dx : m.x + dx, m.y, WATER[3]);
        } else if (m.kind === 'hide') {
          const r = 3 + age;
          for (const dx of [-r, r]) { fb.pset(m.x + dx, m.y + 4, GRAY[3]); fb.pset(m.x + dx, m.y + 3, GRAY[2]); }
        } else if (m.kind === 'word') {
          if (age > 4) fb.textShadow(m.text, clamp(m.x - (textWidth(m.text) >> 1), 4, FB_W - 4 - textWidth(m.text)), m.y - (age >> 3), WATER[3]);
        } else if (m.kind === 'rot') {
          if (age > 8) fb.textShadow('ROTTING', clamp(m.x - 20, 4, FB_W - 46), m.y - (age >> 3), SOIL[3]);
        } else if (m.kind === 'flood-shift') {
          // the flood line moved: an arrow on it, by the wave at the glass, and one at the slot
          const fy = S.BANK - this.floodNow();
          const c = (age >> 1) & 1 ? WATER[3] : WHITE;
          for (const ax of [7, m.x]) {
            // an arrowhead pointing the way the line moved, with a short shaft
            for (let k = 0; k < 4; k++) for (let dx = -k; dx <= k; dx++) fb.pset(ax + dx, m.up ? fy - 10 + k : fy - 3 - k, c);
            for (let k = 0; k < 4; k++) fb.pset(ax, m.up ? fy - 6 + k : fy - 10 + k, c);
          }
          if (age < 14) {
            const t = m.up ? 'FLOOD HIGHER' : 'FLOOD LOWER';
            // above the counts by the glass and the stalkers' labels, so it never prints over them
            fb.textShadow(t, clamp(m.x - (textWidth(t) >> 1), 4, FB_W - 4 - textWidth(t)), fy - 50, WATER[3]);
          }
        } else if (m.kind === 'placed') {
          const r = 6 + age * 3;
          for (let dx = -r; dx <= r; dx += 3) fb.pset(m.x + dx, m.y - 1 - (age >> 1), AMBER[3]);
        }
      }
    }

    // A stalker's open jaw, small: for the line on the SIZE chart.
    jawIcon(fb, x, y) {
      fb.pset(x, y, HUNT[3]); fb.pset(x + 1, y, HUNT[3]); fb.pset(x + 2, y, HUNT[3]);
      fb.pset(x, y + 1, WHITE); fb.pset(x + 2, y + 1, WHITE);
      fb.pset(x, y + 3, WHITE); fb.pset(x + 2, y + 3, WHITE);
      fb.pset(x, y + 4, HUNT[3]); fb.pset(x + 1, y + 4, HUNT[3]); fb.pset(x + 2, y + 4, HUNT[3]);
    }
    // A season's kind as a small icon.
    kindIcon(fb, kind, x, y) {
      if (kind === 'winter') blit(fb, FLAKE, x, y, [ICE, ICE, SNOW, SNOW]);
      else if (kind === 'flood') blit(fb, WAVE, x, y, [WATER[2], WATER[2], WATER[3], WATER[3]]);
      else if (kind === 'drought') blit(fb, SUN, x, y, [AMBER[1], AMBER[1], AMBER[2], AMBER[3]]);
      else blit(fb, LEAF, x, y, PLANT);
    }
    // A stalker line as a small figure: its legs as long as it wades, its jaw as big as it bites.
    lineIcon(fb, a, x, y, flip) {
      const legH = a.legs >= 4 ? 5 : 2, jaw = a.jaw >= 6 ? 5 : 2;
      const bx = x, by = y + 7 - legH;
      fb.rect(bx, by - 4, 9, 4, INK);
      fb.rect(bx + 1, by - 3, 7, 2, HUNT[2]);
      for (const lx of [bx + 1, bx + 3, bx + 5, bx + 7]) fb.rect(lx, by, 1, legH, HUNT[1]);
      const hx = flip ? bx - 3 : bx + 8;
      fb.rect(hx, by - 6, 4, 4, INK);
      fb.rect(hx + 1, by - 5, 2, 2, HUNT[2]);
      for (let i = 0; i < jaw; i++) { const jx = flip ? hx + 2 - i : hx + 1 + i; fb.pset(jx, by - 2, i & 1 ? WHITE : HUNT[3]); fb.pset(jx, by - 1, INK); }
      return 9 + 3 + jaw;
    }
    // The forecast: every season of the scenario, the one being laid out or played framed.
    drawForecast(x0, y0, card) {
      const fb = this.fb, W = this.W, def = W.def;
      const n = def.seasons.length, bw = 64, bh = 30;
      const now = W.over ? -1 : W.season;
      for (let i = 0; i < n; i++) {
        const s = def.seasons[i];
        const x = x0 + i * (bw + 4), y = y0;
        const past = i < now && !card;
        const cur = i === now && !card;
        fb.rect(x, y, bw, bh, UI0);
        fb.frame(x, y, bw, bh, cur ? AMBER[3] : past ? UI1 : UI2);
        if (cur && this.teach === 4 && this.scenario === 0 && ((this.frameNo >> 3) & 1)) fb.frame(x - 1, y - 1, bw + 2, bh + 2, AMBER[2]);
        fb.text(String(i + 1), x + 3, y + 3, past ? UI2 : cur ? AMBER[3] : DIM);
        this.kindIcon(fb, s.kind, x + 11, y + 3);
        const kname = KIND_NAME[s.kind];
        fb.text(kname, x + 20, y + 3, past ? UI2 : cur ? TEXT : DIM);
        // each stalker line once: its figure, how many, and the side they come in from
        let sx = x + 3;
        for (const a of s.stalkers || []) {
          if (past) break;
          sx += this.lineIcon(fb, a, sx + (a.from ? 3 : 0), y + 15, !!a.from) - 1;
          fb.text(String(a.n), sx, y + 18, TEXT);
          sx += 6;
          fb.text(a.from ? '←' : '→', sx, y + 18, HUNT[3]);
          sx += 8;
        }
        if (cur && W.phase === 'run') {
          // the season's progress along the bottom of its box
          const p = Math.floor(((bw - 4) * W.st) / S.SEASON);
          fb.rect(x + 2, y + bh - 3, bw - 4, 1, UI1);
          fb.rect(x + 2, y + bh - 3, p, 1, AMBER[2]);
        }
      }
      // the goal beside it
      if (!card) {
        const gx = x0 + n * (bw + 4) + 4;
        fb.text('KEEP', gx, y0 + 5, DIM);
        fb.text(String(def.target), gx + 28, y0 + 5, TEXT);
        fb.text('AT END', gx, y0 + 16, DIM);
      }
    }

    // The guided first season: words name the controls only.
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
      const arrowAt = (i) => {
        const x = S.slotMid(i), y = S.BANK + 10 + bob;
        for (let k = 0; k < 5; k++) { fb.pset(x - 4 + k, y - 18 + k, AMBER[3]); fb.pset(x + 4 - k, y - 18 + k, AMBER[3]); }
      };
      const ty = this.railY + 50;
      const verb = this.touch ? 'TAP' : 'CLICK';
      if (this.teach === 1) {
        if (W.layout[TEACH_PLOT] !== S.PLOT) arrowAt(TEACH_PLOT);
        label(this.tool === S.PLOT ? `${verb} A SLOT` : `${verb} PLOT, THEN A SLOT`, 200, ty, TEXT);
      } else if (this.teach === 2 || this.teach === 5) {
        label(this.touch ? 'TAP GO: START THE SEASON' : 'ENTER OR GO: START THE SEASON', 200, ty, TEXT);
      } else if (this.teach === 4) {
        if (W.layout[TEACH_POOL] !== S.POOL) arrowAt(TEACH_POOL);
        label(this.tool === S.POOL ? `${verb} A SLOT` : `${verb} POOL, THEN A SLOT`, 200, ty, TEXT);
      }
    }

    drawBudget(fb, x, y) {
      const W = this.W, used = S.changes(W);
      const shake = this.frameNo - (this.nope ?? -99) < 6 ? ((this.frameNo & 1) ? 1 : -1) : 0;
      fb.text('CHANGES', x + shake, y, DIM);
      // the first layout of a scenario is free
      if (S.budget(W) > S.CHANGES) { fb.text('ANY', x + textWidth('CHANGES') + 4, y, AMBER[3]); return; }
      for (let k = 0; k < S.CHANGES; k++) {
        const bx = x + shake + textWidth('CHANGES') + 4 + k * 7;
        fb.rect(bx, y, 5, 7, INK);
        fb.rect(bx + 1, y + 1, 3, 5, k < S.CHANGES - used ? AMBER[2] : UI1);
      }
    }

    drawHud() {
      const fb = this.fb, W = this.W;
      fb.rect(0, 0, FB_W, 13, UI0);
      fb.rect(0, 13, FB_W, 1, UI1);
      const left = `${this.scenario + 1}/${S.SCENARIOS.length} ${W.def.name}`;
      fb.textShadow(left, 4, 3, DIM);
      const ns = W.def.seasons.length;
      const season = W.over ? 'OVER' : `SEASON ${W.season + 1}/${ns}`;
      fb.textShadow(season, 4 + textWidth(left) + 10, 3, TEXT);
      if (this.layingOut() && !this.phone) this.drawBudget(fb, 4 + textWidth(left) + 10 + textWidth(season) + 12, 3);
      const herd = `${W.herd.length}`;
      const rx = FB_W - 4 - textWidth(herd);
      fb.textShadow(herd, rx, 3, W.herd.length >= W.def.target ? YOU[3] : HUNT[3]);
      blit(fb, HERD_ICON, rx - 11, 2, YOU);
      // the bottom bar
      fb.rect(0, 280, FB_W, 20, UI0);
      fb.rect(0, 280, FB_W, 1, UI1);
      const hover = this.touch ? null : this.buttonAt(this.mouse[0], this.mouse[1]);
      const flash = ((this.frameNo >> 3) & 1) === 0;
      for (const b of this.buttons()) {
        const fill = b.on ? UI3 : b.hot ? 12 : hover && hover.id === b.id ? UI2 : UI1;
        fb.bevel(b.x, b.y, b.w, b.h, fill, b.on ? 12 : UI2, INK);
        if (flash && this.teachButton() === b.id) fb.frame(b.x - 1, b.y - 1, b.w + 2, b.h + 2, AMBER[3]);
        fb.text(b.label, b.x + 4, b.y + 3, b.on || b.hot ? WHITE : TEXT);
      }
      if (this.paused && !this.card) fb.textCenter('PAUSED', FB_W >> 1, 120 + this.cut, AMBER[3]);
    }

    // What the season being laid out or played does to which bodies: a stalker's jaw over the
    // sizes it can eat, the cold over the sizes it freezes, a flood over the legs it drowns; a
    // rock over the sizes that fit under it, a pool over the legs that can stand in it.
    dangers() {
      const W = this.W;
      const s = W.over ? null : W.def.seasons[W.season];
      const d = { jaw: -1, stalkLegs: -1, cold: false, flood: false };
      if (s) {
        for (const a of s.stalkers || []) { d.jaw = Math.max(d.jaw, a.jaw); d.stalkLegs = Math.max(d.stalkLegs, a.legs); }
        d.cold = s.kind === 'winter';
        d.flood = s.kind === 'flood';
      }
      for (const st of W.stalkers) { d.jaw = Math.max(d.jaw, st.jaw); d.stalkLegs = Math.max(d.stalkLegs, st.legs); }
      if (!W.sw.jaw) d.jaw = d.jaw >= 0 ? S.MAXT : -1;
      d.rock = W.layout.includes(S.ROCK);
      d.pods = W.layout.includes(S.TALL);
      d.pool = W.layout.includes(S.POOL);
      return d;
    }
    drawPanel() {
      const fb = this.fb, W = this.W;
      const y0 = 258;
      fb.rect(0, y0, FB_W, 22, UI0);
      fb.rect(0, y0, FB_W, 1, UI1);
      const tr = S.traits(W);
      const D = this.dangers();
      const legsFor = (reach) => Math.max(0, Math.ceil((reach - 3) / 2));
      const hist = (label, x, counts, danger, marks) => {
        fb.text(label, x, y0 + 4, DIM);
        const bx = x + textWidth(label) + 4;
        const max = Math.max(4, ...counts);
        for (let v = 0; v <= S.MAXT; v++) {
          const h = counts[v] ? Math.max(1, Math.round((counts[v] * 12) / max)) : 0;
          const xx = bx + v * 5;
          fb.rect(xx, y0 + 18, 4, 1, UI1);
          const k = danger(v);
          if (h) {
            const body = k === 'red' ? HUNT[1] : k === 'ice' ? WATER[1] : k === 'sink' ? WATER[2] : YOU[2];
            const cap = k === 'red' ? HUNT[3] : k === 'ice' ? ICE : k === 'sink' ? WATER[3] : YOU[3];
            fb.rect(xx, y0 + 18 - h, 4, h, body);
            fb.rect(xx, y0 + 18 - h, 4, 1, cap);
          }
        }
        // marks under the columns: [from, to, colour]
        for (const [a, b, c] of marks) fb.rect(bx + a * 5, y0 + 20, (b - a + 1) * 5 - 1, 1, c);
        return bx + (S.MAXT + 1) * 5;
      };
      const sizeMarks = [], legMarks = [];
      if (D.pool && W.sw.wade) legMarks.push([legsFor(W.sw.reeds ? S.REED_D : S.POOL_D + 1), S.MAXT, WATER[3]]);
      // pods on the floor: a mark under the sizes whose mouths crack them
      if (D.pods && W.sw.reach) sizeMarks.push([S.TALL_SIZE, S.MAXT, AMBER[2]]);
      // the season after this one, ahead of time: the sizes its cold freezes, the legs its flood drowns
      const next = this.nextKind();
      if (next === 'winter' && !D.cold && W.sw.cold) sizeMarks.push([0, S.COLD_SIZE - 1, ICE]);
      if (next === 'flood' && !D.flood && W.sw.wade) legMarks.push([0, legsFor(this.floodNow()) - 1, WATER[2]]);
      const sizeX = 4 + textWidth('SIZE') + 4;
      let x = hist('SIZE', 4, tr.size, (v) => (D.jaw >= 0 && v <= D.jaw ? 'red' : D.cold && W.sw.cold && v < S.COLD_SIZE ? 'ice' : ''), sizeMarks);
      if (D.jaw >= 0 && D.jaw < S.MAXT) {
        // the stalkers' jaw as a line across the chart: everything left of it fits in their mouths
        const jx = sizeX + (D.jaw + 1) * 5 - 1;
        for (let y = y0 + 2; y <= y0 + 19; y += 2) fb.pset(jx, y, HUNT[3]);
        this.jawIcon(fb, jx + 1, y0 + 1);
      }
      const legsX = x + 8 + textWidth('LEGS') + 4;
      x = hist('LEGS', x + 8, tr.legs, (v) => (D.flood && W.sw.wade && 3 + 2 * v < this.floodNow() ? 'sink' : ''), legMarks);
      if (D.flood && W.sw.wade) {
        // the flood as a line across the chart: every leg left of it is too short to stand in it
        const fx = legsX + legsFor(this.floodNow()) * 5 - 1;
        for (let y = y0 + 2; y <= y0 + 19; y += 2) fb.pset(fx, y, WATER[3]);
        blit(fb, WAVE, fx + 1, y0 - 1, [WATER[2], WATER[2], WATER[3], WATER[3]]);
      }
      // deaths this season, by cause
      x += 10;
      const d = W.seasonDeaths;
      for (const k of CAUSES) {
        const [spr, ramp] = DEATH[k], n = d[k];
        blit(fb, spr, x, y0 + 7, ramp);
        const s = String(n);
        fb.text(s, x + 9, y0 + 7, n ? TEXT : UI2);
        x += 11 + textWidth(s) + 5;
      }
      const gen = `GEN ${W.maxGen}`;
      fb.text(gen, FB_W - 4 - textWidth(gen), y0 + 7, DIM);
    }

    panel(x, y, w, h) {
      // dim the tank behind a card, but not the forecast boxes, whose small text the dither garbles
      const top = this.railY + 46;
      this.fb.dither(0, top, FB_W, 258 - top, INK);
      this.fb.bevel(x, y, w, h, UI0, UI2, UI1);
    }
    // Deaths by cause in a row; with `names`, each cause's name under it.
    deathRow(d, x, y, step, names, afraid = 0) {
      const fb = this.fb;
      for (const k of CAUSES) {
        const [spr, ramp] = DEATH[k], n = d[k];
        blit(fb, spr, x, y + 1, ramp);
        fb.text(String(n), x + 9, y, n ? TEXT : UI2);
        if (names) {
          // most of the season's starved were kept off the food by stalkers: say so
          const scared = k === 'starved' && n && afraid * 2 >= n;
          const w = scared ? 'AFRAID' : DEATH_NAME[k], cx = x + 8;
          // a drop of sweat beside the skull: these starved because a stalker kept them off the food
          if (scared) { fb.pset(x - 2, y + 2, WATER[3]); fb.pset(x - 2, y + 3, WATER[2]); fb.pset(x - 3, y + 3, WATER[2]); }
          fb.text(w, cx - (textWidth(w) >> 1), y + 11, n ? DIM : UI2);
        }
        x += step;
      }
    }
    drawCard() {
      const fb = this.fb, W = this.W, c = this.card;
      const cx = FB_W >> 1;
      const cy = 70 + (this.cut >> 1);
      const hint = this.touch ? 'TAP TO GO ON' : 'CLICK OR ENTER';
      if (c.kind === 'scenario') {
        const n = W.def.seasons.length;
        const bw = n * 68 + 20;
        this.panel(Math.min(70, cx - (bw >> 1)), cy, Math.max(260, bw), 110);
        fb.textCenter(this.scenario === 0 ? 'SELECTION' : `${this.scenario + 1}/${S.SCENARIOS.length}`, cx, cy + 10, this.scenario === 0 ? YOU[3] : DIM);
        fb.textCenter(W.def.name, cx, cy + 24, TEXT);
        fb.textCenter(`KEEP ${W.def.target} ALIVE TO THE END`, cx, cy + 38, AMBER[3]);
        this.drawForecast(cx - ((n * 68 - 4) >> 1), cy + 52, true);
        fb.textCenter(this.touch ? 'TAP TO START' : 'CLICK OR ENTER TO START', cx, cy + 94, DIM);
        return;
      }
      if (c.kind === 'season') {
        const h = W.history[W.history.length - 1];
        this.panel(74, cy + 10, 252, 94);
        fb.textCenter(`END OF SEASON ${h.season + 1}`, cx, cy + 20, TEXT);
        fb.textCenter(`${h.start.n} → ${h.n} ALIVE   ${h.born} BORN`, cx, cy + 34, h.n >= h.start.n ? YOU[3] : HUNT[3]);
        this.deathRow(h.deaths, 94, cy + 48, 44, true, h.afraid || 0);
        const f = (v) => v.toFixed(1);
        fb.text('SIZE', 108, cy + 74, DIM); fb.text(`${f(h.start.size)} → ${f(h.size)}`, 136, cy + 74, TEXT);
        fb.text('LEGS', 210, cy + 74, DIM); fb.text(`${f(h.start.legs)} → ${f(h.legs)}`, 238, cy + 74, TEXT);
        fb.textCenter(hint, cx, cy + 88, DIM);
        return;
      }
      if (c.kind === 'result') {
        const ok = W.over === 'win';
        this.panel(60, 82, 280, 140);
        const head = ok ? 'THE LINE LIVES' : W.why === 'extinct' ? 'THE LINE IS GONE' : 'TOO FEW LEFT';
        fb.textCenter(head, cx, 92, ok ? YOU[3] : HUNT[3]);
        fb.textCenter(`${W.herd.length} ALIVE, ${W.def.target} NEEDED   GEN ${W.maxGen}`, cx, 106, TEXT);
        // each season: its icon, how many came through, and what killed the rest
        let y = 120;
        for (const h of W.history) {
          this.kindIcon(fb, h.kind, 74, y);
          fb.text(`${h.start.n}→${h.n}`, 86, y, h.n >= h.start.n ? TEXT : HUNT[3]);
          this.deathRow(h.deaths, 140, y, 39);
          y += 10;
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
          fb.text(`${r.herd}/${r.target}`, 250, y, DIM);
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
      // each level's best try: a win over a loss, then the most alive
      const better = (r, o) => !o || (r.outcome === 'win') > (o.outcome === 'win') || ((r.outcome === 'win') === (o.outcome === 'win') && r.herd > o.herd);
      for (const r of this.results) if (better(r, by.get(r.scenario))) by.set(r.scenario, r);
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
      pause: () => { if (!g.card && !g.feedback && g.W.phase === 'run') g.paused = true; },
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
