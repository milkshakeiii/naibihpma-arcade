//! The living marsh: crops on their field tiles, wild resources, trees, herons and crows. Plants
//! and ground features use the background ramps (they dim at night) and a background-ink hull.
use super::kit::*;
use crate::art::*;
use crate::defs::*;

const T: i32 = 12;

// ---- small painters ------------------------------------------------------------------------------

/// A leafy crown, lit from the upper left: ramp `c` is (dark, mid, light, highlight).
fn crown(s: &mut Sprite, cx: i32, cy: i32, rx: i32, ry: i32, c: [u8; 4]) {
    s.ellipse(cx, cy, rx, ry, c[1]);
    shade_mass(s, cx, cy, rx, ry, c[1], c[0], c[2]);
    if rx >= 3 && ry >= 3 {
        s.ellipse(cx - rx / 3, cy - ry / 3, rx / 3, ry / 3, c[2]);
        s.dither_in(cx - rx / 3, cy - ry / 3, rx / 3 + 1, ry / 3 + 1, c[2], c[3]);
    }
    // leafy notches along the rim
    for k in 0..(rx + ry) {
        let h = hash(k, cx + cy, 7);
        let a = (h % 32) as i32;
        let (x, y) = rim(cx, cy, rx, ry, a);
        if s.get(x, y) != 0 && h % 3 == 0 {
            s.set(x, y, 0);
        }
    }
}

/// A point on an ellipse's rim, a in 0..32.
fn rim(cx: i32, cy: i32, rx: i32, ry: i32, a: i32) -> (i32, i32) {
    const S: [i32; 9] = [0, 25, 49, 71, 90, 106, 118, 125, 128];
    let sn = |i: i32| {
        let i = i.rem_euclid(32);
        match i {
            0..=8 => S[i as usize],
            9..=16 => S[(16 - i) as usize],
            17..=24 => -S[(i - 16) as usize],
            _ => -S[(32 - i) as usize],
        }
    };
    (cx + rx * sn(a + 8) / 128, cy + ry * sn(a) / 128)
}

fn trunk(s: &mut Sprite, x: i32, y0: i32, y1: i32, w: i32) {
    s.rect(x, y0, w, y1 - y0 + 1, TRUNK1);
    s.rect(x + w - 1, y0, 1, y1 - y0 + 1, TRUNK0);
    s.set(x - 1, y1, TRUNK0);
    s.set(x + w, y1, TRUNK0);
}

/// Dots of an accent colour (fruit, flowers) scattered over what is drawn.
fn dots(s: &mut Sprite, c: u8, n: i32, seed: u32, x0: i32, y0: i32, x1: i32, y1: i32) {
    let mut placed = 0;
    for k in 0..n * 6 {
        if placed >= n {
            break;
        }
        let h = hash(k, 3, seed);
        let x = x0 + (h % (x1 - x0 + 1).max(1) as u32) as i32;
        let y = y0 + (h / 101 % (y1 - y0 + 1).max(1) as u32) as i32;
        if s.get(x, y) != 0 && s.get(x, y) != c {
            s.set(x, y, c);
            placed += 1;
        }
    }
}

fn done(s: Sprite) -> Sprite {
    trim_top(&s.outlined_with(BGINK))
}

const LEAVES: [u8; 4] = [CANOPY0, CANOPY1, CANOPY2, CANOPY3];
const PALE_LEAVES: [u8; 4] = [CANOPY1, CANOPY2, CANOPY3, SPROUT];
const DARK_LEAVES: [u8; 4] = [CANOPY0, CANOPY0, CANOPY1, CANOPY2];

#[derive(Clone, Copy)]
enum Tree {
    Round,
    Cone,
    Weeping,
    Palm,
    Bamboo,
    Shrub,
    Tall,
}

