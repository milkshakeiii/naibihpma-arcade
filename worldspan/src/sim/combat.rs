//! Sight, targeting, the seven attack shapes, auras, damage, and what happens when pieces die.
//!
//! A tower shoots the nearest enemy piece it can see and reach, and stays locked on it while it
//! still can. Bridges are never targets. Shots hurt only enemies.

use super::span::{line_tiles, FAR};
use super::*;
use crate::data::rules as R;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    Killed(Option<Kind>),
    Fell,
    Salvaged,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sight {
    /// The player sees this tile.
    pub seen: [Vec<bool>; 2],
    /// The player sees hidden pieces on this tile (within 6 tiles, or lit by Ultraviolet or a
    /// Streetlamp).
    pub deep: [Vec<bool>; 2],
    /// Covered by the player's own Nebular clouds.
    pub nebula: [Vec<bool>; 2],
    /// Covered by the player's own Becoming Lost fog.
    pub fog: [Vec<bool>; 2],
}

fn n() -> usize {
    (MAP_W * MAP_H) as usize
}

fn d2(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}

/// Within `r` tiles, centre to centre (half-tile coordinates).
pub fn within(a: &Piece, b: &Piece, r: i32) -> bool {
    d2(a.c2(), b.c2()) <= 4 * r * r
}

fn within_tile(a: &Piece, t: (i32, i32), r: i32) -> bool {
    d2(a.c2(), (2 * t.0 + 1, 2 * t.1 + 1)) <= 4 * r * r
}

fn paint(grid: &mut [bool], c2: (i32, i32), r: i32) {
    let (cx, cy) = (c2.0 / 2, c2.1 / 2);
    for y in (cy - r - 1).max(0)..(cy + r + 2).min(MAP_H) {
        for x in (cx - r - 1).max(0)..(cx + r + 2).min(MAP_W) {
            if d2(c2, (2 * x + 1, 2 * y + 1)) <= 4 * r * r {
                grid[idx(x, y)] = true;
            }
        }
    }
}

pub fn compute_sight(w: &mut World) {
    let mut s = Sight {
        seen: [vec![false; n()], vec![false; n()]],
        deep: [vec![false; n()], vec![false; n()]],
        nebula: [vec![false; n()], vec![false; n()]],
        fog: [vec![false; n()], vec![false; n()]],
    };
    for q in w.pieces.iter().filter(|q| q.built) {
        let o = q.owner as usize;
        match q.kind {
            Kind::Nebular => paint(&mut s.nebula[o], q.c2(), q.stats().range),
            Kind::Fog => paint(&mut s.fog[o], q.c2(), q.stats().range),
            _ => {}
        }
    }
    // Your own span lets you see a little way around it, so a joined islet is seen.
    for o in 0..2 {
        if w.span.on[o].is_empty() {
            continue;
        }
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                if w.span.on[o][idx(x, y)] {
                    for yy in (y - 2).max(0)..(y + 3).min(MAP_H) {
                        for xx in (x - 2).max(0)..(x + 3).min(MAP_W) {
                            s.seen[o][idx(xx, yy)] = true;
                        }
                    }
                }
            }
        }
    }
    for q in w.pieces.iter().filter(|q| !q.is_rogue()) {
        let o = q.owner as usize;
        let ct = q.centre_tile();
        let fogged = inb(ct.0, ct.1) && s.fog[1 - o][idx(ct.0, ct.1)];
        let r = if fogged { R::FOG_SIGHT } else { q.stats().sight };
        paint(&mut s.seen[o], q.c2(), r);
        paint(&mut s.deep[o], q.c2(), HIDE_R.min(r));
        if q.built && q.kind == Kind::Ultraviolet {
            paint(&mut s.deep[o], q.c2(), R::UV_SEE);
            paint(&mut s.seen[o], q.c2(), R::UV_SEE);
        }
        if q.built && q.kind == Kind::Streetlamp {
            paint(&mut s.deep[o], q.c2(), q.stats().sight);
        }
    }
    w.sight = s;
}

fn hidden(w: &World, q: &Piece) -> bool {
    let ct = q.centre_tile();
    if !inb(ct.0, ct.1) {
        return false;
    }
    let lost = w.faction(q.owner) == Faction::Lost && q.kind != Kind::WrongTurn && q.kind != Kind::Core && w.tick - q.fired_at > R::FIRED_SEEN;
    lost || w.sight.nebula[q.owner as usize][idx(ct.0, ct.1)]
}

/// Player `p` can see piece `q`.
pub fn seen_by(w: &World, p: u8, q: &Piece) -> bool {
    // Your own pieces, and both Cores, are always known.
    if q.owner == p || q.kind == Kind::Core {
        return true;
    }
    let ct = q.centre_tile();
    if !inb(ct.0, ct.1) {
        return false;
    }
    let i = idx(ct.0, ct.1);
    w.sight.seen[p as usize][i] && (!hidden(w, q) || w.sight.deep[p as usize][i])
}

/// A built piece of `kind` belonging to the other player covers tile (x, y).
pub fn in_enemy_aura(w: &World, owner: u8, kind: Kind, x: i32, y: i32) -> bool {
    w.pieces
        .iter()
        .any(|q| q.kind == kind && q.owner != owner && q.built && within_tile(q, (x, y), q.stats().range))
}

pub fn is_dark(w: &World, p: &Piece) -> bool {
    if w.faction(p.owner) != Faction::Electric || p.stats().is_source() || p.mobile || matches!(p.kind, Kind::Tap | Kind::Relay) {
        return false;
    }
    let (x, y) = p.centre_tile();
    !inb(x, y) || w.span.fields[p.owner as usize][idx(x, y)] == 0
}

