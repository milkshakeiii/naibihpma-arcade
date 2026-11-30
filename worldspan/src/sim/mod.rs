//! The rules of Worldspan (design document 01, draft 2). Everything here is deterministic integer
//! arithmetic on a tile grid, so a round can be replayed exactly and bots can play thousands of
//! games headless.
//!
//! A game is a series of turns. Both players plan with the clock stopped (`Order`s), then
//! `World::resolve` applies both plans at once (cancelling clashes) and `World::fight` runs one
//! five-second round of `ROUND_TICKS` ticks.

pub mod combat;
pub mod map;
pub mod orders;
pub mod span;

use crate::data::{rules as R, *};
use crate::rng::Rng;
pub use map::{idx, inb, mirror, Map, MAP_H, MAP_W};
pub use orders::Order;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bridge {
    pub owner: u8,
    pub hp: i32,
    pub hard: bool,
    /// Which laid piece this tile came from (the Lost Wing turns whole pieces).
    pub group: u32,
    /// The tick this tile was first seen cut off from its Core, or -1 while connected.
    pub cut: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: u32,
    pub owner: u8,
    pub kind: Kind,
    /// Whose world it looks like: its owner's faction, or the original for a Museum copy.
    pub look: Faction,
    /// The Chronicle's Age for this piece (a Museum copy keeps the Age it was copied in).
    pub age: u8,
    pub x: i32,
    pub y: i32,
    /// 0 north, 1 east, 2 south, 3 west. The Beta uses 0 for `/` and 1 for `\`; the Moonlet
    /// uses 0 clockwise and 1 anticlockwise.
    pub facing: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub built: bool,
    pub cooldown: i32,
    pub target: Option<u32>,
    pub last_hit: i32,
    pub fired_at: i32,
    pub venom: i32,
    pub bewitched: i32,
    /// The tick until which the other player has charted this piece.
    pub charted: i32,
    /// Growth ticks (the Marsh), from 0 to `GROW_TICKS`.
    pub grow: i32,
    pub level: u8,
    pub dealt: i32,
    /// The Moonlet's anchor, a Pylon's partner, a rogue body's direction.
    pub link: Option<u32>,
    /// A Pylon's cable progress, a rogue body's steps taken, the Antimatter's charge.
    pub prog: i32,
    pub credits: i32,
    /// Ticks the Maser has held its current target; the Gamma's next shot is a wave if odd.
    pub hold: i32,
    /// Moving pieces (Moonlets, rogue bodies) don't occupy the grid.
    pub mobile: bool,
    pub killed_by: Option<Kind>,
}

