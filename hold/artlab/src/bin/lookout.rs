//! Preview of the leopard frogs' art: the Lookout and the dew fountain alone beside the Hall, Toad
//! Hall and the Twig Loft for scale; the leopard frog in every pose and age beside a toad and an
//! axolotl; then the Lookout and the fountain in place on marsh ground with a few leopard frogs.
//! Day palette on the left, night on the right, written as PPM at the game's 2x (or any scale).
//!
//! Run: `cargo run --release --bin lookout [out.ppm] [scale] [both|day|night|drip] [zoom]`
//! (defaults `target/lookout.ppm`, 2, both; `drip` shows three palette steps of the fountain's
//! running dew side by side; `zoom` writes the new art alone, `frogs` every frog frame, `lookout` or
//! `fountain` one building), then `sips -s format png target/lookout.ppm --out lookout.png`.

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
    /// Lay `rows` of tile letters (w water, R reeds, u mud, f fern, p path, P puddle, m moss).
    fn ground(&self, c: &mut Canvas, a: &Art, rows: &[&str]) {
        for (ty, r) in rows.iter().enumerate() {
            for (tx, ch) in r.chars().enumerate() {
                let t = match ch {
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
        age: Age,
        pose: Pose,
        left: bool,
        x: i32,
        y: i32,
    ) {
        let s = a.creature(look, age, pose, left);
        self.put(c, s, x - s.w / 2, y - s.h + 1);
    }

    fn deco(&self, c: &mut Canvas, a: &Art, d: Deco, x: i32, y: i32) {
        let s = a.deco(d);
        self.put(c, s, x - s.w / 2, y - s.h + 1);
    }
}

/// The poses a hero shows, in the order the sheet lays them out.
const POSES: [(Pose, &str); 7] = [
    (Pose::Walk0, "SIT"),
    (Pose::Walk1, "SPRING"),
    (Pose::Work0, "WORK"),
    (Pose::Work1, ""),
    (Pose::Strike, "SLING"),
    (Pose::DugIn, "DUG IN"),
    (Pose::Dream, "DREAM"),
];

fn sheet(a: &Art) -> Canvas {
    let w = 400;
    let mut c = Canvas::new(w, 350, BG);
    c.rect(0, 0, w, 11, PANEL_HI);
    c.text(
        "LOOKOUT AND DEW FOUNTAIN, BY THE HALL, TOAD HALL AND TWIG LOFT",
        4,
        2,
        TEXT,
    );
    // Alone, bottom-aligned on one line.
    let base = 92;
    let mut x = 6;
    for (b, name) in [
        (BLook::Hall, "HALL"),
        (BLook::ToadHall, "TOAD HALL"),
        (BLook::TwigLoft, "TWIG LOFT"),
        (BLook::WatchStump, "WATCH STUMP"),
        (BLook::Lookout, "LOOKOUT"),
        (BLook::DewFountain, "FOUNTAIN"),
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
        x += cw + 8;
    }
    // A leopard frog beside a toad and an axolotl, then every pose at every age.
    let row = 136;
    c.text("A LEOPARD FROG, A TOAD AND AN AXOLOTL", 4, row - 24, KEY);
    let mut x = 6;
    for (look, pose, left) in [
        (Look::LeopardFrog, Pose::Walk0, false),
        (Look::Toad, Pose::Walk0, false),
        (Look::Axolotl, Pose::Walk0, false),
        (Look::LeopardFrog, Pose::Strike, true),
        (Look::Toad, Pose::Strike, true),
        (Look::TreeFrog, Pose::Walk0, true),
    ] {
        let s = a.creature(look, Age::Adult, pose, left);
        c.blit(s, x, row - s.h);
        x += s.w + 4;
    }
    // Every pose facing right then left, one column per pose wide enough for every age.
    c.text("EVERY POSE AND AGE, RIGHT AND LEFT", 4, row + 10, KEY);
    let mut cols = vec![];
    let mut x = 40;
    for (pose, label) in POSES {
        let cw = Age::ALL
            .iter()
            .map(|&g| 2 * a.creature(Look::LeopardFrog, g, pose, false).w + 2)
            .max()
            .unwrap();
        c.text(label, x, row + 22, TEXT_DIM);
        cols.push(x);
        x += cw + 6;
    }
    let mut y = row + 48;
    for (age, name) in [(Age::Young, "YOUNG"), (Age::Adult, "ADULT"), (Age::Old, "OLD")] {
        c.text(name, 4, y - 8, TEXT_DIM);
        for (i, (pose, _)) in POSES.iter().enumerate() {
            let mut x = cols[i];
            for left in [false, true] {
                let s = a.creature(Look::LeopardFrog, age, *pose, left);
                c.blit(s, x, y - s.h);
                x += s.w + 2;
            }
        }
        y += 20;
    }
    // In place: the Lookout and the fountain on the marsh by the water, frogs about them.
    let oy = 246;
    c.text("IN PLACE ON THE MARSH", 4, oy - 2, KEY);
    let sc = Scene {
        x: 0,
        y: oy + 8,
        w,
        h: c.h - oy - 8,
    };
    sc.ground(
        &mut c,
        a,
        &[
            "wwwwwwRmmmmmmmmmmmmmmmmmmmm",
            "wwwwwRmmmmmfmmmmmmmmmmmmfmm",
            "wwwwRmmmmmmmmmpppmmmmmmmmmm",
            "wwwRRmmmmmmmmpppmmmmmfmmmmm",
            "wwwRmmmmfmmmmpppmmmmmmmmmmm",
            "wwRRmmmmmmmmmpppmmmmmmmmmmm",
        ],
    );
    sc.building(&mut c, a, BLook::Lookout, 5, 2);
    sc.building(&mut c, a, BLook::DewFountain, 10, 3);
    sc.building(&mut c, a, BLook::TwigLoft, 18, 3);
    sc.building(&mut c, a, BLook::ToadHall, 21, 3);
    sc.deco(&mut c, a, Deco::ReedClump, 60, 30);
    sc.deco(&mut c, a, Deco::Tree, 140, 40);
    for (look, age, pose, left, x, y) in [
        (Look::LeopardFrog, Age::Adult, Pose::Walk0, false, 70, 84),
        (Look::LeopardFrog, Age::Adult, Pose::Walk1, false, 136, 92),
        (Look::LeopardFrog, Age::Old, Pose::Walk0, true, 204, 90),
        (Look::LeopardFrog, Age::Young, Pose::Work0, false, 170, 92),
        (Look::LeopardFrog, Age::Adult, Pose::Strike, true, 132, 42),
        (Look::Toad, Age::Adult, Pose::Walk0, true, 300, 92),
        (Look::Axolotl, Age::Adult, Pose::Walk1, false, 244, 86),
    ] {
        sc.creature(&mut c, a, look, age, pose, left, x, y);
    }
    c
}

/// The new art alone, for close-ups.
fn zoom(a: &Art) -> Canvas {
    let mut c = Canvas::new(180, 70, BG);
    let mut x = 4;
    for b in [BLook::Lookout, BLook::DewFountain, BLook::DewFountainDry, BLook::WatchStump] {
        let s = a.building(b);
        c.blit(s, x, 66 - s.h);
        x += s.w + 6;
    }
    c
}

/// Every leopard frog frame at every age, beside the toad's and the axolotl's walking frames.
fn frogs(a: &Art) -> Canvas {
    let mut c = Canvas::new(250, 66, BG);
    let mut y = 18;
    for age in Age::ALL {
        let mut x = 2;
        for (pose, _) in POSES {
            let s = a.creature(Look::LeopardFrog, age, pose, false);
            c.blit(s, x, y - s.h);
            x += s.w + 2;
        }
        x += 6;
        for look in [Look::Toad, Look::Axolotl, Look::TreeFrog] {
            let s = a.creature(look, age, Pose::Walk0, false);
            c.blit(s, x, y - s.h);
            x += s.w + 2;
        }
        y += 22;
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
        .unwrap_or_else(|| "target/lookout.ppm".into());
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
        // Three steps of the glint rotation: the dew running down the fountain's streams.
        Some("drip") => (0..3)
            .map(|k| palette(k * 10, Sky::default()))
            .collect(),
        _ => vec![day, night],
    };
    let c = match std::env::args().nth(4).as_deref() {
        Some("zoom") => zoom(&a),
        Some("frogs") => frogs(&a),
        Some("lookout") => one(&a, BLook::Lookout),
        Some("fountain") => one(&a, BLook::DewFountain),
        Some("dry") => one(&a, BLook::DewFountainDry),
        _ => sheet(&a),
    };
    write_ppm(&path, &c, &pals, scale);
    println!("wrote {path}");
}