fn connected(w: &World, p: &Piece) -> bool {
    super::span::touches_span(w, p.owner, p.x, p.y, p.size()) || p.tiles().iter().any(|&(x, y)| inb(x, y) && w.span.on[p.owner as usize][idx(x, y)])
}

// ---- damage -------------------------------------------------------------------------------

pub fn hurt(w: &mut World, id: u32, dmg: i32, by: Option<Kind>) {
    if dmg <= 0 {
        return;
    }
    let tick = w.tick;
    let Some(p) = w.piece_mut(id) else { return };
    p.hp -= dmg;
    p.last_hit = tick;
    let at = (p.x, p.y);
    let dead = p.hp <= 0;
    w.events.push(Ev::Hit { at, dmg });
    if dead {
        destroy(w, id, Cause::Killed(by));
    }
}

pub fn damage_bridge(w: &mut World, x: i32, y: i32, dmg: i32) {
    if !inb(x, y) {
        return;
    }
    let i = idx(x, y);
    let Some(b) = &mut w.bridges[i] else { return };
    b.hp -= dmg;
    if b.hp <= 0 {
        let owner = b.owner;
        w.bridges[i] = None;
        w.events.push(Ev::BridgeBroken { at: (x, y), owner });
        w.span.dirty = true;
    } else if b.hp <= CRACKED_HP {
        b.hard = false;
    }
}

/// Crack a hardened tile; break a cracked one.
pub fn crack(w: &mut World, x: i32, y: i32) {
    if !inb(x, y) {
        return;
    }
    let i = idx(x, y);
    let Some(b) = &mut w.bridges[i] else { return };
    if b.hard {
        b.hard = false;
        b.hp = b.hp.min(CRACKED_HP);
    } else {
        let owner = b.owner;
        w.bridges[i] = None;
        w.events.push(Ev::BridgeBroken { at: (x, y), owner });
        w.span.dirty = true;
    }
}

pub fn destroy(w: &mut World, id: u32, cause: Cause) {
    let Some(pos) = w.pieces.iter().position(|p| p.id == id) else { return };
    let p = w.pieces.remove(pos);
    if !p.mobile {
        for (x, y) in p.tiles() {
            if inb(x, y) && w.occ[idx(x, y)] == id + 1 {
                w.occ[idx(x, y)] = 0;
            }
        }
    }
    w.span.dirty = true;
    if p.is_rogue() {
        return;
    }
    let st = p.stats();
    let at = (p.x, p.y);
    match cause {
        Cause::Fell => w.events.push(Ev::Fell { at, kind: p.kind, owner: p.owner }),
        _ => w.events.push(Ev::Destroyed { at, kind: p.kind, owner: p.owner }),
    }
    if p.built {
        w.players[p.owner as usize].lost_pieces += 1;
        if matches!(cause, Cause::Killed(_)) {
            w.players[1 - p.owner as usize].killed += 1;
        }
    }
    let s = p.size();
    match cause {
        Cause::Fell => {}
        Cause::Salvaged => {
            w.players[p.owner as usize].light += st.cost * 25 / 100;
            for y in p.y - 1..=p.y + s {
                for x in p.x - 1..=p.x + s {
                    crack(w, x, y);
                }
            }
        }
        Cause::Killed(_) => {
            w.events.push(Ev::Blast { at, size: s });
            let blast = p.max_hp * R::EXPLODE_PCT / 100;
            let near: Vec<u32> = w
                .pieces
                .iter()
                .filter(|q| !q.mobile && q.x <= p.x + s && q.x + q.size() >= p.x && q.y <= p.y + s && q.y + q.size() >= p.y)
                .map(|q| q.id)
                .collect();
            for y in p.y - 1..=p.y + s {
                for x in p.x - 1..=p.x + s {
                    crack(w, x, y);
                }
            }
            for q in near {
                hurt(w, q, blast, None);
            }
        }
    }
    // What the piece leaves behind.
    let killed = matches!(cause, Cause::Killed(_));
    let killer = if let Cause::Killed(k) = cause { k } else { None };
    match p.kind {
        Kind::Pylon => {
            if let Some(o) = p.link.and_then(|o| w.piece_mut(o)) {
                o.link = None;
                o.prog = 0;
            }
        }
        Kind::Depot => w.express.retain(|e| e.depot != id),
        Kind::Bastion if killed && killer != Some(Kind::Maser) => w.pending.push(Pending {
            at: w.tick + R::REGROW_TICKS,
            owner: p.owner,
            kind: p.kind,
            look: p.look,
            age: p.age,
            x: p.x,
            y: p.y,
            facing: p.facing,
            level: 1,
        }),
        _ => {}
    }
    for q in w.pieces.iter().filter(|q| q.kind == Kind::Moonlet && q.link == Some(id)).map(|q| q.id).collect::<Vec<_>>() {
        destroy(w, q, Cause::Fell);
    }
    if p.look == Faction::Chron && p.kind != Kind::Core && cause != Cause::Fell {
        for t in p.tiles() {
            w.myths.push((t.0, t.1, p.owner));
        }
    }
    if killed && p.built && p.kind != Kind::Core {
        // Next Game brings it back.
        let ng = w
            .pieces
            .iter()
            .filter(|q| q.kind == Kind::NextGame && q.owner == p.owner && q.built && q.credits > 0 && within(q, &p, q.stats().range))
            .map(|q| q.id)
            .next();
        if let Some(ng) = ng {
            w.piece_mut(ng).unwrap().credits -= 1;
            w.pending.push(Pending {
                at: w.tick + R::RESPAWN_TICKS,
                owner: p.owner,
                kind: p.kind,
                look: p.look,
                age: p.age,
                x: p.x,
                y: p.y,
                facing: p.facing,
                level: p.level,
            });
        }
        // An enemy Museum puts the design on display.
        if !st.is_source() && (1..=2).contains(&stats(p.kind, p.age).tier.max(if p.look == Faction::Chron { 1 } else { 0 })) && p.kind != Kind::Tap && p.kind != Kind::Relay {
            let m = w
                .pieces
                .iter()
                .find(|q| q.kind == Kind::Museum && q.owner != p.owner && q.built && within(q, &p, q.stats().range))
                .map(|q| q.owner);
            if let Some(mo) = m {
                let d = (p.kind, p.look, p.age);
                let pl = &mut w.players[mo as usize];
                if p.look != pl.faction && !pl.designs.iter().any(|e| e.0 == d.0 && e.1 == d.1) {
                    pl.designs.push(d);
                    w.events.push(Ev::Unlocked { owner: mo, kind: p.kind });
                }
            }
        }
    }
}

