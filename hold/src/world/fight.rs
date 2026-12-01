//! Combat and conditions, as in RockCollector (document 01): d20 against defence, dodge or
//! resistance, damage dice, conditions with stacks that fade, death when health or any
//! attribute runs out, experience and skills. Plus Dry, Leeched, husks and drops.

use super::*;

impl World {
    /// Experience and practice from an activity at an encounter level (RockCollector's formulas).
    pub(crate) fn gain(&mut self, i: usize, skill: Option<Skill>, enc: i32) {
        // Only the Hold gains experience, and skills grow only with it (RockCollector, section
        // 14): a foe's level and skills are what it hatched with.
        if self.cs[i].team != Team::Hold {
            return;
        }
        let c = &mut self.cs[i];
        if let Some(s) = skill {
            let cur = c.skills[s as usize];
            c.skills[s as usize] += ((enc - 8).max(1) as f32).ln().max(0.0) / (cur + 1.0);
        }
        c.xp += (enc - 9).max(0).pow(2);
        if c.xp >= c.level * c.level {
            c.level += 1;
            c.xp = 0;
            let (name, lvl, kind) = (c.name.clone(), c.level, c.kind);
            let hero = c.role() == Role::Hero;
            if c.team == Team::Hold && (hero || kind == Kind::Newt && lvl == 5) {
                self.note(format!("{name} IS LEVEL {lvl}, AND SHEDS ITS SKIN."));
            }
        }
    }

    /// A lump of experience, which may be several levels (a lair's worth, document 07).
    pub(crate) fn lump_xp(&mut self, i: usize, xp: i32) {
        if self.cs[i].team != Team::Hold || xp <= 0 {
            return;
        }
        self.cs[i].xp += xp;
        while self.cs[i].xp >= self.cs[i].level * self.cs[i].level {
            let c = &mut self.cs[i];
            c.xp -= c.level * c.level;
            c.level += 1;
            let (name, lvl, hero) = (c.name.clone(), c.level, c.role() == Role::Hero);
            if hero {
                self.note(format!("{name} IS LEVEL {lvl}, AND SHEDS ITS SKIN."));
            }
        }
    }

    /// Danger around a creature: enemies' difficulty in sight, less its allies' (RockCollector).
    pub fn danger(&self, i: usize) -> i32 {
        let c = &self.cs[i];
        let mut d = 0;
        for o in self.cs.iter() {
            if !o.alive() || o.id == c.id || dist(o.pos, c.pos) > 10 || o.kind == Kind::Wisp && c.team == Team::Hold && !o.wave {
                continue;
            }
            if o.dug_in || o.stacks(Cond::Dreaming) >= 1.0 {
                continue;
            }
            if o.team == c.team {
                if o.role() != Role::Folk || c.folk() {
                    d -= o.enc();
                }
            } else if o.kind != Kind::Gorf || o.inside.is_none() {
                if o.role() == Role::Folk && c.team != Team::Hold {
                    continue;
                }
                d += o.enc();
            }
        }
        d
    }

    pub fn nearest_enemy(&self, i: usize, range: i32) -> Option<Id> {
        let c = &self.cs[i];
        self.cs
            .iter()
            .filter(|o| o.alive() && o.team != c.team && dist(o.pos, c.pos) <= range && !o.dug_in && !(o.kind == Kind::Gorf && o.inside.is_some()))
            .filter(|o| !(c.team == Team::Hold && o.team == Team::Wild && o.kind == Kind::Crow && dist(o.pos, c.pos) > 4))
            .min_by_key(|o| dist(o.pos, c.pos))
            .map(|o| o.id)
    }

    /// The attack this creature would use on something `d` squares away, if one is ready.
    pub(crate) fn pick_attack(&self, i: usize, d: i32) -> Option<(Ability, Option<Item>)> {
        let c = &self.cs[i];
        let mut best: Option<(Ability, Option<Item>, i32)> = None;
        for &(a, lvl) in c.info().abilities {
            if c.level < lvl || !c.has_ability(a) {
                continue;
            }
            let ai = ability(a);
            if ai.kind != AKind::Attack || !c.ready(a, self.t) || c.team == Team::Hold && !self.light_fed(a) {
                continue;
            }
            let (range, weapon, score) = if ai.weapons.is_empty() {
                (ai.range, None, ai.dmg.0 * ai.dmg.1)
            } else {
                // The spear up close, the sling beyond (document 01).
                let mut w = None;
                for (s, it) in &c.gear {
                    let ii = item(*it);
                    if let Some(ws) = ii.weapon {
                        if !ai.weapons.contains(&ws) || matches!(s, Slot::Shovel2) && a != Ability::DoubleSmash {
                            continue;
                        }
                        if ii.range >= d && w.is_none_or(|(_, r, sc): (Item, i32, i32)| (d <= 1 && ii.range == 1 && r > 1) || ii.dmg.0 * ii.dmg.1 > sc && r >= d) {
                            w = Some((*it, ii.range, ii.dmg.0 * ii.dmg.1));
                        }
                    }
                }
                match w {
                    Some((it, r, sc)) => (r, Some(it), sc),
                    None => continue,
                }
            };
            if range < d {
                continue;
            }
            if best.as_ref().is_none_or(|b| score > b.2) {
                best = Some((a, weapon, score));
            }
        }
        best.map(|b| (b.0, b.1))
    }

