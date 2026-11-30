// The browser shell for Worldspan. Everything that is the game is in WebAssembly; this file:
//  - sizes the canvas in true physical pixels and shows the 640x360 frame at the largest exact
//    integer scale N, centred on black (the frame arrives already expanded to N x N blocks),
//  - makes the hardware cursor from the game's pointer sprite at scale N,
//  - latches every input event as it arrives and hands them over in order,
//  - runs the game at a steady 15 FPS,
//  - plays player 1's faction's album from Many Worlds in order as the soundtrack (it never
//    steers the game), plus a few quiet sound effects in that world's timbre,
//  - posts in-game feedback to /feedback (scripts/demo_server.py writes it to a file).

const FB_W = 640, FB_H = 360, TICK_MS = 1000 / 15;

const canvas = document.getElementById('screen');
const ctx = canvas.getContext('2d', { alpha: false });
const song = document.getElementById('song');

const bytes = await (await fetch('worldspan_web.wasm')).arrayBuffer();
const { instance } = await WebAssembly.instantiate(bytes, {});
const w = instance.exports;
w.ws_init((Math.random() * 0xffffffff) >>> 0);

// --- the soundtrack: the faction's album, in order ----------------------------------------
const ALBUMS = [
  ['forms', ['Alpha', 'Beta', 'Gamma', 'Delta', 'Epsilon', 'Zeta']],
  ['electric', ['The Corner of Maple St. and the Future', 'The Late Shuttle Home', 'The Lights Above Inventor Museum',
    'Transformer Junction No. 9', 'Starbridge', 'The Great Transoceanic Railway']],
  ['marsh', ['The Underbrush', 'Daot the Enchanter', 'Twen, Dew Collector', 'Star Pond', 'Gorf, Dark Sorcerer', 'Ancient Magic']],
  ['carto', ['Star 2 Object 25', "Star 0 Object 1 ('Oumuamua)", 'Star 1 Planet 2', 'Star 3 Planet 2', 'Star 0 Object 2',
    'Star 4 Planet 4.5 (Vesta)', 'Star 4 Planet 3 (Earth)']],
  ['chron', ['Prehistory', 'Stone Age', 'Golden Age', 'Space Age', 'A Myth', 'Posthistory']],
  ['rad', ['Ultraviolet', 'Gravitational', 'Antimatter', 'Solar', 'Nebular', 'Microwave']],
  ['lost', ['Level 1', 'Level 2', 'Becoming Lost', 'The Hours', 'The Hours', 'Next Game, Until']],
];
let album = -1, track = 0, musicOn = false;
function loadTrack(a, i) {
  album = a;
  track = i % ALBUMS[a][1].length;
  song.src = `assets/music/${ALBUMS[a][0]}-${track + 1}.m4a`;
}
song.addEventListener('ended', () => {
  if (album >= 0) loadTrack(album, track + 1);
  if (musicOn) song.play().catch(() => {});
});
// Without the music files the game still runs, silently.
song.addEventListener('error', () => console.warn('no soundtrack file', song.src));

function syncMusic() {
  const a = w.ws_album();
  if (a >= 0 && a !== album) {
    loadTrack(a, 0);
    if (musicOn) song.play().catch(() => {});
  }
  const want = w.ws_wants_music() === 1 && !document.hidden && album >= 0;
  if (want && !musicOn) {
    musicOn = true;
    song.play().catch(() => {});
  } else if (!want && musicOn) {
    musicOn = false;
    song.pause();
  }
}

// --- physical pixels and the integer scale ------------------------------------------------
let N = 1, offX = 0, offY = 0, dpr = 1, image = null;

function layout() {
  dpr = window.devicePixelRatio || 1;
  const W = Math.round(window.innerWidth * dpr);
  const H = Math.round(window.innerHeight * dpr);
  canvas.width = W;
  canvas.height = H;
  N = Math.max(1, Math.min(Math.floor(W / FB_W), Math.floor(H / FB_H)));
  offX = Math.floor((W - FB_W * N) / 2);
  offY = Math.floor((H - FB_H * N) / 2);
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, W, H);
  image = ctx.createImageData(FB_W * N, FB_H * N);
  makeCursor();
  draw();
}

function draw() {
  const ptr = w.ws_present(N);
  image.data.set(new Uint8ClampedArray(w.memory.buffer, ptr, FB_W * N * FB_H * N * 4));
  ctx.putImageData(image, offX, offY);
}

