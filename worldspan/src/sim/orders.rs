//! What a player can do while planning, and whether it's allowed. The same checks drive the
//! interface (a refused placement shows why) and the bots.

use super::*;
use crate::data::rules as R;

#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Bridge { slot: usize, rot: u8, x: i32, y: i32 },
    Build { kind: Kind, look: Faction, x: i32, y: i32, facing: u8, anchor: Option<u32> },
    Salvage { id: u32 },
    Advance,
    Turn { x: i32, y: i32 },
    Credit { id: u32 },
}

/// Why something can't be done (shown as an icon and a short word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    Light,
    Blocked,
    NotTouching,
    Field,
    Tier,
    Age,
    NeedWell,
    NeedIslet,
    Claimed,
    TooClose,
    NeedTall,
    Taken,
    Busy,
    Empty,
    Unknown,
}

impl No {
    pub fn word(self) -> &'static str {
        match self {
            No::Light => "NEED LIGHT",
            No::Blocked => "BLOCKED",
            No::NotTouching => "MUST TOUCH YOUR SPAN",
            No::Field => "OUTSIDE YOUR FIELDS",
            No::Tier => "NEEDS MORE FIELDS",
            No::Age => "NEEDS A LATER AGE",
            No::NeedWell => "ONLY ON A WELL",
            No::NeedIslet => "ONLY ON AN ISLET",
            No::Claimed => "CLAIMED",
            No::TooClose => "TOO NEAR YOUR CORE",
            No::NeedTall => "PICK A TALL PIECE",
            No::Taken => "TAKEN BY THE RIVAL",
            No::Busy => "NOT READY",
            No::Empty => "EMPTY",
            No::Unknown => "CAN'T",
        }
    }
}

impl Order {
    pub fn claims(&self, w: &World, p: u8) -> Vec<(i32, i32)> {
        match *self {
            Order::Bridge { slot, rot, x, y } => match w.players[p as usize].rack.get(slot).copied().flatten() {
                Some(r) => poly_tiles(r.poly, rot).into_iter().map(|(dx, dy)| (x + dx, y + dy)).collect(),
                None => vec![],
            },
            Order::Build { kind, x, y, .. } if kind != Kind::Moonlet => {
                let s = stats(kind, 0).size;
                let mut v = vec![];
                for ty in y..y + s {
                    for tx in x..x + s {
                        v.push((tx, ty));
                    }
                }
                v
            }
            _ => vec![],
        }
    }