// ---- the tick -----------------------------------------------------------------------------

pub fn tick(w: &mut World) {
    if w.tick % 5 == 1 || w.sight.seen[0].is_empty() {
        compute_sight(w);
    }
    super::span::prepare_streams(w);
    moons(w);
    if w.tick % TPS == 0 {
        seconds(w);
    }
    let ids: Vec<u32> = w.pieces.iter().filter(|p| p.built && !p.mobile).map(|p| p.id).collect();
    for id in ids {
        fire(w, id);
    }
    lobs(w);
    rogues(w);
    express(w);
    w.refresh();
}

/// Once a game second: venom, auras, growth, repair, charting, alignment, cables.
fn seconds(w: &mut World) {
    let tick = w.tick;
    // Venom.
    let venomed: Vec<u32> = w.pieces.iter().filter(|p| p.venom > 0).map(|p| p.id).collect();
    for id in venomed {
        if let Some(p) = w.piece_mut(id) {
            p.venom = (p.venom - TPS).max(0);
        }
        hurt(w, id, R::VENOM_DPS, Some(Kind::Spitter));
    }
    for p in w.pieces.iter_mut() {
        p.bewitched = (p.bewitched - TPS).max(0);
    }
    // Auras that hurt, once per kind per target.
    for side in 0..2u8 {
        let mine: Vec<Piece> = w.pieces.iter().filter(|p| p.owner == side && p.built && !is_dark(w, p)).cloned().collect();
        let foes: Vec<Piece> = w.pieces.iter().filter(|p| p.owner != side && !p.is_rogue()).cloned().collect();
        let uv: Vec<&Piece> = mine.iter().filter(|p| p.kind == Kind::Ultraviolet).collect();
        if !uv.is_empty() {
            let pct = uv.iter().map(|u| w.grown_pct(u)).max().unwrap_or(100);
            for f in &foes {
                if uv.iter().any(|u| within(u, f, u.stats().range)) {
                    hurt(w, f.id, stats(Kind::Ultraviolet, 0).dmg * pct / 100, Some(Kind::Ultraviolet));
                }
            }
        }
        // Star Ponds heal.
        let ponds: Vec<&Piece> = mine.iter().filter(|p| p.kind == Kind::StarPond).collect();
        if !ponds.is_empty() {
            for q in &mine {
                if q.venom == 0 && ponds.iter().any(|pd| within(pd, q, pd.stats().range)) {
                    if let Some(qq) = w.piece_mut(q.id) {
                        qq.hp = (qq.hp + (qq.max_hp * R::POND_HEAL_PCT / 100).max(1)).min(qq.max_hp);
                    }
                }
            }
        }
        // Gravitational tides on enemy bridges.
        for g in mine.iter().filter(|p| p.kind == Kind::Gravitational) {
            let r = g.stats().range;
            let (cx, cy) = g.centre_tile();
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if inb(x, y) && within_tile(g, (x, y), r) && w.bridges[idx(x, y)].is_some_and(|b| b.owner != side) {
                        damage_bridge(w, x, y, R::TIDE_DPS);
                    }
                }
            }
        }
    }
    // Growth (stopped by enemy Ultraviolet), and max HP following it.
    let growers: Vec<u32> = w.pieces.iter().filter(|p| p.built && p.look == Faction::Marsh && p.kind != Kind::Core && p.grow < R::GROW_TICKS).map(|p| p.id).collect();
    for id in growers {
        let p = w.piece(id).unwrap().clone();
        let (cx, cy) = p.centre_tile();
        if in_enemy_aura(w, p.owner, Kind::Ultraviolet, cx, cy) {
            continue;
        }
        let ley = inb(cx, cy) && w.span.ley[p.owner as usize][idx(cx, cy)];
        let before = w.grown_pct(&p);
        let q = w.piece_mut(id).unwrap();
        q.grow = (q.grow + TPS * if ley { 2 } else { 1 }).min(R::GROW_TICKS);
        let after = R::GROW_START + (100 - R::GROW_START) * q.grow / R::GROW_TICKS;
        if after != before {
            let base = stats(q.kind, q.age).hp;
            let new_max = base * after / 100;
            q.hp += new_max - q.max_hp;
            q.max_hp = new_max;
        }
    }
    // Repair.
    let fixers: Vec<u32> = w
        .pieces
        .iter()
        .filter(|p| p.built && !p.mobile && p.hp < p.max_hp && p.venom == 0 && tick - p.last_hit >= REPAIR_WAIT && connected(w, p))
        .map(|p| p.id)
        .collect();
    for id in fixers {
        let q = w.piece_mut(id).unwrap();
        q.hp = (q.hp + (q.max_hp / 50).max(1)).min(q.max_hp);
    }
    // Charting.
    for side in 0..2u8 {
        if w.faction(side) != Faction::Carto {
            continue;
        }
        // Survey Dishes chart far; Beacons and the Core chart what they see.
        let dishes: Vec<Piece> = w.pieces.iter().filter(|p| p.owner == side && matches!(p.kind, Kind::Dish | Kind::Beacon | Kind::Core) && p.built).cloned().collect();
        if dishes.is_empty() {
            continue;
        }
        let marks: Vec<u32> = w
            .pieces
            .iter()
            .filter(|q| q.owner != side && seen_by(w, side, q))
            .filter(|q| {
                let ct = q.centre_tile();
                !(inb(ct.0, ct.1) && w.sight.fog[q.owner as usize][idx(ct.0, ct.1)])
            })
            .filter(|q| dishes.iter().any(|d| within(d, q, d.stats().sight)))
            .map(|q| q.id)
            .collect();
        for id in marks {
            w.piece_mut(id).unwrap().charted = tick + R::CHART_TICKS;
        }
    }
    // Alignment (the Forms): how many Forms are in line with each, with nothing tall between.
    let forms: Vec<Piece> = w.pieces.iter().filter(|p| p.look == Faction::Forms && p.built && !p.mobile && p.kind != Kind::Core).cloned().collect();
    for a in &forms {
        let mut count = 0;
        for b in &forms {
            if a.id == b.id || a.owner != b.owner {
                continue;
            }
            let (ac, bc) = (a.centre_tile(), b.centre_tile());
            let (dx, dy) = (bc.0 - ac.0, bc.1 - ac.1);
            let lined = dx == 0 || dy == 0 || dx.abs() == dy.abs();
            if !lined || dx.abs().max(dy.abs()) > R::ALIGN_R {
                continue;
            }
            let clear = line_tiles(ac, bc).iter().all(|&(x, y)| match w.at(x, y) {
                Some(q) => q.id == a.id || q.id == b.id || !q.tall(),
                None => true,
            });
            if clear {
                count += 1;
            }
        }
        if let Some(q) = w.piece_mut(a.id) {
            q.hold = (q.hold & 1) | (count.min(R::ALIGN_MAX) << 1);
        }
    }
    // Pylon cables string themselves.
    for p in w.pieces.iter_mut() {
        if p.kind == Kind::Pylon && p.built && p.link.is_some() && p.prog < R::CABLE_TICKS {
            p.prog += TPS;
            if p.prog >= R::CABLE_TICKS {
                w.span.dirty = true;
            }
        }
    }
}

