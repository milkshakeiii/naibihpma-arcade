//! Drawing a frame: the dirt, marks on it, towers, discs in flight with their shadows, dust, and
//! the few controls. Everything lands on whole pixels of the 640 x 360 indexed framebuffer.

use crate::art::*;
use crate::fb::{Fb, FB_H, FB_W};
use crate::game::{Btn, Feedback, Game, BTN_SIZE, BUTTONS};
use crate::sim::{along, Tower, DENT_TICKS, MUZZLE, MUZZLE_H, SOCKET_H};

// ---- the ground --------------------------------------------------------------------------------

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ seed.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^ (h >> 15)
}

/// Smooth value noise, 0..=255, with lattice cells `cell` pixels across (integer bilinear).
fn noise(x: i32, y: i32, cell: i32, seed: u32) -> i32 {
    let (cx, cy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = (x.rem_euclid(cell), y.rem_euclid(cell));
    let v = |i: i32, j: i32| (hash(cx + i, cy + j, seed) & 255) as i32;
    let top = v(0, 0) * (cell - fx) + v(1, 0) * fx;
    let bot = v(0, 1) * (cell - fx) + v(1, 1) * fx;
    (top * (cell - fy) + bot * fy) / (cell * cell)
}

/// Plain dirt: grit whose mix of light and dark drifts in broad soft patches, pebbles and a few
/// cracks. Painted once; the same seed gives the same field.
pub fn paint_ground(seed: u32) -> Vec<u8> {
    let mut fb = Fb::default();
    for y in 0..FB_H {
        for x in 0..FB_W {
            // Broad soft patches only change how much light and dark grit there is.
            let n = (noise(x, y, 96, seed) * 2 + noise(x, y, 32, seed ^ 0x55)) / 3;
            let light = ((n - 90) * 3 / 4).clamp(10, 70) as u32;
            let dark = ((170 - n) * 3 / 4).clamp(10, 70) as u32;
            let r = hash(x, y, seed ^ 0xA5A5) & 255;
            let c = if r < light {
                if r < light / 8 { DIRT[4] } else { DIRT[3] }
            } else if r > 255 - dark {
                DIRT[1]
            } else {
                DIRT[2]
            };
            fb.pset(x, y, c);
        }
    }
    // Cracks: short wandering lines of the darkest dirt.
    for k in 0..16 {
        let (mut x, mut y) = ((hash(k, 1, seed) % FB_W as u32) as i32, (hash(k, 2, seed) % FB_H as u32) as i32);
        let (dx, dy) = [(1, 0), (1, 1), (0, 1), (1, -1)][(hash(k, 3, seed) % 4) as usize];
        for s in 0..6 + (hash(k, 4, seed) % 10) as i32 {
            fb.pset(x, y, DIRT[0]);
            let j = hash(k, 10 + s, seed) % 3;
            x += dx + if dy != 0 && j == 1 { 1 } else { 0 };
            y += dy + if dx != 0 && j == 2 { 1 } else { 0 };
        }
    }
    // Pebbles: a lit top-left, a darker body and a shadow to the bottom-right.
    for k in 0..220 {
        let x = (hash(k, 5, seed) % FB_W as u32) as i32;
        let y = (hash(k, 6, seed) % FB_H as u32) as i32;
        match hash(k, 7, seed) % 9 {
            0 => {
                // A stone.
                fb.rect(x, y, 3, 2, DIRT[4]);
                fb.pset(x - 1, y + 1, DIRT[4]);
                fb.pset(x, y, DUST);
                fb.pset(x + 1, y + 1, DIRT[3]);
                fb.pset(x + 2, y + 1, DIRT[3]);
                fb.rect(x, y + 2, 3, 1, DIRT[0]);
                fb.pset(x + 3, y + 1, DIRT[0]);
            }
            1..=3 => {
                fb.pset(x, y, DIRT[4]);
                fb.pset(x + 1, y, DIRT[3]);
                fb.pset(x + 1, y + 1, DIRT[0]);
            }
            _ => {
                fb.pset(x, y, DIRT[4]);
                fb.pset(x + 1, y + 1, DIRT[0]);
            }
        }
    }
    fb.px
}

// ---- a frame -----------------------------------------------------------------------------------

pub fn draw(g: &mut Game) {
    let mut fb = std::mem::take(&mut g.fb);
    fb.px.copy_from_slice(&g.ground);
    let w = &g.world;

    for m in &w.dents {
        dent(&mut fb, m.x, m.y, m.age);
    }
    for d in &w.discs {
        let (x, y) = d.ground();
        shadow(&mut fb, x, y, d.height());
    }

    let mut towers: Vec<(usize, Tower)> = (0..w.towers.len()).filter_map(|i| g.tower(i).map(|t| (i, t))).collect();
    towers.sort_by_key(|(_, t)| t.y);
    let hover = if g.feedback == Feedback::Closed { g.tower_at(g.mouse.0, g.mouse.1) } else { None };
    if let Some(i) = hover {
        if let Some(t) = g.tower(i) {
            aim(&mut fb, &t);
        }
    }
    for (_, t) in &towers {
        tower(&mut fb, g, t);
    }

    let mut discs: Vec<_> = w.discs.iter().collect();
    discs.sort_by_key(|d| d.ground().1);
    for d in discs {
        let (x, y) = d.ground();
        let s = g.art.get(if (d.t / 2) % 2 == 0 { "disc0" } else { "disc1" });
        fb.blit(s, x - 5, y - d.height() - 3);
    }
    for m in &w.puffs {
        puff(&mut fb, m.x, m.y, m.age);
    }

    controls(&mut fb, g);
    feedback(&mut fb, g);
    g.fb = fb;
}

/// A landing dent: a dark scoop with a lit lower lip and thrown dirt around it. In its last
/// third it thins to a dither, then it's gone.
fn dent(fb: &mut Fb, x: i32, y: i32, age: i32) {
    let fading = age > DENT_TICKS * 2 / 3;
    let put = |fb: &mut Fb, px: i32, py: i32, c: u8| {
        if !fading || (px + py) & 1 == 0 {
            fb.pset(px, py, c);
        }
    };
    for dx in -3..=3 {
        put(fb, x + dx, y - 2, if dx.abs() == 3 { DIRT[1] } else { DIRT[0] });
        put(fb, x + dx, y + 1, DIRT[4]);
    }
    for dx in -4i32..=4 {
        let c = if dx.abs() == 4 { DIRT[1] } else { DIRT[0] };
        put(fb, x + dx, y - 1, c);
        put(fb, x + dx, y, if dx >= 2 { DIRT[3] } else { c });
    }
    put(fb, x - 2, y + 2, DIRT[4]);
    put(fb, x + 2, y + 2, DIRT[4]);
    if !fading {
        for (dx, dy) in [(-7, -2), (6, -3), (8, 1), (-6, 2), (1, -4), (-2, 4), (4, 3), (-9, 0)] {
            fb.pset(x + dx, y + dy, DIRT[4]);
        }
    }
}

/// A disc's shadow on the ground: the dirt under it two shades darker (a palette remap, not
/// a blend), smaller the higher the disc is.
fn shadow(fb: &mut Fb, x: i32, y: i32, h: i32) {
    let rows: &[(i32, i32)] = if h < 20 { &[(-1, 3), (0, 4), (1, 3)] } else { &[(0, 3), (1, 2)] };
    for &(dy, r) in rows {
        for dx in -r..=r {
            let c = fb.get(x + dx, y + dy);
            fb.pset(x + dx, y + dy, darker(c));
        }
    }
}

/// The colour two shades darker on the dirt ramp (ink for the darkest).
fn darker(c: u8) -> u8 {
    match DIRT.iter().position(|&d| d == c) {
        Some(i) if i >= 2 => DIRT[i - 2],
        Some(_) => INK,
        None if c == DUST || c == DUST_LIGHT => DIRT[2],
        None => c,
    }
}

/// Where the tower's next disc will come down: a dotted path along the ground and a ring.
fn aim(fb: &mut Fb, t: &Tower) {
    let (mx, my) = t.muzzle();
    let (lx, ly) = t.landing();
    fb.line_dotted(mx, my, lx, ly, DIRT[4], 4, 0);
    for (dx, dy) in [(-4, 0), (4, 0), (-3, -1), (3, -1), (-3, 1), (3, 1), (-1, -2), (1, -2), (-1, 2), (1, 2)] {
        fb.pset(lx + dx, ly + dy, YELLOW);
    }
    fb.pset(lx, ly, YELLOW);
}

/// A mortar: the stone drum, then its iron tube from the socket out to the muzzle.
fn tower(fb: &mut Fb, g: &Game, t: &Tower) {
    fb.blit_map(g.art.get("drum"), t.x - 10, t.y - 14, &team_map(t.team), false, false);
    // The tube runs from the socket to the muzzle; on screen, height lifts it.
    let len = if t.kick > 0 { MUZZLE - 3 } else { MUZZLE };
    let (gx, gy) = along(t.face, len);
    let lift = (MUZZLE_H - SOCKET_H) * len / MUZZLE;
    let (x0, y0) = (t.x, t.y - SOCKET_H);
    let (x1, y1) = (x0 + gx, y0 + gy - lift);
    let pts = line_points(x0, y0, x1, y1);
    // An even-width tube centred between pixels, like the socket: ink hull, dark body, a lit
    // top-left.
    for &(px, py) in &pts {
        for dy in -4..=3 {
            for dx in -4..=3 {
                let corner = (dx == -4 || dx == 3) && (dy == -4 || dy == 3);
                if !corner {
                    fb.pset(px + dx, py + dy, INK);
                }
            }
        }
    }
    for &(px, py) in &pts {
        fb.rect(px - 3, py - 3, 6, 6, IRON[0]);
    }
    for &(px, py) in &pts {
        fb.rect(px - 3, py - 3, 5, 5, IRON[1]);
    }
    for &(px, py) in &pts {
        fb.rect(px - 2, py - 3, 3, 1, IRON[2]);
        fb.rect(px - 3, py - 2, 1, 2, IRON[2]);
    }
    // The bore at the muzzle: a dark mouth with a lit rim.
    fb.rect(x1 - 2, y1 - 2, 4, 3, IRON[0]);
    fb.rect(x1 - 1, y1 - 1, 2, 2, INK);
    fb.rect(x1 - 1, y1 - 3, 2, 1, IRON[3]);
}

fn line_points(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    let mut out = vec![];
    loop {
        out.push((x, y));
        if x == x1 && y == y1 {
            return out;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Dust thrown up where a disc lands: a burst that spreads flat across the ground, rises a
/// little and settles.
fn puff(fb: &mut Fb, x: i32, y: i32, age: i32) {
    const RING: [(i32, i32); 14] = [
        (1000, 0), (901, 434), (623, 782), (223, 975), (-223, 975), (-623, 782), (-901, 434),
        (-1000, 0), (-901, -434), (-623, -782), (-223, -975), (223, -975), (623, -782), (901, -434),
    ];
    if age < 2 {
        // The splash: a flat bright disc of dust.
        for dy in -1i32..=1 {
            let r = 5 - dy.abs() * 2 + age * 2;
            fb.rect(x - r, y + dy, 2 * r + 1, 1, if age == 0 { DUST_LIGHT } else { DUST });
        }
    }
    for (k, (ux, uy)) in RING.iter().enumerate() {
        let speed = 3 + (k as i32 * 7) % 3;
        let r = 4 + age * speed / 2;
        let rise = [0, 2, 4, 5, 6, 6, 5, 4, 3, 2, 1, 0][age.clamp(0, 11) as usize] * (1 + k as i32 % 2);
        let px = x + ux * r / 1000;
        let py = y + uy * r / 2200 - rise / 2;
        let col = if age < 4 { DUST_LIGHT } else if age < 8 { DUST } else { DIRT[4] };
        if age < 5 {
            fb.rect(px, py, 2, 2, col);
        } else {
            fb.pset(px, py, col);
        }
    }
}

// ---- controls ----------------------------------------------------------------------------------

fn controls(fb: &mut Fb, g: &Game) {
    let over = if g.feedback == Feedback::Closed { g.button_at(g.mouse.0, g.mouse.1) } else { None };
    for (b, x, y) in BUTTONS {
        let lit = over == Some(b) || (b == Btn::Pause && g.paused);
        fb.bevel(x, y, BTN_SIZE, BTN_SIZE, if lit { UI2 } else { UI1 }, UI2, UI0);
        let icon = match b {
            Btn::Pause if g.paused => "icon_play",
            Btn::Pause => "icon_pause",
            Btn::Note => "icon_note",
        };
        fb.blit(g.art.get(icon), x + 5, y + 5);
    }
    if let Some(b) = over {
        let tip = match b {
            Btn::Pause if g.paused => "GO  SPACE",
            Btn::Pause => "PAUSE  SPACE",
            Btn::Note => "NOTE  F9",
        };
        fb.text_shadow(tip, FB_W - 6 - Fb::text_width(tip, 1), 26, TEXT, 1);
    }
    if g.paused {
        fb.text_shadow("PAUSED", FB_W / 2 - Fb::text_width("PAUSED", 1) / 2, 8, TEXT, 1);
    }
    if !(g.moved && g.turned) {
        let s = "CLICK GROUND: MOVE    Q, WHEEL OR CLICK THE TOWER: TURN";
        fb.text_shadow(s, 8, FB_H - 14, DIM, 1);
    }
}

// ---- feedback ----------------------------------------------------------------------------------

const FB_BAR: (i32, i32, i32, i32) = (FB_W / 2 - 170, FB_H / 2 - 30, 340, 60);

pub fn feedback_button(x: i32, y: i32) -> Option<u8> {
    let (bx, by, _, _) = FB_BAR;
    (0..5).find(|i| {
        let (x0, y0) = (bx + 8 + i * 66, by + 28);
        x >= x0 && y >= y0 && x < x0 + 60 && y < y0 + 20
    }).map(|i| i as u8)
}

fn feedback(fb: &mut Fb, g: &Game) {
    let (bx, by, bw, bh) = FB_BAR;
    match &g.feedback {
        Feedback::Closed => {}
        Feedback::Sent(_) => {
            fb.rect(bx + 100, by + 20, 140, 16, UI0);
            fb.frame(bx + 100, by + 20, 140, 16, GREEN);
            fb.text_centered("SAVED", FB_W / 2, by + 25, GREEN, 1);
        }
        Feedback::Open => {
            fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
            fb.text_centered("THIS GAME:", FB_W / 2, by + 8, TEXT, 1);
            for (i, l) in ["K KEEP", "C CHANGE", "D DROP", "N NOTE", "ESC"].iter().enumerate() {
                let x0 = bx + 8 + i as i32 * 66;
                fb.bevel(x0, by + 28, 60, 20, UI1, UI2, UI0);
                fb.text_centered(l, x0 + 30, by + 34, YELLOW, 1);
            }
        }
        Feedback::Typing(s) => {
            fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
            fb.text("NOTE (ENTER SAVES, ESC BACK):", bx + 8, by + 8, TEXT, 1);
            let shown: String = s.chars().rev().take(52).collect::<Vec<_>>().into_iter().rev().collect();
            fb.text(&shown, bx + 8, by + 28, YELLOW, 1);
            fb.rect(bx + 8 + Fb::text_width(&shown, 1) + 2, by + 28, 5, 7, YELLOW);
        }
    }
}
