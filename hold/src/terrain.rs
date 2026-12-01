//! The marshes, 140 x 70 squares of 16 px (document 07's roomier map): the first scenario's
//! (document 05), Starfall's (document 06), Gorf's bog (document 09) and the Underbrush (document
//! 10). West is home, but for the Underbrush, whose Hold is in the middle. What each square is, what's damp and
//! what's dry, what can be walked or flown, grid pathfinding, the wild patches, and what the Hold
//! has seen.

use crate::data::SpotKind;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub const MW: i32 = 140;
pub const MH: i32 = 70;
pub const SQ: i32 = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tile {
    Water,
    Deep,
    Moss,
    Fern,
    Mud,
    Path,
    Sand,
    Rock,
    Reeds,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Deco {
    BigTree,
    Tree,
    Stump,
    Stone,
    LeyStone,
    Lily,
    ReedClump,
    Mushroom,
    Log,
}

/// Fixed places in the first scenario (top-left squares of footprints).
pub mod places {
    use crate::data::SpotKind;
    pub const HALL: (i32, i32) = (12, 33);
    /// The Hold's clearing: its middle, and its half-width and half-height.
    pub const CLEARING: ((i32, i32), (i32, i32)) = ((15, 34), (17, 12));
    pub const LONE_NEST: (i32, i32) = (42, 33);
    pub const NEAR_NESTS: [(i32, i32); 2] = [(52, 10), (54, 53)];
    pub const MIDDLE_NESTS: [(i32, i32); 2] = [(71, 19), (78, 46)];
    pub const FAR_NESTS: [(i32, i32); 2] = [(100, 13), (108, 51)];
    pub const ROOST: (i32, i32) = (85, 65);
    pub const HOLLOW: (i32, i32) = (128, 31);
    /// A site on the deep pond under the cliffs, north-east of the Hall, for the Star Pond.
    pub const STAR_POND: (i32, i32) = (26, 25);
    /// The sand ridge's west edge and the column past its widest, and the rows of its one gap.
    pub const RIDGE: (i32, i32) = (91, 97);
    pub const RIDGE_GAP: (i32, i32) = (30, 36);
    /// Where the wild patches go, each as near its mark as the meadow allows.
    pub const WILD: [(SpotKind, (i32, i32)); 9] = [
        (SpotKind::Fern, (38, 42)),
        (SpotKind::Fern, (38, 22)),
        (SpotKind::Fern, (46, 46)),
        (SpotKind::Red, (24, 50)),
        (SpotKind::Red, (50, 26)),
        (SpotKind::White, (42, 14)),
        (SpotKind::White, (58, 40)),
        (SpotKind::Hybrid, (40, 27)),
        (SpotKind::Puff, (50, 40)),
    ];
}

/// Fixed places in the second scenario, Starfall at the Star Pond (document 06).
pub mod starfall {
    use crate::data::SpotKind;
    pub const HALL: (i32, i32) = (12, 33);
    /// The Hold's clearing: its middle, and its half-width and half-height.
    pub const CLEARING: ((i32, i32), (i32, i32)) = ((15, 34), (17, 12));
    pub const STAR_POND: (i32, i32) = (21, 26);
    pub const CHORUS_LOG: (i32, i32) = (26, 30);
    pub const BURROW: (i32, i32) = (16, 30);
    pub const TWIG_LOFT: (i32, i32) = (6, 30);
    pub const TOAD_HALL: (i32, i32) = (6, 38);
    pub const SOUTH_NEST: (i32, i32) = (42, 53);
    pub const NORTH_NEST: (i32, i32) = (60, 10);
    pub const ISLAND_NESTS: [(i32, i32); 2] = [(67, 27), (76, 39)];
    pub const ROOST: (i32, i32) = (117, 11);
    pub const OLD_STONE: (i32, i32) = (130, 57);
    /// The middle of the Mere.
    pub const MERE: (i32, i32) = (72, 35);
    /// The guided start's two stars: one in the reedbeds, one in the Mere's deep water.
    pub const LESSON_STARS: [(i32, i32); 2] = [(46, 19), (60, 35)];
    /// Where the wild patches go, each as near its mark as the meadow allows.
    pub const WILD: [(SpotKind, (i32, i32)); 9] = [
        (SpotKind::Fern, (33, 44)),
        (SpotKind::Fern, (36, 24)),
        (SpotKind::Fern, (30, 54)),
        (SpotKind::Red, (44, 40)),
        (SpotKind::Red, (22, 52)),
        (SpotKind::White, (40, 14)),
        (SpotKind::White, (48, 45)),
        (SpotKind::Hybrid, (44, 26)),
        (SpotKind::Puff, (38, 50)),
    ];
}

/// Fixed places in the third scenario, Gorf's bog (document 09).
pub mod bog {
    use crate::data::SpotKind;
    pub const HALL: (i32, i32) = (12, 33);
    /// The Hold's island: its middle, and its half-width and half-height.
    pub const CLEARING: ((i32, i32), (i32, i32)) = ((15, 34), (15, 12));
    /// A site on the island's deep pond, north-east of the Hall, for the Star Pond.
    pub const STAR_POND: (i32, i32) = (23, 26);
    pub const CHORUS_LOG: (i32, i32) = (19, 35);
    pub const BURROW: (i32, i32) = (18, 30);
    pub const TWIG_LOFT: (i32, i32) = (7, 30);
    pub const TOAD_HALL: (i32, i32) = (6, 36);
    /// The rock outcrops on the island, where its caves go: each one's west and east columns and
    /// the row of its straight foot.
    pub const OUTCROPS: [(i32, i32, i32); 2] = [(2, 19, 25), (7, 23, 43)];
    /// Gorf's Sunken Citadel (5 x 4), on its island in the deep water in the middle of the bog.
    pub const CITADEL: (i32, i32) = (62, 33);
    pub const CITADEL_FP: (i32, i32) = (5, 4);
    /// The three causeways to the citadel's island, from the west, the north and the south: where
    /// each starts on the open bog.
    pub const CAUSEWAYS: [(i32, i32); 3] = [(47, 34), (64, 20), (63, 50)];
    pub const NESTS: [(i32, i32); 2] = [(47, 9), (45, 58)];
    pub const STONES: [(i32, i32); 2] = [(37, 19), (39, 49)];
    pub const ROOST: (i32, i32) = (120, 49);
    /// Where the wild patches go, each on a reed island as near its mark as the bog allows.
    pub const WILD: [(SpotKind, (i32, i32)); 6] = [
        (SpotKind::Fern, (35, 41)),
        (SpotKind::Fern, (35, 28)),
        (SpotKind::Red, (43, 41)),
        (SpotKind::White, (27, 55)),
        (SpotKind::Hybrid, (47, 25)),
        (SpotKind::Puff, (26, 12)),
    ];
}

/// Fixed places in the fourth scenario, the Underbrush (document 10).
pub mod underbrush {
    use crate::data::SpotKind;
    pub const HALL: (i32, i32) = (66, 33);
    /// The Hold's clearing in the thicket: its middle, and its half-width and half-height.
    pub const CLEARING: ((i32, i32), (i32, i32)) = ((67, 34), (15, 11));
    /// A site on the clearing's deep pond, north-east of the Hall, for the Star Pond.
    pub const STAR_POND: (i32, i32) = (76, 27);
    pub const CHORUS_LOG: (i32, i32) = (73, 36);
    pub const BURROW: (i32, i32) = (70, 26);
    pub const TWIG_LOFT: (i32, i32) = (61, 29);
    pub const TOAD_HALL: (i32, i32) = (59, 33);
    /// The rock outcrops at the clearing's edge, where its caves go: each one's west and east
    /// columns and the row of its straight foot.
    pub const OUTCROPS: [(i32, i32, i32); 2] = [(54, 66, 25), (62, 76, 44)];
    /// The shrikes' Thorn Rookery (3 x 3), in the thickest brush to the north.
    pub const ROOKERY: (i32, i32) = (73, 5);
    /// The snapping turtles' Wallow (4 x 3), on the mud at the west shore of their mere to the
    /// east.
    pub const WALLOW: (i32, i32) = (95, 42);
    /// The middle of the turtles' mere, and where the channel out of it toward the Hold ends.
    pub const MERE: (i32, i32) = (106, 43);
    pub const CHANNEL_HEAD: (i32, i32) = (85, 48);
    /// Where the south cross-path wades the turtles' channel: the shallows' middle.
    pub const FORD: (i32, i32) = (91, 50);
    /// The wisps' ring (3 x 3), in a damp hollow to the south-west.
    pub const WISP_RING: (i32, i32) = (39, 47);
    /// A square on the Rookery's path where it leaves the clearing, in sight of the Burrow: the
    /// guided start's two shrikes perch here.
    pub const PERCH: (i32, i32) = (69, 22);
    /// Where the wild patches go, each in a small glade as near its mark as the brush allows.
    pub const WILD: [(SpotKind, (i32, i32)); 5] = [
        (SpotKind::Fern, (48, 19)),
        (SpotKind::Fern, (78, 57)),
        (SpotKind::Red, (84, 21)),
        (SpotKind::White, (47, 32)),
        (SpotKind::Puff, (65, 58)),
    ];
}

/// How many spots a wild patch of a kind has (document 07).
pub fn wild_size(k: SpotKind) -> usize {
    match k {
        SpotKind::Fern => 5,
        SpotKind::Red => 3,
        _ => 2,
    }
}

pub struct Map {
    pub t: Vec<Tile>,
    pub deco: Vec<Option<Deco>>,
    /// Cursed ground: ticks of curse left (u32::MAX is permanent).
    pub curse: Vec<u32>,
    /// A dug puddle (or a goliath's pool, which is 2).
    pub puddle: Vec<u8>,
    /// A leech pool infests this water (its building id + 1, or 0).
    pub leech: Vec<u32>,
    /// A building stands here (its id + 1, or 0).
    pub occ: Vec<u32>,
    pub explored: Vec<bool>,
    pub visible: Vec<bool>,
    /// The wild patches (document 07): the kind, and the squares of its spots.
    pub wild: Vec<(SpotKind, Vec<(i32, i32)>)>,
    /// Deep water stops walkers (the bog, document 09): only swimmers and flyers cross it.
    pub deep_walls: bool,
}

/// How a creature crosses the map.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mover {
    Walks,
    /// Crosses deep water, and is quicker in it (axolotls, the Olm, turtles).
    Swims,
    Flies,
}

/// A fixed place: the top-left square of its footprint, and the footprint's size.
type Footprint = ((i32, i32), (i32, i32));

pub fn idx(x: i32, y: i32) -> usize {
    (y * MW + x) as usize
}

pub fn on_map(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MW && y < MH
}

pub fn dist(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// A deterministic hash in 0..1000 for a square.
fn h(x: i32, y: i32, salt: i32) -> i32 {
    let mut v = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (salt as u32).wrapping_mul(2246822519);
    v = (v ^ (v >> 13)).wrapping_mul(1274126177);
    ((v ^ (v >> 16)) % 1000) as i32
}

/// Smooth-ish value noise in 0..1000 at a cell size of `cell` squares.
fn noise(x: i32, y: i32, cell: i32, salt: i32) -> i32 {
    let (cx, cy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = (x.rem_euclid(cell), y.rem_euclid(cell));
    let a = h(cx, cy, salt);
    let b = h(cx + 1, cy, salt);
    let c = h(cx, cy + 1, salt);
    let d = h(cx + 1, cy + 1, salt);
    let top = a * (cell - fx) + b * fx;
    let bot = c * (cell - fx) + d * fx;
    (top * (cell - fy) + bot * fy) / (cell * cell)
}

/// Whether a square is inside a ragged oval round `c` with half-sizes `r`.
fn oval(x: i32, y: i32, c: (i32, i32), r: (i32, i32), ragged: i32, salt: i32) -> bool {
    let dx = (x - c.0) * 1000 / r.0.max(1);
    let dy = (y - c.1) * 1000 / r.1.max(1);
    dx * dx / 1000 + dy * dy / 1000 <= 1000 + (h(x, y, salt) - 500) * ragged / 500
}

/// Integer piecewise-linear interpolation through points sorted by x, flat past the ends.
fn profile(pts: &[(i32, i32)], x: i32) -> i32 {
    if x <= pts[0].0 {
        return pts[0].1;
    }
    for w in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0).max(1);
        }
    }
    pts[pts.len() - 1].1
}

impl Default for Map {
    fn default() -> Self {
        Self::new()
    }
}

impl Map {
    fn blank() -> Map {
        let n = (MW * MH) as usize;
        Map {
            t: vec![Tile::Moss; n],
            deco: vec![None; n],
            curse: vec![0; n],
            puddle: vec![0; n],
            leech: vec![0; n],
            occ: vec![0; n],
            explored: vec![false; n],
            visible: vec![false; n],
            wild: Vec::new(),
            deep_walls: false,
        }
    }

    /// The first scenario's marsh.
    pub fn new() -> Map {
        let mut m = Map::blank();
        m.generate();
        m
    }

    /// The second scenario's: the Star Pond, the Mere and the heath (document 06).
    pub fn starfall() -> Map {
        let mut m = Map::blank();
        m.generate_starfall();
        m
    }

    /// The third scenario's: Gorf's bog and his Sunken Citadel (document 09).
    pub fn bog() -> Map {
        let mut m = Map::blank();
        m.generate_bog();
        m.deep_walls = true;
        m
    }

    /// The fourth scenario's: the Underbrush and its three packs' lairs (document 10).
    pub fn underbrush() -> Map {
        let mut m = Map::blank();
        m.generate_underbrush();
        m.deep_walls = true;
        m
    }