/// A tree or shrub `w` wide, at a growth stage 0..3 (3 = mature, bearing `accent`).
fn tree(shape: Tree, leaves: [u8; 4], accent: Option<u8>, growth: u8, max_h: i32, w: i32) -> Sprite {
    let g = growth.min(3) as i32;
    let h = match shape {
        Tree::Shrub => 6 + g * 2,
        _ => ((max_h - 2) * (g + 2) / 5).max(7),
    };
    let mut s = Sprite::new(w - 2, h);
    let (sw, sh) = (s.w, s.h);
    let cx = sw / 2;
    let seed = (max_h * 7 + w) as u32 + g as u32;
    match shape {
        Tree::Round | Tree::Tall => {
            let r = (sw / 2).min(2 + g);
            let ty = if matches!(shape, Tree::Tall) { sh * 2 / 5 } else { sh / 2 };
            trunk(&mut s, cx - 1 + (g == 0) as i32, ty, sh - 1, if g >= 2 { 2 } else { 1 });
            let ry = (ty).min(r + 1).max(2);
            crown(&mut s, cx, ry, r, ry, leaves);
        }
        Tree::Cone => {
            trunk(&mut s, cx - 1, sh - 3, sh - 1, 2);
            let tiers = 2 + g;
            let top = 0;
            let bottom = sh - 3;
            for i in 0..tiers {
                let y = top + (bottom - top) * (i + 1) / tiers;
                let half = (1 + (i + 1) * (sw / 2) / tiers).min(sw / 2);
                for yy in y - (bottom - top) / tiers..=y {
                    let k = (yy - (y - (bottom - top) / tiers)).max(0);
                    let hw = (half * (k + 1) / ((bottom - top) / tiers + 1)).max(1);
                    for x in cx - hw..=cx + hw - 1 {
                        let c = if x < cx - hw / 2 { leaves[2] } else if x >= cx + hw / 2 { leaves[0] } else { leaves[1] };
                        s.set(x, yy, c);
                    }
                }
            }
            s.set(cx - 1, 0, leaves[2]);
        }
        Tree::Weeping => {
            trunk(&mut s, cx - 1, sh / 3, sh - 1, 2);
            crown(&mut s, cx, sh / 3, sw / 2 - 1, sh / 3, leaves);
            for x in (0..sw).step_by(2) {
                let len = sh / 3 + (hash(x, 1, seed) % 4) as i32;
                for y in sh / 3..(sh / 3 + len).min(sh - 2) {
                    if (x - cx).abs() > 1 {
                        s.set(x, y, if y % 2 == 0 { leaves[1] } else { leaves[2] });
                    }
                }
            }
        }
        Tree::Palm => {
            let fy = sh / 3;
            for y in fy..sh {
                s.set(cx, y, if y % 2 == 0 { TRUNK0 } else { TRUNK1 });
                s.set(cx - 1, y, TRUNK1);
            }
            for (dx, dy) in [(-5, 1), (-4, -1), (-2, -2), (0, -3), (2, -2), (4, -1), (5, 1), (-3, 2), (3, 2)] {
                s.line(cx, fy, cx + dx * (g + 2) / 5, fy + dy * (g + 2) / 5, leaves[1]);
                s.set(cx + dx * (g + 2) / 5, fy + dy * (g + 2) / 5, leaves[2]);
            }
            s.set(cx, fy, leaves[0]);
        }
        Tree::Bamboo => {
            for (i, x) in [cx - 3, cx - 1, cx + 1, cx + 3].iter().enumerate() {
                let top = (i as i32 % 2) * 2 + (3 - g);
                for y in top..sh {
                    s.set(*x, y, if (y + i as i32) % 4 == 0 { BAMBOO0 } else { BAMBOO1 });
                }
                for k in 0..3 {
                    let y = top + 1 + k * 3;
                    if y < sh - 2 {
                        s.set(x + if i % 2 == 0 { -1 } else { 1 }, y, leaves[2]);
                        s.set(x + if i % 2 == 0 { -2 } else { 2 }, y + 1, leaves[1]);
                    }
                }
            }
        }
        Tree::Shrub => {
            s.rect(cx - 1, sh - 2, 2, 2, TRUNK0);
            crown(&mut s, cx, sh - 1 - sh / 2, (sw / 2).min(2 + g), sh / 2, leaves);
        }
    }
    if g == 3 {
        if let Some(a) = accent {
            let n = 3 + sw / 3;
            dots(&mut s, a, n, seed, 0, 0, sw - 1, sh * 2 / 3);
        }
    }
    done(s)
}

// ---- crops ----------------------------------------------------------------------------------------

