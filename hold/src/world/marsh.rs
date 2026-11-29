//! The marsh's dangers (document 03): weather, lairs hatching and raiding, Gorf's Stones and their
//! curse, leech pools, snakes, Gorf, husks and wisps, friendships and the hints.

use super::fight::add_cond;
use super::*;

/// Hints shown once a game (document 05).
pub mod hint {
    pub const NOON: u8 = 0;
    pub const WATER: u8 = 1;
    pub const RAID: u8 = 2;
    pub const SNAKE: u8 = 3;
    pub const DREAM: u8 = 5;
    pub const SUN_ORB: u8 = 6;
    pub const STONE: u8 = 7;
    pub const SHORT: u8 = 8;
    // Starfall (document 06).
    pub const WISP_STAR: u8 = 9;
    pub const CROW_STAR: u8 = 10;
    pub const HERON_STAR: u8 = 11;
    pub const STAR_SPENT: u8 = 12;
    pub const TWELVE: u8 = 13;
    pub const DAWN: u8 = 14;
    pub const BUBBLES: u8 = 15;
}

impl World {
    pub(crate) fn hint(&mut self, h: u8) {
        if self.hints_given & (1 << h) == 0 {
            self.hints_given |= 1 << h;
            self.events.push(Ev::Hint(h));
        }
    }

    pub(crate) fn weather_tick(&mut self) {
        let t = self.t;
        let day = t / DAY;
        let dt = day_tick(t);
        let starfall = self.scen == Scen::Starfall;
        // Dawn mist on the first and third mornings (Starfall: the first morning, after night 1).
        self.weather.mist = if starfall { day == 1 && dt < 900 } else { (day == 0 || day == 2) && dt < 900 };
        // Starfall: clouds on night 3, rain at dawn on day 4, a dry spell on day 5 (document 06).
        let sched: &[(u32, u32, bool)] = if starfall { &[(4 * DAY, 1500, true), (5 * DAY, 2700, false)] } else { &[(22 * MINUTE, 3000, false), (30 * MINUTE, 1500, true)] };
        if starfall {
            let cloudy_night = 2 * DAY + DUSK;
            if t + MINUTE == cloudy_night {
                self.say("CLOUDS TONIGHT. YOU WON'T SEE WHERE THE STARS FALL.");
            }
            self.sky.cloudy = day == 2 && dt >= DUSK;
        }
        for &(at, len, rain) in sched {
            if t + MINUTE == at {
                self.say(if rain { "RAIN BY THE NEXT DUSK. NO ONE WILL DRY OUT." } else { "A DRY SPELL IS COMING." });
            }
            if t == at {
                if rain {
                    self.weather.rain = true;
                    self.say("RAIN.");
                } else {
                    self.weather.dry = true;
                    self.say("A DRY SPELL. OPEN FERNS WON'T RIPEN.");
                }
                self.weather_until = t + len;
            }
        }
        if self.weather_until != 0 && t >= self.weather_until {
            self.weather.rain = false;
            self.weather.dry = false;
            self.weather_until = 0;
            self.say("THE WEATHER CLEARS.");
        }
        if dt == NOON {
            self.hint(hint::NOON);
        }
    }

    pub(crate) fn marsh_tick(&mut self) {
        let t = self.t;
        let night = is_night(t);
        // Lairs hatch their creatures, for nothing, over time.
        for bi in 0..self.bs.len() {
            let b = &self.bs[bi];
            if b.dead || b.team == Team::Hold {
                continue;
            }
            let info = bld(b.kind);
            if info.houses.is_empty() {
                continue;
            }
            let id = b.id;
            if let Some((k, ready)) = b.hatching {
                if t >= ready {
                    self.bs[bi].hatching = None;
                    let team = self.bs[bi].team;
                    self.spawn(k, id, team);
                }
                continue;
            }
            let k = info.houses[0].0;
            let mut n = info.houses[0].1;
            if k == Kind::Wisp && !night {
                continue;
            }
            if self.scen == Scen::Starfall {
                // Two crows on the heath; and wisps can't leave their stones in rain (document 03).
                if k == Kind::Crow {
                    n = 2;
                }
                if k == Kind::Wisp && self.raining_at(b.centre()) {
                    continue;
                }
            }
            let have = self.cs.iter().filter(|c| c.home == Some(id) && c.kind == k && !c.dead).count() as i32;
            if have < n {
                self.bs[bi].hatching = Some((k, t + info.hatch as u32));
            }
        }
        // Gorf's assaults, in answer to what the Hold does (document 07).
        self.assault_tick();
        if t % 30 == 0 {
            self.stumps_tick();
            self.find_wild();
        }
        if t % 15 == 0 {
            self.curse_tick();
            self.gorf_tick();
            self.husk_tick();
        }
        if t % MINUTE == 0 {
            self.stones_and_leeches();
            self.friendships();
        }
        // Snakes come in from the edges by day, every two or three minutes.
        if t >= self.next_snake && !night {
            self.next_snake = t + self.rng.r(2 * MINUTE as i32, 3 * MINUTE as i32) as u32;
            let edge = match self.rng.r(0, 3) {
                0 => (0, self.rng.r(8, MH - 2)),
                // From the north they come down over the cliffs, to the first open ground.
                1 => {
                    let x = self.rng.r(2, 40);
                    (x, (0..MH).find(|&y| !self.map.blocks_walk(x, y)).unwrap_or(0))
                }
                _ => (self.rng.r(2, 40), MH - 1),
            };
            // Snakes belong to no lair: they keep coming whatever the Hold destroys.
            let p = self.free_near(edge);
            self.spawn_at(Kind::Snake, None, p, Team::Wild);
            self.hint(hint::SNAKE);
        }
        // A Sun Orb at the Hall.
        if t % 60 == 0 {
            if let Some(h) = self.hall() {
                if self.b(h).has(Item::SunOrb) > 0 {
                    self.hint(hint::SUN_ORB);
                }
            }
        }
    }