    pub fn at(&self, x: i32, y: i32) -> Tile {
        if on_map(x, y) {
            self.t[idx(x, y)]
        } else {
            Tile::Rock
        }
    }

    fn set(&mut self, x: i32, y: i32, t: Tile) {
        if on_map(x, y) {
            self.t[idx(x, y)] = t;
        }
    }

    /// Paint a ragged oval of a tile, leaving the cliffs' rock alone.
    fn blob(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, t: Tile, ragged: i32, salt: i32) {
        for y in cy - ry - 2..=cy + ry + 2 {
            for x in cx - rx - 2..=cx + rx + 2 {
                if self.at(x, y) != Tile::Rock && oval(x, y, (cx, cy), (rx, ry), ragged, salt) {
                    self.set(x, y, t);
                }
            }
        }
    }

    /// The cliffs along the north-west: rock from the top edge down to a ragged foot that follows
    /// `foot` (a row for each column; below zero, no cliff). Over the Hold, west of `hold_x`, the
    /// foot steps in long straight runs, so caves fit along it.
    fn cliffs(&mut self, foot: &[(i32, i32)], hold_x: i32, salt: i32) {
        for x in 0..MW {
            let f = profile(foot, x);
            if f < 0 {
                continue;
            }
            let f = if x < hold_x {
                f + (noise(x, 0, 7, salt) > 620) as i32 - (noise(x, 0, 9, salt + 1) < 360) as i32
            } else {
                f + (noise(x, 0, 3, salt) > 560) as i32 - (noise(x, 0, 5, salt + 1) < 380) as i32 + (noise(x, 0, 4, salt + 2) - 500) * 5 / 1000
            };
            for y in 0..=f {
                self.set(x, y, Tile::Rock);
            }
        }
    }

    /// Scattered pools over an area: in some cells of a grid of `cell`-sized cells (`chance` in
    /// 1000), a pool `size.0` to `size.1` squares in half-width, kept off the places in `avoid`.
    /// A bog pool is open water with a broken fringe of reeds and a mud bank; a reedy one is a bed
    /// of reeds round a little open water. Meadow lies between them.
    #[allow(clippy::too_many_arguments)]
    fn pools(&mut self, x: (i32, i32), y: (i32, i32), cell: (i32, i32), chance: i32, size: (i32, i32), reedy: bool, avoid: &[(i32, i32)], salt: i32) {
        let mut ps = Vec::new();
        for gy in 0..(y.1 - y.0) / cell.1 {
            for gx in 0..(x.1 - x.0) / cell.0 {
                if h(gx, gy, salt) >= chance {
                    continue;
                }
                let cx = x.0 + gx * cell.0 + 2 + h(gx, gy, salt + 1) * (cell.0 - 4) / 1000;
                let cy = y.0 + gy * cell.1 + 2 + h(gx, gy, salt + 2) * (cell.1 - 4) / 1000;
                let rx = size.0 + h(gx, gy, salt + 3) * (size.1 - size.0 + 1) / 1000;
                let ry = (rx * 2 / 3).max(1) + h(gx, gy, salt + 4) % 2;
                if avoid.iter().any(|a| dist((cx, cy), *a) <= rx + 4) {
                    continue;
                }
                ps.push((cx, cy, rx, ry, salt + gx * 37 + gy * 11));
            }
        }
        for &(cx, cy, rx, ry, s) in &ps {
            self.blob(cx, cy, rx + 1, ry + 1, Tile::Mud, 350, s);
        }
        for &(cx, cy, rx, ry, s) in &ps {
            if reedy {
                self.blob(cx, cy, rx, ry, Tile::Reeds, 250, s + 1);
            } else {
                self.blob(cx, cy, rx + 1, ry, Tile::Reeds, 600, s + 1);
            }
        }
        for &(cx, cy, rx, ry, s) in &ps {
            if !reedy {
                self.blob(cx, cy, rx, ry, Tile::Water, 150, s + 2);
            } else if rx >= 3 {
                self.blob(cx, cy, rx - 2, ry - 1, Tile::Water, 200, s + 2);
            }
        }
    }

    /// The Hold's clearing (document 07): open meadow round the Hall with room for about twenty
    /// buildings before the Hold has to spread. Moss and fern, no water, reeds or mud.
    fn clearing(&mut self, c: (i32, i32), r: (i32, i32), salt: i32) {
        for y in c.1 - r.1 - 2..=c.1 + r.1 + 2 {
            for x in c.0 - r.0 - 2..=c.0 + r.0 + 2 {
                if on_map(x, y) && self.at(x, y) != Tile::Rock && oval(x, y, c, r, 120, salt) {
                    self.set(x, y, if noise(x, y, 4, salt) > 640 { Tile::Fern } else { Tile::Moss });
                }
            }
        }
    }

