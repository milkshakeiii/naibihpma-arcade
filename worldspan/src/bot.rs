//! Scripted players: the opponent in single-player games, and the decisions test. A `Steady`
//! bot plays the way the game is meant to be played: reach for Wells, Tap them, push a viaduct
//! toward the rival under cover of Sources, guns facing the enemy and walls in front. `Random`
//! takes legal actions at random; `Idle` does nothing. `Without` takes one lever away from the
//! steady bot, to check that the lever matters.

use crate::data::*;
use crate::rng::Rng;
use crate::sim::orders::{check, No};
use crate::sim::{idx, inb, Order, World, MAP_H, MAP_W};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Steady,
    Random,
    Idle,
}

/// One lever taken away from the steady bot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    Nothing,
    /// Faces guns at random.
    Facing,
    /// Never builds walls, mirrors or fields.
    Walls,
    /// Never builds Sources (so no tiers beyond 1).
    Sources,
    /// Lays every bridge at once, cracked or not.
    Patience,
    /// Packs guns shoulder to shoulder.
    Spacing,
    /// Never Taps a Well beyond the home island.
    Expansion,
    /// The faction's signature piece or action is never used.
    Signature,
}

#[derive(Clone, Debug)]
pub struct Bot {
    pub style: Style,
    pub without: Without,
    rng: Rng,
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn d2(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}

/// The cardinal direction from a toward b.
pub fn facing_to(a: (i32, i32), b: (i32, i32)) -> u8 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if dx.abs() >= dy.abs() {
        if dx >= 0 {
            1
        } else {
            3
        }
    } else if dy >= 0 {
        2
    } else {
        0
    }
}

impl Bot {
    pub fn new(style: Style, seed: u64) -> Bot {
        Bot { style, without: Without::Nothing, rng: Rng::new(seed ^ 0xB07) }
    }
    pub fn without(mut self, w: Without) -> Bot {
        self.without = w;
        self
    }

    /// The orders for this turn. Each is checked against a preview that already holds the
    /// earlier ones, so the plan is legal as a whole.
    pub fn plan(&mut self, w: &World, p: u8) -> Vec<Order> {
        let mut v = w.clone();
        let mut out = vec![];
        if w.winner.is_some() || w.core(p).is_none() {
            return out;
        }
        match self.style {
            Style::Idle => {}
            Style::Random => self.random(&mut v, p, &mut out),
            Style::Steady => self.steady(&mut v, p, &mut out),
        }
        out
    }

    fn push(v: &mut World, p: u8, o: Order, out: &mut Vec<Order>) -> bool {
        if o.apply(v, p).is_ok() {
            out.push(o);
            true
        } else {
            false
        }
    }

    // ---- where things can go ------------------------------------------------------------