/// Stalks in a row of clumps: grasses (rice, wheat, millet...) whose heads ripen to `ripe`.
fn grass(growth: u8, stem: [u8; 2], ripe: [u8; 2], tall: i32, droop: bool) -> Sprite {
    let g = growth.min(3) as i32;
    let mut s = Sprite::new(T - 2, T - 2);
    let base = s.h - 1;
    let ht = [2, 4, 6, 7][g as usize] + tall;
    for (i, x) in [1, 4, 7].iter().enumerate() {
        let x = *x + (i as i32 % 2);
        let hh = (ht - (i as i32 % 2)).min(base);
        for k in 0..3 {
            let dx = k - 1;
            let top = base - hh + (k != 1) as i32;
            s.line(x + dx, base, x + dx * 2, top, if k == 1 { stem[1] } else { stem[0] });
            if g >= 2 {
                let (hx, hy) = (x + dx * 2 + if droop { 1 } else { 0 }, top);
                let c = if g == 3 { ripe } else { [SPROUT, CANOPY3] };
                s.set(hx, hy, c[1]);
                s.set(hx, hy + 1, c[0]);
                if droop && g == 3 {
                    s.set(hx + 1, hy + 1, c[1]);
                }
            }
        }
    }
    done(s)
}

/// A low bushy plant per tile: leaves with flowers or pods when ripe.
fn bushes(growth: u8, leaves: [u8; 4], accent: &[u8], seed: u32) -> Sprite {
    let g = growth.min(3) as i32;
    let mut s = Sprite::new(T - 2, T - 2);
    let r = 1 + g;
    for (cx, cy) in [(3, 6), (7, 4), (6, 8)] {
        if g == 0 {
            s.set(cx, cy + 1, SPROUT);
            s.set(cx - 1, cy, CANOPY3);
            s.set(cx + 1, cy, SPROUT);
            continue;
        }
        crown(&mut s, cx, cy, r.min(3), (r - 1).clamp(1, 2), leaves);
    }
    if g == 3 {
        for (i, &a) in accent.iter().enumerate() {
            let (sw, sh) = (s.w, s.h);
            dots(&mut s, a, 4, seed + i as u32, 0, 0, sw - 1, sh - 1);
        }
    }
    done(s)
}

/// Tall upright stalks (fibre crops, sugar cane), leaves along them.
fn tall_stalks(growth: u8, stem: [u8; 2], leaf: u8, top: Option<u8>, max: i32) -> Sprite {
    let g = growth.min(3) as i32;
    let h = ((max - 2) * (g + 1) / 4).max(4);
    let mut s = Sprite::new(T - 2, h);
    for (i, x) in [1, 4, 6, 8].iter().enumerate() {
        let t = (i as i32 % 2) * 2;
        for y in t..h {
            s.set(*x, y, if (y + i as i32) % 4 == 0 { stem[0] } else { stem[1] });
        }
        for y in (t + 1..h - 1).step_by(3) {
            let dir = if (y / 3 + i as i32) % 2 == 0 { -1 } else { 1 };
            s.set(x + dir, y, leaf);
            s.set(x + 2 * dir, y + 1, leaf);
        }
        if g == 3 {
            if let Some(c) = top {
                s.set(*x, t, c);
                s.set(*x, t + 1, c);
            }
        }
    }
    done(s)
}

/// A vine sprawling over the ground (kudzu, pumpkin, hempvine), its fruit or flowers when ripe.
fn vine(growth: u8, fruit: Option<(u8, u8)>, flowers: Option<u8>, seed: u32) -> Sprite {
    let g = growth.min(3) as i32;
    let mut s = Sprite::new(T - 2, T - 2);
    for k in 0..(4 + g * 5) {
        let h = hash(k, 5, seed);
        let x = (h % 10) as i32;
        let y = (h / 13 % 10) as i32;
        if (y - 5).abs() <= 1 + g * 2 {
            s.set(x, y, if h % 3 == 0 { CANOPY3 } else { CANOPY2 });
            s.set(x + 1, y, CANOPY1);
            if g >= 2 {
                s.set(x, y + 1, CANOPY1);
            }
        }
    }
    s.line(0, 5, 9, 4 + (seed % 3) as i32, CANOPY1);
    if g == 3 {
        if let Some((d, m)) = fruit {
            s.ellipse(5, 6, 2, 2, m);
            s.rect(4, 7, 3, 1, d);
            s.set(5, 4, TRUNK1);
        }
        if let Some(c) = flowers {
            dots(&mut s, c, 4, seed, 0, 0, 9, 9);
        }
    }
    done(s)
}