    /// The defence each of creature `i`'s strikes rolls against, with the skill it rolls: a
    /// held or natural weapon tests Defence up close and Dodge at range, a weaponless strike
    /// Resistance (RockCollector).
    pub fn strikes(&self, i: usize) -> Vec<(Skill, Skill)> {
        self.strike_options(i).into_iter().map(|s| (s.0, s.1)).collect()
    }

    /// Each strike creature `i` can make now: the skill it rolls, the defence it tests, and its
    /// damage dice. In the bog, light needs dew in the Star Pond (document 09).
    pub fn strike_options(&self, i: usize) -> Vec<(Skill, Skill, (i32, i32))> {
        let c = &self.cs[i];
        let mut v = Vec::new();
        for &(a, lvl) in c.info().abilities {
            let ai = ability(a);
            if c.level < lvl || !c.has_ability(a) || ai.kind != AKind::Attack {
                continue;
            }
            if c.team == Team::Hold && !self.light_fed(a) {
                continue;
            }
            if ai.weapons.is_empty() {
                let def = if !ai.natural {
                    Skill::Resistance
                } else if ai.range > 1 {
                    Skill::Dodge
                } else {
                    Skill::Defense
                };
                v.push((ai.skill, def, ai.dmg));
            } else {
                for (_, it) in &c.gear {
                    let ii = item(*it);
                    if let Some(ws) = ii.weapon.filter(|ws| ai.weapons.contains(ws)) {
                        v.push((weapon_skill(ws), if ii.range > 1 { Skill::Dodge } else { Skill::Defense }, ii.dmg));
                    }
                }
            }
        }
        v
    }

    /// Whether the Hold can use this strike as far as its fuel goes: in the bog, the axolotls'
    /// lightning and pond light each burn a dew of the Star Pond's (document 09).
    pub fn light_fed(&self, a: Ability) -> bool {
        if !self.bog_like() || !matches!(a, Ability::Lightning | Ability::PondLight) {
            return true;
        }
        self.find_bld(BKind::StarPond).is_some_and(|p| self.b(p).has(Item::Dew) > 0)
    }

    /// Whether creature `i` can hurt `target` at all: whether its best strike hits on better
    /// than a natural 20 (d20 + skill against 10 + the defence it tests). Heroes don't take on
    /// what they can't hurt, and say so on rewards: CAN'T HURT IT.
    /// Whether creature `i` can hurt `target` well, for a pack's dread (document 10): its best
    /// strike hits on 14 or better (d20 + skill against 10 + the defence it tests), three times
    /// in ten. Stricter than `can_hurt`, so a lucky graze doesn't count.
    pub fn hurts_well(&self, i: usize, target: &Creature) -> bool {
        let c = &self.cs[i];
        self.strikes(i).iter().any(|&(s, d)| 14 + c.skill(s) > 10 + target.skill(d))
    }

    pub fn can_hurt(&self, i: usize, target: &Creature) -> bool {
        let c = &self.cs[i];
        self.strikes(i).iter().any(|&(s, d)| 19 + c.skill(s) > 10 + target.skill(d))
    }

    /// The nearest foe within `range` of creature `i` that it can hurt, for choosing a fight.
    pub fn nearest_hurtable(&self, i: usize, range: i32) -> Option<Id> {
        let c = &self.cs[i];
        self.cs
            .iter()
            .filter(|o| o.alive() && o.team != c.team && dist(o.pos, c.pos) <= range && !o.dug_in && !(o.kind == Kind::Gorf && o.inside.is_some()))
            .filter(|o| !(c.team == Team::Hold && o.team == Team::Wild && o.kind == Kind::Crow && dist(o.pos, c.pos) > 4))
            .filter(|o| self.can_hurt(i, o))
            .min_by_key(|o| dist(o.pos, c.pos))
            .map(|o| o.id)
    }

    /// The longest reach this creature has with any attack (ready or not).
    pub fn reach(&self, i: usize) -> i32 {
        let c = &self.cs[i];
        let mut r = 0;
        for &(a, lvl) in c.info().abilities {
            if c.level < lvl || !c.has_ability(a) || ability(a).kind != AKind::Attack {
                continue;
            }
            let ai = ability(a);
            if ai.weapons.is_empty() {
                r = r.max(ai.range);
            } else {
                for (_, it) in &c.gear {
                    if item(*it).weapon.is_some_and(|w| ai.weapons.contains(&w)) {
                        r = r.max(item(*it).range);
                    }
                }
            }
        }
        r
    }

    fn dice(&mut self, d: (i32, i32)) -> i32 {
        let mut s = 0;
        for _ in 0..d.0 {
            s += self.rng.r(1, d.1 + 1);
        }
        s
    }

