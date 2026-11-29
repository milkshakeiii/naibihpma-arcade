//! A scripted magistrate, for testing that the whole tree can be climbed and for balance: it lays
//! out the town in dependency order as renown allows, sells what the town makes, hires when there
//! are beds and food, adds homes as the town grows, and lays out the plinths of the great works.
//! `Bot::random()` instead lays out random buildings in random places (the decisions test).
use crate::defs::*;
use crate::rng::Rng;
use crate::world::World;

pub struct Bot {
    pub order: Vec<&'static str>,
    pub next: usize,
    pub cooldown: u32,
    pub random: Option<Rng>,
    pub sells: bool,
    pub hires: bool,
}

impl Default for Bot {
    fn default() -> Self {
        Self::new()
    }
}

pub const ORDER: [&str; 61] = [
    "grove", "woodlot", "paddy", "threshing_floor", "field", "lime_pit", "carpenter", "paddy", "mill", "fibre_field", "hemp_house", "bin", "field",
    "kiln", "weavers_hut", "tile_kiln", "house", "grove", "spinnery", "loom_house", "smelter", "smithy",
    "charcoal_mound", "cake_press", "indigo_house", "dye_kitchen", "dye_house", "house", "fibre_field",
    "pottery", "apothecary", "boiling_house", "salt_pans", "oil_press", "sugar_house", "mill", "beehives",
    "foundry", "painters_studio", "silk_house", "teahouse", "watchtower", "house", "bin",
    "temple", "treasury", "porcelain_tower", "statue_plinth", "mirror_hall", "court_barge", "palace_gate",
    "grove", "field", "woodlot", "courtyard", "wagonwright", "water_mill", "house", "bin", "paddy", "house",
];

impl Bot {
    pub fn new() -> Bot {
        Bot { order: ORDER.to_vec(), next: 0, cooldown: 0, random: None, sells: true, hires: true }
    }

    pub fn random(seed: u64) -> Bot {
        Bot { order: vec![], next: 0, cooldown: 0, random: Some(Rng::new(seed)), sells: true, hires: true }
    }