/// Lotus: floating pads on the water, a pink flower standing up when ripe.
fn lotus(growth: u8) -> Sprite {
    let g = growth.min(3) as i32;
    let mut s = Sprite::new(T - 2, T - 2);
    for (i, (cx, cy)) in [(3, 7), (7, 5), (6, 8)].iter().enumerate() {
        if i as i32 > g {
            break;
        }
        let r = 1 + g.min(2);
        s.ellipse(*cx, *cy, r, (r + 1) / 2, CANOPY2);
        s.set(*cx - r + 1, *cy, CANOPY3);
        s.set(*cx, *cy, CANOPY1);
    }
    if g == 3 {
        s.line(5, 6, 5, 2, CANOPY1);
        s.rect(4, 1, 3, 2, BLOOM0);
        s.set(5, 0, BLOOM1);
        s.set(4, 1, BLOOM1);
        s.set(6, 1, BLOOM1);
    }
    done(s)
}

pub fn crop(gi: u16, growth: u8) -> Sprite {
    let c = crop_raw(gi, growth);
    if c.h < T {
        bottom_in(&c, T, T)
    } else {
        c
    }
}

fn crop_raw(gi: u16, growth: u8) -> Sprite {
    let Some(g) = GOODS.get(gi as usize) else {
        return bushes(growth, LEAVES, &[], 1);
    };
    let ripe_of = |r: Ramp| [r.d, r.m];
    let v = own_ramp(g);
    match g.id {
        "rice_stalks" | "rice_stalks_irrigated" | "hungry_rice_stalks" => {
            grass(growth, [SPROUT, CANOPY3], [RIPE0, RIPE1], 0, true)
        }
        "wheat_stalks" => grass(growth, [CANOPY2, CANOPY3], [RIPE0, RIPE1], 1, false),
        "barley_stalks" => grass(growth, [CANOPY2, CANOPY3], [REED1, RIPE1], 1, true),
        "dark_barley_stalks" => grass(growth, [CANOPY2, CANOPY3], [TRUNK1, RIPE0], 1, true),
        "sorghum_stalks" => grass(growth, [CANOPY2, CANOPY3], [BLOOMR, TRUNK1], 3, true),
        "little_millet_stalks" => grass(growth, [CANOPY2, CANOPY3], [RIPE0, BLOOMY], 0, true),
        "sesame_stalks" => tall_stalks(growth, [CANOPY1, CANOPY2], CANOPY3, Some(BLOOMW), 11),
        "soybeans" => bushes(growth, LEAVES, &[RIPE0, REED1], 3),
        "rapeseed" => bushes(growth, PALE_LEAVES, &[BLOOMY, BLOOMY], 4),
        "pumpkin" => vine(growth, Some((NEWT0, NEWT2)), None, 5),
        "cotton_bolls" => bushes(growth, DARK_LEAVES, &[BLOOMW, BLOOMW], 6),
        "safflower_blossoms" => bushes(growth, PALE_LEAVES, &[LANTERN0, BLOOMY], 7),
        "white_sugar_cane" => tall_stalks(growth, [REED0, REED1], CANOPY3, None, 16),
        "brown_sugar_cane" => tall_stalks(growth, [TRUNK0, TRUNK1], CANOPY3, None, 16),
        "lotus_blossoms" => lotus(growth),
        "rushes" => tall_stalks(growth, [REED0, REED1], REED1, Some(TRUNK1), 12),
        "ramie_stalks" => tall_stalks(growth, [CANOPY1, CANOPY2], CANOPY3, None, 12),
        "hemp_stalks" => tall_stalks(growth, [CANOPY1, CANOPY3], CANOPY2, Some(SPROUT), 13),
        "velvetleaf_stalks" => tall_stalks(growth, [CANOPY1, CANOPY2], CANOPY3, Some(BLOOMY), 11),
        "kudzu_stalks" => vine(growth, None, Some(BLOOMB), 8),
        "climbing_hempvine_stalks" => vine(growth, None, Some(BLOOMW), 9),
        "indigofera_leaves" => bushes(growth, LEAVES, &[BLOOM0], 10),
        "pigweed_indigo_leaves" => bushes(growth, PALE_LEAVES, &[BLOOM0], 11),
        "woad_leaves" => bushes(growth, DARK_LEAVES, &[BLOOMY], 12),
        "knotweed_indigo_leaves" => bushes(growth, LEAVES, &[BLOOM1, BLOOM0], 13),
        // the grove
        "mulberry_leaves" | "mulberry_sticks" => tree(Tree::Round, LEAVES, Some(BLOOMR), growth, 14, T),
        "plums" => tree(Tree::Round, LEAVES, Some(PURPLE_BG), growth, 14, T),
        "gallnuts" => tree(Tree::Round, DARK_LEAVES, Some(TRUNK1), growth, 14, T),
        "scholartree_buds" => tree(Tree::Round, PALE_LEAVES, Some(BLOOMW), growth, 15, T),
        "tung_nuts" => tree(Tree::Round, LEAVES, Some(BLOOMW), growth, 15, T),
        "pine_resin" => tree(Tree::Cone, DARK_LEAVES, Some(RIPE1), growth, 16, T),
        "palm_leaves" | "palm_stems" => tree(Tree::Palm, LEAVES, None, growth, 16, T),
        "willow_sticks" => tree(Tree::Weeping, PALE_LEAVES, None, growth, 15, T),
        "elder_sticks" => tree(Tree::Shrub, LEAVES, Some(BLOOMW), growth, 12, T),
        "juniper_sticks" => tree(Tree::Cone, LEAVES, Some(BLOOMB), growth, 14, T),
        "rhododendron_sticks" => tree(Tree::Shrub, DARK_LEAVES, Some(BLOOM0), growth, 12, T),
        "berberine_sticks" => tree(Tree::Shrub, LEAVES, Some(BLOOMR), growth, 12, T),
        "smoke_tree_sticks" => tree(Tree::Shrub, PALE_LEAVES, Some(BLOOM1), growth, 12, T),
        "bayberry_sticks" => tree(Tree::Shrub, DARK_LEAVES, Some(BLOOMR), growth, 12, T),
        // the woodlot
        "pine_log" | "hemlock_log" => tree(Tree::Cone, DARK_LEAVES, None, growth, 20, T),
        "oak_log" | "elm_log" | "camphor_log" | "sandalwood_log" => {
            let l = if g.id == "camphor_log" { PALE_LEAVES } else { LEAVES };
            tree(Tree::Tall, l, None, growth, 20, T)
        }
        "jujube_log" => tree(Tree::Tall, LEAVES, Some(BLOOMR), growth, 18, T),
        "scholartree_log" => tree(Tree::Tall, PALE_LEAVES, Some(BLOOMW), growth, 20, T),
        "paulownia_log" => tree(Tree::Tall, PALE_LEAVES, Some(BLOOMB), growth, 20, T),
        "sappanwood_log" => tree(Tree::Tall, DARK_LEAVES, Some(BLOOMY), growth, 18, T),
        "arrow_bamboo" | "moso_bamboo" => {
            let h = if g.id == "moso_bamboo" { 20 } else { 16 };
            tree(Tree::Bamboo, PALE_LEAVES, None, growth, h, T)
        }
        _ => {
            let _ = ripe_of(v);
            bushes(growth, LEAVES, &[v.m], 14)
        }
    }
}