    fn curse_tick(&mut self) {
        for c in self.map.curse.iter_mut() {
            if *c != u32::MAX && *c > 0 {
                *c = c.saturating_sub(15);
            }
        }
        // Puddles on cursed ground dry up.
        for i in 0..self.map.puddle.len() {
            if self.map.curse[i] > 0 {
                self.map.puddle[i] = 0;
            }
        }
        let ley: Vec<(i32, i32)> = self.ley.iter().filter(|l| l.1 > self.t).map(|l| l.0).collect();
        for p in ley {
            let r = spell(Spell::LeyLight).radius;
            for y in p.1 - r..=p.1 + r {
                for x in p.0 - r..=p.0 + r {
                    if on_map(x, y) && self.map.curse[idx(x, y)] != u32::MAX {
                        self.map.curse[idx(x, y)] = 0;
                    }
                }
            }
        }
    }

    fn stones_and_leeches(&mut self) {
        let t = self.t;
        // Gorf's Stones rise as the Hold grows (document 03).
        let n = self.hold_count();
        if self.stones_risen < STONE_AT.len() && n >= STONE_AT[self.stones_risen] {
            let from = self.newest_bld;
            let mut spot = None;
            for _ in 0..200 {
                let d = self.rng.r(20, 31);
                let ang = self.rng.r(-60, 61);
                let x = from.0 + d * (100 - ang.abs()) / 100;
                let y = from.1 + d * ang / 100;
                if self.map.can_place(x, y, 1, 2, Place::Anywhere) && !self.map.cursed(x, y) {
                    spot = Some((x, y));
                    break;
                }
            }
            if let Some(p) = spot {
                let s = self.place_bld(BKind::GorfStone, p, true);
                self.b_mut(s).grown = t;
                self.stones_risen += 1;
                self.news("A GORF'S STONE HAS RISEN IN THE MARSH.", p);
                self.hint(hint::STONE);
            }
        }
        // Each standing stone curses the ground round it, a square wider every two minutes.
        let stones: Vec<(usize, (i32, i32))> = self.bs.iter().enumerate().filter(|(_, b)| b.kind == BKind::GorfStone && !b.dead).map(|(k, b)| (k, b.centre())).collect();
        for (k, c) in stones {
            let age = (t - self.bs[k].grown) / (2 * MINUTE);
            let r = (1 + age as i32).min(7);
            self.bs[k].curse_r = r;
            for y in c.1 - r..=c.1 + r {
                for x in c.0 - r..=c.0 + r {
                    if on_map(x, y) && dist((x, y), c) <= r {
                        let i = idx(x, y);
                        if self.map.curse[i] != u32::MAX {
                            self.map.curse[i] = self.map.curse[i].max(2 * MINUTE);
                        }
                    }
                }
            }
        }
        // Leech pools grow with the buildings by water: one for every four.
        let by_water = self.hold_blds().filter(|b| (b.pos.1 - 6..b.pos.1 + b.fp.1 + 6).any(|y| (b.pos.0 - 6..b.pos.0 + b.fp.0 + 6).any(|x| self.map.wet(x, y)))).count();
        let pools = self.bs.iter().filter(|b| b.kind == BKind::LeechPool && !b.dead).count();
        let recent_gone = self.bs.iter().any(|b| b.kind == BKind::LeechPool && b.dead && t < b.back_at);
        // The first five buildings don't count: the Hold starts with them.
        if by_water.saturating_sub(4) / 4 > pools && !recent_gone {
            let hall = self.hall().map(|h| self.b(h).centre()).unwrap_or(places::HALL);
            let mut best: Option<(i32, (i32, i32))> = None;
            for y in 0..MH - 1 {
                for x in 0..MW - 1 {
                    let ok = (0..2).all(|dy| (0..2).all(|dx| self.map.at(x + dx, y + dy) == Tile::Water && self.map.occ[idx(x + dx, y + dy)] == 0 && self.map.leech[idx(x + dx, y + dy)] == 0));
                    if ok {
                        let d = dist((x, y), hall);
                        if d > 8 && best.is_none_or(|b| d < b.0) {
                            best = Some((d, (x, y)));
                        }
                    }
                }
            }
            if let Some((_, p)) = best {
                let id = self.place_bld(BKind::LeechPool, p, true);
                for y in p.1 - 2..p.1 + 4 {
                    for x in p.0 - 2..p.0 + 4 {
                        if on_map(x, y) && self.map.at(x, y) == Tile::Water {
                            self.map.leech[idx(x, y)] = id + 1;
                        }
                    }
                }
                self.say("LEECHES HAVE COME INTO THE WATER NEAR THE HOLD.");
            }
        }
    }

