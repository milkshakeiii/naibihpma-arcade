//! Scripted Elders, for balance checks (document 05's build step 1). They use only the commands
//! the player has. Bots show whether a strategy wins or stalls; they never show whether it's fun.

use crate::data::*;
use crate::terrain::{dist, places, MH, MW};
use crate::world::{is_night, is_orb, RKind, RTarget, Task, World, STARS_TO_LIGHT};
#[allow(unused_imports)]
use crate::data::MINUTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Builds in document 02's order and posts rewards on the nearest lairs.
    Steady,
    /// Builds the same, but never posts a reward.
    NoRewards,
    /// Does nothing at all.
    Idle,
    /// Document 07's decisions test: builds and rewards at random.
    Random,
    /// Rewards as the steady Elder does, but builds nothing past the start.
    HeroesOnly,
    /// Builds outward as fast as it can, and rewards as the steady Elder does.
    Sprawl,
    /// Document 09's smart Elder: the steady Elder, plus it reads Gorf's eye and the declared
    /// force and prepares the answer, keeps every kind of answer, feeds the Star Pond, clears the
    /// lairs that make assaults bigger, and pushes the citadel when no force is slow.
    Smart,
    /// The steady Elder plus one rule: raise the answer to the force that's declared.
    SteadyPlus,
    /// Builds every answer building and hatches from them, but feeds nothing and prepares
    /// nothing.
    Everything,
    /// The Underbrush (document 10): focuses on one pack at a time, in a fixed order (herons,
    /// turtles, wisps).
    FocusOrder,
    /// The Underbrush: focuses on the biggest pack first.
    FocusBig,
    /// The Underbrush: pushes packs as the focusing Elders do, but raises every answer evenly.
    Balanced,
}

/// Which pack a focusing Elder goes for (document 10).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pick {
    Order,
    Biggest,
    /// The smallest gap between a pack's size and the heroes who can hurt it well.
    Gap,
    /// No focus: every answer raised evenly; whichever pack it outnumbers first, it pushes.
    Even,
}

/// A lever taken away from the steady Elder, to see whether it decides anything (document 07).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lever {
    /// No Guard rewards.
    Guard,
    /// Never calls the heroes home.
    Call,
    /// Builds no watch stumps.
    Stumps,
    /// Keeps no gear in stock, so nobody gets any.
    Gear,
    /// Builds in another order: the pools before the workshops.
    Order,
}

/// The other build order, for `Lever::Order`.
pub const ORDER_ALT: [BKind; 12] = [
    BKind::Lookout,
    BKind::StarPond,
    BKind::NewtHouse,
    BKind::SpawningPool,
    BKind::OlmsCave,
    BKind::FairyRing,
    BKind::MorelCave,
    BKind::IroncapCave,
    BKind::EmberLog,
    BKind::ShellForge,
    BKind::Cauldron,
    BKind::DaotsGrotto,
];

/// The dew the steady Elder keeps free for rewards when it builds.
const KEEP_FOR_REWARDS: i32 = 60;
/// The smart Elder pushes the citadel when Gorf's eye finds no force slower than this.
const SMART_PUSH_ROUNDS: i32 = 8;
/// ...and its heroes' mean level is at least this.
const SMART_PUSH_LEVEL: i32 = 6;

pub const ORDER: [BKind; 12] = [
    BKind::MorelCave,
    BKind::IroncapCave,
    // Scouts, to find what's out there (Henry, 2026-11-30).
    BKind::Lookout,
    BKind::EmberLog,
    BKind::FairyRing,
    BKind::StarPond,
    BKind::NewtHouse,
    BKind::ShellForge,
    BKind::Cauldron,
    BKind::DaotsGrotto,
    BKind::SpawningPool,
    BKind::OlmsCave,
];

pub struct Bot {
    pub style: Style,
    /// A lever the steady Elder doesn't use (document 07's decisions test).
    pub without: Option<Lever>,
    next: usize,
    last_raise: u32,
    rng: crate::rng::Rng,
}

impl Bot {
    pub fn new(style: Style) -> Bot {
        Bot { style, without: None, next: 0, last_raise: 0, rng: crate::rng::Rng::new(7) }
    }

    /// The steady Elder, without one lever.
    pub fn without(lever: Lever) -> Bot {
        Bot { without: Some(lever), ..Bot::new(Style::Steady) }
    }

    fn uses(&self, lever: Lever) -> bool {
        self.without != Some(lever)
    }

