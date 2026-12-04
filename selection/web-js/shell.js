{
  // The page around Selection (after quiet-survey/web-js/shell.js):
  //  - the 400x300 frame at the largest whole-number scale N in true physical pixels, centred
  //    on black; on a phone held upright it is drawn turned a quarter, pixel for pixel, so it
  //    fills the long side (turn the phone left to play),
  //  - mouse, touch and key input latched in order and mapped back through the turn,
  //  - a steady 15 FPS clock that stops when the page is hidden,
  //  - a few quiet sound effects (no soundtrack in this page),
  //  - feedback and the play log saved to this artifact's store (autopilot/kit/store.js).
  const TICK_MS = 1000 / 15;
  const canvas = document.getElementById('screen');
  const ctx = canvas.getContext('2d', { alpha: false });
  const noteBox = document.getElementById('note');
  const noteForm = document.getElementById('noteform');
  const coarse = matchMedia('(pointer: coarse)').matches;

  const w = Selection.create((Math.random() * 0xffffffff) >>> 0);
  let FW = w.FB_W, FH = w.FB_H;   // the frame's size: 400x300, or the phone's own shape
  if (coarse) w.setTouch(true);

  const BUILD = 'selection __BUILD__';
  const store = ArcadeStore.create({ game: 'selection', build: BUILD, onFail: () => w.noteFailed() });

  let N = 1, offX = 0, offY = 0, dpr = 1, turned = false, image = null, typingOnPhone = false, touchMode = coarse;

  function screenPx() {
    const d = window.devicePixelRatio || 1;
    return [Math.max(1, Math.round(window.innerWidth * d)), Math.max(1, Math.round(window.innerHeight * d)), d];
  }
  function layout() {
    if (typingOnPhone) return;
    const [W, H, d] = screenPx();
    dpr = d;
    canvas.width = W;
    canvas.height = H;
    canvas.style.width = W / dpr + 'px';
    canvas.style.height = H / dpr + 'px';
    turned = touchMode && H > W;
    const along = turned ? H : W, across = turned ? W : H;
    if (touchMode) {
      // AGENTS.md rule 7: scale first, then a frame of the screen's own shape, never taller than
      // wide. Lower N while the frame is narrower than this game needs (the tank plus its buttons).
      N = Math.max(1, Math.round(across / 235));
      for (;;) {
        FW = Math.min(640, Math.floor(along / N));
        FH = Math.min(360, Math.floor(across / N), FW);
        if ((FW >= 480 && FH >= 180) || N === 1) break;
        N--;
      }
      w.setFrame({ fw: FW, fh: FH });
    } else {
      w.setFrame(null);
      FW = w.FB_W; FH = w.FB_H;
      N = Math.max(1, Math.min(Math.floor(along / FW), Math.floor(across / FH)));
    }
    const iw = turned ? FH * N : FW * N, ih = turned ? FW * N : FH * N;
    offX = Math.floor((W - iw) / 2);
    offY = Math.floor((H - ih) / 2);
    ctx.fillStyle = '#000';
    ctx.fillRect(0, 0, W, H);
    image = ctx.createImageData(iw, ih);
    makeCursor();
    draw();
  }
  function draw() {
    const src = w.present(N);
    if (!turned) {
      image.data.set(src);
    } else {
      // a quarter turn clockwise, whole pixels: the frame's top runs down the right edge
      const s = new Uint32Array(src.buffer), d = new Uint32Array(image.data.buffer);
      const SW = FW * N, SH = FH * N;
      for (let sy = 0; sy < SH; sy++) {
        const dx = SH - 1 - sy;
        let si = sy * SW;
        for (let sx = 0; sx < SW; sx++) d[sx * SH + dx] = s[si++];
      }
    }
    ctx.putImageData(image, offX, offY);
  }
  // The pointer is the OS cursor, made from the game's pointer sprite at scale N; it is never
  // drawn into the frame. A turned frame keeps the plain arrow.
  function makeCursor() {
    canvas.style.cursor = '';
    if (turned || touchMode) return;
    const { px, w: cw, h: ch } = w.cursor(N);
    const c = document.createElement('canvas');
    c.width = cw;
    c.height = ch;
    c.getContext('2d').putImageData(new ImageData(px, cw, ch), 0, 0);
    const url = c.toDataURL('image/png');
    canvas.style.cursor = `image-set(url("${url}") ${dpr}x) 0 0, auto`;
    if (!canvas.style.cursor) canvas.style.cursor = `-webkit-image-set(url("${url}") ${dpr}x) 0 0, auto`;
    if (!canvas.style.cursor) canvas.style.cursor = `url("${url}") 0 0, auto`;
  }
  window.addEventListener('resize', layout);
  window.addEventListener('orientationchange', () => setTimeout(layout, 50));

  // ---- input ----------------------------------------------------------------------------------
  function logical(e) {
    const px = e.clientX * dpr - offX, py = e.clientY * dpr - offY;
    if (!turned) return [Math.floor(px / N), Math.floor(py / N)];
    return [Math.floor(py / N), Math.floor((FH * N - 1 - px) / N)];
  }
  canvas.addEventListener('pointermove', (e) => { const [x, y] = logical(e); w.move(x, y); });
  canvas.addEventListener('pointerdown', (e) => {
    const t = e.pointerType === 'touch' || e.pointerType === 'pen';
    if (t !== touchMode && (t || !coarse)) { touchMode = t; w.setTouch(t); layout(); }
    try { canvas.setPointerCapture(e.pointerId); } catch (_) {}
    if (!touchMode) canvas.focus();
    const [x, y] = logical(e);
    w.move(x, y);
    w.button(e.button === 2 ? 2 : 0, 1, x, y);
    noteKeyboard(true);
    gesture();
    e.preventDefault();
  });
  canvas.addEventListener('pointerup', (e) => { const [x, y] = logical(e); w.button(e.button === 2 ? 2 : 0, 0, x, y); noteKeyboard(true); });
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());

  const SPECIAL = { Enter: 2, NumpadEnter: 2, Escape: 3, Backspace: 4, ArrowLeft: 5, ArrowRight: 6, ArrowUp: 7, ArrowDown: 8, F2: 9 };
  window.addEventListener('keydown', (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.target === noteBox) {
      if (e.key === 'Escape') { w.key(3); noteKeyboard(false); }
      return;
    }
    const code = SPECIAL[e.code] ?? SPECIAL[e.key];
    if (code) {
      e.preventDefault();
      if (!e.repeat || code === 4 || code === 5 || code === 6) w.key(code);
    } else if (e.key.length === 1) {
      e.preventDefault();
      if (!e.repeat || w.typing()) w.char(e.key.codePointAt(0));
    } else {
      return;
    }
    gesture();
  });
  document.addEventListener('visibilitychange', () => { if (document.hidden) w.pause(); });

  // A note on a phone: the hidden text box brings up the keyboard (focus only works in a tap).
  function noteKeyboard(tapped) {
    if (!touchMode) return;
    if (w.typing()) {
      if (!typingOnPhone) { typingOnPhone = true; noteBox.value = ''; }
      if (tapped && document.activeElement !== noteBox) { try { noteBox.focus({ preventScroll: true }); } catch (_) { noteBox.focus(); } }
    } else if (typingOnPhone) {
      typingOnPhone = false;
      noteBox.blur();
      noteBox.value = '';
      layout();
    }
  }
  noteBox.addEventListener('input', () => w.setNote(noteBox.value));
  noteForm.addEventListener('submit', (e) => { e.preventDefault(); w.setNote(noteBox.value); w.key(2); noteKeyboard(false); });

  // ---- saving feedback and the play log -------------------------------------------------------
  function save() {
    for (const entry of w.takeOutbox()) {
      entry.input = touchMode ? 'touch' : 'mouse';
      entry.screen = `${window.innerWidth}x${window.innerHeight} @${dpr} N=${N}${turned ? ' turned' : ''}`;
      store.feedback(entry);
    }
    const log = w.takeLog();
    for (const ev of log) {
      store.play(ev);
      if (ev.what === 'result' || ev.what === 'end') store.flush();
    }
  }
  window.addEventListener('pagehide', () => store.flush());

  // ---- quiet sound effects: soft plucks and drips, like a glass tank in a quiet room ----------
  let ac = null;
  const VOL = 0.5;
  function gesture() {
    try {
      if (!ac) ac = new (window.AudioContext || window.webkitAudioContext)();
      if (ac.state === 'suspended') ac.resume();
    } catch (_) {}
  }
  function tone(freq, start, dur, vol, type = 'sine', to = freq) {
    const t = ac.currentTime + start;
    const o = ac.createOscillator(), g = ac.createGain();
    o.type = type;
    o.frequency.setValueAtTime(freq, t);
    o.frequency.exponentialRampToValueAtTime(Math.max(20, to), t + dur);
    g.gain.setValueAtTime(vol * VOL, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g).connect(ac.destination);
    o.start(t);
    o.stop(t + dur + 0.02);
  }
  function noise(start, dur, vol, cutoff) {
    const t = ac.currentTime + start;
    const len = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / len);
    const s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain();
    f.type = 'lowpass';
    f.frequency.value = cutoff;
    g.gain.value = vol * VOL;
    s.buffer = buf;
    s.connect(f).connect(g).connect(ac.destination);
    s.start(t);
  }
  const X = Selection.SFX;
  let lastBirth = 0;
  function sfx(bits) {
    if (!ac || ac.state !== 'running' || !bits) return;
    const now = ac.currentTime;
    if (bits & X.CLICK) tone(1800, 0, 0.02, 0.012, 'square');
    if ((bits & X.BIRTH) && now - lastBirth > 0.18) { lastBirth = now; tone(1320 + Math.random() * 300, 0, 0.06, 0.008, 'triangle'); }
    if (bits & X.SPOT) noise(0, 0.08, 0.012, 1800);
    if (bits & X.EATEN) { tone(140, 0, 0.12, 0.04, 'square', 70); noise(0, 0.1, 0.02, 600); }
    if (bits & X.BLOCK) { tone(900, 0, 0.04, 0.025, 'square', 700); tone(600, 0.04, 0.05, 0.02, 'square', 500); }
    if (bits & X.REFUGE) tone(420, 0, 0.12, 0.02, 'sine', 300);
    if (bits & X.DROWN) { tone(500, 0, 0.08, 0.02, 'sine', 900); tone(600, 0.09, 0.08, 0.015, 'sine', 1100); }
    if (bits & X.FROZEN) tone(2200, 0, 0.18, 0.012, 'sine', 1600);
    if (bits & X.WAVE) { tone(220, 0, 0.18, 0.03, 'triangle', 200); tone(165, 0.2, 0.25, 0.03, 'triangle', 150); }
    if (bits & X.WINTER) noise(0, 1.2, 0.02, 900);
    if (bits & X.FLOOD) noise(0, 1.4, 0.03, 400);
    if (bits & X.WIN) { tone(523, 0, 0.12, 0.03, 'triangle'); tone(659, 0.12, 0.12, 0.03, 'triangle'); tone(784, 0.24, 0.24, 0.03, 'triangle'); }
    if (bits & X.LOSE) tone(220, 0, 0.5, 0.04, 'triangle', 130);
  }

  // For tests: #debug exposes the game as window.sel, and window.selStep(n) runs n frames.
  if (location.hash === '#debug') {
    window.sel = w;
    window.selStep = (n = 1) => { for (let i = 0; i < n; i++) { w.frame(); sfx(w.takeSfx()); save(); } draw(); };
    window.selLayout = () => ({ N, turned, offX, offY, dpr, fw: FW, fh: FH, cut: w.game.cut });
  }

  // ---- the 15 FPS loop --------------------------------------------------------------------------
  layout();
  let last = performance.now(), acc = 0;
  function loop(now) {
    acc = Math.min(acc + (now - last), 250);
    last = now;
    let ran = false;
    while (acc >= TICK_MS) {
      acc -= TICK_MS;
      w.frame();
      sfx(w.takeSfx());
      save();
      noteKeyboard(false);
      ran = true;
    }
    if (ran) draw();
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
}