const PURPLE_BG: u8 = BLOOMB;

fn own_ramp(g: &GoodDef) -> Ramp {
    if g.variety != NO_TAG {
        variety_ramp(g.variety).unwrap_or(OAKWOOD)
    } else {
        OAKWOOD
    }
}

// ---- wild features --------------------------------------------------------------------------------

/// A rock outcrop in `rock` colours with flecks of `fleck`; harvested ones are a lower rubble.
fn outcrop(rock: [u8; 3], fleck: &[u8], ripe: bool, layered: bool, seed: u32) -> Sprite {
    let mut s = Sprite::new(T - 2, T - 2);
    let (cx, cy, rx, ry) = if ripe { (5, 6, 5, 4) } else { (5, 7, 4, 2) };
    s.ellipse(cx, cy, rx, ry, rock[1]);
    s.rect(cx - rx, cy, 2 * rx + 1, s.h - cy, rock[1]);
    if ripe {
        s.ellipse(cx - 1, cy - 3, rx - 2, 2, rock[1]);
    }
    shade_mass(&mut s, cx, cy, rx + 1, ry + 2, rock[1], rock[0], rock[2]);
    if layered {
        for y in (cy - ry..s.h).step_by(2) {
            for x in 0..s.w {
                if s.get(x, y) != 0 && (x + y / 2) % 5 != 0 {
                    s.set(x, y, rock[0]);
                }
            }
        }
    } else {
        for k in 0..4 {
            let h = hash(k, 9, seed);
            let x = 2 + (h % 6) as i32;
            let y = cy - 2 + (h / 7 % 4) as i32;
            s.over(x, y, rock[0]);
            s.over(x + 1, y + 1, rock[0]);
        }
    }
    let n = if ripe { 5 } else { 1 };
    for (i, &f) in fleck.iter().enumerate() {
        let (sw, sh) = (s.w, s.h);
        dots(&mut s, f, n, seed + i as u32 * 31, 1, 1, sw - 2, sh - 2);
    }
    done(s)
}