    /// The nearest place to the hall where a site fits, leaving a gap round it.
    pub fn spot(w: &World, def: usize) -> Option<(i32, i32)> {
        let (sx, sy) = w.land.start;
        let d = &SITES[def];
        for r in 3..60i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (x, y) = (sx + dx, sy + dy);
                    let ok = (y - 2..y + d.h + 4).all(|b| (x - 2..x + d.w + 2).all(|a| crate::map::inside(a, b) && w.site_of(a, b).is_none() && w.item(a, b).is_none()));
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
        if self.sells {
            self.sell(w);
            self.trade(w);
        }
        if self.hires {
            self.hire(w);
        }
        // a tool wanted and nowhere to be had: buy one from the peddler
        if w.t % 150 < 2 {
            for g in crate::world::PEDDLER {
                let g = good(g);
                let wanted = w.lacking.contains(&g) || w.sites.iter().any(|s| s.waiting == g);
                let exists = w.ground.iter().flatten().any(|i| i.g == g) || w.sites.iter().any(|s| s.store.iter().chain(s.tools.iter()).any(|i| i.g == g)) || w.folk.iter().any(|f| f.hands.iter().any(|i| i.g == g));
                if wanted && !exists && w.renown > 300 {
                    w.peddle(g);
                }
            }
        }
        if let Some(rng) = self.random.as_mut() {
            // random plans in random places, as often as renown allows
            let plans = w.sites.iter().filter(|s| !s.built && !s.dead).count();
            if plans < 3 {
                let def = rng.below(SITES.len() as u32) as usize;
                if SITES[def].kind != SiteKind::Hall {
                    let (sx, sy) = w.land.start;
                    let (x, y) = (sx + rng.range(-25, 25), sy + rng.range(-20, 20));
                    let cost = SITES[def].renown as i64;
                    if w.renown >= cost && w.can_place(def, x, y) {
                        w.renown -= cost;
                        w.add_site(def, x, y, false);
                    }
                }
            }
            return;
        }
        // homes first when folk lack beds
        let plans = w.sites.iter().filter(|s| !s.built && !s.dead).count();
        let home_plans = w.sites.iter().filter(|s| !s.built && !s.dead && SITES[s.def].kind == SiteKind::Home).count();
        if w.beds_free() <= 0 && home_plans == 0 {
            let tiles = w.known[good("clay_tiles") as usize] && w.known[good("bricks") as usize];
            let def = site(if tiles { "house" } else { "hut" });
            if w.renown >= SITES[def].renown as i64 {
                if let Some((x, y)) = Self::spot(w, def) {
                    w.renown -= SITES[def].renown as i64;
                    w.add_site(def, x, y, false);
                    return;
                }
            }
        }
        // food: a paddy or field for every five folk
        let folk = w.folk.iter().filter(|f| !f.gone).count() as i32;
        let farms = w.sites.iter().filter(|s| !s.dead && matches!(SITES[s.def].id, "paddy" | "field")).count() as i32;
        let farm_plans = w.sites.iter().filter(|s| !s.dead && !s.built && matches!(SITES[s.def].id, "paddy" | "field")).count();
        if farms * 5 < folk && farm_plans == 0 && w.renown > 50 {
            let def = site(if farms % 2 == 0 { "paddy" } else { "field" });
            if let Some((x, y)) = Self::spot(w, def) {
                w.renown -= SITES[def].renown as i64;
                w.add_site(def, x, y, false);
                return;
            }
        }
        // another bin when the bins fill up
        let (room, used): (i32, i32) = w.sites.iter().filter(|s| !s.dead && s.built && SITES[s.def].kind == SiteKind::Store).map(|s| (SITES[s.def].slots as i32, s.store.len() as i32)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let bin_plans = w.sites.iter().filter(|s| !s.built && !s.dead && SITES[s.def].kind == SiteKind::Store).count();
        if used * 5 > room * 4 && bin_plans == 0 && w.renown > 60 {
            let def = site("bin");
            if let Some((x, y)) = Self::spot(w, def) {
                w.renown -= SITES[def].renown as i64;
                w.add_site(def, x, y, false);
                return;
            }
        }
        if plans >= 3 || self.next >= self.order.len() {
            return;
        }
        let def = site(self.order[self.next]);
        let cost = SITES[def].renown as i64;
        if w.renown < cost + 40 {
            return;
        }
        if let Some((x, y)) = Self::spot(w, def) {
            w.renown -= cost;
            w.add_site(def, x, y, false);
        }
        self.next += 1;
    }

    /// Pin a trade good at each workshop that has one, and sell it: the town's income.
    fn trade(&mut self, w: &mut World) {
        const TRADES: [(&str, &str); 8] = [
            ("sawpit", "planks"), ("workbench", "rush_rope"), ("spinnery", "thread"), ("loom_house", "fabric"),
            ("pottery", "ceramic_cup"), ("dye_house", "dyed_fabric"),
            ("smelter", "copper_ingot"), ("sugar_house", "sugar"),
        ];
        let Some(m) = w.sites.iter().position(|s| !s.dead && s.built && SITES[s.def].accepts == "any") else { return };
        for (site_id, g) in TRADES {
            let g = good(g);
            // only the first of each kind of workshop trades, so the rest are free for the town
            if let Some(si) = w.sites.iter().position(|s| !s.dead && s.built && SITES[s.def].id == site_id) {
                if w.sites[si].pin.is_none() {
                    w.sites[si].pin = Some(g);
                    w.sites[si].order_left = 6;
                }
                if !w.sites[m].sell.contains(&g) {
                    w.sites[m].sell.push(g);
                }
            }
        }
    }

    pub fn sell_all(&mut self, w: &mut World) {
        self.sell(w);
    }

    /// Sell what's been made and isn't a tool, kit or great work: refined goods most of all.
    fn sell(&mut self, w: &mut World) {
        let Some(m) = w.sites.iter().position(|s| !s.dead && s.built && SITES[s.def].accepts == "any") else { return };
        let mut want: Vec<u16> = vec![];
        for (g, d) in GOODS.iter().enumerate() {
            if !w.known[g] || d.food > 0 {
                continue;
            }
            let tool = GOODS.iter().any(|o| o.tools.iter().any(|r| r.iter().all(|t| d.tags.contains(t))));
            let kit = d.tags.iter().any(|t| TAGS[*t as usize] == "kit");
            let great = SITES.iter().any(|s| s.wants == g as u16);
            // keep raw goods: sell only what's been worked at least once, plus a few valuable raws
            if tool || kit || great || (d.is_raw() && d.value < 10) {
                continue;
            }
            want.push(g as u16);
        }
        w.sites[m].sell = want;
    }

    fn hire(&mut self, w: &mut World) {
        if w.beds_free() <= 0 || w.applicants.is_empty() {
            return;
        }
        let meals: i32 = w.sites.iter().filter(|s| !s.dead && s.d().accepts == "food").flat_map(|s| s.store.iter()).map(|i| i.def().food as i32).sum();
        let folk = w.folk.iter().filter(|f| !f.gone).count() as i32;
        if meals < folk * 2 {
            return;
        }
        let (k, cost) = (0..w.applicants.len()).map(|k| (k, w.hire_cost(w.applicants[k].kind))).min_by_key(|(_, c)| *c).unwrap();
        if w.renown > cost + 250 {
            w.hire(k);
        }
    }
}

/// A player who does what the goal panel says, chapter by chapter: lays out what a goal names,
/// pins what a goal asks to make at the workshop that makes it, hires, sells, and keeps the town fed
/// and housed. It's how the chapters are tested.
pub struct CampaignBot {
    pub cooldown: u32,
    pub chapter: usize,
    pub inner: Bot,
}

impl Default for CampaignBot {
    fn default() -> Self {
        Self::new()
    }
}

impl CampaignBot {
    pub fn new() -> CampaignBot {
        let mut inner = Bot::new();
        inner.order.clear();
        CampaignBot { cooldown: 0, chapter: 0, inner }
    }

