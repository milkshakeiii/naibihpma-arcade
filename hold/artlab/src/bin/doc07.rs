//! Preview of document 07's art: the watch stump and fern bed, speech bubbles and their icons,
//! the map's marks and the CALL HOME icon, each alone and in place beside the art it sits with.
//! Day palette on the left, night on the right, written as PPM.
//!
//! Run: `cargo run --release --bin doc07 [out.ppm] [scale] [both|day|night] [zoom]` (defaults
//! `target/doc07.ppm`, 4, both; `zoom` writes close-ups of the new sprites alone instead), then
//! `sips -s format png target/doc07.ppm --out doc07-sheet.png`.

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

/// Lays out labelled cells left to right, wrapping at the width.
struct Flow {
    c: Canvas,
    x: i32,
    y: i32,
    row_h: i32,
}

impl Flow {
    fn new(w: i32, title: &str) -> Flow {
        let mut c = Canvas::new(w, 1000, BG);
        c.rect(0, 0, w, 11, PANEL_HI);
        c.text(title, 4, 2, TEXT);
        Flow {
            c,
            x: 4,
            y: 15,
            row_h: 0,
        }
    }

    fn newline(&mut self) {
        if self.x > 4 {
            self.y += self.row_h + 4;
        }
        self.x = 4;
        self.row_h = 0;
    }

    fn label(&mut self, s: &str) {
        self.newline();
        self.c.text(s, 4, self.y, KEY);
        self.y += 10;
    }

    /// Sprites side by side as one cell, bottom-aligned, with a caption underneath.
    fn cell(&mut self, sprites: &[&Sprite], caption: &str) {
        let gap = 2;
        let sw: i32 = sprites.iter().map(|s| s.w).sum::<i32>() + gap * (sprites.len() as i32 - 1);
        let sh = sprites.iter().map(|s| s.h).max().unwrap_or(0);
        let cw = sw.max(Fb::text_width(caption, 1)) + 6;
        let ch = sh + if caption.is_empty() { 2 } else { 10 };
        if self.x + cw > self.c.w - 2 {
            self.newline();
        }
        let mut x = self.x;
        for s in sprites {
            self.c.blit(s, x, self.y + sh - s.h);
            x += s.w + gap;
        }
        if !caption.is_empty() {
            self.c.text(caption, self.x, self.y + sh + 2, TEXT_DIM);
        }
        self.x += cw;
        self.row_h = self.row_h.max(ch);
    }

    fn finish(mut self) -> Canvas {
        self.newline();
        let h = self.y + 2;
        let mut out = Canvas::new(self.c.w, h, BG);
        out.px
            .copy_from_slice(&self.c.px[..(h * self.c.w) as usize]);
        out
    }
}

/// A patch of map: `rows` of tile letters (m moss, f fern, w water, u mud, p path).
fn ground(a: &Art, rows: &[&str]) -> Sprite {
    let (tw, th) = (rows[0].len() as i32, rows.len() as i32);
    let mut s = Sprite::new(tw * 16, th * 16);
    for (ty, r) in rows.iter().enumerate() {
        for (tx, ch) in r.chars().enumerate() {
            let t = match ch {
                'f' => TileLook::Fern,
                'w' => TileLook::Water,
                'u' => TileLook::Mud,
                'p' => TileLook::Path,
                _ => TileLook::Moss,
            };
            let v = (tx * 5 + ty * 3) as u8;
            s.blit(a.tile(t, v), tx as i32 * 16, ty as i32 * 16);
        }
    }
    s
}

/// A building bottom-aligned to its footprint with its top-left square at (tx, ty).
fn put_building(s: &mut Sprite, a: &Art, b: BLook, tx: i32, ty: i32) {
    let sp = a.building(b);
    let (_, fh) = footprint(b);
    s.blit(sp, tx * 16, (ty + fh) * 16 - sp.h);
}

