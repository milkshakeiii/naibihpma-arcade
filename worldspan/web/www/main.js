// The browser shell for Worldspan. Everything that is the game is in WebAssembly; this file:
//  - sizes the canvas in true physical pixels and shows the 640x360 frame at the largest exact
//    integer scale N, centred on black (the frame arrives already expanded to N x N blocks),
//  - makes the hardware cursor from the game's pointer sprite at scale N,
//  - latches every input event as it arrives and hands them over in order,
//  - runs the game at a steady 15 FPS,
//  - plays Many Worlds as the soundtrack, album after album (it never steers the game), plus a
//    few quiet sound effects,
//  - posts in-game feedback to /feedback (scripts/demo_server.py writes it to a file).

const FB_W = 640, FB_H = 360, TICK_MS = 1000 / 15;

const canvas = document.getElementById('screen');
const ctx = canvas.getContext('2d', { alpha: false });
const song = document.getElementById('song');

const bytes = await (await fetch('worldspan_web.wasm')).arrayBuffer();
const { instance } = await WebAssembly.instantiate(bytes, {});
const w = instance.exports;
w.ws_init((Math.random() * 0xffffffff) >>> 0);

// --- the soundtrack: the whole collection, album after album -------------------------------
const ALBUMS = [
  ['electric', ['The Corner of Maple St. and the Future', 'The Late Shuttle Home', 'The Lights Above Inventor Museum',
    'Transformer Junction No. 9', 'Starbridge', 'The Great Transoceanic Railway']],
  ['forms', ['Alpha', 'Beta', 'Gamma', 'Delta', 'Epsilon', 'Zeta']],
  ['carto', ['Star 2 Object 25', "Star 0 Object 1 ('Oumuamua)", 'Star 1 Planet 2', 'Star 3 Planet 2', 'Star 0 Object 2',
    'Star 4 Planet 4.5 (Vesta)', 'Star 4 Planet 3 (Earth)']],
  ['chron', ['Prehistory', 'Stone Age', 'Golden Age', 'Space Age', 'A Myth', 'Posthistory']],
  ['marsh', ['The Underbrush', 'Daot the Enchanter', 'Twen, Dew Collector', 'Star Pond', 'Gorf, Dark Sorcerer', 'Ancient Magic']],
  ['rad', ['Ultraviolet', 'Gravitational', 'Antimatter', 'Solar', 'Nebular', 'Microwave']],
  ['lost', ['Level 1', 'Level 2', 'Becoming Lost', 'The Hours', 'The Hours', 'Next Game, Until']],
];
// Start on a different album each visit, then go on through the collection in order.
let album = Math.floor(Math.random() * ALBUMS.length), track = 0, musicOn = false;
function loadTrack() {
  song.src = `assets/music/${ALBUMS[album][0]}-${track + 1}.m4a`;
}
loadTrack();
song.addEventListener('ended', () => {
  track += 1;
  if (track >= ALBUMS[album][1].length) {
    track = 0;
    album = (album + 1) % ALBUMS.length;
  }
  loadTrack();
  if (musicOn) song.play().catch(() => {});
});
// Without the music files the game still runs, silently.
song.addEventListener('error', () => console.warn('no soundtrack file', song.src));

// Music starts with the first click or key (browsers allow sound only after one) and rests
// while the tab is hidden.
let heard = false;
function syncMusic() {
  const want = heard && !document.hidden;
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
window.addEventListener('keydown', (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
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
  heard = true;
  syncMusic();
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
    entry.song = musicOn ? ALBUMS[album][1][track] : '';
    entry.song_time = Math.round(song.currentTime || 0);
    fetch('/feedback', { method: 'POST', body: JSON.stringify(entry) })
      .then((r) => { if (!r.ok) console.warn('feedback not saved (is demo_server.py serving?)', entry); })
      .catch(() => console.warn('feedback not saved', entry));
    console.log('feedback', entry);
  }
}

// --- quiet sound effects -------------------------------------------------------------------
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
function sfx(bits) {
  if (!ac || !bits) return;
  if (bits & 1) tone(1200, 0, 0.03, 0.015, 'square');                                   // click
  if (bits & 2) { tone(240, 0, 0.14, 0.05, 'triangle', 120); noise(0, 0.06, 0.03, 900); } // a disc is lobbed
  if (bits & 4) { noise(0, 0.18, 0.06, 380); tone(90, 0, 0.16, 0.05, 'triangle', 50); }   // it lands
  if (bits & 8) { tone(700, 0, 0.02, 0.015, 'square'); tone(560, 0.04, 0.02, 0.015, 'square'); } // turn
  if (bits & 16) { tone(440, 0, 0.05, 0.02); tone(660, 0.05, 0.07, 0.02); }               // move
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