pub fn aligned(p: &Piece) -> i32 {
    if p.look == Faction::Forms {
        p.hold >> 1
    } else {
        0
    }
}

fn moons(w: &mut World) {
    const ORBIT: [(i32, i32); 12] = [(2, 0), (2, 1), (1, 2), (0, 2), (-1, 2), (-2, 1), (-2, 0), (-2, -1), (-1, -2), (0, -2), (1, -2), (2, -1)];
    let step = R::MOON_PERIOD / 12;
    let tick = w.tick;
    let anchors: Vec<(u32, Option<(i32, i32)>)> = w
        .pieces
        .iter()
        .filter(|p| p.kind == Kind::Moonlet)
        .map(|p| (p.id, p.link.and_then(|a| w.piece(a)).map(|a| a.centre_tile())))
        .collect();
    for (id, c) in anchors {
        let Some(c) = c else { continue };
        let m = w.piece_mut(id).unwrap();
        let k = ((tick + m.id as i32 * 7) / step) as usize % 12;
        let k = if m.facing == 0 { k } else { (12 - k) % 12 };
        m.x = c.0 + ORBIT[k].0;
        m.y = c.1 + ORBIT[k].1;
    }
}

// ---- shooting -----------------------------------------------------------------------------

fn eff_range(p: &Piece) -> i32 {
    let s = p.stats();
    match p.kind {
        Kind::Cabinet => [7, 9, 11][(p.level.clamp(1, 3) - 1) as usize],
        Kind::LongHall => [24, 27, 30][(p.level.clamp(1, 3) - 1) as usize],
        _ => s.range,
    }
}

fn eff_dmg(w: &World, p: &Piece, target: Option<&Piece>) -> i32 {
    let s = p.stats();
    let mut d = match p.kind {
        Kind::Cabinet => [8, 14, 22][(p.level.clamp(1, 3) - 1) as usize],
        Kind::LongHall => [45, 58, 72][(p.level.clamp(1, 3) - 1) as usize],
        Kind::Zeta => s.dmg * (aligned(p) + 1),
        _ => s.dmg,
    };
    if p.look == Faction::Forms && p.kind != Kind::Zeta {
        d = d * (100 + R::ALIGN_PCT * aligned(p)) / 100;
    }
    d = d * w.grown_pct(p) / 100;
    if let Some(t) = target {
        if w.faction(p.owner) == Faction::Carto && t.charted >= w.tick {
            d = d * (100 + R::CHART_PCT) / 100;
        }
    }
    d.max(1)
}

/// The side a tower shoots at: the other player, or its own while bewitched.
fn foe_side(p: &Piece) -> u8 {
    if p.bewitched > 0 {
        p.owner
    } else {
        1 - p.owner
    }
}

