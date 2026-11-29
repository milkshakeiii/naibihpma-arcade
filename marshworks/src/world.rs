//! The world's state and its physical rules: the land, the goods lying on it (one per tile), the
//! buildings with their pads, doors and output mats, plants and wild spots, the folk, the birds,
//! the clock and the treasury. Decisions (who does what) are in `ai.rs`.

use crate::defs::*;
use crate::econ::{self, Item};
use crate::map::{self, idx, inside, Land, Ter, Wild, MH, MW};
use crate::plan::{Grid, DIRS};
use crate::rng::Rng;
use crate::sprites::Pose;
use std::collections::VecDeque;

pub const OUTPUT_BUFFER: usize = 9;
pub const DISPENSE_TICKS: u32 = 4;
pub const START_RENOWN: i64 = 600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    None,
    Foot,
    In,
    Door,
    Out,
    Crop,
}

#[derive(Clone, Debug)]
pub struct Plant {
    pub growth: u32,
    pub pending: u8,
    pub worker: u32,
}

#[derive(Clone, Debug)]
pub struct Work {
    pub who: u32,
    pub left: u32,
    pub total: u32,
}

#[derive(Clone, Debug)]
pub struct Site {
    pub def: usize,
    pub x: i32,
    pub y: i32,
    pub built: bool,
    pub got: Vec<Option<Item>>,
    pub build_left: u32,
    /// The recipe the player pinned (None = make what's wanted).
    pub pin: Option<u16>,
    pub current: Option<u16>,
    pub hopper: Vec<Option<Item>>,
    pub tools: Vec<Item>,
    pub pending: VecDeque<Item>,
    pub job: Option<Work>,
    pub store: Vec<Item>,
    /// Item ids the bin is asked to set out on its chute, in order.
    pub outq: VecDeque<u32>,
    pub plants: Vec<Plant>,
    pub crop: u16,
    pub crop_pin: bool,
    pub sell: Vec<u16>,
    pub works: Vec<Item>,
    pub q: f32,
    pub keeper: u32,
    pub made: u32,
    pub dead: bool,
    /// Ticks since this site last made or received something (for the "idle" look).
    pub idle: u32,
    /// The last thing it couldn't do, for its icon bubble: a good it waits for.
    pub waiting: u16,
    /// A purse the player set: renown paid to whoever works here next.
    pub purse: i64,
    /// How many more of the pinned recipe are ordered; the pin lifts when they're made.
    pub order_left: u32,
    /// A recipe it gave up on (its inputs never came), and until when.
    pub skip: u16,
    pub skip_until: u32,
}

impl Site {
    pub fn d(&self) -> &'static SiteDef {
        &SITES[self.def]
    }
}

pub struct Tiles {
    pub ins: Vec<(i32, i32)>,
    pub door: Option<(i32, i32)>,
    pub out: Option<(i32, i32)>,
}

/// Where a site's pads, door and mat are, for a site of kind `d` at (x, y).
pub fn site_tiles(d: &SiteDef, x: i32, y: i32) -> Tiles {
    let fy = y + d.h;
    if d.w == 1 && d.h == 1 {
        return match d.kind {
            SiteKind::Tower => Tiles { ins: vec![], door: Some((x, y + 1)), out: None },
            _ => Tiles { ins: vec![], door: None, out: None },
        };
    }
    match d.kind {
        SiteKind::Work => {
            let mut ins = vec![(x, fy)];
            if d.w >= 4 {
                ins.push((x + 3, fy));
            }
            Tiles { ins, door: Some((x + 1, fy)), out: Some((x + 2, fy)) }
        }
        SiteKind::Field => Tiles { ins: vec![(x, fy)], door: Some((x + 1, fy)), out: Some((x + 2, fy)) },
        SiteKind::Store => Tiles { ins: vec![(x, fy)], door: None, out: Some((x + 1, fy)) },
        SiteKind::Hall => Tiles { ins: vec![(x, fy)], door: Some((x + 1, fy)), out: Some((x + 2, fy)) },
        _ => Tiles { ins: vec![(x, fy)], door: Some((x + 1, fy)), out: None },
    }
}

#[derive(Clone, Debug)]
pub enum Step {
    Walk(Vec<(i32, i32)>),
    /// Push or pull the good at `from` one tile in `dir`, standing where the plan said.
    Shove { stand: (i32, i32), dir: usize, pull: bool },
    /// Work at the site's door (craft or build) until the site's job ends.
    Work(usize),
    Gather,
    Wait(u32),
}