    /// Strike a creature with an ability; returns the damage done.
    pub(crate) fn strike(&mut self, i: usize, a: Ability, weapon: Option<Item>, target: Id) -> i32 {
        let ai = ability(a);
        let t = self.t;
        let c = &mut self.cs[i];
        c.used.retain(|u| u.0 != a);
        c.used.push((a, t));
        c.busy = ai.cooldown.max(10) * 10;
        let me = c.id;
        let (skill, dmg, poison, ranged) = match weapon {
            Some(it) => {
                let ii = item(it);
                (weapon_skill(ii.weapon.unwrap()), ii.dmg, ii.poison, ii.range > 1)
            }
            // A creature's own weapon is ranged if it reaches (a crow's dropped stone).
            None => (ai.skill, ai.dmg, (0, 0), ai.natural && ai.range > 1),
        };
        let atk = self.cs[i].skill(skill);
        let tpos = self.c(target).pos;
        let mut victims = vec![target];
        if ai.radius > 0 {
            let team = self.cs[i].team;
            victims = self.cs.iter().filter(|o| o.alive() && o.team != team && dist(o.pos, tpos) <= ai.radius).map(|o| o.id).collect();
        } else if ai.targets > 1 {
            let team = self.cs[i].team;
            let pos = self.cs[i].pos;
            let mut more: Vec<Id> = self.cs.iter().filter(|o| o.alive() && o.team != team && o.id != target && dist(o.pos, pos) <= 1).map(|o| o.id).collect();
            more.truncate(ai.targets as usize - 1);
            victims.extend(more);
        }
        if (a == Ability::Lightning || a == Ability::PondLight) && self.bog_like() && self.cs[i].team == Team::Hold {
            if let Some(p) = self.find_bld(BKind::StarPond) {
                self.b_mut(p).add(Item::Dew, -1);
                if self.b(p).has(Item::Dew) <= 0 && !self.pond_dry {
                    self.pond_dry = true;
                    let at = self.b(p).centre();
                    self.news(format!("THE STAR POND IS DRY. {}'S LIGHT WENT OUT.", self.cs[i].name), at);
                }
            }
        }
        if a == Ability::Lightning || a == Ability::PondLight {
            self.events.push(Ev::Bolt);
        }
        let look = match a {
            Ability::Lightning => 2,
            Ability::PondLight => 3,
            _ if ranged => 1,
            _ => 0,
        };
        self.events.push(Ev::Shot(self.cs[i].pos, tpos, look));
        let mut total = 0;
        for v in victims {
            let Some(vi) = self.ci(v) else { continue };
            if !self.cs[vi].alive() {
                continue;
            }
            // A dreamer wakes when hit, with no vision.
            self.cs[vi].conds.retain(|c| c.0 != Cond::Dreaming);
            let roll = self.rng.r(1, 21);
            // A weapon strike, the creature's own (a beak, jaws) or held, rolls against Defence
            // up close and Dodge at range; a weaponless one against Resistance (RockCollector).
            let def_skill = if weapon.is_some() || ai.natural {
                if ranged {
                    Skill::Dodge
                } else {
                    Skill::Defense
                }
            } else {
                Skill::Resistance
            };
            let def = 10 + self.cs[vi].skill(def_skill);
            if roll != 20 && roll + atk <= def {
                // It shows how it failed, in RockCollector's words (document 08, section 6).
                let how = match def_skill {
                    Skill::Defense => 1,
                    Skill::Dodge => 2,
                    _ => 3,
                };
                self.events.push(Ev::Struck(self.cs[vi].pos, how));
                // A block, dodge or resist teaches nothing (Henry, 2026-11-30). RockCollector gave
                // the defender practice and experience, so a few toads blocked their way to
                // Defence 68 and level 57 and nothing could hurt them. Defences now come from
                // attributes, level, gear and conditions.
                continue;
            }
            let n = self.dice(dmg).max(if dmg.0 > 0 { 1 } else { 0 });
            total += n;
            if a != Ability::Lightning && a != Ability::PondLight {
                self.events.push(Ev::Hit);
            }
            if poison.0 > 0 {
                self.harm(i, vi, Cond::Poisoned, poison.0, poison.1, skill);
            }
            if let Some((cnd, base, max)) = ai.cond {
                self.harm(i, vi, cnd, base, max, ai.skill);
            }
            // Newt skin is poison (New): whatever bites a newt may be poisoned. Snakes are immune.
            if self.cs[vi].kind == Kind::Newt && !ranged && self.cs[i].kind != Kind::Snake && self.rng.r(0, 2) == 0 {
                add_cond(&mut self.cs[i], Cond::Poisoned, 2.0, 10.0);
            }
            // A heron that's hit calls its nest-mates within 15 squares (the demo, document 03).
            if matches!(self.cs[vi].kind, Kind::Heron | Kind::Shrike) {
                let (home, vp) = (self.cs[vi].home, self.cs[vi].pos);
                for k in 0..self.cs.len() {
                    let o = &self.cs[k];
                    if o.kind == self.cs[vi].kind && o.alive() && o.home == home && k != vi && dist(o.pos, vp) <= HERON_CALL && !matches!(o.task, Task::Hunt { .. }) {
                        self.cs[k].task = Task::Hunt { t: me };
                    }
                }
            }
            self.cs[vi].struck = Some((me, skill));
            self.hurt(vi, n, me);
        }
        total
    }