    fn friendships(&mut self) {
        // Two heroes become friends when both are badly hurt in the same fight and both survive.
        let t = self.t;
        let hurt: Vec<usize> = self
            .cs
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive() && c.hero() && c.friend.is_none() && t < c.last_hit + MINUTE && c.hp() * 2 < c.max_hp())
            .map(|(k, _)| k)
            .collect();
        for a in 0..hurt.len() {
            for b in a + 1..hurt.len() {
                let (i, j) = (hurt[a], hurt[b]);
                if self.cs[i].friend.is_none() && self.cs[j].friend.is_none() && dist(self.cs[i].pos, self.cs[j].pos) <= 4 {
                    self.cs[i].friend = Some(self.cs[j].id);
                    self.cs[j].friend = Some(self.cs[i].id);
                    let (x, y) = (self.cs[i].name.clone(), self.cs[j].name.clone());
                    self.say(format!("{x} AND {y} ARE FRIENDS NOW."));
                }
            }
        }
    }

    fn gorf_tick(&mut self) {
        let Some(hol) = self.find_bld(BKind::GorfHollow) else { return };
        let hb = self.b(hol).clone();
        let Some(gi) = self.cs.iter().position(|c| c.kind == Kind::Gorf && !c.dead) else { return };
        if self.cs[gi].inside.is_some() {
            if hb.hp * 2 < hb.max_hp {
                let door = hb.door();
                let g = &mut self.cs[gi];
                g.inside = None;
                g.pos = door;
                g.from = door;
                self.news("GORF COMES OUT OF THE HOLLOW!", door);
            }
            return;
        }
        let t = self.t;
        let gp = self.cs[gi].pos;
        // Stay near the Hollow.
        if dist(gp, hb.centre()) > 15 {
            let c = &mut self.cs[gi];
            c.pos = hb.door();
            c.from = c.pos;
        }
        let ready = |w: &World, a: u32, slot: usize| -> bool { w.cs[gi].used.iter().find(|u| u.1 == slot as u32 + 1_000_000).is_none_or(|u| t >= u.0 as u32 + a) };
        let _ = ready;
        let spell_ready = |c: &Creature, slot: u32, every: u32| -> bool {
            c.used.iter().find(|u| matches!(u.0, Ability::Gathering) && u.1 / 10_000_000 == slot).is_none_or(|u| t >= u.1 % 10_000_000 + every)
        };
        let mark = |c: &mut Creature, slot: u32| {
            c.used.retain(|u| !(matches!(u.0, Ability::Gathering) && u.1 / 10_000_000 == slot));
            c.used.push((Ability::Gathering, slot * 10_000_000 + t));
        };
        // The croak.
        if spell_ready(&self.cs[gi], 1, 900) {
            let heroes: Vec<usize> = self.cs.iter().enumerate().filter(|(_, c)| c.alive() && c.team == Team::Hold && c.hero() && dist(c.pos, gp) <= 7).map(|(k, _)| k).collect();
            if !heroes.is_empty() {
                for k in heroes {
                    self.harm(gi, k, Cond::Frightened, 1, 1, Skill::Energy);
                }
                mark(&mut self.cs[gi], 1);
                self.say("GORF CROAKS. HEROES QUAIL.");
                self.events.push(Ev::Bolt);
                return;
            }
        }
        // Binding a husk.
        if spell_ready(&self.cs[gi], 2, 600) {
            if let Some(h) = self.husks.iter().position(|h| !h.gone && !h.home && dist(h.pos, gp) <= 15) {
                self.husk_to_wisp(h);
                mark(&mut self.cs[gi], 2);
                return;
            }
        }
        // The curse.
        if spell_ready(&self.cs[gi], 3, 1500) {
            let target = self.cs.iter().filter(|c| c.alive() && c.team == Team::Hold && dist(c.pos, gp) <= 20).map(|c| c.pos).next();
            if let Some(p) = target {
                for y in p.1 - 2..=p.1 + 2 {
                    for x in p.0 - 2..=p.0 + 2 {
                        if on_map(x, y) && self.map.curse[idx(x, y)] != u32::MAX {
                            self.map.curse[idx(x, y)] = self.map.curse[idx(x, y)].max(6000);
                        }
                    }
                }
                mark(&mut self.cs[gi], 3);
                self.say("GORF CURSES THE GROUND.");
                return;
            }
        }
        // Summoning the turtles back.
        if spell_ready(&self.cs[gi], 4, 1200) && self.danger(gi) > 0 {
            let ids: Vec<usize> = self.cs.iter().enumerate().filter(|(_, c)| c.alive() && c.kind == Kind::Turtle).map(|(k, _)| k).collect();
            for k in ids {
                self.cs[k].pos = self.free_near(gp);
                self.cs[k].from = self.cs[k].pos;
                self.cs[k].task = Task::Idle { until: 0 };
            }
            mark(&mut self.cs[gi], 4);
        }
        let _ = add_cond;
    }

    fn husk_to_wisp(&mut self, h: usize) {
        let pos = self.husks[h].pos;
        let purse = std::mem::take(&mut self.husks[h].was.purse);
        self.drop_item(pos, Item::Dew, purse);
        self.husks[h].gone = true;
        let name = self.husks[h].was.name.clone();
        let Some(hol) = self.find_bld(BKind::GorfHollow) else { return };
        let w = self.spawn(Kind::Wisp, hol, Team::Gorf);
        let c = self.c_mut(w);
        c.home = None;
        c.name = format!("SPIRIT OF {name}");
        self.say(format!("{name}'S SPIRIT HAS JOINED GORF'S PROCESSION."));
    }

    fn husk_tick(&mut self) {
        let t = self.t;
        let sp = self.find_bld(BKind::StarPond).filter(|b| self.b(*b).done());
        let mut next_regrow: Option<(usize, i32)> = None;
        for h in 0..self.husks.len() {
            if self.husks[h].gone {
                continue;
            }
            // Axolotls go home alone (document 01).
            if !self.husks[h].home && self.husks[h].was.kind == Kind::Axolotl {
                if let Some(sp) = sp {
                    let door = self.b(sp).door();
                    let p = self.husks[h].pos;
                    if t % 30 == 0 {
                        self.husks[h].pos = (p.0 + (door.0 - p.0).signum(), p.1 + (door.1 - p.1).signum());
                    }
                    if dist(self.husks[h].pos, door) <= 1 {
                        self.husks[h].home = true;
                        self.husks[h].since = t;
                    }
                }
            }
            // Left out too long, a husk loses its spirit to Gorf.
            let life = HUSK_TICKS + self.husks[h].was.level as u32 * 300;
            if !self.husks[h].home && self.husks[h].claim.is_none() && t >= self.husks[h].since + life {
                self.husk_to_wisp(h);
                continue;
            }
            // At the Star Pond the axolotls regrow it, a level lower, when you've paid.
            if self.husks[h].home {
                let Some(sp) = sp else { continue };
                let cost = REGROW_PER_LEVEL * self.husks[h].was.level;
                let spi = self.bi(sp).unwrap();
                // Regrowing is the Elder's choice: REGROW on the Star Pond (document 07). Without
                // it the husk rests in the pond after a while, and its home hatches anew (until
                // then the home keeps its place, in case the Elder changes their mind).
                if !self.bs[spi].regrow {
                    if t >= self.husks[h].since + life {
                        self.husks[h].gone = true;
                        let purse = std::mem::take(&mut self.husks[h].was.purse);
                        self.bs[spi].add(Item::Dew, purse);
                        let name = self.husks[h].was.name.clone();
                        self.note(format!("{name} WAS LAID TO REST IN THE STAR POND."));
                    }
                    continue;
                }
                // The dew set aside for the next one counts as this husk's, not another site's.
                let others = self.bs[spi].reserved(Item::Dew) - self.bs[spi].regrow_res;
                if self.bs[spi].has(Item::Dew) - others < cost || t < self.husks[h].since + 500 {
                    if next_regrow.is_none() {
                        next_regrow = Some((spi, cost));
                    }
                } else {
                    self.bs[spi].add(Item::Dew, -cost);
                    self.husks[h].gone = true;
                    let mut c = (*self.husks[h].was).clone();
                    c.id = self.new_id();
                    c.level = (c.level - 1).max(1);
                    c.xp = 0;
                    c.dead = false;
                    c.dmg = 0;
                    c.inside = None;
                    c.swallowed = None;
                    c.pos = self.free_near(self.b(sp).door());
                    c.from = c.pos;
                    c.task = Task::Idle { until: 0 };
                    c.regrown += 1;
                    c.used.clear();
                    c.path.clear();
                    if c.home.is_none_or(|hm| self.bi(hm).is_none_or(|bi| self.bs[bi].dead)) {
                        let k = c.kind;
                        c.home = self.bs.iter().find(|b| !b.dead && b.team == Team::Hold && b.info().houses.iter().any(|x| x.0 == k)).map(|b| b.id);
                    }
                    let name = c.name.clone();
                    self.cs.push(c);
                    self.say(format!("{name} HAS BEEN REGROWN AT THE STAR POND."));
                }
            }
        }
        // Set aside the next one's dew at the Star Pond, and only the next one's: a set-aside
        // may pass the Pond's stock limit, so a high-level hero can still come back.
        if let Some(spi) = sp.and_then(|sp| self.bi(sp)) {
            let want = next_regrow.filter(|x| x.0 == spi).map_or(0, |x| x.1);
            let d = want - self.bs[spi].regrow_res;
            if d != 0 {
                self.bs[spi].reserve(Item::Dew, d);
                self.bs[spi].regrow_res = want;
            }
        }
    }
}