    /// Find a place for a building near the Hold.
    pub fn site_for(w: &World, k: BKind, near: (i32, i32)) -> Option<(i32, i32)> {
        let info = bld(k);
        let mut best: Option<(i32, (i32, i32))> = None;
        for y in 0..MH {
            for x in 0..MW {
                let d = dist((x, y), near);
                if d > 20 || best.is_some_and(|b| d >= b.0) {
                    continue;
                }
                if !w.map.can_place(x, y, info.fp.0, info.fp.1, info.place) {
                    continue;
                }
                // Leave a square free round it, so paths stay open.
                let mut roomy = true;
                for yy in y - 1..=y + info.fp.1 {
                    for xx in x - 1..=x + info.fp.0 {
                        if w.bld_at((xx, yy)).is_some() {
                            roomy = false;
                        }
                    }
                }
                if roomy && w.hold_blds().any(|b| b.dist_to((x, y)) <= 18) {
                    best = Some((d, (x, y)));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The Elders that build and defend as the steady one does.
    fn steady_like(&self) -> bool {
        matches!(self.style, Style::Steady | Style::Smart | Style::SteadyPlus | Style::Everything | Style::FocusOrder | Style::FocusBig | Style::Balanced)
    }

    /// Document 09's answers, for the Elders that have them. Steady plus one rule raises the
    /// answer to the declared force; builds-everything hatches from every house; the smart
    /// Elder does both, keeps every answer at hand, feeds the Pond, and pushes the citadel.
    fn answers(&mut self, w: &mut World) {
        use crate::world::Force;
        let smart = self.style == Style::Smart;
        let coming = w.next_assault().map(|a| a.force);
        let pond = w.find_bld(BKind::StarPond).filter(|p| w.b(*p).done());
        let axolotls = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Axolotl).count();
        let orbs: i32 = w.hold_blds().map(|b| b.has(Item::SunOrb)).sum();
        // Light: hatch axolotls when wisps are coming (builds-everything: whenever there's an orb).
        // Hatching ahead "to have three" was tried for the smart Elder and lost more: each hatch
        // spends its price and purse before the first night, when dew is shortest.
        let _ = axolotls;
        if let Some(p) = pond {
            let want = match self.style {
                Style::Everything => orbs > 0,
                _ => coming == Some(Force::Wisps) && orbs > 0,
            };
            if w.b(p).auto_hatch != want {
                w.toggle_auto_hatch(p);
            }
            // Feed the light: a little by day, more for a night of wisps.
            if smart {
                let night_soon = coming == Some(Force::Wisps) && w.next_assault().is_some_and(|a| a.at <= w.t + 3 * MINUTE || !a.herons.is_empty());
                let want = if night_soon { 120 } else { 40 };
                if w.b(p).keep(Item::Dew) != want {
                    w.set_keep(p, Item::Dew, want);
                }
            }
        }
        // Slings for turtles, spears for herons, at the Toad Hall.
        if let Some(th) = w.find_bld(BKind::ToadHall) {
            let (sling, spear) = match (self.style, coming) {
                (Style::Smart, _) => (if coming == Some(Force::Turtles) { 5 } else { 3 }, if coming == Some(Force::Herons) { 5 } else { 3 }),
                (Style::SteadyPlus, Some(Force::Turtles)) => (5, 2),
                (Style::SteadyPlus, Some(Force::Herons)) => (3, 5),
                _ => (w.b(th).keep(Item::Slingshot), w.b(th).keep(Item::IronSpear)),
            };
            if w.b(th).keep(Item::Slingshot) != sling {
                w.set_keep(th, Item::Slingshot, sling);
            }
            if w.b(th).keep(Item::IronSpear) != spear {
                w.set_keep(th, Item::IronSpear, spear);
            }
        }
        if !smart {
            return;
        }
        // The push: when Gorf's eye finds nothing slow, the heroes are many and practised, and no
        // assault is about to come, a big reward on the citadel. If one is coming after all, the
        // push waits.
        if let Some(cit) = w.find_bld(BKind::Citadel) {
            let slow = [Force::Herons, Force::Turtles, Force::Wisps].iter().map(|f| w.gorf_eye(*f).unwrap_or(999)).max().unwrap_or(999);
            let levels: Vec<i32> = w.cs.iter().filter(|c| c.alive() && c.hero()).map(|c| c.level).collect();
            let heroes = levels.len() as i32;
            let mean = levels.iter().sum::<i32>() / heroes.max(1);
            let push = w.flags.iter().find(|f| !f.done && f.target == RTarget::Bldg(cit)).map(|f| f.id);
            let free = w.free_dew();
            let calm = w.next_assault().is_none_or(|a| a.herons.is_empty() && a.at > w.t + 3 * MINUTE);
            let ready = slow <= SMART_PUSH_ROUNDS && heroes >= 8 && mean >= SMART_PUSH_LEVEL;
            match push {
                None if ready && calm && free >= 150 => {
                    let _ = w.post_reward(RKind::Attack, RTarget::Bldg(cit), 150);
                }
                Some(f) if !calm && w.flag(f).is_some_and(|f| f.takers.is_empty()) => w.cancel_reward(f),
                _ => {}
            }
        }
    }

    /// How many of the Hold's heroes can hurt a pack well, and its size (document 10).
    pub fn pack_odds(w: &World, lair: u32) -> (i32, i32) {
        w.pack_odds(lair)
    }

    /// The Underbrush's focusing Elders (document 10): pick a pack, raise its answer (spears or
    /// slings stocked at the Toad Hall, more Toad Halls, the Star Pond hatching), and post a big
    /// reward on its lair once the heroes who can hurt it outnumber it.
    fn packs(&mut self, w: &mut World, pick: Pick) {
        use crate::world::Force;
        let lairs: Vec<(Force, u32)> = [Force::Shrikes, Force::Turtles, Force::Wisps].into_iter().filter_map(|f| w.force_lair(f).map(|l| (f, l))).collect();
        if lairs.is_empty() {
            return;
        }
        let odds: Vec<(Force, u32, i32, i32)> = lairs.iter().map(|&(f, l)| {
            let (a, n) = Bot::pack_odds(w, l);
            (f, l, a, n)
        }).collect();
        let target = match pick {
            Pick::Order => odds[0],
            Pick::Biggest => *odds.iter().max_by_key(|o| o.3).unwrap(),
            Pick::Gap | Pick::Even => *odds.iter().min_by_key(|o| (o.3 - o.2, o.3)).unwrap(),
        };
        let even = pick == Pick::Even;
        let (force, lair, able, size) = target;
        // Raise the answer.
        let orbs: i32 = w.hold_blds().map(|b| b.has(Item::SunOrb)).sum();
        if let Some(p) = w.find_bld(BKind::StarPond).filter(|p| w.b(*p).done()) {
            let want = orbs > 0 && (even || force != Force::Turtles || w.next_assault().is_some_and(|a| a.force == Force::Wisps));
            if w.b(p).auto_hatch != want {
                w.toggle_auto_hatch(p);
            }
            if w.b(p).keep(Item::Dew) < 60 {
                w.set_keep(p, Item::Dew, 60);
            }
        }
        let halls: Vec<u32> = w.bs.iter().filter(|b| !b.dead && b.kind == BKind::ToadHall && b.team == Team::Hold).map(|b| b.id).collect();
        for &th in &halls {
            let (sling, spear) = match force {
                _ if even => (3, 3),
                Force::Turtles => (5, 1),
                Force::Herons | Force::Shrikes => (1, 5),
                Force::Wisps => (2, 2),
            };
            w.set_keep(th, Item::Slingshot, sling);
            w.set_keep(th, Item::IronSpear, spear);
        }
        // More toads: another Toad Hall when the halls are full and the target wants toads.
        let toads = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Toad).count() as i32;
        let pending = w.bs.iter().any(|b| b.team == Team::Hold && !b.dead && b.site);
        if force != Force::Wisps && toads >= 5 * halls.len() as i32 && able < size + 2 && !pending && Bot::affords(w, BKind::ToadHall) {
            if let (Some(src), Some(hall)) = (w.find_bld(BKind::ChorusLog), w.hall()) {
                let hc = w.b(hall).centre();
                if let Some(p) = Bot::site_for(w, BKind::ToadHall, hc) {
                    let _ = w.order_build(src, BKind::ToadHall, p);
                }
            }
        }
        // The push: a big reward on the lair once enough can hurt it.
        let posted = w.flags.iter().find(|f| !f.done && f.target == RTarget::Bldg(lair)).map(|f| f.id);
        if able >= size + 1 && posted.is_none() && w.free_dew() >= 100 {
            let _ = w.post_reward(RKind::Attack, RTarget::Bldg(lair), 100);
        }
        // Other packs, and their lairs, get no rewards from it: they'd only send heroes into a
        // dread they can't stand against.
        let others: Vec<u32> = w
            .flags
            .iter()
            .filter(|f| !f.done && f.kind == RKind::Attack)
            .filter(|f| match f.target {
                RTarget::Bldg(b) => b != lair && w.b(b).pack > 0,
                RTarget::Creature(c) => w.ci(c).is_some_and(|k| w.cs[k].home.is_some_and(|h| h != lair && w.bi(h).is_some_and(|hb| w.bs[hb].pack > 0)) && !w.cs[k].wave),
                _ => false,
            })
            .map(|f| f.id)
            .collect();
        for f in others {
            w.cancel_reward(f);
        }
    }

    /// Whether the Hall can pay for a building and still keep `KEEP_FOR_REWARDS` free.
    fn affords(w: &World, k: BKind) -> bool {
        let dew = bld(k).cost.iter().filter(|x| x.0 == Item::Dew).map(|x| x.1).sum::<i32>();
        w.free_dew() >= dew + KEEP_FOR_REWARDS
    }

    pub fn step(&mut self, w: &mut World) {
        if self.style == Style::Idle || w.t % 150 != 0 {
            return;
        }
        let hall = match w.hall() {
            Some(h) => h,
            None => return,
        };
        let hc = w.b(hall).centre();
        if self.style == Style::Random {
            self.random(w);
            return;
        }
        if !self.uses(Lever::Gear) {
            let blds: Vec<(u32, Item)> = w.bs.iter().filter(|b| b.team == Team::Hold && !b.dead).flat_map(|b| b.keeps.iter().filter(|k| item(k.0).slot.is_some() && k.1 > 0).map(|k| (b.id, k.0)).collect::<Vec<_>>()).collect();
            for (b, it) in blds {
                w.set_keep(b, it, 0);
            }
        }
        if self.style == Style::Sprawl {
            self.sprawl(w);
        }
        // Build in order, one site at a time, and rebuild whatever's been destroyed.
        let pending = w.bs.iter().any(|b| b.team == Team::Hold && !b.dead && (b.site || b.hp < b.max_hp && b.grown == 0));
        if !pending && !matches!(self.style, Style::HeroesOnly | Style::Sprawl) {
            let start = [BKind::Burrow, BKind::TwigLoft, BKind::ChorusLog, BKind::ToadHall];
            let order = if self.uses(Lever::Order) { ORDER } else { ORDER_ALT };
            let mut want: Vec<BKind> = start.to_vec();
            // A building still waiting on an orb doesn't hold up the rest of the order (with dear
            // buildings, the dew sat idle while the bot waited for a Sun Orb).
            let mut upto = self.next + 1;
            for (j, k) in order.iter().enumerate().skip(self.next) {
                upto = j + 1;
                let built = w.bs.iter().any(|b| b.kind == *k && !b.dead);
                let waits = !built
                    && bld(*k).src.and_then(|s| w.find_bld(s)).is_none_or(|src| w.build_blocker(src, *k).is_some_and(|why| why.starts_with("NEEDS") || why == "NOT BUILT YET"));
                if !waits {
                    break;
                }
            }
            want.extend(order.iter().take(upto));
            for k in want {
                // Starfall: a building that costs a star waits until the Pond can spare it, and
                // the Olm (five stars) never comes.
                if w.starfall() && (k == BKind::OlmsCave || k == BKind::SpawningPool && w.pond_stars() < 7) {
                    continue;
                }
                if w.bs.iter().any(|b| b.kind == k && !b.dead) {
                    if order.get(self.next) == Some(&k) {
                        self.next += 1;
                    }
                    continue;
                }
                let Some(src) = bld(k).src.and_then(|s| w.find_bld(s)) else { continue };
                if w.build_blocker(src, k).is_some() {
                    continue;
                }
                // Keep some dew back for rewards: a site sets its whole price aside at once.
                if !Bot::affords(w, k) {
                    break;
                }
                if let Some(p) = Bot::site_for(w, k, hc) {
                    if w.order_build(src, k, p).is_ok() {
                        if order.get(self.next) == Some(&k) {
                            self.next += 1;
                        }
                        break;
                    }
                }
            }
        }
        if self.steady_like() || self.style == Style::HeroesOnly {
            self.defend(w);
        }
        let underbrush = w.scen == crate::world::Scen::Underbrush;
        if w.bog_like() && matches!(self.style, Style::Smart | Style::SteadyPlus | Style::Everything) && !(underbrush && self.style == Style::Smart) {
            self.answers(w);
        }
        let focus = match self.style {
            Style::FocusOrder => Some(Pick::Order),
            Style::FocusBig => Some(Pick::Biggest),
            Style::Balanced => Some(Pick::Even),
            Style::Smart if underbrush => Some(Pick::Gap),
            _ => None,
        };
        if let (true, Some(pick)) = (underbrush, focus) {
            self.packs(w, pick);
        }
        if self.style == Style::NoRewards {
            return;
        }
        if w.starfall() {
            self.starfall(w);
        }
        // Rewards: the raiders first, then the nearest lairs it has seen, a few at a time.
        let open = w.flags.iter().filter(|f| !f.done).count();
        let raider = w.cs.iter().filter(|c| c.alive() && c.team == Team::Gorf && c.wave && w.hold_blds().any(|b| b.dist_to(c.pos) <= 12)).map(|c| c.id).next();
        if let Some(r) = raider {
            if open < MAX_REWARDS && !w.flags.iter().any(|f| !f.done && f.target == RTarget::Creature(r)) {
                let _ = w.post_reward(RKind::Attack, RTarget::Creature(r), 30);
            }
        }
        let dew = w.b(hall).has(Item::Dew);
        let mut lairs: Vec<(i32, u32)> = w
            .bs
            .iter()
            .filter(|b| !b.dead && b.team == Team::Gorf && b.kind != BKind::GorfStone || !b.dead && b.kind == BKind::GorfStone)
            .filter(|b| b.team != Team::Hold && b.kind != BKind::LeechPool)
            .filter(|b| w.map.explored[crate::terrain::idx(b.centre().0, b.centre().1)] || b.kind == BKind::LoneNest)
            .map(|b| (b.dist_to(hc) + if matches!(b.kind, BKind::GorfHollow | BKind::Citadel) { 1000 } else { 0 }, b.id))
            .collect();
        lairs.sort();
        // Nothing left in sight: send someone to look further east.
        let seen_lairs = lairs.iter().filter(|(_, b)| !matches!(w.b(*b).kind, BKind::GorfHollow | BKind::Citadel)).count();
        let heroes_now = w.cs.iter().filter(|c| c.alive() && c.hero()).count();
        // Not in the Underbrush, whose packs are known: there the square east was deep water,
        // which walkers can't reach, and every hero sat on that reward for good.
        if seen_lairs < 2 && heroes_now >= 5 && w.played() > 12 * MINUTE && !w.flags.iter().any(|f| !f.done && f.kind == RKind::Explore) && dew >= 40 && !underbrush {
            let mut east = 0;
            for y in 0..MH {
                for x in 0..MW {
                    if w.map.explored[crate::terrain::idx(x, y)] {
                        east = east.max(x);
                    }
                }
            }
            let p = ((east + 8).min(MW - 2), hc.1);
            // Not into the Hollow's guards: past it there's nothing left to find.
            let by_hollow = w.gorf_seat().is_some_and(|h| w.b(h).dist_to(p) <= 15);
            if !by_hollow {
                let _ = w.post_reward(RKind::Explore, RTarget::Square(p), 30);
            }
        }
        if w.starfall() {
            return;
        }
        // The road to Gorf: once the Hold is strong, rewards on the turtles, then the Hollow.
        let heroes = w.cs.iter().filter(|c| c.alive() && c.hero()).count();
        if heroes >= 8 && w.played() > 30 * MINUTE && dew >= 80 && !underbrush {
            if let Some(t) = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Turtle).map(|c| c.id).next() {
                if !w.flags.iter().any(|f| !f.done && f.target == RTarget::Creature(t)) && w.flags.iter().filter(|f| !f.done).count() < MAX_REWARDS {
                    let _ = w.post_reward(RKind::Attack, RTarget::Creature(t), 80);
                }
            }
        }
        let posted = w.flags.iter().filter(|f| !f.done && f.kind == RKind::Attack && matches!(f.target, RTarget::Bldg(_))).count();
        let in_rewards: i32 = w.flags.iter().filter(|f| !f.done).map(|f| f.dew).sum();
        // A focusing Elder posts its own rewards on packs (`packs`).
        if posted < 2 && dew >= 60 && in_rewards * 2 < dew && !(underbrush && focus.is_some()) {
            for (_, b) in lairs.iter().take(3) {
                if w.flags.iter().any(|f| !f.done && f.target == RTarget::Bldg(*b)) {
                    continue;
                }
                let is_hollow = matches!(w.b(*b).kind, BKind::GorfHollow | BKind::Citadel);
                let turtles = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Turtle).count();
                if is_hollow && (heroes < 8 || w.played() < 30 * MINUTE || self.style == Style::Smart) {
                    continue;
                }
                let _ = turtles;
                let dew = if is_hollow { 150 } else { 30 };
                let _ = w.post_reward(RKind::Attack, RTarget::Bldg(*b), dew);
                break;
            }
        }
        // Nobody would take it at any price (all CAN'T HURT IT, TOO WEAK and the like) for two
        // minutes: withdraw it and think again, as a player would.
        let hopeless: Vec<u32> = w
            .flags
            .iter()
            .filter(|f| !f.done && f.takers.is_empty() && w.t >= f.posted + 2 * MINUTE)
            .filter(|f| !w.candidates(f.id).iter().any(|(_, a)| matches!(a, crate::world::elder::Answer::Wants(_))))
            .map(|f| f.id)
            .collect();
        for f in hopeless {
            w.cancel_reward(f);
        }
        // Nobody's taking it: raise it, now and then.
        if w.t >= self.last_raise + 900 {
            self.last_raise = w.t;
            let ids: Vec<u32> = w
                .flags
                .iter()
                .filter(|f| !f.done && f.takers.is_empty() && f.dew < 80 && w.candidate_summary(f.id).contains("WANT MORE"))
                .map(|f| f.id)
                .collect();
            for f in ids {
                let _ = w.change_reward(f, REWARD_STEP * 2);
            }
        }
        // Fetch husks home once the Star Pond stands.
        if w.has_done(BKind::StarPond) {
            let husks: Vec<u32> = w.husks.iter().filter(|h| !h.gone && !h.home && h.was.level >= 2).map(|h| h.id).collect();
            for h in husks {
                if w.flags.iter().filter(|f| !f.done).count() < MAX_REWARDS && !w.flags.iter().any(|f| !f.done && f.target == RTarget::Husk(h)) {
                    let _ = w.post_reward(RKind::Fetch, RTarget::Husk(h), 20);
                }
            }
        }
        let _ = (places::HALL, Task::Sleep);
    }

