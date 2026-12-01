//! The economy (documents 01 and 02): spots ripen and are picked, folk carry things to stock
//! levels, makers craft, sites gather their materials and are dug up, and buildings hatch.

use super::*;

impl World {
    // ---- spots

    pub(crate) fn grow_spots(&mut self) {
        let t = self.t;
        let dt = day_tick(t);
        let rain = self.weather.rain;
        let dry_spell = self.weather.dry;
        for si in 0..self.spots.len() {
            let owner = self.spots[si].owner;
            // A wild patch ripens on its own (document 07); a building's spots only while it stands.
            if owner != WILD {
                let Some(bi) = self.bi(owner) else { continue };
                if !self.bs[bi].done() {
                    continue;
                }
            }
            let s = &self.spots[si];
            let pos = s.pos;
            let info = spot(s.kind);
            let open = !self.map.damp(pos.0, pos.1) && !self.raining_at(pos);
            let _ = (rain, dry_spell);
            let grows = self.spot_why_not(&self.spots[si]).is_none();
            let s = &mut self.spots[si];
            if s.state == 3 && t >= s.gone_until {
                s.state = 1;
                s.progress = 0;
            }
            if s.state == 1 {
                if grows {
                    s.progress += if s.tender.is_some() { 15 * TEND_PCT / 100 } else { 15 };
                    if s.progress >= info.ripen {
                        s.state = 2;
                        s.ripe_since = t;
                    }
                }
            }
            if s.state == 2 && s.claim.is_none() {
                // Dew dries at noon on open ground; puffballs burst at dawn.
                if s.kind == SpotKind::Fern && open && dt / 15 == NOON / 15 {
                    s.state = 1;
                    s.progress = 0;
                }
                if s.kind == SpotKind::Puff && dt < 15 {
                    s.state = 1;
                    s.progress = 0;
                }
            }
        }
    }

    /// How many of a procession's wisps haunt a building (document 08). While any do, it stops
    /// working: no hatching, no crafting, nothing carried in or out.
    pub fn haunted(&self, b: Id) -> usize {
        let Some(bi) = self.bi(b) else { return 0 };
        let bb = &self.bs[bi];
        self.cs.iter().filter(|c| c.alive() && c.kind == Kind::Wisp && c.wave && c.aim == Some(b) && bb.dist_to(c.pos) <= 2).count()
    }

    /// What a pick of this spot gives when nothing has drained it.
    pub fn pick_yield(&self, s: &Spot) -> i32 {
        let owner = if s.owner == WILD { None } else { self.bi(s.owner).map(|bi| self.bs[bi].kind) };
        let n = spot_yield(owner, s.kind);
        // Under the Underbrush's canopy ferns get half the light, and give half their dew
        // (document 10).
        if self.shaded(s.kind) {
            (n * SHADE_QUARTERS + 3) / 4
        } else {
            n
        }
    }

    /// A dew fountain's gift to a hero (Henry, 2026-11-30): if a running fountain stands, and
    /// the hero is short of dew for the best thing it could buy (something in stock, in a slot it
    /// has, better than what it carries), and the Hall's free dew can make up the difference, the
    /// fountain and how much. At most `FOUNTAIN_MAX`, once every `FOUNTAIN_EVERY` per hero.
    pub fn fountain_gift(&self, i: usize) -> Option<(Id, i32)> {
        let c = &self.cs[i];
        if !c.hero() || c.team != Team::Hold || c.fountain_at.is_some_and(|f| self.t < f + FOUNTAIN_EVERY) {
            return None;
        }
        let fountain = self.bs.iter().filter(|b| b.kind == BKind::DewFountain && b.done() && b.flowing).min_by_key(|b| b.dist_to(c.pos)).map(|b| b.id)?;
        let mut want: Option<(i32, i32)> = None;
        for slot in c.info().slots {
            let cur = c.gear(*slot).map_or(0, |it| item(it).lvl);
            for b in self.bs.iter().filter(|b| b.team == Team::Hold && b.done()) {
                for (it, n) in &b.stock {
                    let ii = item(*it);
                    if *n <= b.reserved(*it) || ii.slot != Some(slot.takes()) || ii.lvl <= cur {
                        continue;
                    }
                    if want.is_none_or(|w| ii.lvl > w.0) {
                        want = Some((ii.lvl, ii.price));
                    }
                }
            }
        }
        let (_, price) = want?;
        let short = price - c.purse;
        if short <= 0 || short > FOUNTAIN_MAX || short > self.free_dew() {
            return None;
        }
        Some((fountain, short))
    }