/// Starfall at the Star Pond (document 06): the falling stars, the crows' roost coming back, and
/// the Lighting.
impl World {
    pub(crate) fn starfall_tick(&mut self) {
        let t = self.t;
        let day = t / DAY;
        let dt = day_tick(t);
        // Plan tonight's stars once the crows have gone back to roost after dusk.
        if dt >= DUSK + 900 && self.sky.planned != day + 1 {
            self.sky.planned = day + 1;
            self.plan_stars(day);
        }
        // Drop those that are due.
        while let Some(k) = self.sky.due.iter().position(|d| d.0 <= t) {
            let (_, p, it, into) = self.sky.due.remove(k);
            self.drop_star(p, it, into);
        }
        // The crows come back to the dead tree some time after their roost is destroyed.
        if t % 15 == 0 {
            for bi in 0..self.bs.len() {
                let b = &self.bs[bi];
                if b.kind == BKind::CrowRoost && b.dead && b.back_at > 0 && t >= b.back_at {
                    let (pos, fp, id) = (b.pos, b.fp, b.id);
                    let b = &mut self.bs[bi];
                    b.dead = false;
                    b.hp = b.max_hp;
                    b.stock.clear();
                    b.back_at = 0;
                    for y in pos.1..pos.1 + fp.1 {
                        for x in pos.0..pos.0 + fp.0 {
                            if on_map(x, y) {
                                self.map.occ[idx(x, y)] = id + 1;
                            }
                        }
                    }
                    self.say("CROWS HAVE COME BACK TO THE DEAD TREE.");
                }
            }
            if !self.sky.twelve_seen && self.pond_stars() >= STARS_TO_LIGHT {
                self.sky.twelve_seen = true;
                self.hint(hint::TWELVE);
            }
        }
        // The Lighting: twelve stars at dusk light the Pond; still twelve at dawn wins.
        if dt + MINUTE == DUSK && self.pond_stars() >= STARS_TO_LIGHT {
            let at = self.star_pond().map_or((0, 0), |p| self.b(p).centre());
            self.news("THE POND WILL LIGHT AT DUSK. GORF WILL SEND EVERY WISP.", at);
        }
        if dt == DUSK && self.pond_stars() >= STARS_TO_LIGHT && self.star_pond().is_some() {
            self.sky.lit = true;
            let at = self.star_pond().map_or((0, 0), |p| self.b(p).centre());
            self.news("THE STAR POND IS LIT. KEEP ITS TWELVE STARS UNTIL DAWN.", at);
            let stones: Vec<Id> = self.bs.iter().filter(|b| b.kind == BKind::GorfStone && !b.dead).map(|b| b.id).collect();
            for s in stones {
                if self.raining_at(self.b(s).centre()) {
                    continue;
                }
                let have = self.cs.iter().filter(|c| c.home == Some(s) && c.kind == Kind::Wisp && !c.dead).count() as i32;
                for _ in have..LIGHTING_WISPS {
                    self.spawn(Kind::Wisp, s, Team::Gorf);
                }
            }
        }
        if dt == 0 && day >= 1 {
            self.hint(hint::DAWN);
        }
        if dt == 0 && self.sky.lit {
            self.sky.lit = false;
            if self.pond_stars() >= STARS_TO_LIGHT {
                self.over = Some(true);
                self.events.push(Ev::Won);
                self.say("THE STAR POND IS LIT. THE FOREST'S STARS ARE SAFE.");
            } else {
                let at = self.star_pond().map_or((0, 0), |p| self.b(p).centre());
                self.news("THE POND WENT DARK AT DAWN. THE STONES KEEP WHAT THEIR WISPS TOOK.", at);
            }
        }
    }