/// A wet bank of clay: a cut face of the clay above the mud; harvested is a dug hollow.
fn clay_bank(c: [u8; 3], ripe: bool) -> Sprite {
    let mut s = Sprite::new(T - 2, T - 2);
    s.ellipse(5, 7, 5, 3, MUD1);
    s.rect(0, 7, 10, 3, MUD1);
    s.rect(0, 9, 10, 1, MUD0);
    if ripe {
        s.ellipse(5, 5, 4, 3, c[1]);
        s.rect(1, 5, 9, 3, c[1]);
        shade_mass(&mut s, 5, 5, 4, 3, c[1], c[0], c[2]);
        s.rect(2, 4, 2, 1, c[2]);
        s.set(7, 6, c[0]);
        s.set(3, 7, c[0]);
    } else {
        s.ellipse(5, 7, 3, 1, MUD0);
        s.set(5, 7, c[0]);
        s.set(1, 6, c[1]);
        s.set(8, 6, c[1]);
    }
    done(s)
}

pub fn wild(feature: &str, ripe: bool) -> Sprite {
    match feature {
        "clay_red" => clay_bank([BRICK0, RCLAY, BRICK2], ripe),
        "clay_yellow" => clay_bank([THATCH0, YCLAY, PAPER0], ripe),
        "clay_blue" => clay_bank([IRON0, BCLAY, STEEL], ripe),
        "clay_white" => clay_bank([WALL0, WCLAY, COTTON], ripe),
        "clay_black" => clay_bank([COAL, KCLAY, IRON0], ripe),
        "clay_purple" => clay_bank([BRICK0, PCLAY, AXO0], ripe),
        "ore_copper" => outcrop([ROCK0, ROCK1, ROCK2], &[BRGREEN, COPPER1], ripe, false, 1),
        "ore_tin" => outcrop([ROCK0, ROCK1, ROCK2], &[COAL, TIN], ripe, false, 2),
        "ore_iron" => outcrop([ROCK0, ROCK1, ROCK2], &[RCLAY, BRICK0], ripe, false, 3),
        "ore_silver" => outcrop([ROCK0, ROCK1, ROCK2], &[SILVER1, SILVER0], ripe, false, 4),
        "ore_pyrite" => outcrop([ROCK0, ROCK1, ROCK2], &[ROOFY2, BRONZE1], ripe, false, 5),
        "ore_pyrolusite" => outcrop([ROCK0, ROCK1, ROCK2], &[INK, COAL], ripe, false, 6),
        "ore_ochre" => outcrop([MUD0, MUD1, MUD2], &[GOLDYEL, COPPER0], ripe, false, 7),
        "ore_vitriol" => outcrop([ROCK0, ROCK1, ROCK2], &[LTGREEN, BRGREEN], ripe, false, 8),
        "ore_alum" => outcrop([ROCK0, ROCK1, ROCK2], &[EYE, WALL2], ripe, false, 9),
        "seam_coal" => outcrop([ROCK0, ROCK1, ROCK2], &[COAL, INK, COAL], ripe, true, 10),
        "rock_granite" => outcrop([ROCK1, ROCK2, ROCK3], &[ROCK0, SNOW], ripe, false, 11),
        "rock_basalt" => outcrop([BGINK, ROCK0, ROCK1], &[ROCK2], ripe, true, 12),
        "rock_limestone" => outcrop([ROCK2, ROCK3, SNOW], &[ROCK1], ripe, false, 13),
        "rock_marble" => outcrop([ROCK3, SNOW, SNOW], &[BLOOMB, ROCK2], ripe, false, 14),
        "rock_sandstone" => outcrop([MUD0, BRICK1, BRICK2], &[BRICK0], ripe, true, 15),
        "rock_slate" => outcrop([ROCK0, ROOFG1, ROOFG2], &[ROCK0], ripe, true, 16),
        "beach_oyster" => {
            let mut s = Sprite::new(T - 2, T - 2);
            s.ellipse(5, 7, 5, 2, SAND1);
            s.rect(0, 7, 10, 3, SAND1);
            s.dither_rect(0, 8, 10, 2, SAND1, SAND0);
            let n = if ripe { 5 } else { 1 };
            for (x, y) in [(2, 6), (6, 5), (4, 8), (8, 7), (1, 8)].iter().take(n) {
                s.rect(*x, *y, 2, 1, SNOW);
                s.set(*x, y + 1, ROCK2);
                s.set(x + 1, y + 1, ROCK3);
            }
            done(s)
        }
        "beach_sand" => {
            let mut s = Sprite::new(T - 2, T - 2);
            let (ry, top) = if ripe { (4, 3) } else { (2, 6) };
            s.ellipse(5, 9, 5, ry + 2, SAND1);
            s.rect(0, 9, 10, 1, SAND0);
            for y in (top..10).step_by(2) {
                for x in 0..10 {
                    if s.get(x, y) != 0 && (x + y) % 4 == 0 {
                        s.set(x, y, SAND2);
                    }
                }
            }
            done(s)
        }
        "wild_kudzu" => vine(if ripe { 3 } else { 1 }, None, Some(BLOOMB), 21),
        "wild_hempvine" => vine(if ripe { 3 } else { 1 }, None, Some(BLOOMW), 22),
        "wild_velvetleaf" => tall_stalks(if ripe { 3 } else { 0 }, [CANOPY1, CANOPY2], CANOPY3, Some(BLOOMY), 12),
        "wild_rushes" => tall_stalks(if ripe { 3 } else { 0 }, [REED0, REED1], REED1, Some(TRUNK1), 12),
        "wild_lotus" => lotus(if ripe { 3 } else { 1 }),
        _ => wild_tree(feature, ripe),
    }
}