    /// Try to put a harmful condition on a creature (protection roll, RockCollector).
    pub(crate) fn harm(&mut self, i: usize, vi: usize, cnd: Cond, base: i32, max: i32, skill: Skill) {
        let ci = cond(cnd);
        let guard = ci.guard.map_or(0, |a| mod_of(self.cs[vi].attr(a)));
        // Protection from what it wears and from its own conditions (RockCollector).
        let v = &self.cs[vi];
        let from_items: i32 = v.gear.iter().flat_map(|g| item(g.1).protect.iter()).filter(|p| p.0 == cnd).map(|p| p.1).sum();
        let from_conds: i32 = v.conds.iter().flat_map(|c| cond(c.0).protect.iter()).filter(|p| p.0 == cnd).map(|p| p.1).sum();
        let prot = 10 + v.level + guard + from_items + from_conds;
        let roll = self.rng.r(1, 21) + self.cs[i].skill(skill);
        if roll >= prot {
            add_cond(&mut self.cs[vi], cnd, base as f32, max as f32);
        }
    }

    /// Damage a creature; it dies when its health runs out.
    pub(crate) fn hurt(&mut self, vi: usize, n: i32, by: Id) {
        if n <= 0 {
            return;
        }
        let t = self.t;
        let c = &mut self.cs[vi];
        c.dmg += n;
        c.last_hit = t;
        if let Some(h) = c.hits.iter_mut().find(|h| h.0 == by) {
            h.1 += n;
        } else {
            c.hits.push((by, n));
        }
        if c.dug_in && c.hp() > 0 {
            c.dug_in = false;
        }
        if c.hp() <= 0 {
            self.die(vi, Some(by));
        }
    }

    pub(crate) fn die(&mut self, vi: usize, by: Option<Id>) {
        if self.cs[vi].dead {
            return;
        }
        let c = self.cs[vi].clone();
        self.cs[vi].dead = true;
        // Let go of whatever it was doing.
        self.release(vi);
        let pos = c.pos;
        self.events.push(Ev::Died(c.kind, c.team == Team::Hold));
        // A fallen hero still counts against a pack's dread for 30 seconds (document 10).
        if c.team == Team::Hold && c.hero() {
            self.fallen.push((pos, self.t));
        }
        // The Underbrush (document 10): when the last of a pack dies, its lair falls.
        if let Some(lair) = c.home.and_then(|h| self.bi(h)).filter(|&bi| self.bs[bi].pack > 0 && !self.bs[bi].dead) {
            let lid = self.bs[lair].id;
            if !self.cs.iter().any(|o| o.alive() && o.home == Some(lid)) {
                self.bs[lair].hatching = None;
                let hp = self.bs[lair].hp;
                let name = World::the(bld(self.bs[lair].kind).name);
                self.damage_bld(lair, hp.max(1), by);
                let at = self.bs[lair].centre();
                self.news(format!("THE LAST OF ITS PACK IS DEAD. {name} FALLS."), at);
            }
        }
        // The killer's experience.
        if let Some(k) = by.and_then(|k| self.ci(k)) {
            let enc = 10 + c.level;
            // The kill teaches the skill the killing blow used, not the first weapon carried.
            let ws = c.struck.filter(|s| Some(s.0) == by).map(|s| s.1);
            self.gain(k, ws, enc);
        }
        // Anyone it swallowed comes out alive.
        for o in self.cs.iter_mut() {
            if o.swallowed.is_some_and(|s| s.0 == c.id) {
                o.swallowed = None;
                o.inside = None;
                o.pos = pos;
                o.from = pos;
                o.said = "SAVED FROM THE SNAKE".into();
            }
        }
        if let Some(h) = c.swallowed_husk.clone() {
            let mut h = h;
            h.pos = pos;
            h.since = self.t;
            self.husks.push(h);
        }
        if c.team == Team::Hold {
            self.stats.deaths += 1;
            let killer = by.and_then(|b| self.cs.iter().find(|x| x.id == b)).map(|x| x.info().name);
            // Where: by a lair if it was near one, so the Elder can see why (document 07).
            let lair = self.bs.iter().filter(|b| !b.dead && b.team != Team::Hold && b.dist_to(pos) <= 12).min_by_key(|b| b.dist_to(pos)).map(|b| b.id);
            let place = if let Some(l) = lair {
                format!(" BY {}", self.lair_name(l))
            } else if self.map.wet(pos.0, pos.1) {
                " IN THE WATER".to_string()
            } else if !self.map.damp(pos.0, pos.1) {
                " ON DRY GROUND".to_string()
            } else {
                String::new()
            };
            let line = match killer {
                Some(k) => format!("{} TOOK {}{place}.", with_a(k), c.name),
                None => format!("{} THE {} HAS FALLEN{place}.", c.name, c.info().name),
            };
            if c.hero() {
                self.news(line, pos);
            } else {
                self.say(line);
            }
            // For the end account: what killed it, near what, on what reward (document 07).
            let near = self.bs.iter().filter(|b| !b.dead && !b.site && b.dist_to(pos) <= 15).min_by_key(|b| (b.team == Team::Hold) as i32 * 100 + b.dist_to(pos)).map(|b| b.kind);
            let dew = match c.task {
                Task::Reward { f } => self.flags.iter().find(|x| x.id == f).map_or(0, |x| x.dew),
                _ => 0,
            };
            let killer_kind = by.and_then(|b| self.cs.iter().find(|x| x.id == b)).map(|x| x.kind);
            self.chronicle.push(Rec::Fell { t: self.t, name: c.name.clone(), hero: c.hero(), killer: killer_kind, near, dew });
            if c.carry.is_some() {
                // Already dropped by release.
            }
            // Friends take it hard (document 01).
            let killer_kind = by.and_then(|b| self.cs.iter().find(|x| x.id == b)).map(|x| x.kind);
            for o in self.cs.iter_mut() {
                if o.friend == Some(c.id) {
                    o.friend = None;
                    if o.trait_ == Trait::Bold {
                        o.grudge = killer_kind;
                    }
                }
            }
            // A husk, with its purse still in it, unless a snake swallowed it.
            if c.swallowed.is_none() {
                let id = self.new_id();
                let mut was = c.clone();
                was.dead = false;
                was.dmg = 0;
                was.conds.clear();
                was.task = Task::Idle { until: 0 };
                self.husks.push(Husk { id, pos, was: Box::new(was), since: self.t, claim: None, gone: false, home: false });
            }
        } else {
            self.stats.kills += 1;
            if let Some(o) = c.orb {
                self.drop_item(pos, o, 1);
                self.say(format!("{} FELL, CARRYING {}.", with_a(c.info().name), with_a(&self.item_name(o))));
            }
            let dew = match c.kind {
                Kind::Heron | Kind::Shrike => 3,
                Kind::Snake => 2,
                Kind::Turtle => 10,
                Kind::Wisp => c.drained,
                Kind::Crow => 0,
                _ => 0,
            };
            if let Some((it, n)) = c.carry {
                self.drop_item(pos, it, n);
            }
            if dew > 0 {
                self.drop_item(pos, Item::Dew, dew);
            }
            // A freed spirit goes home to the Star Pond to be regrown.
            if c.kind == Kind::Wisp && c.name.starts_with("SPIRIT OF ") {
                if let Some(h) = self.husks.iter_mut().find(|h| h.gone && h.was.id == c.drained as u32 + 0 && false) {
                    h.gone = false;
                }
                self.free_spirit(&c);
            }
            // Attack rewards on it are paid.
            self.pay_attack(RTarget::Creature(c.id), &c.hits);
        }
    }