    /// Where and when tonight's stars fall: in the night's last two minutes, a third of them into
    /// deep water, never close to the Hold (folk would carry them in for nothing).
    fn plan_stars(&mut self, day: u32) {
        let n = STARS_A_NIGHT.get(day as usize).copied().unwrap_or(STARS_LATE);
        let from = (day * DAY + DUSK + 900).max(self.t + 1);
        let to = (day + 1) * DAY - 60;
        if from >= to {
            return;
        }
        let deep: Vec<(i32, i32)> = (0..MH).flat_map(|y| (0..MW).map(move |x| (x, y))).filter(|&(x, y)| self.map.at(x, y) == Tile::Deep && self.map.occ[idx(x, y)] == 0).collect();
        for _ in 0..n {
            let at = self.rng.r(from as i32, to as i32) as u32;
            let it = [Item::SunOrb, Item::ClargentOrb, Item::MeteorOrb][self.rng.r(0, 3) as usize];
            if self.rng.r(0, 12) == 0 && self.star_pond().is_some() {
                self.sky.due.push((at, (0, 0), it, true));
                continue;
            }
            let want_deep = self.rng.r(0, 3) == 0 && !deep.is_empty();
            let mut p = None;
            for _ in 0..400 {
                let q = if want_deep {
                    deep[self.rng.r(0, deep.len() as i32) as usize]
                } else {
                    (self.rng.r(2, MW - 2), self.rng.r(2, MH - 2))
                };
                let tile = self.map.at(q.0, q.1);
                if tile == Tile::Rock || self.map.blocks_walk(q.0, q.1) && tile != Tile::Deep || self.map.occ[idx(q.0, q.1)] != 0 {
                    continue;
                }
                if !want_deep && tile == Tile::Deep {
                    continue;
                }
                if self.near_hold(q, FOLK_STAR_RANGE) {
                    continue;
                }
                p = Some(q);
                break;
            }
            if let Some(p) = p {
                self.sky.due.push((at, p, it, false));
            }
        }
        self.sky.due.sort_by_key(|d| d.0);
    }
}

/// The building counts that stir Gorf (document 07).
pub const GROWTH_STIRS: [usize; 3] = [8, 12, 16];
/// How long a quiet Hold has before Gorf comes anyway, the least time between declarations,
/// and how long an assault lasts before its herons give up.
pub const ASSAULT_QUIET: u32 = 2 * DAY;
pub const ASSAULT_GAP: u32 = DAY;
pub const ASSAULT_LASTS: u32 = 4 * MINUTE;
/// An assault's size: this, plus one for every two standing nests, plus one for each assault
/// already sent.
pub const ASSAULT_BASE: i32 = 1;
/// The first assault's herons' level; each later assault's are a level higher.
pub const ASSAULT_LEVEL: i32 = 2;
/// How many more herons each assault brings than the last.
pub const ASSAULT_GROWTH: i32 = 2;
/// From this assault on (counting from 0), Gorf aims at the Hall, and each grows by one more.
pub const ASSAULT_HALL_FROM: usize = 4;
/// A watch stump's reach in squares, and its newt's aim (added to a d20 against 10 + dodge).
pub const STUMP_RANGE: i32 = 5;
pub const STUMP_AIM: i32 = 4;
/// How often the Chorus Toad can call the heroes home, and how far the call carries.
pub const CALL_EVERY: u32 = DAY / 2;
pub const CALL_RANGE: i32 = 40;

impl World {
    /// Gorf's assaults (document 07): noticed provocations, declarations a day ahead, launches,
    /// and how each ends.
    pub(crate) fn assault_tick(&mut self) {
        let t = self.t;
        if self.lesson {
            return;
        }
        if t % 15 == 0 {
            // The Hold growing stirs Gorf, and so does a hero on the Hollow's ground.
            let n = self.hold_blds().filter(|b| !b.site).count();
            while self.grown_to < GROWTH_STIRS.len() && n >= GROWTH_STIRS[self.grown_to] {
                self.grown_to += 1;
                self.provoked += 1;
            }
            if !self.hollow_reached {
                if let Some(h) = self.find_bld(BKind::GorfHollow).map(|h| self.b(h).centre()) {
                    if self.cs.iter().any(|c| c.alive() && c.hero() && dist(c.pos, h) <= 15) {
                        self.hollow_reached = true;
                        self.provoked += 1;
                    }
                }
            }
            // One at a time, at most one a day: provoked, or because the Hold has sat still.
            let pending = self.assaults.iter().any(|a| !a.done);
            if !pending && t >= self.last_declared + ASSAULT_GAP {
                if self.provoked > 0 {
                    self.provoked -= 1;
                    self.declare_assault(false);
                } else if t >= self.last_declared + ASSAULT_QUIET {
                    self.declare_assault(true);
                }
            }
        }
        for k in 0..self.assaults.len() {
            if self.assaults[k].done {
                continue;
            }
            let a = self.assaults[k].clone();
            if a.herons.is_empty() {
                if t + MINUTE == a.at {
                    self.hint(hint::RAID);
                }
                if t >= a.at {
                    self.launch_assault(k);
                }
                continue;
            }
            // Over: the target fell, or every heron is dead or has flown home.
            let target_down = self.bi(a.target).is_none_or(|bi| self.bs[bi].dead);
            let flying = a.herons.iter().any(|h| self.ci(*h).is_some_and(|i| self.cs[i].alive() && self.cs[i].wave));
            if target_down || !flying {
                self.end_assault(k, !target_down);
            }
        }
    }

    /// Where an assault goes: a quiet Hold's Hall; in Starfall the Star Pond; else a building
    /// that's hatching (the eggs), or failing that the one furthest from the Hall.
    fn assault_target(&self, quiet: bool) -> Option<Id> {
        let hall = self.hall()?;
        if quiet {
            return Some(hall);
        }
        if self.scen == Scen::Starfall {
            if let Some(sp) = self.star_pond() {
                return Some(sp);
            }
        }
        let hc = self.b(hall).centre();
        let cands: Vec<&Building> = self.hold_blds().filter(|b| !b.site).collect();
        cands
            .iter()
            .filter(|b| b.hatching.is_some())
            .max_by_key(|b| b.dist_to(hc))
            .or_else(|| cands.iter().max_by_key(|b| b.dist_to(hc)))
            .map(|b| b.id)
    }

    /// When an assault due at `at` really comes: in Starfall herons don't fly at night, so a
    /// night assault waits for the morning.
    fn assault_time(&self, at: u32) -> u32 {
        if self.scen == Scen::Starfall && is_night(at) {
            let next_dawn = (at / DAY + 1) * DAY;
            return next_dawn + MINUTE / 2;
        }
        at
    }