#[derive(PartialEq)]
enum Los {
    Clear,
    Blocked,
    Intercept(u32),
}

/// Line of fire for Ring and Cone shots: blocked by tall pieces between, and by the target
/// side's panes; a Cone shot is intercepted by an enemy Moonlet in the way.
fn los(w: &World, a: &Piece, b: &Piece, moons_block: bool) -> Los {
    let (from, to) = (a.centre_tile(), b.centre_tile());
    let foe = foe_side(a) as usize;
    for (x, y) in line_tiles(from, to) {
        let inside = |p: &Piece| x >= p.x && x < p.x + p.size() && y >= p.y && y < p.y + p.size();
        if inside(a) || inside(b) {
            continue;
        }
        if w.span.panes[foe][idx(x, y)] && foe as u8 != a.owner {
            return Los::Blocked;
        }
        if let Some(q) = w.at(x, y) {
            if q.tall() {
                return if q.owner as usize == foe && seen_by(w, a.owner, q) { Los::Intercept(q.id) } else { Los::Blocked };
            }
        }
        if moons_block {
            if let Some(m) = w.pieces.iter().find(|m| m.kind == Kind::Moonlet && m.x == x && m.y == y) {
                return if m.owner as usize == foe { Los::Intercept(m.id) } else { Los::Blocked };
            }
        }
    }
    Los::Clear
}

fn in_cone(a: &Piece, b: &Piece) -> bool {
    let (ac, bc) = (a.c2(), b.c2());
    let (dx, dy) = (bc.0 - ac.0, bc.1 - ac.1);
    let (along, across) = match a.facing {
        0 => (-dy, dx),
        1 => (dx, dy),
        2 => (dy, dx),
        _ => (-dx, dy),
    };
    along > 0 && across.abs() * 1000 <= along * 577
}

/// Candidate targets for a free-aiming tower, nearest first.
fn candidates(w: &World, a: &Piece, min: i32, max: i32) -> Vec<u32> {
    let foe = foe_side(a);
    let mut v: Vec<(i32, u32)> = w
        .pieces
        .iter()
        .filter(|q| q.owner == foe && q.id != a.id && seen_by(w, a.owner, q))
        .filter(|q| {
            let d = d2(a.c2(), q.c2());
            d <= 4 * max * max && d >= 4 * min * min
        })
        .map(|q| (d2(a.c2(), q.c2()), q.id))
        .collect();
    v.sort();
    v.into_iter().map(|(_, id)| id).collect()
}

fn pick(w: &World, a: &Piece, cone: bool) -> Option<u32> {
    let r = eff_range(a);
    let st = a.stats();
    let ok = |id: u32| -> Option<u32> {
        let q = w.piece(id)?;
        if cone && !in_cone(a, q) {
            return None;
        }
        if st.shape == Shape::Lob {
            return Some(id);
        }
        match los(w, a, q, cone) {
            Los::Clear => Some(id),
            Los::Intercept(o) => Some(o),
            Los::Blocked => None,
        }
    };
    if let Some(t) = a.target {
        if let Some(q) = w.piece(t) {
            let dd = d2(a.c2(), q.c2());
            if q.owner == foe_side(a) && seen_by(w, a.owner, q) && dd <= 4 * r * r && dd >= 4 * st.min_range * st.min_range {
                if let Some(x) = ok(t) {
                    return Some(x);
                }
            }
        }
    }
    candidates(w, a, st.min_range, r).into_iter().find_map(ok)
}

/// Walk a Line shot from the tower's front, turning at mirrors. Returns the pieces hit (up to
/// `pierce`) and the last tile reached.
pub fn ray(w: &World, a: &Piece, pierce: usize, wave: bool, charted_only: bool) -> (Vec<u32>, Vec<(i32, i32)>) {
    let s = a.size();
    let mut dir = a.facing % 4;
    let (mut x, mut y) = match dir {
        0 => (a.x + s / 2, a.y - 1),
        1 => (a.x + s, a.y + s / 2),
        2 => (a.x + s / 2, a.y + s),
        _ => (a.x - 1, a.y + s / 2),
    };
    let foe = foe_side(a);
    let mut hits = vec![];
    let mut path = vec![];
    let mut skipped: Option<u32> = None;
    let range = eff_range(a);
    let mut steps = 0;
    while steps < range && inb(x, y) {
        steps += 1;
        path.push((x, y));
        if w.span.panes[foe as usize][idx(x, y)] && foe != a.owner {
            break;
        }
        if let Some(m) = w.pieces.iter().find(|m| m.mobile && m.x == x && m.y == y && m.id != a.id) {
            if m.owner == foe && seen_by(w, a.owner, m) {
                if !hits.contains(&m.id) {
                    hits.push(m.id);
                }
                if hits.len() >= pierce {
                    break;
                }
            } else if m.kind == Kind::Moonlet {
                break;
            }
        }
        let mut turned = false;
        if let Some(q) = w.at(x, y) {
            if q.id != a.id {
                if q.kind == Kind::Beta && q.built {
                    // '/' turns N<->E and S<->W; '\' turns N<->W and S<->E.
                    dir = if q.facing == 0 { [1, 0, 3, 2][dir as usize] } else { [3, 2, 1, 0][dir as usize] };
                    turned = true;
                } else if q.owner == foe && seen_by(w, a.owner, q) {
                    if charted_only && q.charted < w.tick {
                        if q.tall() {
                            break;
                        }
                    } else if wave && q.tall() && skipped.is_none() {
                        skipped = Some(q.id);
                    } else if !hits.contains(&q.id) {
                        hits.push(q.id);
                        if hits.len() >= pierce {
                            break;
                        }
                    }
                } else if q.tall() && q.owner != foe {
                    break;
                }
            }
        }
        let _ = turned;
        let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][dir as usize];
        x += dx;
        y += dy;
    }
    if hits.is_empty() {
        if let Some(s) = skipped {
            hits.push(s);
        }
    }
    (hits, path)
}

