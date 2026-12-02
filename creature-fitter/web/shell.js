{
  // The page around the game (Worldspan's phone shell, adapted):
  //  - sizes the frame to the screen's own shape at an exact integer scale N in true physical
  //    pixels, so it fills the screen to within N-1 pixels (the field follows the frame);
  //    on a phone held upright it draws the frame turned a quarter so it fills the long side
  //    (turn the phone left to play),
  //  - latches mouse, touch and key input in order, mapping it back through the turn,
  //  - runs the game at a steady 15 FPS and pauses it when the page is hidden,
  //  - plays a few quiet sound effects,
  //  - saves feedback notes to this artifact's own store.
  // On a desktop the frame is the DOS rules' 640x360 at the largest whole scale, on a black bezel.
  const TICK_MS = 1000 / 15;

  const canvas = document.getElementById('screen');
  const ctx = canvas.getContext('2d', { alpha: false });
  const noteBox = document.getElementById('note');
  const noteForm = document.getElementById('noteform');
  const coarse = matchMedia('(pointer: coarse)').matches;

  // ---- physical pixels, the frame, the integer scale and the turn -------------------------
  // A game pixel is about 1/235 of the screen's short side (5 phone pixels on an upright
  // iPhone), the frame takes the screen's shape at that scale, and it never gets narrower than
  // 360 (the narrowest screen) or bigger than 640x360.
  function fit(W, H) {
    if (!coarse) {
      const n = Math.floor(Math.min(W / 640, H / 360));
      if (n >= 1) return { n, fw: 640, fh: 360, t: false };
    }
    const t = coarse && H > W;
    const along = t ? H : W, across = t ? W : H;
    let n = Math.max(1, Math.round(Math.min(along, across) / 235));
    while (n > 1 && Math.floor(along / n) < 360) n--;
    const fw = Math.min(640, Math.floor(along / n));
    const fh = Math.max(1, Math.min(360, Math.floor(across / n), fw));
    return { n, fw, fh, t };
  }
  function screenPx() {
    const d = window.devicePixelRatio || 1;
    return [Math.max(1, Math.round(window.innerWidth * d)), Math.max(1, Math.round(window.innerHeight * d)), d];
  }
  const first = fit(...screenPx());
  const w = CreatureFitter.create((Math.random() * 0xffffffff) >>> 0, { w: first.fw, h: first.fh });
  let [FB_W, FB_H] = w.size();
  if (coarse) w.setTouch(true);

  let N = 1, offX = 0, offY = 0, dpr = 1, turned = false, image = null, typingOnPhone = false;

  function layout() {
    // The phone's keyboard resizes the page while a note is typed: hold the picture still.
    if (typingOnPhone) return;
    const [W, H, d] = screenPx();
    dpr = d;
    canvas.width = W;
    canvas.height = H;
    canvas.style.width = W / dpr + 'px';
    canvas.style.height = H / dpr + 'px';
    const f = fit(W, H);
    w.resize(f.fw, f.fh);
    [FB_W, FB_H] = w.size();
    N = f.n;
    turned = f.t;
    const iw = turned ? FB_H * N : FB_W * N, ih = turned ? FB_W * N : FB_H * N;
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
      // A quarter turn clockwise, pixel for pixel: the frame's top runs down the right edge.
      const s = new Uint32Array(src.buffer), d = new Uint32Array(image.data.buffer);
      const SW = FB_W * N, SH = FB_H * N;
      for (let sy = 0; sy < SH; sy++) {
        const dx = SH - 1 - sy;
        let si = sy * SW;
        for (let sx = 0; sx < SW; sx++) d[sx * SH + dx] = s[si++];
      }
    }
    ctx.putImageData(image, offX, offY);
  }

  // The pointer is the OS cursor, built from the game's sprite at scale N (never drawn into
  // the frame). Phones have none; a turned frame keeps the plain arrow.
  function makeCursor() {
    canvas.style.cursor = '';
    if (turned) return;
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

  // ---- input --------------------------------------------------------------------------------
  function logical(e) {
    const px = e.clientX * dpr - offX, py = e.clientY * dpr - offY;
    if (!turned) return [Math.floor(px / N), Math.floor(py / N)];
    return [Math.floor(py / N), Math.floor((FB_H * N - 1 - px) / N)];
  }

  canvas.addEventListener('pointermove', (e) => {
    const samples = e.getCoalescedEvents ? e.getCoalescedEvents() : [];
    for (const s of samples.length ? samples : [e]) {
      const [x, y] = logical(s);
      w.move(x, y);
    }
  });
  canvas.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'touch' || e.pointerType === 'pen') w.setTouch(true);
    else if (e.pointerType === 'mouse' && !coarse) w.setTouch(false);
    try { canvas.setPointerCapture(e.pointerId); } catch (_) {}
    if (!w.game.touch) canvas.focus();
    const [x, y] = logical(e);
    if (w.game.touch) w.move(x, y); // a finger doesn't hover: it arrives where it lands
    w.button(e.button, 1, x, y);
    noteKeyboard(true);
    gesture();
    e.preventDefault();
  });
  canvas.addEventListener('pointerup', (e) => {
    const [x, y] = logical(e);
    w.button(e.button, 0, x, y);
    noteKeyboard(true);
    gesture();
  });
  canvas.addEventListener('click', () => noteKeyboard(true));
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  let wheelAcc = 0;
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    wheelAcc += e.deltaY;
    if (Math.abs(wheelAcc) >= 40) {
      w.wheel(Math.sign(wheelAcc));
      wheelAcc = 0;
    }
  }, { passive: false });

  const SPECIAL = {
    Tab: 1, Enter: 2, NumpadEnter: 2, Escape: 3, Backspace: 4,
    ArrowUp: 5, ArrowDown: 6, ArrowLeft: 7, ArrowRight: 8, F2: 9,
    F3: 10, F4: 11, F5: 12, F6: 13, F7: 14, F8: 15, F9: 16, Home: 17,
  };
  window.addEventListener('keydown', (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.target === noteBox) {
      // The phone's text box types the note itself; only Esc comes through from here.
      if (e.key === 'Escape') {
        w.key(3, 0);
        noteKeyboard(false);
      }
      return;
    }
    const code = SPECIAL[e.code] ?? SPECIAL[e.key];
    if (code) {
      e.preventDefault();
      if (!e.repeat || code >= 4) w.key(code, e.shiftKey ? 1 : 0);
    } else if (e.key.length === 1 || Array.from(e.key).length === 1) {
      e.preventDefault();
      if (!e.repeat || w.typing()) w.char(e.key.codePointAt(0));
    } else {
      return;
    }
    gesture();
  });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) w.pause();
  });

  // ---- a note on a phone: the page's hidden text box brings up the keyboard ----------------
  // Focus only works from inside a tap, so taps call this with `tapped`; the frame loop calls
  // it without, to put the keyboard away once the note is saved or dropped.
  function noteKeyboard(tapped) {
    if (!w.game.touch) return;
    if (w.typing()) {
      if (!typingOnPhone) {
        typingOnPhone = true;
        noteBox.value = w.noteText();
      }
      if (tapped && document.activeElement !== noteBox) {
        try { noteBox.focus({ preventScroll: true }); } catch (_) { noteBox.focus(); }
      }
    } else if (typingOnPhone) {
      typingOnPhone = false;
      noteBox.blur();
      noteBox.value = '';
      layout();
    }
  }
  noteBox.addEventListener('input', () => w.setNote(noteBox.value));
  noteForm.addEventListener('submit', (e) => {
    e.preventDefault();
    w.setNote(noteBox.value);
    w.key(2, 0);
    noteKeyboard(false);
  });

  // ---- feedback: kept in this artifact's store, where Claude can read it -------------------
  const store = window.claude && typeof window.claude.use === 'function'
    ? window.claude.use('db').catch(() => null)
    : Promise.resolve(null);

  function sendFeedback() {
    for (const text of w.takeOutbox()) {
      let entry;
      try { entry = JSON.parse(text); } catch (_) { entry = { kind: 'note', text }; }
      entry.at = new Date().toISOString();
      entry.input = w.game.touch ? 'touch' : 'mouse';
      entry.screen = `${window.innerWidth}x${window.innerHeight} @${dpr} N=${N}${turned ? ' turned' : ''}`;
      entry.build = 'creature-fitter playtest 2';
      save(entry);
    }
  }
  async function save(entry) {
    const id = entry.at.replace(/[^0-9]/g, '') + '-' + Math.random().toString(36).slice(2, 8);
    try {
      const db = await store;
      if (!db) throw new Error('no store in this view');
      await db.doc('feedback/' + id).set(entry);
      console.log('feedback saved', entry);
    } catch (err) {
      console.warn('feedback not saved', err, entry);
      w.noteFailed();
      try {
        const k = 'creature-fitter-feedback';
        const kept = JSON.parse(localStorage.getItem(k) || '[]');
        kept.push(entry);
        localStorage.setItem(k, JSON.stringify(kept));
      } catch (_) {}
    }
  }

  // ---- your fits and teams: kept in this artifact's store, with a copy on this device ----------
  const LIB_KEY = 'creature-fitter-lib';
  function localLib() { try { return JSON.parse(localStorage.getItem(LIB_KEY) || '{}'); } catch (_) { return {}; } }
  function keepLocal(path, data, del) {
    const lib = localLib(), [kind, id] = path.split('/');
    lib[kind] = lib[kind] || {};
    if (del) delete lib[kind][id]; else lib[kind][id] = data;
    try { localStorage.setItem(LIB_KEY, JSON.stringify(lib)); } catch (_) {}
  }
  const asList = (o) => Object.entries(o || {}).map(([id, d]) => Object.assign({}, d, { id }));
  let saving = Promise.resolve();
  function put(op) {
    saving = saving.then(async () => {
      const db = await store;
      if (!db) return;
      try {
        const ref = db.doc(op.path);
        if (op.del) await ref.delete(); else await ref.set(op.data);
      } catch (err) { console.warn('not saved to the store', op.path, err); }
    });
  }
  function sendSaves() {
    for (const op of w.takeSaves()) { keepLocal(op.path, op.data, op.del); put(op); }
  }
  (async () => {
    const local = localLib();
    w.load({ fits: asList(local.fits), teams: asList(local.teams) });
    const db = await store;
    if (!db) return;
    try {
      const [fs, ts] = await Promise.all([db.collection('fits').get(), db.collection('teams').get()]);
      const lib = { fits: {}, teams: {} };
      for (const d of fs.docs) lib.fits[d.id] = d.data();
      for (const d of ts.docs) lib.teams[d.id] = d.data();
      // anything saved on this device while the store was out of reach goes up now
      for (const kind of ['fits', 'teams']) for (const [id, d] of Object.entries(local[kind] || {})) {
        if (!lib[kind][id]) { lib[kind][id] = d; put({ path: kind + '/' + id, data: d }); }
      }
      if (w.game.screen === 'title') w.load({ fits: asList(lib.fits), teams: asList(lib.teams) });
    } catch (err) { console.warn('fits and teams not loaded from the store', err); }
  })();

  // ---- quiet sound effects (the original's, unchanged) -------------------------------------
  let ac = null;
  const VOL = 0.6;
  function gesture() {
    try {
      if (!ac) ac = new (window.AudioContext || window.webkitAudioContext)();
      if (ac.state === 'suspended') ac.resume();
    } catch (_) {}
  }
  function tone(freq, start, dur, vol, type = 'triangle', to = freq) {
    const t = ac.currentTime + start;
    const o = ac.createOscillator();
    const g = ac.createGain();
    o.type = type;
    o.frequency.setValueAtTime(freq, t);
    o.frequency.linearRampToValueAtTime(to, t + dur);
    g.gain.setValueAtTime(vol * VOL, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g).connect(ac.destination);
    o.start(t);
    o.stop(t + dur + 0.02);
  }
  function noise(start, dur, vol, cutoff = 700) {
    const t = ac.currentTime + start;
    const len = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / len);
    const s = ac.createBufferSource();
    const f = ac.createBiquadFilter();
    const g = ac.createGain();
    f.type = 'lowpass';
    f.frequency.value = cutoff;
    g.gain.value = vol * VOL;
    s.buffer = buf;
    s.connect(f).connect(g).connect(ac.destination);
    s.start(t);
  }
  let lastHit = 0;
  function sfx(bits) {
    if (!ac || ac.state !== 'running' || !bits) return;
    const now = performance.now();
    if (bits & 1) tone(1200, 0, 0.03, 0.015, 'square');                                     // click
    if ((bits & 2) && now - lastHit > 120) { lastHit = now; noise(0, 0.03, 0.012, 1600); }  // a hit
    if (bits & 4) { tone(520, 0, 0.06, 0.02); tone(780, 0.06, 0.08, 0.02); }                // a creature arrives
    if (bits & 8) tone(180, 0, 0.18, 0.03, 'triangle', 90);                                 // one falls
    if (bits & 16) noise(0, 0.08, 0.03, 420);                                               // the stone is hit
    if (bits & 32) { tone(440, 0, 0.1, 0.025); tone(554, 0.1, 0.1, 0.025); tone(660, 0.2, 0.2, 0.025); } // the end
  }

  // For testing: #debug exposes the game as window.cf, and window.cfStep(n) runs n frames.
  if (location.hash === '#debug') {
    window.cf = w;
    window.cfStep = (n = 1) => {
      for (let i = 0; i < n; i++) {
        w.frame();
        sfx(w.takeSfx());
        sendFeedback();
        sendSaves();
      }
      draw();
    };
    window.cfLayout = () => ({ N, turned, offX, offY, dpr, FB_W, FB_H });
  }

  // ---- the 15 FPS loop ----------------------------------------------------------------------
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
      sendFeedback();
      sendSaves();
      noteKeyboard(false);
      ran = true;
    }
    if (ran) draw();
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
}
