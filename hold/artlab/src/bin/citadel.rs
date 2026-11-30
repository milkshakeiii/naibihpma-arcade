//! Preview of the Sunken Citadel (document 09): alone beside Gorf's Hollow and the Hall, then in
//! place on the deep water of a bog with a heron, a turtle and a wisp for scale. Day palette on
//! the left, night on the right, written as PPM at the game's 2x (or any scale).
//!
//! Run: `cargo run --release --bin citadel [out.ppm] [scale] [both|day|night] [zoom]` (defaults
//! `target/citadel.ppm`, 2, both; `zoom` writes the citadel alone instead), then
//! `sips -s format png target/citadel.ppm --out citadel.png`.

use artlab::art::*;
use artlab::fb::Fb;
use std::fs;
use std::io::Write;

struct Canvas {
    w: i32,
    h: i32,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: i32, h: i32, bg: u8) -> Canvas {
        Canvas {
            w,
            h,
            px: vec![bg; (w * h) as usize],
        }
    }

    fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    fn blit(&mut self, s: &Sprite, x: i32, y: i32) {
        for sy in 0..s.h {
            for sx in 0..s.w {
                let c = s.get(sx, sy);
                if c != 0 {
                    self.set(x + sx, y + sy, c);
                }
            }
        }
    }

    fn text(&mut self, s: &str, x: i32, y: i32, col: u8) {
        let mut fb = Fb::default();
        fb.clear(0);
        fb.text(s, 0, 0, col, 1);
        let w = Fb::text_width(s, 1).min(399);
        for yy in 0..7 {
            for xx in 0..=w {
                let c = fb.get(xx, yy);
                if c != 0 {
                    self.set(x + xx, y + yy, c);
                }
            }
        }
    }
}

const BG: u8 = BTN;

/// A tile variant scattered by position, as the game picks them.
fn variant(x: i32, y: i32) -> u8 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    ((h >> 8) % TILE_VARIANTS as u32) as u8
}

/// A patch of bog: `rows` of tile letters (D deep, w water, R reeds, m moss, u mud, c cursed).
fn ground(c: &mut Canvas, a: &Art, rows: &[&str], ox: i32, oy: i32) {
    for (ty, r) in rows.iter().enumerate() {
        for (tx, ch) in r.chars().enumerate() {
            let t = match ch {
                'D' => TileLook::Deep,
                'w' => TileLook::Water,
                'R' => TileLook::Reeds,
                'u' => TileLook::Mud,
                'c' => TileLook::Cursed,
                'f' => TileLook::Fern,
                _ => TileLook::Moss,
            };
            let v = variant(tx as i32, ty as i32);
            c.blit(a.tile(t, v), ox + tx as i32 * 16, oy + ty as i32 * 16);
        }
    }
}

/// A building bottom-aligned and centred on its footprint, its top-left square at (tx, ty), as
/// the game draws it.
fn put_building(c: &mut Canvas, a: &Art, b: BLook, ox: i32, oy: i32, tx: i32, ty: i32) {
    let s = a.building(b);
    let (fw, fh) = footprint(b);
    c.blit(
        s,
        ox + tx * 16 + fw * 16 / 2 - s.w / 2,
        oy + (ty + fh) * 16 - s.h,
    );
}