impl Piece {
    pub fn stats(&self) -> Stats {
        stats(self.kind, self.age)
    }
    pub fn size(&self) -> i32 {
        if self.mobile {
            1
        } else {
            self.stats().size
        }
    }
    /// The centre in half tiles.
    pub fn c2(&self) -> (i32, i32) {
        let s = self.size();
        (2 * self.x + s, 2 * self.y + s)
    }
    pub fn tiles(&self) -> Vec<(i32, i32)> {
        let s = self.size();
        let mut v = Vec::with_capacity((s * s) as usize);
        for y in self.y..self.y + s {
            for x in self.x..self.x + s {
                v.push((x, y));
            }
        }
        v
    }
    pub fn centre_tile(&self) -> (i32, i32) {
        let s = self.size();
        (self.x + s / 2, self.y + s / 2)
    }
    pub fn is_rogue(&self) -> bool {
        self.mobile && self.kind == Kind::Launcher
    }
    pub fn tall(&self) -> bool {
        !self.mobile && self.stats().tall
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RackPiece {
    pub poly: usize,
    pub rounds: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub faction: Faction,
    pub light: i32,
    pub rack: [Option<RackPiece>; RACK],
    pub age: u8,
    pub advancing: i32,
    /// Museum designs: (kind, the faction it came from, its Age).
    pub designs: Vec<(Kind, Faction, u8)>,
    pub turn_ready: i32,
    pub income: i32,
    pub spent: i32,
    pub lost_pieces: i32,
    pub killed: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoverKind {
    Pulse(i32),
    Stream(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub owner: u8,
    pub kind: MoverKind,
    pub x: i32,
    pub y: i32,
    /// The tile it's heading for and its progress toward it (0..TILE_STEPS).
    pub next: Option<(i32, i32)>,
    pub prog: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lob {
    pub owner: u8,
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub t: i32,
    pub total: i32,
    pub dmg: i32,
    pub venom: bool,
    pub kind: Kind,
    pub shooter: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub at: i32,
    pub owner: u8,
    pub kind: Kind,
    pub look: Faction,
    pub age: u8,
    pub x: i32,
    pub y: i32,
    pub facing: u8,
    pub level: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Express {
    pub owner: u8,
    pub depot: u32,
    pub route: Vec<(i32, i32)>,
    pub i: usize,
    pub forward: bool,
    pub prog: i32,
    pub wait: i32,
    pub fire_cd: i32,
}

/// What happened, for the screen and the sound. Positions are in tiles.
#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Shot { owner: u8, shape: Shape, kind: Kind, from: (i32, i32), to: (i32, i32) },
    Chain { from: (i32, i32), to: (i32, i32) },
    Hit { at: (i32, i32), dmg: i32 },
    Blast { at: (i32, i32), size: i32 },
    Fell { at: (i32, i32), kind: Kind, owner: u8 },
    Destroyed { at: (i32, i32), kind: Kind, owner: u8 },
    BridgeBroken { at: (i32, i32), owner: u8 },
    Crumbled { at: (i32, i32), owner: u8 },
    Built { at: (i32, i32), kind: Kind, owner: u8 },
    Arrived { at: (i32, i32), owner: u8, light: i32 },
    Croak { at: (i32, i32), r: i32 },
    Flare { at: (i32, i32), r: i32 },
    Annihilate { from: (i32, i32), to: (i32, i32) },
    Derail { at: (i32, i32) },
    Bewitch { at: (i32, i32) },
    LevelUp { at: (i32, i32) },
    AgeUp { owner: u8, age: u8 },
    WellRose { at: (i32, i32) },
    WellDry { at: (i32, i32), owner: u8 },
    Swallowed { at: (i32, i32) },
    Respawn { at: (i32, i32) },
    Unlocked { owner: u8, kind: Kind },
    Cancelled { at: (i32, i32) },
    Won { winner: Option<u8> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub map: Map,
    pub bridges: Vec<Option<Bridge>>,
    /// Piece id + 1 per tile (0: none). Mobile pieces aren't in it.
    pub occ: Vec<u32>,
    pub pieces: Vec<Piece>,
    pub next_id: u32,
    pub players: [Player; 2],
    pub movers: Vec<Mover>,
    pub lobs: Vec<Lob>,
    pub pending: Vec<Pending>,
    pub myths: Vec<(i32, i32, u8)>,
    pub express: Vec<Express>,
    pub tick: i32,
    pub round: i32,
    pub rng: Rng,
    pub events: Vec<Ev>,
    pub winner: Option<Option<u8>>,
    pub next_group: u32,
    pub span: span::Span,
    pub sight: combat::Sight,
}

pub const NO_TARGET: u32 = u32::MAX;

impl World {
    pub fn new(seed: u64, factions: [Faction; 2]) -> World {
        let map = Map::generate(seed);
        let n = (MAP_W * MAP_H) as usize;
        let mk = |f: Faction| Player {
            faction: f,
            light: START_LIGHT,
            rack: [None; RACK],
            age: 0,
            advancing: 0,
            designs: vec![],
            turn_ready: 0,
            income: 0,
            spent: 0,
            lost_pieces: 0,
            killed: 0,
        };
        let mut w = World {
            map,
            bridges: vec![None; n],
            occ: vec![0; n],
            pieces: vec![],
            next_id: 1,
            players: [mk(factions[0]), mk(factions[1])],
            movers: vec![],
            lobs: vec![],
            pending: vec![],
            myths: vec![],
            express: vec![],
            tick: 0,
            round: 0,
            rng: Rng::new(seed ^ 0x5EED),
            events: vec![],
            winner: None,
            next_group: 1,
            span: span::Span::default(),
            sight: combat::Sight::default(),
        };
        for p in 0..2u8 {
            let (x, y) = w.map.cores[p as usize];
            let id = w.spawn(p, Kind::Core, factions[p as usize], 0, x, y, 0);
            w.piece_mut(id).unwrap().built = true;
            let hp = w.piece(id).unwrap().max_hp;
            w.piece_mut(id).unwrap().hp = hp;
        }
        // The rack starts full and half hardened, identical for both players.
        let mut deal = Rng::new(seed ^ 0xDEA1);
        for s in 0..RACK {
            let poly = deal.below(POLYS.len() as u32) as usize;
            for p in 0..2 {
                w.players[p].rack[s] = Some(RackPiece { poly, rounds: HARDEN_ROUNDS / 2 });
            }
        }
        w.span.dirty = true;
        w.refresh();
        w
    }

    // ---- pieces ---------------------------------------------------------------------------

    pub fn piece(&self, id: u32) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.id == id)
    }
    pub fn piece_mut(&mut self, id: u32) -> Option<&mut Piece> {
        self.pieces.iter_mut().find(|p| p.id == id)
    }
    pub fn at(&self, x: i32, y: i32) -> Option<&Piece> {
        if !inb(x, y) {
            return None;
        }
        let o = self.occ[idx(x, y)];
        if o == 0 {
            None
        } else {
            self.piece(o - 1)
        }
    }
    pub fn bridge(&self, x: i32, y: i32) -> Option<&Bridge> {
        if inb(x, y) {
            self.bridges[idx(x, y)].as_ref()
        } else {
            None
        }
    }
    pub fn core(&self, p: u8) -> Option<&Piece> {
        self.pieces.iter().find(|q| q.owner == p && q.kind == Kind::Core)
    }
    pub fn faction(&self, p: u8) -> Faction {
        self.players[p as usize].faction
    }

    /// Place a new piece (a site until its stream arrives, unless `built` is set later).
    pub fn spawn(&mut self, owner: u8, kind: Kind, look: Faction, age: u8, x: i32, y: i32, facing: u8) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let s = stats(kind, age);
        let mut p = Piece {
            id,
            owner,
            kind,
            look,
            age,
            x,
            y,
            facing,
            hp: (s.hp * SITE_HP_PCT / 100).max(1),
            max_hp: s.hp,
            built: false,
            cooldown: s.reload,
            target: None,
            last_hit: -1000,
            fired_at: -1000,
            venom: 0,
            bewitched: 0,
            charted: -1,
            grow: 0,
            level: 1,
            dealt: 0,
            link: None,
            prog: 0,
            credits: if kind == Kind::NextGame { R::CREDITS } else { 0 },
            hold: 0,
            mobile: false,
            killed_by: None,
        };
        if kind == Kind::Moonlet {
            p.mobile = true;
        }
        if !p.mobile {
            for (tx, ty) in p.tiles() {
                self.occ[idx(tx, ty)] = id + 1;
            }
        }
        self.pieces.push(p);
        self.span.dirty = true;
        id
    }

    /// A site's stream has arrived: the piece comes alive.
    pub fn finish(&mut self, id: u32) {
        let tick = self.tick;
        let Some(p) = self.piece_mut(id) else { return };
        if p.built {
            return;
        }
        p.built = true;
        let s = p.stats();
        p.hp = p.max_hp;
        if p.look == Faction::Marsh && p.kind != Kind::Core {
            p.grow = 0;
            p.max_hp = s.hp * R::GROW_START / 100;
            p.hp = p.max_hp;
        } else {
            p.grow = R::GROW_TICKS;
        }
        p.cooldown = s.reload;
        p.fired_at = tick - 1000;
        let at = (p.x, p.y);
        let (kind, owner) = (p.kind, p.owner);
        if kind == Kind::Depot {
            self.express_for(id);
        }
        if kind == Kind::Pylon {
            self.link_pylon(id);
        }
        self.events.push(Ev::Built { at, kind, owner });
        self.span.dirty = true;
    }

    // ---- the turn -------------------------------------------------------------------------

    /// Apply both players' plans at once. Orders whose tiles both players claimed are cancelled.
    pub fn resolve(&mut self, plans: [&[Order]; 2]) {
        let claims: [Vec<(i32, i32)>; 2] = [0, 1].map(|p| plans[p].iter().flat_map(|o| o.claims(self, p as u8)).collect());
        let clash = |t: &(i32, i32)| claims[0].contains(t) && claims[1].contains(t);
        // Two Relays on the same islet cancel too.
        let relay_islets: [Vec<usize>; 2] = [0, 1].map(|p| {
            plans[p]
                .iter()
                .filter_map(|o| match o {
                    Order::Build { kind: Kind::Relay, x, y, .. } => self.map.islet_at(*x, *y),
                    _ => None,
                })
                .collect()
        });
        for p in 0..2u8 {
            for o in plans[p as usize] {
                let mine = o.claims(self, p);
                let relay_clash = matches!(o, Order::Build { kind: Kind::Relay, x, y, .. }
                    if self.map.islet_at(*x, *y).is_some_and(|k| relay_islets[1 - p as usize].contains(&k)));
                if mine.iter().any(clash) || relay_clash {
                    if let Some(t) = mine.first() {
                        self.events.push(Ev::Cancelled { at: *t });
                    }
                    continue;
                }
                let _ = o.apply(self, p);
            }
        }
        self.refresh();
    }

    /// Run one fight round.
    pub fn fight(&mut self) {
        for _ in 0..ROUND_TICKS {
            if self.winner.is_some() {
                break;
            }
            self.step();
        }
        self.end_round();
    }

    /// After a round's ticks: the rack hardens and refills, and Wells may rise.
    pub fn end_round(&mut self) {
        self.round += 1;
        // The rack: hardening, and one empty slot refills.
        for p in 0..2 {
            let marsh = self.players[p].faction == Faction::Marsh;
            for s in self.players[p].rack.iter_mut().flatten() {
                s.rounds += if marsh { 2 } else { 1 };
            }
            for _ in 0..2 {
                if let Some(slot) = self.players[p].rack.iter().position(|s| s.is_none()) {
                    let poly = self.rng.below(POLYS.len() as u32) as usize;
                    self.players[p].rack[slot] = Some(RackPiece { poly, rounds: 0 });
                }
            }
        }
        if self.round % NEW_WELL_ROUNDS == 0 {
            for at in self.map.raise_wells() {
                self.events.push(Ev::WellRose { at });
            }
        }
    }

    /// One tick of game time.
    pub fn step(&mut self) {
        self.tick += 1;
        self.refresh();
        span::crumble(self);
        self.move_movers();
        self.economy();
        combat::tick(self);
        self.pending_spawns();
        self.ages();
        self.check_win();
    }

    pub fn refresh(&mut self) {
        if self.span.dirty {
            span::recompute(self);
        }
        if self.sight.seen[0].is_empty() {
            combat::compute_sight(self);
        }
    }

    fn check_win(&mut self) {
        if self.winner.is_some() {
            return;
        }
        let alive = [self.core(0).is_some(), self.core(1).is_some()];
        let w = match alive {
            [true, true] => return,
            [true, false] => Some(0),
            [false, true] => Some(1),
            [false, false] => None,
        };
        self.winner = Some(w);
        self.events.push(Ev::Won { winner: w });
    }

    fn ages(&mut self) {
        for p in 0..2u8 {
            let pl = &mut self.players[p as usize];
            if pl.advancing > 0 {
                pl.advancing -= 1;
                if pl.advancing == 0 {
                    pl.age = (pl.age + 1).min(4);
                    let age = pl.age;
                    self.events.push(Ev::AgeUp { owner: p, age });
                    for q in self.pieces.iter_mut().filter(|q| q.owner == p && q.look == Faction::Chron && !q.mobile) {
                        let old = q.max_hp;
                        q.age = age;
                        q.max_hp = stats(q.kind, age).hp;
                        q.hp = (q.hp as i64 * q.max_hp as i64 / old.max(1) as i64) as i32;
                    }
                }
            }
        }
    }

    fn pending_spawns(&mut self) {
        let now = self.tick;
        let due: Vec<Pending> = self.pending.iter().filter(|p| p.at <= now).cloned().collect();
        self.pending.retain(|p| p.at > now);
        for d in due {
            let s = stats(d.kind, d.age);
            let free = (d.y..d.y + s.size).all(|y| (d.x..d.x + s.size).all(|x| inb(x, y) && self.occ[idx(x, y)] == 0 && self.bridges[idx(x, y)].is_none()));
            if !free || !span::supported_at(self, d.owner, d.x, d.y, s.size) {
                continue;
            }
            let id = self.spawn(d.owner, d.kind, d.look, d.age, d.x, d.y, d.facing);
            self.finish(id);
            if let Some(p) = self.piece_mut(id) {
                p.level = d.level;
                p.grow = R::GROW_TICKS;
            }
            self.events.push(Ev::Respawn { at: (d.x, d.y) });
        }
    }

    // ---- Light ----------------------------------------------------------------------------

    fn economy(&mut self) {
        let t = self.tick;
        let mut new = vec![];
        for p in &self.pieces {
            if !p.built {
                continue;
            }
            match p.kind {
                Kind::Tap if t % PULSE_EVERY == (p.id as i32 % PULSE_EVERY) => new.push((p.owner, p.x, p.y, PULSE, true)),
                Kind::DewCup if t % R::DEW_EVERY == (p.id as i32 % R::DEW_EVERY) && self.grown_pct(p) > 0 => {
                    let near = self
                        .pieces
                        .iter()
                        .any(|q| q.id != p.id && q.kind == Kind::DewCup && q.owner == p.owner && (q.x - p.x).abs().max((q.y - p.y).abs()) <= R::DEW_SHARE_R);
                    let amt = if near { R::DEW / 2 } else { R::DEW };
                    new.push((p.owner, p.x, p.y, amt, false));
                }
                _ => {}
            }
        }
        for (owner, x, y, amt, from_well) in new {
            if from_well {
                let Some(k) = self.map.islet_at(x, y) else { continue };
                let left = self.map.islets[k].well_light;
                if left <= 0 {
                    continue;
                }
                let take = amt.min(left);
                self.map.islets[k].well_light -= take;
                if self.map.islets[k].well_light <= 0 {
                    self.events.push(Ev::WellDry { at: (x, y), owner });
                }
                self.movers.push(Mover { owner, kind: MoverKind::Pulse(take), x, y, next: None, prog: 0 });
            } else {
                self.movers.push(Mover { owner, kind: MoverKind::Pulse(amt), x, y, next: None, prog: 0 });
            }
        }
    }

    fn move_movers(&mut self) {
        span::prepare_streams(self);
        let mut done = vec![];
        let mut ms = std::mem::take(&mut self.movers);
        for (i, m) in ms.iter_mut().enumerate() {
            let p = m.owner as usize;
            // Where is it going?
            let goal_reached = match m.kind {
                MoverKind::Pulse(_) => self.span.cdist[p].get(idx(m.x, m.y)).copied() == Some(0),
                MoverKind::Stream(id) => match self.piece(id) {
                    None => {
                        done.push(i);
                        continue;
                    }
                    Some(site) => span::adjacent_to(site, m.x, m.y) || site.tiles().contains(&(m.x, m.y)),
                },
            };
            if goal_reached {
                done.push(i);
                continue;
            }
            if m.next.is_none() {
                m.next = match m.kind {
                    MoverKind::Pulse(_) => span::downhill(self, p, &self.span.cdist[p], m.x, m.y),
                    MoverKind::Stream(id) => span::toward_site(self, p, id, m.x, m.y),
                };
                m.prog = 0;
            }
            let Some((nx, ny)) = m.next else { continue };
            if !self.span.on[p][idx(nx, ny)] {
                m.next = None;
                continue;
            }
            let mut speed = MOVE_BASE;
            if let Some(b) = self.bridge(m.x, m.y) {
                if b.owner == m.owner && self.faction(m.owner) == Faction::Electric {
                    speed *= 2;
                }
            }
            if matches!(m.kind, MoverKind::Pulse(_)) && self.express.iter().any(|e| e.owner == m.owner && e.route.contains(&(m.x, m.y))) {
                speed = MOVE_BASE * 3;
            }
            if combat::in_enemy_aura(self, m.owner, Kind::Hours, m.x, m.y) {
                speed /= 2;
            }
            m.prog += speed;
            if m.prog >= TILE_STEPS {
                m.x = nx;
                m.y = ny;
                m.next = None;
                m.prog = 0;
            }
        }
        for &i in done.iter().rev() {
            let m = ms.remove(i);
            match m.kind {
                MoverKind::Pulse(a) => {
                    self.players[m.owner as usize].light += a;
                    self.players[m.owner as usize].income += a;
                    self.events.push(Ev::Arrived { at: (m.x, m.y), owner: m.owner, light: a });
                }
                MoverKind::Stream(id) => self.finish(id),
            }
        }
        ms.append(&mut self.movers);
        self.movers = ms;
    }

    /// Start a build stream toward a new site from the nearest Core or Relay.
    pub fn stream_to(&mut self, owner: u8, site: u32) {
        let p = owner as usize;
        let Some(s) = self.piece(site).cloned() else { return };
        // The collector nearest by path: walk from the site over the span.
        let start = span::nearest_collector(self, p, &s);
        let (x, y) = start.unwrap_or_else(|| self.core(owner).map(|c| c.centre_tile()).unwrap_or((s.x, s.y)));
        self.movers.push(Mover { owner, kind: MoverKind::Stream(site), x, y, next: None, prog: 0 });
    }

    // ---- small helpers ----------------------------------------------------------------------

    /// How grown a Marsh piece is, 40..=100 (100 for everyone else).
    pub fn grown_pct(&self, p: &Piece) -> i32 {
        if p.look != Faction::Marsh || p.kind == Kind::Core {
            return 100;
        }
        R::GROW_START + (100 - R::GROW_START) * p.grow.min(R::GROW_TICKS) / R::GROW_TICKS
    }

    pub fn express_for(&mut self, depot: u32) {
        let Some(d) = self.piece(depot).cloned() else { return };
        let route = span::rail_route(self, &d);
        if route.len() >= 2 {
            self.express.retain(|e| e.depot != depot);
            self.express.push(Express { owner: d.owner, depot, route, i: 0, forward: true, prog: 0, wait: 0, fire_cd: 0 });
        }
    }

    fn link_pylon(&mut self, id: u32) {
        let Some(me) = self.piece(id).cloned() else { return };
        if me.link.is_some() {
            return;
        }
        let partner = self
            .pieces
            .iter()
            .filter(|q| q.id != id && q.kind == Kind::Pylon && q.owner == me.owner && q.built && q.link.is_none())
            .filter(|q| (q.x - me.x).pow(2) + (q.y - me.y).pow(2) <= R::PYLON_SPAN * R::PYLON_SPAN)
            .min_by_key(|q| (q.x - me.x).pow(2) + (q.y - me.y).pow(2))
            .map(|q| q.id);
        if let Some(o) = partner {
            self.piece_mut(id).unwrap().link = Some(o);
            self.piece_mut(o).unwrap().link = Some(id);
        }
    }
}

#[cfg(test)]
mod tests;

impl World {
    /// A text picture of the map, for debugging bots: `#` land, `W` a Well, `=` and `-` the two
    /// players' bridges (cracked in lower case `:` and `.`), pieces as their kind's first letter
    /// (upper case player 0, lower case player 1).
    pub fn ascii(&self) -> String {
        let mut s = String::new();
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let c = if let Some(p) = self.at(x, y) {
                    let ch = format!("{:?}", p.kind).chars().next().unwrap();
                    if p.owner == 0 { ch.to_ascii_uppercase() } else { ch.to_ascii_lowercase() }
                } else if let Some(b) = self.bridge(x, y) {
                    match (b.owner, b.hard) {
                        (0, true) => '=',
                        (0, false) => ':',
                        (_, true) => '-',
                        _ => '.',
                    }
                } else if let Some(k) = self.map.islet_at(x, y) {
                    if self.map.islets[k].well == Some((x, y)) { 'W' } else { '#' }
                } else {
                    ' '
                };
                s.push(c);
            }
            s.push('\n');
        }
        s
    }
}