#[derive(Clone, Debug)]
pub struct Folk {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub fx: i32,
    pub fy: i32,
    pub anim: u32,
    pub anim_total: u32,
    pub face: usize,
    pub pose: Pose,
    pub stats: [i32; 6],
    pub skills: econ::Skills,
    pub hands: Vec<Item>,
    pub job: u32,
    pub steps: VecDeque<Step>,
    pub blocked: u32,
    /// Meals eaten minus meals owed; below zero is hungry.
    pub fed: i32,
    pub hungry_days: u32,
    pub home: Option<usize>,
    pub homeless_nights: u32,
    pub asleep: bool,
    pub earned: f32,
    /// What it's thinking, shown as an icon bubble: Some(good) waiting for a good, or an icon code.
    pub bubble: Bubble,
    pub bubble_t: u32,
    pub leaving: bool,
    pub gone: bool,
    pub joined_day: u32,
    pub cheer: u32,
    pub guard: Option<usize>,
    pub gear: Vec<u8>,
    pub idle_t: u32,
    pub mood: i32,
    /// A good heaved onto its back (when no push can move it).
    pub carry: Option<Item>,
    /// Ticks before it takes another job (after one failed), and that job's id.
    pub cooldown: u32,
    pub last_failed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bubble {
    None,
    Wants(u16),
    Hungry,
    Sleepy,
    Homeless,
    Stuck,
    Happy,
    Tool(u16),
    Leaving,
    Heron,
    Music,
}

#[derive(Clone, Debug)]
pub struct Bird {
    pub crow: bool,
    pub x: i32,
    pub y: i32,
    pub tx: i32,
    pub ty: i32,
    pub carrying: Option<Item>,
    pub landed: u32,
    pub gone: bool,
    pub scared: bool,
}

/// What the town has heard about lately (the news line and its jump-to).
#[derive(Clone, Debug)]
pub struct News {
    pub t: u32,
    pub icon: NewsIcon,
    pub good: u16,
    pub x: i32,
    pub y: i32,
    pub renown: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewsIcon {
    Made,
    Sold,
    Built,
    Joined,
    Left,
    Stolen,
    Flooded,
    Broke,
    Work,
    Upkeep,
    Tribute,
    Starving,
}

/// A floating effect drawn over the map: a rising icon, a puff of dust, a sparkle.
#[derive(Clone, Debug)]
pub struct Fx {
    pub x: i32,
    pub y: i32,
    pub t: u32,
    pub kind: FxKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxKind {
    Dust,
    Made(u16),
    Coin(i64),
    Sparkle,
    Splash,
    Thud,
    Feather,
}

pub struct World {
    pub land: Land,
    pub road: Vec<bool>,
    pub bridge: Vec<bool>,
    pub dike: Vec<bool>,
    pub flood: Vec<bool>,
    pub ground: Vec<Option<Item>>,
    pub site_at: Vec<u16>,
    pub role: Vec<Role>,
    pub wild_at: Vec<u16>,
    pub sites: Vec<Site>,
    pub folk: Vec<Folk>,
    pub birds: Vec<Bird>,
    pub t: u32,
    pub renown: i64,
    pub rng: Rng,
    pub next_id: u32,
    pub news: Vec<News>,
    pub fx: Vec<Fx>,
    /// Sound effects since the last frame, as bits.
    pub sfx: u32,
    /// Goods made at least once (the market's list and the discovery count).
    pub known: Vec<bool>,
    pub applicants: Vec<Folk>,
    pub lost: bool,
    pub won: bool,
    pub upkeep_paid: i64,
    pub earned_total: i64,
    pub hired: u32,
    /// The Court's tribute for this year: a good and how many, and how many are in.
    pub tribute: (u16, u8, u8),
    pub rank: i32,
    /// Goods sliding from one tile to the next (drawn between the two).
    pub slides: Vec<Slide>,
    /// Seasons in debt in a row.
    pub debt_seasons: u32,
    pub stats: Stats,
    /// Recent sales of each good at the market: each sale lowers its price, and it recovers.
    pub glut: Vec<f32>,
    /// Goods the town wants and can't come by (the board's blocked list, as goods).
    pub lacking: Vec<u16>,
    /// How many of each good have been made or gathered.
    pub made: Vec<u32>,
    /// Ground the town's folk can walk to from the hall (refreshed by the board).
    pub reach: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub made: u32,
    pub pushes: u32,
    pub sold: u32,
    pub stolen: u32,
    pub flooded: u32,
    pub left: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub x: i32,
    pub y: i32,
    pub fx: i32,
    pub fy: i32,
    pub left: u32,
    pub total: u32,
}

pub mod sfx {
    pub const CLICK: u32 = 1;
    pub const PUSH: u32 = 2;
    pub const MADE: u32 = 4;
    pub const SOLD: u32 = 8;
    pub const BUILT: u32 = 16;
    pub const JOINED: u32 = 32;
    pub const BLOCKED: u32 = 64;
    pub const HERON: u32 = 128;
    pub const FLOOD: u32 = 256;
    pub const GREAT: u32 = 512;
    pub const CANT: u32 = 1024;
    pub const GATHER: u32 = 2048;
    pub const LEFT: u32 = 4096;
    pub const WON: u32 = 8192;
    pub const BELL: u32 = 16384;
}

const NAMES_A: [&str; 24] = [
    "Pip", "Bo", "Mei", "Lan", "Wen", "Jun", "Hao", "Lin", "Fen", "Gu", "Shu", "Tao", "Yu", "Zhi", "Ru", "Ping",
    "Qiu", "Xun", "Ling", "Dou", "Bao", "Kui", "Hua", "Ming",
];
const NAMES_B: [&str; 16] = [
    "", "-li", "-er", "wa", "-zi", "lo", "-an", "mo", "-ya", "ko", "-po", "su", "-ji", "ta", "-mu", "ri",
];

impl World {
    pub fn new(seed: u64) -> World {
        let land = map::generate(seed);
        let n = (MW * MH) as usize;
        let mut w = World {
            road: vec![false; n],
            bridge: vec![false; n],
            dike: vec![false; n],
            flood: vec![false; n],
            ground: vec![None; n],
            site_at: vec![0; n],
            role: vec![Role::None; n],
            wild_at: vec![0; n],
            sites: Vec::new(),
            folk: Vec::new(),
            birds: Vec::new(),
            t: DAY_TICKS / 4,
            renown: START_RENOWN,
            rng: Rng::new(seed ^ 0x5eed),
            next_id: 1,
            news: Vec::new(),
            fx: Vec::new(),
            sfx: 0,
            known: vec![false; GOODS.len()],
            applicants: Vec::new(),
            lost: false,
            won: false,
            upkeep_paid: 0,
            earned_total: 0,
            hired: 0,
            tribute: (NO_GOOD, 0, 0),
            rank: 0,
            slides: Vec::new(),
            debt_seasons: 0,
            stats: Stats::default(),
            glut: vec![0.0; GOODS.len()],
            lacking: Vec::new(),
            made: vec![0; GOODS.len()],
            reach: vec![true; n],
            land,
        };
        for (i, wl) in w.land.wilds.iter().enumerate() {
            w.wild_at[idx(wl.x, wl.y)] = i as u16 + 1;
        }
        w.found_town();
        w
    }