    /// A stream two squares wide along a polyline, with mud banks.
    fn stream(&mut self, pts: &[(i32, i32)]) {
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for s in 0..=steps {
                let x = x0 + (x1 - x0) * s / steps;
                let y = y0 + (y1 - y0) * s / steps;
                for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                    if matches!(self.at(x + dx, y + dy), Tile::Moss | Tile::Fern | Tile::Path) {
                        self.set(x + dx, y + dy, Tile::Mud);
                    }
                }
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
                    if self.at(x + dx, y + dy) != Tile::Rock {
                        self.set(x + dx, y + dy, Tile::Water);
                    }
                }
            }
        }
    }

    fn path(&mut self, pts: &[(i32, i32)]) {
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for s in 0..=steps {
                let x = x0 + (x1 - x0) * s / steps;
                let y = y0 + (y1 - y0) * s / steps;
                if matches!(self.at(x, y), Tile::Moss | Tile::Fern | Tile::Mud) {
                    self.set(x, y, Tile::Path);
                }
            }
        }
    }

    /// The old growth: big trees, trees and mushrooms from row `y0` down, west of `x1` and outside
    /// the clearing `open` (its middle, half-sizes and salt), thinning toward its edge, with the
    /// ley stones among them.
    fn old_growth(&mut self, x1: i32, y0: i32, open: ((i32, i32), (i32, i32), i32), salt: i32, ley: [(i32, i32); 3]) {
        for y in y0..MH {
            for x in 0..x1 {
                if matches!(self.at(x, y), Tile::Water | Tile::Mud) || oval(x, y, open.0, open.1, 120, open.2) {
                    continue;
                }
                // The wood thins toward its edge.
                let edge = (x1 - x).min(y - y0).min(6);
                let r = h(x, y, salt);
                if r < 70 && x % 3 == 0 && y % 3 == 1 && edge >= 2 {
                    self.deco[idx(x, y)] = Some(Deco::BigTree);
                } else if r < 50 + edge * 12 {
                    self.deco[idx(x, y)] = Some(Deco::Tree);
                } else if r < 140 {
                    self.deco[idx(x, y)] = Some(Deco::Mushroom);
                }
            }
        }
        for p in ley {
            self.deco[idx(p.0, p.1)] = Some(Deco::LeyStone);
        }
    }

    /// Keep decorations off fixed footprints and the square round each.
    fn clear_round(&mut self, places: &[Footprint]) {
        for &((x0, y0), (w, hh)) in places {
            for y in y0 - 1..y0 + hh + 1 {
                for x in x0 - 1..x0 + w + 1 {
                    if on_map(x, y) {
                        self.deco[idx(x, y)] = None;
                    }
                }
            }
        }
    }

    fn generate(&mut self) {
        use places::*;
        let hall = (HALL.0 + 2, HALL.1 + 1);
        // Moss, with fern in the damp west and in patches elsewhere, and open dry ground scattered
        // on Gorf's side.
        for y in 0..MH {
            for x in 0..MW {
                let n = noise(x, y, 6, 1);
                let t = if n > 640 || x < 48 && n > 560 {
                    Tile::Fern
                } else if x > 98 && n < 300 {
                    Tile::Path
                } else {
                    Tile::Moss
                };
                self.set(x, y, t);
            }
        }
        // The bog, the middle third: pools of open water with meadow between them.
        let lairs: Vec<(i32, i32)> = NEAR_NESTS.iter().chain(MIDDLE_NESTS.iter()).chain(FAR_NESTS.iter()).chain([LONE_NEST, ROOST, HOLLOW].iter()).map(|p| (p.0 + 1, p.1 + 1)).collect();
        self.pools((46, 90), (0, MH), (11, 10), 780, (2, 5), false, &lairs, 3);
        // Gorf's side: a few small pools among moss and dry ground.
        self.pools((98, MW), (0, MH), (10, 10), 420, (1, 3), false, &lairs, 4);
        // The cliffs along the north-west, high over the Hold, where its caves go.
        self.cliffs(&[(0, 19), (8, 20), (26, 20), (31, 16), (36, 11), (44, 7), (56, 5), (62, 3), (66, -1)], 28, 2);
        self.clearing(CLEARING.0, CLEARING.1, 5);
        // Streams: off the cliffs into the deep pond, out past the Hold, south into the old growth
        // and east to the bog; and down the west edge.
        self.stream(&[(32, 12), (30, 19), (28, 24)]);
        self.stream(&[(30, 28), (35, 33), (34, 41), (30, 48), (32, 56), (41, 61), (52, 60)]);
        self.stream(&[(1, 21), (1, 32), (2, 42), (6, 50)]);
        // The Hall's pool, in front of it.
        self.blob(HALL.0 + 2, HALL.1 + 4, 3, 1, Tile::Water, 120, 5);
        // The deep pond under the cliffs, where the Star Pond goes.
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 4, 3, Tile::Water, 150, 6);
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 3, 2, Tile::Deep, 0, 7);
        // Ponds round the nests, so herons stand in water.
        for p in NEAR_NESTS.iter().chain(MIDDLE_NESTS.iter()).chain(FAR_NESTS.iter()).chain([LONE_NEST].iter()) {
            self.blob(p.0 + 1, p.1 + 1, 3, 2, Tile::Water, 200, p.0 + p.1);
            for (dx, dy) in [(-3, 0), (3, 0), (0, -3), (0, 3)] {
                if self.at(p.0 + 1 + dx, p.1 + 1 + dy) == Tile::Moss {
                    self.set(p.0 + 1 + dx, p.1 + 1 + dy, Tile::Reeds);
                }
            }
        }
        // The sand ridge, north to south, with one gap of reeds.
        for y in 0..MH {
            let w = 3 + (noise(0, y, 4, 8) * 4 / 1000);
            for x in RIDGE.0..(RIDGE.0 + w).min(RIDGE.1) {
                if y >= RIDGE_GAP.0 && y <= RIDGE_GAP.1 {
                    self.set(x, y, Tile::Reeds);
                } else {
                    self.set(x, y, Tile::Sand);
                }
            }
        }
        // Paths: dry ground from the Hall east to the lone nest, north to the deep pond and south.
        self.path(&[(16, 34), (26, 34), (34, 33), (40, 34)]);
        self.path(&[(14, 32), (18, 29), (23, 27)]);
        self.path(&[(11, 36), (9, 42), (11, 50)]);
        // Gorf's Hollow and its curse.
        for y in HOLLOW.1 - 6..HOLLOW.1 + 9 {
            for x in HOLLOW.0 - 6..MW {
                if on_map(x, y) && dist((x, y), (HOLLOW.0 + 2, HOLLOW.1 + 1)) <= 6 {
                    self.curse[idx(x, y)] = u32::MAX;
                    if self.t[idx(x, y)] == Tile::Water || self.t[idx(x, y)] == Tile::Reeds {
                        self.t[idx(x, y)] = Tile::Mud;
                    }
                }
            }
        }
        // The old growth to the south.
        self.old_growth(44, 47, (CLEARING.0, CLEARING.1, 5), 9, [(25, 58), (32, 61), (28, 65)]);
        // Scattered trees and things elsewhere, kept off the water and the Hold's clearing.
        for y in 0..MH {
            for x in 0..MW {
                let i = idx(x, y);
                if self.deco[i].is_some() || self.t[i] == Tile::Rock {
                    continue;
                }
                let r = h(x, y, 10);
                let open = oval(x, y, CLEARING.0, CLEARING.1, 120, 5);
                let d = match self.t[i] {
                    Tile::Water if r < 60 => Some(Deco::Lily),
                    Tile::Reeds if r < 250 => Some(Deco::ReedClump),
                    Tile::Moss | Tile::Fern if !open && r < 25 => Some(Deco::Tree),
                    Tile::Moss | Tile::Fern if !open && r < 40 => Some(Deco::Stone),
                    Tile::Moss | Tile::Fern if r < 55 => Some(Deco::Mushroom),
                    Tile::Moss | Tile::Mud if !open && r < 62 => Some(Deco::Log),
                    Tile::Moss if !open && r < 70 => Some(Deco::Stump),
                    _ => None,
                };
                self.deco[i] = d;
            }
        }
        // Keep the fixed places clear.
        let mut fixed = vec![(HALL, (4, 3)), (STAR_POND, (3, 3))];
        let mut lairs = vec![(ROOST, (2, 2)), (HOLLOW, (4, 3)), (LONE_NEST, (2, 2))];
        for p in NEAR_NESTS.iter().chain(MIDDLE_NESTS.iter()).chain(FAR_NESTS.iter()) {
            lairs.push((*p, (2, 2)));
        }
        fixed.extend(lairs.iter().copied());
        self.clear_round(&fixed);
        self.place_wild(hall, &fixed, &lairs, &WILD);
    }

    /// Document 06's map. West is home, the middle is the Mere, the east third is the heath.
    fn generate_starfall(&mut self) {
        use starfall::*;
        let hall = (HALL.0 + 2, HALL.1 + 1);
        // Fern ground in the damp west and in patches, moss to the middle, the heath's sand and
        // paths in the east.
        for y in 0..MH {
            for x in 0..MW {
                let n = noise(x, y, 6, 21);
                let t = if x >= 98 {
                    if n < 380 {
                        Tile::Path
                    } else if n < 760 {
                        Tile::Sand
                    } else {
                        Tile::Moss
                    }
                } else if x >= 90 && n < 420 {
                    Tile::Sand
                } else if n > 640 || x < 44 && n > 560 {
                    Tile::Fern
                } else {
                    Tile::Moss
                };
                self.set(x, y, t);
            }
        }
        // The cliffs along the north-west, as in the first scenario.
        self.cliffs(&[(0, 19), (8, 20), (26, 20), (31, 16), (36, 11), (44, 7), (52, 4), (58, -1)], 28, 22);
        self.clearing(CLEARING.0, CLEARING.1, 20);
        // The reedbeds north of the Mere: beds of reeds round a little open water, with meadow
        // between, and a big bed round the north nest.
        self.pools((42, 94), (4, 22), (9, 6), 800, (2, 5), true, &[], 23);
        self.blob(NORTH_NEST.0 + 1, NORTH_NEST.1 + 1, 7, 4, Tile::Mud, 300, 34);
        self.blob(NORTH_NEST.0 + 1, NORTH_NEST.1 + 1, 6, 4, Tile::Reeds, 250, 35);
        // The Mere: a mud bank and a reed fringe, shallows, then deep water.
        self.blob(MERE.0, MERE.1, 22, 13, Tile::Mud, 90, 24);
        self.blob(MERE.0, MERE.1, 21, 12, Tile::Reeds, 110, 25);
        self.blob(MERE.0, MERE.1, 20, 11, Tile::Water, 80, 26);
        self.blob(MERE.0, MERE.1, 16, 8, Tile::Deep, 60, 27);
        // Two reed islands in it, ringed by shallows, where the island nests stand.
        for p in ISLAND_NESTS {
            self.blob(p.0 + 1, p.1 + 1, 5, 3, Tile::Water, 60, p.0 * 7 + p.1);
            self.blob(p.0 + 1, p.1 + 1, 2, 2, Tile::Reeds, 0, p.0 + p.1);
        }
        // Streams: off the cliffs down the west edge, and from the clearing south to the old
        // growth.
        self.stream(&[(2, 21), (2, 32), (3, 42), (8, 50)]);
        self.stream(&[(18, 44), (22, 50), (30, 55), (40, 59)]);
        // The Hall's pool.
        self.blob(HALL.0 + 2, HALL.1 + 4, 3, 1, Tile::Water, 120, 28);
        // The Star Pond: deep water ringed with water, north-east of the Hall.
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 4, 3, Tile::Water, 100, 29);
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 2, 1, Tile::Deep, 0, 30);
        // Ponds round the south and north nests, so herons stand in water.
        for p in [SOUTH_NEST, NORTH_NEST] {
            self.blob(p.0 + 1, p.1 + 1, 3, 2, Tile::Water, 200, p.0 + p.1);
        }
        // A few small pools on the heath.
        for (i, p) in [(106, 23), (123, 37), (111, 51), (133, 20), (99, 62), (124, 64)].into_iter().enumerate() {
            self.blob(p.0, p.1, 1 + (i as i32 % 2), 1, Tile::Water, 150, 31 + i as i32);
        }
        // Paths: dry ground from the Hall east toward the Mere, north-east to the reedbeds, and
        // south.
        self.path(&[(16, 34), (30, 34), (42, 34), (48, 34)]);
        self.path(&[(16, 32), (23, 29), (32, 23), (42, 19)]);
        self.path(&[(12, 36), (10, 42), (14, 50)]);
        // The old growth to the south.
        self.old_growth(40, 48, (CLEARING.0, CLEARING.1, 20), 32, [(22, 60), (30, 63), (16, 62)]);
        // Scattered things elsewhere, kept off the Hold's clearing. The heath is bare.
        for y in 0..MH {
            for x in 0..MW {
                let i = idx(x, y);
                if self.deco[i].is_some() || self.t[i] == Tile::Rock {
                    continue;
                }
                let r = h(x, y, 33);
                let open = oval(x, y, CLEARING.0, CLEARING.1, 120, 20);
                let heath = x >= 96;
                let d = match self.t[i] {
                    Tile::Water if r < 60 => Some(Deco::Lily),
                    Tile::Reeds if r < 250 => Some(Deco::ReedClump),
                    Tile::Moss | Tile::Fern if !open && !heath && r < 25 => Some(Deco::Tree),
                    Tile::Moss | Tile::Fern | Tile::Sand if !open && r < 40 => Some(Deco::Stone),
                    Tile::Moss | Tile::Fern if !heath && r < 55 => Some(Deco::Mushroom),
                    Tile::Moss | Tile::Mud if !open && !heath && r < 62 => Some(Deco::Log),
                    Tile::Moss | Tile::Sand if !open && r < 70 => Some(Deco::Stump),
                    _ => None,
                };
                self.deco[i] = d;
            }
        }
        // Keep the fixed places clear, and the start buildings on dry land.
        let mut lairs = vec![(ROOST, (2, 2)), (OLD_STONE, (1, 2)), (SOUTH_NEST, (2, 2)), (NORTH_NEST, (2, 2))];
        for p in ISLAND_NESTS {
            lairs.push((p, (2, 2)));
        }
        let mut fixed = vec![(HALL, (4, 3)), (STAR_POND, (3, 3))];
        for (p, fp) in [(CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            fixed.push((p, fp));
            for y in p.1..p.1 + fp.1 {
                for x in p.0..p.0 + fp.0 {
                    self.set(x, y, Tile::Moss);
                }
            }
        }
        fixed.extend(lairs.iter().copied());
        self.clear_round(&fixed);
        self.place_wild(hall, &fixed, &lairs, &WILD);
    }

    /// A rock outcrop from column `x0` to `x1`: rock from a ragged top, at most `high` squares up,
    /// down to a straight foot on row `foot`, lower toward its ends, with two rows of ground under
    /// the foot so caves fit along it.
    fn outcrop(&mut self, x0: i32, x1: i32, foot: i32, high: i32, salt: i32) {
        for x in x0..=x1 {
            let end = (x - x0).min(x1 - x);
            let tall = (2 + noise(x, foot, 3, salt) * (high - 1) / 1000).min(1 + end);
            for y in foot - tall + 1..=foot {
                self.set(x, y, Tile::Rock);
            }
            // A loose boulder on top now and then.
            if end >= 2 && h(x, foot, salt) < 250 {
                self.set(x, foot - tall, Tile::Rock);
            }
            for y in foot + 1..=foot + 2 {
                if !matches!(self.at(x, y), Tile::Moss | Tile::Fern) {
                    self.set(x, y, Tile::Moss);
                }
            }
        }
    }

    /// A channel of deep water two squares wide along a polyline, with shallow banks: only
    /// swimmers and flyers cross it.
    fn deep_channel(&mut self, pts: &[(i32, i32)]) {
        for deep in [false, true] {
            for w in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
                for s in 0..=steps {
                    let x = x0 + (x1 - x0) * s / steps;
                    let y = y0 + (y1 - y0) * s / steps;
                    for dy in -1..=2 {
                        for dx in -1..=2 {
                            let core = (0..=1).contains(&dx) && (0..=1).contains(&dy);
                            if deep && core {
                                self.set(x + dx, y + dy, Tile::Deep);
                            } else if !deep && !matches!(self.at(x + dx, y + dy), Tile::Rock | Tile::Deep) {
                                self.set(x + dx, y + dy, Tile::Water);
                            }
                        }
                    }
                }
            }
        }
    }

    /// A causeway two squares wide along a straight run: old paving, worn to sand in places, laid
    /// over shallows and deep water alike. The second square is below a run east or west, and
    /// beside one north or south.
    fn causeway(&mut self, from: (i32, i32), to: (i32, i32), salt: i32) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
        let side = if (to.0 - from.0).abs() >= (to.1 - from.1).abs() { (0, 1) } else { (1, 0) };
        for s in 0..=steps {
            let x = from.0 + (to.0 - from.0) * s / steps;
            let y = from.1 + (to.1 - from.1) * s / steps;
            for (dx, dy) in [(0, 0), side] {
                if self.at(x + dx, y + dy) != Tile::Rock {
                    self.set(x + dx, y + dy, if h(x + dx, y + dy, salt) < 220 { Tile::Sand } else { Tile::Path });
                }
            }
        }
    }

    /// A reed island: a mud bank, a bed of reeds, and a core of `core` ground.
    fn reed_island(&mut self, c: (i32, i32), r: (i32, i32), core: Tile, salt: i32) {
        self.blob(c.0, c.1, r.0 + 2, r.1 + 2, Tile::Mud, 300, salt);
        self.blob(c.0, c.1, r.0 + 1, r.1 + 1, Tile::Reeds, 250, salt + 1);
        self.blob(c.0, c.1, r.0, r.1, core, 150, salt + 2);
    }

    /// A mere: deep water ringed with shallows and a broken fringe of reeds.
    fn mere(&mut self, c: (i32, i32), r: (i32, i32), salt: i32) {
        self.blob(c.0, c.1, r.0 + 3, r.1 + 2, Tile::Reeds, 400, salt);
        self.blob(c.0, c.1, r.0 + 2, r.1 + 1, Tile::Water, 150, salt + 1);
        self.blob(c.0, c.1, r.0, r.1, Tile::Deep, 100, salt + 2);
    }

    /// Document 09's map: Gorf's own bog. The Hold's low island is at the west edge; the Sunken
    /// Citadel stands in deep water in the middle, reached by three causeways; reed islands joined
    /// by shallows lie everywhere between.
    fn generate_bog(&mut self) {
        use bog::*;
        let hall = (HALL.0 + 2, HALL.1 + 1);
        // The bog: shallow channels and reed beds, mud, and moss islands, damp everywhere. Toward
        // Gorf's side it's muddier.
        for y in 0..MH {
            for x in 0..MW {
                let n = (noise(x, y, 9, 41) * 2 + noise(x, y, 4, 42)) / 3;
                let t = if n < 415 {
                    Tile::Water
                } else if n < 495 {
                    Tile::Reeds
                } else if n < 540 || x > 96 && n < 580 {
                    Tile::Mud
                } else if noise(x, y, 3, 43) > 600 {
                    Tile::Fern
                } else {
                    Tile::Moss
                };
                self.set(x, y, t);
            }
        }
        // Winding channels of open water through it all.
        for y in 0..MH {
            for x in 0..MW {
                if (noise(x, y, 12, 44) - 500).abs() < 28 {
                    self.set(x, y, Tile::Water);
                }
            }
        }
        // Meres: deep water in a few places, away from the lairs and the wild patches.
        for (i, (c, r)) in [((35, 5), (4, 2)), ((30, 64), (5, 2)), ((87, 12), (4, 3)), ((91, 58), (4, 3)), ((104, 36), (5, 4)), ((128, 22), (4, 3)), ((132, 61), (3, 2))].into_iter().enumerate() {
            self.mere(c, r, 45 + i as i32 * 3);
        }
        // The Sunken Citadel's moat: reeds, shallows, then deep water all round its island.
        let cit = (CITADEL.0 + 2, CITADEL.1 + 2);
        self.blob(cit.0, cit.1, 17, 14, Tile::Reeds, 200, 70);
        self.blob(cit.0, cit.1, 15, 12, Tile::Water, 120, 71);
        self.blob(cit.0, cit.1, 13, 10, Tile::Deep, 60, 72);
        // Deep channels out from the moat to the meres on the far side: only swimmers cross them.
        self.deep_channel(&[(76, 35), (86, 33), (100, 36)]);
        self.deep_channel(&[(74, 28), (81, 20), (85, 14)]);
        self.deep_channel(&[(74, 42), (82, 50), (89, 56)]);
        // The citadel's island: solid mud two squares round its footprint, old stonework at its
        // corners, and fallen stones in the deep water.
        for y in CITADEL.1 - 2..CITADEL.1 + CITADEL_FP.1 + 2 {
            for x in CITADEL.0 - 2..CITADEL.0 + CITADEL_FP.0 + 2 {
                let (dx, dy) = ((CITADEL.0 - x).max(x - (CITADEL.0 + CITADEL_FP.0 - 1)), (CITADEL.1 - y).max(y - (CITADEL.1 + CITADEL_FP.1 - 1)));
                self.set(x, y, if dx == 2 && dy == 2 { Tile::Rock } else { Tile::Mud });
            }
        }
        for p in [(57, 28), (71, 29), (56, 41), (72, 42), (60, 26), (69, 44)] {
            self.set(p.0, p.1, Tile::Rock);
        }
        // The three causeways, from mud landings on the open bog west, north and south onto the
        // island.
        for (i, p) in CAUSEWAYS.into_iter().enumerate() {
            self.blob(p.0, p.1, 3, 2, Tile::Mud, 250, 76 + i as i32);
        }
        self.causeway(CAUSEWAYS[0], (CITADEL.0 - 2, CAUSEWAYS[0].1), 73);
        self.causeway(CAUSEWAYS[1], (CAUSEWAYS[1].0, CITADEL.1 - 2), 74);
        self.causeway(CAUSEWAYS[2], (CAUSEWAYS[2].0, CITADEL.1 + CITADEL_FP.1 + 1), 75);
        // Reed islands for the lairs: the nests in ponds, so herons stand in water, Gorf's Stones
        // on moss, and the crows' roost in the drowned wood on the far side.
        for (i, p) in NESTS.into_iter().enumerate() {
            self.reed_island((p.0 + 1, p.1 + 1), (5, 3), Tile::Reeds, 80 + i as i32 * 4);
            self.blob(p.0 + 1, p.1 + 1, 3, 2, Tile::Water, 200, p.0 + p.1);
        }
        for (i, p) in STONES.into_iter().enumerate() {
            self.reed_island((p.0, p.1 + 1), (3, 2), Tile::Moss, 90 + i as i32 * 4);
        }
        self.reed_island((ROOST.0 + 1, ROOST.1 + 1), (5, 4), Tile::Mud, 98);
        // Reed islands for the wild patches, further out.
        for (i, &(k, p)) in WILD.iter().enumerate() {
            self.reed_island(p, (3, 3), if k == SpotKind::Fern { Tile::Fern } else { Tile::Moss }, 100 + i as i32 * 4);
        }
        // The old stones: an islet of alders south-west of the Hold, with the ley stones.
        self.reed_island((7, 58), (5, 3), Tile::Moss, 130);
        // The Hold's island: a mud bank and reeds round it, and moss and fern ground.
        self.blob(CLEARING.0 .0, CLEARING.0 .1, CLEARING.1 .0 + 3, CLEARING.1 .1 + 3, Tile::Reeds, 250, 140);
        self.blob(CLEARING.0 .0, CLEARING.0 .1, CLEARING.1 .0 + 1, CLEARING.1 .1 + 1, Tile::Mud, 200, 141);
        self.clearing(CLEARING.0, CLEARING.1, 142);
        // Its rock outcrops, where the caves go.
        for (i, (x0, x1, foot)) in OUTCROPS.into_iter().enumerate() {
            self.outcrop(x0, x1, foot, 4, 143 + i as i32);
        }
        // The Hall's pool.
        self.blob(HALL.0 + 2, HALL.1 + 4, 3, 1, Tile::Water, 120, 145);
        // The deep pond, north-east of the Hall, where the Star Pond goes.
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 4, 3, Tile::Water, 100, 146);
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 2, 1, Tile::Deep, 0, 147);
        // Paths: dry ground from the Hall east to the shore and north-east to the pond.
        self.path(&[(16, 34), (24, 34), (31, 34)]);
        self.path(&[(14, 32), (17, 29), (21, 28)]);
        // Scattered things: lilies and reed clumps, dead wood in the mud, a few trees and stones on
        // the moss. Trees, stones and dead wood are kept off the Hold's island, and nothing goes on
        // the causeways or the citadel's island.
        let open = |x: i32, y: i32| oval(x, y, CLEARING.0, CLEARING.1, 120, 142);
        for y in 0..MH {
            for x in 0..MW {
                let i = idx(x, y);
                if self.deco[i].is_some() || matches!(self.t[i], Tile::Rock | Tile::Path | Tile::Sand) || dist((x, y), cit) <= 5 {
                    continue;
                }
                let r = h(x, y, 148);
                let d = match self.t[i] {
                    Tile::Water if r < 80 => Some(Deco::Lily),
                    Tile::Reeds if r < 280 => Some(Deco::ReedClump),
                    Tile::Moss | Tile::Fern if !open(x, y) && r < 22 => Some(Deco::Tree),
                    Tile::Moss | Tile::Fern if !open(x, y) && r < 32 => Some(Deco::Stone),
                    Tile::Moss | Tile::Fern if r < 50 => Some(Deco::Mushroom),
                    Tile::Moss | Tile::Mud if !open(x, y) && r < 64 => Some(Deco::Log),
                    Tile::Moss | Tile::Mud if !open(x, y) && r < 80 => Some(Deco::Stump),
                    _ => None,
                };
                self.deco[i] = d;
            }
        }
        // The old stones' alders, and the ley stones among them.
        for y in 54..63 {
            for x in 1..14 {
                if matches!(self.at(x, y), Tile::Moss | Tile::Fern) && h(x, y, 149) < 300 {
                    self.deco[idx(x, y)] = Some(Deco::Tree);
                }
            }
        }
        for p in [(4, 57), (8, 56), (9, 60)] {
            self.set(p.0, p.1, Tile::Moss);
            self.deco[idx(p.0, p.1)] = Some(Deco::LeyStone);
        }
        // Keep the fixed places clear, and the start buildings on dry land.
        let mut lairs = vec![(ROOST, (2, 2)), (CITADEL, CITADEL_FP)];
        for p in NESTS {
            lairs.push((p, (2, 2)));
        }
        for p in STONES {
            lairs.push((p, (1, 2)));
        }
        let mut fixed = vec![(HALL, (4, 3)), (STAR_POND, (3, 3))];
        for (p, fp) in [(CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            fixed.push((p, fp));
            for y in p.1..p.1 + fp.1 {
                for x in p.0..p.0 + fp.0 {
                    self.set(x, y, Tile::Moss);
                }
            }
        }
        fixed.extend(lairs.iter().copied());
        self.clear_round(&fixed);
        self.clear_round(&[((CITADEL.0 - 2, CITADEL.1 - 2), (CITADEL_FP.0 + 4, CITADEL_FP.1 + 4))]);
        self.place_wild(hall, &fixed, &lairs, &WILD);
        // The Hold's island starts explored.
        for y in 0..MH {
            for x in 0..MW {
                if oval(x, y, CLEARING.0, (CLEARING.1 .0 + 5, CLEARING.1 .1 + 5), 0, 0) {
                    self.explored[idx(x, y)] = true;
                }
            }
        }
    }

    /// A trail through the brush: a path one square wide along a polyline that cuts through reeds,
    /// fern and mud alike and wades what shallows it meets. (The decorations leave a verge free of
    /// trees beside it, so its diagonal steps can be walked.)
    fn trail(&mut self, pts: &[(i32, i32)]) {
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for s in 0..=steps {
                let x = x0 + (x1 - x0) * s / steps;
                let y = y0 + (y1 - y0) * s / steps;
                if matches!(self.at(x, y), Tile::Moss | Tile::Fern | Tile::Mud | Tile::Reeds) {
                    self.set(x, y, Tile::Path);
                }
            }
        }
    }

    /// How thick the brush grows at a square, in 0..1000: thickest round the shrikes' Rookery and
    /// in a hedge round the Hold's clearing, thinner in the wisps' damp hollow.
    fn brush_at(x: i32, y: i32) -> i32 {
        use underbrush::*;
        let mut t = 380 + noise(x, y, 9, 233) * 3 / 10;
        if oval(x, y, CLEARING.0, (CLEARING.1 .0 + 4, CLEARING.1 .1 + 4), 0, 0) {
            t += 150;
        }
        let rook = dist((x, y), (ROOKERY.0 + 1, ROOKERY.1 + 1));
        if rook < 16 {
            t += (16 - rook) * 30;
        }
        let hollow = dist((x, y), (WISP_RING.0 + 1, WISP_RING.1 + 1));
        if hollow < 10 {
            t -= (10 - hollow) * 30;
        }
        t
    }

    /// Document 10's map: the Underbrush. The Hold's clearing lies in the middle of a thicket of
    /// trees, reeds and fern. Paths run out from it to the three packs' lairs: the shrikes' Thorn
    /// Rookery in the thickest brush to the north, the turtles' Wallow on their deep mere to the
    /// east, and the Wisp Ring in a damp hollow to the south-west; cross-paths ring the clearing,
    /// past the wild patches' glades, and link them. A deep channel runs from the turtles' mere
    /// toward the Hold, waded at one ford.
    fn generate_underbrush(&mut self) {
        use underbrush::*;
        let hall = (HALL.0 + 2, HALL.1 + 1);
        let rookery = (ROOKERY.0 + 1, ROOKERY.1 + 1);
        let ring = (WISP_RING.0 + 1, WISP_RING.1 + 1);
        // The ground under the brush, damp everywhere: fern and moss, beds of reeds in the wetter
        // ground and mud in the low places.
        for y in 0..MH {
            for x in 0..MW {
                let wet = (noise(x, y, 7, 201) * 2 + noise(x, y, 3, 202)) / 3;
                let t = if wet > 590 {
                    Tile::Reeds
                } else if wet < 230 {
                    Tile::Mud
                } else if noise(x, y, 4, 203) > 480 {
                    Tile::Fern
                } else {
                    Tile::Moss
                };
                self.set(x, y, t);
            }
        }
        // Little reedy pools scattered through it, kept off the lairs and the glades.
        let mut avoid = vec![hall, rookery, ring, (WALLOW.0 + 2, WALLOW.1 + 1), PERCH];
        avoid.extend(WILD.iter().map(|w| w.1));
        self.pools((0, MW), (0, MH), (12, 9), 520, (2, 4), true, &avoid, 204);
        // A quiet mere in the far west.
        self.mere((18, 24), (5, 3), 205);
        // The turtles' mere, and a deep channel out of it toward the Hold, ending in a pool.
        self.mere(MERE, (6, 5), 208);
        self.deep_channel(&[(MERE.0 - 5, MERE.1 + 4), (95, 51), (89, 50), (CHANNEL_HEAD.0 + 1, CHANNEL_HEAD.1)]);
        self.mere(CHANNEL_HEAD, (2, 1), 211);
        // The wisps' damp hollow: a mud basin, fringed with reeds, pocked with pools, with a ring
        // of moss in the middle where the Wisp Ring stands.
        self.blob(ring.0, ring.1, 11, 8, Tile::Reeds, 250, 214);
        self.blob(ring.0, ring.1, 9, 6, Tile::Mud, 300, 215);
        for (i, (dx, dy)) in [(-6, -3), (5, -4), (6, 3), (-5, 4), (0, 6), (-8, 1)].into_iter().enumerate() {
            self.blob(ring.0 + dx, ring.1 + dy, 1 + (i as i32 % 2), 1, Tile::Water, 150, 216 + i as i32);
        }
        self.blob(ring.0, ring.1, 3, 3, Tile::Moss, 100, 223);
        // The Hold's clearing in the thicket, its outcrops, the Hall's pool and the deep pond
        // where the Star Pond goes.
        self.clearing(CLEARING.0, CLEARING.1, 224);
        for (i, (x0, x1, foot)) in OUTCROPS.into_iter().enumerate() {
            self.outcrop(x0, x1, foot, 5, 225 + i as i32);
        }
        self.blob(HALL.0 + 2, HALL.1 + 4, 3, 1, Tile::Water, 120, 227);
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 4, 3, Tile::Water, 100, 228);
        self.blob(STAR_POND.0 + 1, STAR_POND.1 + 1, 2, 1, Tile::Deep, 0, 229);
        // Small glades for the wild patches, and room round the Rookery in its thorns.
        let glades: Vec<_> = WILD.iter().enumerate().map(|(i, w)| (w.1, (3, 2), 230 + i as i32)).chain([(rookery, (3, 3), 236)]).collect();
        for &(c, r, s) in &glades {
            self.clearing(c, r, s);
        }
        // The Wallow's landing: mud round its footprint, its east side a bank straight onto the
        // mere's deep water.
        for y in WALLOW.1 - 1..=WALLOW.1 + 3 {
            for x in WALLOW.0 - 1..=WALLOW.0 + 4 {
                if self.at(x, y) != Tile::Deep {
                    self.set(x, y, Tile::Mud);
                }
            }
        }
        for y in WALLOW.1..WALLOW.1 + 3 {
            self.set(WALLOW.0 + 5, y, Tile::Deep);
        }
        // The paths: out of the clearing to the Rookery (past the perch), to the Wallow and to the
        // Wisp Ring; then the cross-paths round the clearing, past the glades.
        self.trail(&[(68, 32), (68, 25), PERCH, (71, 17), (70, 12), (rookery.0, ROOKERY.1 + 3)]);
        self.trail(&[(70, 34), (82, 35), (88, 38), (WALLOW.0 - 1, WALLOW.1 + 1)]);
        self.trail(&[(65, 36), (57, 41), (50, 45), (WISP_RING.0 + 3, ring.1)]);
        self.trail(&[(71, 17), (79, 17), (84, 21), (88, 27), (89, 33), (88, 38)]);
        self.trail(&[(57, 41), (52, 36), (47, 32), (46, 25), (48, 19), (57, 16), (64, 17), (71, 17)]);
        self.trail(&[(91, 40), FORD, (88, 55), (78, 57), (65, 58), (54, 54), (50, 45)]);
        // The ford: shallows across the channel, where the south cross-path wades it.
        for y in FORD.1 - 2..=FORD.1 + 2 {
            for x in FORD.0 - 1..=FORD.0 + 1 {
                if self.at(x, y) == Tile::Deep {
                    self.set(x, y, Tile::Water);
                }
            }
        }
        // The brush: trees in clumps on the fern and moss, fewer in the reeds and the mud. None in
        // the clearing, the glades or under the outcrops where the caves and their doors go, and a
        // verge kept clear beside every path. Lilies and reed clumps, dead wood, mushrooms and
        // stones among it all.
        let open = |x: i32, y: i32| {
            oval(x, y, CLEARING.0, CLEARING.1, 120, 224) || glades.iter().any(|&(c, r, s)| oval(x, y, c, r, 120, s)) || OUTCROPS.iter().any(|&(x0, x1, foot)| (x0 - 1..=x1 + 1).contains(&x) && (foot + 1..=foot + 3).contains(&y))
        };
        for y in 0..MH {
            for x in 0..MW {
                let i = idx(x, y);
                if matches!(self.t[i], Tile::Rock | Tile::Path | Tile::Deep) {
                    continue;
                }
                let verge = (-1..=1).any(|dy| (-1..=1).any(|dx| self.at(x + dx, y + dy) == Tile::Path));
                let shut = !verge && !open(x, y);
                let score = (noise(x, y, 3, 231) + Self::brush_at(x, y)) / 2 + (h(x, y, 232) - 500) / 4;
                let r = h(x, y, 233);
                let d = match self.t[i] {
                    Tile::Water if r < 80 => Some(Deco::Lily),
                    Tile::Reeds if shut && score > 610 => Some(Deco::Tree),
                    Tile::Mud if shut && score > 620 => Some(Deco::Tree),
                    Tile::Reeds if r < 280 => Some(Deco::ReedClump),
                    Tile::Moss | Tile::Fern if shut && score > 600 && x % 3 == 0 && y % 3 == 1 => Some(Deco::BigTree),
                    Tile::Moss | Tile::Fern if shut && score > 515 => Some(Deco::Tree),
                    Tile::Moss | Tile::Fern if r < 60 => Some(Deco::Mushroom),
                    Tile::Moss | Tile::Mud if !open(x, y) && r < 90 => Some(Deco::Log),
                    Tile::Moss | Tile::Mud if !open(x, y) && r < 110 => Some(Deco::Stump),
                    Tile::Moss | Tile::Fern if !open(x, y) && r < 125 => Some(Deco::Stone),
                    _ => None,
                };
                self.deco[i] = d;
            }
        }
        // Standing stones round the Wisp Ring, and dead thorn-wood round the Rookery.
        for (dx, dy) in [(-3, -2), (0, -3), (3, -2), (3, 2), (0, 3), (-3, 2)] {
            let p = (ring.0 + dx, ring.1 + dy);
            if !matches!(self.at(p.0, p.1), Tile::Water | Tile::Deep | Tile::Path) {
                self.deco[idx(p.0, p.1)] = Some(Deco::Stone);
            }
        }
        for (dx, dy, d) in [(-3, -1, Deco::Log), (3, 0, Deco::Stump), (-2, 2, Deco::Stump), (2, -3, Deco::Log)] {
            if !matches!(self.at(rookery.0 + dx, rookery.1 + dy), Tile::Path) {
                self.deco[idx(rookery.0 + dx, rookery.1 + dy)] = Some(d);
            }
        }
        // Brush that no walker can get into from the Hold grows shut: trees fill every pocket
        // the thicket closes off, so nothing open lies out of reach.
        let reach = {
            let mut seen = vec![false; (MW * MH) as usize];
            let from = (HALL.0 + 4, HALL.1 + 1);
            let mut todo = vec![from];
            seen[idx(from.0, from.1)] = true;
            while let Some((x, y)) = todo.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if on_map(nx, ny) && !seen[idx(nx, ny)] && !self.blocks_walk(nx, ny) && self.at(nx, ny) != Tile::Deep {
                        seen[idx(nx, ny)] = true;
                        todo.push((nx, ny));
                    }
                }
            }
            seen
        };
        for y in 0..MH {
            for x in 0..MW {
                let i = idx(x, y);
                if reach[i] || self.blocks_walk(x, y) || self.t[i] == Tile::Deep {
                    continue;
                }
                if self.t[i] == Tile::Water {
                    self.t[i] = Tile::Reeds;
                }
                self.deco[i] = Some(Deco::Tree);
            }
        }
        // Keep the fixed places clear, and the start buildings on dry land.
        let lairs = vec![(ROOKERY, (3, 3)), (WALLOW, (4, 3)), (WISP_RING, (3, 3))];
        let mut fixed = vec![(HALL, (4, 3)), (STAR_POND, (3, 3))];
        for (p, fp) in [(CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            fixed.push((p, fp));
            for y in p.1..p.1 + fp.1 {
                for x in p.0..p.0 + fp.0 {
                    self.set(x, y, Tile::Moss);
                }
            }
        }
        fixed.extend(lairs.iter().copied());
        self.clear_round(&fixed);
        self.place_wild(hall, &fixed, &lairs, &WILD);
        // The clearing and its outcrops start explored; the lairs out in the brush don't.
        for y in 0..MH {
            for x in 0..MW {
                if oval(x, y, CLEARING.0, (CLEARING.1 .0 + 5, CLEARING.1 .1 + 5), 0, 0) {
                    self.explored[idx(x, y)] = true;
                }
            }
        }
    }

    /// Whether a square can hold a wild patch's spot: open meadow (walkable, damp, not water), not
    /// on or beside a fixed place, 15 to 45 squares from the Hall and more than 6 from any lair.
    fn wild_ok(&self, p: (i32, i32), hall: (i32, i32), fixed: &[Footprint], lairs: &[Footprint]) -> bool {
        let near = |(pos, fp): &Footprint, r: i32| dist(p, (p.0.clamp(pos.0, pos.0 + fp.0 - 1), p.1.clamp(pos.1, pos.1 + fp.1 - 1))) <= r;
        on_map(p.0, p.1)
            && matches!(self.at(p.0, p.1), Tile::Moss | Tile::Fern)
            && !self.cursed(p.0, p.1)
            && self.occ[idx(p.0, p.1)] == 0
            && !matches!(self.deco[idx(p.0, p.1)], Some(Deco::BigTree | Deco::Tree | Deco::LeyStone))
            && (15..=45).contains(&dist(p, hall))
            && !fixed.iter().any(|f| near(f, 1))
            && !lairs.iter().any(|l| near(l, 6))
            && !self.wild.iter().any(|(_, sq)| sq.iter().any(|q| dist(*q, p) < 4))
    }

    /// The wild patches (document 07), each in the open meadow as near its mark as it fits, its
    /// spots close together. A fallen log lies beside each morel patch and a stone beside each
    /// ironcap rock.
    fn place_wild(&mut self, hall: (i32, i32), fixed: &[Footprint], lairs: &[Footprint], marks: &[(SpotKind, (i32, i32))]) {
        const SHAPE: [(i32, i32); 9] = [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, 1), (1, -1), (-1, -1)];
        for &(k, mark) in marks {
            let n = wild_size(k);
            let mut found = None;
            'search: for r in 0..12i32 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx.abs().max(dy.abs()) != r {
                            continue;
                        }
                        let c = (mark.0 + dx, mark.1 + dy);
                        if !self.wild_ok(c, hall, fixed, lairs) {
                            continue;
                        }
                        let sq: Vec<(i32, i32)> = SHAPE.iter().map(|o| (c.0 + o.0, c.1 + o.1)).filter(|&p| self.wild_ok(p, hall, fixed, lairs)).take(n).collect();
                        if sq.len() == n {
                            found = Some(sq);
                            break 'search;
                        }
                    }
                }
            }
            let Some(sq) = found else { continue };
            for p in &sq {
                self.deco[idx(p.0, p.1)] = None;
            }
            let beside = match k {
                SpotKind::Red => Some(Deco::Log),
                SpotKind::White => Some(Deco::Stone),
                _ => None,
            };
            if let Some(d) = beside {
                let spot = sq.iter().flat_map(|p| SHAPE[1..].iter().map(move |o| (p.0 + o.0, p.1 + o.1))).find(|&q| {
                    on_map(q.0, q.1) && !sq.contains(&q) && matches!(self.at(q.0, q.1), Tile::Moss | Tile::Fern | Tile::Mud) && !matches!(self.deco[idx(q.0, q.1)], Some(Deco::BigTree | Deco::Tree | Deco::LeyStone)) && !fixed.iter().any(|(pos, fp)| q.0 >= pos.0 - 1 && q.0 <= pos.0 + fp.0 && q.1 >= pos.1 - 1 && q.1 <= pos.1 + fp.1)
                });
                if let Some(q) = spot {
                    self.deco[idx(q.0, q.1)] = Some(d);
                }
            }
            self.wild.push((k, sq));
        }
    }

    pub fn cursed(&self, x: i32, y: i32) -> bool {
        on_map(x, y) && self.curse[idx(x, y)] > 0
    }

    /// Water that clears Dry: the stream, ponds, pools and puddles.
    pub fn wet(&self, x: i32, y: i32) -> bool {
        on_map(x, y)
            && !self.cursed(x, y)
            && (matches!(self.t[idx(x, y)], Tile::Water | Tile::Deep) || self.puddle[idx(x, y)] > 0)
    }

    /// Damp ground stops Dry and lets spots ripen.
    pub fn damp(&self, x: i32, y: i32) -> bool {
        if !on_map(x, y) || self.cursed(x, y) {
            return false;
        }
        match self.t[idx(x, y)] {
            Tile::Moss | Tile::Fern | Tile::Mud | Tile::Reeds | Tile::Water | Tile::Deep => true,
            Tile::Rock => true,
            Tile::Path | Tile::Sand => self.near_puddle(x, y),
        }
    }

    fn near_puddle(&self, x: i32, y: i32) -> bool {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if on_map(x + dx, y + dy) && self.puddle[idx(x + dx, y + dy)] > 0 {
                    return true;
                }
            }
        }
        false
    }

    pub fn blocks_walk(&self, x: i32, y: i32) -> bool {
        if !on_map(x, y) {
            return true;
        }
        let i = idx(x, y);
        self.t[i] == Tile::Rock || self.occ[i] != 0 || matches!(self.deco[i], Some(Deco::BigTree) | Some(Deco::Tree))
    }

    /// Ticks to step onto a square, for a walker (flyers always take their base).
    pub fn step_cost(&self, x: i32, y: i32) -> i32 {
        match self.at(x, y) {
            Tile::Reeds => 15,
            Tile::Mud | Tile::Deep => 12,
            _ => 10,
        }
    }

    /// Ticks to step onto a square, by how the creature moves. In the bog a swimmer takes half the
    /// time in deep water and less in the shallows (document 09's habits); elsewhere it walks.
    pub fn step_cost_as(&self, x: i32, y: i32, m: Mover) -> i32 {
        match (m, self.at(x, y)) {
            (Mover::Flies, _) => 10,
            (Mover::Swims, Tile::Deep) if self.deep_walls => 5,
            (Mover::Swims, Tile::Water) if self.deep_walls => 7,
            _ => self.step_cost(x, y),
        }
    }

    /// Whether a creature that moves this way can't step onto a square.
    pub fn blocks(&self, x: i32, y: i32, m: Mover) -> bool {
        match m {
            Mover::Flies => !on_map(x, y),
            Mover::Swims => self.blocks_walk(x, y),
            Mover::Walks => self.blocks_walk(x, y) || self.deep_walls && self.at(x, y) == Tile::Deep,
        }
    }

    /// Squares on a straight line between two squares that are dry ground (for asking prices).
    pub fn dry_between(&self, a: (i32, i32), b: (i32, i32)) -> i32 {
        let steps = dist(a, b).max(1);
        let mut n = 0;
        for s in 0..=steps {
            let x = a.0 + (b.0 - a.0) * s / steps;
            let y = a.1 + (b.1 - a.1) * s / steps;
            if !self.damp(x, y) {
                n += 1;
            }
        }
        n
    }

    /// A* over the grid, 8 directions. Returns the squares to step through (not including the
    /// start), ending next to `to` when `adjacent` (for buildings and creatures), or None.
    pub fn find_path(&self, from: (i32, i32), to: (i32, i32), adjacent: i32, flies: bool, limit: usize) -> Option<Vec<(i32, i32)>> {
        self.find_path_as(from, to, adjacent, if flies { Mover::Flies } else { Mover::Walks }, limit)
    }

    /// `find_path`, for a creature that moves this way.
    pub fn find_path_as(&self, from: (i32, i32), to: (i32, i32), adjacent: i32, m: Mover, limit: usize) -> Option<Vec<(i32, i32)>> {
        let flies = m == Mover::Flies;
        if dist(from, to) <= adjacent {
            return Some(Vec::new());
        }
        let n = (MW * MH) as usize;
        let mut g = vec![i32::MAX; n];
        let mut came = vec![u32::MAX; n];
        let mut open = BinaryHeap::new();
        let s = idx(from.0, from.1);
        g[s] = 0;
        open.push(Reverse((dist(from, to) * 10, s as u32)));
        let mut expanded = 0usize;
        let mut best = (i32::MAX, s);
        while let Some(Reverse((_, cur))) = open.pop() {
            let cur = cur as usize;
            let (cx, cy) = ((cur as i32) % MW, (cur as i32) / MW);
            let dd = dist((cx, cy), to);
            if dd <= adjacent {
                return Some(self.unwind(&came, s, cur));
            }
            if dd < best.0 {
                best = (dd, cur);
            }
            expanded += 1;
            if expanded > limit {
                break;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if !on_map(nx, ny) {
                    continue;
                }
                let goal = dist((nx, ny), to) <= adjacent;
                if !flies && self.blocks(nx, ny, m) && !goal {
                    continue;
                }
                if !flies && dx != 0 && dy != 0 && (self.blocks(cx + dx, cy, m) || self.blocks(cx, cy + dy, m)) {
                    continue;
                }
                let ni = idx(nx, ny);
                let step = self.step_cost_as(nx, ny, m);
                let ng = g[cur] + step;
                if ng < g[ni] {
                    g[ni] = ng;
                    came[ni] = cur as u32;
                    open.push(Reverse((ng + dist((nx, ny), to) * 10, ni as u32)));
                }
            }
        }
        // Couldn't reach it: go as near as we got.
        if best.1 != s {
            Some(self.unwind(&came, s, best.1))
        } else {
            None
        }
    }

    fn unwind(&self, came: &[u32], s: usize, mut cur: usize) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        while cur != s {
            out.push(((cur as i32) % MW, (cur as i32) / MW));
            cur = came[cur] as usize;
        }
        out.reverse();
        out
    }

    /// Whether a footprint can take a building: free, on the map, and on the right ground.
    pub fn can_place(&self, x: i32, y: i32, w: i32, hh: i32, place: crate::data::Place) -> bool {
        use crate::data::Place;
        for yy in y..y + hh {
            for xx in x..x + w {
                if !on_map(xx, yy) {
                    return false;
                }
                let i = idx(xx, yy);
                if self.occ[i] != 0 || self.t[i] == Tile::Rock || matches!(self.deco[i], Some(Deco::BigTree) | Some(Deco::Tree)) {
                    return false;
                }
                if place != Place::Pond && matches!(self.t[i], Tile::Water | Tile::Deep) {
                    return false;
                }
            }
        }
        match place {
            Place::Anywhere => true,
            // A cave needs rock all along the row above it.
            Place::Rock => (x..x + w).all(|xx| self.at(xx, y - 1) == Tile::Rock),
            // The Star Pond needs the deep pond under part of it.
            Place::Pond => {
                let mut deep = 0;
                for yy in y..y + hh {
                    for xx in x..x + w {
                        if self.at(xx, yy) == Tile::Deep {
                            deep += 1;
                        }
                    }
                }
                deep >= 2
            }
        }
    }

    pub fn reveal(&mut self, c: (i32, i32), r: i32) {
        for y in c.1 - r..=c.1 + r {
            for x in c.0 - r..=c.0 + r {
                if on_map(x, y) && (x - c.0) * (x - c.0) + (y - c.1) * (y - c.1) <= r * r + r {
                    let i = idx(x, y);
                    self.explored[i] = true;
                    self.visible[i] = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Place, Team};

    #[test]
    fn the_hall_can_reach_every_nest_and_the_hollow() {
        use super::places::*;
        let m = Map::new();
        let hall = (HALL.0 + 2, HALL.1 + 3);
        let mut lairs = vec![LONE_NEST, ROOST, HOLLOW];
        lairs.extend(NEAR_NESTS.iter().chain(MIDDLE_NESTS.iter()).chain(FAR_NESTS.iter()));
        for p in lairs {
            let path = m.find_path(hall, p, 2, false, 40000).expect("a path");
            let end = *path.last().unwrap();
            assert!(dist(end, p) <= 2, "reached {p:?}, got to {end:?}");
        }
    }

    #[test]
    fn there_are_places_for_caves_and_the_star_pond() {
        let m = Map::new();
        let caves = (0..MW).flat_map(|x| (0..MH).map(move |y| (x, y))).filter(|&(x, y)| m.can_place(x, y, 3, 2, Place::Rock)).count();
        assert!(caves >= 6, "cave sites: {caves}");
        let pond = (0..MW).flat_map(|x| (0..MH).map(move |y| (x, y))).filter(|&(x, y)| m.can_place(x, y, 3, 3, Place::Pond)).count();
        assert!(pond >= 1, "star pond sites: {pond}");
        assert!(m.can_place(places::STAR_POND.0, places::STAR_POND.1, 3, 3, Place::Pond), "the deep pond takes the Star Pond");
    }

    /// Document 07: the Hold starts in a wide clearing, with room for about twenty buildings (most
    /// 2 x 2, with a free square between) and rock close by for the four caves. Checked with the
    /// scripted Elder's own way of choosing a site.
    #[test]
    fn the_hold_starts_in_a_wide_clearing() {
        use crate::data::BKind;
        use crate::world::{Scen, World};
        for scen in [Scen::Hollow, Scen::Starfall] {
            let mut w = World::new_in(1, scen);
            let hall = w.hall().unwrap();
            let hc = w.b(hall).centre();
            // The scripted Elder's build order, then Newt Houses up to twenty.
            let mut kinds: Vec<BKind> = crate::bot::ORDER.iter().copied().filter(|k| !(scen == Scen::Starfall && *k == BKind::StarPond)).collect();
            kinds.resize(20, BKind::NewtHouse);
            for k in kinds {
                let p = crate::bot::Bot::site_for(&w, k, hc).unwrap_or_else(|| panic!("{scen:?}: no room for {k:?}"));
                assert!(dist(p, hc) <= 14, "{scen:?}: {k:?} had to go {} squares out", dist(p, hc));
                w.place_bld(k, p, true);
            }
        }
    }

    #[test]
    fn starfall_reaches_every_lair_and_has_its_places() {
        use super::starfall::*;
        let m = Map::starfall();
        let hall = (HALL.0 + 2, HALL.1 + 3);
        let mut lairs = vec![SOUTH_NEST, NORTH_NEST, ROOST, OLD_STONE];
        lairs.extend(ISLAND_NESTS);
        for p in lairs {
            let path = m.find_path(hall, p, 2, false, 60000).expect("a path");
            let end = *path.last().unwrap();
            assert!(dist(end, p) <= 2, "reached {p:?}, got to {end:?}");
        }
        assert!(m.can_place(STAR_POND.0, STAR_POND.1, 3, 3, Place::Pond), "the Star Pond sits on deep water");
        let caves = (0..MW).flat_map(|x| (0..MH).map(move |y| (x, y))).filter(|&(x, y)| m.can_place(x, y, 3, 2, Place::Rock)).count();
        assert!(caves >= 6, "cave sites: {caves}");
        let deep = m.t.iter().filter(|t| **t == Tile::Deep).count();
        assert!(deep > 150, "the Mere's deep water: {deep}");
        assert_eq!(m.at(LESSON_STARS[1].0, LESSON_STARS[1].1), Tile::Deep, "the lesson's second star sinks");
        assert_ne!(m.at(LESSON_STARS[0].0, LESSON_STARS[0].1), Tile::Deep);
    }

    /// The squares a walker reaches from `from` without swimming: deep water counts as a wall, and
    /// steps go only straight, so a diagonal gap between two deep squares doesn't let one through.
    fn wading(m: &Map, from: (i32, i32)) -> Vec<bool> {
        let mut seen = vec![false; (MW * MH) as usize];
        let mut todo = vec![from];
        seen[idx(from.0, from.1)] = true;
        while let Some((x, y)) = todo.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if on_map(nx, ny) && !seen[idx(nx, ny)] && !m.blocks_walk(nx, ny) && m.at(nx, ny) != Tile::Deep {
                    seen[idx(nx, ny)] = true;
                    todo.push((nx, ny));
                }
            }
        }
        seen
    }

    /// The squares at exactly `r` from a footprint, clockwise from its north-west corner.
    fn ring(p: (i32, i32), fp: (i32, i32), r: i32) -> Vec<(i32, i32)> {
        let (x0, y0, x1, y1) = (p.0 - r, p.1 - r, p.0 + fp.0 - 1 + r, p.1 + fp.1 - 1 + r);
        let mut out: Vec<(i32, i32)> = (x0..=x1).map(|x| (x, y0)).collect();
        out.extend((y0 + 1..=y1).map(|y| (x1, y)));
        out.extend((x0..x1).rev().map(|x| (x, y1)));
        out.extend((y0 + 1..y1).rev().map(|y| (x0, y)));
        out
    }

    /// The bog's start, standing on a map with nothing built: the Hold's buildings marked as
    /// occupying their squares.
    fn bog_with_the_start() -> Map {
        use super::bog::*;
        let mut m = Map::bog();
        for (p, fp) in [(HALL, (4, 3)), (STAR_POND, (3, 3)), (CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            for y in p.1..p.1 + fp.1 {
                for x in p.0..p.0 + fp.0 {
                    m.occ[idx(x, y)] = 1;
                }
            }
        }
        m
    }

    /// The nearest free site to `near` for a footprint, with a free square round it, as the
    /// scripted Elder chooses; marked as occupied once found.
    fn take_site(m: &mut Map, near: (i32, i32), fp: (i32, i32), place: Place) -> Option<(i32, i32)> {
        let mut best: Option<(i32, (i32, i32))> = None;
        for y in 0..MH {
            for x in 0..MW {
                let d = dist((x, y), near);
                if d > 20 || best.is_some_and(|b| d >= b.0) || !m.can_place(x, y, fp.0, fp.1, place) {
                    continue;
                }
                let roomy = (y - 1..=y + fp.1).all(|yy| (x - 1..=x + fp.0).all(|xx| !on_map(xx, yy) || m.occ[idx(xx, yy)] == 0));
                if roomy {
                    best = Some((d, (x, y)));
                }
            }
        }
        let (_, p) = best?;
        for y in p.1..p.1 + fp.1 {
            for x in p.0..p.0 + fp.0 {
                m.occ[idx(x, y)] = 1;
            }
        }
        Some(p)
    }

    /// Document 09: from beside the Hall, walkers reach every nest, stone and the roost, and the
    /// citadel's island by its causeways, without swimming a deep channel.
    #[test]
    fn the_bog_reaches_every_lair_and_the_citadel() {
        use super::bog::*;
        let m = Map::bog();
        let from = (HALL.0 + 4, HALL.1 + 1);
        let mut lairs: Vec<((i32, i32), (i32, i32))> = vec![(ROOST, (2, 2))];
        lairs.extend(NESTS.iter().map(|p| (*p, (2, 2))));
        lairs.extend(STONES.iter().map(|p| (*p, (1, 2))));
        for &(p, _) in &lairs {
            let path = m.find_path(from, p, 2, false, 60000).expect("a path");
            let end = *path.last().unwrap();
            assert!(dist(end, p) <= 2, "reached {p:?}, got to {end:?}");
        }
        let edge = (CITADEL.0 - 1, CITADEL.1 + 1);
        let path = m.find_path(from, edge, 0, false, 60000).expect("a path to the citadel");
        assert_eq!(path.last(), Some(&edge), "the citadel's edge");
        // Without swimming: up to every lair, and all the way round the citadel.
        let dry = wading(&m, from);
        for (p, fp) in lairs {
            assert!(ring(p, fp, 1).iter().any(|q| on_map(q.0, q.1) && dry[idx(q.0, q.1)]), "{p:?} only by swimming");
        }
        for q in ring(CITADEL, CITADEL_FP, 1) {
            assert!(dry[idx(q.0, q.1)], "the citadel's edge at {q:?} only by swimming");
        }
        // Take the causeways away and only swimmers reach it.
        let mut cut = Map::bog();
        for y in 0..MH {
            for x in 0..MW {
                if matches!(cut.at(x, y), Tile::Path | Tile::Sand) && dist((x, y), (CITADEL.0 + 2, CITADEL.1 + 2)) <= 20 {
                    cut.t[idx(x, y)] = Tile::Deep;
                }
            }
        }
        let dry = wading(&cut, from);
        assert!(ring(CITADEL, CITADEL_FP, 1).iter().all(|q| !dry[idx(q.0, q.1)]), "the citadel can be waded to without its causeways");
    }

    /// The Sunken Citadel's site: solid ground, walkable all round, ringed by deep water broken
    /// only where the three causeways come in, from the west, the north and the south.
    #[test]
    fn the_citadel_stands_in_deep_water() {
        use super::bog::*;
        let m = Map::bog();
        assert!(m.can_place(CITADEL.0, CITADEL.1, CITADEL_FP.0, CITADEL_FP.1, Place::Anywhere), "the citadel's site");
        for y in CITADEL.1..CITADEL.1 + CITADEL_FP.1 {
            for x in CITADEL.0..CITADEL.0 + CITADEL_FP.0 {
                assert!(matches!(m.at(x, y), Tile::Mud | Tile::Moss), "the citadel's site at {:?} is {:?}", (x, y), m.at(x, y));
            }
        }
        for q in ring(CITADEL, CITADEL_FP, 1) {
            assert!(!m.blocks_walk(q.0, q.1) && !matches!(m.at(q.0, q.1), Tile::Water | Tile::Deep), "the citadel's edge at {q:?}");
        }
        let gaps: Vec<(i32, i32)> = ring(CITADEL, CITADEL_FP, 3).into_iter().filter(|q| m.at(q.0, q.1) != Tile::Deep).collect();
        for q in &gaps {
            assert!(matches!(m.at(q.0, q.1), Tile::Path | Tile::Sand), "the moat at {q:?} is {:?}", m.at(q.0, q.1));
        }
        let (west, east) = (CITADEL.0 - 3, CITADEL.0 + CITADEL_FP.0 + 2);
        let (north, south) = (CITADEL.1 - 3, CITADEL.1 + CITADEL_FP.1 + 2);
        assert_eq!(gaps.iter().filter(|q| q.0 == west).count(), 2, "the west causeway: {gaps:?}");
        assert_eq!(gaps.iter().filter(|q| q.1 == north).count(), 2, "the north causeway: {gaps:?}");
        assert_eq!(gaps.iter().filter(|q| q.1 == south).count(), 2, "the south causeway: {gaps:?}");
        assert_eq!(gaps.iter().filter(|q| q.0 == east).count(), 0, "no causeway from the east: {gaps:?}");
        assert_eq!(gaps.len(), 6, "{gaps:?}");
        let deep = m.t.iter().filter(|t| **t == Tile::Deep).count();
        assert!(deep > 400, "the moat's and the meres' deep water: {deep}");
    }

    /// The Hold's island: the start buildings' sites, the Star Pond on deep water, and at least
    /// six caves under its outcrops, each with a free square round it.
    #[test]
    fn the_bog_has_the_star_pond_caves_and_start_sites() {
        use super::bog::*;
        let m = Map::bog();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        assert!(m.can_place(STAR_POND.0, STAR_POND.1, 3, 3, Place::Pond), "the Star Pond sits on deep water");
        assert!(dist(STAR_POND, hall) <= 12, "the Star Pond is {} from the Hall", dist(STAR_POND, hall));
        for (p, fp) in [(HALL, (4, 3)), (CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            assert!(m.can_place(p.0, p.1, fp.0, fp.1, Place::Anywhere), "a start building at {p:?}");
            assert!(dist(p, hall) <= 10, "{p:?} is {} from the Hall", dist(p, hall));
        }
        let mut m = bog_with_the_start();
        let mut caves = Vec::new();
        while let Some(p) = take_site(&mut m, hall, (3, 2), Place::Rock) {
            if dist(p, hall) > 14 {
                break;
            }
            caves.push(p);
        }
        assert!(caves.len() >= 6, "cave sites: {caves:?}");
        assert!(m.explored[idx(hall.0, hall.1)] && m.explored[idx(STAR_POND.0, STAR_POND.1)], "the Hold's island starts explored");
        assert!(caves.iter().all(|c| m.explored[idx(c.0, c.1)]), "the caves' outcrops start explored");
    }

    /// Room for the scripted build order (document 07's test, for the bog): at least twenty more
    /// 2 x 2 sites within 14 squares of the Hall, apart from the start and a free square round each;
    /// and the scripted Elder's own order, chosen its way, all fits within 14.
    #[test]
    fn the_bog_has_room_for_the_build_order() {
        use super::bog::*;
        use crate::data::{bld, BKind};
        let hall = (HALL.0 + 2, HALL.1 + 1);
        let mut m = bog_with_the_start();
        let mut sites = 0;
        while let Some(p) = take_site(&mut m, hall, (2, 2), Place::Anywhere) {
            if dist(p, hall) > 14 {
                break;
            }
            sites += 1;
        }
        assert!(sites >= 20, "2 x 2 sites within 14 of the Hall: {sites}");
        let mut m = bog_with_the_start();
        let mut kinds: Vec<BKind> = crate::bot::ORDER.iter().copied().filter(|k| *k != BKind::StarPond).collect();
        kinds.resize(20, BKind::NewtHouse);
        for k in kinds {
            let info = bld(k);
            let p = take_site(&mut m, hall, info.fp, info.place).unwrap_or_else(|| panic!("no room for {k:?}"));
            assert!(dist(p, hall) <= 14, "{k:?} had to go {} squares out", dist(p, hall));
        }
    }

    /// The bog's six wild patches, on the reed islands: two fern glades, a morel log, an ironcap
    /// rock, a fairy ring and a puffball hollow, each on open damp ground a walker can reach.
    #[test]
    fn the_bog_has_its_wild_patches_and_is_damp() {
        use super::bog::*;
        let m = Map::bog();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        assert_eq!(m.wild.len(), 6);
        let dry = wading(&m, (HALL.0 + 4, HALL.1 + 1));
        let mut lairs: Vec<((i32, i32), (i32, i32))> = vec![(ROOST, (2, 2)), (CITADEL, CITADEL_FP)];
        lairs.extend(NESTS.iter().map(|p| (*p, (2, 2))));
        lairs.extend(STONES.iter().map(|p| (*p, (1, 2))));
        for (k, want) in [(SpotKind::Fern, 2), (SpotKind::Red, 1), (SpotKind::White, 1), (SpotKind::Hybrid, 1), (SpotKind::Puff, 1)] {
            assert_eq!(m.wild.iter().filter(|p| p.0 == k).count(), want, "{k:?} patches");
        }
        for (k, sq) in &m.wild {
            assert_eq!(sq.len(), wild_size(*k), "a {k:?} patch has {} spots", sq.len());
            for &(x, y) in sq {
                assert!(matches!(m.at(x, y), Tile::Moss | Tile::Fern) && m.damp(x, y), "{k:?} at {:?}", (x, y));
                assert!(dry[idx(x, y)], "{k:?} at {:?} only by swimming", (x, y));
                assert!((15..=45).contains(&dist((x, y), hall)), "{k:?} at {:?}", (x, y));
                for &(p, fp) in &lairs {
                    let near = (x.clamp(p.0, p.0 + fp.0 - 1), y.clamp(p.1, p.1 + fp.1 - 1));
                    assert!(dist((x, y), near) > 6, "{k:?} at {:?} is by the lair at {p:?}", (x, y));
                }
            }
        }
        let damp = (0..MW).flat_map(|x| (0..MH).map(move |y| (x, y))).filter(|&(x, y)| m.damp(x, y)).count();
        assert!(damp * 100 >= (MW * MH) as usize * 97, "damp squares: {damp}");
    }

    /// The Underbrush's three lairs, each with its footprint.
    fn underbrush_lairs() -> [((i32, i32), (i32, i32)); 3] {
        use super::underbrush::*;
        [(ROOKERY, (3, 3)), (WALLOW, (4, 3)), (WISP_RING, (3, 3))]
    }

    /// The Underbrush's start, standing on a map with nothing built, as `bog_with_the_start`.
    fn underbrush_with_the_start() -> Map {
        use super::underbrush::*;
        let mut m = Map::underbrush();
        for (p, fp) in [(HALL, (4, 3)), (STAR_POND, (3, 3)), (CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            for y in p.1..p.1 + fp.1 {
                for x in p.0..p.0 + fp.0 {
                    m.occ[idx(x, y)] = 1;
                }
            }
        }
        m
    }

    /// Document 10: from beside the Hall, walkers reach every lair, the perch and every wild
    /// patch, within the game's own search of 6000 squares, and still do with deep water as a
    /// wall: the Wallow by its path without swimming the turtles' mere or channel.
    #[test]
    fn the_underbrush_reaches_every_lair_the_perch_and_the_wild() {
        use super::underbrush::*;
        let m = Map::underbrush();
        assert!(m.deep_walls, "deep water stops walkers in the Underbrush");
        let from = (HALL.0 + 4, HALL.1 + 1);
        for (p, _) in underbrush_lairs() {
            let path = m.find_path(from, p, 2, false, 6000).expect("a path");
            let end = *path.last().unwrap();
            assert!(dist(end, p) <= 2, "reached {p:?}, got to {end:?}");
        }
        let mut squares = vec![PERCH];
        squares.extend(m.wild.iter().flat_map(|w| w.1.iter().copied()));
        for q in squares {
            let path = m.find_path(from, q, 0, false, 6000).expect("a path");
            assert_eq!(path.last(), Some(&q), "reached {q:?}");
        }
        // Lair to lair too, walking or swimming, so a pack or a band crossing the thicket doesn't
        // stall in a dead end of the brush.
        for (p, fp) in underbrush_lairs() {
            for (q, _) in underbrush_lairs().into_iter().filter(|l| l.0 != p) {
                for mover in [Mover::Walks, Mover::Swims] {
                    let start = ring(p, fp, 1).into_iter().find(|s| !m.blocks(s.0, s.1, mover)).unwrap();
                    let path = m.find_path_as(start, q, 2, mover, 6000).expect("a path");
                    let end = *path.last().unwrap();
                    assert!(dist(end, q) <= 2, "{mover:?} from {p:?} to {q:?} got to {end:?}");
                }
            }
        }
        // Without swimming: up to every lair, the perch and every spot.
        let dry = wading(&m, from);
        for (p, fp) in underbrush_lairs() {
            assert!(ring(p, fp, 1).iter().any(|q| on_map(q.0, q.1) && dry[idx(q.0, q.1)]), "{p:?} only by swimming");
        }
        assert!(dry[idx(PERCH.0, PERCH.1)], "the perch only by swimming");
        for (k, sq) in &m.wild {
            for &(x, y) in sq {
                assert!(dry[idx(x, y)], "{k:?} at {:?} only by swimming", (x, y));
            }
        }
        // The turtles' water: from the deep water at the Wallow's bank a turtle swims, never
        // leaving the water, through its mere and down the channel to the channel's head, nearer
        // the Hold.
        assert_eq!(m.at(MERE.0, MERE.1), Tile::Deep, "the turtles' mere");
        assert_eq!(m.at(CHANNEL_HEAD.0, CHANNEL_HEAD.1), Tile::Deep, "the channel's head");
        let mut water = vec![false; (MW * MH) as usize];
        let mut todo = vec![(WALLOW.0 + 5, WALLOW.1 + 1)];
        while let Some((x, y)) = todo.pop() {
            if on_map(x, y) && !water[idx(x, y)] && matches!(m.at(x, y), Tile::Water | Tile::Deep) {
                water[idx(x, y)] = true;
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
        assert!(water[idx(MERE.0, MERE.1)] && water[idx(CHANNEL_HEAD.0, CHANNEL_HEAD.1)], "the channel runs from the Wallow's mere to its head");
        assert!(dist(CHANNEL_HEAD, hall_centre(HALL)) + 10 <= dist(WALLOW, hall_centre(HALL)), "the channel leads toward the Hold");
        // The ford: shallows a walker wades straight across the channel.
        for y in FORD.1 - 2..=FORD.1 + 2 {
            assert_ne!(m.at(FORD.0, y), Tile::Deep, "the ford at {:?}", (FORD.0, y));
        }
        assert!(m.at(FORD.0, FORD.1) == Tile::Water && dry[idx(FORD.0, FORD.1)], "the ford is waded");
    }

    /// The middle of the Hall at `p`, as the game counts it.
    fn hall_centre(p: (i32, i32)) -> (i32, i32) {
        (p.0 + 2, p.1 + 1)
    }

    /// The Hold's clearing: the start buildings' sites, the Star Pond on deep water, and at least
    /// six caves under its outcrops, each with a free square round it. The clearing and its
    /// outcrops start explored; the lairs out in the brush don't.
    #[test]
    fn the_underbrush_has_the_star_pond_caves_and_start_sites() {
        use super::underbrush::*;
        let m = Map::underbrush();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        assert!(m.can_place(STAR_POND.0, STAR_POND.1, 3, 3, Place::Pond), "the Star Pond sits on deep water");
        assert!(dist(STAR_POND, hall) <= 12, "the Star Pond is {} from the Hall", dist(STAR_POND, hall));
        for (p, fp) in [(HALL, (4, 3)), (CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            assert!(m.can_place(p.0, p.1, fp.0, fp.1, Place::Anywhere), "a start building at {p:?}");
            assert!(dist(p, hall) <= 10, "{p:?} is {} from the Hall", dist(p, hall));
        }
        let mut m = underbrush_with_the_start();
        let mut caves = Vec::new();
        while let Some(p) = take_site(&mut m, hall, (3, 2), Place::Rock) {
            if dist(p, hall) > 14 {
                break;
            }
            caves.push(p);
        }
        assert!(caves.len() >= 6, "cave sites: {caves:?}");
        for c in &caves {
            assert!(!m.blocks_walk(c.0 + 1, c.1 + 2), "the door of a cave at {c:?} is shut in by the brush");
        }
        assert!(m.explored[idx(hall.0, hall.1)] && m.explored[idx(STAR_POND.0, STAR_POND.1)], "the clearing starts explored");
        assert!(caves.iter().all(|c| m.explored[idx(c.0, c.1)]), "the caves' outcrops start explored");
        for (p, fp) in underbrush_lairs() {
            for y in p.1 - 2..p.1 + fp.1 + 2 {
                for x in p.0 - 2..p.0 + fp.0 + 2 {
                    assert!(!on_map(x, y) || !m.explored[idx(x, y)], "the lair at {p:?} starts seen at {:?}", (x, y));
                }
            }
        }
    }

    /// Room for the scripted build order, as in the bog: at least twenty more 2 x 2 sites within
    /// 14 squares of the Hall, and the scripted Elder's own order, chosen its way, all fits within
    /// 14.
    #[test]
    fn the_underbrush_has_room_for_the_build_order() {
        use super::underbrush::*;
        use crate::data::{bld, BKind};
        let hall = (HALL.0 + 2, HALL.1 + 1);
        let mut m = underbrush_with_the_start();
        let mut sites = 0;
        while let Some(p) = take_site(&mut m, hall, (2, 2), Place::Anywhere) {
            if dist(p, hall) > 14 {
                break;
            }
            sites += 1;
        }
        assert!(sites >= 20, "2 x 2 sites within 14 of the Hall: {sites}");
        let mut m = underbrush_with_the_start();
        let mut kinds: Vec<BKind> = crate::bot::ORDER.iter().copied().filter(|k| *k != BKind::StarPond).collect();
        kinds.resize(20, BKind::NewtHouse);
        for k in kinds {
            let info = bld(k);
            let p = take_site(&mut m, hall, info.fp, info.place).unwrap_or_else(|| panic!("no room for {k:?}"));
            assert!(dist(p, hall) <= 14, "{k:?} had to go {} squares out", dist(p, hall));
        }
    }

    /// The three packs' lairs: each 25 to 35 squares from the Hall's middle (by the game's
    /// measure and as the crow flies), no two within 60 degrees of each other, each at the end of
    /// a path, and each in its own ground: the Rookery in the thickest brush, the Wallow on mud
    /// with the turtles' deep water at its east side, the Wisp Ring in a wet hollow.
    #[test]
    fn the_packs_lairs_stand_out_in_three_directions() {
        use super::underbrush::*;
        let m = Map::underbrush();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        let mut angles = Vec::new();
        for (p, fp) in underbrush_lairs() {
            assert!(m.can_place(p.0, p.1, fp.0, fp.1, Place::Anywhere), "the lair's site at {p:?}");
            let c = (p.0 + fp.0 / 2, p.1 + fp.1 / 2);
            let (dx, dy) = ((c.0 - hall.0) as f64, (c.1 - hall.1) as f64);
            assert!((25..=35).contains(&dist(c, hall)), "{p:?} is {} from the Hall", dist(c, hall));
            assert!((25.0..=35.0).contains(&dx.hypot(dy)), "{p:?} is {:.1} from the Hall as the crow flies", dx.hypot(dy));
            angles.push((p, dy.atan2(dx).to_degrees()));
            assert!(ring(p, fp, 1).iter().any(|q| m.at(q.0, q.1) == Tile::Path), "no path ends at {p:?}");
        }
        for (i, &(p, a)) in angles.iter().enumerate() {
            for &(q, b) in &angles[i + 1..] {
                let d = (a - b).abs() % 360.0;
                let d = d.min(360.0 - d);
                assert!(d > 60.0, "{p:?} and {q:?} are only {d:.0} degrees apart");
            }
        }
        // What grows within 8 squares of a lair, past the square round it.
        let round = |p: (i32, i32), fp: (i32, i32), f: &dyn Fn(i32, i32) -> bool| {
            let c = (p.0 + fp.0 / 2, p.1 + fp.1 / 2);
            let sq: Vec<(i32, i32)> = (c.1 - 8..=c.1 + 8).flat_map(|y| (c.0 - 8..=c.0 + 8).map(move |x| (x, y))).filter(|&(x, y)| on_map(x, y) && dist((x, y), c) > 2).collect();
            sq.iter().filter(|q| f(q.0, q.1)).count() * 100 / sq.len()
        };
        let treed = |x: i32, y: i32| matches!(m.deco[idx(x, y)], Some(Deco::Tree | Deco::BigTree));
        let rook = round(ROOKERY, (3, 3), &treed);
        assert!(rook >= 60, "trees round the Rookery: {rook}%");
        for (p, fp) in [(WALLOW, (4, 3)), (WISP_RING, (3, 3))] {
            assert!(round(p, fp, &treed) < rook, "the brush round {p:?} is as thick as the Rookery's");
        }
        for y in WALLOW.1..WALLOW.1 + 3 {
            for x in WALLOW.0..WALLOW.0 + 4 {
                assert_eq!(m.at(x, y), Tile::Mud, "the Wallow's site at {:?}", (x, y));
            }
            assert_eq!(m.at(WALLOW.0 + 5, y), Tile::Deep, "the Wallow's bank at row {y}");
        }
        let wet = round(WISP_RING, (3, 3), &|x, y| matches!(m.at(x, y), Tile::Mud | Tile::Reeds | Tile::Water));
        assert!(wet >= 70, "the wisps' hollow is {wet}% mud, reeds and water");
        assert!(round(WISP_RING, (3, 3), &|x, y| m.at(x, y) == Tile::Water) > 0, "pools in the wisps' hollow");
    }

    /// The guided start's perch: a square of the Rookery's path 11 to 13 from the Hall's middle,
    /// on the way a walker takes to the Rookery, explored from the start and in sight of the start
    /// buildings (each sees 5 squares and half its width round its middle, as the fog does).
    #[test]
    fn the_perch_is_on_the_rookerys_path_in_sight_of_the_hold() {
        use super::underbrush::*;
        let mut m = Map::underbrush();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        assert!((11..=13).contains(&dist(PERCH, hall)), "the perch is {} from the Hall", dist(PERCH, hall));
        assert_eq!(m.at(PERCH.0, PERCH.1), Tile::Path);
        assert!(!m.blocks_walk(PERCH.0, PERCH.1));
        assert!(dist(PERCH, ROOKERY) < dist(hall, ROOKERY), "the perch is toward the Rookery");
        let route = m.find_path((HALL.0 + 4, HALL.1 + 1), ROOKERY, 2, false, 6000).expect("a path");
        assert!(route.iter().any(|q| dist(*q, PERCH) <= 1), "the way to the Rookery passes the perch: {route:?}");
        assert!(m.explored[idx(PERCH.0, PERCH.1)], "the perch starts explored");
        for (p, fp) in [(HALL, (4, 3)), (STAR_POND, (3, 3)), (CHORUS_LOG, (3, 2)), (BURROW, (2, 2)), (TWIG_LOFT, (2, 2)), (TOAD_HALL, (3, 2))] {
            m.reveal((p.0 + fp.0 / 2, p.1 + fp.1 / 2), 5 + fp.0 / 2);
        }
        assert!(m.visible[idx(PERCH.0, PERCH.1)], "the Hold can't see the perch");
    }

    /// The Underbrush's five wild patches, fewer than the bog's: two fern glades, a morel log, an
    /// ironcap rock and a puffball hollow, each on open damp ground in its glade, 15 to 40 squares
    /// from the Hall and well away from the lairs. The map is damp but for its paths.
    #[test]
    fn the_underbrush_has_its_wild_patches_and_is_damp() {
        use super::underbrush::*;
        let m = Map::underbrush();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        assert_eq!(m.wild.len(), 5);
        for (k, want) in [(SpotKind::Fern, 2), (SpotKind::Red, 1), (SpotKind::White, 1), (SpotKind::Puff, 1)] {
            assert_eq!(m.wild.iter().filter(|p| p.0 == k).count(), want, "{k:?} patches");
        }
        for (k, sq) in &m.wild {
            assert_eq!(sq.len(), wild_size(*k), "a {k:?} patch has {} spots", sq.len());
            for &(x, y) in sq {
                assert!(matches!(m.at(x, y), Tile::Moss | Tile::Fern) && m.damp(x, y), "{k:?} at {:?}", (x, y));
                assert!(m.deco[idx(x, y)].is_none(), "{k:?} at {:?} is under {:?}", (x, y), m.deco[idx(x, y)]);
                assert!((15..=40).contains(&dist((x, y), hall)), "{k:?} at {:?}", (x, y));
                for (p, fp) in underbrush_lairs() {
                    let near = (x.clamp(p.0, p.0 + fp.0 - 1), y.clamp(p.1, p.1 + fp.1 - 1));
                    assert!(dist((x, y), near) > 10, "{k:?} at {:?} is by the lair at {p:?}", (x, y));
                }
            }
        }
        let damp = (0..MW).flat_map(|x| (0..MH).map(move |y| (x, y))).filter(|&(x, y)| m.damp(x, y)).count();
        assert!(damp * 100 >= (MW * MH) as usize * 95, "damp squares: {damp}");
    }

    /// Document 10's thicket: most of the brush is trees, with reeds and mud between, so a walker
    /// keeps to the paths. Out past the clearing, every lair's way stays within a square of a
    /// path; turned to reed beds, the paths and their verges make each walk longer, so no lane
    /// through the brush is as quick.
    #[test]
    fn the_underbrush_paths_lead_through_the_thicket() {
        use super::underbrush::*;
        let m = Map::underbrush();
        let hall = (HALL.0 + 2, HALL.1 + 1);
        let from = (HALL.0 + 4, HALL.1 + 1);
        let by_path = |m: &Map, x: i32, y: i32| (-1..=1).any(|dy| (-1..=1).any(|dx| m.at(x + dx, y + dy) == Tile::Path));
        // The brush: outside the clearing and the glades, off the paths' verges, on open ground.
        let (mut brush, mut treed, mut slow) = (0, 0, 0);
        for y in 0..MH {
            for x in 0..MW {
                let (c, r) = CLEARING;
                if oval(x, y, c, (r.0 + 1, r.1 + 1), 0, 0) || WILD.iter().any(|w| dist(w.1, (x, y)) <= 4) || by_path(&m, x, y) {
                    continue;
                }
                if !matches!(m.at(x, y), Tile::Moss | Tile::Fern | Tile::Reeds | Tile::Mud) {
                    continue;
                }
                let tree = matches!(m.deco[idx(x, y)], Some(Deco::Tree | Deco::BigTree));
                brush += 1;
                treed += tree as usize;
                slow += (tree || matches!(m.at(x, y), Tile::Reeds | Tile::Mud)) as usize;
            }
        }
        assert!(treed * 100 >= brush * 40, "trees in the brush: {treed} of {brush}");
        assert!(slow * 100 >= brush * 70, "trees, reeds and mud in the brush: {slow} of {brush}");
        let cost = |m: &Map, route: &[(i32, i32)]| route.iter().map(|q| m.step_cost(q.0, q.1)).sum::<i32>();
        let mut reedy = Map::underbrush();
        for y in 0..MH {
            for x in 0..MW {
                if dist((x, y), hall) > 13 && by_path(&m, x, y) && !m.blocks_walk(x, y) && !matches!(m.at(x, y), Tile::Water | Tile::Deep) {
                    reedy.t[idx(x, y)] = Tile::Reeds;
                }
            }
        }
        for (p, fp) in underbrush_lairs() {
            let c = (p.0 + fp.0 / 2, p.1 + fp.1 / 2);
            let route = m.find_path(from, p, 2, false, 60000).expect("a path");
            let out: Vec<(i32, i32)> = route.iter().copied().filter(|q| dist(*q, hall) > 13).collect();
            let kept = out.iter().filter(|q| by_path(&m, q.0, q.1) || dist(**q, c) <= 3).count();
            assert!(kept * 10 >= out.len() * 9, "the way to {p:?} leaves its path: {route:?}");
            let reeds = reedy.find_path(from, p, 2, false, 60000).expect("a path");
            assert!(dist(*reeds.last().unwrap(), p) <= 2, "{p:?} only by its path");
            assert!(cost(&reedy, &reeds) > cost(&m, &route), "a lane through the brush to {p:?} is as quick as its path");
        }
    }

    #[test]
    fn the_ridge_is_dry_and_the_underbrush_damp() {
        let m = Map::new();
        assert!(!m.damp(places::RIDGE.0, 5));
        assert!(m.damp(places::HALL.0 - 2, places::HALL.1));
    }

    /// Document 07's wild patches: each map has three fern glades of five, two morel logs of
    /// three, two ironcap rocks, a fairy ring and a puffball hollow of two, every spot on open
    /// damp ground that's free once the scenario has set up, the spots close together, 15 to 45
    /// squares from the Hall and more than 6 from any lair. A log lies by the morels and a stone
    /// by the ironcaps.
    #[test]
    fn every_wild_patch_has_its_full_count_of_spots() {
        use crate::world::{Scen, World};
        for scen in [Scen::Hollow, Scen::Starfall] {
            let w = World::new_in(1, scen);
            let m = &w.map;
            let hall = w.hall().map(|h| w.b(h).centre()).unwrap();
            let want = [(SpotKind::Fern, 3, 5), (SpotKind::Red, 2, 3), (SpotKind::White, 2, 2), (SpotKind::Hybrid, 1, 2), (SpotKind::Puff, 1, 2)];
            assert_eq!(m.wild.len(), 9, "{scen:?}: {} patches", m.wild.len());
            for (k, count, size) in want {
                let patches: Vec<&Vec<(i32, i32)>> = m.wild.iter().filter(|p| p.0 == k).map(|p| &p.1).collect();
                assert_eq!(patches.len(), count, "{scen:?}: {k:?} patches");
                for sq in patches {
                    assert_eq!(sq.len(), size, "{scen:?}: a {k:?} patch has {} spots", sq.len());
                    for &(x, y) in sq {
                        assert!(!m.blocks_walk(x, y), "{scen:?}: {k:?} at {:?} can't be walked to", (x, y));
                        assert!(m.damp(x, y), "{scen:?}: {k:?} at {:?} is dry", (x, y));
                        assert!(!matches!(m.at(x, y), Tile::Water | Tile::Deep), "{scen:?}: {k:?} at {:?} is in water", (x, y));
                        assert!(w.bld_at((x, y)).is_none(), "{scen:?}: {k:?} at {:?} is under a building", (x, y));
                        let d = dist((x, y), hall);
                        assert!((15..=45).contains(&d), "{scen:?}: {k:?} at {:?} is {d} from the Hall", (x, y));
                        for b in w.bs.iter().filter(|b| b.team != Team::Hold) {
                            assert!(b.dist_to((x, y)) > 6, "{scen:?}: {k:?} at {:?} is by the {:?}", (x, y), b.kind);
                        }
                        let others = m.wild.iter().flat_map(|p| p.1.iter()).filter(|q| **q == (x, y)).count();
                        assert_eq!(others, 1, "{scen:?}: two patches share {:?}", (x, y));
                    }
                    let (x0, x1) = (sq.iter().map(|p| p.0).min().unwrap(), sq.iter().map(|p| p.0).max().unwrap());
                    let (y0, y1) = (sq.iter().map(|p| p.1).min().unwrap(), sq.iter().map(|p| p.1).max().unwrap());
                    assert!(x1 - x0 <= 2 && y1 - y0 <= 2, "{scen:?}: a {k:?} patch is spread out: {sq:?}");
                    let beside = |d: Deco| sq.iter().any(|p| (-1..=1).any(|dy| (-1..=1).any(|dx| on_map(p.0 + dx, p.1 + dy) && m.deco[idx(p.0 + dx, p.1 + dy)] == Some(d))));
                    match k {
                        SpotKind::Red => assert!(beside(Deco::Log), "{scen:?}: no log by the morels at {sq:?}"),
                        SpotKind::White => assert!(beside(Deco::Stone), "{scen:?}: no stone by the ironcaps at {sq:?}"),
                        _ => {}
                    }
                }
            }
        }
    }
}