    fn declare_assault(&mut self, quiet: bool) {
        let t = self.t;
        let Some(hall) = self.hall() else { return };
        let hc = self.b(hall).centre();
        let nests: Vec<(i32, Id)> = self.bs.iter().filter(|b| !b.dead && matches!(b.kind, BKind::Nest | BKind::LoneNest)).map(|b| (b.dist_to(hc), b.id)).collect();
        let Some(&(_, from)) = nests.iter().min() else { return };
        // In the end Gorf comes for the Hall itself, so a Hold that can't win falls.
        let Some(target) = self.assault_target(quiet || self.assaults.len() >= ASSAULT_HALL_FROM) else { return };
        let sent = self.assaults.len() as i32;
        // Each assault is two herons bigger than the last, and Gorf grows bold with a Hold that
        // sits still: two more (document 07).
        let late = (sent - ASSAULT_HALL_FROM as i32).max(0);
        let size = ASSAULT_BASE + nests.len() as i32 / 2 + ASSAULT_GROWTH * sent + late + if quiet { 2 } else { 0 };
        let at = self.assault_time(t + DAY);
        self.assaults.push(Assault { from, target, size, declared: t, at, herons: Vec::new(), done: false });
        self.last_declared = t;
        let (fname, tname) = (self.lair_name(from), World::the(bld(self.b(target).kind).name));
        let when = World::time_of_day(at);
        let bold = if quiet { "GORF GROWS BOLD. " } else { "" };
        let at_target = self.b(target).centre();
        self.news(format!("{bold}{fname} WILL SEND {size} HERONS AT {tname} {when}."), at_target);
    }

    /// "IN THE MORNING", "AT NOON" and so on, for when something will happen tomorrow.
    pub fn time_of_day(at: u32) -> String {
        let dt = day_tick(at);
        let part = if dt < MINUTE / 2 {
            "AT DAWN"
        } else if dt + MINUTE / 3 < NOON {
            "IN THE MORNING"
        } else if dt < NOON + MINUTE / 3 {
            "AT NOON"
        } else if dt + MINUTE / 3 < DUSK {
            "IN THE AFTERNOON"
        } else if dt < DUSK + MINUTE / 3 {
            "AT DUSK"
        } else {
            "IN THE NIGHT"
        };
        format!("TOMORROW {part}")
    }

    fn launch_assault(&mut self, k: usize) {
        let a = self.assaults[k].clone();
        let t = self.t;
        let from_ok = self.bi(a.from).is_some_and(|bi| !self.bs[bi].dead);
        let target_ok = self.bi(a.target).is_some_and(|bi| !self.bs[bi].dead);
        if !from_ok || !target_ok {
            // Its nest was cleared, or its target is already gone: Gorf thinks again.
            self.assaults[k].done = true;
            if !from_ok {
                let at = self.bi(a.target).map_or((0, 0), |bi| self.bs[bi].centre());
                self.news(format!("{} IS GONE: NO ASSAULT FROM IT.", self.lair_name(a.from)), at);
            }
            return;
        }
        // Herons stay on their nests in rain (Starfall): the assault waits until it stops.
        if self.scen == Scen::Starfall && self.raining_at(self.b(a.from).centre()) {
            self.assaults[k].at = t + MINUTE / 2;
            return;
        }
        let mut herons = Vec::new();
        // Each assault's herons are a level stronger than the last's (enemies stop at 6).
        let level = (ASSAULT_LEVEL + k as i32).min(6);
        for _ in 0..a.size {
            let c = self.spawn(Kind::Heron, a.from, Team::Gorf);
            if let Some(i) = self.ci(c) {
                self.cs[i].level = self.cs[i].level.max(level);
                self.cs[i].wave = true;
                self.cs[i].wave_until = t + ASSAULT_LASTS;
                self.cs[i].aim = Some(a.target);
                self.cs[i].task = Task::Idle { until: 0 };
            }
            herons.push(c);
        }
        self.assaults[k].herons = herons;
        self.events.push(Ev::Raid(a.from));
        let tc = self.b(a.target).centre();
        let (fname, tname) = (self.lair_name(a.from), World::the(bld(self.b(a.target).kind).name));
        self.news(format!("{} HERONS FROM {fname} ARE ATTACKING {tname}!", a.size), tc);
        // Everyone near the target sees them coming.
        let near: Vec<usize> = self.cs.iter().enumerate().filter(|(_, c)| c.alive() && c.team == Team::Hold && dist(c.pos, tc) <= 15).map(|(i, _)| i).collect();
        for i in near {
            self.bubble(i, Bubble::Alarm);
        }
    }

    fn end_assault(&mut self, k: usize, held: bool) {
        let a = self.assaults[k].clone();
        self.assaults[k].done = true;
        let tb = self.b(a.target).clone();
        let tname = World::the(bld(tb.kind).name);
        let from = self.lair_name(a.from);
        if held {
            self.news(format!("{tname} HELD."), tb.centre());
        } else {
            self.news(format!("{tname} FELL TO THE HERONS."), tb.centre());
        }
        self.marks.push(((tb.pos.0 + tb.fp.0 / 2, tb.pos.1 + tb.fp.1), held));
        self.chronicle.push(Rec::Assault { t: self.t, held, target: tb.kind, size: a.size, from });
        // Those still flying go home.
        for h in a.herons {
            if let Some(i) = self.ci(h) {
                self.cs[i].wave = false;
                self.cs[i].aim = None;
            }
        }
    }