fn sheet(a: &Art) -> Canvas {
    let w = 400;
    let mut c = Canvas::new(w, 290, BG);
    c.rect(0, 0, w, 11, PANEL_HI);
    c.text(
        "THE SUNKEN CITADEL 5X4, BESIDE THE HOLLOW AND THE HALL",
        4,
        2,
        TEXT,
    );
    // Alone, bottom-aligned on one line.
    let base = 120;
    let mut x = 6;
    for (b, name) in [
        (BLook::Hall, "HALL 4X3"),
        (BLook::GorfHollow, "HOLLOW 4X3"),
        (BLook::Citadel, "CITADEL 5X4"),
    ] {
        let s = a.building(b);
        c.blit(s, x, base - s.h);
        c.text(name, x, base + 3, TEXT_DIM);
        x += s.w + 14;
    }
    // Heron, turtle and wisp for scale.
    for (look, pose) in [
        (Look::Heron, Pose::Walk0),
        (Look::Turtle, Pose::Walk0),
        (Look::Wisp, Pose::Fly0),
        (Look::Gorf, Pose::Walk0),
    ] {
        let s = a.creature(look, Age::Adult, pose, false);
        c.blit(s, x, base - s.h);
        x += s.w + 4;
    }
    // In place: the citadel on deep water in the bog, the Hollow and the Hall nearby.
    let oy = 136;
    c.text("IN PLACE ON THE BOG", 4, oy - 2, KEY);
    let map = [
        "mmmmRwwwwwwwwwwwwwwwRmmmm",
        "mmmmwwwDDDDDDDDwwwwwRRmmm",
        "mmmwwDDDDDDDDDDDDwwwwRmmm",
        "mmmwwDDDDDDDDDDDDDwwwmmmm",
        "mmwwwDDDDDDDDDDDDDwwwmmmm",
        "mmmwwDDDDDDDDDDDDwwwRmmmm",
        "mmmmwwwDDDDDDDDwwwRRmmmmm",
        "mmmmRwwwwwwwwwwwwRmmmmmmm",
        "mmmmmmRRmmmmmmmmmmmmmmmmm",
    ];
    ground(&mut c, a, &map, 0, oy + 8);
    put_building(&mut c, a, BLook::Citadel, 0, oy + 8, 8, 2);
    put_building(&mut c, a, BLook::Hall, 0, oy + 8, 0, 5);
    put_building(&mut c, a, BLook::GorfHollow, 0, oy + 8, 20, 4);
    // A heron in flight over it, a turtle on the near shore, a wisp drifting.
    let her = a.creature(Look::Heron, Age::Adult, Pose::Fly0, true);
    c.blit(her, 210, oy + 20);
    let tur = a.creature(Look::Turtle, Age::Adult, Pose::Walk0, true);
    c.blit(tur, 150, oy + 8 + 7 * 16 + 2);
    let wis = a.creature(Look::Wisp, Age::Adult, Pose::Fly1, false);
    c.blit(wis, 112, oy + 70);
    c
}

/// The citadel alone, for close-ups.
fn zoom(a: &Art) -> Canvas {
    let s = a.building(BLook::Citadel);
    let h = a.building(BLook::GorfHollow);
    let mut c = Canvas::new(s.w + h.w + 12, s.h + 8, BG);
    c.blit(s, 4, 4);
    c.blit(h, s.w + 8, 4 + s.h - h.h);
    c
}

fn write_ppm(path: &str, c: &Canvas, pals: &[[u32; 256]], scale: i32) {
    let n = pals.len() as i32;
    let gap = 4;
    let (w, h) = ((c.w * n + gap * (n - 1)) * scale, c.h * scale);
    let mut out = Vec::with_capacity((w * h * 3) as usize + 32);
    write!(out, "P6\n{w} {h}\n255\n").unwrap();
    for y in 0..h {
        for x in 0..w {
            let lx = x / scale;
            let panel = lx / (c.w + gap);
            let px = lx % (c.w + gap);
            let rgb = if px >= c.w {
                0
            } else {
                pals[panel as usize][c.px[((y / scale) * c.w + px) as usize] as usize]
            };
            out.extend_from_slice(&[(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]);
        }
    }
    fs::write(path, out).unwrap();
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/citadel.ppm".into());
    let scale = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    let a = Art::new();
    let day = palette(0, Sky::default());
    let night = palette(
        15,
        Sky {
            dark: 2,
            ..Sky::default()
        },
    );
    let pals = match std::env::args().nth(3).as_deref() {
        Some("day") => vec![day],
        Some("night") => vec![night],
        _ => vec![day, night],
    };
    let c = if std::env::args().nth(4).as_deref() == Some("zoom") {
        zoom(&a)
    } else {
        sheet(&a)
    };
    write_ppm(&path, &c, &pals, scale);
    println!("wrote {path}");
}