    pub fn day(&self) -> u32 {
        self.t / DAY_TICKS
    }
    pub fn season(&self) -> Season {
        season_of_day(self.day())
    }
    /// 0 at noon .. 255 at midnight.
    pub fn darkness(&self) -> u8 {
        let f = (self.t % DAY_TICKS) as f32 / DAY_TICKS as f32; // 0 = dawn
        // day from 0.0 to 0.62, dusk to 0.72, night to 0.92, dawn to 1.0
        let d = if f < 0.05 {
            1.0 - f / 0.05
        } else if f < 0.62 {
            0.0
        } else if f < 0.72 {
            (f - 0.62) / 0.10
        } else if f < 0.95 {
            1.0
        } else {
            1.0 - (f - 0.95) / 0.05
        };
        let rain = if self.season() == Season::Rains { 40.0 } else { 0.0 };
        (d * 150.0 + rain).min(175.0) as u8
    }
    pub fn is_night(&self) -> bool {
        let f = (self.t % DAY_TICKS) as f32 / DAY_TICKS as f32;
        f >= 0.70
    }

    pub fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    // ---- tiles -----------------------------------------------------------------------------

    pub fn ter(&self, x: i32, y: i32) -> Ter {
        self.land.ter[idx(x, y)]
    }

    pub fn site_of(&self, x: i32, y: i32) -> Option<usize> {
        if !inside(x, y) {
            return None;
        }
        let s = self.site_at[idx(x, y)];
        (s > 0).then(|| s as usize - 1)
    }

    pub fn wild_of(&self, x: i32, y: i32) -> Option<usize> {
        if !inside(x, y) {
            return None;
        }
        let s = self.wild_at[idx(x, y)];
        (s > 0).then(|| s as usize - 1)
    }

    pub fn role_at(&self, x: i32, y: i32) -> Role {
        if !inside(x, y) {
            return Role::Foot;
        }
        self.role[idx(x, y)]
    }

    pub fn item(&self, x: i32, y: i32) -> Option<&Item> {
        if !inside(x, y) {
            return None;
        }
        self.ground[idx(x, y)].as_ref()
    }

    pub fn terrain_walk(&self, x: i32, y: i32) -> bool {
        if !inside(x, y) {
            return false;
        }
        let i = idx(x, y);
        self.bridge[i] || (self.land.ter[i].walk() && !(self.flood[i] && !self.dike[i] && false))
    }

    /// A creature could stand here (ignoring goods and other creatures).
    pub fn stand_ok(&self, x: i32, y: i32) -> bool {
        if !self.terrain_walk(x, y) {
            return false;
        }
        match self.role_at(x, y) {
            Role::Foot => false,
            _ => !self.dike[idx(x, y)],
        }
    }

    /// A good may lie here.
    pub fn floor_ok(&self, x: i32, y: i32) -> bool {
        if !self.terrain_walk(x, y) || self.wild_of(x, y).is_some() {
            return false;
        }
        let i = idx(x, y);
        if self.dike[i] {
            return false;
        }
        matches!(self.role[i], Role::None | Role::In | Role::Out)
    }

    pub fn folk_at(&self, x: i32, y: i32) -> bool {
        self.folk.iter().any(|f| !f.gone && f.x == x && f.y == y)
    }

    // ---- placing and taking goods ---------------------------------------------------------

    pub fn put(&mut self, x: i32, y: i32, it: Item) -> Result<(), Item> {
        if !inside(x, y) || !self.floor_ok(x, y) || self.ground[idx(x, y)].is_some() {
            return Err(it);
        }
        self.ground[idx(x, y)] = Some(it);
        Ok(())
    }

    pub fn take(&mut self, x: i32, y: i32) -> Option<Item> {
        if !inside(x, y) {
            return None;
        }
        self.ground[idx(x, y)].take()
    }

    /// Set a good down on the nearest free floor tile around (x, y), ring by ring.
    pub fn set_down(&mut self, x: i32, y: i32, it: Item) -> bool {
        let mut it = it;
        for r in 0..8i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (a, b) = (x + dx, y + dy);
                    if inside(a, b) && self.floor_ok(a, b) && self.ground[idx(a, b)].is_none() && self.role_at(a, b) == Role::None && !self.folk_at(a, b) {
                        self.ground[idx(a, b)] = Some(it);
                        return true;
                    }
                    let _ = &mut it;
                }
            }
        }
        false
    }

    // ---- sites -----------------------------------------------------------------------------

    /// A wild spot a building may be laid over (and clears): plants and trees, not stone, ore or clay.
    pub fn clearable(&self, x: i32, y: i32) -> bool {
        match self.wild_of(x, y) {
            None => true,
            Some(wi) => {
                let f = self.land.wilds[wi].feature;
                f.starts_with("wild_") || f.starts_with("tree_")
            }
        }
    }