    fn free_spirit(&mut self, c: &Creature) {
        if let Some(sp) = self.find_bld(BKind::StarPond) {
            let door = self.b(sp).door();
            if let Some(h) = self.husks.iter_mut().find(|h| h.gone && h.was.name == c.name.trim_start_matches("SPIRIT OF ")) {
                h.gone = false;
                h.pos = door;
                h.home = true;
                h.since = self.t;
                self.say(format!("{} IS FREE, AND GOES HOME TO THE STAR POND.", c.name.trim_start_matches("SPIRIT OF ")));
            }
        }
    }

    /// Drop claims and carried things when a task ends badly.
    pub(crate) fn release(&mut self, i: usize) {
        let me = self.cs[i].id;
        match self.cs[i].task.clone() {
            Task::Deliver { .. } => self.cancel_delivery(i),
            Task::Harvest { s } | Task::Plant { s } => {
                if self.spots[s].claim == Some(me) {
                    self.spots[s].claim = None;
                }
            }
            Task::Tend { s, .. } => {
                if self.spots[s].tender == Some(me) {
                    self.spots[s].tender = None;
                }
            }
            Task::Craft { b, until, .. } => {
                if let Some(bi) = self.bi(b) {
                    if self.bs[bi].crafter == Some(me) {
                        self.bs[bi].crafter = None;
                        // Inputs taken for an unfinished craft are lost.
                        let _ = until;
                    }
                }
            }
            Task::Repair { b } => {
                if let Some(bi) = self.bi(b) {
                    self.bs[bi].repairers.retain(|r| *r != me);
                }
            }
            Task::CarryHusk { h, .. } => {
                let pos = self.cs[i].pos;
                if let Some(hk) = self.husks.iter_mut().find(|x| x.id == h) {
                    hk.claim = None;
                    hk.pos = pos;
                }
            }
            Task::PickUp { g, .. } => {
                if self.ground[g].claim == Some(me) {
                    self.ground[g].claim = None;
                }
            }
            Task::Steal { g, h } => {
                if let Some(g) = g {
                    if self.ground[g].claim == Some(me) {
                        self.ground[g].claim = None;
                    }
                }
                if let Some(h) = h {
                    if let Some(hk) = self.husks.iter_mut().find(|x| x.id == h) {
                        hk.claim = None;
                    }
                }
            }
            _ => {}
        }
        // An enemy that has just finished taking something (a crow, a wisp) keeps it, to carry it
        // home; it used to drop it again here, so the crows' roost never filled. Anyone
        // interrupted mid-task drops what they carry.
        let finished = matches!(self.cs[i].task, Task::Idle { .. });
        let keeps = finished && self.cs[i].team != Team::Hold && !self.cs[i].dead && self.cs[i].inside.is_none();
        if !keeps {
            if let Some((it, n)) = self.cs[i].carry.take() {
                let pos = self.cs[i].pos;
                self.drop_item(pos, it, n);
            }
        }
        self.cs[i].task = Task::Idle { until: 0 };
        self.cs[i].path.clear();
    }