fn wild_tree(feature: &str, ripe: bool) -> Sprite {
    if !ripe {
        return stump(feature);
    }
    let w = 14;
    match feature {
        "tree_pine" => tree(Tree::Cone, DARK_LEAVES, None, 3, 22, w),
        "tree_hemlock" => tree(Tree::Cone, LEAVES, None, 3, 22, w),
        "tree_oak" => tree(Tree::Tall, LEAVES, Some(TRUNK1), 3, 22, w),
        "wild_bamboo" => tree(Tree::Bamboo, PALE_LEAVES, None, 3, 18, w),
        "wild_moso" => tree(Tree::Bamboo, LEAVES, None, 3, 22, w),
        "wild_plum" => tree(Tree::Round, LEAVES, Some(BLOOMB), 3, 16, w),
        "wild_palm" => tree(Tree::Palm, LEAVES, None, 3, 18, w),
        "wild_willow" => tree(Tree::Weeping, PALE_LEAVES, None, 3, 18, w),
        "wild_elder" => tree(Tree::Shrub, LEAVES, Some(BLOOMW), 3, 12, 12),
        "wild_rhododendron" => tree(Tree::Shrub, DARK_LEAVES, Some(BLOOM0), 3, 12, 12),
        "wild_gallnut" => tree(Tree::Round, DARK_LEAVES, Some(TRUNK1), 3, 16, w),
        _ => tree(Tree::Shrub, LEAVES, None, 3, 12, 12),
    }
}

