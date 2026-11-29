//! Span: which tiles each player's viaducts connect to their Core, how far each is from a
//! collector, Source fields, field panes, ley lines, support (what falls), and crumbling.

use super::*;
use crate::data::rules as R;

pub const FAR: i32 = i32::MAX / 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub dirty: bool,
    pub epoch: u32,
    /// Tile is connected to the player's Core.
    pub on: [Vec<bool>; 2],
    /// Steps to the nearest Core or Relay along the span (FAR if cut off).
    pub cdist: [Vec<i32>; 2],
    /// Strung cables: (owner, one end's tile, the other's).
    pub cables: Vec<(u8, (i32, i32), (i32, i32))>,
    /// How many of the player's Source fields cover each tile.
    pub fields: [Vec<u8>; 2],
    /// Tiles crossed by the player's field panes (Delta, Standard).
    pub panes: [Vec<bool>; 2],
    pub pane_lines: Vec<(u8, (i32, i32), (i32, i32))>,
    /// Tiles on (or next to) the player's ley lines.
    pub ley: [Vec<bool>; 2],
    pub ley_lines: Vec<(u8, (i32, i32), (i32, i32))>,
    /// Per build site: (site id, epoch, steps to the site).
    pub site_cache: Vec<(u32, u32, Vec<i32>)>,
}