    /// Hit a building (RockCollector's demolition multiplier).
    pub(crate) fn strike_bld(&mut self, i: usize, a: Ability, weapon: Option<Item>, b: Id) {
        let ai = ability(a);
        let t = self.t;
        {
            let c = &mut self.cs[i];
            c.used.retain(|u| u.0 != a);
            c.used.push((a, t));
            c.busy = ai.cooldown.max(10) * 10;
        }
        let Some(bi) = self.bi(b) else { return };
        // A pack's lair can't be broken while any of its pack lives; it falls with the last of
        // them (document 10).
        let lid = self.bs[bi].id;
        if self.bs[bi].pack > 0 && self.cs.iter().any(|c| c.alive() && c.home == Some(lid)) {
            self.events.push(Ev::Struck(self.bs[bi].centre(), 1));
            return;
        }
        let diff = bld(self.bs[bi].kind).demolition;
        let roll = self.rng.r(1, 21);
        let r = roll + self.cs[i].skill(Skill::Demolition);
        // Melee weapons, a creature's own included, start at 2 (RockCollector).
        let mut mult = match weapon {
            Some(it) if item(it).range <= 1 => 2,
            Some(_) => 1,
            None if ai.natural && ai.range <= 1 => 2,
            None => 1,
        };
        for k in [0, 10, 20] {
            if r >= diff + k {
                mult += 1;
            }
        }
        if roll == 20 {
            mult += 1;
        }
        let dmg = weapon.map_or(ai.dmg, |it| item(it).dmg);
        let n = self.dice(dmg) * mult;
        self.events.push(Ev::Hit);
        let ranged = weapon.is_some_and(|it| item(it).range > 1);
        let to = self.bs[bi].centre();
        self.events.push(Ev::Shot(self.cs[i].pos, to, if ranged { 1 } else if weapon.is_none() && ai.range > 1 { 2 } else { 0 }));
        let me = self.cs[i].id;
        // Each blow teaches demolition as before, but gives only a point of experience: the
        // lair's worth comes when it falls (document 07; it was up to a level a blow).
        if self.cs[i].team == Team::Hold {
            let c = &mut self.cs[i];
            let cur = c.skills[Skill::Demolition as usize];
            c.skills[Skill::Demolition as usize] += ((diff - 8).max(1) as f32).ln().max(0.0) / (cur + 1.0);
        }
        self.gain(i, None, 10);
        self.damage_bld(bi, n, Some(me));
    }