    /// Void or land tiles touching the span, nearest `focus` first.
    fn edge_tiles(v: &World, p: u8, focus: (i32, i32), limit: usize) -> Vec<(i32, i32)> {
        let on = &v.span.on[p as usize];
        let mut t = vec![];
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                if !on[idx(x, y)] {
                    continue;
                }
                for (dx, dy) in DIRS {
                    let (nx, ny) = (x + dx, y + dy);
                    if inb(nx, ny) && !on[idx(nx, ny)] && v.bridges[idx(nx, ny)].is_none() && v.occ[idx(nx, ny)] == 0 {
                        t.push((nx, ny));
                    }
                }
                // Land tiles of the span are fine for building too.
                if v.map.is_land(x, y) && v.occ[idx(x, y)] == 0 {
                    t.push((x, y));
                }
            }
        }
        // Ties are broken the same way for both sides of the (half-turn symmetric) map.
        let norm = |q: (i32, i32)| if p == 0 { q } else { (MAP_W - 1 - q.0, MAP_H - 1 - q.1) };
        t.sort_by_key(|&q| (d2(q, focus), norm(q)));
        t.dedup();
        t.truncate(limit);
        t
    }

    /// Try to build `kind` near `focus`, aimed at `aim`: the nearest legal spot inside enough
    /// fields.
    fn build_near(&mut self, v: &mut World, p: u8, kind: Kind, focus: (i32, i32), aim: (i32, i32), out: &mut Vec<Order>, spread: bool) -> bool {
        let look = v.faction(p);
        let age = v.players[p as usize].age;
        let st = stats(kind, age);
        if v.players[p as usize].light < st.cost {
            return false;
        }
        let size = st.size;
        let need = if st.is_source() || matches!(kind, Kind::Tap | Kind::Relay) {
            0
        } else if look == Faction::Chron {
            if kind == Kind::GreatWork { 2 } else { 1 }
        } else {
            (st.tier as u8).max(1)
        };
        let fields = &v.span.fields[p as usize];
        let mut tiles = Self::edge_tiles(v, p, focus, usize::MAX);
        tiles.retain(|&(x, y)| {
            let c = (x + size / 2, y + size / 2);
            inb(c.0, c.1) && fields[idx(c.0, c.1)] >= need
        });
        if spread {
            // Keep a tile between guns, so one blast doesn't take two.
            tiles.retain(|&(x, y)| {
                (x - 1..=x + size).all(|xx| (y - 1..=y + size).all(|yy| !v.at(xx, yy).is_some_and(|q| q.owner == p && q.stats().role == Role::Gun)))
            });
        }
        tiles.truncate(80);
        for (x, y) in tiles {
            for (ox, oy) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
                if size == 1 && (ox, oy) != (0, 0) {
                    continue;
                }
                let (bx, by) = (x + ox, y + oy);
                let mut facing = facing_to((bx, by), aim);
                if self.without == Without::Facing {
                    facing = self.rng.below(4) as u8;
                }
                if kind == Kind::Beta {
                    facing = self.rng.below(2) as u8;
                }
                let o = Order::Build { kind, look, x: bx, y: by, facing, anchor: None };
                if check(v, p, &o).is_ok() {
                    return Self::push(v, p, o, out);
                }
            }
        }
        false
    }

    // ---- the steady plan -------------------------------------------------------------------

    fn steady(&mut self, v: &mut World, p: u8, out: &mut Vec<Order>) {
        let f = v.faction(p);
        let me = v.core(p).unwrap().centre_tile();
        let foe_core = v.core(1 - p).map(|c| c.centre_tile()).unwrap_or(me);
        let round = v.round;

        // 1. Tap every Well the span reaches.
        let wells: Vec<(i32, i32)> = v
            .map
            .islets
            .iter()
            .enumerate()
            .filter(|(k, i)| i.well.is_some() && i.well_light > 0 && (self.without != Without::Expansion || i.home == Some(p)) && { let _ = k; true })
            .map(|(_, i)| i.well.unwrap())
            .collect();
        for &(wx, wy) in &wells {
            if v.span.on[p as usize][idx(wx, wy)] && v.occ[idx(wx, wy)] == 0 {
                Self::push(v, p, Order::Build { kind: Kind::Tap, look: f, x: wx, y: wy, facing: 0, anchor: None }, out);
            }
        }

        // 2. Where to reach: one piece toward the nearest Well we don't have, and, once there's
        // income, one toward the rival's Core.
        let taps = v.pieces.iter().filter(|q| q.owner == p && q.kind == Kind::Tap).count();
        let spear = self.frontier(v, p, foe_core);
        let well_goal = wells
            .iter()
            .filter(|&&(wx, wy)| !v.span.on[p as usize][idx(wx, wy)] && v.occ[idx(wx, wy)] == 0)
            .filter(|&&wt| d2(wt, me) <= d2(wt, foe_core) || round > 40)
            .min_by_key(|&&wt| d2(wt, me))
            .copied();
        let threatened = self.enemy_near(v, p, 14);
        if let Some(g) = well_goal {
            self.lay_toward(v, p, g, out);
        }
        if taps >= 2 || round >= 6 || well_goal.is_none() {
            // Straight at the Core, or around whatever blocks the way.
            if !self.lay_toward(v, p, foe_core, out) {
                let side = if self.rng.chance(1, 2) { 1 } else { -1 };
                let detour = (((spear.0 + foe_core.0) / 2), (spear.1 + side * 18).clamp(2, MAP_H - 3));
                self.lay_toward(v, p, detour, out);
            }
        }
        let front = spear;
        // 3. Relays on far islets, so streams start closer.
        if v.players[p as usize].light >= 900 {
            if let Some((x, y)) = self.relay_spot(v, p, me) {
                Self::push(v, p, Order::Build { kind: Kind::Relay, look: f, x, y, facing: 0, anchor: None }, out);
            }
        }


        // 5. Siege: once the viaduct's head is near the rival's Core, lay Sources there and line
        // heavy guns up on the Core's rows and columns.
        let front = self.frontier(v, p, foe_core);
        let saving = d2(front, foe_core) <= 34 * 34 && self.siege(v, p, front, out);
        if saving {
            return;
        }

        // The faction's own moves.
        if self.without != Without::Signature {
            self.signature(v, p, out, front, foe_core);
        }

        // Sources toward the front, so higher tiers can be placed there.
        let src = *f.roster().iter().find(|&&k| stats(k, 0).is_source()).unwrap();
        if self.without != Without::Sources {
            for _ in 0..2 {
                let fields_at_front = v.span.fields[p as usize][idx(front.0, front.1)];
                let src_near = v.pieces.iter().filter(|q| q.owner == p && q.stats().is_source() && d2(q.centre_tile(), front) <= 8 * 8).count();
                let src_all = v.pieces.iter().filter(|q| q.owner == p && q.stats().is_source() && q.kind != Kind::Core).count();
                if fields_at_front >= 3 || src_near >= 2 || src_all >= 3 + round as usize / 8 || v.players[p as usize].light < stats(src, v.players[p as usize].age).cost + 100 {
                    break;
                }
                if !self.build_near(v, p, src, front, foe_core, out, false) {
                    break;
                }
            }
        }

        // 6. Guns: the strongest that fits near the front, aimed at the nearest enemy or the
        // rival's Core; then cheaper ones while Light lasts. A wall goes in front when the enemy
        // is near.
        let aim = self.nearest_enemy(v, p, front).unwrap_or(foe_core);
        let mut guns: Vec<Kind> = f.roster().iter().copied().filter(|&k| stats(k, 0).role == Role::Gun).collect();
        guns.sort_by_key(|&k| -(stats(k, v.players[p as usize].age).cost));
        let spread = self.without != Without::Spacing;
        if threatened && self.without != Without::Walls {
            let wall = f.roster().iter().copied().find(|&k| matches!(stats(k, 0).role, Role::Wall) && k != Kind::Moonlet);
            if let Some(k) = wall {
                // Shield the gun most exposed to an enemy gun: a wall two tiles toward it soaks
                // that gun's fire, since towers shoot the nearest thing.
                let mine: Vec<(i32, i32)> = v.pieces.iter().filter(|q| q.owner == p && q.stats().role == Role::Gun).map(|q| q.centre_tile()).collect();
                let foes: Vec<(i32, i32)> = v
                    .pieces
                    .iter()
                    .filter(|q| q.owner != p && q.stats().role == Role::Gun && crate::sim::combat::seen_by(v, p, q))
                    .map(|q| q.centre_tile())
                    .collect();
                let pair = mine.iter().flat_map(|&m| foes.iter().map(move |&e| (d2(m, e), m, e))).min();
                if let Some((dd, m, e)) = pair {
                    if dd <= 20 * 20 {
                        let len = ((dd as f64).sqrt() as i32).max(1);
                        let at = (m.0 + (e.0 - m.0) * 2 / len, m.1 + (e.1 - m.1) * 2 / len);
                        self.build_near(v, p, k, at, e, out, false);
                    }
                }
            }
        }
        // Save for the heaviest gun the front's fields allow, rather than fritter it away.
        let ff = v.span.fields[p as usize][idx(front.0, front.1)];
        let age = v.players[p as usize].age;
        let heavy = guns.iter().copied().find(|&k| {
            let st = stats(k, age);
            let need = if f == Faction::Chron { if k == Kind::GreatWork { 2 } else { 1 } } else { st.tier.max(1) };
            st.shape == Shape::Line && ff >= need && !(f == Faction::Chron && k == Kind::GreatWork && age < 2)
        });
        let reserve = match heavy {
            Some(k) if v.players[p as usize].light < stats(k, age).cost => stats(k, age).cost,
            _ => 0,
        };
        let mut cheap_left = if reserve > 0 { 1 } else { 6 };
        for _ in 0..6 {
            if v.players[p as usize].light < 300 {
                break;
            }
            if reserve > 0 && v.players[p as usize].light < reserve {
                if cheap_left == 0 {
                    break;
                }
                cheap_left -= 1;
            }
            let mut placed = false;
            for &k in &guns {
                let cap = match stats(k, 0).shape {
                    Shape::Drift => 2,
                    _ => usize::MAX,
                };
                if v.pieces.iter().filter(|q| q.owner == p && q.kind == k).count() >= cap {
                    continue;
                }
                if self.build_near(v, p, k, front, aim, out, spread) {
                    placed = true;
                    break;
                }
            }
            if !placed {
                break;
            }
        }
        // Guard the Taps the rival can reach.
        for t in v.pieces.iter().filter(|q| q.owner == p && q.kind == Kind::Tap).map(|q| q.centre_tile()).collect::<Vec<_>>() {
            if v.players[p as usize].light < 600 {
                break;
            }
            let guarded = v.pieces.iter().any(|q| q.owner == p && q.stats().role == Role::Gun && d2(q.centre_tile(), t) <= 36);
            let danger = v.pieces.iter().any(|q| q.owner != p && d2(q.centre_tile(), t) <= 20 * 20);
            if !guarded && danger {
                if let Some(&cheap) = guns.last() {
                    self.build_near(v, p, cheap, t, foe_core, out, spread);
                }
            }
        }
    }

    fn siege(&mut self, v: &mut World, p: u8, front: (i32, i32), out: &mut Vec<Order>) -> bool {
        let f = v.faction(p);
        let Some(core) = v.core(1 - p).cloned() else { return false };
        let (cx, cy) = (core.x, core.y);
        let age = v.players[p as usize].age;
        let src = *f.roster().iter().find(|&&k| stats(k, 0).is_source()).unwrap();
        if self.without != Without::Sources && v.span.fields[p as usize][idx(front.0, front.1)] < 3 {
            self.build_near(v, p, src, front, core.centre_tile(), out, false);
        }
        let mut guns: Vec<Kind> = f.roster().iter().copied().filter(|&k| stats(k, age).role == Role::Gun).collect();
        guns.sort_by_key(|&k| -(stats(k, age).cost));
        for _ in 0..3 {
            let mut placed = false;
            for &k in &guns {
                let st = stats(k, age);
                if v.players[p as usize].light < st.cost {
                    continue;
                }
                let need = if f == Faction::Chron { if k == Kind::GreatWork { 2 } else { 1 } } else { st.tier.max(1) };
                let size = st.size;
                let tiles = Self::edge_tiles(v, p, core.centre_tile(), 400);
                for (x, y) in tiles {
                    for (ox, oy) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
                        if size == 1 && (ox, oy) != (0, 0) {
                            continue;
                        }
                        let (bx, by) = (x + ox, y + oy);
                        let c = (bx + size / 2, by + size / 2);
                        if !inb(c.0, c.1) || v.span.fields[p as usize][idx(c.0, c.1)] < need {
                            continue;
                        }
                        let (mx, my) = (bx + size / 2, by + size / 2);
                        let facing = match st.shape {
                            Shape::Line => {
                                let row = my >= cy && my < cy + 3;
                                let col = mx >= cx && mx < cx + 3;
                                let dist = if row { (mx - cx - 1).abs() } else { (my - cy - 1).abs() };
                                if !(row || col) || dist > st.range - 1 {
                                    continue;
                                }
                                if row {
                                    if mx < cx { 1 } else { 3 }
                                } else if my < cy {
                                    2
                                } else {
                                    0
                                }
                            }
                            Shape::Lob | Shape::Ring | Shape::Cone => {
                                if d2((mx, my), core.centre_tile()) > (st.range - 1) * (st.range - 1) || d2((mx, my), core.centre_tile()) < st.min_range * st.min_range {
                                    continue;
                                }
                                facing_to((mx, my), core.centre_tile())
                            }
                            _ => continue,
                        };
                        let facing = if self.without == Without::Facing { self.rng.below(4) as u8 } else { facing };
                        let o = Order::Build { kind: k, look: f, x: bx, y: by, facing, anchor: None };
                        if check(v, p, &o).is_ok() && Self::push(v, p, o, out) {
                            placed = true;
                            break;
                        }
                    }
                    if placed {
                        break;
                    }
                }
                if placed {
                    break;
                }
            }
            if !placed {
                break;
            }
        }
        // Save for the heaviest siege gun, and raise fields in the Core's rows and columns where
        // the viaduct already reaches, so it can be placed.
        let heavy = guns.iter().copied().find(|&k| matches!(stats(k, age).shape, Shape::Line | Shape::Lob) && !(f == Faction::Chron && k == Kind::GreatWork && age < 2));
        let Some(heavy) = heavy else { return false };
        let hs = stats(heavy, age);
        let need = if f == Faction::Chron { if heavy == Kind::GreatWork { 2 } else { 1 } } else { hs.tier.max(1) };
        let band: Vec<(i32, i32)> = Self::edge_tiles(v, p, core.centre_tile(), 600)
            .into_iter()
            .filter(|&(x, y)| {
                let row = y >= cy - 1 && y < cy + 4;
                let col = x >= cx - 1 && x < cx + 4;
                (row || col) && d2((x, y), core.centre_tile()) <= (hs.range - 2) * (hs.range - 2)
            })
            .collect();
        if band.is_empty() {
            return false;
        }
        let best_fields = band.iter().map(|&(x, y)| v.span.fields[p as usize][idx(x, y)]).max().unwrap_or(0);
        let src_all = v.pieces.iter().filter(|q| q.owner == p && q.stats().is_source() && q.kind != Kind::Core).count();
        if best_fields < need && self.without != Without::Sources && src_all < 8 + v.round as usize / 10 {
            let src_cost = stats(src, age).cost;
            if v.players[p as usize].light >= src_cost {
                let at = band[0];
                self.build_near(v, p, src, at, core.centre_tile(), out, false);
            }
            return true;
        }
        v.players[p as usize].light < hs.cost
    }

    /// The span tile nearest the target: where the viaduct's head is.
    fn frontier(&self, v: &World, p: u8, target: (i32, i32)) -> (i32, i32) {
        let on = &v.span.on[p as usize];
        let norm = |q: (i32, i32)| if p == 0 { q } else { (MAP_W - 1 - q.0, MAP_H - 1 - q.1) };
        let mut best = v.core(p).map(|c| c.centre_tile()).unwrap_or((0, 0));
        let mut bd = (d2(best, target), norm(best));
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let k = (d2((x, y), target), norm((x, y)));
                if on[idx(x, y)] && k < bd {
                    bd = k;
                    best = (x, y);
                }
            }
        }
        best
    }

    /// An enemy gun is within `r` tiles of this tile.
    fn danger_near(&self, v: &World, p: u8, at: (i32, i32), r: i32) -> bool {
        v.pieces.iter().any(|q| q.owner != p && q.stats().role == Role::Gun && d2(q.centre_tile(), at) <= r * r)
    }

    /// An enemy gun is within `r` of one of ours.
    fn enemy_near(&self, v: &World, p: u8, r: i32) -> bool {
        let mine: Vec<(i32, i32)> = v.pieces.iter().filter(|q| q.owner == p).map(|q| q.centre_tile()).collect();
        v.pieces
            .iter()
            .filter(|q| q.owner != p && q.stats().role == Role::Gun && crate::sim::combat::seen_by(v, p, q))
            .any(|q| mine.iter().any(|&m| d2(m, q.centre_tile()) <= r * r))
    }

    fn nearest_enemy(&self, v: &World, p: u8, at: (i32, i32)) -> Option<(i32, i32)> {
        v.pieces
            .iter()
            .filter(|q| q.owner != p && !q.mobile && crate::sim::combat::seen_by(v, p, q))
            .map(|q| q.centre_tile())
            .filter(|&c| d2(c, at) <= 30 * 30)
            .min_by_key(|&c| d2(c, at))
    }

    /// Lay one rack piece that brings the span nearest the goal.
    fn lay_toward(&mut self, v: &mut World, p: u8, goal: (i32, i32), out: &mut Vec<Order>) -> bool {
        let on = &v.span.on[p as usize];
        let base = {
            let mut b = i32::MAX;
            for y in 0..MAP_H {
                for x in 0..MAP_W {
                    if on[idx(x, y)] {
                        b = b.min(d2((x, y), goal));
                    }
                }
            }
            b
        };
        let anchors = Self::edge_tiles(v, p, goal, 24);
        let rack = v.players[p as usize].rack;
        let mut best: Option<(i32, Order)> = None;
        for (slot, r) in rack.iter().enumerate() {
            let Some(r) = r else { continue };
            let hard = r.rounds >= HARDEN_ROUNDS;
            for rot in 0..4u8 {
                let tiles = poly_tiles(r.poly, rot);
                for &(ax, ay) in &anchors {
                    if v.map.is_land(ax, ay) {
                        continue;
                    }
                    for &(tx, ty) in &tiles {
                        let (x, y) = (ax - tx, ay - ty);
                        let o = Order::Bridge { slot, rot, x, y };
                        if check(v, p, &o).is_err() {
                            continue;
                        }
                        let mut dist = tiles.iter().map(|&(dx, dy)| d2((x + dx, y + dy), goal)).min().unwrap();
                        // Reaching an islet is worth a lot.
                        let joins = tiles.iter().any(|&(dx, dy)| {
                            DIRS.iter().any(|&(ex, ey)| {
                                let (nx, ny) = (x + dx + ex, y + dy + ey);
                                v.map.islet_at(nx, ny).is_some_and(|k| v.map.islets[k].home.is_none() && !v.span.on[p as usize][idx(nx, ny)])
                            })
                        });
                        if joins {
                            dist -= 400;
                        }
                        // Cracked pieces only when it gets us somewhere, or nobody can shoot them.
                        if !hard && self.without != Without::Patience && !joins && self.danger_near(v, p, (x, y), 16) {
                            dist += 60;
                        }
                        if best.as_ref().map_or(true, |b| dist < b.0) {
                            best = Some((dist, o));
                        }
                    }
                }
            }
        }
        match best {
            Some((d, o)) if d < base || self.without == Without::Patience => Self::push(v, p, o, out),
            _ => false,
        }
    }

    fn relay_spot(&self, v: &World, p: u8, me: (i32, i32)) -> Option<(i32, i32)> {
        let f = v.faction(p);
        for (k, i) in v.map.islets.iter().enumerate() {
            if i.home.is_some() || crate::sim::orders::relay_owner(v, k).is_some() {
                continue;
            }
            let Some(well) = i.well else { continue };
            if !v.span.on[p as usize][idx(well.0, well.1)] || d2(well, me) < 25 * 25 {
                continue;
            }
            for &(x, y) in &i.tiles {
                let o = Order::Build { kind: Kind::Relay, look: f, x, y, facing: 0, anchor: None };
                if check(v, p, &o).is_ok() {
                    return Some((x, y));
                }
            }
        }
        None
    }

    fn signature(&mut self, v: &mut World, p: u8, out: &mut Vec<Order>, front: (i32, i32), foe_core: (i32, i32)) {
        let f = v.faction(p);
        let light = v.players[p as usize].light;
        let has = |v: &World, k: Kind| v.pieces.iter().filter(|q| q.owner == p && q.kind == k).count();
        match f {
            Faction::Chron => {
                let age = v.players[p as usize].age;
                if age < 4 && v.round >= 4 && light >= AGE_COST[age as usize] + 150 {
                    Self::push(v, p, Order::Advance, out);
                }
            }
            Faction::Carto => {
                if has(v, Kind::Dish) < 1 + v.round as usize / 20 && light >= 450 {
                    self.build_near(v, p, Kind::Dish, front, foe_core, out, false);
                }
                // A moon around the most valuable tall gun without one.
                if light >= 600 && has(v, Kind::Moonlet) < 2 + v.round as usize / 20 {
                    let anchor = v
                        .pieces
                        .iter()
                        .filter(|q| q.owner == p && q.built && q.tall() && q.stats().role == Role::Gun)
                        .filter(|q| !v.pieces.iter().any(|m| m.kind == Kind::Moonlet && m.link == Some(q.id)))
                        .max_by_key(|q| q.stats().cost)
                        .map(|q| q.id);
                    if let Some(a) = anchor {
                        Self::push(v, p, Order::Build { kind: Kind::Moonlet, look: f, x: 0, y: 0, facing: 0, anchor: Some(a) }, out);
                    }
                }
                if light >= 1200 && has(v, Kind::Launcher) < 1 {
                    self.build_near(v, p, Kind::Launcher, front, foe_core, out, true);
                }
            }
            Faction::Marsh => {
                if has(v, Kind::DewCup) < 4 && light >= 350 {
                    self.build_near(v, p, Kind::DewCup, front, foe_core, out, false);
                }
                if light >= 1500 && has(v, Kind::Croak) < 1 && self.enemy_near(v, p, 16) {
                    self.build_near(v, p, Kind::Croak, front, foe_core, out, false);
                }
                if light >= 1000 && has(v, Kind::Loom) < 1 && self.enemy_near(v, p, 12) {
                    self.build_near(v, p, Kind::Loom, front, foe_core, out, false);
                }
                if light >= 900 && has(v, Kind::StarPond) < 1 + v.round as usize / 30 {
                    self.build_near(v, p, Kind::StarPond, front, foe_core, out, false);
                }
            }
            Faction::Electric => {
                if light >= 1000 && has(v, Kind::Tesla) < 1 + v.round as usize / 25 && self.enemy_near(v, p, 14) {
                    self.build_near(v, p, Kind::Tesla, front, foe_core, out, true);
                }
                if light >= 1100 && has(v, Kind::Museum) < 1 && self.enemy_near(v, p, 14) {
                    self.build_near(v, p, Kind::Museum, front, foe_core, out, false);
                }
                // Brass copies from the Museum.
                let designs = v.players[p as usize].designs.clone();
                if let Some(&(k, look, _)) = designs.first() {
                    if light >= stats(k, 0).cost + 200 {
                        let size = stats(k, 0).size;
                        for (x, y) in Self::edge_tiles(v, p, front, 80) {
                            let o = Order::Build { kind: k, look, x: x.min(MAP_W - size), y, facing: facing_to((x, y), foe_core), anchor: None };
                            if check(v, p, &o).is_ok() {
                                Self::push(v, p, o, out);
                                break;
                            }
                        }
                    }
                }
                if light >= 1900 && has(v, Kind::Depot) < 1 && v.round > 20 {
                    self.build_near(v, p, Kind::Depot, front, foe_core, out, false);
                }
            }
            Faction::Forms => {
                if light >= 700 && has(v, Kind::Beta) < v.round as usize / 12 && self.enemy_near(v, p, 16) && self.without != Without::Walls {
                    let toward = ((front.0 * 3 + foe_core.0) / 4, (front.1 * 3 + foe_core.1) / 4);
                    self.build_near(v, p, Kind::Beta, toward, foe_core, out, false);
                }
                if light >= 900 && has(v, Kind::Delta) < 2 * (v.round as usize / 15) && self.without != Without::Walls {
                    self.build_near(v, p, Kind::Delta, front, foe_core, out, false);
                }
            }
            Faction::Rad => {
                if light >= 800 && has(v, Kind::Nebular) < 1 + v.round as usize / 30 {
                    self.build_near(v, p, Kind::Nebular, front, foe_core, out, false);
                }
                if light >= 800 && has(v, Kind::Gravitational) < 1 && self.enemy_near(v, p, 16) {
                    self.build_near(v, p, Kind::Gravitational, front, foe_core, out, false);
                }
                if light >= 400 && has(v, Kind::Ultraviolet) < 2 + v.round as usize / 15 {
                    self.build_near(v, p, Kind::Ultraviolet, front, foe_core, out, true);
                }
                if light >= 1800 && self.enemy_near(v, p, 10) && has(v, Kind::Antimatter) < 1 {
                    self.build_near(v, p, Kind::Antimatter, front, foe_core, out, false);
                }
            }
            Faction::Lost => {
                if light >= 800 && has(v, Kind::Hours) < 1 && self.enemy_near(v, p, 14) {
                    self.build_near(v, p, Kind::Hours, front, foe_core, out, false);
                }
                if light >= 700 && has(v, Kind::Fog) < 1 && self.enemy_near(v, p, 18) {
                    self.build_near(v, p, Kind::Fog, front, foe_core, out, false);
                }
                if light >= 350 && has(v, Kind::WrongTurn) < 1 + v.round as usize / 20 && self.without != Without::Walls {
                    self.build_near(v, p, Kind::WrongTurn, front, foe_core, out, false);
                }
                if light >= 1600 && has(v, Kind::NextGame) < 1 && v.round > 25 {
                    self.build_near(v, p, Kind::NextGame, front, foe_core, out, false);
                }
            }
        }
    }

    // ---- random play -----------------------------------------------------------------------

    fn random(&mut self, v: &mut World, p: u8, out: &mut Vec<Order>) {
        let f = v.faction(p);
        let me = v.core(p).unwrap().centre_tile();
        // Random bridges near random edge tiles.
        for _ in 0..self.rng.range(0, 2) {
            let focus = (self.rng.range(0, MAP_W - 1), self.rng.range(0, MAP_H - 1));
            let anchors = Self::edge_tiles(v, p, focus, 12);
            let slot = self.rng.below(RACK as u32) as usize;
            let rot = self.rng.below(4) as u8;
            'a: for (ax, ay) in anchors {
                if let Some(r) = v.players[p as usize].rack[slot] {
                    for (tx, ty) in poly_tiles(r.poly, rot) {
                        let o = Order::Bridge { slot, rot, x: ax - tx, y: ay - ty };
                        if Self::push(v, p, o, out) {
                            break 'a;
                        }
                    }
                }
            }
        }
        // Random pieces, including Taps, at random spots on the span.
        let mut kinds: Vec<Kind> = f.roster().to_vec();
        kinds.push(Kind::Tap);
        kinds.push(Kind::Relay);
        for _ in 0..self.rng.range(0, 3) {
            let k = kinds[self.rng.below(kinds.len() as u32) as usize];
            let focus = (me.0 + self.rng.range(-30, 60) * if p == 0 { 1 } else { -1 }, self.rng.range(0, MAP_H - 1));
            let aim = (self.rng.range(0, MAP_W - 1), self.rng.range(0, MAP_H - 1));
            if k == Kind::Moonlet {
                continue;
            }
            if k == Kind::Tap {
                let wells: Vec<(i32, i32)> = v.map.islets.iter().filter_map(|i| i.well).collect();
                let wt = wells[self.rng.below(wells.len() as u32) as usize];
                Self::push(v, p, Order::Build { kind: k, look: f, x: wt.0, y: wt.1, facing: 0, anchor: None }, out);
                continue;
            }
            let mut b = self.clone();
            b.without = Without::Facing;
            b.build_near(v, p, k, focus, aim, out, false);
            self.rng = b.rng;
        }
        if f == Faction::Chron && self.rng.chance(1, 6) {
            Self::push(v, p, Order::Advance, out);
        }
    }
}

/// Why a check failed, for debugging bots.
pub fn why(v: &World, p: u8, o: &Order) -> Option<No> {
    check(v, p, o).err()
}