    /// Can a site of kind `d` be laid out with its top-left at (x, y)? Its footprint and front row
    /// must be free (trees and plants are cleared), and every pad and mat must be reachable by
    /// pushing from open ground: two clear tiles in a line leading to it.
    pub fn can_place(&self, def: usize, x: i32, y: i32) -> bool {
        self.place_reason(def, x, y).is_none()
    }

    /// Why a site can't go here (None if it can).
    pub fn place_reason(&self, def: usize, x: i32, y: i32) -> Option<&'static str> {
        let d = &SITES[def];
        let tl = site_tiles(d, x, y);
        let in_plan = |a: i32, b: i32| a >= x && a < x + d.w && b >= y && b < y + d.h || tl.ins.contains(&(a, b)) || tl.door == Some((a, b)) || tl.out == Some((a, b));
        let foot_ok = |a: i32, b: i32| -> bool {
            if !inside(a, b) || self.site_of(a, b).is_some() || !self.clearable(a, b) || self.ground[idx(a, b)].is_some() {
                return false;
            }
            let t = self.ter(a, b);
            match d.kind {
                SiteKind::Bridge => matches!(t, Ter::Water | Ter::Shallow) && !self.bridge[idx(a, b)],
                SiteKind::Road => t.walk() && !self.road[idx(a, b)] && self.wild_of(a, b).is_none(),
                SiteKind::Dike => t.walk() && !self.dike[idx(a, b)] && self.wild_of(a, b).is_none(),
                _ => t.walk() && !self.road[idx(a, b)] && !self.bridge[idx(a, b)],
            }
        };
        for b in y..y + d.h {
            for a in x..x + d.w {
                if !foot_ok(a, b) {
                    return Some(match d.kind {
                        SiteKind::Bridge => "BRIDGES GO OVER WATER",
                        _ => "SOMETHING IS IN THE WAY",
                    });
                }
            }
        }
        for (a, b) in tl.ins.iter().chain(tl.door.iter()).chain(tl.out.iter()) {
            if !inside(*a, *b) || self.site_of(*a, *b).is_some() || !(self.ter(*a, *b).walk() || self.bridge[idx(*a, *b)]) || !self.clearable(*a, *b) || self.ground[idx(*a, *b)].is_some() {
                return Some("ITS DOORSTEP IS BLOCKED");
            }
        }
        // an approach: two tiles in a line, outside the plan, where a good can lie and a pusher stand
        let open = |a: i32, b: i32| inside(a, b) && !in_plan(a, b) && self.site_of(a, b).is_none() && self.wild_of(a, b).is_none() && (self.ter(a, b).walk() || self.bridge[idx(a, b)]) && !self.dike[idx(a, b)] && self.role_at(a, b) == Role::None;
        let reach = |p: (i32, i32)| DIRS.iter().any(|(dx, dy)| open(p.0 + dx, p.1 + dy) && open(p.0 + 2 * dx, p.1 + 2 * dy));
        if d.w == 1 && d.h == 1 && d.kind != SiteKind::Tower {
            if !(d.kind == SiteKind::Bridge && DIRS.iter().any(|(dx, dy)| open(x + dx, y + dy))) && !reach((x, y)) {
                return Some("NO ROOM TO PUSH GOODS IN");
            }
        }
        for p in tl.ins.iter().chain(tl.out.iter()) {
            if !reach(*p) {
                return Some("ITS PADS NEED TWO CLEAR TILES IN FRONT");
            }
        }
        if let Some(dr) = tl.door {
            if !DIRS.iter().any(|(dx, dy)| open(dr.0 + dx, dr.1 + dy)) {
                return Some("ITS DOOR IS BLOCKED");
            }
        }
        // water: mills and barges want the river beside them; salt pans the coast
        if d.need_water || d.need_coast {
            let mut near = false;
            for b in y - 2..y + d.h + 3 {
                for a in x - 2..x + d.w + 2 {
                    if inside(a, b) {
                        let t = self.ter(a, b);
                        if (d.need_water && matches!(t, Ter::Water | Ter::Shallow)) || (d.need_coast && matches!(t, Ter::Water | Ter::Deep | Ter::Sand) && b > MH - 16) {
                            near = true;
                        }
                    }
                }
            }
            if !near {
                return Some(if d.need_coast { "IT NEEDS THE SEA SHORE" } else { "IT NEEDS WATER BESIDE IT" });
            }
        }
        None
    }

    /// Clear the plants and trees under a plan.
    fn clear_wilds(&mut self, def: usize, x: i32, y: i32) {
        let d = &SITES[def];
        let tl = site_tiles(d, x, y);
        let mut tiles: Vec<(i32, i32)> = (y..y + d.h).flat_map(|b| (x..x + d.w).map(move |a| (a, b))).collect();
        tiles.extend(tl.ins.iter().copied());
        tiles.extend(tl.door.iter().copied());
        tiles.extend(tl.out.iter().copied());
        for (a, b) in tiles {
            if let Some(wi) = self.wild_of(a, b) {
                self.wild_at[idx(a, b)] = 0;
                // keep indices stable: the spot is moved off the map
                self.land.wilds[wi].x = -100;
                self.land.wilds[wi].y = -100;
                self.land.wilds[wi].growth = 0;
            }
        }
    }

    pub fn add_site(&mut self, def: usize, x: i32, y: i32, built: bool) -> usize {
        self.clear_wilds(def, x, y);
        let d = &SITES[def];
        let si = self.sites.len();
        let mut s = Site {
            def,
            x,
            y,
            built,
            got: vec![None; d.build.len()],
            build_left: 0,
            pin: None,
            current: None,
            hopper: Vec::new(),
            tools: Vec::new(),
            pending: VecDeque::new(),
            job: None,
            store: Vec::new(),
            outq: VecDeque::new(),
            plants: Vec::new(),
            crop: match d.id {
                "grove" => good("plums"),
                "field" => good("pumpkin"),
                "fibre_field" => good("hemp_stalks"),
                "woodlot" => good("pine_log"),
                _ => d.recipes.first().copied().unwrap_or(NO_GOOD),
            },
            crop_pin: false,
            sell: Vec::new(),
            works: Vec::new(),
            q: if built { econ::TOWN_WORKSHOP_QUALITY } else { 0.5 },
            keeper: 0,
            made: 0,
            dead: false,
            idle: 0,
            waiting: NO_GOOD,
            purse: 0,
            order_left: 0,
            skip: NO_GOOD,
            skip_until: 0,
        };
        if d.kind == SiteKind::Field {
            s.plants = (0..d.w * d.h).map(|_| Plant { growth: 0, pending: 0, worker: 0 }).collect();
        }
        self.sites.push(s);
        for b in y..y + d.h {
            for a in x..x + d.w {
                let i = idx(a, b);
                self.site_at[i] = si as u16 + 1;
                self.role[i] = if d.kind == SiteKind::Field { Role::Crop } else { Role::Foot };
            }
        }
        // a 1x1 plan for a road, bridge or dike takes its stone or planks pushed straight onto it
        if d.w == 1 && d.h == 1 && d.kind != SiteKind::Tower {
            let i = idx(x, y);
            self.role[i] = Role::In;
        }
        let tl = site_tiles(d, x, y);
        for (a, b) in tl.ins {
            self.site_at[idx(a, b)] = si as u16 + 1;
            self.role[idx(a, b)] = Role::In;
        }
        if let Some((a, b)) = tl.door {
            self.site_at[idx(a, b)] = si as u16 + 1;
            self.role[idx(a, b)] = Role::Door;
        }
        if let Some((a, b)) = tl.out {
            self.site_at[idx(a, b)] = si as u16 + 1;
            self.role[idx(a, b)] = Role::Out;
        }
        if built {
            self.finish_build(si, false);
        }
        si
    }

    /// Tear down a site: its goods are set out around it.
    pub fn remove_site(&mut self, si: usize) {
        let (x, y, w, h) = {
            let s = &self.sites[si];
            (s.x, s.y, s.d().w, s.d().h)
        };
        let mut goods: Vec<Item> = Vec::new();
        {
            let s = &mut self.sites[si];
            goods.extend(s.got.iter_mut().filter_map(|g| g.take()));
            goods.extend(s.hopper.iter_mut().filter_map(|g| g.take()));
            goods.extend(s.tools.drain(..));
            goods.extend(s.pending.drain(..));
            goods.extend(s.store.drain(..));
            s.dead = true;
            s.job = None;
        }
        for i in 0..self.site_at.len() {
            if self.site_at[i] as usize == si + 1 {
                self.site_at[i] = 0;
                self.role[i] = Role::None;
            }
        }
        for f in self.folk.iter_mut() {
            if f.home == Some(si) {
                f.home = None;
            }
        }
        for g in goods {
            self.set_down(x + w / 2, y + h, g);
        }
    }

    pub fn finish_build(&mut self, si: usize, announce: bool) {
        let def = self.sites[si].def;
        let d = &SITES[def];
        let (x, y) = (self.sites[si].x, self.sites[si].y);
        // the building's quality: the mean of what it was built from
        let got: Vec<f32> = self.sites[si].got.iter().flatten().map(|i| i.q).collect();
        let s = &mut self.sites[si];
        s.built = true;
        if !got.is_empty() {
            s.q = (got.iter().sum::<f32>() / got.len() as f32).clamp(0.3, 1.6);
        }
        s.got.iter_mut().for_each(|g| *g = None);
        match d.kind {
            SiteKind::Road | SiteKind::Bridge | SiteKind::Dike => {
                let i = idx(x, y);
                match d.kind {
                    SiteKind::Road => self.road[i] = true,
                    SiteKind::Bridge => self.bridge[i] = true,
                    _ => self.dike[i] = true,
                }
                self.site_at[i] = 0;
                self.role[i] = Role::None;
                self.sites[si].dead = true;
            }
            _ => {}
        }
        if announce {
            self.sfx |= sfx::BUILT;
            self.news(NewsIcon::Built, NO_GOOD, x + d.w / 2, y + d.h / 2, 0);
            self.fx.push(Fx { x: (x * 12 + d.w * 6), y: y * 12, t: 0, kind: FxKind::Sparkle });
        }
    }

    pub fn news(&mut self, icon: NewsIcon, good: u16, x: i32, y: i32, renown: i64) {
        self.news.push(News { t: self.t, icon, good, x, y, renown });
        if self.news.len() > 60 {
            self.news.remove(0);
        }
    }

    /// The build slot a good would fill, if the site still wants one.
    pub fn build_slot(&self, si: usize, it: &Item) -> Option<usize> {
        let s = &self.sites[si];
        if s.built {
            return None;
        }
        s.d().build.iter().enumerate().find(|(k, req)| s.got[*k].is_none() && it.matches(req)).map(|(k, _)| k)
    }

    /// The recipe input slot a good would fill at a workshop.
    pub fn hopper_slot(&self, si: usize, it: &Item) -> Option<usize> {
        let s = &self.sites[si];
        let g = s.current?;
        let d = &GOODS[g as usize];
        if s.job.is_some() {
            return None;
        }
        d.ins.iter().enumerate().find(|(k, req)| s.hopper.get(*k).map_or(true, |h| h.is_none()) && it.matches(req)).map(|(k, _)| k)
    }

    /// Would this site take this good now, pushed onto its pad?
    pub fn wants(&self, si: usize, it: &Item) -> bool {
        let s = &self.sites[si];
        if s.dead {
            return false;
        }
        if !s.built {
            return self.build_slot(si, it).is_some();
        }
        let d = s.d();
        match d.kind {
            SiteKind::Work => self.hopper_slot(si, it).is_some() || self.tool_wanted(si, it),
            SiteKind::Store => s.store.len() < d.slots as usize,
            SiteKind::Drop => match d.accepts {
                "food" => it.def().food > 0,
                "treat" => it.def().treat,
                _ => true,
            },
            SiteKind::Plinth => it.g == d.wants && (s.works.len() as u8) < d.count,
            SiteKind::Hall => it.g == self.tribute.0 && self.tribute.2 < self.tribute.1,
            _ => false,
        }
    }

    /// A tool this workshop's recipes need, that it neither lends nor already holds. Tools stay
    /// with the workshop whatever it is making at the moment.
    pub fn tool_wanted(&self, si: usize, it: &Item) -> bool {
        let s = &self.sites[si];
        let d = s.d();
        if d.kind != SiteKind::Work || it.dur <= 0.0 {
            return false;
        }
        d.recipes.iter().any(|g| {
            GOODS[*g as usize].tools.iter().any(|req| {
                it.matches(req)
                    && !d.lends.iter().any(|l| req.iter().all(|t| l.contains(t)))
                    && !s.tools.iter().any(|t| t.matches(req) && t.dur > 0.0)
            })
        })
    }

    /// A good arrives on a site's pad (pushed there). Returns it back if not taken.
    pub fn absorb(&mut self, si: usize, it: Item) -> Result<(), Item> {
        if !self.wants(si, &it) {
            return Err(it);
        }
        let (x, y) = (self.sites[si].x, self.sites[si].y);
        let d = self.sites[si].d();
        self.sites[si].idle = 0;
        if !self.sites[si].built {
            let k = self.build_slot(si, &it).unwrap();
            self.sites[si].got[k] = Some(it);
            if self.sites[si].got.iter().all(|g| g.is_some()) {
                // the builders may start: a build takes 120 game seconds a good, at least 300
                self.sites[si].build_left = (d.build.len() as u32 * 30).max(75);
            }
            return Ok(());
        }
        match d.kind {
            SiteKind::Work => {
                if let Some(k) = self.hopper_slot(si, &it) {
                    let n = GOODS[self.sites[si].current.unwrap() as usize].ins.len();
                    let s = &mut self.sites[si];
                    if s.hopper.len() < n {
                        s.hopper.resize(n, None);
                    }
                    s.hopper[k] = Some(it);
                } else {
                    self.sites[si].tools.push(it);
                }
            }
            SiteKind::Store => self.sites[si].store.push(it),
            SiteKind::Drop => {
                if d.accepts == "any" {
                    let r = self.price(&it);
                    self.glut[it.g as usize] += 1.0;
                    self.score(r, x + d.w / 2, y);
                    self.news(NewsIcon::Sold, it.g, x + 1, y + 1, r);
                    self.sfx |= sfx::SOLD;
                } else if d.accepts == "food" {
                    // the granary keeps food in its store; folk eat from it
                    self.sites[si].store.push(it);
                } else {
                    self.sites[si].store.push(it);
                }
            }
            SiteKind::Plinth => {
                let r = it.renown() * 3;
                let g = it.g;
                self.sites[si].works.push(it);
                self.score(r, x + d.w / 2, y);
                self.news(NewsIcon::Work, g, x + d.w / 2, y + d.h / 2, r);
                self.sfx |= sfx::GREAT | sfx::BELL;
                self.fx.push(Fx { x: x * 12 + d.w * 6, y: y * 12, t: 0, kind: FxKind::Sparkle });
                self.check_won();
            }
            SiteKind::Hall => {
                self.tribute.2 += 1;
                let r = it.renown();
                self.score(r, x + d.w / 2, y);
                self.news(NewsIcon::Tribute, it.g, x + 1, y + 1, r);
                self.sfx |= sfx::SOLD;
            }
            _ => return Err(it),
        }
        Ok(())
    }

    /// What the market pays for a good: a third of its renown, less the more of it sold lately.
    pub fn price(&self, it: &Item) -> i64 {
        let glut = self.glut[it.g as usize];
        ((it.value * econ::RENOWN_PER_VALUE / 3.0) / (1.0 + glut / 3.0)).round().max(1.0) as i64
    }

    /// The peddler at the market sells the basic tools nothing may make yet.
    pub fn peddle(&mut self, g: u16) -> bool {
        let cost = peddler_price(g);
        let Some(m) = self.sites.iter().position(|s| !s.dead && s.built && s.d().accepts == "any") else { return false };
        if self.renown < cost {
            self.sfx |= sfx::CANT;
            return false;
        }
        let (x, y) = (self.sites[m].x + self.sites[m].d().w, self.sites[m].y + self.sites[m].d().h);
        let id = self.new_id();
        let it = econ::plain(id, g);
        if self.set_down(x, y, it) {
            self.renown -= cost;
            self.fx.push(Fx { x: x * 12, y: y * 12, t: 0, kind: FxKind::Coin(-cost) });
            self.sfx |= sfx::SOLD;
            true
        } else {
            false
        }
    }

    pub fn score(&mut self, renown: i64, x: i32, y: i32) {
        self.renown += renown;
        self.earned_total += renown;
        self.fx.push(Fx { x: x * 12, y: y * 12, t: 0, kind: FxKind::Coin(renown) });
    }

    pub fn check_won(&mut self) {
        let plinths: Vec<&SiteDef> = SITES.iter().filter(|d| d.kind == SiteKind::Plinth).collect();
        let done = plinths.iter().all(|d| {
            self.sites.iter().any(|s| !s.dead && std::ptr::eq(s.d(), *d) && s.works.len() as u8 >= d.count)
        });
        if done && !self.won {
            self.won = true;
            self.sfx |= sfx::WON;
        }
    }

    /// How many works of heaven are complete (of 7).
    pub fn works_done(&self) -> usize {
        SITES
            .iter()
            .filter(|d| d.kind == SiteKind::Plinth)
            .filter(|d| self.sites.iter().any(|s| !s.dead && std::ptr::eq(s.d(), *d) && s.works.len() as u8 >= d.count))
            .count()
    }

    // ---- folk ------------------------------------------------------------------------------

    pub fn make_folk(&mut self, kind: Kind, x: i32, y: i32) -> Folk {
        let kd = kind_def(kind);
        let mut stats = kd.stats;
        for s in stats.iter_mut() {
            *s = (*s + self.rng.range(-2, 2)).clamp(3, 20);
        }
        let mut talents = [0u8; 3];
        let mut k = 0;
        while k < 3 {
            let t = self.rng.below(TRANSFER.len() as u32) as u8;
            if !talents[..k].contains(&t) {
                talents[k] = t;
                k += 1;
            }
        }
        let mut skills = econ::Skills::new(talents);
        // folk arrive knowing a little of what they like
        for l in kd.likes {
            skills.applied[skill(l) as usize] = 0.15 + self.rng.below(15) as f32 / 100.0;
        }
        let name = format!(
            "{}{}",
            NAMES_A[self.rng.below(NAMES_A.len() as u32) as usize],
            NAMES_B[self.rng.below(NAMES_B.len() as u32) as usize]
        );
        let id = self.new_id();
        Folk {
            id,
            kind,
            name,
            x,
            y,
            fx: x,
            fy: y,
            anim: 0,
            anim_total: 1,
            face: 2,
            pose: Pose::Stand,
            stats,
            skills,
            hands: Vec::new(),
            job: 0,
            steps: VecDeque::new(),
            blocked: 0,
            fed: 3,
            hungry_days: 0,
            home: None,
            homeless_nights: 0,
            asleep: false,
            earned: 0.0,
            bubble: Bubble::None,
            bubble_t: 0,
            leaving: false,
            gone: false,
            joined_day: self.day(),
            cheer: 0,
            guard: None,
            gear: Vec::new(),
            idle_t: 0,
            mood: 0,
            carry: None,
            cooldown: 0,
            last_failed: 0,
        }
    }

    pub fn folk_idx(&self, id: u32) -> Option<usize> {
        self.folk.iter().position(|f| f.id == id)
    }

    /// The hall's door, where newcomers arrive.
    pub fn hall(&self) -> Option<usize> {
        self.sites.iter().position(|s| !s.dead && s.d().kind == SiteKind::Hall)
    }

    pub fn beds_free(&self) -> i32 {
        let beds: i32 = self.sites.iter().filter(|s| !s.dead && s.built && s.d().kind == SiteKind::Home).map(|s| s.d().beds as i32).sum();
        beds - self.folk.iter().filter(|f| !f.gone).count() as i32
    }

    pub fn refresh_applicants(&mut self) {
        self.applicants.clear();
        let pool: Vec<Kind> = KINDS.to_vec();
        for _ in 0..4 {
            let k = pool[self.rng.below(pool.len() as u32) as usize];
            let f = self.make_folk(k, 0, 0);
            self.applicants.push(f);
        }
    }

    pub fn hire_cost(&self, k: Kind) -> i64 {
        // the cost rises with what's been spent on hiring, as in django's cost multiplier
        let spent: i64 = self.folk.iter().filter(|f| !f.gone).map(|f| kind_def(f.kind).cost as i64).sum();
        let mult = 1.0 + spent as f32 / 2000.0;
        (kind_def(k).cost as f32 * mult).round() as i64
    }

    /// Hire applicant `i`: it walks in from the hall's door.
    pub fn hire(&mut self, i: usize) -> bool {
        if i >= self.applicants.len() {
            return false;
        }
        let cost = self.hire_cost(self.applicants[i].kind);
        if self.renown < cost {
            self.sfx |= sfx::CANT;
            return false;
        }
        let Some(h) = self.hall() else { return false };
        let (x, y) = {
            let s = &self.sites[h];
            (s.x + 1, s.y + s.d().h)
        };
        self.renown -= cost;
        let mut f = self.applicants.remove(i);
        f.x = x;
        f.y = y;
        f.fx = x;
        f.fy = y;
        f.joined_day = self.day();
        f.bubble = Bubble::Happy;
        f.bubble_t = 45;
        self.news(NewsIcon::Joined, NO_GOOD, x, y, -cost);
        self.folk.push(f);
        self.hired += 1;
        self.sfx |= sfx::JOINED;
        let k = self.applicants.len();
        if k < 2 {
            let pool = KINDS;
            let kk = pool[self.rng.below(pool.len() as u32) as usize];
            let nf = self.make_folk(kk, 0, 0);
            self.applicants.push(nf);
        }
        true
    }

    // ---- the starting town -------------------------------------------------------------------

    fn found_town(&mut self) {
        let (sx, sy) = self.land.start;
        let place = |w: &mut World, id: &str, x: i32, y: i32| -> usize {
            let d = site(id);
            w.add_site(d, x, y, true)
        };
        let hall = place(self, "hall", sx - 2, sy - 5);
        let _ = hall;
        place(self, "workbench", sx - 8, sy + 1);
        place(self, "builders_bench", sx - 4, sy + 1);
        place(self, "mason_bench", sx + 3, sy + 1);
        place(self, "sawpit", sx + 6, sy + 1);
        place(self, "bin", sx - 7, sy - 4);
        place(self, "granary", sx + 4, sy - 5);
        place(self, "market", sx + 4, sy + 5);
        place(self, "hut", sx - 8, sy + 5);
        place(self, "hut", sx - 5, sy + 5);
        place(self, "hut", sx - 11, sy + 5);
        // the starting goods, laid out by the hall
        let goods: Vec<u16> = START_GOODS.to_vec();
        // on a spaced grid west of the bin, every good with room to push it
        let mut spots: Vec<(i32, i32)> = vec![];
        for gy in 0..5 {
            for gx in 0..6 {
                spots.push((sx - 20 + gx * 2 + (gy % 2), sy - 6 + gy * 2));
            }
        }
        let mut k = 0;
        for g in goods {
            let id = self.new_id();
            let it = econ::plain(id, g);
            let mut placed = false;
            while k < spots.len() {
                let (x, y) = spots[k];
                k += 1;
                if self.floor_ok(x, y) && self.role_at(x, y) == Role::None && self.ground[idx(x, y)].is_none() && self.wild_of(x, y).is_none() {
                    self.ground[idx(x, y)] = Some(it.clone());
                    placed = true;
                    break;
                }
            }
            if !placed {
                // the grid ran into water or trees: set it down wherever there's room nearby
                self.set_down(sx - 14, sy - 2, it);
            }
        }
        // a store of hulled rice in the granary to see them through the first days
        if let Some(gi) = self.sites.iter().position(|s| s.d().id == "granary") {
            for _ in 0..6 {
                let id = self.new_id();
                let it = econ::plain(id, good("hulled_grain"));
                self.sites[gi].store.push(it);
            }
        }
        // the founders: two newts, a toad, a cyclops and a goblin
        for (kind, dx) in [(Kind::Newt, -1), (Kind::Newt, 0), (Kind::Toad, 1), (Kind::Cyclops, 2), (Kind::Goblin, 3)] {
            let f = self.make_folk(kind, sx + dx, sy - 1);
            self.folk.push(f);
        }
        self.refresh_applicants();
        // the market sells what's made: by default, nothing until the player says so
    }
}