    /// Watch stumps (document 07): a stump with its newt inside slings at anything hostile
    /// within reach, harder and with poison if it keeps a venomiron catapult.
    fn stumps_tick(&mut self) {
        let stumps: Vec<(usize, Id)> = self.bs.iter().enumerate().filter(|(_, b)| b.kind == BKind::WatchStump && !b.dead && b.done()).map(|(k, b)| (k, b.id)).collect();
        for (bi, id) in stumps {
            let Some(keeper) = self.cs.iter().position(|c| !c.dead && c.inside == Some(id)) else { continue };
            let b = self.bs[bi].clone();
            let target = self
                .cs
                .iter()
                .enumerate()
                .filter(|(_, c)| c.alive() && c.team != Team::Hold && c.kind != Kind::Gorf && b.dist_to(c.pos) <= STUMP_RANGE)
                .min_by_key(|(_, c)| b.dist_to(c.pos))
                .map(|(k, _)| k);
            let Some(ti) = target else { continue };
            let catapult = b.has(Item::Catapult) > 0;
            let r = self.rng.r(1, 21);
            let dodge = self.cs[ti].skill(Skill::Dodge);
            self.events.push(Ev::Shot(b.door(), self.cs[ti].pos, 1));
            if r == 20 || r + STUMP_AIM >= 10 + dodge {
                let dmg = if catapult { self.rng.r(2, 13) } else { self.rng.r(1, 7) };
                if catapult {
                    add_cond(&mut self.cs[ti], Cond::Poisoned, 2.0, 10.0);
                }
                let by = self.cs[keeper].id;
                self.events.push(Ev::Hit);
                self.hurt(ti, dmg, by);
            }
        }
    }

    /// The Elder's CALL HOME (document 07): the Chorus Toad calls, and every hero within reach
    /// drops what it's doing and comes back, to the target of an assault that's under way or
    /// about to come, or else to the Hall. Their rewards stay posted.
    pub fn call_home(&mut self) -> Result<usize, String> {
        let t = self.t;
        let log = self.find_bld(BKind::ChorusLog).filter(|b| self.b(*b).done()).ok_or("NEEDS THE CHORUS LOG")?;
        if !self.cs.iter().any(|c| c.alive() && c.kind == Kind::ChorusToad) {
            return Err("THE CHORUS TOAD IS GONE".into());
        }
        if let Some(at) = self.called_at {
            if t < at + CALL_EVERY {
                return Err(format!("THE CHORUS CAN CALL AGAIN IN {}", clock(at + CALL_EVERY - t)));
            }
        }
        let hall = self.hall().ok_or("NO HALL")?;
        let to = self
            .assaults
            .iter()
            .find(|a| !a.done && (!a.herons.is_empty() || a.at <= t + MINUTE))
            .and_then(|a| self.bi(a.target))
            .filter(|bi| !self.bs[*bi].dead)
            .map(|bi| self.bs[bi].door())
            .unwrap_or(self.b(hall).door());
        let lc = self.b(log).centre();
        let heroes: Vec<usize> = self.cs.iter().enumerate().filter(|(_, c)| c.alive() && c.hero() && (dist(c.pos, lc) <= CALL_RANGE || dist(c.pos, to) <= CALL_RANGE)).map(|(k, _)| k).collect();
        for &i in &heroes {
            self.release(i);
            let p = (to.0 + self.rng.r(-3, 4), to.1 + self.rng.r(-2, 3));
            self.cs[i].task = Task::Patrol { to: p, until: t + 2 * MINUTE };
            self.cs[i].said = "ANSWERING THE CALL".into();
            self.bubble(i, Bubble::Alarm);
        }
        self.called_at = Some(t);
        self.events.push(Ev::Raid(log));
        self.news(format!("THE CHORUS TOAD CALLS. {} {} HOME.", heroes.len(), if heroes.len() == 1 { "HERO COMES" } else { "HEROES COME" }), to);
        Ok(heroes.len())
    }

    /// Whether CALL HOME can be used now.
    pub fn call_ready(&self) -> bool {
        self.find_bld(BKind::ChorusLog).is_some_and(|b| self.b(b).done())
            && self.cs.iter().any(|c| c.alive() && c.kind == Kind::ChorusToad)
            && self.called_at.is_none_or(|at| self.t >= at + CALL_EVERY)
    }