    pub(crate) fn damage_bld(&mut self, bi: usize, n: i32, by: Option<Id>) {
        if n <= 0 || self.bs[bi].dead {
            return;
        }
        let t = self.t;
        let b = &mut self.bs[bi];
        b.hp -= n;
        b.struck_at = Some(t);
        if let Some(by) = by {
            if let Some(h) = b.hits.iter_mut().find(|h| h.0 == by) {
                h.1 += n;
            } else {
                b.hits.push((by, n));
            }
        }
        if b.hp > 0 {
            return;
        }
        b.hp = 0;
        b.dead = true;
        let b = b.clone();
        for y in b.pos.1..b.pos.1 + b.fp.1 {
            for x in b.pos.0..b.pos.0 + b.fp.0 {
                if on_map(x, y) {
                    self.map.occ[idx(x, y)] = 0;
                }
            }
        }
        self.events.push(Ev::Built(b.kind));
        let p = b.door();
        if b.site {
            // A site's cost is set aside where it's built from until it all arrives: give it back.
            // (It used to stay set aside for the rest of the game.)
            if let Some(si) = b.src.and_then(|s| self.bi(s)) {
                for (it, n) in bld(b.kind).cost {
                    self.bs[si].reserve(*it, -n);
                }
            }
            self.news(format!("THE SITE FOR THE {} WAS DESTROYED.", bld(b.kind).name.trim_start_matches("THE ")), b.centre());
        } else if b.team == Team::Hold {
            let by_kind = by.and_then(|x| self.ci(x)).map(|k| self.cs[k].kind);
            // Say by what, and where, so the Elder knows which and why (document 07).
            let dir = self.direction(b.centre());
            let place = if dir == "NEARBY" { "BY THE HALL".to_string() } else { format!("TO THE {dir}") };
            let name = World::the(bld(b.kind).name);
            let line = match by_kind {
                Some(k) => format!("{} DESTROYED {name} {place}.", with_a(kind(k).name)),
                None => format!("{name} {place} HAS BEEN DESTROYED."),
            };
            self.news(line, b.centre());
            self.chronicle.push(Rec::Lost { t: self.t, k: b.kind, by: by_kind });
            // Its folk lose their home; they move in elsewhere if there's room (document 01).
            let ids: Vec<Id> = self.cs.iter().filter(|c| c.home == Some(b.id)).map(|c| c.id).collect();
            for c in ids {
                let k = self.c(c).kind;
                let other = self.bs.iter().find(|o| o.id != b.id && !o.dead && o.team == Team::Hold && o.info().houses.iter().any(|h| h.0 == k)).map(|o| o.id);
                self.c_mut(c).home = other;
            }
            // Stock spills on the ground.
            for (it, n) in b.stock.clone() {
                self.drop_item(p, it, n);
            }
        } else {
            // Credit whoever did most of it.
            let top = b.hits.iter().max_by_key(|h| h.1).and_then(|h| self.cs.iter().find(|c| c.id == h.0)).map(|c| c.name.clone());
            let lair = self.lair_name(b.id);
            match top {
                Some(n) => self.news(format!("{n} DESTROYED {lair}."), b.centre()),
                None => self.news(format!("{lair} IS DESTROYED."), b.centre()),
            }
            self.chronicle.push(Rec::Cleared { t: self.t, k: b.kind });
            // The lair's worth, shared by how much each hit it (document 07).
            let worth = (bld(b.kind).demolition - 9).max(0).pow(2) * LAIR_XP;
            let total: i32 = b.hits.iter().map(|h| h.1).sum();
            for (id, n) in b.hits.clone() {
                if let Some(i) = self.ci(id) {
                    self.lump_xp(i, worth * n / total.max(1));
                }
            }
            // Gorf answers a cleared nest (document 07).
            if matches!(b.kind, BKind::Nest | BKind::LoneNest) {
                self.stirs.push(Force::Herons);
            }
            for (it, n) in b.stock.clone() {
                self.drop_item(p, it, n);
            }
            if b.kind == BKind::CrowRoost && self.scen == Scen::Starfall {
                if let Some(bi) = self.bi(b.id) {
                    self.bs[bi].back_at = self.t + ROOST_BACK;
                }
            }
            // A cleared leech pool keeps new ones away for a while (document 03).
            if b.kind == BKind::LeechPool {
                if let Some(bi) = self.bi(b.id) {
                    self.bs[bi].back_at = self.t + LEECH_BACK;
                }
            }
            // In the bog every outlying lair holds a Sun Orb: clearing lairs is how the Hold gets
            // more light (document 09).
            if self.bog_like() && matches!(b.kind, BKind::Nest | BKind::LoneNest | BKind::GorfStone | BKind::Wallow | BKind::Rookery | BKind::WispRing) {
                self.drop_item(p, Item::SunOrb, 1);
            } else if b.kind == BKind::Nest && self.scen != Scen::Starfall && self.rng.r(0, 2) == 0 {
                let o = [Item::SunOrb, Item::ClargentOrb, Item::MeteorOrb][self.rng.r(0, 3) as usize];
                self.drop_item(p, o, 1);
            }
            if b.kind == BKind::GorfStone {
                // In the bog it also pulls the citadel's curse back (document 09).
                if self.scen == Scen::Bog {
                    self.bog_curse = (self.bog_curse - BOG_CURSE_STEP).max(BOG_CURSE_START);
                }
                for i in 0..self.map.curse.len() {
                    if self.map.curse[i] != u32::MAX && self.map.curse[i] > 0 {
                        self.map.curse[i] = self.map.curse[i].min(MINUTE);
                    }
                }
            }
            if b.kind == BKind::LeechPool {
                for v in self.map.leech.iter_mut() {
                    if *v == b.id + 1 {
                        *v = 0;
                    }
                }
            }
            // Its creatures scatter: they lose their home.
            for c in self.cs.iter_mut() {
                if c.home == Some(b.id) {
                    c.home = None;
                    if c.inside == Some(b.id) {
                        c.inside = None;
                    }
                }
            }
            self.pay_attack(RTarget::Bldg(b.id), &b.hits);
        }
    }

    // ---- conditions