    pub fn apply(&self, w: &mut World, p: u8) -> Result<(), No> {
        check(w, p, self)?;
        let pl = p as usize;
        match *self {
            Order::Bridge { slot, rot, x, y } => {
                let r = w.players[pl].rack[slot].take().unwrap();
                let hard = r.rounds >= HARDEN_ROUNDS;
                let group = w.next_group;
                w.next_group += 1;
                for (dx, dy) in poly_tiles(r.poly, rot) {
                    w.bridges[idx(x + dx, y + dy)] = Some(Bridge { owner: p, hp: if hard { HARD_HP } else { CRACKED_HP }, hard, group, cut: -1 });
                }
                w.span.dirty = true;
            }
            Order::Build { kind, look, x, y, facing, anchor } => {
                let (age, cost) = build_cost(w, p, kind, look, x, y);
                w.players[pl].light -= cost;
                w.players[pl].spent += cost;
                if look == Faction::Chron && cost < stats(kind, age).cost {
                    let s = stats(kind, age).size;
                    w.myths.retain(|&(mx, my, o)| !(o == p && mx >= x && mx < x + s && my >= y && my < y + s));
                }
                let (sx, sy) = match anchor {
                    Some(a) => w.piece(a).map(|q| (q.x, q.y)).unwrap_or((x, y)),
                    None => (x, y),
                };
                let id = w.spawn(p, kind, look, age, sx, sy, facing);
                if let Some(a) = anchor {
                    w.piece_mut(id).unwrap().link = Some(a);
                }
                w.refresh();
                let instant = w.players[pl].faction == Faction::Chron && w.players[pl].age >= 4;
                if instant || kind == Kind::Moonlet {
                    w.finish(id);
                } else {
                    w.stream_to(p, id);
                }
            }
            Order::Salvage { id } => {
                let q = w.piece(id).cloned().unwrap();
                if !q.built {
                    // Cancelling a site gives everything back.
                    w.players[pl].light += q.stats().cost * 3 / 4;
                }
                combat::destroy(w, id, combat::Cause::Salvaged);
                w.movers.retain(|m| m.kind != MoverKind::Stream(id));
            }
            Order::Advance => {
                let cost = AGE_COST[w.players[pl].age as usize];
                w.players[pl].light -= cost;
                w.players[pl].spent += cost;
                w.players[pl].advancing = AGE_TICKS;
            }
            Order::Turn { x, y } => {
                let (old, new) = turned(w, p, x, y).unwrap();
                let group = w.bridges[idx(x, y)].unwrap().group;
                for (tx, ty) in old {
                    w.bridges[idx(tx, ty)] = None;
                }
                for (tx, ty) in new {
                    w.bridges[idx(tx, ty)] = Some(Bridge { owner: p, hp: CRACKED_HP, hard: false, group, cut: -1 });
                }
                w.players[pl].turn_ready = w.tick + R::TURN_EVERY;
                w.span.dirty = true;
            }
            Order::Credit { id } => {
                w.players[pl].light -= R::CREDIT_COST;
                w.piece_mut(id).unwrap().credits += 1;
            }
        }
        w.refresh();
        Ok(())
    }
}

/// The Age a build would have, and what it costs (half on a Myth stone).
pub fn build_cost(w: &World, p: u8, kind: Kind, look: Faction, x: i32, y: i32) -> (u8, i32) {
    let pl = &w.players[p as usize];
    let age = if look == pl.faction {
        pl.age
    } else {
        pl.designs.iter().find(|d| d.0 == kind && d.1 == look).map(|d| d.2).unwrap_or(0)
    };
    let s = stats(kind, age);
    let mut cost = s.cost;
    if look == Faction::Chron && look == pl.faction {
        let on_myth = w.myths.iter().any(|&(mx, my, o)| o == p && mx >= x && mx < x + s.size && my >= y && my < y + s.size);
        if on_myth {
            cost /= 2;
        }
    }
    (age, cost)
}