    /// Document 07's levers, as the steady Elder uses them: a Guard reward on an assault's target
    /// just before it comes, CALL HOME when it arrives, a watch stump by each target, two fern
    /// beds, and REGROW on when there's dew to spare. `without` takes one away.
    fn defend(&mut self, w: &mut World) {
        let t = w.t;
        let free = w.free_dew();
        let next = w.assaults.iter().find(|a| !a.done).cloned();
        if let Some(a) = next {
            let target_up = w.bi(a.target).is_some_and(|bi| !w.bs[bi].dead);
            let soon = !a.herons.is_empty() || a.at <= t + 90 * 15;
            if self.uses(Lever::Guard) && self.style != Style::NoRewards && soon && target_up {
                let posted = w.flags.iter().any(|f| !f.done && f.kind == RKind::Guard && f.target == RTarget::Bldg(a.target));
                if !posted && w.flags.iter().filter(|f| !f.done).count() < MAX_REWARDS {
                    let _ = w.post_reward(RKind::Guard, RTarget::Bldg(a.target), 30);
                }
            }
            // Call them home only if the target is short of defenders: calling costs the heroes
            // whatever they were doing.
            if self.uses(Lever::Call) && !a.herons.is_empty() && w.call_ready() && target_up {
                let tc = w.b(a.target).centre();
                let near = w.cs.iter().filter(|c| c.alive() && c.hero() && dist(c.pos, tc) <= crate::world::DEFEND_RANGE).count();
                if near < 3 {
                    let _ = w.call_home();
                }
            }
            if self.uses(Lever::Stumps) && self.steady_like() && target_up {
                let tc = w.b(a.target).centre();
                let near = w.bs.iter().any(|b| !b.dead && b.kind == BKind::WatchStump && b.dist_to(tc) <= 8);
                // Only with cap ingots to hand or a cave to dig them: a stump site that can't get
                // its ingots waits for ever, and holds up every other site.
                // Only ingots the Hall can spend: ones a workshop keeps in stock never reach the
                // site (that deadlocked every site in the Underbrush prototype).
                let ingots: i32 = w.hall().map_or(0, |h| { let hb = w.b(h); w.spare(hb, Item::CapIngot) });
                let can = ingots >= 2 || w.has_done(BKind::IroncapCave);
                let pending = w.bs.iter().any(|b| b.team == Team::Hold && !b.dead && b.site);
                if !near && can && !pending {
                    if let (Some(hall), Some(p)) = (w.hall(), Bot::site_for(w, BKind::WatchStump, tc)) {
                        let _ = w.order_build(hall, BKind::WatchStump, p);
                    }
                }
            }
        }
        if self.steady_like() {
            // Two fern beds, on damp ground near the Hall, once there's dew to spare.
            let beds = w.bs.iter().filter(|b| !b.dead && b.kind == BKind::FernBed).count();
            let pending = w.bs.iter().any(|b| b.team == Team::Hold && !b.dead && b.site);
            if beds < 2 && Bot::affords(w, BKind::FernBed) && !pending {
                if let Some(hall) = w.hall() {
                    let hc = w.b(hall).centre();
                    let mut spots: Vec<(i32, (i32, i32))> = Vec::new();
                    for y in (hc.1 - 14).max(0)..(hc.1 + 14).min(MH - 1) {
                        for x in (hc.0 - 14).max(0)..(hc.0 + 14).min(MW - 2) {
                            if w.map.can_place(x, y, 2, 1, Place::Anywhere) && w.map.damp(x, y) && w.map.damp(x + 1, y) && (y - 1..=y + 1).all(|yy| (x - 1..=x + 2).all(|xx| w.bld_at((xx, yy)).is_none())) {
                                spots.push((dist((x, y), hc), (x, y)));
                            }
                        }
                    }
                    if let Some((_, p)) = spots.into_iter().min() {
                        let _ = w.order_build(hall, BKind::FernBed, p);
                    }
                }
            }
            // Regrow the fallen when the Hall can spare it.
            if let Some(sp) = w.find_bld(BKind::StarPond) {
                let want = free >= 100;
                if w.b(sp).regrow != want && (want || free < 40) {
                    w.toggle_regrow(sp);
                }
            }
        }
    }

