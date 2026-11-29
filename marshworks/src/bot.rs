//! A scripted magistrate for testing: lays out a town in a fixed order as renown allows, and sets
//! the market selling what the town makes.
use crate::defs::*;
use crate::world::World;

pub struct Bot {
    pub order: Vec<&'static str>,
    pub next: usize,
    pub cooldown: u32,
}

impl Default for Bot {
    fn default() -> Self {
        Self::new()
    }
}

impl Bot {
    pub fn new() -> Bot {
        Bot {
            order: vec![
                "bin", "grove", "spinnery", "field", "loom_house", "hut", "kiln", "fibre_field", "indigo_house",
                "dye_house", "threshing_floor", "hut", "tile_kiln", "carpenter", "house", "smelter", "smithy",
            ],
            next: 0,
            cooldown: 0,
        }
    }

    /// The nearest place to the hall where a site fits, leaving a gap round it.
    pub fn spot(w: &World, def: usize) -> Option<(i32, i32)> {
        let (sx, sy) = w.land.start;
        let d = &SITES[def];
        for r in 4..40i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (x, y) = (sx + dx, sy + dy);
                    // a margin: the footprint plus a ring must be clear
                    let ok = (y - 1..y + d.h + 2).all(|b| (x - 1..x + d.w + 1).all(|a| w.site_of(a, b).is_none() && crate::map::inside(a, b)));
                    if ok && w.can_place(def, x, y) {
                        return Some((x, y));
                    }
                }
            }
        }
        None
    }

    pub fn step(&mut self, w: &mut World) {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return;
        }
        self.cooldown = 150;
        // keep at most two plans going at once
        let plans = w.sites.iter().filter(|s| !s.built && !s.dead).count();
        if plans >= 2 || self.next >= self.order.len() {
            return;
        }
        let def = site(self.order[self.next]);
        let cost = SITES[def].renown as i64;
        if w.renown < cost + 50 {
            return;
        }
        if let Some((x, y)) = Self::spot(w, def) {
            w.renown -= cost;
            w.add_site(def, x, y, false);
            self.next += 1;
        } else {
            self.next += 1;
        }
    }
}