    /// A hero at a dew fountain takes what it's short of from the Hall's dew; the drops arc from
    /// the fountain to it.
    pub(crate) fn do_fountain(&mut self, i: usize, b: Id) -> bool {
        let Some(bi) = self.bi(b).filter(|bi| !self.bs[*bi].dead) else { return true };
        let door = self.bs[bi].door();
        if !self.approach(i, door, 1) {
            return false;
        }
        if let (Some((_, n)), Some(hall)) = (self.fountain_gift(i), self.hall()) {
            self.b_mut(hall).add(Item::Dew, -n);
            let c = &mut self.cs[i];
            c.purse += n;
            c.fountain_at = Some(self.t);
            c.said = "FILLED ITS PURSE".into();
            self.events.push(Ev::Shot(self.bs[bi].centre(), self.cs[i].pos, 4));
            self.cs[i].busy = 30;
        }
        true
    }

    /// Whether a spot of this kind is shaded: ferns, under the Underbrush's canopy.
    pub fn shaded(&self, k: SpotKind) -> bool {
        self.scen == Scen::Underbrush && k == SpotKind::Fern
    }

    /// Why a spot isn't ripening just now, or None if it is: a spot ripens only while its ground
    /// is damp (rain, damp ground or night; document 01), puffballs only at night, no fern on
    /// open ground in a dry spell, and nothing on Gorf's cursed ground.
    pub fn spot_why_not(&self, s: &Spot) -> Option<&'static str> {
        let pos = s.pos;
        let open = !self.map.damp(pos.0, pos.1) && !self.raining_at(pos);
        let night = is_night(self.t);
        if self.map.cursed(pos.0, pos.1) {
            return Some("GORF'S CURSE STOPS IT");
        }
        match spot(s.kind).when {
            When::Night if !night => Some("IT GROWS ONLY AT NIGHT"),
            When::Damp if !(self.weather.rain || !open || night) => Some("IT GROWS WHEN DAMP: RAIN, DAMP GROUND OR NIGHT"),
            _ if self.weather.dry && open && s.kind == SpotKind::Fern => Some("THE DRY SPELL STOPS IT"),
            _ => None,
        }
    }

    pub fn raining_at(&self, p: (i32, i32)) -> bool {
        self.weather.rain || self.rain_at.iter().any(|r| r.1 > self.t && dist(r.0, p) <= spell(Spell::RainCall).radius)
    }

    // ---- stock levels

    pub fn want(&self, b: &Building, i: Item) -> i32 {
        if b.kind == BKind::Hall && i == Item::Dew {
            return 0;
        }
        b.keep(i) + b.reserved(i) - b.has(i) - b.coming(i)
    }

    pub fn spare(&self, b: &Building, i: Item) -> i32 {
        if !b.done() {
            return 0;
        }
        if b.kind == BKind::Hall && i == Item::Dew {
            return b.has(i) - b.reserved(i);
        }
        b.has(i) - b.keep(i) - b.reserved(i)
    }

    /// How many of an item the Hold wants delivered, less what's lying ready to carry.
    pub fn total_want(&self, i: Item) -> i32 {
        let w: i32 = self.bs.iter().filter(|b| b.team == Team::Hold && !b.dead && (b.done() || !b.res.is_empty())).map(|b| self.want(b, i).max(0)).sum();
        let lying: i32 = self.ground.iter().filter(|g| !g.gone && g.item == i && g.claim.is_none()).map(|g| g.n).sum();
        w - lying
    }

    /// The nearest source for a building's want: on the ground, a building's spare stock, or along
    /// a transport route.
    fn source_for(&self, item: Item, dst: &Building, pos: (i32, i32)) -> Option<(Src, i32, (i32, i32))> {
        let mut best: Option<(i32, Src, i32, (i32, i32))> = None;
        for (gi, g) in self.ground.iter().enumerate() {
            if g.gone || g.item != item || g.claim.is_some() || self.map.cursed(g.pos.0, g.pos.1) && false {
                continue;
            }
            // Starfall: folk carry a star only near the Hold, and never a sunk one (document 06).
            if self.scen == Scen::Starfall && is_orb(item) && (self.sunk(g.pos) || !self.near_hold(g.pos, FOLK_STAR_RANGE)) {
                continue;
            }
            let d = dist(pos, g.pos) + dist(g.pos, dst.door());
            if best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, Src::Ground(gi), g.n, g.pos));
            }
        }
        for b in self.bs.iter() {
            if b.id == dst.id || b.team != Team::Hold || !b.done() || self.haunted(b.id) > 0 {
                continue;
            }
            let mut have = self.spare(b, item);
            if b.routes.contains(&dst.id) {
                have = have.max(b.has(item) - b.reserved(item));
            }
            if have > 0 {
                let d = dist(pos, b.door()) + dist(b.door(), dst.door());
                if best.as_ref().is_none_or(|x| d < x.0) {
                    best = Some((d, Src::Stock(b.id), have, b.door()));
                }
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }

    /// What a carrier should take where: the first unmet want, then spare dew to the Hall.
    pub(crate) fn find_delivery(&self, i: usize) -> Option<Task> {
        let pos = self.cs[i].pos;
        // Building sites are served in the order they were placed: for each item, only the
        // building the earliest short site is built from may be brought that item for its sites.
        // Everything else (hatching, stock levels) keeps its turn as before; putting all sites
        // first starved hatching and gear, and the scripted Elder won 0 of 10.
        let shares = self.site_shares(true);
        let mut first: Vec<(Item, Id)> = Vec::new();
        let mut site_short: Vec<((Id, Item), i32)> = Vec::new();
        for &(bi, item, share, cost) in &shares {
            let short = cost - share;
            let Some(src) = self.bs[bi].src.filter(|s| self.bi(*s).is_some_and(|si| self.bs[si].done())) else { continue };
            if short <= 0 {
                continue;
            }
            if !first.iter().any(|f| f.0 == item) {
                first.push((item, src));
            }
            match site_short.iter_mut().find(|e| e.0 == (src, item)) {
                Some(e) => e.1 += short,
                None => site_short.push(((src, item), short)),
            }
        }
        let mut order: Vec<&Building> = self
            .bs
            .iter()
            .filter(|b| b.team == Team::Hold && !b.dead && (b.done() || !b.res.is_empty()) && self.haunted(b.id) == 0)
            .collect();
        order.sort_by_key(|b| (b.res.is_empty() as i32, dist(pos, b.door())));
        for dst in order {
            let items: Vec<Item> = dst.keeps.iter().map(|k| k.0).chain(dst.res.iter().map(|r| r.0)).collect();
            for item in items {
                let mut w = self.want(dst, item);
                // What its sites lack waits until they're first in line for this item.
                if !first.iter().any(|f| f.0 == item && f.1 == dst.id) {
                    w -= site_short.iter().find(|e| e.0 == (dst.id, item)).map_or(0, |e| e.1);
                }
                if w <= 0 {
                    continue;
                }
                if let Some((src, have, _)) = self.source_for(item, dst, pos) {
                    let cap = if item == Item::Dew { 10 } else { 1 };
                    let n = w.min(have).min(cap);
                    if n > 0 {
                        return Some(Task::Deliver { item, n, src, dst: dst.id, picked: false });
                    }
                }
            }
        }
        // Starfall: stars lying near the Hold go to the Star Pond before any spare dew.
        if self.scen == Scen::Starfall {
            if let Some(sp) = self.star_pond() {
                let star = self
                    .ground
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| !g.gone && is_orb(g.item) && g.claim.is_none() && !self.sunk(g.pos) && self.near_hold(g.pos, FOLK_STAR_RANGE))
                    .min_by_key(|(_, g)| dist(g.pos, pos))
                    .map(|(gi, g)| (gi, g.item, g.n));
                if let Some((gi, it, n)) = star {
                    return Some(Task::Deliver { item: it, n, src: Src::Ground(gi), dst: sp, picked: false });
                }
            }
        }
        // Spare dew goes to the Hall, which keeps whatever no one else wants, unless it's haunted.
        let hall = self.hall().filter(|h| self.haunted(*h) == 0)?;
        let mut best: Option<(i32, Src, i32)> = None;
        for (gi, g) in self.ground.iter().enumerate() {
            if !g.gone && g.item == Item::Dew && g.claim.is_none() {
                let d = dist(pos, g.pos);
                if best.as_ref().is_none_or(|b| d < b.0) {
                    best = Some((d, Src::Ground(gi), g.n));
                }
            }
        }
        for b in self.bs.iter() {
            if b.id != hall && b.team == Team::Hold && b.done() && self.haunted(b.id) == 0 {
                let s = self.spare(b, Item::Dew);
                if s > 0 {
                    let d = dist(pos, b.door());
                    if best.as_ref().is_none_or(|x| d < x.0) {
                        best = Some((d, Src::Stock(b.id), s));
                    }
                }
            }
        }
        // Orbs and the like lying about go to the Hall too (in Starfall, see above).
        if best.is_none() && self.scen == Scen::Hollow {
            for (gi, g) in self.ground.iter().enumerate() {
                if !g.gone && item(g.item).orb && g.claim.is_none() {
                    return Some(Task::Deliver { item: g.item, n: g.n, src: Src::Ground(gi), dst: hall, picked: false });
                }
            }
        }
        best.map(|(_, src, n)| Task::Deliver { item: Item::Dew, n: n.min(10), src, dst: hall, picked: false })
    }

    /// Claim the source and promise the destination (as the task starts).
    pub(crate) fn start_delivery(&mut self, i: usize) {
        let me = self.cs[i].id;
        if let Task::Deliver { item, n, src, dst, .. } = self.cs[i].task.clone() {
            match src {
                Src::Ground(g) => self.ground[g].claim = Some(me),
                Src::Stock(b) => self.b_mut(b).reserve(item, n),
            }
            self.b_mut(dst).expect(item, n);
        }
    }

    pub(crate) fn cancel_delivery(&mut self, i: usize) {
        if let Task::Deliver { item, n, src, dst, picked } = self.cs[i].task.clone() {
            if let Some(bi) = self.bi(dst) {
                self.bs[bi].expect(item, -n);
            }
            if picked {
                let pos = self.cs[i].pos;
                self.cs[i].carry = None;
                self.drop_item(pos, item, n);
            } else {
                match src {
                    Src::Ground(g) => self.ground[g].claim = None,
                    Src::Stock(b) => {
                        if let Some(bi) = self.bi(b) {
                            self.bs[bi].reserve(item, -n);
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn do_deliver(&mut self, i: usize) -> bool {
        let Task::Deliver { item, n, src, dst, picked } = self.cs[i].task.clone() else { return true };
        if self.bi(dst).is_none_or(|bi| self.bs[bi].dead) {
            self.cancel_delivery(i);
            return true;
        }
        if !picked {
            let at = match src {
                Src::Ground(g) => {
                    if self.ground[g].gone {
                        self.b_mut(dst).expect(item, -n);
                        return true;
                    }
                    self.ground[g].pos
                }
                Src::Stock(b) => {
                    let Some(bi) = self.bi(b) else {
                        self.b_mut(dst).expect(item, -n);
                        return true;
                    };
                    self.bs[bi].door()
                }
            };
            let adj = if matches!(src, Src::Ground(_)) { 0 } else { 1 };
            if !self.approach(i, at, adj) {
                return false;
            }
            let got = match src {
                Src::Ground(g) => {
                    let gr = &mut self.ground[g];
                    let k = gr.n.min(n);
                    gr.n -= k;
                    gr.claim = None;
                    if gr.n <= 0 {
                        gr.gone = true;
                    }
                    k
                }
                Src::Stock(b) => {
                    let bb = self.b_mut(b);
                    bb.reserve(item, -n);
                    let k = bb.has(item).min(n);
                    bb.add(item, -k);
                    let from_pond = bb.kind == BKind::StarPond;
                    if self.scen == Scen::Starfall && from_pond && is_orb(item) && k > 0 {
                        let to = bld(self.b(dst).kind).name;
                        self.say(format!("A STAR LEFT THE STAR POND FOR THE {}.", to.trim_start_matches("THE ")));
                        self.hint(super::marsh::hint::STAR_SPENT);
                    }
                    k
                }
            };
            if got < n {
                self.b_mut(dst).expect(item, got - n);
            }
            if got <= 0 {
                return true;
            }
            self.cs[i].carry = Some((item, got));
            self.cs[i].task = Task::Deliver { item, n: got, src, dst, picked: true };
            self.cs[i].busy = 100;
            return false;
        }
        let door = self.b(dst).door();
        if !self.approach(i, door, 1) {
            return false;
        }
        self.cs[i].carry = None;
        let hall = self.hall();
        let b = self.b_mut(dst);
        b.expect(item, -n);
        b.add(item, n);
        if Some(dst) == hall && item == Item::Dew {
            self.hall_income(n);
        }
        self.cs[i].busy = 100;
        true
    }

    // ---- picking, planting and tending

    pub(crate) fn do_harvest(&mut self, i: usize, si: usize) -> bool {
        let s = self.spots[si].clone();
        if s.state != 2 {
            self.spots[si].claim = None;
            return true;
        }
        if !self.approach(i, s.pos, 1) {
            return false;
        }
        let info = spot(s.kind);
        let (ab, amt) = if s.kind == SpotKind::Fern { (Ability::Gathering, GATHER_AMOUNT) } else { (Ability::Fungiculture, FUNGI_AMOUNT) };
        let m = self.cs[i].skill(info.skill) + if s.kind == SpotKind::Fern && self.twen_alive() { 2 } else { 0 };
        let r = self.rng.r(1, 21);
        let sp = &mut self.spots[si];
        if r == 20 || r + m >= info.diff {
            sp.progress += amt * 1000;
        }
        self.cs[i].busy = ability(ab).cooldown * 10;
        self.cs[i].said = if s.kind == SpotKind::Fern { "PICKING DEW".into() } else { "PICKING FUNGUS".into() };
        if self.spots[si].progress >= info.work * 1000 + info.ripen {
            // Done: what it gives drops at the spot, and the spot goes back or is used up.
            let n = (self.pick_yield(&self.spots[si]) - self.spots[si].drained).max(0);
            let pos = self.spots[si].pos;
            let sp = &mut self.spots[si];
            sp.claim = None;
            sp.drained = 0;
            if sp.bonus {
                if matches!(sp.kind, SpotKind::Fern | SpotKind::Puff) {
                    sp.state = 1;
                    sp.progress = 0;
                } else {
                    sp.state = 3;
                    sp.gone_until = self.t + BONUS_REGROW as u32;
                }
            } else {
                sp.state = 0;
                sp.progress = 0;
            }
            self.drop_item(pos, info.gives, n);
            self.gain(i, Some(info.skill), info.diff);
            self.stats.note(&format!("first {} picked", item(info.gives).name), self.t);
            return true;
        }
        false
    }

    pub(crate) fn do_plant(&mut self, i: usize, si: usize) -> bool {
        let s = self.spots[si].clone();
        if s.state != 0 {
            self.spots[si].claim = None;
            return true;
        }
        if !self.approach(i, s.pos, 1) {
            return false;
        }
        let (lvl, diff) = spot(s.kind).plant.unwrap_or((0, 10));
        let m = self.cs[i].skill(Skill::Fungiculture);
        if m < lvl {
            self.spots[si].claim = None;
            return true;
        }
        self.cs[i].busy = ability(Ability::Fungiculture).cooldown * 10;
        self.cs[i].said = "PLANTING".into();
        let r = self.rng.r(1, 21);
        if r == 20 || r + m >= diff {
            let sp = &mut self.spots[si];
            sp.state = 1;
            sp.progress = 0;
            sp.claim = None;
            self.gain(i, Some(Skill::Fungiculture), diff);
            return true;
        }
        false
    }

    pub fn twen_alive(&self) -> bool {
        self.cs.iter().any(|c| c.name == "TWEN" && !c.dead)
    }

    // ---- making

    /// Something this maker can make at a workshop, with its inputs there.
    pub(crate) fn find_craft(&self, i: usize) -> Option<(Id, Item)> {
        let c = &self.cs[i];
        let skill = match c.kind {
            Kind::TreeFrog => Skill::Woodcrafting,
            Kind::Salamander => Skill::Ironcrafting,
            Kind::Daot => Skill::Enchanting,
            _ => return None,
        };
        let mut bs: Vec<&Building> = self.bs.iter().filter(|b| b.team == Team::Hold && b.done() && b.crafter.is_none() && self.haunted(b.id) == 0).collect();
        bs.sort_by_key(|b| dist(c.pos, b.door()));
        for b in bs {
            for it in b.info().makes {
                let ii = item(*it);
                if ii.craft != Some(skill) || c.skill(skill) < ii.craft_lvl {
                    continue;
                }
                if b.keep(*it) <= b.has(*it) {
                    continue;
                }
                if ii.inputs.iter().all(|(inp, n)| b.has(*inp) - b.reserved(*inp) >= *n) {
                    return Some((b.id, *it));
                }
            }
        }
        None
    }

    pub(crate) fn do_craft(&mut self, i: usize) -> bool {
        let Task::Craft { b, item: it, until } = self.cs[i].task.clone() else { return true };
        let Some(bi) = self.bi(b) else { return true };
        if until == 0 {
            let door = self.bs[bi].door();
            if !self.approach(i, door, 1) {
                return false;
            }
            let ii = item(it);
            let bb = &mut self.bs[bi];
            if bb.crafter.is_some_and(|x| x != self.cs[i].id) || !ii.inputs.iter().all(|(inp, n)| bb.has(*inp) - bb.reserved(*inp) >= *n) {
                return true;
            }
            for (inp, n) in ii.inputs {
                bb.add(*inp, -n);
            }
            bb.crafter = Some(self.cs[i].id);
            self.cs[i].task = Task::Craft { b, item: it, until: self.t + ii.time as u32 };
            self.cs[i].said = format!("MAKING {}", ii.name);
            self.cs[i].busy = 100;
            return false;
        }
        if self.t < until {
            self.cs[i].busy = 100;
            return false;
        }
        let ii = item(it);
        let bb = &mut self.bs[bi];
        bb.add(it, 1);
        bb.crafter = None;
        self.gain(i, ii.craft, ii.craft_lvl + 10);
        self.stats.note(&format!("first {} made", ii.name), self.t);
        self.events.push(Ev::Made(b, it));
        if !self.had.contains(&it) {
            self.had.push(it);
            let name = self.cs[i].name.clone();
            self.say(format!("{name} MADE THE HOLD'S FIRST {}.", ii.name));
        }
        true
    }

    // ---- building and mending

    pub(crate) fn find_repair(&self, i: usize, range: i32) -> Option<Id> {
        let c = &self.cs[i];
        self.bs
            .iter()
            .filter(|b| b.team == Team::Hold && !b.dead && !b.site && b.hp < b.max_hp && b.repairers.len() < BUILDERS && b.dist_to(c.pos) <= range)
            .min_by_key(|b| b.dist_to(c.pos))
            .map(|b| b.id)
    }

    pub(crate) fn do_repair(&mut self, i: usize, b: Id) -> bool {
        let Some(bi) = self.bi(b) else { return true };
        if self.bs[bi].dead || self.bs[bi].hp >= self.bs[bi].max_hp {
            self.bs[bi].repairers.retain(|r| *r != self.cs[i].id);
            return true;
        }
        let me = self.cs[i].id;
        if !self.bs[bi].repairers.contains(&me) {
            if self.bs[bi].repairers.len() >= BUILDERS {
                return true;
            }
            self.bs[bi].repairers.push(me);
        }
        let target = {
            let bb = &self.bs[bi];
            let p = self.cs[i].pos;
            (p.0.clamp(bb.pos.0, bb.pos.0 + bb.fp.0 - 1), p.1.clamp(bb.pos.1, bb.pos.1 + bb.fp.1 - 1))
        };
        if !self.approach(i, target, 1) {
            return false;
        }
        let c = &self.cs[i];
        let shovel = c.has_shovel();
        let (amt, cd) = if c.has_ability(Ability::HeavyRepair) && shovel.is_some() {
            (item(shovel.unwrap()).mend, 3)
        } else if c.has_ability(Ability::Digging) && shovel.is_some() {
            (item(shovel.unwrap()).mend, 10)
        } else {
            (1, ability(Ability::Mending).cooldown)
        };
        let site = self.bs[bi].hp < self.bs[bi].max_hp / 2 && self.bs[bi].grown == 0;
        let bb = &mut self.bs[bi];
        bb.hp = (bb.hp + amt).min(bb.max_hp);
        self.cs[i].busy = cd * 10;
        self.cs[i].said = if site { "DIGGING A NEW BUILDING".into() } else { "MENDING".into() };
        self.gain(i, None, 10);
        if self.bs[bi].hp >= self.bs[bi].max_hp {
            let k = self.bs[bi].kind;
            self.bs[bi].repairers.clear();
            if self.bs[bi].grown == 0 {
                self.bs[bi].grown = self.t;
                self.events.push(Ev::Built(k));
                self.say(format!("{} IS BUILT.", bld(k).name));
                self.stats.note(&format!("{} built", bld(k).name), self.t);
                self.newest_bld = self.bs[bi].pos;
            }
            return true;
        }
        false
    }

    /// Each waiting site's share of what it needs, item by item: (site index, item, share, cost).
    /// A site's materials gather in the building it's built from, and that stock goes to the
    /// sites built from there in the order they were placed. A later site gets only what the
    /// earlier ones don't need (Henry, 2026-11-29: not spread across them). With `coming`, what
    /// carriers are already bringing counts too, which is how carriers know what's still wanted.
    /// Other set-asides at the building (a hatching, a regrowing, a carrier's pickup) come first.
    pub fn site_shares(&self, coming: bool) -> Vec<(usize, Item, i32, i32)> {
        let mut sites: Vec<usize> = (0..self.bs.len()).filter(|&bi| self.bs[bi].site && !self.bs[bi].dead && self.bs[bi].team == Team::Hold).collect();
        sites.sort_by_key(|&bi| self.bs[bi].id);
        let mut pools: Vec<((Id, Item), i32)> = Vec::new();
        let mut out = Vec::new();
        for bi in sites {
            let Some(src) = self.bs[bi].src else { continue };
            let Some(si) = self.bi(src).filter(|&si| !self.bs[si].dead) else { continue };
            for &(it, n) in bld(self.bs[bi].kind).cost {
                let p = match pools.iter().position(|e| e.0 == (src, it)) {
                    Some(p) => p,
                    None => {
                        let s = &self.bs[si];
                        // What sites set aside here; the rest of the set-aside isn't theirs.
                        let for_sites: i32 = self
                            .bs
                            .iter()
                            .filter(|b| b.site && !b.dead && b.src == Some(src))
                            .map(|b| bld(b.kind).cost.iter().filter(|c| c.0 == it).map(|c| c.1).sum::<i32>())
                            .sum();
                        let others = (s.reserved(it) - for_sites).max(0);
                        let extra = if coming { s.coming(it) } else { 0 };
                        pools.push(((src, it), s.has(it) + extra - others));
                        pools.len() - 1
                    }
                };
                let share = pools[p].1.clamp(0, n);
                pools[p].1 -= share;
                out.push((bi, it, share, n));
            }
        }
        out
    }

    /// A site whose building was destroyed waits at the nearest standing one of that kind, and
    /// sets its price aside there. With none standing it waits, and its panel says why. (It used
    /// to stay tied to the ruin: nothing was carried for it, and its materials lay where they
    /// were picked.)
    fn move_site(&mut self, bi: usize) {
        let k = self.bs[bi].kind;
        let Some(sk) = bld(k).src else { return };
        let at = self.bs[bi].centre();
        let Some(ns) = self.bs.iter().filter(|b| b.kind == sk && b.team == Team::Hold && !b.dead && !b.site).min_by_key(|b| b.dist_to(at)).map(|b| b.id) else { return };
        for (it, n) in bld(k).cost {
            self.b_mut(ns).reserve(*it, *n);
        }
        self.bs[bi].src = Some(ns);
        self.note(format!("THE {} SITE NOW WAITS AT THE NEW {}.", bld(k).name.trim_start_matches("THE "), bld(sk).name.trim_start_matches("THE ")));
    }

    /// Sites gather their cost at the building they're built from; buildings hatch.
    pub(crate) fn sites_and_hatching(&mut self) {
        let t = self.t;
        // A site is ready when its share of every item is all of it (see `site_shares`).
        let shares = self.site_shares(false);
        let ready = |bi: usize| shares.iter().filter(|s| s.0 == bi).all(|s| s.2 >= s.3);
        for bi in 0..self.bs.len() {
            let b = &self.bs[bi];
            if b.dead {
                continue;
            }
            if b.site {
                let Some(src) = b.src else { continue };
                // The building it waits at was destroyed: it waits at another of that kind.
                if self.bi(src).is_none_or(|si| self.bs[si].dead) {
                    self.move_site(bi);
                    continue;
                }
                let Some(si) = self.bi(src) else {
                    continue;
                };
                if !self.bs[si].done() {
                    continue;
                }
                let cost = bld(self.bs[bi].kind).cost;
                if ready(bi) && cost.iter().all(|(it, n)| self.bs[si].has(*it) >= *n) {
                    for (it, n) in cost {
                        self.bs[si].add(*it, -n);
                        self.bs[si].reserve(*it, -n);
                    }
                    let b = &mut self.bs[bi];
                    b.site = false;
                    b.hp = (b.max_hp / 10).max(1);
                    let k = b.kind;
                    self.note(format!("THE {} SITE HAS ITS MATERIALS.", bld(k).name.trim_start_matches("THE ")));
                }
                continue;
            }
            if self.bs[bi].team != Team::Hold || !self.bs[bi].done() || self.lesson || self.haunted(self.bs[bi].id) > 0 {
                continue;
            }
            if let Some((k, ready)) = self.bs[bi].hatching {
                if t >= ready {
                    self.bs[bi].hatching = None;
                    let id = self.bs[bi].id;
                    let c = self.spawn(k, id, Team::Hold);
                    if kind(k).role == Role::Hero {
                        self.c_mut(c).purse = HATCH_PURSE;
                    }
                    self.events.push(Ev::Hatched(k));
                    let name = self.c(c).name.clone();
                    self.say(format!("{} HATCHED: {}.", kind(k).name, name));
                    self.stats.note(&format!("first {} hatched", kind(k).name), t);
                }
                continue;
            }
            if !self.bs[bi].auto_hatch || t < self.bs[bi].back_at {
                continue;
            }
            let id = self.bs[bi].id;
            let houses = bld(self.bs[bi].kind).houses;
            let mut next = None;
            for (k, n) in houses {
                let have = self.cs.iter().filter(|c| c.home == Some(id) && c.kind == *k && !c.dead).count() as i32
                    + self.husks.iter().filter(|h| !h.gone && h.was.home == Some(id) && h.was.kind == *k).count() as i32;
                if have < *n {
                    next = Some(*k);
                    break;
                }
            }
            let Some(k) = next else {
                if let Some(old) = self.bs[bi].hatch_res.take() {
                    self.unreserve_hatch(bi, old);
                }
                continue;
            };
            // The Olm needs one of each orb; axolotls a Sun Orb each.
            if k == Kind::Axolotl && self.find_bld(BKind::OlmsCave).is_some() && !self.cs.iter().any(|c| c.kind == Kind::Olm) {
                continue;
            }
            if self.bs[bi].hatch_res != Some(k) {
                if let Some(old) = self.bs[bi].hatch_res.take() {
                    self.unreserve_hatch(bi, old);
                }
                for (it, n) in hatch_cost(k) {
                    self.bs[bi].reserve(it, n);
                }
                self.bs[bi].hatch_res = Some(k);
            }
            let cost = hatch_cost(k);
            if cost.iter().all(|(it, n)| self.bs[bi].has(*it) >= *n) {
                for (it, n) in &cost {
                    self.bs[bi].add(*it, -n);
                    self.bs[bi].reserve(*it, -n);
                }
                self.bs[bi].hatch_res = None;
                let time = bld(self.bs[bi].kind).hatch as u32;
                self.bs[bi].hatching = Some((k, t + time));
                if self.scen == Scen::Starfall && cost.iter().any(|(it, _)| is_orb(*it)) {
                    let n: i32 = cost.iter().filter(|(it, _)| is_orb(*it)).map(|(_, n)| n).sum();
                    let s = if n == 1 { "A STAR".to_string() } else { format!("{n} STARS") };
                    self.say(format!("HATCHING {} {} SPENT {s} FROM THE STAR POND.", if k == Kind::Olm { "THE" } else { "AN" }, kind(k).name.trim_start_matches("THE ")));
                    self.hint(super::marsh::hint::STAR_SPENT);
                }
            }
        }
    }

    fn unreserve_hatch(&mut self, bi: usize, k: Kind) {
        for (it, n) in hatch_cost(k) {
            self.bs[bi].reserve(it, -n);
        }
    }
}

/// What a hatching costs, including the hero's starting purse (document 02).
pub fn hatch_cost(k: Kind) -> Vec<(Item, i32)> {
    let mut v = match k {
        Kind::Caecilian | Kind::TreeFrog | Kind::Salamander => vec![(Item::Dew, 5)],
        Kind::Axolotl => vec![(Item::SunOrb, 1)],
        Kind::Olm => vec![(Item::SunOrb, 1), (Item::ClargentOrb, 1), (Item::MeteorOrb, 1)],
        _ => vec![],
    };
    if kind(k).role == Role::Hero {
        v.push((Item::Dew, HATCH_PRICE + HATCH_PURSE));
    }
    v
}