    /// Document 07's random Elder: now and then builds something it can somewhere near the Hold,
    /// posts a reward on something it can see, or raises one, all at random.
    fn random(&mut self, w: &mut World) {
        use crate::terrain::idx;
        if self.rng.r(0, 100) < 30 {
            let kinds: Vec<BKind> = HOLD_BUILDINGS
                .iter()
                .copied()
                .filter(|k| *k != BKind::Hall)
                .filter(|k| bld(*k).src.and_then(|s| w.find_bld(s)).is_some_and(|src| w.build_blocker(src, *k).is_none()))
                .collect();
            let holds: Vec<(i32, i32)> = w.hold_blds().map(|b| b.centre()).collect();
            if !kinds.is_empty() && !holds.is_empty() {
                let k = kinds[self.rng.r(0, kinds.len() as i32) as usize];
                let near = holds[self.rng.r(0, holds.len() as i32) as usize];
                let src = w.find_bld(bld(k).src.unwrap()).unwrap();
                if let Some(p) = Bot::site_for(w, k, near) {
                    let _ = w.order_build(src, k, p);
                }
            }
        }
        let open = w.flags.iter().filter(|f| !f.done).count();
        if self.rng.r(0, 100) < 30 && open < MAX_REWARDS {
            let dew = 20 + 10 * self.rng.r(0, 5);
            let seen = |p: (i32, i32)| w.map.explored[idx(p.0, p.1)];
            let target = match self.rng.r(0, 4) {
                0 => {
                    let cs: Vec<u32> = w.cs.iter().filter(|c| c.alive() && c.team != Team::Hold && c.inside.is_none() && seen(c.pos)).map(|c| c.id).collect();
                    (!cs.is_empty()).then(|| (RKind::Attack, RTarget::Creature(cs[self.rng.r(0, cs.len() as i32) as usize])))
                }
                1 => {
                    let bs: Vec<u32> = w.bs.iter().filter(|b| !b.dead && b.team != Team::Hold && seen(b.centre())).map(|b| b.id).collect();
                    (!bs.is_empty()).then(|| (RKind::Attack, RTarget::Bldg(bs[self.rng.r(0, bs.len() as i32) as usize])))
                }
                2 => Some((RKind::Explore, RTarget::Square((self.rng.r(0, MW), self.rng.r(0, MH))))),
                _ => {
                    let bs: Vec<u32> = w.hold_blds().map(|b| b.id).collect();
                    (!bs.is_empty()).then(|| (RKind::Guard, RTarget::Bldg(bs[self.rng.r(0, bs.len() as i32) as usize])))
                }
            };
            if let Some((k, t)) = target {
                let _ = w.post_reward(k, t, dew);
            }
        }
        if self.rng.r(0, 100) < 15 {
            let open: Vec<u32> = w.flags.iter().filter(|f| !f.done).map(|f| f.id).collect();
            if !open.is_empty() {
                let f = open[self.rng.r(0, open.len() as i32) as usize];
                let _ = w.change_reward(f, REWARD_STEP);
            }
        }
    }