    pub(crate) fn conditions_tick(&mut self, i: usize) {
        let t = self.t;
        let pos = self.cs[i].pos;
        // Swallowed: out of play, and dies if the snake isn't killed in time.
        if let Some((snake, until)) = self.cs[i].swallowed {
            if t >= until {
                let mut was = self.cs[i].clone();
                self.cs[i].dead = true;
                self.cs[i].swallowed = None;
                was.inside = None;
                was.swallowed = None;
                was.dead = false;
                was.dmg = 0;
                was.conds.clear();
                let id = self.new_id();
                let h = Husk { id, pos, was: Box::new(was), since: t, claim: None, gone: false, home: false };
                if let Some(si) = self.ci(snake) {
                    self.cs[si].swallowed_husk = Some(h);
                }
                self.stats.deaths += 1;
            }
            return;
        }
        // Dry (New): gained on dry ground, lost on damp ground, cleared in water.
        let dry = self.cs[i].info().dry;
        if dry != DryClass::Never && self.cs[i].inside.is_none() {
            let wet = self.map.wet(pos.0, pos.1);
            let damp = self.map.damp(pos.0, pos.1) || self.raining_at(pos);
            let cursed = self.map.cursed(pos.0, pos.1);
            let mut per = dry_ticks(dry) as u32;
            if is_night(t) && !cursed {
                per *= 3;
            }
            if self.weather.dry {
                per /= 2;
            }
            if self.cs[i].dry_half() {
                per *= 2;
            }
            if self.cs[i].dug_in {
                per *= 4;
            }
            if wet {
                if t % 30 == 0 {
                    sub_cond(&mut self.cs[i], Cond::Dry, 1.0);
                }
            } else if damp && !cursed {
                if t % 400 == 0 {
                    sub_cond(&mut self.cs[i], Cond::Dry, 1.0);
                }
            } else if per > 0 && (t + self.cs[i].id) % per == 0 {
                add_cond(&mut self.cs[i], Cond::Dry, 1.0, 99.0);
            }
            // Leeches: picked up standing in infested water, shaken off on dry ground.
            let li = idx(pos.0, pos.1);
            if on_map(pos.0, pos.1) && self.map.leech[li] != 0 && wet && t % 150 == 0 {
                add_cond(&mut self.cs[i], Cond::Leeched, 1.0, 3.0);
            }
            // Dry ground shakes leeches off fast; out of the water they drop off slowly anyway.
            if !damp && t % 150 == 0 || !wet && t % 600 == 0 {
                sub_cond(&mut self.cs[i], Cond::Leeched, 1.0);
            }
        }
        // Stacks fade (RockCollector), damage and healing over time.
        let mut hurt = 0;
        let mut ended_dream = false;
        {
            let c = &mut self.cs[i];
            for e in c.conds.iter_mut() {
                let ci = cond(e.0);
                if ci.every > 0 && (t as i32) % ci.every == 0 {
                    let k = if e.0 == Cond::Leeched { e.1.floor() as i32 } else { 1 };
                    hurt += ci.dmg * k;
                }
                if ci.duration > 0 {
                    e.2 += e.1.ceil() as i32;
                    if e.2 >= ci.duration {
                        let gone = (e.2 / ci.duration) as f32;
                        e.2 %= ci.duration;
                        e.1 -= gone;
                        if e.0 == Cond::Dreaming && e.1 <= 0.0 {
                            ended_dream = true;
                        }
                    }
                }
            }
            c.conds.retain(|e| e.1 > 0.0);
        }
        if hurt > 0 {
            self.hurt(i, hurt, 0);
        } else if hurt < 0 {
            let c = &mut self.cs[i];
            c.dmg = (c.dmg + hurt).max(0);
        }
        if self.cs[i].dead {
            return;
        }
        if ended_dream {
            self.wake_with_vision(i);
        }
        // Death when any attribute reaches 0 (RockCollector): drying can kill.
        if (0..6).any(|a| self.cs[i].attr(a) <= 0) {
            let name = self.cs[i].name.clone();
            if self.cs[i].stacks(Cond::Dry) > 0.0 {
                self.say(format!("{name} DRIED OUT."));
            }
            self.die(i, None);
        }
    }

    fn wake_with_vision(&mut self, i: usize) {
        // An orb carrier, or the next raid (document 01).
        let pos = self.cs[i].pos;
        let carriers: Vec<Id> = self.cs.iter().filter(|c| c.alive() && c.orb.is_some() && c.team == Team::Gorf).map(|c| c.id).collect();
        let next_raid = self.next_assault().map(|a| (a.at, a.from));
        let pick_orb = !carriers.is_empty() && (next_raid.is_none() || self.rng.r(0, 2) == 0);
        let name = self.cs[i].name.clone();
        if pick_orb {
            let c = *carriers.iter().min_by_key(|c| dist(self.c(**c).pos, pos)).unwrap();
            let (k, o) = (self.c(c).kind, self.c(c).orb.unwrap());
            self.cs[i].dreamt = Some(Vision::Orb(c));
            self.say(format!("{name} DREAMT OF {} WITH {}.", with_a(kind(k).name), with_a(item(o).name)));
        } else if let Some((when, nest)) = next_raid {
            self.cs[i].dreamt = Some(Vision::Raid(nest, when));
            self.say(format!("{name} DREAMT OF GORF'S ASSAULT FROM {}, IN {}.", self.lair_name(nest), clock(when.saturating_sub(self.t))));
        }
        self.events.push(Ev::Hint(5));
    }
}

pub fn add_cond(c: &mut Creature, cnd: Cond, n: f32, max: f32) {
    if let Some(e) = c.conds.iter_mut().find(|e| e.0 == cnd) {
        e.1 = (e.1 + n).min(max.max(e.1));
    } else {
        c.conds.push((cnd, n.min(max), 0));
    }
}

pub fn sub_cond(c: &mut Creature, cnd: Cond, n: f32) {
    if let Some(e) = c.conds.iter_mut().find(|e| e.0 == cnd) {
        e.1 -= n;
    }
    c.conds.retain(|e| e.1 > 0.0);
}
