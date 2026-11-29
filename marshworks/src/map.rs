//! The land: terrain, elevation and the wild resources, generated from a seed. A river runs from
//! the northern hills, through the marsh, to the sea in the south. Stone, ores and coal are in the
//! hills; clay banks follow the river; forests, groves of bamboo and wild plants fill the rest.
//! Nothing is built: the player lays out the whole town.

use crate::defs::*;
use crate::rng::Rng;

pub const MW: i32 = 128;
pub const MH: i32 = 96;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ter {
    Grass,
    Meadow,
    Marsh,
    Shallow,
    Water,
    Deep,
    Sand,
    Mud,
    Hill,
}

impl Ter {
    /// Folk can walk here (water needs a bridge; axolotls wade shallows).
    pub fn walk(self) -> bool {
        !matches!(self, Ter::Water | Ter::Deep | Ter::Shallow)
    }
    /// Ticks to walk a tile.
    pub fn walk_ticks(self) -> u32 {
        match self {
            Ter::Marsh | Ter::Mud => 3,
            Ter::Hill => 3,
            Ter::Shallow => 4,
            _ => 2,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Wild {
    pub x: i32,
    pub y: i32,
    pub g: u16,
    /// Index into WILD_FEATURES (for the art).
    pub feature: &'static str,
    pub growth: u32,
    /// Goods gathered and waiting to be set out next to it.
    pub pending: u8,
    pub worker: u32,
}

pub struct Land {
    pub ter: Vec<Ter>,
    pub elev: Vec<u8>,
    /// Floods in the rains unless a dike holds it off.
    pub low: Vec<bool>,
    pub wilds: Vec<Wild>,
    pub start: (i32, i32),
}

pub fn idx(x: i32, y: i32) -> usize {
    (y * MW + x) as usize
}

pub fn inside(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MW && y < MH
}

pub fn noise(seed: u64, x: i32, y: i32, cell: i32) -> f32 {
    let h = |cx: i32, cy: i32| -> f32 {
        let mut r = Rng::new(seed ^ ((cx as u64) << 32) ^ (cy as u64 & 0xffff_ffff) ^ 0xA5A5);
        (r.next() >> 40) as f32 / (1u64 << 24) as f32
    };
    let (cx, cy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = ((x.rem_euclid(cell)) as f32 / cell as f32, (y.rem_euclid(cell)) as f32 / cell as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let a = h(cx, cy) + (h(cx + 1, cy) - h(cx, cy)) * sx;
    let b = h(cx, cy + 1) + (h(cx + 1, cy + 1) - h(cx, cy + 1)) * sx;
    a + (b - a) * sy
}

fn fbm(seed: u64, x: i32, y: i32) -> f32 {
    noise(seed, x, y, 24) * 0.55 + noise(seed + 1, x, y, 12) * 0.3 + noise(seed + 2, x, y, 6) * 0.15
}

pub fn generate(seed: u64) -> Land {
    let mut rng = Rng::new(seed);
    let n = (MW * MH) as usize;
    let mut ter = vec![Ter::Grass; n];
    let mut elev = vec![0u8; n];
    // elevation: high in the north, the sea along the south
    for y in 0..MH {
        for x in 0..MW {
            let north = 1.0 - y as f32 / MH as f32;
            let e = fbm(seed, x, y) * 0.55 + north * 0.55 - 0.05;
            elev[idx(x, y)] = (e.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    // the sea: the bottom rows, with a ragged shore
    for x in 0..MW {
        let shore = MH - 6 + (noise(seed + 9, x, 0, 8) * 4.0) as i32;
        for y in shore..MH {
            ter[idx(x, y)] = if y > shore + 2 { Ter::Deep } else { Ter::Water };
            elev[idx(x, y)] = 0;
        }
        for y in (shore - 3).max(0)..shore {
            ter[idx(x, y)] = Ter::Sand;
        }
    }
    // hills
    for i in 0..n {
        if ter[i] == Ter::Grass && elev[i] > 168 {
            ter[i] = Ter::Hill;
        }
    }
    // the river: from the northern hills, meandering south to the sea
    let mut rx = MW / 2 + rng.range(-20, 10);
    let mut wander = 0i32;
    let mut river = vec![false; n];
    for y in 0..MH {
        wander = (wander + rng.range(-1, 1)).clamp(-2, 2);
        if rng.chance(1, 2) {
            rx = (rx + wander.signum()).clamp(10, MW - 10);
        }
        let wdt = if y < 20 { 2 } else { 3 };
        for dx in 0..wdt {
            let x = rx + dx;
            if inside(x, y) && !matches!(ter[idx(x, y)], Ter::Deep | Ter::Water) {
                ter[idx(x, y)] = Ter::Water;
                river[idx(x, y)] = true;
            }
        }
    }
    // a tributary from the west joining around the middle
    let mut ty = MH / 3 + rng.range(0, 10);
    let mut tx = 2;
    while tx < MW && !river[idx(tx, ty)] {
        ter[idx(tx, ty)] = if tx < 6 { Ter::Water } else { Ter::Shallow };
        river[idx(tx, ty)] = true;
        tx += 1;
        if rng.chance(1, 3) {
            ty = (ty + rng.range(-1, 1)).clamp(10, MH - 20);
        }
    }
    // fords: a few shallow crossings over the river and the tributary, so the whole land can be
    // reached on foot (bridges are quicker)
    let mut fords = 0;
    let mut tries = 0;
    while fords < 5 && tries < 200 {
        tries += 1;
        let (fx, fy) = (rng.range(4, MW - 4), rng.range(6, MH - 12));
        if !river[idx(fx, fy)] {
            continue;
        }
        // a straight run of river tiles across, horizontally or vertically
        for (dx, dy) in [(1, 0), (0, 1)] {
            let mut run = vec![];
            let (mut x, mut y) = (fx, fy);
            while inside(x, y) && river[idx(x, y)] && run.len() < 5 {
                run.push((x, y));
                x += dx;
                y += dy;
            }
            let (mut x, mut y) = (fx - dx, fy - dy);
            while inside(x, y) && river[idx(x, y)] && run.len() < 6 {
                run.push((x, y));
                x -= dx;
                y -= dy;
            }
            if run.len() <= 4 {
                for (a, b) in run {
                    ter[idx(a, b)] = Ter::Sand;
                    river[idx(a, b)] = false;
                }
                fords += 1;
                break;
            }
        }
    }
    // banks: shallows, marsh and mud in the low ground near water
    let near_water = |ter: &Vec<Ter>, x: i32, y: i32, r: i32| -> i32 {
        let mut best = 99;
        for dy in -r..=r {
            for dx in -r..=r {
                let (a, b) = (x + dx, y + dy);
                if inside(a, b) && matches!(ter[idx(a, b)], Ter::Water | Ter::Shallow) {
                    best = best.min(dx.abs().max(dy.abs()));
                }
            }
        }
        best
    };
    let snapshot = ter.clone();
    let mut low = vec![false; n];
    for y in 0..MH {
        for x in 0..MW {
            let i = idx(x, y);
            if !matches!(snapshot[i], Ter::Grass) {
                continue;
            }
            let d = near_water(&snapshot, x, y, 6);
            let e = elev[i];
            if d <= 6 && e < 120 {
                low[i] = true;
            }
            if d == 1 && rng.chance(1, 3) {
                ter[i] = Ter::Mud;
            } else if d <= 4 && e < 105 && noise(seed + 4, x, y, 6) > 0.45 {
                ter[i] = Ter::Marsh;
            } else if noise(seed + 5, x, y, 10) > 0.62 {
                ter[i] = Ter::Meadow;
            }
        }
    }
    // a few ponds in the marsh
    for _ in 0..6 {
        let (px, py) = (rng.range(8, MW - 8), rng.range(MH / 2, MH - 14));
        if ter[idx(px, py)] == Ter::Marsh {
            for dy in -1..=1 {
                for dx in -2..=2 {
                    if inside(px + dx, py + dy) && ter[idx(px + dx, py + dy)] != Ter::Water {
                        ter[idx(px + dx, py + dy)] = Ter::Shallow;
                        low[idx(px + dx, py + dy)] = true;
                    }
                }
            }
        }
    }

    // the start: open grass on the river's west bank, a third of the way down
    let mut start = (MW / 2, MH / 2);
    'find: for r in 0..40 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (rx - 12 + dx, MH / 2 - 6 + dy);
                if x < 10 || y < 10 || x >= MW - 10 || y >= MH - 14 {
                    continue;
                }
                let ok = (-9..=9).all(|a| (-7..=7).all(|b| matches!(ter[idx(x + a, y + b)], Ter::Grass | Ter::Meadow)));
                if ok {
                    start = (x, y);
                    break 'find;
                }
            }
        }
    }
    // keep the start dry ground and clear
    for b in -8..=8 {
        for a in -10..=10 {
            let (x, y) = (start.0 + a, start.1 + b);
            if inside(x, y) && matches!(ter[idx(x, y)], Ter::Marsh | Ter::Mud | Ter::Meadow) {
                ter[idx(x, y)] = Ter::Grass;
            }
        }
    }

    let mut land = Land { ter, elev, low, wilds: Vec::new(), start };
    place_wilds(&mut land, seed, &mut rng);
    land
}

fn free_for_wild(land: &Land, x: i32, y: i32) -> bool {
    if !inside(x, y) {
        return false;
    }
    let (sx, sy) = land.start;
    if (x - sx).abs() <= 9 && (y - sy).abs() <= 7 {
        return false;
    }
    land.wilds.iter().all(|w| w.x != x || w.y != y)
}

fn wild_def(feature: &str) -> Vec<u16> {
    GOODS
        .iter()
        .enumerate()
        .filter(|(_, g)| g.wild == feature)
        .map(|(i, _)| i as u16)
        .collect()
}

fn add(land: &mut Land, x: i32, y: i32, feature: &'static str) {
    for g in wild_def(feature) {
        // only on ground a gatherer can stand on
        if !free_for_wild(land, x, y) || !land.ter[idx(x, y)].walk() {
            return;
        }
        // wild spots start ripe (they're ripe at twice their regrow time: see sim::wild_is_ripe)
        let ripe = GOODS[g as usize].time * 2;
        land.wilds.push(Wild { x, y, g, feature, growth: ripe, pending: 0, worker: 0 });
        // a feature with two goods (palm leaves and stems, pine logs and resin) is split afterwards
        break;
    }
}

/// A clump of `count` features around (cx, cy) on terrain `ok`.
fn clump(land: &mut Land, rng: &mut Rng, cx: i32, cy: i32, count: i32, spread: i32, feature: &'static str, ok: &dyn Fn(Ter) -> bool) {
    let mut placed = 0;
    for _ in 0..count * 6 {
        if placed >= count {
            break;
        }
        let (x, y) = (cx + rng.range(-spread, spread), cy + rng.range(-spread, spread));
        if inside(x, y) && ok(land.ter[idx(x, y)]) && free_for_wild(land, x, y) {
            add(land, x, y, feature);
            placed += 1;
        }
    }
}

/// Find a random tile of terrain `ok` (and not too near the start unless `near`).
fn find(land: &Land, rng: &mut Rng, ok: &dyn Fn(Ter, i32, i32) -> bool) -> Option<(i32, i32)> {
    for _ in 0..4000 {
        let (x, y) = (rng.range(2, MW - 3), rng.range(2, MH - 3));
        if ok(land.ter[idx(x, y)], x, y) && free_for_wild(land, x, y) {
            return Some((x, y));
        }
    }
    None
}

fn place_wilds(land: &mut Land, seed: u64, rng: &mut Rng) {
    let (sx, sy) = land.start;
    let dist = |x: i32, y: i32| (x - sx).abs() + (y - sy).abs();
    let hill = |t: Ter| t == Ter::Hill;
    let dry = |t: Ter| matches!(t, Ter::Grass | Ter::Meadow);
    let wet = |t: Ter| matches!(t, Ter::Marsh | Ter::Mud);
    // stone: each kind in its own outcrops in the hills; granite and limestone also near the start
    let stones: [(&str, i32); 6] = [("rock_granite", 4), ("rock_limestone", 3), ("rock_slate", 2), ("rock_sandstone", 2), ("rock_marble", 2), ("rock_basalt", 2)];
    for (f, n) in stones {
        for _ in 0..n {
            if let Some((x, y)) = find(land, rng, &|t, _, _| t == Ter::Hill) {
                clump(land, rng, x, y, 5, 2, f, &hill);
            }
        }
    }
    // a near outcrop of granite and limestone for the first workshops
    for f in ["rock_granite", "rock_limestone"] {
        if let Some((x, y)) = find(land, rng, &|t, x, y| dry(t) && (12..22).contains(&dist(x, y))) {
            clump(land, rng, x, y, 3, 1, f, &dry);
        }
    }
    // ores and seams
    let ores: [(&str, i32, i32); 10] = [
        ("ore_copper", 3, 4), ("ore_iron", 3, 4), ("ore_silver", 1, 2), ("ore_pyrite", 2, 3),
        ("ore_pyrolusite", 2, 3), ("seam_coal", 3, 4), ("ore_ochre", 2, 3), ("ore_vitriol", 2, 2),
        ("ore_alum", 2, 2), ("ore_tin", 2, 3),
    ];
    for (f, n, c) in ores {
        for _ in 0..n {
            let spot = if f == "ore_tin" {
                // tin sand washes out of the hills into the river's upper reaches
                find(land, rng, &|t, _, y| (t == Ter::Mud || t == Ter::Grass) && y < MH / 2)
            } else {
                find(land, rng, &|t, _, _| t == Ter::Hill)
            };
            if let Some((x, y)) = spot {
                clump(land, rng, x, y, c, 1, f, &|t| t == Ter::Hill || t == Ter::Mud || t == Ter::Grass);
            }
        }
    }
    // clay banks along the river
    for f in ["clay_red", "clay_yellow", "clay_blue", "clay_white", "clay_black", "clay_purple", "clay_red", "clay_yellow"] {
        if let Some((x, y)) = find(land, rng, &|t, _, _| t == Ter::Mud) {
            clump(land, rng, x, y, 3, 2, f, &|t| t == Ter::Mud || t == Ter::Marsh || t == Ter::Grass);
        }
    }
    // a red clay bank not far from the start
    if let Some((x, y)) = find(land, rng, &|t, x, y| (t == Ter::Mud || t == Ter::Grass) && (10..20).contains(&dist(x, y))) {
        clump(land, rng, x, y, 2, 1, "clay_red", &|t| t != Ter::Water && t != Ter::Deep);
    }
    // coast
    for _ in 0..6 {
        if let Some((x, y)) = find(land, rng, &|t, _, _| t == Ter::Sand) {
            clump(land, rng, x, y, 3, 2, "beach_oyster", &|t| t == Ter::Sand);
        }
    }
    for _ in 0..6 {
        if let Some((x, y)) = find(land, rng, &|t, _, _| t == Ter::Sand) {
            clump(land, rng, x, y, 3, 2, "beach_sand", &|t| t == Ter::Sand);
        }
    }
    for _ in 0..5 {
        if let Some((x, y)) = find(land, rng, &|t, _, y| (t == Ter::Sand || t == Ter::Grass) && y > MH - 18) {
            clump(land, rng, x, y, 3, 2, "wild_palm", &|t| t == Ter::Sand || t == Ter::Grass);
        }
    }
    // forests by noise: conifers up high, oak in the middle, willows by the water
    for y in 2..MH - 2 {
        for x in 2..MW - 2 {
            let t = land.ter[idx(x, y)];
            if !dry(t) && t != Ter::Hill {
                continue;
            }
            let f = noise(seed + 20, x, y, 14);
            if f < 0.6 || !rng.chance(1, 3) {
                continue;
            }
            let e = land.elev[idx(x, y)];
            let feat = if t == Ter::Hill || e > 150 {
                if rng.chance(1, 2) { "tree_pine" } else { "tree_hemlock" }
            } else if e > 110 {
                if rng.chance(2, 3) { "tree_oak" } else { "tree_pine" }
            } else {
                "tree_oak"
            };
            if free_for_wild(land, x, y) {
                add(land, x, y, feat);
            }
        }
    }
    // a near wood for the first logs
    if let Some((x, y)) = find(land, rng, &|t, x, y| dry(t) && (10..18).contains(&dist(x, y))) {
        clump(land, rng, x, y, 6, 2, "tree_oak", &dry);
        clump(land, rng, x + 2, y + 1, 4, 2, "tree_pine", &dry);
    }
    // undergrowth, groves and wild plants
    let plants: [(&str, i32, i32, u8); 14] = [
        ("wild_elder", 6, 4, 0), ("wild_rhododendron", 4, 3, 1), ("wild_bamboo", 5, 6, 0), ("wild_moso", 4, 5, 1),
        ("wild_plum", 5, 3, 0), ("wild_gallnut", 4, 3, 1), ("wild_kudzu", 4, 4, 0), ("wild_hempvine", 3, 3, 1),
        ("wild_velvetleaf", 3, 3, 0), ("wild_willow", 5, 3, 2), ("wild_rushes", 7, 5, 2), ("wild_lotus", 5, 4, 3),
        ("wild_palm", 0, 0, 0), ("wild_elder", 0, 0, 0),
    ];
    for (f, n, c, w) in plants {
        for _ in 0..n {
            let spot = match w {
                2 => find(land, rng, &|t, _, _| wet(t)),
                3 => find(land, rng, &|t, _, _| t == Ter::Marsh),
                1 => find(land, rng, &|t, _, _| dry(t) || t == Ter::Hill),
                _ => find(land, rng, &|t, _, _| dry(t)),
            };
            if let Some((x, y)) = spot {
                clump(land, rng, x, y, c, 2, f, &|t| t != Ter::Water && t != Ter::Deep && t != Ter::Shallow);
            }
        }
    }
    // the near undergrowth: elder sticks, plums, rushes and bamboo within reach of the start
    for (f, n) in [("wild_elder", 4), ("wild_plum", 3), ("wild_rushes", 3), ("wild_bamboo", 3)] {
        if let Some((x, y)) = find(land, rng, &|t, x, y| t != Ter::Water && t != Ter::Deep && t != Ter::Shallow && t != Ter::Hill && (10..17).contains(&dist(x, y))) {
            clump(land, rng, x, y, n, 1, f, &|t| t != Ter::Water && t != Ter::Deep && t != Ter::Shallow);
        }
    }
    // anything the dice missed still grows somewhere
    let mut feats: Vec<&'static str> = GOODS.iter().filter(|g| !g.wild.is_empty()).map(|g| g.wild).collect();
    feats.dedup();
    for f in feats {
        if !land.wilds.iter().any(|w| w.feature == f) {
            if let Some((x, y)) = find(land, rng, &|t, _, _| t != Ter::Water && t != Ter::Deep && t != Ter::Shallow) {
                clump(land, rng, x, y, 3, 1, f, &|t| t != Ter::Water && t != Ter::Deep && t != Ter::Shallow);
            }
        }
    }
    // pine resin: from some of the pines
    let pines: Vec<(i32, i32)> = land.wilds.iter().filter(|w| w.feature == "tree_pine").map(|w| (w.x, w.y)).collect();
    let resin = good("pine_resin");
    for (k, (x, y)) in pines.iter().enumerate() {
        if k % 4 == 0 {
            if let Some(w) = land.wilds.iter_mut().find(|w| w.x == *x && w.y == *y) {
                w.g = resin;
            }
        }
    }
    let palms: Vec<usize> = (0..land.wilds.len()).filter(|i| land.wilds[*i].feature == "wild_palm").collect();
    let (stems, leaves) = (good("palm_stems"), good("palm_leaves"));
    for (k, i) in palms.iter().enumerate() {
        land.wilds[*i].g = if k % 2 == 0 { stems } else { leaves };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wild_good_grows_somewhere() {
        for seed in 1..4 {
            let land = generate(seed);
            for (i, g) in GOODS.iter().enumerate() {
                if !g.wild.is_empty() {
                    assert!(land.wilds.iter().any(|w| w.g as usize == i), "seed {seed}: no {}", g.id);
                }
            }
            let (sx, sy) = land.start;
            assert!(land.ter[idx(sx, sy)].walk());
            for wl in &land.wilds {
                assert!(land.ter[idx(wl.x, wl.y)].walk(), "seed {seed}: {} on {:?}", wl.feature, land.ter[idx(wl.x, wl.y)]);
            }
        }
    }
}