impl Grid for World {
    fn walkable(&self, x: i32, y: i32) -> bool {
        self.stand_ok(x, y)
    }
    fn floor(&self, x: i32, y: i32) -> bool {
        self.floor_ok(x, y)
    }
    fn has_item(&self, x: i32, y: i32) -> bool {
        inside(x, y) && self.ground[idx(x, y)].is_some()
    }
    fn walk_ticks(&self, x: i32, y: i32) -> u32 {
        let i = idx(x, y);
        if self.road[i] || self.bridge[i] {
            1
        } else {
            self.land.ter[i].walk_ticks()
        }
    }
}

pub const PEDDLER: [&str; 8] = ["sickle", "shovel", "pick", "knife", "metal_chisel", "metal_hammer", "basket", "metal_pot"];

pub fn peddler_price(g: u16) -> i64 {
    40 + GOODS[g as usize].tools.len() as i64 * 0 + if GOODS[g as usize].tags.contains(&tag("metal")) { 40 } else { 0 }
}

/// The four neighbours of a tile.
pub fn around(x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> {
    DIRS.iter().map(move |(dx, dy)| (x + dx, y + dy))
}

impl World {
    /// Flood the walkable ground from the hall's door.
    pub fn refresh_reach(&mut self) {
        let n = (MW * MH) as usize;
        let mut r = vec![false; n];
        let Some(h) = self.hall() else { return };
        let s = &self.sites[h];
        let start = (s.x + 1, s.y + s.d().h);
        let mut q = VecDeque::new();
        r[idx(start.0, start.1)] = true;
        q.push_back(start);
        while let Some((x, y)) = q.pop_front() {
            for (a, b) in around(x, y) {
                if inside(a, b) && !r[idx(a, b)] && self.stand_ok(a, b) {
                    r[idx(a, b)] = true;
                    q.push_back((a, b));
                }
            }
        }
        self.reach = r;
    }

    /// Can folk get to (or right beside) this tile?
    pub fn reachable(&self, x: i32, y: i32) -> bool {
        inside(x, y) && (self.reach[idx(x, y)] || around(x, y).any(|(a, b)| inside(a, b) && self.reach[idx(a, b)]))
    }
}

pub fn wild_ripe(w: &Wild) -> bool {
    w.growth >= GOODS[w.g as usize].time && w.pending == 0
}
