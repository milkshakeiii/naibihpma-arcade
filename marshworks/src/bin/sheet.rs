//! Contact sheets of all of Marshworks' art, written as PPM files at 3x into a folder:
//! `cargo run --release --bin sheet -- <dir>`. Each page is a 480 x 360 framebuffer rendered
//! through the game's palette (by day, and a night page for the buildings with their windows lit).
use marshworks::art::*;
use marshworks::defs::*;
use marshworks::fb::{Fb, FB_H, FB_W};
use marshworks::sprites::*;
use std::io::Write;

const SCALE: usize = 3;

fn write_ppm(fb: &Fb, pal: &[u32; 256], path: &str) {
    let (w, h) = (FB_W as usize * SCALE, FB_H as usize * SCALE);
    let mut out = Vec::with_capacity(w * h * 3 + 20);
    out.extend_from_slice(format!("P6\n{w} {h}\n255\n").as_bytes());
    for y in 0..h {
        for x in 0..w {
            let c = pal[fb.px[(y / SCALE) * FB_W as usize + x / SCALE] as usize];
            out.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    std::fs::File::create(path)
        .and_then(|mut f| f.write_all(&out))
        .unwrap_or_else(|e| panic!("writing {path}: {e}"));
    println!("wrote {path}");
}

/// A grassy marsh ground to judge sprites in context.
fn ground(fb: &mut Fb) {
    for y in 0..FB_H {
        for x in 0..FB_W {
            let h = (x / 7 * 31 + y / 5 * 17 + (x * y) % 13) % 23;
            let c = if h == 0 {
                GRASS2
            } else if h == 5 {
                GRASS0
            } else {
                GRASS1
            };
            fb.pset(x, y, c);
        }
    }
}

/// A 12 x 12 tile of plain dirt (where goods lie).
fn tile(fb: &mut Fb, x: i32, y: i32, c: u8) {
    fb.rect(x, y, 12, 12, c);
    fb.pset(x + 2, y + 3, DIRT2);
    fb.pset(x + 8, y + 9, DIRT0);
}

fn label(fb: &mut Fb, s: &str, x: i32, y: i32) {
    fb.text(s, x + 1, y + 1, INK, 1);
    fb.text(s, x, y, TEXT, 1);
}

fn creatures(dir: &str) {
    let mut fb = Fb::default();
    ground(&mut fb);
    label(&mut fb, "FOLK: stand walk0-3 push0-1 pull0-1 work0-1 sleep eat0-1 cheer0-1", 4, 2);
    let frames: Vec<(Pose, u8)> = POSES
        .iter()
        .flat_map(|&p| (0..pose_frames(p)).map(move |f| (p, f)))
        .collect();
    for (row, &k) in KINDS.iter().enumerate() {
        let y = 14 + row as i32 * 26;
        label(&mut fb, &kind_def(k).name[..kind_def(k).name.len().min(9)], 2, y + 6);
        for (i, &(p, f)) in frames.iter().enumerate() {
            let x = 58 + i as i32 * 16;
            // a 12 x 12 tile outline under the feet for scale
            fb.rect(x, y + 14, 12, 12, if i % 2 == 0 { DIRT1 } else { DIRT0 });
            let s = creature(k, p, f, false);
            fb.blit(&s, x + (12 - s.w) / 2, y + 26 - s.h);
        }
        // pushing a crate, and walking left
        let x = 58 + frames.len() as i32 * 16 + 4;
        let s = creature(k, Pose::Push, (row % 2) as u8, false);
        fb.blit(&s, x, y + 26 - s.h);
        let crate_ = good_icon(good("oak_log"), &[]);
        fb.blit(&crate_, x + 12, y + 26 - crate_.h);
        let s = creature(k, Pose::Walk, 1, true);
        fb.blit(&s, x + 26, y + 26 - s.h);
        fb.blit(&portrait(k), x + 42, y + 10);
    }
    fb.blit(&magistrate(), 440, 300);
    let pal = palette(0, 0);
    write_ppm(&fb, &pal, &format!("{dir}/creatures.ppm"));
}

fn goods(dir: &str) {
    let mut fb = Fb::default();
    ground(&mut fb);
    for g in 0..GOODS.len() {
        let (cx, cy) = ((g % 24) as i32, (g / 24) as i32);
        let (x, y) = (2 + cx * 20, 2 + cy * 22);
        tile(&mut fb, x + 2, y, DIRT1);
        let s = good_icon(g as u16, &[]);
        fb.blit(&s, x + 3, y + 1);
        let n = format!("{g}");
        fb.text(&n, x + 10 - Fb::text_width(&n, 1) / 2, y + 13, TEXT, 1);
    }
    // variants: the same good in each of its materials
    let rows: [(&str, &str); 7] = [
        ("dyed_fabric", "dye"),
        ("knife", "metal"),
        ("workbench_kit", "wood"),
        ("bricks", "clay"),
        ("rope", "textiles"),
        ("whole_grain", "grain"),
        ("oil", "oil"),
    ];
    for (r, (id, cat)) in rows.iter().enumerate() {
        let y = 204 + r as i32 * 15;
        label(&mut fb, &id[..id.len().min(8)], 2, y + 2);
        let c = tag(cat);
        let mut x = 54;
        for t in 0..TAGS.len() as u16 {
            if variety_of(t).contains(&c) && x < FB_W - 12 {
                let carried = if *cat == "dye" { vec![tag("cotton"), t] } else { vec![t] };
                fb.blit(&good_icon(good(id), &carried), x, y);
                x += 12;
            }
        }
    }
    let pal = palette(0, 0);
    write_ppm(&fb, &pal, &format!("{dir}/goods.ppm"));
    for (g, d) in GOODS.iter().enumerate() {
        print!("{g}:{} ", d.id);
    }
    println!();
}

fn buildings(dir: &str) {
    for night in [false, true] {
        let mut page = 0;
        let mut fb = Fb::default();
        ground(&mut fb);
        let (mut x, mut y, mut row_h) = (4, 4, 0);
        for (i, s) in SITES.iter().enumerate() {
            let b = building(i, 12, night);
            let name = &s.label[..s.label.len().min(14)];
            let w = b.w.max(Fb::text_width(name, 1)) + 6;
            if x + w > FB_W {
                x = 4;
                y += row_h + 4;
                row_h = 0;
            }
            if y + b.h + 10 > FB_H {
                let pal = palette(0, if night { 200 } else { 0 });
                let n = if night { "night" } else { "day" };
                write_ppm(&fb, &pal, &format!("{dir}/buildings_{n}{page}.ppm"));
                page += 1;
                fb = Fb::default();
                ground(&mut fb);
                x = 4;
                y = 4;
                row_h = 0;
            }
            // the footprint, so the rise above it shows
            let top = y + b.h - s.h * TILE;
            for ty in 0..s.h {
                for tx in 0..s.w {
                    fb.frame_dotted(x + tx * TILE, top + ty * TILE, TILE, TILE, GRASS0);
                }
            }
            fb.blit(&b, x, y);
            label(&mut fb, name, x, y + b.h + 1);
            x += w;
            row_h = row_h.max(b.h + 10);
        }
        let pal = palette(0, if night { 200 } else { 0 });
        let n = if night { "night" } else { "day" };
        write_ppm(&fb, &pal, &format!("{dir}/buildings_{n}{page}.ppm"));
    }
}

fn misc(dir: &str) {
    let mut fb = Fb::default();
    ground(&mut fb);
    // icons on a panel
    fb.rect(0, 0, FB_W, 14, PANEL1);
    for (i, &ic) in ICONS.iter().enumerate() {
        fb.blit(&icon(ic), 2 + i as i32 * 11, 2);
    }
    // crops by field, each growth stage
    let mut y = 18;
    for site in SITES.iter().filter(|s| s.kind == SiteKind::Field) {
        let mut x = 2;
        for &g in site.recipes {
            if x + 50 > FB_W {
                x = 2;
                y += 24;
            }
            for growth in 0..4 {
                let ground_c = if site.id == "paddy" { WATER1 } else { SOIL1 };
                fb.rect(x, y + 8, 12, 12, ground_c);
                let c = crop(g, growth);
                fb.blit(&c, x + (12 - c.w) / 2, y + 20 - c.h);
                x += 12;
            }
            x += 3;
        }
        y += 24;
    }
    // wild features, ripe and harvested
    let mut feats: Vec<&str> = GOODS.iter().map(|g| g.wild).filter(|w| !w.is_empty()).collect();
    feats.sort();
    feats.dedup();
    let mut x = 2;
    y += 2;
    for f in feats {
        if x + 30 > FB_W {
            x = 2;
            y += 26;
        }
        for ripe in [true, false] {
            let w = wild(f, ripe);
            fb.blit(&w, x, y + 24 - w.h);
            x += w.w + 1;
        }
        x += 3;
    }
    y += 28;
    // birds, great works, portraits
    let mut x = 2;
    for f in 0..4 {
        fb.blit(&heron(f, false), x, y);
        x += 18;
    }
    fb.blit(&heron_standing(), x, y);
    x += 18;
    for f in 0..2 {
        fb.blit(&crow(f, false), x, y);
        x += 12;
    }
    for s in SITES.iter().filter(|s| s.wants != NO_GOOD) {
        let w = great_work(s.wants);
        fb.blit(&w, x, y);
        x += w.w + 3;
    }
    fb.blit(&magistrate(), x, y);
    let pal = palette(0, 0);
    write_ppm(&fb, &pal, &format!("{dir}/misc.ppm"));
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "sheet".to_string());
    std::fs::create_dir_all(&dir).expect("making the output folder");
    let only = std::env::args().nth(2).unwrap_or_default();
    if only.is_empty() || only == "folk" {
        creatures(&dir);
    }
    if only.is_empty() || only == "goods" {
        goods(&dir);
    }
    if only.is_empty() || only == "build" {
        buildings(&dir);
    }
    if only.is_empty() || only == "misc" {
        misc(&dir);
    }
}
