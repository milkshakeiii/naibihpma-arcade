// Creature Fitter playtest: the screens around the engine. An indexed framebuffer drawn in the
// DOS rules (palette & 0xFC, 5x7 font, exact integer scale, scanlines), at 15 FPS.
const CreatureFitter = (() => {
  'use strict';
  const D = CF_DATA, E = CF_ENGINE, TM = CF_TEAMS;
  const T = 12;            // pixels per map tile
  const STEPS = 2;         // simulation ticks per frame at 1x (30 per second, drawn at 15)

  // ---- palette -------------------------------------------------------------------------------
  const INK = 1, BG = 2, WHITE = 3, TEXT = 4, DIM = 5, YELLOW = 6, RED = 7, GREEN = 8, UI0 = 9, UI1 = 10, UI2 = 11;
  const BLUE = 12, BLUE_D = 13, REDT = 14, REDT_D = 15;
  const FLOOR = [16, 17, 18, 19], WALL = [20, 21, 22, 23];
  const EL = { fire: 24, cold: 25, lightning: 26, acid: 27, poison: 28, piercing: 29, bludgeoning: 30, slashing: 31 };
  const MANA = 32, HEAT = 33, HEAT_D = 34, HP = 35, HOLD = 36, CORPSE = 37, CORPSE_D = 38, SPELLED = 39;
  const STONE = [62, 63, 64], PANEL = 65, PANEL_HI = 66;
  const HEX = {
    0: '000000', 1: '101014', 2: '14181f', 3: 'fcfcfc', 4: 'd8d8c8', 5: '7c8490', 6: 'f8d038', 7: 'e04030', 8: '58c048',
    9: '242c3c', 10: '3c4c68', 11: '5c74a0', 12: '4c8cf4', 13: '24509c', 14: 'f05848', 15: '9c2820',
    16: '2c3824', 17: '34422a', 18: '3c4a30', 19: '242e1e', 20: '4c4c58', 21: '646474', 22: '8c8c9c', 23: '2c2c36',
    24: 'f88820', 25: 'a0e0f8', 26: 'f8f070', 27: '90e030', 28: 'a850c8', 29: 'e8e8e8', 30: 'b08860', 31: 'd0d0e0',
    32: '3c7cf8', 33: 'f86018', 34: '7c2808', 35: '48c040', 36: 'c070f0', 37: '545454', 38: '383838', 39: '6080c0',
    40: 'e07028', 41: '9c4418', 42: 'f8a464', 43: '8c7040', 44: '5c4828', 45: 'b8a068', 46: 'f0a0b8', 47: 'b86078',
    48: 'f8d0dc', 49: '30303c', 50: '18181c', 51: 'f8c820', 52: '50b040', 53: '2c7024', 54: 'a4e070', 55: 'e4d8cc',
    56: 'b0a090', 57: 'f8f0ec', 58: '706078', 59: '483c50', 60: '9c8ca4', 62: '8890a0', 63: 'b0b8c8', 64: '545a68',
    65: '1c2230', 66: '2c3446',
  };
  const PAL = new Uint32Array(256);
  for (const k in HEX) PAL[+k] = (parseInt(HEX[k], 16) & 0xfcfcfc) >>> 0;
  const ART = typeof CF_ART !== 'undefined' ? CF_ART : null;
  if (ART) for (const k in ART.palette) PAL[+k] = (parseInt(ART.palette[k], 16) & 0xfcfcfc) >>> 0;
  const lum = (i) => { const c = PAL[i]; return 0.3 * ((c >> 16) & 255) + 0.59 * ((c >> 8) & 255) + 0.11 * (c & 255); };
  const teamCol = (t) => (t === 0 ? BLUE : REDT), teamDark = (t) => (t === 0 ? BLUE_D : REDT_D);

  // ---- the 5x7 font (Worldspan's) and a 3x5 one for damage numbers ----------------------------
  const GLYPHS = {
    A: [14, 17, 17, 31, 17, 17, 17], B: [30, 17, 17, 30, 17, 17, 30], C: [14, 17, 16, 16, 16, 17, 14], D: [28, 18, 17, 17, 17, 18, 28],
    E: [31, 16, 16, 30, 16, 16, 31], F: [31, 16, 16, 30, 16, 16, 16], G: [14, 17, 16, 23, 17, 17, 14], H: [17, 17, 17, 31, 17, 17, 17],
    I: [14, 4, 4, 4, 4, 4, 14], J: [7, 2, 2, 2, 18, 18, 12], K: [17, 18, 20, 24, 20, 18, 17], L: [16, 16, 16, 16, 16, 16, 31],
    M: [17, 27, 21, 21, 17, 17, 17], N: [17, 25, 21, 19, 17, 17, 17], O: [14, 17, 17, 17, 17, 17, 14], P: [30, 17, 17, 30, 16, 16, 16],
    Q: [14, 17, 17, 17, 21, 18, 13], R: [30, 17, 17, 30, 20, 18, 17], S: [15, 16, 16, 14, 1, 1, 30], T: [31, 4, 4, 4, 4, 4, 4],
    U: [17, 17, 17, 17, 17, 17, 14], V: [17, 17, 17, 17, 10, 10, 4], W: [17, 17, 17, 21, 21, 27, 17], X: [17, 17, 10, 4, 10, 17, 17],
    Y: [17, 17, 10, 4, 4, 4, 4], Z: [31, 1, 2, 4, 8, 16, 31],
    0: [14, 17, 19, 21, 25, 17, 14], 1: [4, 12, 4, 4, 4, 4, 14], 2: [14, 17, 1, 6, 8, 16, 31], 3: [14, 17, 1, 6, 1, 17, 14],
    4: [2, 6, 10, 18, 31, 2, 2], 5: [31, 16, 30, 1, 1, 17, 14], 6: [7, 8, 16, 30, 17, 17, 14], 7: [31, 1, 2, 4, 8, 8, 8],
    8: [14, 17, 17, 14, 17, 17, 14], 9: [14, 17, 17, 15, 1, 2, 28],
    ':': [0, 12, 12, 0, 12, 12, 0], '.': [0, 0, 0, 0, 0, 12, 12], ',': [0, 0, 0, 0, 12, 4, 8], '!': [4, 4, 4, 4, 4, 0, 4],
    '-': [0, 0, 0, 31, 0, 0, 0], '+': [0, 4, 4, 31, 4, 4, 0], '/': [1, 2, 2, 4, 8, 8, 16], "'": [4, 4, 8, 0, 0, 0, 0],
    '?': [14, 17, 1, 6, 4, 0, 4], '(': [2, 4, 8, 8, 8, 4, 2], ')': [8, 4, 2, 2, 2, 4, 8], '>': [8, 4, 2, 1, 2, 4, 8],
    '<': [2, 4, 8, 16, 8, 4, 2], '=': [0, 0, 31, 0, 31, 0, 0], '%': [24, 25, 2, 4, 8, 19, 3], '"': [10, 10, 0, 0, 0, 0, 0],
    ';': [0, 12, 12, 0, 12, 4, 8], '|': [4, 4, 4, 4, 4, 4, 4], '_': [0, 0, 0, 0, 0, 0, 31], '#': [10, 10, 31, 10, 31, 10, 10],
    '*': [0, 4, 21, 14, 21, 4, 0], '[': [14, 8, 8, 8, 8, 8, 14], ']': [14, 2, 2, 2, 2, 2, 14], '&': [12, 18, 20, 8, 21, 18, 13],
  };
  const DIG5 = [
    [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 3, 1, 7], [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
  ];
  const TINY = { M: [5, 7, 7, 5, 5], I: [7, 2, 2, 2, 7], S: [7, 4, 7, 1, 7], L: [4, 4, 4, 4, 7] };
  const textW = (s, sc = 1) => Math.max(0, [...String(s)].length * 6 - 1) * sc;

  class Fb {
    constructor(w, h) { this.w = w; this.h = h; this.px = new Uint8Array(w * h); }
    pset(x, y, c) { if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.px[y * this.w + x] = c; }
    rect(x, y, w, h, c) {
      const x0 = Math.max(x, 0), x1 = Math.min(x + w, this.w);
      if (x1 <= x0) return;
      for (let py = Math.max(y, 0); py < Math.min(y + h, this.h); py++) this.px.fill(c, py * this.w + x0, py * this.w + x1);
    }
    frame(x, y, w, h, c) { this.rect(x, y, w, 1, c); this.rect(x, y + h - 1, w, 1, c); this.rect(x, y, 1, h, c); this.rect(x + w - 1, y, 1, h, c); }
    dither(x, y, w, h, c, phase = 0) {
      for (let j = Math.max(0, y); j < Math.min(this.h, y + h); j++) for (let i = Math.max(0, x); i < Math.min(this.w, x + w); i++) if (((i + j + phase) & 1) === 0) this.px[j * this.w + i] = c;
    }
    bevel(x, y, w, h, fill, hi, lo) {
      this.rect(x, y, w, h, INK); this.rect(x + 1, y + 1, w - 2, h - 2, fill);
      this.rect(x + 1, y + 1, w - 2, 1, hi); this.rect(x + 1, y + 1, 1, h - 2, hi);
      this.rect(x + 1, y + h - 2, w - 2, 1, lo); this.rect(x + w - 2, y + 1, 1, h - 2, lo);
    }
    line(x0, y0, x1, y1, c, gap = 1, phase = 0) {
      const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
      let x = x0, y = y0, err = dx + dy, k = phase;
      for (;;) {
        if (k++ % gap === 0) this.pset(x, y, c);
        if (x === x1 && y === y1) break;
        const e2 = 2 * err;
        if (e2 >= dy) { err += dy; x += sx; }
        if (e2 <= dx) { err += dx; y += sy; }
      }
    }
    text(s, x, y, c, sc = 1) {
      let cx = x;
      for (const ch of String(s).toUpperCase()) {
        const g = GLYPHS[ch];
        if (g) for (let r = 0; r < 7; r++) for (let b = 0; b < 5; b++) if (g[r] & (16 >> b)) this.rect(cx + b * sc, y + r * sc, sc, sc, c);
        cx += 6 * sc;
      }
    }
    textS(s, x, y, c, sc = 1) { this.text(s, x + sc, y + sc, INK, sc); this.text(s, x, y, c, sc); }
    textC(s, cx, y, c, sc = 1) { this.textS(s, cx - (textW(s, sc) >> 1), y, c, sc); }
    num(v, x, y, c) {
      for (const ch of String(v)) {
        const g = TINY[ch] || DIG5[+ch];
        if (g) for (let r = 0; r < 5; r++) for (let b = 0; b < 3; b++) if (g[r] & (4 >> b)) { this.pset(x + b + 1, y + r + 1, INK); this.pset(x + b, y + r, c); }
        x += 4;
      }
    }
    blit(s, x, y, flip, map) {
      for (let j = 0; j < s.h; j++) for (let i = 0; i < s.w; i++) {
        const c = s.px[j * s.w + (flip ? s.w - 1 - i : i)];
        if (c) this.pset(x + i, y + j, map ? map[c] : c);
      }
    }
    present(out32, n, lines) {
      const W = this.w * n;
      const lut = new Uint32Array(256), dim = new Uint32Array(256);
      const d = (v) => ((v * 200) >> 8) & 0xfc;
      for (let i = 0; i < 256; i++) {
        const c = PAL[i], r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
        lut[i] = ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
        dim[i] = ((255 << 24) | (d(b) << 16) | (d(g) << 8) | d(r)) >>> 0;
      }
      const sl = lines && n >= 2;
      for (let y = 0; y < this.h; y++) {
        const row0 = y * n * W, src = y * this.w;
        for (let x = 0; x < this.w; x++) { const c = lut[this.px[src + x]], o = row0 + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; }
        const full = sl ? n - 1 : n;
        for (let s = 1; s < full; s++) out32.copyWithin(row0 + s * W, row0, row0 + W);
        if (sl) { const last = row0 + (n - 1) * W; for (let x = 0; x < this.w; x++) { const c = dim[this.px[src + x]], o = last + x * n; for (let k = 0; k < n; k++) out32[o + k] = c; } }
      }
    }
  }

  // ---- sprites: drawn from shapes, shaded from above, outlined in ink --------------------------
  // Each species is drawn top-down facing right in a 12-unit box scaled to its footprint.
  const SPEC_COL = {
    newt: [40, 42, 41], toad: [43, 45, 44], axolotl: [46, 48, 47], salamander: [49, 49, 50],
    frog: [52, 54, 53], olm: [55, 57, 56], caecilian: [58, 60, 59],
  };
  function shaper(n) {
    const g = new Uint8Array(n * n), k = n / 12;
    const P = {
      g, n, k,
      set(x, y, c) { if (x >= 0 && y >= 0 && x < n && y < n) g[y * n + x] = c; },
      ell(cx, cy, rx, ry, c) {
        const X = cx * k, Y = cy * k, RX = Math.max(0.6, rx * k), RY = Math.max(0.6, ry * k);
        for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (((x + 0.5 - X) / RX) ** 2 + ((y + 0.5 - Y) / RY) ** 2 <= 1) g[y * n + x] = c;
      },
      seg(x0, y0, x1, y1, r0, r1, c) {
        const steps = Math.ceil(Math.hypot(x1 - x0, y1 - y0) * k * 2) + 1;
        for (let s = 0; s <= steps; s++) { const t = s / steps; P.ell(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r0 + (r1 - r0) * t, r0 + (r1 - r0) * t, c); }
      },
      dot(x, y, c) { P.set(Math.floor(x * k), Math.floor(y * k), c); },
    };
    return P;
  }
  function finish(P, base, light, dark) {
    const { g, n } = P;
    const at = (x, y) => (x < 0 || y < 0 || x >= n || y >= n ? 0 : g[y * n + x]);
    const out = g.slice();
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      if (g[y * n + x] !== base) continue;
      if (!at(x, y - 1) || !at(x - 1, y)) out[y * n + x] = light;
      else if (!at(x, y + 1) || !at(x + 1, y)) out[y * n + x] = dark;
    }
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      if (out[y * n + x]) continue;
      if (at(x - 1, y) || at(x + 1, y) || at(x, y - 1) || at(x, y + 1)) out[y * n + x] = INK;
    }
    return { w: n, h: n, px: out };
  }
  const DRAW = {
    newt(P, [b, l, d]) {
      P.seg(1.2, 6.6, 4.5, 6, 0.55, 0.9, b); P.ell(6.2, 6, 2.6, 1.7, b); P.ell(9.3, 6, 1.7, 1.45, b);
      for (const [x, y] of [[5, 3.8], [5, 8.2], [7.7, 4], [7.7, 8]]) P.ell(x, y, 0.7, 0.8, b);
      P.dot(6, 6, d); P.dot(7.2, 5.3, d); P.dot(10, 5.1, INK); P.dot(10, 6.6, INK);
    },
    toad(P, [b, l, d]) {
      P.ell(3, 2.8, 1.7, 1.2, b); P.ell(3, 9.2, 1.7, 1.2, b); P.ell(8.6, 2.7, 1, 0.8, b); P.ell(8.6, 9.3, 1, 0.8, b);
      P.ell(5.8, 6, 4.2, 3.9, b); P.ell(8.7, 6, 2.4, 2.9, b);
      for (const [x, y] of [[4, 4.5], [5.5, 7.5], [3.5, 7], [6.5, 4], [5, 5.8], [7, 8.3]]) P.ell(x, y, 0.45, 0.45, d);
      P.ell(9.6, 4.4, 0.8, 0.8, 6); P.ell(9.6, 7.6, 0.8, 0.8, 6); P.dot(9.9, 4.4, INK); P.dot(9.9, 7.6, INK);
    },
    axolotl(P, [b, l, d]) {
      P.seg(1, 6, 4.2, 6, 0.9, 1.1, l); P.ell(6.1, 6, 2.4, 1.5, b); P.ell(9, 6, 2, 1.8, b);
      P.dot(8.4, 3.4, d); P.dot(9.2, 3, d); P.dot(10, 3.4, d); P.dot(8.4, 8.6, d); P.dot(9.2, 9, d); P.dot(10, 8.6, d);
      P.dot(10.1, 5.2, INK); P.dot(10.1, 6.8, INK);
    },
    salamander(P, [b, l, d]) {
      P.seg(0.8, 7.5, 4, 6.2, 0.5, 1.1, b); P.ell(6.3, 6, 3.1, 1.8, b); P.ell(9.8, 6, 1.8, 1.55, b);
      for (const [x, y, x2, y2] of [[5, 4.5, 4, 2.6], [5, 7.5, 4, 9.4], [8, 4.6, 9, 2.8], [8, 7.4, 9, 9.2]]) P.seg(x, y, x2, y2, 0.45, 0.45, b);
      for (const [x, y] of [[2.3, 7], [4.7, 5.4], [6.2, 6.6], [7.6, 5.2], [9.9, 6.1], [5.6, 4.9]]) P.ell(x, y, 0.42, 0.42, 51);
      P.dot(10.6, 5.1, 3); P.dot(10.6, 6.8, 3);
    },
    frog(P, [b, l, d]) {
      P.ell(3.6, 3.6, 1.7, 0.95, b); P.ell(3.6, 8.4, 1.7, 0.95, b); P.ell(8.6, 3.8, 0.65, 0.65, b); P.ell(8.6, 8.2, 0.65, 0.65, b);
      P.ell(6, 6, 2.6, 2.3, b); P.ell(8.6, 6, 1.6, 2, b); P.ell(8.6, 4.4, 0.85, 0.85, l); P.ell(8.6, 7.6, 0.85, 0.85, l);
      P.dot(8.9, 4.4, INK); P.dot(8.9, 7.6, INK); P.dot(5.3, 6, d);
    },
    olm(P, [b, l, d]) {
      P.seg(0.8, 6, 3.6, 6, 0.4, 0.8, b); P.ell(6.2, 6, 3.3, 1.15, b); P.ell(9.7, 6, 1.7, 1.05, b);
      for (const [x, y] of [[4.8, 4.6], [4.8, 7.4], [7.6, 4.6], [7.6, 7.4]]) P.dot(x, y, b);
      P.dot(8.6, 4.7, 46); P.dot(8.6, 7.3, 46);
    },
    caecilian(P, [b, l, d]) {
      let px = null;
      for (let s = 0; s <= 80; s++) {
        const a = s / 80 * Math.PI * 2.4, r = 4.4 - s / 80 * 2.4;
        const x = 6 + Math.cos(a) * r, y = 6 + Math.sin(a) * r;
        P.ell(x, y, 0.95, 0.95, b);
        if (s % 9 === 0 && px) P.dot(x, y, d);
        px = [x, y];
      }
      P.ell(10.4, 6, 1.2, 1.05, b); P.dot(11, 5.5, INK); P.dot(11, 6.5, INK);
    },
  };
  const SPR = {};
  function sprite(species) {
    if (SPR[species]) return SPR[species];
    if (ART && ART.sprites[species]) { const a = ART.sprites[species]; return (SPR[species] = { w: a.w, h: a.h, px: Uint8Array.from(a.px) }); }
    const s = D.species[species].size;
    const P = shaper(T * s);
    const [b, l, d] = SPEC_COL[species];
    DRAW[species](P, SPEC_COL[species]);
    return (SPR[species] = finish(P, b, l, d));
  }
  function stoneSprite(team) {
    const key = 'stone' + team;
    if (SPR[key]) return SPR[key];
    const P = shaper(2 * T);
    P.ell(6, 6.3, 4.6, 4.4, STONE[0]);
    const s = finish(P, STONE[0], STONE[1], STONE[2]);
    const c = teamCol(team), n = 2 * T, m = n >> 1;
    for (let i = -4; i <= 4; i++) { s.px[(m + i) * n + m] = c; s.px[m * n + m + i] = c; }
    for (let i = -2; i <= 2; i++) { s.px[(m - 4) * n + m + i] = c; s.px[(m + 4) * n + m + i] = c; }
    return (SPR[key] = s);
  }
  // The big pictures for the fitting window and the title (the battle sprites without reduction).
  function portrait(species) {
    const key = species + '_big';
    if (SPR[key]) return SPR[key];
    if (ART && ART.sprites[key]) { const a = ART.sprites[key]; return (SPR[key] = { w: a.w, h: a.h, px: Uint8Array.from(a.px) }); }
    return sprite(species);
  }
  const REMAP = (from, to) => { const m = new Uint8Array(256); for (let i = 0; i < 256; i++) m[i] = from(i) ? to(i) : i; return m; };
  const dark = (i) => i === INK || lum(i) < 40;
  const CORPSE_MAP = REMAP((i) => i > 0, (i) => (dark(i) ? CORPSE_D : CORPSE));
  const SPELLED_MAP = REMAP((i) => i > 0, (i) => (dark(i) ? CORPSE_D : SPELLED));
  const FLASH_MAP = REMAP((i) => i > 0 && !dark(i), () => WHITE);
  const HELD_MAP = REMAP((i) => i > 0 && !dark(i), (i) => (lum(i) > 110 ? HOLD : 59));

  // ---- fits as text, and as stored documents -------------------------------------------------
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const fitDoc = (fit) => ({ label: fit.label, species: fit.species, spot: fit.spot || 0, items: fit.items.map(([i, s, t]) => ({ i, s, t })) });
  const fitFrom = (d) => ({ id: d.id, label: String(d.label || '').slice(0, 24) || 'FIT', species: d.species, spot: Math.max(0, Math.min(1000, +d.spot || 0)),
    items: (d.items || []).filter((e) => e && D.byId[e.i] && D.byId[e.i].sizes[e.s]).map((e) => [e.i, e.s, e.t]) });
  const slotKinds = (it) => (it.slot === 'held+worn' ? ['held', 'worn'] : it.slot === 'held2' ? ['held'] : [it.slot]);
  const KIND = { stat: 'STATS', aura: 'AURA', weapon: 'WEAPON', spell: 'SPELL', heat: 'HEAT' };
  const SLOTN = { held: 'HELD', worn: 'WORN', internal: 'INTERNAL', 'held+worn': 'HELD AND WORN', held2: 'TWO HELD' };
  const ABBR = {
    heart: 'HRT', spirit: 'SPI', learning: 'LRN', training: 'TRN', eyes: 'EYE', muscle: 'MUS', focus: 'FOC', reflexes: 'REF',
    bravery: 'BRV', fervor: 'FRV', hunters_eyes: 'HEY', berserker_muscle: 'BMU', arcane_focus: 'AFO', quicksilver: 'QSR',
    great_heart: 'GHT', deep_spirit: 'DSP', discipline: 'DSC', armor: 'ARM', frost_ward: 'CWD', fire_ward: 'FWD', shock_ward: 'SWD',
    acid_ward: 'AWD', poison_ward: 'PWD', thick_skin: 'SKN', cloak: 'CLK', shadow_cloak: 'SCK', grips: 'GRP', feet: 'FET',
    poison_glands: 'PGL', water_amulet: 'WAM', fire_amulet: 'FAM', short_sword: 'SSW', longsword: 'LSW', greatsword: 'GSW',
    spear: 'SPR', slingshot: 'SLG', bow: 'BOW', rapier: 'RAP', glaive: 'GLV', shield: 'SHD', frost_bolt: 'FRB', fire_bolt: 'FIB',
    shock_bolt: 'SHB', acid_splash: 'ACS', fireball: 'FBL', hold: 'HLD', mana_flood: 'MFL', chain_lightning: 'CHL',
    energy_ballista: 'EBL', staff: 'STF', stance: 'STN',
  };
  const DRN = { slashing: 'SLASH', piercing: 'PIERCE', bludgeoning: 'BLUDG', fire: 'FIRE', cold: 'COLD', lightning: 'LIGHTNING', acid: 'ACID', poison: 'POISON' };
  const fmt = (v) => String(Math.round(v * 100) / 100);
  function wrap(t, room) {
    const out = [];
    let line = '';
    for (const word of String(t).split(' ')) {
      if (!line) line = word;
      else if (line.length + 1 + word.length <= room) line += ' ' + word;
      else { out.push(line); line = word; }
      while (line.length > room) { out.push(line.slice(0, room)); line = line.slice(room); }
    }
    if (line) out.push(line);
    return out;
  }
  function actionText(a, st) {
    const where = a.range ? `RANGE ${a.range}` : `REACH ${a.reach || 1}`;
    const acc = a.acc ? `, ACC ${Math.round(a.acc * (1 + ((st && st.accPct) || 0) / 100))}` : '';
    switch (a.kind) {
      case 'attack': return `${a.dmg} ${DRN[a.type]} EVERY ${fmt(a.every / (1 + ((st && st.atkSpeedPct) || 0) / 100))}S${acc}, ${where}`;
      case 'bolt': return `${a.dmg} ${DRN[a.type]} FOR ${a.mana} MANA, EVERY ${a.cd}S${acc}, ${where}`;
      case 'area': return `${a.dmg} ${DRN[a.type]} IN ${a.area}X${a.area}, HITS ALLIES TOO, ${a.mana} MANA, EVERY ${a.cd}S${acc}, ${where}`;
      case 'chain': return `${a.dmg} ${DRN[a.type]}, JUMPS TO ${a.jumps} MORE IN ${a.jumpRange} FOR ${a.jumpDmg}, ${a.mana} MANA, EVERY ${a.cd}S${acc}, ${where}`;
      case 'hold': return `HOLDS A TARGET ${a.dur}S, ${a.mana} MANA, EVERY ${a.cd}S${acc}, ${where}`;
      case 'flood': return `POURS ${a.amount} MANA IN (HALF TO ALLIES), ${a.mana} MANA, EVERY ${a.cd}S${acc}, ${where}`;
      case 'heat': return `+${a.heat} HEAT FOR ${a.mana} MANA, EVERY ${a.cd}S`;
      case 'stance': return `IN THE STANCE: -${a.hpLoss} HP AND +${a.heat} HEAT A SECOND, NOTHING ELSE`;
    }
    return '';
  }
  const auraText = (au) => (au.kind === 'regen' ? `ALLIES WITHIN ${au.radius} REGEN ${au.pct}% OF MAX HP AND MANA A SECOND` : `MELEE WITHIN ${au.radius}: +${au.heat} HEAT A SWING`);
  function itemText(it, v) {
    const out = [];
    const s = v.stats || {};
    const names = { maxHp: 'MAX HP', hpRegen: 'HP/S', maxMana: 'MAX MANA', manaRegen: 'MANA/S', mind: 'MIND', body: 'BODY', accPct: '% ACCURACY',
      weaponPct: '% WEAPON DAMAGE', spellPct: '% SPELL DAMAGE', atkSpeedPct: '% ATTACK SPEED', dodge: 'DODGE', speed: 'SPEED', poisonOnHit: 'POISON ON PHYSICAL HITS', fervorPct: '% OF DAMAGE TAKEN AS HEAT' };
    for (const k in s) {
      if (k === 'dr') out.push('DR ' + Object.entries(s.dr).map(([t, n]) => `${n} ${DRN[t]}`).join(', '));
      else if (k === 'dodgeMult') out.push(`DODGE X${s.dodgeMult}`);
      else if (s[k]) out.push(`+${fmt(s[k])}${names[k].startsWith('%') ? '' : ' '}${names[k]}`);
    }
    if (v.action) out.push(actionText(v.action));
    if (v.aura) out.push(auraText(v.aura));
    return out;
  }

  // ---- the game -----------------------------------------------------------------------------
  const SPEEDS = [0, 1, 2, 4, 8];
  function seedRand(seed) { const r = E.rngFrom(seed); return (n) => Math.floor(r() * n); }

  class Game {
    constructor(seed, w, h) {
      this.fb = new Fb(w, h);
      this.rand = seedRand(seed);
      this.touch = false;
      this.lines = true;
      this.mx = -1; this.my = -1; this.downAt = null;
      this.buttons = [];
      this.screen = 'title';
      this.mine = TM.teams[0]; this.opp = TM.teams[1]; this.shape = 'Open field'; this.size = 'M';
      this.lib = { fits: [], teams: [] }; this.saves = []; this.scroll = {}; this.scrollPage = {}; this.tapAt = [0, 0];
      this.edit = null; this.fitCtx = null; this.tab = 'held'; this.pickItem = null; this.pickSize = null; this.slotSel = null; this.libFor = null;
      this.battle = null; this.view = null; this.speed = 1; this.sel = null;
      this.note = null; this.outbox = []; this.noteMsg = null; this.sfx = 0; this.frameNo = 0;
      this.mapCache = {};
    }
    resize(w, h) { if (w !== this.fb.w || h !== this.fb.h) this.fb = new Fb(w, h); }

    // ---- input ----
    btn(id, x, y, w, h, label, opts = {}) {
      const b = { id, x, y, w, h, label, ...opts };
      this.buttons.push(b);
      const hot = !this.touch && this.hit(b, this.mx, this.my);
      const on = opts.on;
      const f = this.fb;
      const fill = opts.primary ? (hot ? 8 : 35) : on ? UI2 : hot ? UI2 : UI1;
      f.bevel(x, y, w, h, opts.disabled ? UI0 : fill, opts.disabled ? UI1 : on ? 63 : UI2, UI0);
      if (opts.primary) { f.rect(x + 1, y + 1, w - 2, 1, 54); f.rect(x + 1, y + h - 2, w - 2, 1, 53); }
      if (label) f.textC(label, x + (w >> 1), y + ((h - 7) >> 1), opts.disabled ? DIM : WHITE);
      return b;
    }
    hit(b, x, y) { const s = this.touch ? 4 : 0; return x >= b.x - s && y >= b.y - s && x < b.x + b.w + s && y < b.y + b.h + s; }
    buttonAt(x, y) {
      for (let i = this.buttons.length - 1; i >= 0; i--) if (!this.buttons[i].disabled && this.buttons[i].id && this.hit(this.buttons[i], x, y)) return this.buttons[i];
      return null;
    }
    move(x, y) { this.mx = x; this.my = y; }
    press(down, x, y) {
      if (down) { this.downAt = [x, y]; return; }
      const d = this.downAt; this.downAt = null;
      if (!d) return;
      this.tapAt = [x, y];
      const b = this.buttonAt(x, y), b0 = this.buttonAt(d[0], d[1]);
      if (b && b0 && b.id === b0.id) { this.sfx |= 1; this.act(b); }
      else if (!b && !b0) this.tapField(x, y);
      if (this.touch) { this.mx = -1; this.my = -1; }
    }
    key(code) {
      if (this.note) {
        if (code === 2) this.saveNote();
        else if (code === 3) this.note = null;
        else if (code === 4) this.note.text = this.note.text.slice(0, -1);
        return;
      }
      if (code === 9) this.lines = !this.lines;
      else if (code === 3) this.back();
    }
    char(cp) {
      const ch = String.fromCodePoint(cp);
      if (this.note) { if (this.note.text.length < 300) this.note.text += ch; return; }
      if (ch === 'n' || ch === 'N') this.openNote();
      else if (this.screen === 'battle') {
        if (ch === ' ') this.speed = this.speed ? 0 : 1;
        const k = '01234'.indexOf(ch);
        if (k >= 0) this.speed = SPEEDS[k];
      }
    }
    back() {
      if (this.sel) { this.sel = null; return; }
      if (this.screen === 'fit') { if (this.pickItem || this.slotSel != null) { this.pickItem = null; this.slotSel = null; } else this.closeFit(); return; }
      if (this.screen === 'team') { this.flush(); this.edit = null; this.screen = 'teams'; return; }
      if (this.screen === 'library') { this.screen = this.libFor === 'team' ? 'team' : 'teams'; return; }
      if (this.screen === 'species') { this.screen = 'library'; return; }
      if (this.screen === 'teams') { this.screen = 'title'; return; }
      const prev = { pick: 'title', scout: 'pick', battle: 'scout', results: 'scout' }[this.screen];
      if (prev) { this.screen = prev; if (prev !== 'battle') this.battle = null; }
    }
    openNote() { this.note = { text: '', title: 'NOTE FOR CLAUDE (SAVED WITH WHAT IS ON SCREEN)' }; this.noteMsg = null; }
    saveNote() {
      const n = this.note, text = n.text.trim();
      this.note = null;
      if (n.onSave) { if (text) n.onSave(text); return; }
      if (!text) return;
      const ctx = { screen: this.screen, mine: this.mine.name, opponent: this.opp.name, map: this.shape + ' ' + this.size };
      if (this.edit) ctx.team = this.edit.name;
      if (this.fitCtx) ctx.fit = JSON.stringify(this.fitCtx.fit);
      if (this.battle) { ctx.time = Math.round(this.battle.t / E.TPS); ctx.seed = this.battle.seed; if (this.battle.outcome) ctx.outcome = this.battle.outcome.how; }
      if (this.sel) ctx.selected = this.sel.label;
      this.outbox.push(JSON.stringify({ kind: 'note', text, ...ctx }));
      this.noteMsg = { text: 'NOTE SAVED', ttl: 30 };
    }

    act(b) {
      const id = b.id;
      if (id === 'note') return this.openNote();
      if (id === 'noteSave') return this.saveNote();
      if (id === 'noteX') { this.note = null; return; }
      if (id === 'lines') { this.lines = !this.lines; return; }
      if (id === 'back') return this.back();
      if (id.startsWith('up:') || id.startsWith('dn:')) return this.actBuild(id);
      switch (this.screen) {
        case 'title': if (id === 'play') this.screen = 'pick'; else if (id === 'build') this.screen = 'teams'; break;
        case 'teams': case 'team': case 'library': case 'species': case 'fit': this.actBuild(id); break;
        case 'pick':
          if (id.startsWith('team')) {
            const all = this.allTeams();
            this.mine = all[+id.slice(4)];
            if (this.opp === this.mine || !all.includes(this.opp)) this.opp = all.filter((t) => t !== this.mine)[this.rand(all.length - 1)];
            this.screen = 'scout';
          } else if (id === 'build') this.screen = 'teams';
          break;
        case 'scout':
          if (id === 'opp') { const all = this.allTeams(); let k = all.indexOf(this.opp); do { k = (k + 1) % all.length; } while (all[k] === this.mine); this.opp = all[k]; }
          else if (id.startsWith('shape')) this.shape = E.SHAPES[+id.slice(5)];
          else if (id.startsWith('size')) this.size = id.slice(4);
          else if (id === 'fight') this.startBattle();
          break;
        case 'battle':
          if (id.startsWith('spd')) this.speed = SPEEDS[+id.slice(3)];
          else if (id.startsWith('sel')) { const c = this.battle.creatures[+id.slice(3)]; this.sel = this.sel === c ? null : c; }
          else if (id === 'end') this.finishNow();
          break;
        case 'results':
          if (id === 'again') this.startBattle();
          else if (id === 'scout') { this.screen = 'scout'; this.battle = null; }
          else if (id === 'pick') { this.screen = 'pick'; this.battle = null; }
          break;
      }
    }
    tapField(x, y) {
      if (this.screen !== 'battle' && this.screen !== 'results') return;
      if (!this.view) return;
      const v = this.view;
      const tx = Math.floor((x - v.x0) / T), ty = Math.floor((y - v.y0) / T);
      const B = this.battle;
      const c = B.creatures.find((o) => o.spawned && (o.alive || o.dead) && tx >= o.x && tx < o.x + o.s && ty >= o.y && ty < o.y + o.s && o.alive)
        || B.creatures.find((o) => o.dead && tx >= o.x && tx < o.x + o.s && ty >= o.y && ty < o.y + o.s);
      this.sel = c && c !== this.sel ? c : null;
    }

    // ---- battles ----
    map() {
      const key = this.shape + this.size;
      return this.mapCache[key] || (this.mapCache[key] = E.makeMap(this.shape, this.size, 7));
    }
    startBattle(seed) {
      const map = this.map();
      const s = seed != null ? seed : (this.rand(0x7fffffff) + 1);
      this.battleTeams = [this.mine, this.opp];
      this.battle = E.newBattle(map, this.battleTeams, s);
      this.battle.seed = s;
      this.view = { pos: new Map(), fx: [], flash: new Map(), floor: this.floorFor(map), ended: 0 };
      this.sel = null;
      this.speed = 1;
      this.screen = 'battle';
    }
    finishNow() {
      const B = this.battle;
      while (!B.outcome) { E.step(B); B.events.length = 0; }
      this.view.fx = [];
      this.screen = 'results';
    }
    floorFor(map) {
      const w = map.w * T, h = map.h * T, px = new Uint8Array(w * h);
      const r = E.rngFrom(31);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const v = r();
        px[y * w + x] = v < 0.06 ? FLOOR[2] : v < 0.12 ? FLOOR[3] : FLOOR[((x / T | 0) + (y / T | 0)) & 1 ? 0 : 1];
      }
      for (let ty = 0; ty < map.h; ty++) for (let tx = 0; tx < map.w; tx++) {
        if (!map.g[ty * map.w + tx]) continue;
        const wall = (i, j) => i >= 0 && j >= 0 && i < map.w && j < map.h && map.g[j * map.w + i];
        for (let j = 0; j < T; j++) for (let i = 0; i < T; i++) {
          let c = WALL[1];
          if (j === 0 && !wall(tx, ty - 1)) c = WALL[2];
          else if (i === 0 && !wall(tx - 1, ty)) c = WALL[2];
          else if (j === T - 1 && !wall(tx, ty + 1)) c = WALL[3];
          else if (i === T - 1 && !wall(tx + 1, ty)) c = WALL[3];
          else if ((j === 5 && true) || (i === ((j < 5) ? 3 : 8) && j > 0 && j < T - 1)) c = WALL[0];
          px[(ty * T + j) * w + tx * T + i] = c;
        }
      }
      return { w, h, px };
    }
    tick() {
      const B = this.battle;
      if (!B || B.outcome) return;
      const n = this.speed * STEPS;
      for (let i = 0; i < n && !B.outcome; i++) {
        E.step(B);
        this.takeEvents(B.events, this.speed <= 2);
        B.events.length = 0;
      }
    }
    takeEvents(evs, showNums) {
      const v = this.view;
      const cpos = (c) => {
        if (c.isStone) return [v.x0 + c.x * T + T, v.y0 + c.y * T + T];
        const p = v.pos.get(c.id) || [c.x * T, c.y * T];
        return [v.x0 + p[0] + ((c.s * T) >> 1), v.y0 + p[1] + ((c.s * T) >> 1)];
      };
      for (const ev of evs) {
        const tgt = ev.tgt;
        if (ev.k === 'hit' || ev.k === 'miss') {
          const col = EL[ev.act.type] || WHITE;
          if (ev.act.range || ev.spell) { const [x0, y0] = cpos(ev.c), [x1, y1] = cpos(tgt); v.fx.push({ k: 'line', x0, y0, x1, y1, col, ttl: 2, dash: ev.k === 'miss' ? 2 : 1 }); }
          if (ev.k === 'hit') {
            if (!tgt.isStone) v.flash.set(tgt.id, 1);
            if (showNums && ev.d >= 1) { const [x, y] = cpos(tgt); v.fx.push({ k: 'num', x: x - 4, y: y - 10, v: Math.round(ev.d), col, ttl: 8 }); }
            this.sfx |= tgt.isStone ? 16 : 2;
          } else {
            const [x, y] = cpos(tgt);
            if (!ev.act.range && !ev.spell) v.fx.push({ k: 'puff', x, y, ttl: 3 });
            if (showNums) v.fx.push({ k: 'num', x: x - 7, y: y - 10, v: 'MISS', col: TEXT, ttl: 8 });
          }
        } else if (ev.k === 'area') {
          v.fx.push({ k: 'box', x: v.x0 + ev.box.x * T, y: v.y0 + ev.box.y * T, w: ev.box.s * T, h: ev.box.s * T, col: EL[ev.act.type], ttl: 4 });
          const [x0, y0] = cpos(ev.c);
          v.fx.push({ k: 'line', x0, y0, x1: v.x0 + ev.box.x * T + ((ev.box.s * T) >> 1), y1: v.y0 + ev.box.y * T + ((ev.box.s * T) >> 1), col: EL[ev.act.type], ttl: 2, dash: 2 });
          this.sfx |= 2;
        } else if (ev.k === 'chain') {
          const [x0, y0] = cpos(ev.from), [x1, y1] = cpos(ev.to);
          v.fx.push({ k: 'zig', x0, y0, x1, y1, col: EL.lightning, ttl: 3 });
        } else if (ev.k === 'flood' || ev.k === 'hold') {
          const [x0, y0] = cpos(ev.c), [x1, y1] = cpos(tgt);
          v.fx.push({ k: 'line', x0, y0, x1, y1, col: ev.k === 'flood' ? MANA : HOLD, ttl: 3, dash: 1 });
        } else if (ev.k === 'heat') {
          const [x, y] = cpos(ev.c);
          v.fx.push({ k: 'rise', x, y: y - 8, col: HEAT, ttl: 8 });
        } else if (ev.k === 'spawn') {
          v.pos.set(ev.c.id, [ev.c.x * T, ev.c.y * T]);
          const [x, y] = cpos(ev.c);
          v.fx.push({ k: 'ring', x, y, r: 2, col: teamCol(ev.c.team), ttl: 5 });
          this.sfx |= 4;
        } else if (ev.k === 'death') {
          this.sfx |= 8;
          if (this.sel === ev.c && false) this.sel = null;
        }
      }
    }

    // ---- drawing ----
    frame() {
      this.frameNo++;
      if (this.screen === 'battle' && !this.note) this.tick();
      if (this.screen === 'battle' && this.battle.outcome) { this.view.ended = (this.view.ended || 0) + 1; if (this.view.ended > 22) { this.screen = 'results'; this.sfx |= 32; } }
      this.draw();
    }
    draw() {
      const f = this.fb;
      f.px.fill(BG);
      this.buttons = [];
      if (this.screen === 'title') this.drawTitle();
      else if (this.screen === 'pick') this.drawPick();
      else if (this.screen === 'scout') this.drawScout();
      else if (this.screen === 'battle') this.drawBattle();
      else if (this.screen === 'results') this.drawResults();
      else if (this.screen === 'teams') this.drawTeams();
      else if (this.screen === 'team') this.drawTeam();
      else if (this.screen === 'library') this.drawLibrary();
      else if (this.screen === 'species') this.drawSpecies();
      else if (this.screen === 'fit') this.drawFit();
      this.drawNote();
    }
    header(title, backTo) {
      const f = this.fb;
      f.rect(0, 0, f.w, 12, PANEL_HI); f.rect(0, 12, f.w, 1, INK);
      let x = 3;
      if (backTo) { this.btn('back', 1, 1, 30, 11, '<', {}); x = 35; }
      f.textS(title, x, 3, YELLOW);
      this.btn('note', f.w - 37, 1, 36, 11, 'NOTE');
    }
    drawTitle() {
      const f = this.fb, cx = f.w >> 1;
      const sp = ['newt', 'axolotl', 'frog', 'olm', 'toad', 'salamander', 'caecilian'];
      let tw = 0; for (const s of sp) tw += portrait(s).w + 4;
      const big = tw <= f.w - 8, pics = sp.map((s) => (big ? portrait(s) : sprite(s)));
      if (!big) { tw = 0; for (const S of pics) tw += S.w + 4; }
      const tall = Math.max(...pics.map((S) => S.h));
      const top = Math.max(4, (f.h - (tall + 127)) >> 1);
      f.textC('CREATURE FITTER', cx, top, YELLOW, 2);
      f.textC('PLAYTEST: THE POINTS DRAFT', cx, top + 20, TEXT);
      const base = top + 34 + tall;
      let x = cx - (tw >> 1);
      for (const S of pics) { f.blit(S, x, base - S.h, false); x += S.w + 4; }
      this.btn('play', cx - 124, base + 10, 120, 36, 'WATCH A BATTLE', { primary: true });
      this.btn('build', cx + 4, base + 10, 120, 36, 'BUILD TEAMS', { primary: true });
      this.btn('note', cx - 60, base + 52, 58, 24, 'NOTE');
      this.btn('lines', cx + 2, base + 52, 58, 24, this.lines ? 'LINES ON' : 'LINES OFF');
      f.textC('TAP NOTE ANY TIME TO TELL CLAUDE SOMETHING', cx, f.h - 11, DIM);
    }
    teamIcons(team, x, y, maxW, sorted) {
      const f = this.fb;
      let cs = team.creatures.slice();
      if (sorted) cs.sort((a, b) => a.spot - b.spot);
      let cx = x;
      for (const c of cs) {
        if (cx + 14 > x + maxW) { f.text('+', cx, y + 3, TEXT); break; }
        this.icon(c.species, cx, y - 1, 14, false);
        cx += 15;
      }
    }
    icon(species, x, y, size, flip, map) {
      const S = sprite(species);
      if (S.w > size || S.h > size) return this.miniSprite(S, x, y, size, map);
      this.fb.blit(S, x + ((size - S.w) >> 1), y + ((size - S.h) >> 1), flip, map);
    }
    miniSprite(S, x, y, size, map) {
      // big creatures shown at a whole-number reduction (every 2nd or 3rd pixel)
      const k = Math.ceil(Math.max(S.w, S.h) / size);
      const ox = (size - Math.ceil(S.w / k)) >> 1, oy = (size - Math.ceil(S.h / k)) >> 1;
      for (let j = 0; j < size; j++) for (let i = 0; i < size; i++) {
        const sx = i * k, sy = j * k;
        if (sx < S.w && sy < S.h) { const c = S.px[sy * S.w + sx]; if (c) this.fb.pset(x + ox + i, y + oy + j, map ? map[c] : c); }
      }
    }
    drawPick() {
      const f = this.fb, all = this.allTeams();
      this.header('PICK YOUR TEAM', true);
      this.btn('build', f.w - 112, 1, 72, 11, 'MY TEAMS');
      this.list('pick', all.length, 3, 16, f.w - 6, f.h - 18, 26, (i, x, y, w, h) => {
        const t = all[i], errs = E.teamErrors(t);
        this.btn('team' + i, x, y, w, h, '', { on: t === this.mine, disabled: errs.length > 0 });
        f.textS(t.name.toUpperCase(), x + 5, y + 4, t.mine ? GREEN : YELLOW);
        f.text(errs.length ? errs[0].toUpperCase().slice(0, 40) : `${t.creatures.length} CREATURES  ${E.teamCost(t)}/${D.budget}${t.mine ? '  YOURS' : ''}`, x + 5, y + 14, errs.length ? RED : TEXT);
        this.teamIcons(t, x + 160, y + 6, w - 164, true);
      });
    }
    drawScout() {
      const f = this.fb, opp = this.opp, mine = this.mine;
      this.header('SCOUT AND PICK THE MAP', true);
      // left: the opponent's species and thermometer (what scouting shows)
      const lw = Math.min(200, Math.max(150, f.w - 250));
      f.textS('RED: ' + opp.name.toUpperCase(), 4, 17, REDT);
      this.btn('opp', lw - 46, 15, 44, 12, 'OTHER');
      const groups = new Map();
      for (const c of opp.creatures) { if (!groups.has(c.spot)) groups.set(c.spot, []); groups.get(c.spot).push(c.species); }
      let y = 31;
      f.text('HEAT  SPECIES', 4, y, DIM); y += 10;
      for (const [spot, sps] of [...groups.entries()].sort((a, b) => a[0] - b[0])) {
        f.text(String(spot).padStart(4, ' '), 4, y + 3, HEAT);
        let x = 34;
        for (const s of sps) {
          if (x + 16 > lw) { x = 34; y += 17; }
          this.icon(s, x, y - 2, 16, true);
          x += 17;
        }
        y += T + 3;
      }
      f.text('VS BLUE: ' + mine.name.toUpperCase(), 4, Math.min(f.h - 20, y + 4), BLUE);
      f.text(`${E.teamCost(mine)} PTS, ${mine.creatures.length} CREATURES`, 4, Math.min(f.h - 10, y + 14), DIM);
      // right: thirteen map shapes, the size, and fight
      const gx = lw + 6, gw = f.w - gx - 3, cols = 4;
      const cw = Math.floor((gw - (cols - 1) * 3) / cols), chh = Math.max(24, Math.min(32, Math.floor((f.h - 72) / 4) - 3));
      E.SHAPES.forEach((shape, i) => {
        const bx = gx + (i % cols) * (cw + 3), by = 16 + Math.floor(i / cols) * (chh + 3);
        this.btn('shape' + i, bx, by, cw, chh, '', { on: shape === this.shape });
        const m = this.mapCache[shape + 'M'] || (this.mapCache[shape + 'M'] = E.makeMap(shape, 'M', 7));
        const k = Math.max(1, Math.min(Math.floor((cw - 4) / m.w), Math.floor((chh - 4) / m.h)));
        const ox = bx + ((cw - m.w * k) >> 1), oy = by + ((chh - m.h * k) >> 1);
        f.rect(ox, oy, m.w * k, m.h * k, FLOOR[1]);
        for (let ty = 0; ty < m.h; ty++) for (let tx = 0; tx < m.w; tx++) if (m.g[ty * m.w + tx]) f.rect(ox + tx * k, oy + ty * k, k, k, WALL[2]);
        for (const [si, st] of m.stones.entries()) f.rect(ox + st.x * k, oy + st.y * k, 2 * k, 2 * k, teamCol(si));
      });
      const gy = 16 + 4 * (chh + 3);
      f.textS(this.shape.toUpperCase(), gx, gy + 1, YELLOW);
      const [mw, mh] = E.MAP_SIZES[this.size];
      f.text(`${mw}X${mh} TILES`, gx, gy + 11, DIM);
      const sx = gx + Math.max(90, textW(this.shape) + 8);
      ['S', 'M', 'L'].forEach((s, i) => this.btn('size' + s, sx + i * 27, gy - 1, 25, 24, s, { on: s === this.size }));
      const fx = sx + 84, fwid = Math.max(60, f.w - 3 - fx);
      this.btn('fight', fx, Math.min(gy - 1, f.h - 37), fwid, 36, 'FIGHT', { primary: true });
    }
    layoutBattle() {
      const f = this.fb, B = this.battle, m = B.map;
      const mw = m.w * T, mh = m.h * T;
      const thW = 10;
      const x0 = Math.floor((f.w - mw) / 2), top = 12, bottom = 26;
      const y0 = top + Math.max(0, Math.floor((f.h - top - bottom - mh) / 2));
      this.view.x0 = x0; this.view.y0 = y0; this.view.thW = thW;
      return { mw, mh, x0, y0, thW, top, bottom };
    }
    drawBattle() {
      const f = this.fb, B = this.battle, v = this.view;
      const L = this.layoutBattle();
      const { x0, y0, mw, mh } = L;
      // the field
      const fl = v.floor;
      for (let j = 0; j < fl.h; j++) { const yy = y0 + j; if (yy < 0 || yy >= f.h) continue; for (let i = 0; i < fl.w; i++) { const xx = x0 + i; if (xx >= 0 && xx < f.w) f.px[yy * f.w + xx] = fl.px[j * fl.w + i]; } }
      // stones
      for (const tm of B.teams) {
        const st = tm.stone;
        f.blit(stoneSprite(st.team), x0 + st.x * T, y0 + st.y * T, false, st.hp <= 0 ? CORPSE_MAP : null);
      }
      // corpses, then the living by row
      const cs = B.creatures.filter((c) => c.spawned);
      for (const c of cs) {
        let p = v.pos.get(c.id);
        if (!p) { p = [c.x * T, c.y * T]; v.pos.set(c.id, p); }
        if (c.alive) {
          const tx = c.x * T, ty = c.y * T;
          const step = (a, b) => { const d = b - a; if (!d) return a; const s = Math.max(1, Math.floor(Math.abs(d) / 3)) * Math.min(4, this.speed || 1); return Math.abs(d) <= s ? b : a + Math.sign(d) * s; };
          if (Math.abs(tx - p[0]) > 3 * T || Math.abs(ty - p[1]) > 3 * T) { p[0] = tx; p[1] = ty; }
          else if (this.speed) { p[0] = step(p[0], tx); p[1] = step(p[1], ty); }
        }
      }
      const at = (c, x, y, map) => { const S = sprite(c.species), n = c.s * T; f.blit(S, x + ((n - S.w) >> 1), y + ((n - S.h) >> 1), c.team === 1, map); };
      for (const c of cs) if (c.dead) { const p = v.pos.get(c.id); at(c, x0 + p[0], y0 + p[1], c.deadHow === 'spellified' ? SPELLED_MAP : CORPSE_MAP); }
      const live = cs.filter((c) => c.alive).sort((a, b) => v.pos.get(a.id)[1] + a.s * T - v.pos.get(b.id)[1] - b.s * T);
      for (const c of live) {
        const p = v.pos.get(c.id), x = x0 + p[0], y = y0 + p[1], n = c.s * T;
        if (c.inStance) for (let i = -2; i < n + 2; i++) for (const yy of [y - 2, y + n + 1]) if (((i + this.frameNo) & 1) === 0) { f.pset(x + i, yy, HEAT); f.pset(x - 2, y + i, HEAT); f.pset(x + n + 1, y + i, HEAT); }
        const flash = v.flash.get(c.id);
        at(c, x, y, flash ? FLASH_MAP : c.heldUntil > B.t ? HELD_MAP : null);
        if (c.heldUntil > B.t) f.frame(x - 1, y - 1, n + 2, n + 2, HOLD);
        if (this.sel === c) f.frame(x - 2, y - 2, n + 4, n + 4, ((this.frameNo >> 2) & 1) ? YELLOW : WHITE);
      }
      v.flash.clear();
      // bars over everyone
      for (const c of live) {
        const p = v.pos.get(c.id), x = x0 + p[0], y = y0 + p[1], n = c.s * T;
        this.bar(x, y - 3, n, c.hp / c.st.maxHp, teamCol(c.team));
        if (c.st.maxMana > 0) this.bar(x, y - 5, n, Math.min(1, c.mana / c.st.maxMana), EL.cold, c.mana > c.st.maxMana ? HOLD : null);
      }
      for (const tm of B.teams) {
        const st = tm.stone;
        this.bar(x0 + st.x * T, y0 + st.y * T - 3, 2 * T, Math.max(0, st.hp) / st.maxHp, teamCol(st.team));
      }
      // effects
      v.fx = v.fx.filter((e) => {
        if (e.k === 'line') f.line(e.x0, e.y0, e.x1, e.y1, e.col, e.dash || 1);
        else if (e.k === 'zig') { const mx = (e.x0 + e.x1 >> 1) + (e.ttl & 1 ? 3 : -3), my = (e.y0 + e.y1 >> 1) + (e.ttl & 1 ? -3 : 3); f.line(e.x0, e.y0, mx, my, e.col); f.line(mx, my, e.x1, e.y1, e.col); }
        else if (e.k === 'box') { f.dither(e.x, e.y, e.w, e.h, e.col, e.ttl); f.frame(e.x, e.y, e.w, e.h, e.col); }
        else if (e.k === 'num') { f.num(e.v, e.x, e.y, e.col); e.y--; }
        else if (e.k === 'puff') { f.pset(e.x - 1, e.y - 1, DIM); f.pset(e.x + 1, e.y + 1, DIM); f.pset(e.x + 1, e.y - 1, DIM); f.pset(e.x - 1, e.y + 1, DIM); }
        else if (e.k === 'rise') { f.rect(e.x, e.y, 1, 3, e.col); f.pset(e.x - 1, e.y + 1, e.col); f.pset(e.x + 1, e.y + 1, e.col); e.y--; }
        else if (e.k === 'ring') { f.frame(e.x - e.r, e.y - e.r, 2 * e.r, 2 * e.r, e.col); e.r += 2; }
        return --e.ttl > 0;
      });
      // thermometers at the field's sides
      this.thermo(0, x0 - L.thW - 3, y0, mh);
      this.thermo(1, x0 + mw + 3, y0, mh);
      // top bar: teams and the clock
      f.rect(0, 0, f.w, 11, PANEL_HI); f.rect(0, 11, f.w, 1, INK);
      const sec = Math.floor(B.t / E.TPS);
      const clock = `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
      f.textS(this.battleTeams[0].name.toUpperCase(), 3, 2, BLUE);
      const rn = this.battleTeams[1].name.toUpperCase();
      f.textS(rn, f.w - 3 - textW(rn), 2, REDT);
      const ot = sec >= E.OVERTIME_AT;
      f.textC(clock + (ot ? ' OVERTIME' : '') + ' ' + this.shape.toUpperCase(), f.w >> 1, 2, ot ? HEAT : TEXT);
      // bottom bar
      const by = f.h - 25;
      f.rect(0, by - 1, f.w, 26, PANEL); f.rect(0, by - 1, f.w, 1, INK);
      const labels = ['||', '1X', '2X', '4X', '8X'];
      labels.forEach((l, i) => this.btn('spd' + i, 2 + i * 31, by, 29, 24, l, { on: this.speed === SPEEDS[i] }));
      this.btn('end', 2 + 5 * 31, by, 40, 24, 'END');
      this.btn('note', f.w - 84, by, 40, 24, 'NOTE');
      this.btn('back', f.w - 42, by, 40, 24, 'QUIT');
      const midX = 2 + 5 * 31 + 44, midW = f.w - 86 - midX;
      if (midW > 40) {
        const msg = B.outcome ? (B.outcome.winner === 0 ? 'BLUE WINS' : B.outcome.winner === 1 ? 'RED WINS' : 'DRAW') : this.sel ? 'TAP IT AGAIN TO CLOSE' : 'TAP A CREATURE TO INSPECT';
        f.textC(msg.length * 6 > midW ? msg.slice(0, Math.floor(midW / 6)) : msg, midX + (midW >> 1), by + 9, B.outcome ? YELLOW : DIM);
      }
      const side = x0 - L.thW - 8;
      if (side >= 110) { this.roster(0, 3, 15, side - 4, f.h - 46); this.roster(1, f.w - side - 1, 15, side - 4, f.h - 46); }
      if (this.sel) this.inspect(this.sel);
    }
    // Each team's creatures in thermometer order: health, or the heat they're waiting for.
    roster(team, x, y, w, h) {
      const f = this.fb, B = this.battle;
      const cs = B.creatures.filter((c) => c.team === team).sort((a, b) => a.spot - b.spot || a.id - b.id);
      const rowH = Math.max(9, Math.min(14, Math.floor(h / Math.max(1, cs.length))));
      for (const c of cs) {
        if (y + rowH > f.h - 28) break;
        if (rowH >= 13) this.icon(c.species, x, y, 12, team === 1, c.dead ? CORPSE_MAP : null);
        const tx = x + (rowH >= 13 ? 14 : 0), room = Math.floor((w - (tx - x)) / 6);
        const name = c.label.toUpperCase();
        f.text(name.length > room ? name.slice(0, room) : name, tx, y, this.sel === c ? YELLOW : c.alive ? TEXT : DIM);
        if (c.alive) this.bar(tx, y + 9, Math.min(60, w - (tx - x)), c.hp / c.st.maxHp, teamCol(team));
        else if (!c.spawned) f.num(c.spot, tx, y + 8, HEAT);
        if (c.spawned) this.buttons.push({ id: 'sel' + c.id, x, y, w, h: rowH, invisible: true });
        y += rowH;
      }
    }
    bar(x, y, w, frac, col, over) {
      const f = this.fb;
      f.rect(x, y, w, 2, INK);
      const k = Math.max(0, Math.min(w - 2, Math.round((w - 2) * frac)));
      f.rect(x + 1, y, k, 1, over || col);
    }
    thermo(team, x, y, h) {
      const f = this.fb, B = this.battle, tm = B.teams[team], w = this.view.thW;
      f.rect(x, y, w, h, INK);
      f.rect(x + 1, y + 1, w - 2, h - 2, UI0);
      const k = Math.round((h - 2) * tm.heat / D.heatMax);
      f.rect(x + 1, y + h - 1 - k, w - 2, k, HEAT);
      f.rect(x + 1, y + h - 1 - k, 1, k, 26);
      for (const c of B.creatures) {
        if (c.team !== team || c.spot === 0) continue;
        const yy = y + h - 1 - Math.round((h - 2) * c.spot / D.heatMax);
        const col = c.spawned ? DIM : SPEC_COL[c.species][0];
        f.rect(team === 0 ? x - 3 : x + w, yy, 3, 1, col);
        f.rect(x + 1, yy, w - 2, 1, c.spawned ? HEAT_D : WHITE);
      }
      f.text(String(Math.floor(tm.heat)), team === 0 ? x : x + w - textW(String(Math.floor(tm.heat))), y + h + 2, HEAT);
    }
    inspect(c) {
      const f = this.fb, B = this.battle, st = c.st, sp = D.species[c.species];
      const lines = [];
      lines.push([`${c.label}`.toUpperCase(), teamCol(c.team)]);
      lines.push([`${sp.name} ${c.cost} PTS, HEAT ${c.spot}`.toUpperCase(), DIM]);
      if (c.dead) lines.push([(c.deadHow === 'spellified' ? 'SPELLIFIED' : 'DEAD').toUpperCase(), RED]);
      else lines.push([`HP ${Math.ceil(c.hp)}/${st.maxHp}  MANA ${Math.floor(c.mana)}/${st.maxMana}`, TEXT]);
      const drs = Object.entries(st.dr).filter(([, v]) => v > 0).map(([t, v]) => t.slice(0, 4) + ' ' + Math.round(v)).join(' ');
      lines.push([`DODGE ${Math.round(st.dodge)}  SPEED ${st.speed.toFixed(1)}`, TEXT]);
      if (drs) lines.push([('DR ' + drs).toUpperCase(), TEXT]);
      for (const it of c.fit.items) { const d = D.byId[it[0]]; lines.push([(d.name + (it[1] !== '-' ? ' ' + it[1] : '')).toUpperCase(), it[2] === 'held' ? 30 : it[2] === 'worn' ? 25 : 46]); }
      lines.push([`DEALT ${Math.round(c.dealt)} KILLS ${c.kills} HEAT ${Math.round(c.heatMade)}`, YELLOW]);
      const w = Math.max(...lines.map(([s]) => textW(s))) + 10, lh = 9;
      const h = lines.length * lh + 6;
      const cols = Math.ceil(h / Math.max(40, f.h - 46));
      const per = Math.ceil(lines.length / cols);
      const pw = w * cols, ph = per * lh + 6;
      const sx = c.team === 0 ? f.w - pw - 2 : 2, sy = 14;
      f.rect(sx, sy, pw, ph, INK); f.rect(sx + 1, sy + 1, pw - 2, ph - 2, PANEL);
      f.frame(sx + 1, sy + 1, pw - 2, ph - 2, PANEL_HI);
      lines.forEach(([s, col], i) => f.text(s, sx + 5 + Math.floor(i / per) * w, sy + 4 + (i % per) * lh, col));
      void B;
    }
    drawResults() {
      const f = this.fb, B = this.battle, o = B.outcome;
      const win = o.winner === 0 ? 'BLUE WINS' : o.winner === 1 ? 'RED WINS' : 'DRAW';
      f.rect(0, 0, f.w, 12, PANEL_HI); f.rect(0, 12, f.w, 1, INK);
      f.textS(win, 3, 3, o.winner === 0 ? BLUE : o.winner === 1 ? REDT : YELLOW);
      const why = `${o.how.toUpperCase()}, ${Math.floor(o.t / 60)}:${String(Math.floor(o.t % 60)).padStart(2, '0')}`;
      f.text(why.length * 6 > f.w - 120 ? why.slice(0, Math.floor((f.w - 120) / 6)) : why, 70, 3, TEXT);
      this.btn('note', f.w - 37, 1, 36, 11, 'NOTE');
      const colW = (f.w >> 1) - 7;
      for (const team of [0, 1]) {
        const x = 3 + team * (f.w >> 1);
        const tm = this.battleTeams[team];
        let y = 16;
        f.textS(tm.name.toUpperCase(), x, y, teamCol(team));
        const heatTxt = `HEAT ${Math.floor(B.teams[team].heat)}`;
        f.text(heatTxt, x + colW - textW(heatTxt) - 2, y, HEAT);
        y += 10;
        f.text('    DEALT KILLS', x + colW - 100, y, DIM); y += 8;
        const rows = B.creatures.filter((c) => c.team === team);
        const rowH = Math.max(8, Math.min(13, Math.floor((f.h - 70) / Math.max(1, rows.length))));
        for (const c of rows) {
          if (y + rowH > f.h - 30) { f.text('...', x, y, DIM); break; }
          if (rowH >= 12) this.icon(c.species, x, y, 12, team === 1, c.spawned && !c.alive ? CORPSE_MAP : null);
          const tx = rowH >= 12 ? x + 14 : x;
          const name = c.label.toUpperCase();
          const room = Math.floor((colW - 104 - (tx - x)) / 6);
          const col = !c.spawned ? DIM : c.alive ? TEXT : c.deadHow === 'spellified' ? SPELLED : CORPSE + 20;
          f.text(name.length > room ? name.slice(0, room) : name, tx, y + ((rowH - 7) >> 1), c.spawned ? (c.alive ? TEXT : 56) : DIM);
          void col;
          const st = !c.spawned ? `NEVER CAME (${c.spot})` : `${String(Math.round(c.dealt)).padStart(5)} ${String(c.kills).padStart(5)}`;
          f.text(st, x + colW - 2 - textW(st), y + ((rowH - 7) >> 1), !c.spawned ? DIM : c.alive ? WHITE : DIM);
          y += rowH;
        }
      }
      const by = f.h - 27;
      this.btn('again', 3, by, 90, 24, 'REMATCH', { primary: true });
      this.btn('scout', 96, by, 80, 24, 'NEW MAP');
      this.btn('pick', 179, by, 80, 24, 'NEW TEAM');
      f.text(`SEED ${B.seed}`, Math.max(262, f.w - 3 - textW(`SEED ${B.seed}`)), by + 9, DIM);
    }
    // ==== your own fits and teams ===============================================================
    allTeams() { return this.lib.teams.concat(TM.teams); }
    newId() { return Date.now().toString(36) + this.rand(1e9).toString(36); }
    queueSave(kind, obj) {
      if (kind === 'teams') this.saves.push({ path: 'teams/' + obj.id, data: { name: obj.name, creatures: obj.creatures.map(fitDoc), at: Date.now() } });
      else this.saves.push({ path: 'fits/' + obj.id, data: fitDoc(obj) });
    }
    queueDelete(kind, obj) { this.saves.push({ path: kind + '/' + obj.id, del: true }); }
    load(lib) {
      const ok = (fit) => fit && D.species[fit.species] && Array.isArray(fit.items);
      this.lib.fits = (lib.fits || []).map(fitFrom).filter(ok).map((x) => Object.assign(x, { mine: true }));
      this.lib.teams = (lib.teams || []).map((t) => ({ id: t.id, name: String(t.name || 'TEAM'), mine: true, at: t.at || 0,
        creatures: (t.creatures || []).map(fitFrom).filter(ok) })).sort((a, b) => b.at - a.at);
    }
    // A scrolling list of rows; page buttons appear when it doesn't fit.
    list(key, n, x, y, w, h, rowH, drawRow) {
      let rows = Math.max(1, Math.floor(h / rowH));
      const paged = n > rows;
      if (paged) rows = Math.max(1, Math.floor((h - 26) / rowH));
      const off = Math.max(0, Math.min(this.scroll[key] || 0, Math.max(0, n - rows)));
      this.scroll[key] = off; this.scrollPage[key] = rows;
      for (let i = 0; i < rows && off + i < n; i++) drawRow(off + i, x, y + i * rowH, w, rowH - 2);
      if (paged) {
        const by = y + h - 24, bw = Math.min(70, (w >> 1) - 30);
        this.btn('up:' + key, x, by, bw, 24, 'UP', { disabled: off === 0 });
        this.btn('dn:' + key, x + bw + 2, by, bw, 24, 'DOWN', { disabled: off + rows >= n });
        this.fb.text(`${off + 1}-${Math.min(n, off + rows)} OF ${n}`, x + 2 * bw + 8, by + 9, DIM);
      }
    }
    scrollBy(key, dir) { this.scroll[key] = (this.scroll[key] || 0) + dir * (this.scrollPage[key] || 1); }
    askText(title, text, onSave) { this.note = { title, text, onSave }; this.noteMsg = null; }
    toast(text) { this.noteMsg = { text, ttl: 30 }; }

    actBuild(id) {
      const f = this.fb;
      if (id.startsWith('up:')) return this.scrollBy(id.slice(3), -1);
      if (id.startsWith('dn:')) return this.scrollBy(id.slice(3), 1);
      if (this.screen === 'teams') {
        if (id === 'newTeam') return this.openTeam(this.addTeam({ name: 'NEW TEAM', creatures: [] }));
        if (id.startsWith('my')) return this.openTeam(this.lib.teams[+id.slice(2)]);
        if (id.startsWith('ex')) { const t = TM.teams[+id.slice(2)]; return this.openTeam(this.addTeam({ name: t.name + ' COPY', creatures: clone(t.creatures) })); }
      } else if (this.screen === 'team') {
        const t = this.edit, c = t.creatures[this.editSel];
        if (id.startsWith('row')) { this.editSel = +id.slice(3); return; }
        if (id === 'thermo' && c) {
          const L = this.thermoBox;
          c.spot = Math.max(0, Math.min(1000, Math.round((L.y + L.h - 1 - this.tapAt[1]) / (L.h - 1) * 100) * 10));
          return this.touched();
        }
        if (id.startsWith('heat') && c) { c.spot = Math.max(0, Math.min(1000, c.spot + +id.slice(4))); return this.touched(); }
        if (id === 'zero' && c) { c.spot = 0; return this.touched(); }
        if (id === 'editFit' && c) return this.openFit(clone(c), 'team', (fit) => { t.creatures[this.editSel] = Object.assign(fit, { spot: c.spot }); this.touched(); });
        if (id === 'copyC' && c) { t.creatures.splice(this.editSel + 1, 0, clone(c)); this.editSel++; return this.touched(); }
        if (id === 'removeC' && c) { t.creatures.splice(this.editSel, 1); this.editSel = Math.min(this.editSel, t.creatures.length - 1); return this.touched(); }
        if (id === 'saveC' && c) { this.saveToLibrary(clone(c)); return; }
        if (id === 'add') { this.libFor = 'team'; this.screen = 'library'; return; }
        if (id === 'rename') return this.askText('TEAM NAME', t.name, (v) => { t.name = v.trim().toUpperCase().slice(0, 24) || t.name; this.touched(); });
        if (id === 'delTeam') {
          if (this.confirmDel !== t) { this.confirmDel = t; this.toast('TAP DELETE AGAIN TO DELETE THE TEAM'); return; }
          this.lib.teams.splice(this.lib.teams.indexOf(t), 1); this.queueDelete('teams', t); this.edit = null; this.screen = 'teams';
          if (this.mine === t) this.mine = TM.teams[0];
          if (this.opp === t) this.opp = TM.teams[1];
          return;
        }
        if (id === 'fightWith') { this.flush(); this.mine = t; if (this.opp === t) this.opp = TM.teams[0]; this.screen = 'scout'; return; }
      } else if (this.screen === 'library') {
        const all = this.libraryFits();
        if (id === 'newFit') { this.screen = 'species'; return; }
        if (id.startsWith('lf')) return this.addToTeam(clone(all[+id.slice(2)]));
        if (id.startsWith('le')) { const fit = all[+id.slice(2)]; return this.openFit(clone(fit), 'library', (nf) => { Object.assign(fit, nf, { id: fit.id, mine: true }); this.queueSave('fits', fit); }); }
        if (id.startsWith('ld')) {
          const fit = all[+id.slice(2)];
          if (this.confirmDel !== fit) { this.confirmDel = fit; this.toast('TAP DEL AGAIN TO DELETE THE FIT'); return; }
          this.lib.fits.splice(this.lib.fits.indexOf(fit), 1); this.queueDelete('fits', fit); return;
        }
      } else if (this.screen === 'species') {
        if (id.startsWith('sp')) {
          const sp = Object.keys(D.species)[+id.slice(2)];
          return this.openFit({ label: D.species[sp].name.toUpperCase(), species: sp, items: [] }, this.libFor === 'team' ? 'team' : 'library', (fit) => {
            if (this.libFor === 'team') this.addToTeam(fit, true); else this.saveToLibrary(fit);
          }, true);
        }
      } else if (this.screen === 'fit') return this.actFit(id);
    }
    addTeam(t) { const team = Object.assign(t, { id: this.newId(), mine: true, at: Date.now() }); this.lib.teams.unshift(team); this.queueSave('teams', team); return team; }
    openTeam(t) { this.edit = t; this.editSel = t.creatures.length ? 0 : -1; this.confirmDel = null; this.screen = 'team'; }
    touched() { this.edit.dirty = true; this.confirmDel = null; }
    flush() { const t = this.edit; if (t && t.dirty) { t.dirty = false; t.at = Date.now(); this.queueSave('teams', t); } }
    libraryFits() { return this.lib.fits.concat(Object.values(TM.fits)); }
    addToTeam(fit, fromNew) {
      const t = this.edit;
      delete fit.id; delete fit.mine;
      fit.spot = 0;
      t.creatures.push(fit); this.editSel = t.creatures.length - 1; this.touched();
      this.screen = 'team';
      if (fromNew) this.saveToLibrary(clone(fit), true);
    }
    saveToLibrary(fit, quiet) {
      delete fit.spot;
      const same = this.lib.fits.find((x) => x.label === fit.label && x.species === fit.species);
      if (same) { same.items = fit.items; this.queueSave('fits', same); }
      else { const nf = Object.assign(fit, { id: this.newId(), mine: true }); this.lib.fits.unshift(nf); this.queueSave('fits', nf); }
      if (!quiet) this.toast('SAVED TO YOUR FITS');
    }
    openFit(fit, back, onDone, isNew) {
      this.fitCtx = { fit, back, onDone, isNew, start: JSON.stringify(fit) };
      this.screen = 'fit'; this.pickItem = null; this.slotSel = null;
      const sp = D.species[fit.species].slots;
      this.tab = sp.held ? 'held' : 'worn';
      this.scroll.items = 0;
    }
    closeFit() {
      const ctx = this.fitCtx;
      this.fitCtx = null; this.pickItem = null; this.slotSel = null;
      this.screen = ctx.back === 'team' ? 'team' : 'library';
      if (ctx.isNew || JSON.stringify(ctx.fit) !== ctx.start) ctx.onDone(ctx.fit);
    }
    actFit(id) {
      const ctx = this.fitCtx, fit = ctx.fit;
      if (id === 'fitDone') return this.closeFit();
      if (id === 'fitRename') return this.askText('FIT NAME', fit.label, (v) => { fit.label = v.trim().toUpperCase().slice(0, 24) || fit.label; });
      if (id === 'fitSave') return this.saveToLibrary(clone(fit));
      if (id.startsWith('tab')) { this.tab = id.slice(3); this.scroll.items = 0; this.pickItem = null; return; }
      if (id.startsWith('item')) { const it = D.byId[id.slice(4)]; this.pickItem = it.id; this.slotSel = null; this.pickSize = it.sizes.M ? 'M' : Object.keys(it.sizes)[0]; return; }
      if (id.startsWith('psz')) { this.pickSize = id.slice(3); return; }
      if (id === 'pickX') { this.pickItem = null; return; }
      if (id === 'pickFit') {
        const why = this.whyNot(fit, this.pickItem, this.pickSize);
        if (why) { this.toast(why); return; }
        fit.items.push([this.pickItem, this.pickSize, E.freeSlotFor(fit, this.pickItem)]);
        this.pickItem = null; this.sfx |= 4;
        return;
      }
      if (id === 'slotX') { this.slotSel = null; return; }
      if (id === 'slotRemove') { fit.items.splice(this.slotSel, 1); this.slotSel = null; return; }
      if (id.startsWith('slot')) {
        const [k, idx] = id.slice(4).split(':');
        if (idx === 'e') { this.tab = k; this.scroll.items = 0; this.pickItem = null; this.slotSel = null; return; }
        this.slotSel = +idx; this.pickItem = null; return;
      }
    }
    // Why an item can't go on this fit, or null if it can.
    whyNot(fit, id, size) {
      const it = D.byId[id];
      if (!E.freeSlotFor(fit, id)) {
        const opts = E.slotOptions(fit.species, it), have = D.species[fit.species].slots;
        return opts.some((o) => Object.keys(o).every((k) => o[k] <= have[k])) ? 'NO FREE SLOT FOR IT' : 'THIS SPECIES HAS NO SLOT FOR IT';
      }
      const st = E.computeStats({ species: fit.species, items: fit.items.concat([[id, size, E.freeSlotFor(fit, id)]]) });
      if (st.mindUsed > st.mindMax + 1e-9) return `NOT ENOUGH MIND (${st.mindUsed}/${Math.round(st.mindMax)})`;
      if (st.bodyUsed > st.bodyMax + 1e-9) return `NOT ENOUGH BODY (${st.bodyUsed}/${Math.round(st.bodyMax)})`;
      return null;
    }

    drawTeams() {
      const f = this.fb;
      this.header('MY TEAMS', true);
      const rows = this.lib.teams.map((t, i) => ['my' + i, t, true]).concat(TM.teams.map((t, i) => ['ex' + i, t, false]));
      this.list('teams', rows.length, 3, 16, f.w - 6, f.h - 44, 26, (i, x, y, w, h) => {
        const [id, t, mine] = rows[i], errs = E.teamErrors(t);
        this.btn(id, x, y, w, h, '');
        f.textS(t.name.toUpperCase(), x + 5, y + 4, mine ? GREEN : YELLOW);
        f.text(mine ? (errs.length ? errs[0].toUpperCase().slice(0, 38) : `${t.creatures.length} CREATURES  ${E.teamCost(t)}/${D.budget}`) : 'EXAMPLE: TAP TO COPY IT', x + 5, y + 14, mine && errs.length ? RED : mine ? TEXT : DIM);
        this.teamIcons(t, x + 160, y + 6, w - 164, true);
      });
      this.btn('newTeam', 3, f.h - 26, 110, 24, 'NEW TEAM', { primary: true });
      f.text('YOUR TEAMS ARE KEPT IN THIS PAGE AND CAN BE FOUGHT AGAINST.', 118, f.h - 17, DIM);
    }
    drawTeam() {
      const f = this.fb, t = this.edit, cost = E.teamCost(t), errs = E.teamErrors(t);
      this.header('TEAM: ' + t.name.toUpperCase(), true);
      // the thermometer: tap it to place the selected creature
      const th = { x: 6, y: 18, w: 10, h: f.h - 18 - 32 };
      this.thermoBox = th;
      this.buttons.push({ id: 'thermo', x: 0, y: th.y - 2, w: 30, h: th.h + 4, invisible: true });
      f.rect(th.x, th.y, th.w, th.h, INK); f.rect(th.x + 1, th.y + 1, th.w - 2, th.h - 2, UI0);
      for (let k = 0; k <= 10; k++) { const yy = th.y + th.h - 1 - Math.round((th.h - 2) * k / 10); f.rect(th.x + th.w, yy, k % 5 ? 2 : 4, 1, DIM); }
      t.creatures.forEach((c, i) => {
        const yy = th.y + th.h - 1 - Math.round((th.h - 2) * c.spot / D.heatMax);
        const sel = i === this.editSel;
        f.rect(th.x + 1, yy, th.w - 2, 1, sel ? YELLOW : SPEC_COL[c.species][0]);
        if (sel) { f.rect(th.x - 3, yy - 1, 3, 3, YELLOW); f.rect(th.x + th.w, yy - 1, 3, 3, YELLOW); }
      });
      // the roster
      const rx = 32, panelW = Math.min(170, Math.max(140, f.w - 330)), rw = f.w - rx - panelW - 6;
      this.list('team', t.creatures.length, rx, 16, rw, f.h - 16 - 30, 26, (i, x, y, w, h) => {
        const c = t.creatures[i], st = E.computeStats(c);
        this.btn('row' + i, x, y, w, h, '', { on: i === this.editSel });
        this.icon(c.species, x + 2, y + 4, 16, false);
        const room = Math.floor((w - 22) / 6);
        f.text(c.label.toUpperCase().slice(0, room), x + 20, y + 4, st.ok ? WHITE : RED);
        const base = E.fitCost(c), placed = E.placedCost(c);
        const line = `HEAT ${c.spot}  ${base}${placed !== base ? '>' + placed : ''} PTS`;
        f.text(line.slice(0, room), x + 20, y + 14, HEAT);
      });
      if (!t.creatures.length) f.text('NO CREATURES YET: TAP ADD', rx + 4, 24, DIM);
      // the selected creature's controls
      const px = f.w - panelW - 3, c = t.creatures[this.editSel];
      if (c) {
        const st = E.computeStats(c);
        f.textS(c.label.toUpperCase().slice(0, Math.floor(panelW / 6)), px, 17, YELLOW);
        f.text(`${D.species[c.species].name.toUpperCase()}, HEAT ${c.spot}`.slice(0, Math.floor(panelW / 6)), px, 27, TEXT);
        f.text(`${E.fitCost(c)} PTS, HERE ${E.placedCost(c)}`.slice(0, Math.floor(panelW / 6)), px, 36, HEAT);
        if (!st.ok) f.text(st.errors[0].toUpperCase().slice(0, Math.floor(panelW / 6)), px, 45, RED);
        const bw = Math.floor((panelW - 6) / 4);
        ['-50', '-10', '+10', '+50'].forEach((d, i) => this.btn('heat' + d, px + i * (bw + 2), 55, bw, 24, d));
        const hw = Math.floor((panelW - 2) / 2);
        this.btn('zero', px, 81, hw, 24, 'HEAT 0');
        this.btn('editFit', px + hw + 2, 81, hw, 24, 'EDIT FIT', { primary: true });
        this.btn('copyC', px, 107, hw, 24, 'COPY');
        this.btn('removeC', px + hw + 2, 107, hw, 24, 'REMOVE');
        this.btn('saveC', px, 133, panelW, 24, 'SAVE TO MY FITS');
        f.text('OR TAP THE THERMOMETER', px, 161, DIM);
        f.text('TO PLACE IT.', px, 170, DIM);
      } else f.text('TAP A CREATURE', px, 20, DIM);
      // the team bar
      const by = f.h - 27;
      this.btn('add', rx, by, 60, 24, 'ADD', { primary: true });
      this.btn('rename', rx + 62, by, 60, 24, 'RENAME');
      this.btn('delTeam', rx + 124, by, 60, 24, this.confirmDel === t ? 'SURE?' : 'DELETE');
      this.btn('fightWith', f.w - 74, by, 71, 24, 'FIGHT', { primary: true, disabled: errs.length > 0 });
      const msg = errs.length ? errs[0].toUpperCase() : `${cost}/${D.budget} PTS, ${t.creatures.length} CREATURES`;
      const room = Math.floor((f.w - 78 - (rx + 188)) / 6);
      f.text(msg.slice(0, room), rx + 188, by + 4, errs.length ? RED : cost > D.budget ? RED : TEXT);
      if (errs.length > 1 && room > 4) f.text(`(+${errs.length - 1} MORE)`.slice(0, room), rx + 188, by + 14, RED);
      else f.text(`${D.budget - cost} LEFT`.slice(0, room), rx + 188, by + 14, DIM);
    }
    drawLibrary() {
      const f = this.fb, all = this.libraryFits();
      this.header('ADD A CREATURE', true);
      this.btn('newFit', f.w - 120, 1, 80, 11, 'NEW FIT');
      this.list('lib', all.length, 3, 16, f.w - 6, f.h - 18, 26, (i, x, y, w, h) => {
        const fit = all[i], st = E.computeStats(fit);
        this.btn('lf' + i, x, y, w, h, '');
        this.icon(fit.species, x + 2, y + 4, 16, false);
        f.text(fit.label.toUpperCase().slice(0, 28), x + 20, y + 4, fit.mine ? GREEN : WHITE);
        f.text(`${D.species[fit.species].name.toUpperCase()}, ${E.fitCost(fit)} PTS${st.ok ? '' : ', ' + st.errors[0].toUpperCase()}`.slice(0, Math.floor((w - 90) / 6)), x + 20, y + 14, st.ok ? DIM : RED);
        if (fit.mine) { this.btn('le' + i, x + w - 82, y + 1, 40, h - 2, 'EDIT'); this.btn('ld' + i, x + w - 41, y + 1, 40, h - 2, this.confirmDel === fit ? 'SURE' : 'DEL'); }
        else f.text('EXAMPLE', x + w - 46, y + 9, DIM);
      });
    }
    drawSpecies() {
      const f = this.fb, keys = Object.keys(D.species);
      this.header('NEW FIT: PICK A SPECIES', true);
      this.list('species', keys.length, 3, 16, f.w - 6, f.h - 18, 26, (i, x, y, w, h) => {
        const sp = D.species[keys[i]];
        this.btn('sp' + i, x, y, w, h, '');
        this.icon(keys[i], x + 2, y + 4, 16, false);
        f.text(`${sp.name.toUpperCase()}  ${sp.size}X${sp.size}  ${sp.points} PTS`, x + 20, y + 4, YELLOW);
        f.text(`HELD ${sp.slots.held} WORN ${sp.slots.worn} INT ${sp.slots.internal}  MIND ${sp.mind} BODY ${sp.body}  SPEED ${sp.speed}`.slice(0, Math.floor((w - 24) / 6)), x + 20, y + 14, TEXT);
      });
    }

    // ---- the fitting window, after EVE's: items on the left, slots in a ring, stats on the right ----
    drawFit() {
      const f = this.fb, ctx = this.fitCtx, fit = ctx.fit, st = E.computeStats(fit), sp = D.species[fit.species];
      f.rect(0, 0, f.w, 12, PANEL_HI); f.rect(0, 12, f.w, 1, INK);
      this.btn('fitDone', 1, 1, 40, 11, 'DONE');
      f.textS(fit.label.toUpperCase().slice(0, Math.floor((f.w - 230) / 6)), 45, 3, YELLOW);
      this.btn('fitRename', f.w - 186, 1, 56, 11, 'RENAME');
      this.btn('fitSave', f.w - 128, 1, 88, 11, 'SAVE TO FITS');
      this.btn('note', f.w - 37, 1, 36, 11, 'NOTE');
      // items, by slot type
      const bw = Math.min(170, Math.max(132, Math.floor(f.w * 0.29)));
      const tw = Math.floor((bw - 4) / 3);
      [['held', 'HELD'], ['worn', 'WORN'], ['internal', 'INT']].forEach(([k, l], i) => this.btn('tab' + k, 2 + i * (tw + 2), 15, tw, 22, `${l} ${this.slotsLeft(fit, st, k)}`, { on: this.tab === k }));
      const items = D.items.filter((it) => slotKinds(it).includes(this.tab)).sort((a, b) => (a.fancy ? 1 : 0) - (b.fancy ? 1 : 0));
      this.list('items', items.length, 2, 39, bw, f.h - 41, 24, (i, x, y, w, h) => {
        const it = items[i];
        const can = E.slotOptions(fit.species, it).some((o) => Object.keys(o).every((k) => o[k] <= sp.slots[k]));
        this.btn('item' + it.id, x, y, w, h, '', { on: this.pickItem === it.id });
        f.text(it.name.toUpperCase().slice(0, Math.floor((w - 8) / 6)), x + 4, y + 3, !can ? DIM : it.fancy ? YELLOW : WHITE);
        f.text((Object.keys(it.sizes).join(' ').replace('-', '') + '  ' + KIND[it.kind] + (it.slot === 'held+worn' ? ' +WORN' : it.slot === 'held2' ? ' X2' : '')).slice(0, Math.floor((w - 8) / 6)), x + 4, y + 12, DIM);
      });
      // the ring of slots around the creature
      const statW = Math.min(170, Math.max(140, Math.floor(f.w * 0.3)));
      const rx0 = bw + 6, rx1 = f.w - statW - 6;
      const cx = (rx0 + rx1) >> 1, cy = 15 + ((f.h - 15 - 26) >> 1);
      const R = Math.max(40, Math.min(84, Math.floor(Math.min(rx1 - rx0, f.h - 15 - 26) / 2) - 12));
      const kinds = ['held', 'worn', 'internal'];
      const n = kinds.reduce((a, k) => a + sp.slots[k], 0);
      const step = Math.min(30, 360 / (n + 3));
      const fill = { held: [], worn: [], internal: [] };
      fit.items.forEach((e, idx) => { const u = E.slotUse(fit.species, e); for (const k in u) for (let j = 0; j < u[k]; j++) fill[k].push({ idx, e, first: j === 0 && k === Object.keys(u)[0] }); });
      let a = -90 - (sp.slots.held - 1) * step / 2;
      f.dither(cx - R + 4, cy - R + 4, 2 * R - 8, 2 * R - 8, PANEL, 0);
      for (const k of kinds) {
        for (let j = 0; j < sp.slots[k]; j++) {
          const bx = Math.round(cx + R * Math.cos(a * Math.PI / 180)) - 10, by = Math.round(cy + R * Math.sin(a * Math.PI / 180)) - 10;
          const slot = fill[k][j];
          const col = k === 'held' ? 30 : k === 'worn' ? 25 : 46;
          if (slot) {
            const sel = this.slotSel === slot.idx;
            this.btn('slot' + k + ':' + slot.idx, bx, by, 20, 20, '', { on: sel });
            f.rect(bx + 1, by + 18, 18, 1, col);
            const ab = ABBR[slot.e[0]] || '???';
            if (slot.first) { f.text(ab, bx + 1, by + 3, WHITE); if (slot.e[1] !== '-') f.num(slot.e[1], bx + 15, by + 12, YELLOW); }
            else f.text('++', bx + 4, by + 7, DIM);
          } else {
            this.btn('slot' + k + ':e', bx, by, 20, 20, '', {});
            f.rect(bx + 2, by + 2, 16, 16, UI0); f.frame(bx + 4, by + 4, 12, 12, col);
          }
          a += step;
        }
        a += step;
      }
      const S = portrait(fit.species).w <= 2 * R - 30 ? portrait(fit.species) : sprite(fit.species);
      f.blit(S, cx - (S.w >> 1), cy - (S.h >> 1) - 8, false);
      f.textC(sp.name.toUpperCase(), cx, cy + (S.h >> 1) - 4, TEXT);
      f.textC(`${E.fitCost(fit)} PTS`, cx, cy + (S.h >> 1) + 6, HEAT);
      // mind and body, the CPU and powergrid
      const mbW = Math.min(2 * R + 20, rx1 - rx0), mbx = cx - (mbW >> 1), mby = f.h - 24;
      this.meter(mbx, mby, mbW, 'MIND', st.mindUsed, st.mindMax, 36);
      this.meter(mbx, mby + 11, mbW, 'BODY', st.bodyUsed, st.bodyMax, 30);
      // the numbers
      const sx = f.w - statW - 2;
      const L = this.fitLines(fit, st), room = Math.floor(statW / 6);
      let y = 16;
      for (const [txt, col] of L) {
        for (const line of wrap(txt, room)) { if (y > f.h - 9) break; f.text(line, sx, y, col); y += 9; }
      }
      if (this.pickItem) this.itemPopup(fit);
      else if (this.slotSel != null && fit.items[this.slotSel]) this.slotPopup(fit);
    }
    slotsLeft(fit, st, k) { return D.species[fit.species].slots[k] - st.slots[k]; }
    meter(x, y, w, label, used, max, col) {
      const f = this.fb, over = used > max + 1e-9;
      f.text(label, x, y + 1, over ? RED : TEXT);
      const bx = x + 30, bw = w - 30 - 54;
      f.rect(bx, y, bw, 9, INK); f.rect(bx + 1, y + 1, bw - 2, 7, UI0);
      const k = Math.min(bw - 2, Math.round((bw - 2) * used / Math.max(1, max)));
      f.rect(bx + 1, y + 1, k, 7, over ? RED : col);
      const s = `${used}/${Math.round(max)}`;
      f.text(s, x + w - textW(s), y + 1, over ? RED : TEXT);
    }
    fitLines(fit, st) {
      const L = [];
      L.push([`HP ${st.maxHp}${st.hpRegen ? ' +' + fmt(st.hpRegen) + '/S' : ''}`, HP]);
      L.push([`MANA ${st.maxMana}${st.manaRegen ? ' +' + fmt(st.manaRegen) + '/S' : ''}`, EL.cold]);
      L.push([`DODGE ${Math.round(st.dodge)}  SPEED ${fmt(st.speed)}`, TEXT]);
      const drs = Object.entries(st.dr).filter(([, v]) => v > 0).map(([t, v]) => DRN[t] + ' ' + fmt(v));
      if (drs.length) L.push(['DR ' + drs.join(' '), TEXT]);
      const mods = [];
      if (st.accPct) mods.push(`ACC +${fmt(st.accPct)}%`);
      if (st.weaponPct) mods.push(`WEAPON +${fmt(st.weaponPct)}%`);
      if (st.spellPct) mods.push(`SPELL +${fmt(st.spellPct)}%`);
      if (st.atkSpeedPct) mods.push(`ATK SPEED +${fmt(st.atkSpeedPct)}%`);
      if (st.poisonOnHit) mods.push(`POISON ${fmt(st.poisonOnHit)}/HIT`);
      if (st.fervorPct) mods.push(`HEAT ${fmt(st.fervorPct)}% OF DMG TAKEN`);
      if (mods.length) L.push([mods.join(', '), TEXT]);
      for (const act of st.actions) L.push([act.name.toUpperCase() + ': ' + actionText(act, st), YELLOW]);
      for (const au of st.auras) L.push([D.byId[au.itemId].name.toUpperCase() + ': ' + auraText(au), YELLOW]);
      if (!st.actions.length) L.push(['NO ACTIONS: FIT A WEAPON, SPELL OR HEAT ITEM', DIM]);
      for (const e of st.errors) L.push([e.toUpperCase(), RED]);
      L.push([D.species[fit.species].passive.toUpperCase(), DIM]);
      return L;
    }
    popupBox(w, h) {
      const f = this.fb, x = (f.w - w) >> 1, y = Math.max(14, (f.h - h) >> 1);
      f.rect(x - 1, y - 1, w + 2, h + 2, INK); f.rect(x, y, w, h, PANEL); f.frame(x, y, w, h, YELLOW);
      this.buttons.push({ id: 'popupBg', x, y, w, h, invisible: true });
      return [x, y];
    }
    itemPopup(fit) {
      const f = this.fb, it = D.byId[this.pickItem], v = it.sizes[this.pickSize];
      const w = Math.min(f.w - 20, 260), room = Math.floor((w - 12) / 6);
      const lines = [[`${SLOTN[it.slot]}, ${KIND[it.kind]}${it.fancy ? ', FANCY' : ''}`, DIM], [`MIND ${v.mind}  BODY ${v.body}  ${v.points} PTS`, TEXT]].concat(itemText(it, v).map((t) => [t, YELLOW]));
      const wrapped = [];
      for (const [t, c] of lines) for (const l of wrap(t, room)) wrapped.push([l, c]);
      const why = this.whyNot(fit, it.id, this.pickSize);
      const h = 14 + 28 + wrapped.length * 9 + 30 + (why ? 10 : 0);
      const [x, y] = this.popupBox(w, h);
      f.textS(it.name.toUpperCase(), x + 6, y + 5, YELLOW);
      this.btn('pickX', x + w - 26, y + 2, 24, 24, 'X');
      const sizes = Object.keys(it.sizes);
      if (sizes[0] !== '-') sizes.forEach((sz, i) => this.btn('psz' + sz, x + 6 + i * 28, y + 16, 26, 22, sz, { on: sz === this.pickSize }));
      let yy = y + 16 + (sizes[0] !== '-' ? 26 : 0);
      for (const [l, c] of wrapped) { f.text(l, x + 6, yy, c); yy += 9; }
      if (why) { f.text(why.slice(0, room), x + 6, yy + 1, RED); yy += 10; }
      this.btn('pickFit', x + 6, yy + 3, w - 12, 24, 'FIT IT', { primary: !why, disabled: !!why });
    }
    slotPopup(fit) {
      const f = this.fb, e = fit.items[this.slotSel], it = D.byId[e[0]], v = it.sizes[e[1]];
      const w = Math.min(f.w - 20, 240), room = Math.floor((w - 12) / 6);
      const wrapped = [];
      for (const t of [`MIND ${v.mind}  BODY ${v.body}  ${v.points} PTS`].concat(itemText(it, v))) for (const l of wrap(t, room)) wrapped.push(l);
      const [x, y] = this.popupBox(w, 22 + wrapped.length * 9 + 32);
      f.textS(it.name.toUpperCase() + (e[1] !== '-' ? ' ' + e[1] : ''), x + 6, y + 6, YELLOW);
      this.btn('slotX', x + w - 26, y + 2, 24, 24, 'X');
      let yy = y + 20;
      for (const l of wrapped) { f.text(l, x + 6, yy, TEXT); yy += 9; }
      this.btn('slotRemove', x + 6, yy + 4, w - 12, 24, 'REMOVE IT');
    }
    drawNote() {
      const f = this.fb;
      if (this.noteMsg) {
        const tw = textW(this.noteMsg.text) + 10, tx = (f.w - tw) >> 1;
        f.rect(tx - 1, 13, tw + 2, 13, INK); f.rect(tx, 14, tw, 11, PANEL); f.frame(tx, 14, tw, 11, GREEN);
        f.textC(this.noteMsg.text, f.w >> 1, 16, GREEN);
        if (--this.noteMsg.ttl <= 0) this.noteMsg = null;
      }
      if (!this.note) return;
      const h = 40;
      f.rect(0, 0, f.w, h, INK); f.rect(1, 1, f.w - 2, h - 2, PANEL); f.frame(1, 1, f.w - 2, h - 2, YELLOW);
      f.textS(this.note.title, 5, 4, YELLOW);
      const room = Math.floor((f.w - 70) / 6);
      const t = this.note.text;
      const shown = (t.length > room - 1 ? t.slice(t.length - room + 1) : t) + ((this.frameNo >> 2) & 1 ? '_' : ' ');
      f.text(shown, 5, 17, WHITE);
      this.btn('noteSave', f.w - 64, 13, 34, 24, 'SAVE', { primary: true });
      this.btn('noteX', f.w - 28, 13, 24, 24, 'X');
    }
  }

  function create(seed, size) {
    const g = new Game(seed >>> 0, size.w, size.h);
    let out = null;
    return {
      game: g,
      size: () => [g.fb.w, g.fb.h],
      resize: (w, h) => { g.resize(w, h); g.draw(); },
      setTouch: (t) => { g.touch = t; },
      move: (x, y) => g.move(x, y),
      button: (b, down, x, y) => { if (b === 0) { g.move(x, y); g.press(!!down, x, y); } },
      wheel: () => {},
      key: (code) => g.key(code),
      char: (cp) => g.char(cp),
      typing: () => !!g.note,
      setNote: (t) => { if (g.note) g.note.text = t.slice(0, 300); },
      noteText: () => (g.note ? g.note.text : ''),
      load: (lib) => g.load(lib),
      takeSaves: () => g.saves.splice(0),
      takeOutbox: () => g.outbox.splice(0),
      noteFailed: () => { g.noteMsg = { text: 'NOTE NOT SAVED (KEPT ON THIS DEVICE)', ttl: 45 }; },
      takeSfx: () => { const s = g.sfx; g.sfx = 0; return s; },
      frame: () => g.frame(),
      pause: () => { if (g.screen === 'battle') g.speed = 0; },
      present: (n) => {
        const len = g.fb.w * n * g.fb.h * n * 4;
        if (!out || out.length !== len) out = new Uint8ClampedArray(len);
        g.fb.present(new Uint32Array(out.buffer), n, g.lines);
        return out;
      },
      cursor: (n) => {
        const S = [
          'o.........', 'oo........', 'owo.......', 'owwo......', 'owwwo.....', 'owwwwo....', 'owwwwwo...', 'owwwwwwo..',
          'owwwwoooo.', 'owwowo....', 'owo.owo...', 'oo..owo...', 'o....owo..', '.....oo...',
        ];
        const w = 10 * n, h = S.length * n, px = new Uint8ClampedArray(w * h * 4);
        S.forEach((row, y) => [...row].forEach((ch, x) => {
          if (ch === '.') return;
          const c = PAL[ch === 'o' ? INK : WHITE];
          for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
            const o = ((y * n + j) * w + x * n + i) * 4;
            px[o] = (c >> 16) & 255; px[o + 1] = (c >> 8) & 255; px[o + 2] = c & 255; px[o + 3] = 255;
          }
        }));
        return { px, w, h };
      },
    };
  }
  return { create, sprite, portrait, T };
})();
if (typeof module !== 'undefined') module.exports = CreatureFitter;