/// Can player `p` do this now?
pub fn check(w: &World, p: u8, o: &Order) -> Result<(), No> {
    let pl = &w.players[p as usize];
    match *o {
        Order::Bridge { slot, rot, x, y } => {
            let r = pl.rack.get(slot).copied().flatten().ok_or(No::Empty)?;
            let tiles = poly_tiles(r.poly, rot);
            let mut touches = false;
            for &(dx, dy) in &tiles {
                let (tx, ty) = (x + dx, y + dy);
                if !inb(tx, ty) || w.map.is_land(tx, ty) || w.bridges[idx(tx, ty)].is_some() || w.occ[idx(tx, ty)] != 0 {
                    return Err(No::Blocked);
                }
                for (ax, ay) in [(tx + 1, ty), (tx - 1, ty), (tx, ty + 1), (tx, ty - 1)] {
                    if inb(ax, ay) && w.span.on[p as usize][idx(ax, ay)] {
                        touches = true;
                    }
                }
            }
            if !touches {
                return Err(No::NotTouching);
            }
            Ok(())
        }
        Order::Build { kind, look, x, y, facing, anchor } => {
            if kind == Kind::Core || facing > 3 {
                return Err(No::Unknown);
            }
            let own = pl.faction.roster().contains(&kind) && look == pl.faction;
            let copy = look != pl.faction && pl.designs.iter().any(|d| d.0 == kind && d.1 == look);
            let shared = matches!(kind, Kind::Tap | Kind::Relay) && look == pl.faction;
            if !own && !copy && !shared {
                return Err(No::Unknown);
            }
            let (age, cost) = build_cost(w, p, kind, look, x, y);
            let s = stats(kind, age);
            if pl.light < cost {
                return Err(No::Light);
            }
            // The Chronicle's Ages.
            if look == Faction::Chron && own {
                if kind == Kind::Standard && age < 1 {
                    return Err(No::Age);
                }
                if kind == Kind::GreatWork && age < 2 {
                    return Err(No::Age);
                }
            }
            if kind == Kind::Moonlet {
                let a = anchor.and_then(|a| w.piece(a)).ok_or(No::NeedTall)?;
                if a.owner != p || !a.built || !a.tall() || w.pieces.iter().any(|m| m.kind == Kind::Moonlet && m.link == Some(a.id)) {
                    return Err(No::NeedTall);
                }
                let (cx, cy) = a.centre_tile();
                if w.span.fields[p as usize][idx(cx, cy)] == 0 {
                    return Err(No::Field);
                }
                return Ok(());
            }
            let sz = s.size;
            let mut on_land = 0;
            let mut islet = None;
            for ty in y..y + sz {
                for tx in x..x + sz {
                    if !inb(tx, ty) {
                        return Err(No::Blocked);
                    }
                    if let Some(q) = w.at(tx, ty) {
                        return Err(if q.owner != p { No::Taken } else { No::Blocked });
                    }
                    if w.bridges[idx(tx, ty)].is_some() {
                        return Err(No::Blocked);
                    }
                    if let Some(k) = w.map.islet_at(tx, ty) {
                        let i = &w.map.islets[k];
                        if i.home.is_some_and(|h| h != p) {
                            return Err(No::Blocked);
                        }
                        if relay_owner(w, k).is_some_and(|o| o != p) {
                            return Err(No::Claimed);
                        }
                        on_land += 1;
                        islet = Some(k);
                    }
                }
            }
            let well_here = islet.and_then(|k| w.map.islets[k].well).is_some_and(|wt| wt.0 >= x && wt.0 < x + sz && wt.1 >= y && wt.1 < y + sz);
            match kind {
                Kind::Tap => {
                    let k = islet.ok_or(No::NeedWell)?;
                    if !well_here || w.map.islets[k].well_light <= 0 {
                        return Err(No::NeedWell);
                    }
                }
                Kind::Relay => {
                    let k = islet.ok_or(No::NeedIslet)?;
                    if on_land != sz * sz || w.map.islets[k].home.is_some() || relay_owner(w, k).is_some() {
                        return Err(if relay_owner(w, k).is_some() { No::Claimed } else { No::NeedIslet });
                    }
                }
                _ if well_here => return Err(No::Blocked),
                Kind::DewCup => {
                    if on_land > 0 {
                        return Err(No::Blocked);
                    }
                    let near_bridge = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
                        .iter()
                        .any(|&(ax, ay)| inb(ax, ay) && w.bridges[idx(ax, ay)].is_some_and(|b| b.owner == p));
                    if !near_bridge {
                        return Err(No::NotTouching);
                    }
                    let c = w.core(p).map(|c| c.centre_tile()).unwrap_or((0, 0));
                    if (c.0 - x).pow(2) + (c.1 - y).pow(2) < R::DEW_MIN_DIST * R::DEW_MIN_DIST {
                        return Err(No::TooClose);
                    }
                }
                _ => {}
            }
            // Touching the span (a far Pylon may stand on an islet across the void instead).
            let far_pylon = kind == Kind::Pylon
                && on_land > 0
                && w.pieces.iter().any(|q| q.kind == Kind::Pylon && q.owner == p && q.link.is_none() && (q.x - x).pow(2) + (q.y - y).pow(2) <= R::PYLON_SPAN * R::PYLON_SPAN);
            if !span::touches_span(w, p, x, y, sz) && !far_pylon {
                return Err(No::NotTouching);
            }
            // Fields and tiers. Sources, Taps and Relays only need the span.
            if !matches!(kind, Kind::Tap | Kind::Relay) && !s.is_source() {
                let (cx, cy) = (x + sz / 2, y + sz / 2);
                let have = w.span.fields[p as usize][idx(cx, cy)] as i32;
                let need = if look == Faction::Chron {
                    if kind == Kind::GreatWork {
                        2
                    } else {
                        1
                    }
                } else {
                    (s.tier as i32).max(1)
                };
                if have == 0 && !far_pylon {
                    return Err(No::Field);
                }
                if have < need {
                    return Err(No::Tier);
                }
            }
            Ok(())
        }
        Order::Salvage { id } => {
            let q = w.piece(id).ok_or(No::Unknown)?;
            if q.owner != p || q.kind == Kind::Core || q.is_rogue() {
                return Err(No::Unknown);
            }
            Ok(())
        }
        Order::Advance => {
            if pl.faction != Faction::Chron || pl.age >= 4 {
                return Err(No::Unknown);
            }
            if pl.advancing > 0 {
                return Err(No::Busy);
            }
            if pl.light < AGE_COST[pl.age as usize] {
                return Err(No::Light);
            }
            Ok(())
        }
        Order::Turn { x, y } => {
            if pl.faction != Faction::Lost {
                return Err(No::Unknown);
            }
            if pl.turn_ready > w.tick {
                return Err(No::Busy);
            }
            turned(w, p, x, y).map(|_| ()).ok_or(No::Blocked)
        }
        Order::Credit { id } => {
            let q = w.piece(id).ok_or(No::Unknown)?;
            if q.owner != p || q.kind != Kind::NextGame || q.credits >= R::CREDITS {
                return Err(No::Unknown);
            }
            if pl.light < R::CREDIT_COST {
                return Err(No::Light);
            }
            Ok(())
        }
    }
}