fn fire(w: &mut World, id: u32) {
    let Some(a) = w.piece(id).cloned() else { return };
    let st = a.stats();
    if st.reload == 0 || is_dark(w, &a) {
        return;
    }
    // Reload, at half speed under an enemy clock.
    let (cx, cy) = a.centre_tile();
    let slowed = in_enemy_aura(w, a.owner, Kind::Hours, cx, cy);
    if a.cooldown > 0 {
        if !slowed || w.tick % 2 == 0 {
            w.piece_mut(id).unwrap().cooldown -= 1;
        }
        return;
    }
    let tick = w.tick;
    let fired = match (a.kind, st.shape) {
        (Kind::Solar, _) => {
            let foes: Vec<u32> = w.pieces.iter().filter(|q| q.owner != a.owner && !q.is_rogue() && within(&a, q, st.range)).map(|q| q.id).collect();
            w.events.push(Ev::Flare { at: a.centre_tile(), r: st.range });
            for f in foes {
                hurt(w, f, st.dmg, Some(Kind::Solar));
            }
            true
        }
        (Kind::Croak, _) => {
            let r = st.range;
            let (cx, cy) = a.centre_tile();
            let mut tiles = vec![];
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if inb(x, y) && within_tile(&a, (x, y), r) && w.bridges[idx(x, y)].is_some_and(|b| b.owner != a.owner) {
                        tiles.push((x, y));
                    }
                }
            }
            w.events.push(Ev::Croak { at: a.centre_tile(), r });
            let grown = w.grown_pct(&a) >= 70;
            for (x, y) in tiles {
                if grown {
                    crack(w, x, y);
                } else if w.bridges[idx(x, y)].is_some_and(|b| b.hard) {
                    crack(w, x, y);
                }
            }
            true
        }
        (Kind::Loom, _) => {
            let t = w
                .pieces
                .iter()
                .filter(|q| q.owner != a.owner && q.built && q.stats().role == Role::Gun && q.kind != Kind::Core && seen_by(w, a.owner, q) && within(&a, q, st.range))
                .min_by_key(|q| d2(a.c2(), q.c2()))
                .map(|q| q.id);
            match t {
                Some(t) => {
                    let q = w.piece_mut(t).unwrap();
                    q.bewitched = R::BEWITCH_TICKS;
                    q.target = None;
                    let at = q.centre_tile();
                    w.events.push(Ev::Bewitch { at });
                    true
                }
                None => false,
            }
        }
        (Kind::Antimatter, _) => {
            let t = w
                .pieces
                .iter()
                .filter(|q| q.owner != a.owner && !q.mobile && seen_by(w, a.owner, q) && within(&a, q, st.range))
                .min_by_key(|q| d2(a.c2(), q.c2()))
                .map(|q| (q.id, q.kind, q.centre_tile()));
            match t {
                Some((t, k, at)) => {
                    w.events.push(Ev::Annihilate { from: a.centre_tile(), to: at });
                    if k == Kind::Core {
                        hurt(w, t, R::ANTI_CORE, Some(Kind::Antimatter));
                    } else {
                        destroy(w, t, Cause::Killed(Some(Kind::Antimatter)));
                    }
                    destroy(w, id, Cause::Killed(None));
                    return;
                }
                None => false,
            }
        }
        (Kind::Launcher, _) => {
            // Launch a rogue body down the facing.
            let s = a.size();
            let (x, y) = match a.facing {
                0 => (a.x, a.y - 1),
                1 => (a.x + s, a.y),
                2 => (a.x, a.y + s),
                _ => (a.x - 1, a.y),
            };
            if inb(x, y) {
                let rid = w.next_id;
                w.next_id += 1;
                let mut r = a.clone();
                r.id = rid;
                r.mobile = true;
                r.x = x;
                r.y = y;
                r.hp = R::ROGUE_HP;
                r.max_hp = R::ROGUE_HP;
                r.prog = 0;
                r.cooldown = R::ROGUE_STEP;
                r.target = None;
                w.pieces.push(r);
                w.events.push(Ev::Shot { owner: a.owner, shape: Shape::Drift, kind: a.kind, from: a.centre_tile(), to: (x, y) });
            }
            true
        }
        (_, Shape::Line) => {
            let pierce = match a.kind {
                Kind::Zeta => R::ZETA_PIERCE,
                Kind::GreatWork if a.age >= 4 => 2,
                _ => 1,
            };
            let wave = a.kind == Kind::Gamma && a.hold & 1 == 1;
            let charted_only = a.kind == Kind::Array;
            let (hits, path) = ray(w, &a, pierce, wave, charted_only);
            if hits.is_empty() {
                if a.kind == Kind::Maser {
                    w.piece_mut(id).unwrap().hold = 0;
                }
                false
            } else {
                let end = path.last().copied().unwrap_or(a.centre_tile());
                let end = w.piece(*hits.last().unwrap()).map(|q| q.centre_tile()).unwrap_or(end);
                w.events.push(Ev::Shot { owner: a.owner, shape: Shape::Line, kind: a.kind, from: a.centre_tile(), to: end });
                let mut dmg = eff_dmg(w, &a, w.piece(hits[0]));
                if a.kind == Kind::Gamma {
                    dmg = if wave { R::GAMMA_WAVE * (100 + R::ALIGN_PCT * aligned(&a)) / 100 } else { dmg };
                    let q = w.piece_mut(id).unwrap();
                    q.hold ^= 1;
                }
                if a.kind == Kind::Maser {
                    let same = a.target == Some(hits[0]);
                    let q = w.piece_mut(id).unwrap();
                    q.hold = if same { q.hold + TPS } else { 0 };
                    q.target = Some(hits[0]);
                    dmg = (2 + 2 * (q.hold / R::MASER_STEP)).min(R::MASER_MAX);
                }
                for h in &hits {
                    hurt(w, *h, dmg, Some(a.kind));
                }
                credit(w, id, dmg * hits.len() as i32);
                true
            }
        }
        (_, Shape::Ring) | (_, Shape::Cone) => match pick(w, &a, st.shape == Shape::Cone) {
            Some(t) => {
                let tq = w.piece(t).cloned().unwrap();
                let dmg = eff_dmg(w, &a, Some(&tq));
                w.events.push(Ev::Shot { owner: a.owner, shape: st.shape, kind: a.kind, from: a.centre_tile(), to: tq.centre_tile() });
                w.piece_mut(id).unwrap().target = Some(t);
                hurt(w, t, dmg, Some(a.kind));
                let mut total = dmg;
                if a.kind == Kind::Tesla {
                    let mut hit = vec![t];
                    let mut last = tq.clone();
                    for _ in 0..R::TESLA_JUMPS {
                        let next = w
                            .pieces
                            .iter()
                            .filter(|q| q.owner == foe_side(&a) && !hit.contains(&q.id) && !q.is_rogue())
                            .filter(|q| d2(q.c2(), last.c2()) <= 4 * (R::TESLA_HOP + 1) * (R::TESLA_HOP + 1))
                            .min_by_key(|q| d2(q.c2(), last.c2()))
                            .cloned();
                        let Some(nq) = next else { break };
                        w.events.push(Ev::Chain { from: last.centre_tile(), to: nq.centre_tile() });
                        hurt(w, nq.id, dmg, Some(a.kind));
                        total += dmg;
                        hit.push(nq.id);
                        last = nq;
                    }
                }
                credit(w, id, total);
                true
            }
            None => {
                if let Some(q) = w.piece_mut(id) {
                    q.target = None;
                }
                false
            }
        },
        (_, Shape::Lob) => match pick(w, &a, false) {
            Some(t) => {
                let tq = w.piece(t).cloned().unwrap();
                let mut to = tq.centre_tile();
                let foe = foe_side(&a);
                // Gravity bends lobs onto Vesta Blocks and Gravitational wells.
                let catcher = w
                    .pieces
                    .iter()
                    .filter(|q| q.owner == foe && q.built && ((q.kind == Kind::Vesta && within_tile(q, to, R::VESTA_PULL)) || (q.kind == Kind::Gravitational && within_tile(q, to, q.stats().range))))
                    .min_by_key(|q| d2(q.c2(), (2 * to.0 + 1, 2 * to.1 + 1)))
                    .map(|q| q.centre_tile());
                if let Some(c) = catcher {
                    to = c;
                }
                let from = a.centre_tile();
                let dist = ((from.0 - to.0).abs() + (from.1 - to.1).abs()).max(1);
                let total = if a.look == Faction::Chron && a.age >= 4 { 1 } else { (dist + 4).min(30) };
                let dmg = eff_dmg(w, &a, Some(&tq));
                w.lobs.push(Lob { owner: a.owner, from, to, t: 0, total, dmg, venom: a.kind == Kind::Spitter, kind: a.kind, shooter: id });
                w.events.push(Ev::Shot { owner: a.owner, shape: Shape::Lob, kind: a.kind, from, to });
                w.piece_mut(id).unwrap().target = Some(t);
                true
            }
            None => false,
        },
        _ => false,
    };
    if let Some(q) = w.piece_mut(id) {
        if fired {
            q.cooldown = st.reload;
            q.fired_at = tick;
        } else {
            q.cooldown = 1.min(st.reload);
        }
    }
}

