//! Preview of the Underbrush's art (document 10): the shrike and the three packs' lairs. The lairs
//! alone beside the heron's Nest, Gorf's Stone and Gorf's Hollow for scale; a pack of five shrikes
//! beside a heron and a toad, and every shrike pose; then each lair in place on marsh ground with
//! its pack about it. Day palette on the left, night on the right, written as PPM at the game's 2x
//! (or any scale).
//!
//! Run: `cargo run --release --bin underbrush [out.ppm] [scale] [both|day|night] [zoom]`
//! (defaults `target/underbrush.ppm`, 2, both; `zoom` writes the new art alone instead), then
//! `sips -s format png target/underbrush.ppm --out underbrush.png`.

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

    /// Blit only inside the clip rectangle (a scene's window onto the ground).
    #[allow(clippy::too_many_arguments)]
    fn blit_clip(&mut self, s: &Sprite, x: i32, y: i32, cx: i32, cy: i32, cw: i32, ch: i32) {
        for sy in 0..s.h {
            for sx in 0..s.w {
                let (px, py) = (x + sx, y + sy);
                let c = s.get(sx, sy);
                if c != 0 && px >= cx && py >= cy && px < cx + cw && py < cy + ch {
                    self.set(px, py, c);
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

/// A scene in a window of the canvas: ground tiles, then everything else drawn in it is clipped.
struct Scene {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Scene {
    /// Lay `rows` of tile letters (D deep, w water, R reeds, u mud, f fern, p path, m moss).
    fn ground(&self, c: &mut Canvas, a: &Art, rows: &[&str]) {
        for (ty, r) in rows.iter().enumerate() {
            for (tx, ch) in r.chars().enumerate() {
                let t = match ch {
                    'D' => TileLook::Deep,
                    'w' => TileLook::Water,
                    'R' => TileLook::Reeds,
                    'u' => TileLook::Mud,
                    'f' => TileLook::Fern,
                    'p' => TileLook::Path,
                    'P' => TileLook::Puddle,
                    _ => TileLook::Moss,
                };
                let v = variant(tx as i32 + self.x, ty as i32 + self.y);
                self.put(c, a.tile(t, v), tx as i32 * 16, ty as i32 * 16);
            }
        }
    }

    fn put(&self, c: &mut Canvas, s: &Sprite, x: i32, y: i32) {
        c.blit_clip(s, self.x + x, self.y + y, self.x, self.y, self.w, self.h);
    }

    /// A building bottom-aligned and centred on its footprint, its top-left square at (tx, ty), as
    /// the game draws it.
    fn building(&self, c: &mut Canvas, a: &Art, b: BLook, tx: i32, ty: i32) {
        let s = a.building(b);
        let (fw, fh) = footprint(b);
        self.put(c, s, tx * 16 + fw * 16 / 2 - s.w / 2, (ty + fh) * 16 - s.h);
    }

    /// A creature standing with its feet at (x, y) (its hull row on y), as the game plants them.
    #[allow(clippy::too_many_arguments)]
    fn creature(
        &self,
        c: &mut Canvas,
        a: &Art,
        look: Look,
        pose: Pose,
        left: bool,
        x: i32,
        y: i32,
    ) {
        let s = a.creature(look, Age::Adult, pose, left);
        self.put(c, s, x - s.w / 2, y - s.h + 1);
    }

    fn deco(&self, c: &mut Canvas, a: &Art, d: Deco, x: i32, y: i32) {
        let s = a.deco(d);
        self.put(c, s, x - s.w / 2, y - s.h + 1);
    }
}

fn sheet(a: &Art) -> Canvas {
    let w = 400;
    let mut c = Canvas::new(w, 280, BG);
    c.rect(0, 0, w, 11, PANEL_HI);
    c.text(
        "THE UNDERBRUSH: THE THREE LAIRS, AND THE NEST, STONE AND HOLLOW",
        4,
        2,
        TEXT,
    );
    // Alone, bottom-aligned on one line, the lairs after the old ones.
    let base = 88;
    let mut x = 6;
    for (b, name) in [
        (BLook::Nest, "NEST"),
        (BLook::GorfStone, "STONE"),
        (BLook::GorfHollow, "HOLLOW"),
        (BLook::Rookery, "ROOKERY"),
        (BLook::Wallow, "WALLOW"),
        (BLook::WispRing, "WISP RING"),
    ] {
        let s = a.building(b);
        let (fw, fh) = footprint(b);
        let size = format!("{fw}X{fh}");
        let lw = Fb::text_width(name, 1);
        let cw = s.w.max(lw);
        c.blit(s, x + (cw - s.w) / 2, base - s.h);
        c.text(name, x + (cw - lw) / 2, base + 3, TEXT_DIM);
        c.text(
            &size,
            x + (cw - Fb::text_width(&size, 1)) / 2,
            base + 11,
            TEXT_DIM,
        );
        x += cw + 7;
    }
    // A pack of five shrikes, a heron and a toad for scale; then every shrike pose.
    let row = 144;
    c.text("A PACK, A HERON AND A TOAD", 4, row - 32, KEY);
    let mut x = 6;
    for (look, pose, left) in [
        (Look::Shrike, Pose::Walk0, false),
        (Look::Shrike, Pose::Fly0, false),
        (Look::Shrike, Pose::Walk0, true),
        (Look::Shrike, Pose::Fly1, true),
        (Look::Shrike, Pose::Strike, false),
        (Look::Heron, Pose::Walk0, true),
        (Look::Toad, Pose::Walk0, true),
    ] {
        let s = a.creature(look, Age::Adult, pose, left);
        let lift = if matches!(pose, Pose::Fly0 | Pose::Fly1) {
            8
        } else {
            0
        };
        c.blit(s, x, row - s.h - lift);
        x += s.w + 3;
    }
    c.text("EVERY SHRIKE POSE", 186, row - 32, KEY);
    let mut x = 186;
    for p in Pose::ALL {
        let s = a.creature(Look::Shrike, Age::Adult, p, false);
        let lift = if matches!(p, Pose::Fly0 | Pose::Fly1) {
            4
        } else {
            0
        };
        c.blit(s, x, row - s.h + lift);
        x += s.w + 2;
    }
    // Each lair in place on marsh ground with its pack.
    let oy = 158;
    c.text(
        "IN PLACE: THE ROOKERY, THE WALLOW, THE RING",
        4,
        oy - 2,
        KEY,
    );
    let (sw, sh, sy) = (128, 112, oy + 8);
    // The Thorn Rookery in a fern glade at the thicket's edge.
    let r = Scene {
        x: 2,
        y: sy,
        w: sw,
        h: sh,
    };
    r.ground(
        &mut c,
        a,
        &[
            "mmfmmmmm", "mmmmmfmm", "fmmmmmmm", "mmmmmmmf", "mmfmmmmm", "mmmmmfmm", "mmmmmmmm",
        ],
    );
    r.deco(&mut c, a, Deco::Tree, 10, 40);
    r.deco(&mut c, a, Deco::Mushroom, 110, 100);
    r.building(&mut c, a, BLook::Rookery, 2, 2);
    for (pose, left, x, y) in [
        (Pose::Walk0, false, 28, 100),
        (Pose::Work0, true, 98, 92),
        (Pose::Fly0, false, 104, 26),
        (Pose::Fly1, true, 20, 62),
        (Pose::Strike, true, 112, 60),
    ] {
        r.creature(&mut c, a, Look::Shrike, pose, left, x, y);
    }
    // The Wallow at the water's edge, turtles about it.
    let wl = Scene {
        x: 2 + sw + 4,
        y: sy,
        w: sw,
        h: sh,
    };
    wl.ground(
        &mut c,
        a,
        &[
            "wwwwwwww", "uwwwwwRw", "uuuwwwww", "uuuuuwRm", "muuuuumm", "mmuumumm", "mmmmmmmm",
        ],
    );
    wl.building(&mut c, a, BLook::Wallow, 2, 2);
    for (pose, left, x, y) in [
        (Pose::Walk0, true, 24, 100),
        (Pose::Walk1, false, 108, 98),
        (Pose::DugIn, false, 108, 30),
    ] {
        wl.creature(&mut c, a, Look::Turtle, pose, left, x, y);
    }
    wl.deco(&mut c, a, Deco::ReedClump, 10, 46);
    // The Wisp Ring in a mossy hollow, its wisps drifting round it.
    let wr = Scene {
        x: 2 + 2 * (sw + 4),
        y: sy,
        w: sw,
        h: sh,
    };
    wr.ground(
        &mut c,
        a,
        &[
            "mmmmmmmm", "mmmmfmmm", "mmmmmmmm", "mfmmmmmm", "mmmmmmfm", "mmmmmmmm", "mmmmmmmm",
        ],
    );
    wr.deco(&mut c, a, Deco::Stone, 112, 30);
    wr.deco(&mut c, a, Deco::Mushroom, 14, 104);
    wr.building(&mut c, a, BLook::WispRing, 2, 2);
    for (pose, x, y) in [
        (Pose::Fly0, 18, 50),
        (Pose::Fly1, 104, 44),
        (Pose::Walk1, 94, 100),
        (Pose::Work0, 30, 98),
        (Pose::Strike, 64, 14),
    ] {
        wr.creature(&mut c, a, Look::Wisp, pose, false, x, y);
    }
    c
}

/// The new art alone, for close-ups: every shrike pose, then the three lairs.
fn zoom(a: &Art) -> Canvas {
    let mut c = Canvas::new(230, 104, BG);
    let mut x = 4;
    for p in Pose::ALL {
        let s = a.creature(Look::Shrike, Age::Adult, p, false);
        c.blit(s, x, 18 - s.h);
        x += s.w + 2;
    }
    let h = a.creature(Look::Heron, Age::Adult, Pose::Walk0, false);
    c.blit(h, x + 2, 18 - h.h);
    let mut x = 4;
    for b in [BLook::Rookery, BLook::Wallow, BLook::WispRing] {
        let s = a.building(b);
        c.blit(s, x, 100 - s.h);
        x += s.w + 6;
    }
    c
}

/// One building alone on the panel colour, for the closest look.
fn one(a: &Art, b: BLook) -> Canvas {
    let s = a.building(b);
    let mut c = Canvas::new(s.w + 4, s.h + 4, BG);
    c.blit(s, 2, 2);
    c
}

/// Every shrike pose beside the heron and the crow, for the closest look.
fn birds(a: &Art) -> Canvas {
    let mut c = Canvas::new(150, 22, BG);
    let mut x = 2;
    for p in [
        Pose::Walk0,
        Pose::Walk1,
        Pose::Work0,
        Pose::Work1,
        Pose::Strike,
        Pose::Fly0,
        Pose::Fly1,
    ] {
        let s = a.creature(Look::Shrike, Age::Adult, p, false);
        c.blit(s, x, 20 - s.h);
        x += s.w + 2;
    }
    for l in [Look::Heron, Look::Crow] {
        let s = a.creature(l, Age::Adult, Pose::Walk0, false);
        c.blit(s, x, 20 - s.h);
        x += s.w + 2;
    }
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
        .unwrap_or_else(|| "target/underbrush.ppm".into());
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
    let c = match std::env::args().nth(4).as_deref() {
        Some("zoom") => zoom(&a),
        Some("birds") => birds(&a),
        Some("rookery") => one(&a, BLook::Rookery),
        Some("wallow") => one(&a, BLook::Wallow),
        Some("ring") => one(&a, BLook::WispRing),
        _ => sheet(&a),
    };
    write_ppm(&path, &c, &pals, scale);
    println!("wrote {path}");
}