    fn place(w: &mut World, id: &str) -> bool {
        let def = site(id);
        if w.renown < SITES[def].renown as i64 {
            return false;
        }
        if let Some((x, y)) = Bot::spot(w, def) {
            w.renown -= SITES[def].renown as i64;
            w.add_site(def, x, y, false);
            true
        } else {
            false
        }
    }

    pub fn step(&mut self, w: &mut World) {
        use crate::campaign::{self, Goal};
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return;
        }
        self.cooldown = 150;
        while self.chapter < campaign::CHAPTERS.len() && campaign::CHAPTERS[self.chapter].goals.iter().all(|g| campaign::done(w, *g)) {
            self.chapter += 1;
        }
        if self.chapter >= campaign::CHAPTERS.len() {
            return;
        }
        // housekeeping the town needs whatever the chapter: food, beds, bins (the base bot's)
        self.inner.sells = false;
        self.inner.step(w);
        self.inner.cooldown = 0;
        let ch = &campaign::CHAPTERS[self.chapter];
        // what the town lacks and nothing makes yet: build what makes it (as the goal hint says)
        let lacking = w.lacking.clone();
        for g in lacking {
            if let Some(id) = campaign::producer_of(g) {
                if !w.sites.iter().any(|s| !s.dead && s.d().id == id) && campaign::tab_of(id).map_or(true, |t| campaign::OPEN_AT_START.contains(&t) || campaign::CHAPTERS.iter().take(self.chapter + 1).any(|c| c.opens.contains(&t))) {
                    Self::place(w, id);
                    break;
                }
            }
        }
        // a player who's read the market chapter sells the town's surplus all along
        self.inner.sell_all(w);
        let todo: Vec<Goal> = ch.goals.iter().copied().filter(|g| !campaign::done(w, *g)).collect();
        for g in todo {
            match g {
                Goal::Build(id) => {
                    if !w.sites.iter().any(|s| !s.dead && s.d().id == id && !s.d().start) {
                        Self::place(w, id);
                    }
                }
                Goal::Make(id, _) => {
                    let gg = good(id);
                    match w.sites.iter().position(|s| !s.dead && s.built && s.d().recipes.contains(&gg)) {
                        Some(si) => {
                            if w.sites[si].pin != Some(gg) {
                                w.sites[si].pin = Some(gg);
                                w.sites[si].order_left = 6;
                            }
                        }
                        None => {
                            if !w.sites.iter().any(|s| !s.dead && s.d().recipes.contains(&gg)) {
                                if let Some(sd) = SITES.iter().find(|s| s.recipes.contains(&gg)) {
                                    Self::place(w, sd.id);
                                }
                            }
                        }
                    }
                }
                Goal::Meals(_) => {}
                Goal::Hire(_) | Goal::Folk(_) => {
                    if w.beds_free() > 0 && !w.applicants.is_empty() {
                        let (k, cost) = (0..w.applicants.len()).map(|k| (k, w.hire_cost(w.applicants[k].kind))).min_by_key(|(_, c)| *c).unwrap();
                        if w.renown > cost + 60 {
                            w.hire(k);
                        }
                    }
                }
                Goal::Sell(_) => {}
                Goal::Works(_) => {}
            }
        }
    }
}