    /// Document 07's sprawling Elder: keeps up to three sites going at once, always as far east
    /// as it can reach, of whatever it can build that it may build more than one of.
    fn sprawl(&mut self, w: &mut World) {
        let sites = w.bs.iter().filter(|b| b.team == Team::Hold && !b.dead && b.site).count();
        if sites >= 3 {
            return;
        }
        let kinds: Vec<BKind> = HOLD_BUILDINGS
            .iter()
            .copied()
            .filter(|k| !matches!(k, BKind::Hall | BKind::StarPond | BKind::SpawningPool | BKind::OlmsCave | BKind::DaotsGrotto | BKind::ChorusLog))
            .filter(|k| bld(*k).src.and_then(|s| w.find_bld(s)).is_some_and(|src| w.build_blocker(src, *k).is_none()))
            .collect();
        if kinds.is_empty() {
            return;
        }
        let k = kinds[self.next % kinds.len()];
        let Some(east) = w.hold_blds().max_by_key(|b| b.pos.0).map(|b| b.centre()) else { return };
        let src = w.find_bld(bld(k).src.unwrap()).unwrap();
        if let Some(p) = Bot::site_for(w, k, (east.0 + 12, east.1)) {
            if w.order_build(src, k, p).is_ok() {
                self.next += 1;
            }
        }
    }