    /// The next assault not yet launched: when, from where, at what, how many.
    pub fn next_assault(&self) -> Option<&Assault> {
        self.assaults.iter().find(|a| !a.done && a.herons.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A full Toad Hall whose bold toad PIP has died at level 12, its husk laid at the Star Pond.
    fn pip_at_the_pond() -> (World, Id, Id, usize) {
        let mut w = World::new_in(1, Scen::Starfall);
        let sp = w.find_bld(BKind::StarPond).unwrap();
        let th = w.find_bld(BKind::ToadHall).unwrap();
        while w.cs.iter().filter(|c| !c.dead && c.home == Some(th) && c.kind == Kind::Toad).count() < 5 {
            w.spawn(Kind::Toad, th, Team::Hold);
        }
        let pip = w.cs.iter().position(|c| c.name == "PIP").unwrap();
        w.cs[pip].level = 12;
        w.die(pip, None);
        let h = w.husks.len() - 1;
        w.husks[h].pos = w.b(sp).door();
        w.husks[h].home = true;
        w.husks[h].since = w.t;
        (w, sp, th, h)
    }

    fn step(w: &mut World, n: u32) {
        for _ in 0..n {
            w.t += 1;
            w.husk_tick();
            w.sites_and_hatching();
        }
    }

    /// With REGROW off, a husk at the Star Pond used to keep its place at home for good, so its
    /// home never hatched again and the Hold's heroes dwindled. Now it rests in the pond after a
    /// while, and its home hatches a new one.
    #[test]
    fn without_regrow_a_husk_rests_and_its_home_hatches_anew() {
        let (mut w, _, th, h) = pip_at_the_pond();
        w.b_mut(th).add(Item::Dew, 500);
        step(&mut w, 600);
        assert!(w.b(th).hatching.is_none(), "while it may still be regrown, the husk keeps its place");
        step(&mut w, HUSK_TICKS + 12 * 300);
        assert!(w.husks[h].gone, "without REGROW it rests in the pond");
        assert!(!w.cs.iter().any(|c| c.name == "PIP" && !c.dead), "and isn't regrown");
        assert!(w.b(th).hatching.is_some(), "and the Toad Hall hatches a new toad");
    }

    /// With REGROW on, the Star Pond sets aside the next husk's price even past its stock limit
    /// (a level-12 hero's 360 dew; the old stock level stopped at 250, so it waited for ever),
    /// and lets it go once the hero is back.
    #[test]
    fn regrowing_sets_aside_its_price_even_past_the_ponds_limit() {
        let (mut w, sp, _, _) = pip_at_the_pond();
        w.toggle_regrow(sp);
        let price = REGROW_PER_LEVEL * 12;
        assert!(price > limit(BKind::StarPond, Item::Dew));
        step(&mut w, 1);
        assert_eq!(w.b(sp).regrow_res, price);
        assert!(w.want(w.b(sp), Item::Dew) >= price - w.b(sp).has(Item::Dew), "the Pond asks for it");
        let have = w.b(sp).has(Item::Dew);
        w.b_mut(sp).add(Item::Dew, price - have);
        step(&mut w, 600);
        let pip = w.cs.iter().find(|c| c.name == "PIP" && !c.dead).expect("PIP is regrown");
        assert_eq!(pip.level, 11);
        assert_eq!(w.b(sp).has(Item::Dew), 0);
        assert_eq!(w.b(sp).regrow_res, 0, "and the set-aside is let go");
    }

    /// Snakes come in from the map's edges whatever the Hold has destroyed. (They used to stop
    /// for good once the crows' roost fell, because the roost was where they were made.)
    #[test]
    fn snakes_keep_coming_after_the_roost_falls() {
        let mut w = World::new(4);
        let roost = w.find_bld(BKind::CrowRoost).expect("a roost");
        w.b_mut(roost).dead = true;
        let mut came = false;
        while w.t < 16 * MINUTE {
            w.tick();
            w.events.clear();
            came |= w.cs.iter().any(|c| c.kind == Kind::Snake);
        }
        assert!(came, "no snakes came once the roost was gone");
    }

    /// Gorf answers a provocation with an assault declared a day ahead, aimed at a named Hold
    /// building; it ends held or fallen, leaves a mark and goes into the chronicle (document 07).
    #[test]
    fn gorf_declares_an_assault_a_day_ahead_and_it_ends() {
        let mut w = World::new(1);
        w.provoked = 1;
        w.last_declared = 0;
        while w.t < DAY + MINUTE && w.assaults.is_empty() {
            w.tick();
            w.events.clear();
        }
        let a = w.assaults.first().cloned().expect("an assault was declared");
        assert_eq!(a.at, a.declared + DAY, "declared a day ahead");
        assert_eq!(w.b(a.target).team, Team::Hold);
        while w.t < a.at + 10 * MINUTE && !w.assaults[0].done {
            w.tick();
            w.events.clear();
        }
        assert!(!w.assaults[0].herons.is_empty(), "it set off");
        assert!(w.assaults[0].done, "it ended");
        assert_eq!(w.marks.len(), 1, "it left a mark");
        assert!(w.chronicle.iter().any(|r| matches!(r, Rec::Assault { .. })));
    }

    /// A watch stump's newt goes in and keeps watch, and the stump slings at a heron that comes
    /// near (document 07).
    #[test]
    fn a_watch_stump_keeps_watch_and_slings() {
        let mut w = World::new(1);
        let hall = w.hall().unwrap();
        let at = crate::bot::Bot::site_for(&w, BKind::WatchStump, w.b(hall).centre()).unwrap();
        let st = w.place_bld(BKind::WatchStump, at, true);
        let newt = w.spawn(Kind::Newt, st, Team::Hold);
        for _ in 0..600 {
            w.tick();
            w.events.clear();
        }
        assert_eq!(w.c(newt).inside, Some(st), "the newt went in to keep watch");
        let near = w.free_near((at.0 + 3, at.1 + 1));
        let heron = w.spawn_at(Kind::Heron, None, near, Team::Gorf);
        let mut shot = false;
        for _ in 0..300 {
            w.tick();
            shot |= w.events.iter().any(|e| matches!(e, Ev::Shot(from, _, 1) if *from == w.b(st).door()));
            w.events.clear();
        }
        assert!(shot, "the stump slung at the heron");
        // Dead creatures are cleared away, so a heron that's gone was killed.
        let h = w.cs.iter().find(|c| c.id == heron);
        assert!(h.is_none_or(|h| h.dead || h.dmg > 0), "the heron was hurt");
    }

    /// CALL HOME brings heroes back from afar, keeps their rewards, and then waits (document 07).
    #[test]
    fn calling_home_brings_heroes_back_then_waits() {
        let mut w = World::new(1);
        let hall = w.b(w.hall().unwrap()).centre();
        let toad = w.cs.iter().position(|c| c.kind == Kind::Toad).unwrap();
        let far = w.free_near((hall.0 + 30, hall.1));
        w.cs[toad].pos = far;
        w.cs[toad].from = far;
        let n = w.call_home().expect("the Chorus calls");
        assert!(n >= 1);
        assert!(matches!(w.cs[toad].task, Task::Patrol { .. }), "the toad comes home");
        assert!(w.call_home().is_err(), "it can't call again at once");
        assert!(!w.call_ready());
    }

    /// A wild patch is found when it's explored, and folk work it only within reach of a Hold
    /// building (document 07).
    #[test]
    fn wild_patches_are_found_and_worked_within_reach() {
        let mut w = World::new(1);
        assert!(!w.map.wild.is_empty());
        let wild: Vec<usize> = w.spots.iter().enumerate().filter(|(_, s)| s.owner == WILD).map(|(k, _)| k).collect();
        assert_eq!(wild.len(), w.map.wild.iter().map(|p| p.1.len()).sum::<usize>());
        // The patch furthest from the Hold.
        let hall = w.b(w.hall().unwrap()).centre();
        let k = (0..w.map.wild.len()).max_by_key(|k| dist(w.map.wild[*k].1[0], hall)).unwrap();
        let p = w.map.wild[k].1[0];
        let si = w.spots.iter().position(|s| s.pos == p).unwrap();
        assert!(!w.spot_open(&w.spots[si].clone()), "too far to work");
        w.map.explored[idx(p.0, p.1)] = true;
        let mut found = false;
        for _ in 0..60 {
            w.tick();
            found |= w.events.iter().any(|e| matches!(e, Ev::News(s, _) if s.starts_with("FOUND:")));
            w.events.clear();
        }
        assert!(found && w.wild_found[k], "found when explored");
        let near = w.free_near((p.0 + 3, p.1));
        w.place_bld(BKind::FernBed, near, true);
        assert!(w.spot_open(&w.spots[si].clone()), "workable once the Hold reaches it");
    }
}