fn n() -> usize {
    (MAP_W * MAP_H) as usize
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The span graph's neighbours of a node for player `p`.
fn neighbours(w: &World, p: usize, x: i32, y: i32, out: &mut Vec<(i32, i32)>) {
    out.clear();
    for (dx, dy) in DIRS {
        let (nx, ny) = (x + dx, y + dy);
        if !inb(nx, ny) {
            continue;
        }
        if let Some(b) = w.bridges[idx(nx, ny)] {
            if b.owner as usize == p {
                out.push((nx, ny));
            }
            continue;
        }
        if let Some(k) = w.map.islet_at(nx, ny) {
            match w.map.islets[k].home {
                Some(h) if h as usize != p => {}
                _ => out.push((nx, ny)),
            }
        }
    }
    for &(o, a, b) in &w.span.cables {
        if o as usize != p {
            continue;
        }
        let near = |t: (i32, i32)| (t.0 - x).abs() + (t.1 - y).abs() <= 1;
        if near(a) {
            out.push(b);
        }
        if near(b) {
            out.push(a);
        }
    }
}

fn bfs(w: &World, p: usize, starts: &[(i32, i32)], allowed: Option<&Vec<bool>>) -> Vec<i32> {
    let mut d = vec![FAR; n()];
    let mut q = std::collections::VecDeque::new();
    for &(x, y) in starts {
        if inb(x, y) && d[idx(x, y)] == FAR {
            d[idx(x, y)] = 0;
            q.push_back((x, y));
        }
    }
    let mut nb = Vec::with_capacity(6);
    while let Some((x, y)) = q.pop_front() {
        let here = d[idx(x, y)];
        neighbours(w, p, x, y, &mut nb);
        for &(nx, ny) in &nb {
            let i = idx(nx, ny);
            if d[i] != FAR || allowed.is_some_and(|a| !a[i]) {
                continue;
            }
            d[i] = here + 1;
            q.push_back((nx, ny));
        }
    }
    d
}

pub fn recompute(w: &mut World) {
    for _ in 0..6 {
        w.span.dirty = false;
        compute_once(w);
        // Whatever lost its support falls, which can change the span again.
        let falling: Vec<u32> = w
            .pieces
            .iter()
            .filter(|p| !p.mobile && p.kind != Kind::Core && !supported_at(w, p.owner, p.x, p.y, p.size()))
            .map(|p| p.id)
            .collect();
        let moon_orphans: Vec<u32> = w
            .pieces
            .iter()
            .filter(|p| p.kind == Kind::Moonlet && p.link.is_some_and(|a| w.piece(a).is_none()))
            .map(|p| p.id)
            .collect();
        if falling.is_empty() && moon_orphans.is_empty() {
            break;
        }
        for id in falling.into_iter().chain(moon_orphans) {
            combat::destroy(w, id, combat::Cause::Fell);
        }
        if !w.span.dirty {
            break;
        }
    }
    w.span.dirty = false;
}

fn compute_once(w: &mut World) {
    w.span.epoch = w.span.epoch.wrapping_add(1);
    w.span.site_cache.clear();
    // Cables.
    let mut cables = vec![];
    for p in &w.pieces {
        if p.kind == Kind::Pylon && p.built && p.prog >= R::CABLE_TICKS {
            if let Some(o) = p.link.and_then(|o| w.piece(o)) {
                if o.built && p.id < o.id && o.prog >= R::CABLE_TICKS {
                    cables.push((p.owner, (p.x, p.y), (o.x, o.y)));
                }
            }
        }
    }
    w.span.cables = cables;
    for p in 0..2usize {
        let home: Vec<(i32, i32)> = w.map.islets.iter().find(|i| i.home == Some(p as u8)).map(|i| i.tiles.clone()).unwrap_or_default();
        let reach = if w.core(p as u8).is_some() { bfs(w, p, &home, None) } else { vec![FAR; n()] };
        let on: Vec<bool> = reach.iter().map(|&d| d != FAR).collect();
        // Collectors: the Core and built Relays.
        let mut coll = vec![];
        for q in w.pieces.iter().filter(|q| q.owner as usize == p && q.built && matches!(q.kind, Kind::Core | Kind::Relay)) {
            coll.extend(q.tiles());
        }
        let cd = bfs(w, p, &coll, Some(&on));
        w.span.on[p] = on;
        w.span.cdist[p] = cd;
    }
    // Cut marks on bridges.
    let tick = w.tick;
    for i in 0..n() {
        if let Some(b) = &mut w.bridges[i] {
            if w.span.on[b.owner as usize][i] {
                b.cut = -1;
            } else if b.cut < 0 {
                b.cut = tick;
            }
        }
    }
    // Fields, panes and ley lines.
    let mut fields = [vec![0u8; n()], vec![0u8; n()]];
    let mut panes = [vec![false; n()], vec![false; n()]];
    let mut ley = [vec![false; n()], vec![false; n()]];
    let mut pane_lines = vec![];
    let mut ley_lines = vec![];
    for s in w.pieces.iter().filter(|q| q.built && !q.mobile) {
        let st = s.stats();
        if st.is_source() {
            let r = field_radius(s);
            let (cx, cy) = s.c2();
            for y in (s.y - r - 1).max(0)..(s.y + r + 2).min(MAP_H) {
                for x in (s.x - r - 1).max(0)..(s.x + r + 2).min(MAP_W) {
                    let (dx, dy) = (2 * x + 1 - cx, 2 * y + 1 - cy);
                    if dx * dx + dy * dy <= 4 * r * r {
                        let f = &mut fields[s.owner as usize][idx(x, y)];
                        *f = f.saturating_add(1);
                    }
                }
            }
        }
        if st.role == Role::Field {
            for (dx, dy) in [(1, 0), (0, 1)] {
                let mut k = 1;
                while k <= R::LEY_SPAN {
                    let (x, y) = (s.x + dx * k, s.y + dy * k);
                    if !inb(x, y) {
                        break;
                    }
                    if let Some(o) = w.at(x, y) {
                        if o.kind == s.kind && o.owner == s.owner && o.built {
                            for j in 1..k {
                                panes[s.owner as usize][idx(s.x + dx * j, s.y + dy * j)] = true;
                            }
                            pane_lines.push((s.owner, (s.x, s.y), (x, y)));
                        }
                        break;
                    }
                    k += 1;
                }
            }
        }
        if s.kind == Kind::LeyStone {
            for o in w.pieces.iter().filter(|o| o.kind == Kind::LeyStone && o.owner == s.owner && o.built && o.id > s.id) {
                let (a, b) = (s.centre_tile(), o.centre_tile());
                if (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) <= R::LEY_SPAN * R::LEY_SPAN {
                    for (x, y) in line_tiles(a, b) {
                        for yy in y - 1..=y + 1 {
                            for xx in x - 1..=x + 1 {
                                if inb(xx, yy) {
                                    ley[s.owner as usize][idx(xx, yy)] = true;
                                }
                            }
                        }
                    }
                    ley_lines.push((s.owner, a, b));
                }
            }
        }
    }
    w.span.fields = fields;
    w.span.panes = panes;
    w.span.pane_lines = pane_lines;
    w.span.ley = ley;
    w.span.ley_lines = ley_lines;
}

pub fn field_radius(s: &Piece) -> i32 {
    match s.kind {
        Kind::Hearth => [6, 7, 8, 10, 11][s.age.min(4) as usize],
        _ => FIELD_R,
    }
}

/// Integer Bresenham tiles from a to b, inclusive.
pub fn line_tiles(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = a;
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let mut err = dx + dy;
    let mut v = vec![];
    loop {
        v.push((x, y));
        if (x, y) == b {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    v
}

/// A footprint at (x, y) of `size` is held up: it stands on land, or touches its owner's bridge
/// or any land.
pub fn supported_at(w: &World, owner: u8, x: i32, y: i32, size: i32) -> bool {
    for ty in y..y + size {
        for tx in x..x + size {
            if w.map.is_land(tx, ty) {
                return true;
            }
        }
    }
    for ty in y - 1..=y + size {
        for tx in x - 1..=x + size {
            let edge = (ty == y - 1 || ty == y + size) != (tx == x - 1 || tx == x + size);
            if !edge || !inb(tx, ty) {
                continue;
            }
            if w.map.is_land(tx, ty) {
                return true;
            }
            if w.bridges[idx(tx, ty)].is_some_and(|b| b.owner == owner) {
                return true;
            }
        }
    }
    false
}

/// The footprint touches (or stands on) the owner's span: it can be placed, and it's connected.
pub fn touches_span(w: &World, owner: u8, x: i32, y: i32, size: i32) -> bool {
    let on = &w.span.on[owner as usize];
    for ty in y - 1..=y + size {
        for tx in x - 1..=x + size {
            let corner = (ty == y - 1 || ty == y + size) && (tx == x - 1 || tx == x + size);
            if corner || !inb(tx, ty) {
                continue;
            }
            if on[idx(tx, ty)] {
                return true;
            }
        }
    }
    false
}

pub fn adjacent_to(p: &Piece, x: i32, y: i32) -> bool {
    let s = p.size();
    let inside_x = x >= p.x && x < p.x + s;
    let inside_y = y >= p.y && y < p.y + s;
    (inside_x && (y == p.y - 1 || y == p.y + s)) || (inside_y && (x == p.x - 1 || x == p.x + s))
}

pub fn cable_end(_w: &World, _p: usize, _x: i32, _y: i32) -> bool {
    false
}

/// The next tile downhill on `field` from (x, y), along the span.
pub fn downhill(w: &World, p: usize, field: &[i32], x: i32, y: i32) -> Option<(i32, i32)> {
    let here = if inb(x, y) && w.span.on[p][idx(x, y)] { field[idx(x, y)] } else { FAR };
    let mut nb = Vec::with_capacity(6);
    neighbours(w, p, x, y, &mut nb);
    nb.into_iter()
        .filter(|&(nx, ny)| w.span.on[p][idx(nx, ny)])
        .map(|t| (field[idx(t.0, t.1)], t))
        .filter(|&(d, _)| d < here)
        .min()
        .map(|(_, t)| t)
}

fn site_field(w: &mut World, p: usize, site: u32) -> Option<Vec<i32>> {
    let epoch = w.span.epoch;
    if let Some((_, _, f)) = w.span.site_cache.iter().find(|(s, e, _)| *s == site && *e == epoch) {
        return Some(f.clone());
    }
    let s = w.piece(site)?.clone();
    let mut starts = vec![];
    for (tx, ty) in s.tiles() {
        if w.span.on[p][idx(tx, ty)] {
            starts.push((tx, ty));
        }
    }
    for ty in s.y - 1..=s.y + s.size() {
        for tx in s.x - 1..=s.x + s.size() {
            if inb(tx, ty) && adjacent_to(&s, tx, ty) && w.span.on[p][idx(tx, ty)] {
                starts.push((tx, ty));
            }
        }
    }
    let on = w.span.on[p].clone();
    let f = bfs(w, p, &starts, Some(&on));
    w.span.site_cache.push((site, epoch, f.clone()));
    Some(f)
}

pub fn toward_site(w: &World, p: usize, site: u32, x: i32, y: i32) -> Option<(i32, i32)> {
    // Immutable access: compute without the cache (movers call this; the cache is filled by
    // `nearest_collector` when a stream starts, and refilled lazily below).
    let mut ww = SiteLookup { w };
    ww.next(p, site, x, y)
}

struct SiteLookup<'a> {
    w: &'a World,
}

impl SiteLookup<'_> {
    fn next(&mut self, p: usize, site: u32, x: i32, y: i32) -> Option<(i32, i32)> {
        let epoch = self.w.span.epoch;
        let f = self.w.span.site_cache.iter().find(|(s, e, _)| *s == site && *e == epoch).map(|c| &c.2)?;
        downhill(self.w, p, f, x, y)
    }
}

/// Make sure every live stream's site has a distance field for this epoch.
pub fn prepare_streams(w: &mut World) {
    let sites: Vec<(usize, u32)> = w
        .movers
        .iter()
        .filter_map(|m| match m.kind {
            MoverKind::Stream(id) => Some((m.owner as usize, id)),
            _ => None,
        })
        .collect();
    for (p, id) in sites {
        let _ = site_field(w, p, id);
    }
}

/// The collector tile nearest to a site by path, for starting its stream.
pub fn nearest_collector(w: &mut World, p: usize, site: &Piece) -> Option<(i32, i32)> {
    let f = site_field(w, p, site.id)?;
    let mut best: Option<(i32, (i32, i32))> = None;
    for i in 0..n() {
        if w.span.cdist[p][i] == 0 && f[i] < FAR {
            let t = ((i as i32) % MAP_W, (i as i32) / MAP_W);
            if best.map_or(true, |b| f[i] < b.0) {
                best = Some((f[i], t));
            }
        }
    }
    best.map(|b| b.1)
}

/// The Express's route: from the Depot along the span to the farthest Relay, or the farthest
/// bridge tile if there is no Relay.
pub fn rail_route(w: &World, depot: &Piece) -> Vec<(i32, i32)> {
    let p = depot.owner as usize;
    let mut starts = vec![];
    for ty in depot.y - 1..=depot.y + depot.size() {
        for tx in depot.x - 1..=depot.x + depot.size() {
            if inb(tx, ty) && adjacent_to(depot, tx, ty) && w.span.on[p][idx(tx, ty)] {
                starts.push((tx, ty));
            }
        }
    }
    if starts.is_empty() {
        return vec![];
    }
    let on = w.span.on[p].clone();
    let d = bfs(w, p, &starts, Some(&on));
    let relay_tiles: Vec<(i32, i32)> = w.pieces.iter().filter(|q| q.owner as usize == p && q.kind == Kind::Relay && q.built).flat_map(|q| q.tiles()).collect();
    let goal = relay_tiles
        .iter()
        .filter(|t| d[idx(t.0, t.1)] < FAR)
        .max_by_key(|t| d[idx(t.0, t.1)])
        .copied()
        .or_else(|| {
            (0..n())
                .filter(|&i| d[i] < FAR && w.bridges[i].is_some())
                .max_by_key(|&i| d[i])
                .map(|i| ((i as i32) % MAP_W, (i as i32) / MAP_W))
        });
    let Some(mut cur) = goal else { return vec![] };
    let mut route = vec![cur];
    while d[idx(cur.0, cur.1)] > 0 {
        match downhill(w, p, &d, cur.0, cur.1) {
            Some(t) => {
                cur = t;
                route.push(t);
            }
            None => break,
        }
        if route.len() > 400 {
            break;
        }
    }
    route.reverse();
    route
}

/// Bridges cut off from their Core crumble, one tile every few seconds per cut-off piece of
/// viaduct, from the end farthest from the Core. The Marsh's lie dormant first.
pub fn crumble(w: &mut World) {
    let any = w.bridges.iter().any(|b| b.is_some_and(|b| b.cut >= 0));
    if !any {
        return;
    }
    let mut seen = vec![false; n()];
    let mut remove = vec![];
    for start in 0..n() {
        let Some(b) = w.bridges[start] else { continue };
        if b.cut < 0 || seen[start] {
            continue;
        }
        // Flood the cut-off component.
        let mut comp = vec![start];
        seen[start] = true;
        let mut k = 0;
        while k < comp.len() {
            let i = comp[k];
            k += 1;
            let (x, y) = ((i as i32) % MAP_W, (i as i32) / MAP_W);
            for (dx, dy) in DIRS {
                let (nx, ny) = (x + dx, y + dy);
                if !inb(nx, ny) {
                    continue;
                }
                let j = idx(nx, ny);
                if !seen[j] && w.bridges[j].is_some_and(|o| o.owner == b.owner && o.cut >= 0) {
                    seen[j] = true;
                    comp.push(j);
                }
            }
        }
        let since = comp.iter().map(|&i| w.bridges[i].unwrap().cut).min().unwrap();
        let delay = if w.faction(b.owner) == Faction::Marsh { DORMANT_TICKS } else { 0 };
        let age = w.tick - since - delay;
        if age < 0 || age % CRUMBLE_EVERY != CRUMBLE_EVERY - 1 {
            continue;
        }
        let core = w.core(b.owner).map(|c| c.centre_tile()).unwrap_or((0, 0));
        let far = *comp
            .iter()
            .max_by_key(|&&i| {
                let (x, y) = ((i as i32) % MAP_W, (i as i32) / MAP_W);
                ((x - core.0).pow(2) + (y - core.1).pow(2), i)
            })
            .unwrap();
        remove.push((far, b.owner));
    }
    for (i, owner) in remove {
        w.bridges[i] = None;
        w.events.push(Ev::Crumbled { at: ((i as i32) % MAP_W, (i as i32) / MAP_W), owner });
        w.span.dirty = true;
    }
    if w.span.dirty {
        recompute(w);
    }
}