    /// Starfall (document 06): rewards on the stars the heroes won't go for, on the roost and the
    /// stones holding stars, a second axolotl, and a guard on the Pond the night it's lit.
    fn starfall(&mut self, w: &mut World) {
        let Some(sp) = w.star_pond() else { return };
        let open = |w: &World| w.flags.iter().filter(|f| !f.done).count();
        let posted = |w: &World, t: RTarget| w.flags.iter().any(|f| !f.done && f.target == t);
        // One more diver while the Pond has Sun stars to spare.
        let axolotls = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Axolotl).count();
        let want_hatch = axolotls < 2 && w.b(sp).has(Item::SunOrb) >= 2 && w.pond_stars() < STARS_TO_LIGHT;
        if w.b(sp).auto_hatch != want_hatch {
            w.toggle_auto_hatch(sp);
        }
        // The Lighting: keep heroes at the Pond.
        if w.sky.lit && !posted(w, RTarget::Bldg(sp)) && open(w) < MAX_REWARDS {
            let _ = w.post_reward(RKind::Guard, RTarget::Bldg(sp), 40);
        }
        // Stars far out at night, or sunk far from a diver.
        let night = is_night(w.t);
        let stars: Vec<(usize, bool)> = w
            .ground
            .iter()
            .enumerate()
            .filter(|(_, g)| !g.gone && is_orb(g.item) && g.claim.is_none())
            .filter(|(_, g)| w.map.explored[crate::terrain::idx(g.pos.0, g.pos.1)] || night && !w.sky.cloudy)
            .map(|(k, g)| (k, w.sunk(g.pos)))
            .collect();
        let star_flags = w.flags.iter().filter(|f| !f.done && matches!(f.target, RTarget::Ground(_))).count();
        let sunk_flags = w.flags.iter().filter(|f| !f.done && matches!(f.target, RTarget::Ground(g) if w.ground.get(g).is_some_and(|x| w.sunk(x.pos)))).count();
        for (g, sunk) in stars {
            if star_flags >= 3 || open(w) >= MAX_REWARDS {
                break;
            }
            if sunk && sunk_flags >= axolotls {
                continue;
            }
            let p = w.ground[g].pos;
            let far = if sunk {
                !w.cs.iter().any(|c| c.alive() && c.kind == Kind::Axolotl && dist(c.pos, p) <= 20)
            } else {
                night && !w.cs.iter().any(|c| c.alive() && c.kind == Kind::Toad && dist(c.pos, p) <= 25)
            };
            if far && !posted(w, RTarget::Ground(g)) {
                let _ = w.post_reward(RKind::Fetch, RTarget::Ground(g), 25);
                break;
            }
        }
        // The roost and the stones keep what they took, and glow at night: rewards on them.
        {
            let banks: Vec<u32> = w
                .bs
                .iter()
                .filter(|b| !b.dead && matches!(b.kind, BKind::CrowRoost | BKind::GorfStone))
                .filter(|b| b.stock.iter().filter(|(it, _)| is_orb(*it)).map(|(_, n)| n).sum::<i32>() >= 1)
                .filter(|b| w.map.explored[crate::terrain::idx(b.centre().0, b.centre().1)] || night && !w.sky.cloudy)
                .map(|b| b.id)
                .collect();
            for b in banks {
                if open(w) < MAX_REWARDS && !posted(w, RTarget::Bldg(b)) && w.hall().is_some_and(|h| w.b(h).has(Item::Dew) >= 80) {
                    let _ = w.post_reward(RKind::Attack, RTarget::Bldg(b), 50);
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The balance gate: a steady Elder keeps the Hall standing for the first half hour on most
    /// seeds. (It shows the opening isn't a death spiral; it can't show the game is fun.)
    #[test]
    fn a_steady_elder_survives_the_first_half_hour() {
        let mut alive = 0;
        for seed in [1, 2, 3, 5, 6] {
            let mut w = World::new(seed);
            let mut bot = Bot::new(Style::Steady);
            while w.over.is_none() && w.t < 30 * MINUTE {
                bot.step(&mut w);
                w.tick();
                w.events.clear();
            }
            if w.over.is_none() || w.over == Some(true) {
                alive += 1;
            }
        }
        assert!(alive >= 4, "only {alive} of 5 seeds kept the Hall for 30 minutes");
    }

    /// Document 07's decisions gate, cut down: an Elder who does nothing loses, and the scenario
    /// can be won. The steady Elder needn't win often: a simple fixed plan shouldn't do well
    /// (Henry, 2026-11-29). (`bin/probe --ten` runs the whole test, with the bad plans.)
    /// Doing nothing loses. Whether the steady Elder can win isn't tested: a simple heuristic
    /// needn't be able to win every map (Henry, 2026-11-30), and since blocking stopped teaching
    /// heroes it wins the first scenario about one game in ten. The decisions test (`probe`)
    /// shows what wins.
    #[test]
    fn doing_nothing_loses_the_first_scenario() {
        let run = |seed: u64, style: Style| -> Option<bool> {
            let mut w = World::new(seed);
            let mut bot = Bot::new(style);
            while w.over.is_none() && w.played() < 75 * MINUTE {
                bot.step(&mut w);
                w.tick();
                w.events.clear();
            }
            w.over
        };
        let idle_lost = [1, 2, 3].iter().filter(|s| run(**s, Style::Idle) == Some(false)).count();
        assert_eq!(idle_lost, 3, "an Elder who does nothing survived");
    }

    /// Starfall's gate: the Star Pond can be lit, and an Elder who never posts a reward never
    /// lights it (document 06). The steady Elder needn't light it often (see above).
    #[test]
    fn the_star_pond_can_be_lit_but_not_without_rewards() {
        use crate::world::Scen;
        let run = |seed: u64, style: Style| -> Option<bool> {
            let mut w = World::new_in(seed, Scen::Starfall);
            let mut bot = Bot::new(style);
            while w.over.is_none() && w.played() < 75 * MINUTE {
                bot.step(&mut w);
                w.tick();
                w.events.clear();
            }
            w.over
        };
        let lit = [1, 2, 3, 4, 5].iter().filter(|s| run(**s, Style::Steady) == Some(true)).count();
        assert!(lit >= 1, "no seed lit the Pond in 75 minutes: can Starfall be won?");
        let idle = [1, 2].iter().filter(|s| run(**s, Style::NoRewards) == Some(true)).count();
        assert_eq!(idle, 0, "an Elder who posts no rewards lit the Pond");
    }

    /// Every item a workshop finishes is an event the game can draw, and the first of each new
    /// kind is told once in the log; kinds the Hold starts with aren't told.
    #[test]
    fn finished_items_are_shown_and_new_kinds_announced_once() {
        use crate::world::Ev;
        let mut w = World::new(1);
        let mut bot = Bot::new(Style::Steady);
        let (mut made, mut told): (Vec<Item>, Vec<String>) = (Vec::new(), Vec::new());
        while w.over.is_none() && w.t < 40 * MINUTE {
            bot.step(&mut w);
            w.tick();
            for e in w.events.drain(..) {
                match e {
                    Ev::Made(_, it) => made.push(it),
                    Ev::Say(s) if s.contains("MADE THE HOLD'S FIRST") => told.push(s),
                    _ => {}
                }
            }
        }
        assert!(made.contains(&Item::WoodenShovel), "no wooden shovel was made");
        assert!(!told.iter().any(|s| s.contains("WOODEN SHOVEL")), "the Hold starts with wooden shovels");
        let new: Vec<Item> = made.iter().copied().filter(|it| !matches!(it, Item::WoodenShovel | Item::Slingshot)).collect();
        assert!(!new.is_empty(), "nothing new was made in 40 minutes: {made:?}");
        for it in &new {
            let n = told.iter().filter(|s| s.ends_with(&format!("FIRST {}.", item(*it).name))).count();
            assert_eq!(n, 1, "{} was told {n} times: {told:?}", item(*it).name);
        }
    }

    /// Heroes clear leech pools near the Hold now and then with no reward on them (the scripted
    /// Elder never posts one there), and a cleared pool keeps new ones away for ten minutes
    /// (document 03).
    #[test]
    fn heroes_clear_leech_pools_and_they_stay_away_a_while() {
        use crate::world::LEECH_BACK;
        let mut cleared = 0;
        // Six games: since blocking stopped teaching heroes (2026-11-30) they clear fewer, about
        // one pool in two games, so three games were a coin toss.
        for seed in [1, 2, 3, 4, 5, 6] {
            let mut w = World::new(seed);
            let mut bot = Bot::new(Style::Steady);
            let mut seen: Vec<usize> = Vec::new();
            while w.over.is_none() && w.t < 40 * MINUTE {
                bot.step(&mut w);
                w.tick();
                w.events.clear();
                let last_cleared = w.bs.iter().filter(|b| b.kind == BKind::LeechPool && b.dead).map(|b| b.back_at - LEECH_BACK).max();
                for b in w.bs.iter().filter(|b| b.kind == BKind::LeechPool && !b.dead) {
                    if !seen.contains(&(b.id as usize)) {
                        seen.push(b.id as usize);
                        if let Some(c) = last_cleared {
                            assert!(w.t >= c + LEECH_BACK, "seed {seed}: a pool came back {} ticks after one was cleared", w.t - c);
                        }
                    }
                }
            }
            cleared += w.bs.iter().filter(|b| b.kind == BKind::LeechPool && b.dead).count();
        }
        // The 140 x 70 maps have less water by the Hold, so fewer pools (document 07).
        // Since heroes stopped learning from blocks they rarely clear one (about 1 game in 8 by
        // 2026-11-30): noted in the README to look at. This checks the habit still works.
        assert!(cleared >= 1, "no leech pool cleared in six 40-minute games");
    }

    /// With nobody posting rewards, nothing ever crashes over a long game.
    #[test]
    fn a_long_game_with_no_rewards_runs_clean() {
        let mut w = World::new(9);
        let mut bot = Bot::new(Style::NoRewards);
        while w.over.is_none() && w.t < 40 * MINUTE {
            bot.step(&mut w);
            w.tick();
            w.events.clear();
        }
    }
}