/// What is left after cutting: a stump with a fresh shoot (bamboo leaves short culms).
fn stump(feature: &str) -> Sprite {
    let mut s = Sprite::new(T - 2, 7);
    if feature.contains("bamboo") || feature.contains("moso") {
        for x in [2, 4, 6, 8] {
            s.rect(x, 4, 1, 3, BAMBOO1);
            s.set(x, 4, BAMBOO0);
        }
        s.set(5, 2, SPROUT);
        s.set(5, 3, BAMBOO1);
        return done(s);
    }
    if matches!(feature, "wild_elder" | "wild_rhododendron") {
        for x in [3, 5, 7] {
            s.line(5, 6, x, 2, TRUNK1);
        }
        s.set(3, 2, SPROUT);
        s.set(7, 3, SPROUT);
        return done(s);
    }
    s.rect(3, 3, 5, 4, TRUNK1);
    s.rect(3, 3, 5, 1, RIPE0);
    s.set(5, 3, TRUNK0);
    s.rect(7, 4, 1, 3, TRUNK0);
    s.set(2, 6, TRUNK0);
    s.set(8, 6, TRUNK0);
    s.set(1, 5, SPROUT);
    s.set(1, 4, CANOPY3);
    s.set(0, 4, SPROUT);
    done(s)
}

// ---- birds ----------------------------------------------------------------------------------------

const HERON_KEY: &[(char, u8)] = &[
    ('h', HERON0),
    ('H', HERON1),
    ('W', HERON2),
    ('b', BEAK),
    ('k', INK),
    ('e', PUPIL),
];

/// A grey heron flying right: neck folded back, legs trailing, wings beating over 4 frames.
pub fn heron(frame: u8) -> Sprite {
    let rows: &[&str] = match frame % 4 {
        0 => &[
            "......hh........",
            ".....hHHh.......",
            "....hHHHHh......",
            "...hHHWHHh......",
            "...hHWWHh.......",
            "..hHWWHh....hk..",
            "hhhHHHHHHHHhHWbb",
            "..hhhhHHHHHHHh..",
            "........hhh.....",
            "................",
        ],
        1 | 3 => &[
            "................",
            "................",
            "............hk..",
            "...hhhhhhh..hWbb",
            "..hHHWWWWHHhHh..",
            "hhhHHHHHHHHHH...",
            "..hhhhHHHHHhh...",
            "......hhhh......",
            "................",
            "................",
        ],
        _ => &[
            "................",
            "................",
            "................",
            "............hk..",
            "hhhhhhHHHHhhHWbb",
            "..hhHHHHHHHHHh..",
            "....hHWWHHh.....",
            "....hHWWHh......",
            "...hHHWHh.......",
            "...hhhhh........",
        ],
    };
    grid(rows, HERON_KEY).outlined()
}

/// A heron standing in the shallows, watching.
pub fn heron_standing() -> Sprite {
    grid(
        &[
            "...hh....",
            "..hWkbbb.",
            "..hWh....",
            "...Wh....",
            "...Wh....",
            "..hWh....",
            ".hHWHh...",
            "hhHHHHh..",
            "hHHHHHh..",
            ".hHHHHh..",
            "..hhHh...",
            "...hh....",
            "....k....",
            "....k....",
            "...k.k...",
            "..k...k..",
        ],
        HERON_KEY,
    )
    .outlined()
}

/// A crow flapping right: wings up, then down.
pub fn crow(frame: u8) -> Sprite {
    let key = &[('d', CROW0), ('m', CROW1), ('b', IRON1), ('e', EYE)];
    let rows: &[&str] = if frame % 2 == 0 {
        &[
            "..d.....",
            "..dd....",
            "...dd.m.",
            "dddmmmeb",
            ".ddmmmm.",
            "........",
        ]
    } else {
        &[
            "........",
            "......m.",
            "dddmmmeb",
            ".ddmmmm.",
            "..dd....",
            "..d.....",
        ]
    };
    grid(rows, key).outlined()
}
