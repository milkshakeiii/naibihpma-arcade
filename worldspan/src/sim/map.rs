//! The Between: a symmetric map of islets in the void. Player 0's home is on the left, player 1's
//! on the right, and the map is the same under a half turn, so neither side has better ground.

use crate::rng::Rng;

pub const MAP_W: i32 = 92;
pub const MAP_H: i32 = 56;

pub fn idx(x: i32, y: i32) -> usize {
    (y * MAP_W + x) as usize
}

pub fn inb(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MAP_W && y < MAP_H
}

/// The tile a half turn away.
pub fn mirror(x: i32, y: i32) -> (i32, i32) {
    (MAP_W - 1 - x, MAP_H - 1 - y)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Islet {
    pub tiles: Vec<(i32, i32)>,
    /// Some(player) for a home island.
    pub home: Option<u8>,
    pub well: Option<(i32, i32)>,
    pub well_light: i32,
    /// Distance of its centre from the map's centre, in tiles (for picking new Wells).
    pub mid: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// Islet index per tile, or -1 for void.
    pub ground: Vec<i16>,
    pub islets: Vec<Islet>,
    /// The two Cores' top-left tiles.
    pub cores: [(i32, i32); 2],
    pub seed: u64,
}

impl Map {
    pub fn islet_at(&self, x: i32, y: i32) -> Option<usize> {
        if !inb(x, y) {
            return None;
        }
        let g = self.ground[idx(x, y)];
        (g >= 0).then_some(g as usize)
    }

    pub fn is_land(&self, x: i32, y: i32) -> bool {
        self.islet_at(x, y).is_some()
    }

    pub fn generate(seed: u64) -> Map {
        let mut rng = Rng::new(seed.wrapping_mul(7919) ^ 0xA5A5);
        let mut ground = vec![-1i16; (MAP_W * MAP_H) as usize];
        let mut islets: Vec<Islet> = vec![];
        let add = |ground: &mut Vec<i16>, islets: &mut Vec<Islet>, tiles: Vec<(i32, i32)>, home: Option<u8>| {
            let id = islets.len() as i16;
            for &(x, y) in &tiles {
                ground[idx(x, y)] = id;
            }
            let (sx, sy) = tiles.iter().fold((0, 0), |a, t| (a.0 + t.0, a.1 + t.1));
            let n = tiles.len() as i32;
            let (cx, cy) = (sx / n, sy / n);
            let mid = (((2 * cx - MAP_W + 1).pow(2) + (2 * cy - MAP_H + 1).pow(2)) as f64).sqrt() as i32 / 2;
            islets.push(Islet {
                tiles,
                home,
                well: None,
                well_light: 0,
                mid,
            });
        };

        // Home islands: a lumpy blob around the Core.
        let home_c = (10, 27);
        let mut home = vec![];
        for y in home_c.1 - 7..=home_c.1 + 8 {
            for x in home_c.0 - 7..=home_c.0 + 8 {
                let (dx, dy) = (2 * x - (2 * home_c.0 + 1), 2 * y - (2 * home_c.1 + 1));
                let wob = ((x * 7 + y * 13) % 5) as i32;
                if dx * dx * 10 + dy * dy * 13 <= 2200 + wob * 60 {
                    home.push((x, y));
                }
            }
        }
        let home1: Vec<_> = home.iter().map(|&(x, y)| mirror(x, y)).collect();
        add(&mut ground, &mut islets, home, Some(0));
        add(&mut ground, &mut islets, home1, Some(1));

        // The centre islet, symmetric by itself.
        let mut centre = vec![];
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let (dx, dy) = (2 * x - MAP_W + 1, 2 * y - MAP_H + 1);
                if dx * dx * 2 + dy * dy * 3 <= 150 {
                    centre.push((x, y));
                }
            }
        }
        add(&mut ground, &mut islets, centre, None);

        // Neutral islets in mirrored pairs.
        let mut tries = 0;
        let mut pairs = 0;
        while pairs < 8 && tries < 4000 {
            tries += 1;
            let cx = rng.range(20, MAP_W / 2 - 3);
            let cy = rng.range(3, MAP_H - 4);
            let rx = rng.range(2, 4);
            let ry = rng.range(1, 3);
            let mut tiles = vec![];
            for y in cy - ry - 1..=cy + ry + 1 {
                for x in cx - rx - 1..=cx + rx + 1 {
                    let (dx, dy) = (x - cx, y - cy);
                    let lump = rng.chance(1, 4) as i32;
                    if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry + lump * rx * ry {
                        tiles.push((x, y));
                    }
                }
            }
            if tiles.len() < 6 {
                continue;
            }
            let mirrored: Vec<_> = tiles.iter().map(|&(x, y)| mirror(x, y)).collect();
            let clear = |ts: &[(i32, i32)], g: &Vec<i16>| {
                ts.iter().all(|&(x, y)| {
                    x >= 2 && y >= 2 && x < MAP_W - 2 && y < MAP_H - 2 && {
                        let mut ok = true;
                        for yy in y - 4..=y + 4 {
                            for xx in x - 4..=x + 4 {
                                if inb(xx, yy) && g[idx(xx, yy)] >= 0 {
                                    ok = false;
                                }
                            }
                        }
                        ok
                    }
                })
            };
            if !clear(&tiles, &ground) || !clear(&mirrored, &ground) {
                continue;
            }
            // Keep the pair apart from each other too.
            if tiles.iter().any(|t| mirrored.iter().any(|m| (t.0 - m.0).abs() <= 4 && (t.1 - m.1).abs() <= 4)) {
                continue;
            }
            add(&mut ground, &mut islets, tiles, None);
            add(&mut ground, &mut islets, mirrored, None);
            pairs += 1;
        }

        let mut map = Map {
            ground,
            islets,
            cores: [(9, 26), (0, 0)],
            seed,
        };
        let c = map.cores[0];
        map.cores[1] = (MAP_W - c.0 - 3, MAP_H - c.1 - 3);

        // Wells: one on each home island, in front of the Core, on the centre islet, and on about
        // two in three of the neutral pairs (the rest wait for Wells to rise).
        let hw = (15, 27);
        map.set_well(0, hw);
        map.set_well(1, mirror(hw.0, hw.1));
        map.set_well(2, map.islet_centre(2));
        let mut k = 3;
        while k + 1 < map.islets.len() {
            if rng.chance(2, 3) {
                let c = map.islet_centre(k);
                map.set_well(k, c);
                map.set_well(k + 1, mirror(c.0, c.1));
            }
            k += 2;
        }
        map
    }

    pub fn islet_centre(&self, k: usize) -> (i32, i32) {
        let t = &self.islets[k].tiles;
        let (sx, sy) = t.iter().fold((0, 0), |a, p| (a.0 + p.0, a.1 + p.1));
        let c = (sx / t.len() as i32, sy / t.len() as i32);
        // The tile of the islet nearest its centre.
        *t.iter().min_by_key(|p| (p.0 - c.0).pow(2) + (p.1 - c.1).pow(2)).unwrap()
    }

    pub fn set_well(&mut self, k: usize, at: (i32, i32)) {
        debug_assert_eq!(self.islet_at(at.0, at.1), Some(k));
        self.islets[k].well = Some(at);
        self.islets[k].well_light = crate::data::WELL_LIGHT;
    }

    /// Raise a new pair of Wells on the dry islets nearest the middle. Returns where.
    pub fn raise_wells(&mut self) -> Vec<(i32, i32)> {
        let mut best: Option<usize> = None;
        for k in 2..self.islets.len() {
            let i = &self.islets[k];
            if i.home.is_none() && (i.well.is_none() || i.well_light <= 0) && (k == 2 || k % 2 == 1) {
                if best.map_or(true, |b| self.islets[b].mid > i.mid) {
                    best = Some(k);
                }
            }
        }
        let Some(k) = best else { return vec![] };
        let c = self.islet_centre(k);
        self.set_well(k, c);
        if k == 2 {
            return vec![c];
        }
        let m = mirror(c.0, c.1);
        let k2 = self.islet_at(m.0, m.1).unwrap();
        self.set_well(k2, m);
        vec![c, m]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_are_symmetric_and_cores_far_apart() {
        for seed in 0..20 {
            let m = Map::generate(seed);
            for y in 0..MAP_H {
                for x in 0..MAP_W {
                    let (mx, my) = mirror(x, y);
                    assert_eq!(m.is_land(x, y), m.is_land(mx, my), "seed {seed} at {x},{y}");
                }
            }
            let (a, b) = (m.cores[0], m.cores[1]);
            assert!((b.0 - a.0) >= 70);
            for p in 0..2 {
                let (cx, cy) = m.cores[p];
                for y in cy..cy + 3 {
                    for x in cx..cx + 3 {
                        assert_eq!(m.islets[m.islet_at(x, y).unwrap()].home, Some(p as u8));
                    }
                }
            }
            assert!(m.islets.len() >= 13, "seed {seed}: only {} islets", m.islets.len());
        }
    }
}