/// A bubble with an icon in it, at the place the game puts it.
fn bubble_with(a: &Art, icon: &Sprite) -> Sprite {
    let mut b = a.bubble().clone();
    b.blit(icon, 2, 1);
    b
}

/// A creature standing with its feet at (x, y), and its bubble over its head, the tail pointing
/// down at it.
fn speaker(g: &mut Sprite, a: &Art, s: &Sprite, x: i32, y: i32, b: Option<&Sprite>) {
    g.blit(s, x, y - s.h);
    if let Some(icon) = b {
        g.blit(&bubble_with(a, icon), x + s.w / 2 - 2, y - s.h - 14);
    }
}

/// A 13 x 13 button with a UI icon on it, as the game draws one.
fn button(a: &Art, u: UiLook) -> Sprite {
    let mut b = Sprite::new(13, 13);
    b.rect(0, 0, 13, 13, INK);
    b.rect(1, 1, 11, 11, BTN_HI);
    b.rect(2, 2, 10, 10, BTN_LO);
    b.rect(2, 2, 9, 9, BTN);
    b.blit(a.ui(u), 1, 1);
    b
}

fn sheet(a: &Art) -> Canvas {
    let mut f = Flow::new(330, "DOCUMENT 07: NEW ART (DAY LEFT, NIGHT RIGHT)");

    f.label("WATCH STUMP 2X2 AND FERN BED 2X1, NEXT TO OLD ONES");
    f.cell(&[a.building(BLook::WatchStump)], "WATCH STUMP");
    f.cell(&[a.building(BLook::FernBed)], "FERN BED");
    f.cell(&[a.building(BLook::NewtHouse)], "NEWT HOUSE");
    f.cell(&[a.building(BLook::TwigLoft)], "TWIG LOFT");
    f.cell(&[a.building(BLook::Burrow)], "BURROW");
    f.newline();
    let mut g = ground(
        a,
        &[
            "mmmmmmmmmmmmmmmmmmm",
            "mmmmmmmmmmmmmmmmmmm",
            "mmmmmmmmmmmmmmmmmmm",
            "mmmmmmmmmmmmmmmmmmm",
            "mmmmmmmmmmmmmmmmmmm",
        ],
    );
    put_building(&mut g, a, BLook::NewtHouse, 0, 2);
    put_building(&mut g, a, BLook::WatchStump, 3, 2);
    put_building(&mut g, a, BLook::Burrow, 6, 2);
    // A fern bed with fern spots round it, and another on its own.
    put_building(&mut g, a, BLook::FernBed, 10, 3);
    for (tx, ty, st) in [(9, 3, 3), (12, 3, 2), (10, 2, 3), (11, 4, 1)] {
        g.blit(a.spot(SpotLook::Fern, st), tx * 16, ty * 16);
    }
    put_building(&mut g, a, BLook::FernBed, 13, 1);
    put_building(&mut g, a, BLook::TwigLoft, 15, 2);
    // Folk round the stump with bubbles over their heads.
    let newt = a.creature(Look::Newt, Age::Adult, Pose::Walk0, false);
    let young = a.creature(Look::Newt, Age::Young, Pose::Walk1, true);
    let toad = a.creature(Look::Toad, Age::Adult, Pose::Walk0, true);
    let axo = a.creature(Look::Axolotl, Age::Adult, Pose::Walk0, false);
    speaker(
        &mut g,
        a,
        newt,
        84,
        76,
        Some(a.bubble_icon(BubbleLook::Alarm)),
    );
    speaker(
        &mut g,
        a,
        young,
        34,
        76,
        Some(a.bubble_icon(BubbleLook::Feet)),
    );
    speaker(
        &mut g,
        a,
        toad,
        128,
        40,
        Some(a.bubble_icon(BubbleLook::Skull)),
    );
    speaker(
        &mut g,
        a,
        axo,
        220,
        40,
        Some(a.bubble_icon(BubbleLook::Heart)),
    );
    speaker(
        &mut g,
        a,
        newt,
        196,
        76,
        Some(a.bubble_icon(BubbleLook::Sun)),
    );
    f.cell(&[&g], "IN PLACE, WITH BUBBLES OVER FOLK");

    f.label("BUBBLES: EMPTY, EACH ICON, ITEM ICONS IN ONE");
    let mut bubbles = vec![a.bubble().clone()];
    for b in BubbleLook::ALL {
        bubbles.push(bubble_with(a, a.bubble_icon(b)));
    }
    for i in [ItemLook::Dew, ItemLook::IronSpear, ItemLook::SunOrb] {
        bubbles.push(bubble_with(a, a.item(i)));
    }
    let refs: Vec<&Sprite> = bubbles.iter().collect();
    f.cell(&refs, "");
    f.newline();
    for b in BubbleLook::ALL {
        f.cell(&[a.bubble_icon(b)], &format!("{b:?}").to_uppercase());
    }

    f.label("MARKS: ALONE, BY THE REWARD FLAG, IN PLACE");
    for m in MarkLook::ALL {
        f.cell(&[a.mark(m)], &format!("{m:?}").to_uppercase());
    }
    f.cell(&[a.flag()], "FLAG");
    let mut g = ground(a, &["mmmmmmmmm", "mmmmmmmmm", "mmmmmmmmm"]);
    // The heron's mark on a fallen house, a pennant by a stump that held.
    g.blit(a.ruin(2, 2), 0, 16);
    let r = a.mark(MarkLook::Ruin);
    g.blit(r, 12, 44 - r.h);
    put_building(&mut g, a, BLook::WatchStump, 3, 1);
    let p = a.mark(MarkLook::Pennant);
    g.blit(p, 86, 46 - p.h);
    g.blit(r, 108, 24 - r.h);
    g.blit(p, 120, 24 - p.h);
    let fl = a.flag();
    g.blit(fl, 132, 24 - fl.h);
    f.cell(&[&g], "IN PLACE");

    f.label("UI: CALL HOME, BESIDE OTHER BUTTONS");
    let buttons: Vec<Sprite> = [
        UiLook::Call,
        UiLook::Pause,
        UiLook::Fast,
        UiLook::Magic,
        UiLook::RainCall,
        UiLook::OldSong,
        UiLook::Guard,
    ]
    .iter()
    .map(|&u| button(a, u))
    .collect();
    let refs: Vec<&Sprite> = buttons.iter().collect();
    f.cell(&refs, "");
    f.cell(&[a.ui(UiLook::Call)], "CALL");
    f.finish()
}

