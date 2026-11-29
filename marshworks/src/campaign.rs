//! The magistrate's commissions: chapters from the Court, each with a little story, two or three
//! goals measured from the town itself, a reward, the building tabs it opens and the rank it brings.
//! They lead from the first grove to the seven Works of Heaven.

use crate::defs::*;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Have a built site of this kind.
    Build(&'static str),
    /// Make this many of a good (in all).
    Make(&'static str, u32),
    /// Meals in the granary.
    Meals(i32),
    /// Folk living in town.
    Folk(usize),
    /// Newcomers hired at the hall.
    Hire(u32),
    /// Goods sold at the market.
    Sell(u32),
    /// Works of Heaven complete.
    Works(usize),
}

pub struct Chapter {
    pub title: &'static str,
    pub story: [&'static str; 2],
    pub goals: &'static [Goal],
    pub reward: i64,
    /// Build tabs this chapter opens when it begins.
    pub opens: &'static [usize],
    pub rank: &'static str,
}

/// Tabs open from the start: town, land, wood and stone, food, ways.
pub const OPEN_AT_START: [usize; 5] = [0, 1, 2, 4, 7];

pub const CHAPTERS: [Chapter; 9] = [
    Chapter {
        title: "THE MARSH",
        story: ["YOUR FOLK MUST EAT BEFORE WINTER.", "A GROVE GIVES PLUMS AND STICKS. A DRY FIELD GROWS PUMPKINS."],
        goals: &[Goal::Build("grove"), Goal::Build("field"), Goal::Meals(30)],
        reward: 150,
        opens: &[],
        rank: "COUNTY MAGISTRATE",
    },
    Chapter {
        title: "HANDS AND TOOLS",
        story: ["ALMOST EVERYTHING IS BUILT OF PLANKS.", "HIRE MORE HANDS AT THE HALL AND OPEN A CARPENTER'S YARD."],
        goals: &[Goal::Hire(1), Goal::Build("carpenter"), Goal::Make("planks", 6)],
        reward: 250,
        opens: &[],
        rank: "COUNTY MAGISTRATE",
    },
    Chapter {
        title: "THREAD AND CLOTH",
        story: ["THE COURT WEARS SILK. YOUR TOWN BEGINS WITH HEMP.", "HEMP STALKS BECOME FIBRE, FIBRE THREAD, THREAD CLOTH."],
        goals: &[Goal::Build("fibre_field"), Goal::Build("hemp_house"), Goal::Make("fabric", 2)],
        reward: 300,
        opens: &[3],
        rank: "SUB-PREFECT",
    },
    Chapter {
        title: "FIRE AND CLAY",
        story: ["REED HUTS LEAK. YOUR FOLK WANT TILED ROOFS.", "A TILE KILN FIRES CLAY FROM THE RIVERBANK INTO TILES AND BRICKS."],
        goals: &[Goal::Build("tile_kiln"), Goal::Make("clay_tiles", 4), Goal::Build("house")],
        reward: 400,
        opens: &[5],
        rank: "SUB-PREFECT",
    },
    Chapter {
        title: "THE MARKET",
        story: ["RENOWN PAYS FOR EVERY PLAN AND EVERY HAND.", "AT THE MARKET, CLICK A GOOD TO SELL IT. ORDER MORE AT ITS WORKSHOP."],
        goals: &[Goal::Sell(15), Goal::Folk(12)],
        reward: 400,
        opens: &[],
        rank: "PREFECT",
    },
    Chapter {
        title: "BRONZE AND FIRE",
        story: ["THE GREAT WORKS ARE CAST IN METAL.", "A SMELTER TURNS ORE FROM THE HILLS INTO INGOTS."],
        goals: &[Goal::Build("smelter"), Goal::Make("copper_ingot", 2), Goal::Build("temple")],
        reward: 500,
        opens: &[6],
        rank: "PREFECT",
    },
    Chapter {
        title: "THE FIRST WORK OF HEAVEN",
        story: ["EACH PLINTH WAITS FOR ONE GREAT WORK.", "THE TEMPLE WANTS A BELL CAST AT A FOUNDRY. CLICK THE STAR TO SEE THEM ALL."],
        goals: &[Goal::Works(1)],
        reward: 1000,
        opens: &[],
        rank: "CIRCUIT INTENDANT",
    },
    Chapter {
        title: "WORKS OF HEAVEN",
        story: ["THE COURT IS WATCHING YOUR MARSH.", "FINISH FOUR OF THE SEVEN WORKS."],
        goals: &[Goal::Works(4)],
        reward: 2000,
        opens: &[],
        rank: "PROVINCIAL JUDGE",
    },
    Chapter {
        title: "THE PREFECTURE OF HEAVEN",
        story: ["ALL SEVEN WORKS, AND THE MARSH IS HEAVEN'S OWN.", "THEN THE EMPEROR HIMSELF WILL KNOW YOUR NAME."],
        goals: &[Goal::Works(7)],
        reward: 0,
        opens: &[],
        rank: "GOVERNOR",
    },
];

pub fn meals(w: &World) -> i32 {
    w.sites.iter().filter(|s| !s.dead && s.d().accepts == "food").flat_map(|s| s.store.iter()).map(|i| i.def().food as i32).sum()
}

/// (have, need) for a goal.
pub fn progress(w: &World, g: Goal) -> (i64, i64) {
    match g {
        Goal::Build(id) => {
            let built = w.sites.iter().any(|s| !s.dead && s.built && s.d().id == id && !s.d().start);
            (built as i64, 1)
        }
        Goal::Make(id, n) => (w.made[good(id) as usize] as i64, n as i64),
        Goal::Meals(n) => (meals(w) as i64, n as i64),
        Goal::Folk(n) => (w.folk.iter().filter(|f| !f.gone).count() as i64, n as i64),
        Goal::Hire(n) => (w.hired as i64, n as i64),
        Goal::Sell(n) => (w.stats.sold as i64, n as i64),
        Goal::Works(n) => (w.works_done() as i64, n as i64),
    }
}

pub fn done(w: &World, g: Goal) -> bool {
    let (h, n) = progress(w, g);
    h >= n
}

pub fn text(g: Goal) -> String {
    match g {
        Goal::Build(id) => format!("BUILD A {}", SITES[site(id)].label.to_uppercase()),
        Goal::Make(id, n) => format!("MAKE {} {}", n, GOODS[good(id) as usize].name.to_uppercase()),
        Goal::Meals(n) => format!("{n} MEALS IN THE GRANARY"),
        Goal::Folk(n) => format!("{n} FOLK IN TOWN"),
        Goal::Hire(n) => format!("HIRE {n} NEWCOMER{}", if n > 1 { "S" } else { "" }),
        Goal::Sell(n) => format!("SELL {n} GOODS"),
        Goal::Works(n) => format!("FINISH {n} WORK{} OF HEAVEN", if n > 1 { "S" } else { "" }),
    }
}

/// The kind of building that makes or grows a good (None if it's only found wild).
pub fn producer_of(g: u16) -> Option<&'static str> {
    SITES.iter().find(|s| s.recipes.contains(&g) && !s.start && s.kind != SiteKind::Plinth).or_else(|| SITES.iter().find(|s| s.recipes.contains(&g))).map(|s| s.id)
}

/// The tab a site is built from.
pub fn tab_of(id: &str) -> Option<usize> {
    crate::game::TABS.iter().position(|(_, list)| list.contains(&id))
}

/// The chapter that opens a tab (0 if open from the start).
pub fn tab_chapter(t: usize) -> usize {
    if OPEN_AT_START.contains(&t) {
        return 0;
    }
    CHAPTERS.iter().position(|c| c.opens.contains(&t)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::Bot;
    use crate::sim::{self, Board};

    /// Chapter 3's chain: a hemp house pinned to fabric makes its own fibre and thread first, and
    /// gets its loom from the carpenter's yard.
    #[test]
    fn a_pinned_hemp_house_makes_fabric() {
        let mut w = World::new(3);
        for id in ["carpenter", "fibre_field", "hemp_house"] {
            let d = site(id);
            let (x, y) = Bot::spot(&w, d).expect("room");
            w.add_site(d, x, y, true);
        }
        let h = w.sites.iter().position(|s| s.d().id == "hemp_house").unwrap();
        w.sites[h].pin = Some(good("fabric"));
        w.sites[h].order_left = 6;
        let mut b = Board::default();
        for _ in 0..(TPS * 60 * 25) {
            sim::tick(&mut w, &mut b);
            if w.made[good("fabric") as usize] >= 2 {
                break;
            }
        }
        let hs = &w.sites[h];
        let f = w.sites.iter().find(|s| s.d().id == "fibre_field").unwrap();
        assert!(w.made[good("fabric") as usize] >= 2, "fabric made: {}, thread {}, bast {} hemp {}; hemp house cur {:?} hopper {:?} tools {:?} waiting {}; field crop {} growth {:?}; demand {:?}",
            w.made[good("fabric") as usize], w.made[good("thread") as usize], w.made[good("bast_fiber") as usize], w.made[good("hemp_stalks") as usize],
            hs.current.map(|g| GOODS[g as usize].id), hs.hopper.iter().map(|x| x.as_ref().map(|i| GOODS[i.g as usize].id)).collect::<Vec<_>>(), hs.tools.iter().map(|i| GOODS[i.g as usize].id).collect::<Vec<_>>(),
            if hs.waiting == crate::defs::NO_GOOD { "-" } else { GOODS[hs.waiting as usize].id }, GOODS[f.crop as usize].id, f.plants.iter().map(|p| p.growth).take(3).collect::<Vec<_>>(),
            b.demand.iter().take(6).map(|(r, p, _)| format!("{:?}:{}", r, p)).collect::<Vec<_>>());
    }

    fn pinned_chain(seed: u64, sites: &[&str], at: &str, pin: &str, n: u32, minutes: u32) -> (u32, String) {
        let mut w = World::new(seed);
        for id in sites {
            let d = site(id);
            let (x, y) = Bot::spot(&w, d).expect("room");
            w.add_site(d, x, y, true);
        }
        let h = w.sites.iter().position(|s| s.d().id == at).unwrap();
        w.sites[h].pin = Some(good(pin));
        w.sites[h].order_left = 6;
        let mut b = Board::default();
        for _ in 0..(TPS * 60 * minutes) {
            sim::tick(&mut w, &mut b);
            if w.made[good(pin) as usize] >= n {
                break;
            }
        }
        let hs = &w.sites[h];
        let folk: Vec<String> = w.folk.iter().filter(|f| !f.gone).map(|f| format!("{}:{}:{}", f.job, f.fed, f.asleep)).collect();
        let info = format!("cur {:?} hopper {:?} tools {:?} waiting {} demand {:?} blocked {:?}",
            hs.current.map(|g| GOODS[g as usize].id), hs.hopper.iter().map(|x| x.as_ref().map(|i| GOODS[i.g as usize].id)).collect::<Vec<_>>(),
            hs.tools.iter().map(|i| GOODS[i.g as usize].id).collect::<Vec<_>>(),
            if hs.waiting == NO_GOOD { "-" } else { GOODS[hs.waiting as usize].id },
            b.demand.iter().take(6).map(|(r, p, _)| format!("{}:{}", GOODS.get(r.icon_good() as usize).map(|g| g.id).unwrap_or("?"), p)).collect::<Vec<_>>(),
            b.blocked.iter().map(|(r, _)| GOODS.get(r.icon_good() as usize).map(|g| g.id).unwrap_or("?")).collect::<Vec<_>>());
        let info = info.replacen("{}", "", 0);
        let info = format!("{} | t {} lost {} folk {:?} jobs {:?}", info, w.t, w.lost, folk, b.jobs.iter().map(|j| (j.who, format!("{:?}", j.key))).take(8).collect::<Vec<_>>());
        (w.made[good(pin) as usize], info)
    }

    /// Chapter 4: a tile kiln pinned to tiles, its bow and cylinder from the carpenter's yard.
    #[test]
    fn a_pinned_tile_kiln_makes_tiles() {
        let (n, info) = pinned_chain(3, &["carpenter", "tile_kiln", "weavers_hut", "fibre_field", "hemp_house"], "tile_kiln", "clay_tiles", 4, 40);
        assert!(n >= 4, "tiles {n}: {info}");
    }

    /// Chapter 6: a smelter pinned to copper, its ore dug with the town's pick and shovel.
    #[test]
    fn a_pinned_smelter_makes_copper() {
        let (n, info) = pinned_chain(3, &["carpenter", "smelter", "charcoal_mound"], "smelter", "copper_ingot", 2, 30);
        assert!(n >= 2, "copper {n}: {info}");
    }
}

#[test]
fn every_starting_good_is_laid_out() {
    for seed in 1..6 {
        let w = World::new(seed);
        let lying = w.ground.iter().flatten().count();
        assert_eq!(lying, START_GOODS.len(), "seed {seed}");
    }
}