// The pointer is the OS cursor, built from the game's sprite with every logical pixel an exact
// N x N block of physical pixels, fully opaque or fully clear. It is never drawn into the frame.
function makeCursor() {
  const ptr = w.ws_cursor(N);
  const cw = w.ws_cursor_w(), ch = w.ws_cursor_h();
  const c = document.createElement('canvas');
  c.width = cw;
  c.height = ch;
  const px = new Uint8ClampedArray(w.memory.buffer.slice(ptr, ptr + cw * ch * 4));
  c.getContext('2d').putImageData(new ImageData(px, cw, ch), 0, 0);
  const url = c.toDataURL('image/png');
  canvas.style.cursor = '';
  canvas.style.cursor = `image-set(url("${url}") ${dpr}x) 0 0, auto`;
  if (!canvas.style.cursor) canvas.style.cursor = `-webkit-image-set(url("${url}") ${dpr}x) 0 0, auto`;
  if (!canvas.style.cursor) canvas.style.cursor = `url("${url}") 0 0, auto`;
}

window.addEventListener('resize', layout);
matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`).addEventListener?.('change', layout);

// --- input: latch everything, in order -----------------------------------------------------
function logical(e) {
  return [Math.floor((e.clientX * dpr - offX) / N), Math.floor((e.clientY * dpr - offY) / N)];
}

canvas.addEventListener('pointermove', (e) => {
  const samples = e.getCoalescedEvents ? e.getCoalescedEvents() : [e];
  for (const s of samples.length ? samples : [e]) {
    const [x, y] = logical(s);
    w.ws_move(x, y);
  }
});
canvas.addEventListener('pointerdown', (e) => {
  canvas.setPointerCapture(e.pointerId);
  canvas.focus();
  const [x, y] = logical(e);
  w.ws_button(e.button, 1, x, y);
  gesture();
  e.preventDefault();
});
canvas.addEventListener('pointerup', (e) => {
  const [x, y] = logical(e);
  w.ws_button(e.button, 0, x, y);
});
canvas.addEventListener('contextmenu', (e) => e.preventDefault());
let wheelAcc = 0;
canvas.addEventListener('wheel', (e) => {
  e.preventDefault();
  wheelAcc += e.deltaY;
  if (Math.abs(wheelAcc) >= 40) {
    w.ws_wheel(Math.sign(wheelAcc));
    wheelAcc = 0;
  }
}, { passive: false });

const SPECIAL = {
  Tab: 1, Enter: 2, NumpadEnter: 2, Escape: 3, Backspace: 4,
  ArrowUp: 5, ArrowDown: 6, ArrowLeft: 7, ArrowRight: 8, F2: 9,
  F3: 10, F4: 11, F5: 12, F6: 13, F7: 14, F8: 15, F9: 16, Home: 17,
};
// W A S D and the arrows scroll the view while held (18-21 down, 22-25 up). The arrows also
// send their own code once per press (5-8) for menus. Other letters are the game's own keys.
const SCROLL = { KeyW: 0, KeyA: 1, KeyS: 2, KeyD: 3, ArrowUp: 0, ArrowLeft: 1, ArrowDown: 2, ArrowRight: 3 };
const held = new Set();
function releaseScroll() {
  for (const d of held) w.ws_key(22 + d, 0);
  held.clear();
}
window.addEventListener('keyup', (e) => {
  const d = SCROLL[e.code];
  if (d !== undefined && held.has(d)) {
    held.delete(d);
    w.ws_key(22 + d, 0);
  }
});
window.addEventListener('blur', releaseScroll);
window.addEventListener('keydown', (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  const d = SCROLL[e.code];
  if (d !== undefined && w.ws_typing() !== 1) {
    e.preventDefault();
    if (!e.repeat) {
      held.add(d);
      w.ws_key(18 + d, 0);
      if (SPECIAL[e.code]) w.ws_key(SPECIAL[e.code], e.shiftKey ? 1 : 0);
    }
    gesture();
    return;
  }
  const code = SPECIAL[e.code] ?? SPECIAL[e.key];
  if (code) {
    e.preventDefault();
    if (!e.repeat || code >= 4) w.ws_key(code, e.shiftKey ? 1 : 0);
  } else if (e.key.length === 1) {
    e.preventDefault();
    if (!e.repeat || w.ws_typing() === 1) w.ws_char(e.key.codePointAt(0));
  } else {
    return;
  }
  gesture();
});
document.addEventListener('visibilitychange', () => {
  if (document.hidden) w.ws_pause();
  syncMusic();
});
// For testing: #debug exposes the exports as window.ws, and window.wsStep(n) runs n frames.
if (location.hash === '#debug') {
  window.ws = w;
  window.wsStep = (n = 1) => {
    for (let i = 0; i < n; i++) {
      w.ws_frame();
      sfx(w.ws_take_sfx());
      sendFeedback();
    }
    draw();
  };
}

function gesture() {
  if (!ac) ac = new AudioContext();
  if (ac.state === 'suspended') ac.resume();
}

// --- feedback ------------------------------------------------------------------------------
const decoder = new TextDecoder();
function sendFeedback() {
  while (w.ws_outbox_len() > 0) {
    const ptr = w.ws_outbox_ptr(), size = w.ws_outbox_size();
    const text = decoder.decode(new Uint8Array(w.memory.buffer, ptr, size));
    w.ws_outbox_pop();
    let entry;
    try { entry = JSON.parse(text); } catch { entry = { kind: 'note', text }; }
    entry.song = album >= 0 ? ALBUMS[album][1][track] : '';
    entry.song_time = Math.round(song.currentTime || 0);
    fetch('/feedback', { method: 'POST', body: JSON.stringify(entry) })
      .then((r) => { if (!r.ok) console.warn('feedback not saved (is demo_server.py serving?)', entry); })
      .catch(() => console.warn('feedback not saved', entry));
    console.log('feedback', entry);
  }
}

// --- quiet sound effects, in the player's world's timbre -----------------------------------
let ac = null;
const VOL = 0.6;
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
// Per world: [shot wave, shot pitch, beam wave].
const TIMBRE = [
  ['sine', 1760, 'sine'],          // Forms: glassy bells
  ['square', 1200, 'sawtooth'],    // Tomorrow Electric: bright zaps
  ['triangle', 520, 'triangle'],   // Marsh: soft plucks
  ['sine', 2200, 'sine'],          // Cartographers: dry clicks
  ['triangle', 330, 'square'],     // Chronicle: thumps
  ['sine', 880, 'sawtooth'],       // Radiants: hums
  ['square', 990, 'square'],       // Lost Wing: chip blips
];
let lastShot = 0;
function sfx(bits) {
  if (!ac || !bits) return;
  const [wave, pitch, beam] = TIMBRE[w.ws_faction()] || TIMBRE[0];
  const now = ac.currentTime;
  if (bits & 1) tone(1200, 0, 0.03, 0.015, 'square');                                  // click
  if (bits & 2) { tone(660, 0, 0.06, 0.03); tone(990, 0.05, 0.08, 0.025); }            // placed
  if (bits & 4) tone(150, 0, 0.12, 0.03, 'square');                                     // can't
  if (bits & 8) [392, 523].forEach((f, i) => tone(f, i * 0.07, 0.16, 0.03));            // end turn
  if (now - lastShot > 0.06) {
    if (bits & 16) { tone(pitch, 0, 0.04, 0.008, wave, pitch * 0.8); lastShot = now; }   // ring/cone shot
    if (bits & 32) { tone(pitch / 2, 0, 0.14, 0.012, beam, pitch / 4); lastShot = now; } // line beam
    if (bits & 64) { tone(pitch / 3, 0, 0.1, 0.012, wave, pitch / 2); lastShot = now; }  // lob
  }
  if (bits & 128) noise(0, 0.12, 0.05, 600);                                            // blast
  if (bits & 256) tone(880, 0, 0.7, 0.02, 'sine', 110);                                 // something falls
  if (bits & 512) noise(0, 0.05, 0.025, 2400);                                          // a bridge breaks
  if (bits & 1024) [523, 784].forEach((f, i) => tone(f, i * 0.05, 0.1, 0.015));         // built
  if (bits & 2048) tone(2093, 0, 0.08, 0.006, 'sine', 2637);                            // light arrives
  if (bits & 4096) { tone(70, 0, 0.5, 0.06, 'triangle', 55); noise(0, 0.3, 0.02, 200); } // a croak
  if (bits & 8192) tone(pitch / 2, 0, 0.4, 0.02, beam, pitch);                          // a special
  if (bits & 16384) [784, 988, 1319].forEach((f, i) => tone(f, i * 0.06, 0.12, 0.02));   // level up
  if (bits & 32768) { tone(1047, 0, 0.5, 0.015, 'sine'); tone(1568, 0.12, 0.6, 0.01, 'sine'); } // a Well rises
  if (bits & 65536) [523, 659, 784, 1047].forEach((f, i) => tone(f, i * 0.14, 0.5, 0.04)); // won
  if (bits & 131072) [392, 330, 262, 196].forEach((f, i) => tone(f, i * 0.18, 0.6, 0.04)); // lost
  if (bits & 262144) [262, 330, 392, 523].forEach((f, i) => tone(f, i * 0.2, 0.7, 0.03, 'sine')); // an Age dawns
  if (bits & 524288) { tone(300, 0, 0.1, 0.03, 'square'); tone(300, 0.12, 0.1, 0.03, 'square'); } // a clash
}

// --- the 15 FPS loop -----------------------------------------------------------------------
layout();
let last = performance.now();
let acc = 0;
function loop(now) {
  acc = Math.min(acc + (now - last), 250);
  last = now;
  let ran = false;
  while (acc >= TICK_MS) {
    acc -= TICK_MS;
    w.ws_frame();
    sfx(w.ws_take_sfx());
    sendFeedback();
    syncMusic();
    ran = true;
  }
  if (ran) draw();
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
