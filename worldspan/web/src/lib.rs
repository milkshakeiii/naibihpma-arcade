//! The browser's way in: plain exported functions over one `Game`, with no JavaScript glue
//! library. Pixels and text are handed over as pointers into WebAssembly memory.

use std::cell::UnsafeCell;
use worldspan::game::{Game, In};

struct Slot(UnsafeCell<Option<Game>>, UnsafeCell<(i32, i32)>);

// SAFETY: this WebAssembly module is single-threaded and JavaScript calls one export at a time.
unsafe impl Sync for Slot {}

static SLOT: Slot = Slot(UnsafeCell::new(None), UnsafeCell::new((0, 0)));

fn game() -> &'static mut Game {
    // SAFETY: see `Slot`; no export holds this reference across calls.
    unsafe { (*SLOT.0.get()).get_or_insert_with(|| Game::new(1)) }
}

#[no_mangle]
pub extern "C" fn ws_init(seed: u32) {
    // SAFETY: see `Slot`.
    unsafe { *SLOT.0.get() = Some(Game::new(seed as u64)) }
}

#[no_mangle]
pub extern "C" fn ws_move(x: i32, y: i32) {
    game().push(In::Move(x, y));
}

/// Mouse button `b` (0 left, 1 middle, 2 right) went down or up at logical pixel (x, y).
#[no_mangle]
pub extern "C" fn ws_button(b: i32, down: i32, x: i32, y: i32) {
    let b = b.clamp(0, 2) as u8;
    game().push(if down != 0 { In::Down(b, x, y) } else { In::Up(b, x, y) });
}

#[no_mangle]
pub extern "C" fn ws_wheel(d: i32) {
    game().push(In::Wheel(d));
}

/// A special key: 1 Tab, 2 Enter, 3 Esc, 4 Backspace, 5-8 arrows, 9 F2, 10-16 F3-F9, 17 Home.
#[no_mangle]
pub extern "C" fn ws_key(code: i32, shift: i32) {
    game().push(In::Key(code as u8, shift != 0));
}

#[no_mangle]
pub extern "C" fn ws_char(code: u32) {
    if let Some(c) = char::from_u32(code) {
        game().push(In::Char(c));
    }
}

#[no_mangle]
pub extern "C" fn ws_frame() {
    game().frame();
}

/// The frame as RGBA at exact integer scale `n`: (640 n) x (360 n) pixels.
#[no_mangle]
pub extern "C" fn ws_present(n: i32) -> *const u8 {
    game().present(n.max(1) as usize).as_ptr()
}

#[no_mangle]
pub extern "C" fn ws_cursor(n: i32) -> *const u8 {
    let (px, w, h) = game().cursor(n.max(1) as usize);
    // SAFETY: see `Slot`.
    unsafe { *SLOT.1.get() = (w as i32, h as i32) };
    px.as_ptr()
}

#[no_mangle]
pub extern "C" fn ws_cursor_w() -> i32 {
    // SAFETY: see `Slot`.
    unsafe { (*SLOT.1.get()).0 }
}

#[no_mangle]
pub extern "C" fn ws_cursor_h() -> i32 {
    // SAFETY: see `Slot`.
    unsafe { (*SLOT.1.get()).1 }
}

/// The tab was hidden: stop the clock.
#[no_mangle]
pub extern "C" fn ws_pause() {
    game().paused = true;
}

#[no_mangle]
pub extern "C" fn ws_typing() -> i32 {
    game().typing() as i32
}

#[no_mangle]
pub extern "C" fn ws_take_sfx() -> u32 {
    std::mem::take(&mut game().sfx)
}

#[no_mangle]
pub extern "C" fn ws_outbox_len() -> i32 {
    game().outbox.len() as i32
}

#[no_mangle]
pub extern "C" fn ws_outbox_ptr() -> *const u8 {
    game().outbox.first().map_or(std::ptr::null(), |s| s.as_ptr())
}

#[no_mangle]
pub extern "C" fn ws_outbox_size() -> i32 {
    game().outbox.first().map_or(0, |s| s.len() as i32)
}

#[no_mangle]
pub extern "C" fn ws_outbox_pop() {
    let g = game();
    if !g.outbox.is_empty() {
        g.outbox.remove(0);
    }
}