pub fn relay_owner(w: &World, islet: usize) -> Option<u8> {
    w.pieces.iter().find(|q| q.kind == Kind::Relay && w.map.islet_at(q.x, q.y) == Some(islet)).map(|q| q.owner)
}

/// The Lost Wing turns a laid corridor piece a quarter turn about its middle tile: its old and
/// new tiles, if the new ones are free.
pub fn turned(w: &World, p: u8, x: i32, y: i32) -> Option<(Vec<(i32, i32)>, Vec<(i32, i32)>)> {
    let b = w.bridge(x, y)?;
    if b.owner != p {
        return None;
    }
    let g = b.group;
    let old: Vec<(i32, i32)> = (0..MAP_W * MAP_H)
        .filter(|&i| w.bridges[i as usize].is_some_and(|o| o.group == g && o.owner == p))
        .map(|i| (i % MAP_W, i / MAP_W))
        .collect();
    let (sx, sy) = old.iter().fold((0, 0), |a, t| (a.0 + t.0, a.1 + t.1));
    let n = old.len() as i32;
    let c = (sx / n, sy / n);
    let pivot = *old.iter().min_by_key(|t| (t.0 - c.0).pow(2) + (t.1 - c.1).pow(2))?;
    let new: Vec<(i32, i32)> = old.iter().map(|&(tx, ty)| (pivot.0 - (ty - pivot.1), pivot.1 + (tx - pivot.0))).collect();
    for &(tx, ty) in &new {
        if !inb(tx, ty) || w.map.is_land(tx, ty) || w.occ[idx(tx, ty)] != 0 {
            return None;
        }
        if let Some(o) = w.bridges[idx(tx, ty)] {
            if o.group != g || o.owner != p {
                return None;
            }
        }
    }
    let touches = new.iter().any(|&(tx, ty)| {
        [(tx + 1, ty), (tx - 1, ty), (tx, ty + 1), (tx, ty - 1)]
            .iter()
            .any(|&(ax, ay)| inb(ax, ay) && !new.contains(&(ax, ay)) && w.span.on[p as usize][idx(ax, ay)] && !old.contains(&(ax, ay)))
    });
    if !touches {
        return None;
    }
    Some((old, new))
}