/// Damage dealt, for the Lost Wing's levels.
fn credit(w: &mut World, id: u32, dmg: i32) {
    let Some(q) = w.piece_mut(id) else { return };
    if !matches!(q.kind, Kind::Cabinet | Kind::LongHall) {
        return;
    }
    q.dealt += dmg;
    let lv = (1 + q.dealt / R::LEVEL_DMG).min(3) as u8;
    if lv > q.level {
        q.level = lv;
        let at = q.centre_tile();
        w.events.push(Ev::LevelUp { at });
    }
}

fn lobs(w: &mut World) {
    let mut landed = vec![];
    for (i, l) in w.lobs.iter_mut().enumerate() {
        l.t += 1;
        if l.t >= l.total {
            landed.push(i);
        }
    }
    for &i in landed.iter().rev() {
        let l = w.lobs.remove(i);
        let foe = 1 - l.owner;
        // A Star Pond swallows lobs landing in it.
        let swallowed = w.pieces.iter().any(|q| q.kind == Kind::StarPond && q.owner == foe && q.built && within_tile(q, l.to, 1));
        if swallowed {
            w.events.push(Ev::Swallowed { at: l.to });
            continue;
        }
        w.events.push(Ev::Blast { at: l.to, size: 0 });
        let mut total = 0;
        let hit: Vec<(u32, bool)> = w
            .pieces
            .iter()
            .filter(|q| q.owner == foe && !q.is_rogue())
            .filter_map(|q| {
                let direct = q.tiles().contains(&l.to) || (q.mobile && (q.x, q.y) == l.to);
                let near = !direct && q.x - 1 <= l.to.0 && l.to.0 <= q.x + q.size() && q.y - 1 <= l.to.1 && l.to.1 <= q.y + q.size();
                (direct || near).then_some((q.id, direct))
            })
            .collect();
        for (id, direct) in hit {
            let d = if direct { l.dmg } else { l.dmg / 3 };
            if l.venom && direct {
                if let Some(q) = w.piece_mut(id) {
                    q.venom = R::VENOM_TICKS;
                }
            }
            hurt(w, id, d, Some(l.kind));
            total += d;
        }
        credit(w, l.shooter, total);
    }
}