/// Close-ups of every new sprite, for checking pixels at 8x.
fn closeups(a: &Art) -> Canvas {
    let mut f = Flow::new(170, "CLOSE-UPS");
    f.cell(&[a.building(BLook::WatchStump)], "");
    f.cell(&[a.building(BLook::FernBed)], "");
    f.newline();
    let mut bubbles = vec![a.bubble().clone()];
    for b in BubbleLook::ALL {
        bubbles.push(bubble_with(a, a.bubble_icon(b)));
    }
    let refs: Vec<&Sprite> = bubbles.iter().collect();
    f.cell(&refs, "");
    f.newline();
    let mut b = Sprite::new(13, 13);
    b.rect(0, 0, 13, 13, INK);
    b.rect(1, 1, 11, 11, BTN_HI);
    b.rect(2, 2, 10, 10, BTN_LO);
    b.rect(2, 2, 9, 9, BTN);
    b.blit(a.ui(UiLook::Call), 1, 1);
    f.cell(
        &[
            &b,
            a.mark(MarkLook::Ruin),
            a.mark(MarkLook::Pennant),
            a.flag(),
        ],
        "",
    );
    f.finish()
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
        .unwrap_or_else(|| "target/doc07.ppm".into());
    let scale = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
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
        closeups(&a)
    } else {
        sheet(&a)
    };
    write_ppm(&path, &c, &pals, scale);
    println!("wrote {path}");
}