fn rogues(w: &mut World) {
    let ids: Vec<u32> = w.pieces.iter().filter(|p| p.is_rogue()).map(|p| p.id).collect();
    for id in ids {
        let Some(r) = w.piece(id).cloned() else { continue };
        if r.cooldown > 1 {
            w.piece_mut(id).unwrap().cooldown -= 1;
            continue;
        }
        let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][r.facing as usize % 4];
        let (x, y) = (r.x + dx, r.y + dy);
        let foe = 1 - r.owner;
        if !inb(x, y) || r.prog >= r.stats().range || r.hp <= 0 {
            destroy(w, id, Cause::Fell);
            continue;
        }
        {
            let q = w.piece_mut(id).unwrap();
            q.x = x;
            q.y = y;
            q.prog += 1;
            q.cooldown = R::ROGUE_STEP;
        }
        // Pulled onto a gravity well.
        let grav = w
            .pieces
            .iter()
            .find(|q| q.owner == foe && q.kind == Kind::Gravitational && q.built && within_tile(q, (x, y), q.stats().range))
            .map(|q| (q.id, q.centre_tile()));
        if let Some((g, at)) = grav {
            w.events.push(Ev::Blast { at, size: 1 });
            hurt(w, g, R::ROGUE_HIT_COST + 100, Some(Kind::Launcher));
            destroy(w, id, Cause::Fell);
            continue;
        }
        let mut strikes = 0;
        if w.bridges[idx(x, y)].is_some_and(|b| b.owner == foe) {
            damage_bridge(w, x, y, 300);
            strikes += 1;
        }
        if let Some(q) = w.at(x, y).filter(|q| q.owner == foe).map(|q| q.id) {
            hurt(w, q, 300, Some(Kind::Launcher));
            strikes += 1;
        }
        if strikes > 0 {
            w.events.push(Ev::Blast { at: (x, y), size: 0 });
            if let Some(q) = w.piece_mut(id) {
                q.hp -= R::ROGUE_HIT_COST * strikes;
                if q.hp <= 0 {
                    destroy(w, id, Cause::Fell);
                }
            }
        }
    }
}

fn express(w: &mut World) {
    let mut derails = vec![];
    for k in 0..w.express.len() {
        let e = &w.express[k];
        if e.wait > 0 {
            w.express[k].wait -= 1;
            if w.express[k].wait == 0 {
                let depot = w.express[k].depot;
                if let Some(d) = w.piece(depot).cloned() {
                    let route = span::rail_route(w, &d);
                    let e = &mut w.express[k];
                    e.route = route;
                    e.i = 0;
                    e.forward = true;
                }
            }
            continue;
        }
        if e.route.len() < 2 {
            continue;
        }
        let owner = e.owner;
        let here = e.route[e.i];
        // Derail if the rail under it has gone.
        let ok = w.bridges[idx(here.0, here.1)].is_some_and(|b| b.owner == owner) || w.map.is_land(here.0, here.1);
        if !ok {
            derails.push(k);
            continue;
        }
        let e = &mut w.express[k];
        e.prog += 20;
        if e.prog >= TILE_STEPS {
            e.prog = 0;
            if e.forward {
                if e.i + 1 < e.route.len() {
                    e.i += 1;
                } else {
                    e.forward = false;
                }
            } else if e.i > 0 {
                e.i -= 1;
            } else {
                e.forward = true;
            }
        }
        e.fire_cd -= 1;
        if e.fire_cd <= 0 {
            e.fire_cd = TPS;
            let at = e.route[e.i];
            let foes: Vec<u32> = w.pieces.iter().filter(|q| q.owner != owner && !q.mobile && seen_by(w, owner, q) && within_tile(q, at, R::EXPRESS_R)).map(|q| q.id).collect();
            for f in foes {
                // An earlier blast this tick may have taken it already.
                let Some(to) = w.piece(f).map(|q| q.centre_tile()) else { continue };
                w.events.push(Ev::Shot { owner, shape: Shape::Ring, kind: Kind::Depot, from: at, to });
                hurt(w, f, R::EXPRESS_FIRE, Some(Kind::Depot));
            }
        }
    }
    for k in derails {
        let at = w.express[k].route[w.express[k].i];
        w.express[k].wait = R::EXPRESS_RESPAWN;
        w.express[k].i = 0;
        w.events.push(Ev::Derail { at });
        let near: Vec<u32> = w.pieces.iter().filter(|q| !q.mobile && within_tile(q, at, 2)).map(|q| q.id).collect();
        for q in near {
            hurt(w, q, R::DERAIL_DMG, None);
        }
    }
    let _ = FAR;
}
