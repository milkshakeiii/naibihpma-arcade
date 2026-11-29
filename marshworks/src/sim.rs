//! The town runs itself. Every few ticks the board looks at what every site needs: materials for
//! a building going up, inputs and tools for what a workshop is making, food for the granary, the
//! great works for their plinths, the goods the market is told to sell. It matches each need to a
//! good lying somewhere (on the ground, on an output mat, in a bin), and posts a job: push it there.
//! What can't be found becomes demand: a workshop left to choose ("auto") takes up the recipe most
//! wanted, and its inputs become needs in turn; raw goods are gathered where they grow. So the town
//! is pull-based, as Monster Workshop's loops are: nothing is made that nobody wants.
//!
//! Folk choose jobs by what they like, what they're good at, how far it is and any purse on it, and
//! do them by walking, pushing and pulling goods tile by tile (the sokoban planner in `plan.rs`),
//! working at doors, and gathering. They eat at the granary, sleep at home, and leave if they go
//! hungry or homeless too long.

use crate::defs::*;
use crate::econ::{self, Crafter, Item, ToolUse};
use crate::map::{idx, inside, Ter, MH, MW};
use crate::plan::{opp, Move, Planner, DIRS};
use crate::sprites::Pose;
use crate::world::*;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Req {
    Tags(&'static [u16]),
    Good(u16),
    Food,
    Treat,
}

impl Req {
    pub fn ok(&self, it: &Item) -> bool {
        match *self {
            Req::Tags(t) => it.matches(t),
            Req::Good(g) => it.g == g,
            Req::Food => it.def().food > 0,
            Req::Treat => it.def().treat,
        }
    }
    /// Could a freshly made good `g` meet this? (Carried varieties are judged by its recipe.)
    pub fn could(&self, g: u16) -> bool {
        match *self {
            Req::Tags(t) => econ::could_match(g, t),
            Req::Good(x) => x == g,
            Req::Food => GOODS[g as usize].food > 0,
            Req::Treat => GOODS[g as usize].treat,
        }
    }
    /// The good the folk think of when waiting for this (for their bubble).
    pub fn icon_good(&self) -> u16 {
        match *self {
            Req::Good(g) => g,
            Req::Food => good("plums"),
            Req::Treat => good("shaped_candy"),
            // the plainest good that fits: raw first, then the fewest extra tags
            Req::Tags(t) => GOODS
                .iter()
                .enumerate()
                .filter(|(_, d)| t.iter().all(|x| d.tags.contains(x)))
                .min_by_key(|(i, d)| (!d.is_raw() as usize, d.tags.len() - t.len(), *i))
                .map(|(i, _)| i as u16)
                .unwrap_or(NO_GOOD),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Ground(i32, i32),
    Bin(usize),
}

#[derive(Clone, Debug)]
pub enum JobKind {
    Haul { item: u32, from: Src, site: usize },
    Tool { item: u32, from: Src, site: usize },
    Gather { wild: Option<usize>, field: Option<(usize, usize)>, g: u16, tools: Vec<(u32, Src)> },
    Craft { site: usize },
    Build { site: usize },
    Guard { site: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Build(usize, usize),
    Input(usize, usize),
    ToolNeed(usize, usize),
    Great(usize),
    Food(usize, u8),
    Treat(usize, u8),
    Sell(usize, u16, u8),
    Tribute(u8),
    Craft(usize),
    Work(usize),
    Gather(usize, u32),
    Store(u32),
    Guard(usize),
}

#[derive(Clone, Debug)]
pub struct Job {
    pub id: u32,
    pub kind: JobKind,
    pub who: u32,
    pub prio: i32,
    pub key: Key,
    pub t: u32,
    /// Skill the job practises (for the folk's preferences).
    pub skill: u8,
}

#[derive(Default)]
pub struct Board {
    pub jobs: Vec<Job>,
    pub next: u32,
    pub planner: Planner,
    pub reserved: HashSet<u32>,
    /// Unmet wants this pass: (req, priority, the site that wants it).
    pub demand: Vec<(Req, i32, usize)>,
    /// Demand nothing is already making or bringing: what idle workshops should take up.
    pub open_demand: Vec<(Req, i32, usize)>,
    pub phase: HashMap<u32, Phase>,
    /// Goods the town could come by now: they exist, grow wild, or a built site can make them
    /// from what it could come by.
    pub makeable: Vec<bool>,
    /// Wants nothing in town can meet: the player's to solve (shown as the site's bubble).
    pub blocked: Vec<(Req, usize)>,
}

/// Every good the town could come by, as a fixed point over what exists, what grows and what the
/// built sites make.
pub fn makeable(w: &World) -> Vec<bool> {
    let mut have = vec![false; GOODS.len()];
    for it in w.ground.iter().flatten() {
        have[it.g as usize] = true;
    }
    for s in w.sites.iter().filter(|s| !s.dead) {
        for it in s.store.iter().chain(s.pending.iter()).chain(s.tools.iter()) {
            have[it.g as usize] = true;
        }
    }
    for f in w.folk.iter().filter(|f| !f.gone) {
        for it in &f.hands {
            have[it.g as usize] = true;
        }
    }
    let wild: Vec<u16> = w.land.wilds.iter().filter(|wl| wl.x >= 0 && w.reachable(wl.x, wl.y)).map(|wl| wl.g).collect();
    let mut changed = true;
    let sat = |have: &Vec<bool>, req: &[u16]| (0..GOODS.len()).any(|g| have[g] && econ::could_match(g as u16, req));
    while changed {
        changed = false;
        for &g in &wild {
            let d = &GOODS[g as usize];
            if !have[g as usize] && d.tools.iter().all(|t| sat(&have, t)) {
                have[g as usize] = true;
                changed = true;
            }
        }
        for s in w.sites.iter().filter(|s| !s.dead && s.built) {
            let sd = s.d();
            for &g in sd.recipes {
                if have[g as usize] {
                    continue;
                }
                let d = &GOODS[g as usize];
                let tools_ok = d.tools.iter().all(|t| sd.lends.iter().any(|l| t.iter().all(|x| l.contains(x))) || sat(&have, t));
                if tools_ok && d.ins.iter().all(|r| sat(&have, r)) {
                    have[g as usize] = true;
                    changed = true;
                }
            }
        }
    }
    have
}

/// Can this workshop make `g` with what the town could come by?
pub fn feasible(b: &Board, sd: &SiteDef, g: u16) -> bool {
    let d = &GOODS[g as usize];
    let sat = |req: &[u16]| (0..GOODS.len()).any(|x| b.makeable.get(x).copied().unwrap_or(false) && econ::could_match(x as u16, req));
    d.ins.iter().all(|r| sat(r)) && d.tools.iter().all(|t| sd.lends.iter().any(|l| t.iter().all(|x| l.contains(x))) || sat(t))
}

/// Where a folk is in its job.
#[derive(Clone, Debug, Default)]
pub struct Phase {
    pub stage: u8,
    pub path: VecDeque<(i32, i32)>,
    pub moves: VecDeque<Move>,
    pub wait: u32,
    pub item_at: Option<(i32, i32)>,
    pub tool_i: usize,
    pub replans: u32,
    /// Where the cached path leads.
    pub target: (i32, i32),
    /// Ticks since the job made progress.
    pub stale: u32,
    /// A tool this job has reserved to fetch.
    pub tool_item: Option<(u32, Src)>,
}

pub const PLAN_EVERY: u32 = 15;
const KEEP: usize = 6;

pub fn tick(w: &mut World, b: &mut Board) {
    if w.lost || w.won && false {
        return;
    }
    w.t += 1;
    let t = w.t;
    grow(w);
    dispense(w);
    slides(w);
    if t % PLAN_EVERY == 0 {
        plan(w, b);
    }
    let n = w.folk.len();
    for i in 0..n {
        folk_tick(w, b, i);
    }
    birds(w);
    if t % DAY_TICKS == DAY_TICKS / 20 {
        dawn(w);
    }
    if t % DAY_TICKS == DAY_TICKS * 7 / 10 {
        dusk(w);
    }
    if t % 30 == 0 {
        flood(w);
    }
    w.fx.iter_mut().for_each(|f| f.t += 1);
    w.fx.retain(|f| f.t < 40);
    for s in w.sites.iter_mut() {
        s.idle += 1;
    }
}

// ---- growing, dispensing, sliding ----------------------------------------------------------------

fn always_grows(feature: &str) -> bool {
    ["ore_", "rock_", "clay_", "seam_", "beach_"].iter().any(|p| feature.starts_with(p))
}

fn grow(w: &mut World) {
    let season = w.season();
    let winter = season == Season::Winter;
    for wl in w.land.wilds.iter_mut() {
        let ripe = GOODS[wl.g as usize].time * 2;
        if wl.pending == 0 && wl.worker == 0 && wl.growth < ripe && (!winter || always_grows(wl.feature)) {
            wl.growth += 1;
        }
    }
    for s in w.sites.iter_mut() {
        if s.dead || !s.built || s.d().kind != SiteKind::Field || s.crop == NO_GOOD {
            continue;
        }
        let paddy = s.d().id == "paddy";
        let ripe = GOODS[s.crop as usize].time;
        for p in s.plants.iter_mut() {
            if p.pending == 0 && p.worker == 0 && p.growth < ripe && !winter {
                p.growth += if paddy && season == Season::Rains { 2 } else { 1 };
            }
        }
    }
}

pub fn wild_is_ripe(w: &World, wi: usize) -> bool {
    let wl = &w.land.wilds[wi];
    wl.growth >= GOODS[wl.g as usize].time * 2 && wl.pending == 0
}

fn free_tile(w: &World, x: i32, y: i32) -> bool {
    inside(x, y) && w.floor_ok(x, y) && w.ground[idx(x, y)].is_none() && !w.folk_at(x, y)
}

fn dispense(w: &mut World) {
    if w.t % DISPENSE_TICKS != 0 {
        return;
    }
    for si in 0..w.sites.len() {
        if w.sites[si].dead {
            continue;
        }
        let d = w.sites[si].d();
        let tl = site_tiles(d, w.sites[si].x, w.sites[si].y);
        let Some((ox, oy)) = tl.out else { continue };
        if !free_tile(w, ox, oy) {
            continue;
        }
        if d.kind == SiteKind::Store {
            if let Some(id) = w.sites[si].outq.pop_front() {
                if let Some(k) = w.sites[si].store.iter().position(|it| it.id == id) {
                    let it = w.sites[si].store.remove(k);
                    w.ground[idx(ox, oy)] = Some(it);
                }
            }
            continue;
        }
        if d.kind == SiteKind::Field {
            let ns = w.sites[si].plants.len();
            for k in 0..ns {
                if w.sites[si].plants[k].pending > 0 {
                    w.sites[si].plants[k].pending -= 1;
                    let id = w.new_id();
                    let g = w.sites[si].crop;
                    let it = econ::raw(id, g, 1.0, 0);
                    w.ground[idx(ox, oy)] = Some(it);
                    break;
                }
            }
            continue;
        }
        if let Some(it) = w.sites[si].pending.pop_front() {
            w.ground[idx(ox, oy)] = Some(it);
        }
    }
    // wild spots set their goods out beside them
    for wi in 0..w.land.wilds.len() {
        if w.land.wilds[wi].pending == 0 {
            continue;
        }
        let (x, y, g) = (w.land.wilds[wi].x, w.land.wilds[wi].y, w.land.wilds[wi].g);
        let spot = around(x, y).find(|(a, b)| free_tile(w, *a, *b) && w.role_at(*a, *b) == Role::None);
        if let Some((a, b)) = spot {
            let id = w.new_id();
            let q = 1.0;
            let it = econ::raw(id, g, q, w.land.wilds[wi].worker);
            w.ground[idx(a, b)] = Some(it);
            w.land.wilds[wi].pending -= 1;
            if w.land.wilds[wi].pending == 0 {
                w.land.wilds[wi].growth = 0;
                w.land.wilds[wi].worker = 0;
            }
        }
    }
}

fn slides(w: &mut World) {
    for s in w.slides.iter_mut() {
        s.left = s.left.saturating_sub(1);
    }
    w.slides.retain(|s| s.left > 0);
}

// ---- the board -------------------------------------------------------------------------------

struct Avail {
    id: u32,
    src: Src,
    x: i32,
    y: i32,
    g: u16,
}

fn available(w: &World, b: &Board) -> Vec<Avail> {
    let mut v = Vec::new();
    for y in 0..MH {
        for x in 0..MW {
            if let Some(it) = &w.ground[idx(x, y)] {
                if !b.reserved.contains(&it.id) {
                    // a good on a pad its site wants will be taken in; anything else is free to move
                    if w.role_at(x, y) == Role::In {
                        if let Some(si) = w.site_of(x, y) {
                            if w.wants(si, it) {
                                continue;
                            }
                        }
                    }
                    v.push(Avail { id: it.id, src: Src::Ground(x, y), x, y, g: it.g });
                }
            }
        }
    }
    for (si, s) in w.sites.iter().enumerate() {
        if s.dead || !s.built || s.d().kind != SiteKind::Store {
            continue;
        }
        let tl = site_tiles(s.d(), s.x, s.y);
        let (ox, oy) = tl.out.unwrap();
        for it in &s.store {
            if !b.reserved.contains(&it.id) {
                v.push(Avail { id: it.id, src: Src::Bin(si), x: ox, y: oy, g: it.g });
            }
        }
    }
    v
}

fn item_ref<'a>(w: &'a World, id: u32, src: Src) -> Option<&'a Item> {
    match src {
        Src::Ground(x, y) => w.item(x, y).filter(|it| it.id == id),
        Src::Bin(si) => w.sites.get(si)?.store.iter().find(|it| it.id == id),
    }
}

impl Board {
    fn add(&mut self, w: &World, kind: JobKind, prio: i32, key: Key, skill: u8) {
        self.next += 1;
        match &kind {
            JobKind::Haul { item, .. } | JobKind::Tool { item, .. } => {
                self.reserved.insert(*item);
            }
            JobKind::Gather { tools, .. } => {
                for (t, _) in tools {
                    self.reserved.insert(*t);
                }
            }
            _ => {}
        }
        self.jobs.push(Job { id: self.next, kind, who: 0, prio, key, t: w.t, skill });
    }

    fn has(&self, key: Key) -> bool {
        self.jobs.iter().any(|j| j.key == key)
    }

    pub fn job(&self, id: u32) -> Option<&Job> {
        self.jobs.iter().find(|j| j.id == id)
    }

    fn release(&mut self, j: &Job) {
        if let Some(p) = self.phase.get(&j.id) {
            if let Some((t, _)) = p.tool_item {
                self.reserved.remove(&t);
            }
        }
        match &j.kind {
            JobKind::Haul { item, .. } | JobKind::Tool { item, .. } => {
                self.reserved.remove(item);
            }
            JobKind::Gather { tools, .. } => {
                for (t, _) in tools {
                    self.reserved.remove(t);
                }
            }
            _ => {}
        }
        self.phase.remove(&j.id);
    }

    pub fn drop_job(&mut self, w: &mut World, id: u32) {
        if let Some(k) = self.jobs.iter().position(|j| j.id == id) {
            let j = self.jobs.remove(k);
            self.release(&j);
            if let Some(fi) = w.folk.iter().position(|f| f.job == id) {
                w.folk[fi].job = 0;
            }
            match j.kind {
                JobKind::Gather { wild: Some(wi), .. } => {
                    if w.land.wilds[wi].pending == 0 {
                        w.land.wilds[wi].worker = 0;
                    }
                }
                JobKind::Gather { field: Some((si, k)), .. } => {
                    if let Some(p) = w.sites.get_mut(si).and_then(|s| s.plants.get_mut(k)) {
                        p.worker = 0;
                    }
                }
                _ => {}
            }
        }
    }
}

/// The site's wants: (req, priority, key) — the needs the board will try to fill.
fn needs(w: &World) -> Vec<(Req, i32, Key, usize)> {
    let mut v = Vec::new();
    let folk = w.folk.iter().filter(|f| !f.gone).count() as i32;
    for (si, s) in w.sites.iter().enumerate() {
        if s.dead {
            continue;
        }
        let d = s.d();
        if !s.built {
            for (k, req) in d.build.iter().enumerate() {
                if s.got[k].is_none() {
                    v.push((Req::Tags(req), 30 + s.purse.min(100) as i32 / 4, Key::Build(si, k), si));
                }
            }
            continue;
        }
        match d.kind {
            SiteKind::Work => {
                if let Some(g) = s.current {
                    if s.job.is_none() {
                        let gd = &GOODS[g as usize];
                        let prio = 20 + s.purse.min(100) as i32 / 4;
                        for (k, req) in gd.ins.iter().enumerate() {
                            if s.hopper.get(k).map_or(true, |h| h.is_none()) {
                                v.push((Req::Tags(req), prio, Key::Input(si, k), si));
                            }
                        }
                        for (k, req) in gd.tools.iter().enumerate() {
                            let lent = d.lends.iter().any(|l| req.iter().all(|t| l.contains(t)));
                            let hung = s.tools.iter().any(|t| t.matches(req) && t.dur > 0.0);
                            if !lent && !hung {
                                v.push((Req::Tags(req), prio + 2, Key::ToolNeed(si, k), si));
                            }
                        }
                    }
                }
            }
            SiteKind::Plinth => {
                if (s.works.len() as u8) < d.count {
                    v.push((Req::Good(d.wants), 40, Key::Great(si), si));
                }
            }
            SiteKind::Drop => match d.accepts {
                "food" => {
                    let meals: i32 = s.store.iter().map(|i| i.def().food as i32).sum();
                    // in autumn the granary fills for the winter
                    let per = if w.season() == Season::Autumn { 12 } else { 5 };
                    let want = (folk * per).max(40);
                    if meals < want {
                        let urgent = if meals < folk { 60 } else { 25 };
                        let n = ((want - meals) / 3).clamp(1, 3 + folk / 6) as u8;
                        for k in 0..n {
                            v.push((Req::Food, urgent, Key::Food(si, k), si));
                        }
                    }
                }
                "treat" => {
                    if s.store.len() < 4 {
                        v.push((Req::Treat, 8, Key::Treat(si, 0), si));
                    }
                }
                _ => {
                    for &g in &s.sell {
                        // never sell what a workshop is using: its inputs and tools
                        if in_use(w, g) {
                            continue;
                        }
                        for k in 0..2 {
                            v.push((Req::Good(g), 10, Key::Sell(si, g, k), si));
                        }
                    }
                }
            },
            SiteKind::Hall => {
                let (g, n, got) = w.tribute;
                if got < n && g != NO_GOOD {
                    for k in 0..(n - got).min(2) {
                        v.push((Req::Good(g), 26, Key::Tribute(k), si));
                    }
                }
            }
            _ => {}
        }
    }
    v
}

fn dist(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn site_pad(w: &World, si: usize) -> (i32, i32) {
    let s = &w.sites[si];
    let d = s.d();
    if d.w == 1 && d.h == 1 && d.kind != SiteKind::Tower {
        return (s.x, s.y);
    }
    let tl = site_tiles(d, s.x, s.y);
    *tl.ins.first().unwrap_or(&(s.x, s.y + d.h))
}

pub fn plan(w: &mut World, b: &mut Board) {
    // drop jobs that can't happen any more
    let mut dead = vec![];
    for j in &b.jobs {
        let bad = match &j.kind {
            JobKind::Haul { item, from, site } | JobKind::Tool { item, from, site } => {
                w.sites[*site].dead || (j.who == 0 && item_ref(w, *item, *from).is_none())
            }
            JobKind::Craft { site } | JobKind::Build { site } | JobKind::Guard { site } => w.sites[*site].dead,
            JobKind::Gather { .. } => false,
        };
        let stale = j.who == 0 && w.t.saturating_sub(j.t) > 900;
        if bad || stale {
            dead.push(j.id);
        }
    }
    for id in dead {
        b.drop_job(w, id);
    }
    // a job whose folk left
    let ids: Vec<(u32, u32)> = b.jobs.iter().map(|j| (j.id, j.who)).collect();
    for (id, who) in ids {
        if who != 0 && w.folk.iter().all(|f| f.id != who || f.gone || f.job != id) {
            b.drop_job(w, id);
        }
    }

    // reservations are rebuilt from the live jobs each pass, so none can leak
    {
        let mut r: HashSet<u32> = HashSet::new();
        for j in &b.jobs {
            if let JobKind::Haul { item, .. } | JobKind::Tool { item, .. } = j.kind {
                r.insert(item);
            }
            if let Some((t, _)) = b.phase.get(&j.id).and_then(|p| p.tool_item) {
                r.insert(t);
            }
        }
        b.reserved = r;
    }
    if w.t % (PLAN_EVERY * 20) == 0 || b.makeable.is_empty() {
        w.refresh_reach();
    }
    if w.t % (PLAN_EVERY * 4) == 0 || b.makeable.is_empty() {
        b.makeable = makeable(w);
    }
    unstick_hoppers(w, b);
    choose_recipes(w, b);
    take_in_from_pads(w, b);

    let mut avail = available(w, b);
    let mut demand: Vec<(Req, i32, usize)> = Vec::new();
    let mut all_needs = needs(w);
    all_needs.sort_by_key(|n| -n.1);
    for (req, prio, key, si) in all_needs {
        if b.has(key) {
            continue;
        }
        let pad = site_pad(w, si);
        // nearest matching good
        let mut best: Option<(i32, usize)> = None;
        for (k, a) in avail.iter().enumerate() {
            // don't pull a good off the very pad it's on for the same site
            if let Src::Ground(x, y) = a.src {
                if (x, y) == pad {
                    continue;
                }
            }
            let it = match item_ref(w, a.id, a.src) {
                Some(i) => i,
                None => continue,
            };
            if !req.ok(it) {
                continue;
            }
            // goods already on another site's pad that site wants are taken by `available`
            let dd = dist((a.x, a.y), pad);
            if best.map_or(true, |(bd, _)| dd < bd) {
                best = Some((dd, k));
            }
        }
        match best {
            Some((_, k)) => {
                let a = avail.remove(k);
                let tool = matches!(key, Key::ToolNeed(..));
                let kind = if tool {
                    JobKind::Tool { item: a.id, from: a.src, site: si }
                } else {
                    JobKind::Haul { item: a.id, from: a.src, site: si }
                };
                let _ = a.g;
                b.add(w, kind, prio, key, skill("hauling"));
            }
            None if matches!(key, Key::Sell(..)) => {
                // the market sells what's spare; it doesn't set anyone making things for it
            }
            None => {
                demand.push((req, prio, si));
                let s = &mut w.sites[si];
                if s.waiting == NO_GOOD || w.t % 150 == 0 {
                    s.waiting = req.icon_good();
                }
            }
        }
    }
    for (_, _, _, si) in needs(w).iter() {
        let _ = si;
    }
    b.demand = demand.clone();
    b.blocked = demand
        .iter()
        .filter(|(r, _, _)| !(0..GOODS.len()).any(|g| b.makeable.get(g).copied().unwrap_or(false) && r.could(g as u16)))
        .map(|(r, _, si)| (*r, *si))
        .collect();

    // what's already on its way covers demand: workshops making it, goods waiting in pending
    let mut covered = vec![false; demand.len()];
    for (ssi, s) in w.sites.iter().enumerate() {
        if s.dead || !s.built {
            continue;
        }
        let mut supply: Vec<u16> = s.pending.iter().map(|i| i.g).collect();
        if let Some(g) = s.current {
            for _ in 0..GOODS[g as usize].qty.max(1) {
                supply.push(g);
            }
        }
        if s.d().kind == SiteKind::Field {
            for p in &s.plants {
                for _ in 0..p.pending {
                    supply.push(s.crop);
                }
            }
        }
        for g in supply {
            // what a site makes doesn't cover its own inputs
            if let Some(k) = (0..demand.len()).find(|k| !covered[*k] && demand[*k].2 != ssi && demand[*k].0.could(g)) {
                covered[k] = true;
            }
        }
    }
    for wl in &w.land.wilds {
        for _ in 0..wl.pending {
            if let Some(k) = (0..demand.len()).find(|k| !covered[*k] && demand[*k].0.could(wl.g)) {
                covered[k] = true;
            }
        }
    }
    for j in &b.jobs {
        if let JobKind::Gather { g, .. } = j.kind {
            if let Some(k) = (0..demand.len()).find(|k| !covered[*k] && demand[*k].0.could(g)) {
                covered[k] = true;
            }
        }
    }

    // raw demand: gather it where it grows
    let mut gathers = 0;
    for k in 0..demand.len() {
        if covered[k] || gathers >= 12 {
            continue;
        }
        let (req, prio, si) = demand[k];
        let pad = site_pad(w, si);
        if let Some(job) = find_gather(w, b, req, pad) {
            covered[k] = true;
            gathers += 1;
            match job {
                Ok((kind, g)) => {
                    let key = match &kind {
                        JobKind::Gather { wild: Some(wi), .. } => Key::Gather(*wi, 0),
                        JobKind::Gather { field: Some((s, p)), .. } => Key::Gather(10_000 + *s * 64 + *p, 1),
                        _ => Key::Gather(0, w.t),
                    };
                    if !b.has(key) {
                        b.add(w, kind, prio, key, GOODS[g as usize].skill);
                    }
                }
                Err(tool_req) => {
                    // the gatherers need a tool nobody has: that's demand too, and it's what the
                    // site is really waiting for
                    b.demand.push((tool_req, prio + 1, si));
                    let tg = tool_req.icon_good();
                    w.sites[si].waiting = tg;
                    if !b.makeable.get(tg as usize).copied().unwrap_or(true) {
                        b.blocked.push((tool_req, si));
                    }
                }
            }
        }
    }
    w.lacking = b.blocked.iter().map(|(r, _)| r.icon_good()).filter(|g| *g != NO_GOOD).collect();
    b.open_demand = (0..demand.len()).filter(|k| !covered[*k]).map(|k| demand[k]).collect();
    // fields left to choose switch to a demanded crop when theirs isn't wanted
    for si in 0..w.sites.len() {
        let s = &w.sites[si];
        if s.dead || !s.built || s.d().kind != SiteKind::Field || s.crop_pin {
            continue;
        }
        let best_for = |g: u16| b.demand.iter().filter(|(r, _, _)| r.could(g)).map(|(_, p, _)| *p).max().unwrap_or(-1);
        let cur = s.crop;
        let cur_p = best_for(cur);
        let pick = s.d().recipes.iter().copied().max_by_key(|g| best_for(*g));
        if let Some(g) = pick {
            let p = best_for(g);
            if p > cur_p && p >= 0 && s.plants.iter().all(|pl| pl.worker == 0 && pl.pending == 0) {
                let s = &mut w.sites[si];
                s.crop = g;
                for pl in s.plants.iter_mut() {
                    pl.growth = 0;
                }
            }
        }
    }

    // crafting and building
    for si in 0..w.sites.len() {
        let s = &w.sites[si];
        if s.dead {
            continue;
        }
        if !s.built {
            if s.got.iter().all(|g| g.is_some()) && !b.has(Key::Work(si)) {
                let sk = s.d().skill;
                b.add(w, JobKind::Build { site: si }, 35, Key::Work(si), sk);
            }
            continue;
        }
        if s.d().kind == SiteKind::Work && s.job.is_none() && !b.has(Key::Craft(si)) {
            if let Some(g) = s.current {
                if ready_to_craft(w, si, g) && s.pending.len() < OUTPUT_BUFFER {
                    let p = 30 + s.purse.min(100) as i32 / 4;
                    b.add(w, JobKind::Craft { site: si }, p, Key::Craft(si), GOODS[g as usize].skill);
                }
            }
        }
        if s.d().kind == SiteKind::Tower && s.keeper == 0 && !b.has(Key::Guard(si)) {
            b.add(w, JobKind::Guard { site: si }, 12, Key::Guard(si), skill("hauling"));
        }
    }

    // housekeeping: goods on mats and loose on the ground go into bins (out of the herons' reach
    // and the flood's), a few at a time; strays on pads are moved first
    let bins: Vec<usize> = (0..w.sites.len())
        .filter(|si| {
            let s = &w.sites[*si];
            !s.dead && s.built && s.d().kind == SiteKind::Store && s.store.len() < s.d().slots as usize
        })
        .collect();
    {
        let mut stores = b.jobs.iter().filter(|j| matches!(j.key, Key::Store(_))).count();
        let mut room: HashMap<usize, i32> = bins.iter().map(|si| (*si, w.sites[*si].d().slots as i32 - w.sites[*si].store.len() as i32)).collect();
        for j in &b.jobs {
            if let (Key::Store(_), JobKind::Haul { site, .. }) = (j.key, &j.kind) {
                *room.entry(*site).or_insert(0) -= 1;
            }
        }
        let avail = available(w, b);
        let mut cands: Vec<(i32, &Avail)> = avail
            .iter()
            .filter(|a| matches!(a.src, Src::Ground(..)))
            .filter_map(|a| {
                let r = w.role_at(a.x, a.y);
                let behind = w.site_of(a.x, a.y).map_or(false, |si| !w.sites[si].pending.is_empty());
                let pri = match r {
                    Role::In => 8,
                    Role::Out if behind => 10,
                    Role::Out => 4,
                    _ => {
                        // loose goods: only once they've lain a while (age by id is a fair proxy)
                        if w.flood[idx(a.x, a.y)] {
                            9
                        } else {
                            2
                        }
                    }
                };
                Some((pri, a))
            })
            .collect();
        cands.sort_by_key(|(p, _)| -p);
        let market = (0..w.sites.len()).find(|si| { let s = &w.sites[*si]; !s.dead && s.built && s.d().accepts == "any" });
        let idle_folk = w.folk.iter().filter(|f| !f.gone && !f.asleep && f.job == 0).count();
        for (pri, a) in cands {
            if stores >= 2 + w.folk.iter().filter(|f| !f.gone).count() / 8 + idle_folk / 2 && pri < 10 {
                continue;
            }
            // loose goods on open ground are tidied away only by folk with nothing better to do
            if pri < 4 && pri != 9 && idle_folk < 3 {
                continue;
            }
            let bin = bins.iter().filter(|si| room.get(si).copied().unwrap_or(0) > 0).min_by_key(|si| dist((a.x, a.y), site_pad(w, **si))).copied();
            // with the bins full, mats are cleared to the market; never tools or food
            let sellable = GOODS[a.g as usize].food == 0 && (!is_tool(a.g) || pri >= 10);
            let Some(bin) = bin.or_else(|| if pri >= 4 && sellable { market } else { None }) else { continue };
            if !room.contains_key(&bin) {
                room.insert(bin, 1000);
            }
            if b.has(Key::Store(a.id)) {
                continue;
            }
            *room.get_mut(&bin).unwrap() -= 1;
            b.add(w, JobKind::Haul { item: a.id, from: a.src, site: bin }, pri, Key::Store(a.id), skill("hauling"));
            stores += 1;
        }
    }
}

/// A good lying on a pad its site now wants is taken in (it may have arrived before it was wanted).
fn take_in_from_pads(w: &mut World, b: &Board) {
    for si in 0..w.sites.len() {
        if w.sites[si].dead {
            continue;
        }
        let d = w.sites[si].d();
        let tl = site_tiles(d, w.sites[si].x, w.sites[si].y);
        let mut pads = tl.ins.clone();
        if d.w == 1 && d.h == 1 {
            pads.push((w.sites[si].x, w.sites[si].y));
        }
        for (x, y) in pads {
            let ok = w.item(x, y).map_or(false, |it| !b.reserved.contains(&it.id) && w.wants(si, it));
            if ok {
                let it = w.ground[idx(x, y)].take().unwrap();
                if let Err(it) = w.absorb(si, it) {
                    w.ground[idx(x, y)] = Some(it);
                }
            }
        }
    }
}

/// A workshop whose half-loaded recipe can't be finished (an input the town can't come by) gives
/// its goods back on its mat and lets the recipe go.
fn unstick_hoppers(w: &mut World, b: &Board) {
    for si in 0..w.sites.len() {
        let s = &w.sites[si];
        if s.dead || !s.built || s.d().kind != SiteKind::Work || s.job.is_some() {
            continue;
        }
        let Some(g) = s.current else { continue };
        if feasible(b, s.d(), g) || s.pin == Some(g) {
            continue;
        }
        let back: Vec<Item> = w.sites[si].hopper.iter_mut().filter_map(|h| h.take()).collect();
        for it in back {
            w.sites[si].pending.push_back(it);
        }
        w.sites[si].waiting = GOODS[g as usize].ins.iter().find(|r| !(0..GOODS.len()).any(|x| b.makeable[x] && econ::could_match(x as u16, r))).map(|r| Req::Tags(r).icon_good()).unwrap_or(NO_GOOD);
        w.sites[si].current = None;
    }
}

pub fn is_tool(g: u16) -> bool {
    GOODS.iter().any(|d| d.tools.iter().any(|r| econ::def_matches(g, r)))
}

/// Does any workshop's current or pinned recipe take this good as an input or tool?
pub fn in_use(w: &World, g: u16) -> bool {
    w.sites.iter().filter(|s| !s.dead && s.built && s.d().kind == SiteKind::Work).any(|s| {
        [s.current, s.pin].iter().flatten().any(|r| {
            let d = &GOODS[*r as usize];
            d.ins.iter().chain(d.tools.iter()).any(|req| econ::def_matches(g, req))
        })
    }) || w.sites.iter().any(|s| !s.dead && !s.built && s.d().build.iter().any(|req| econ::def_matches(g, req)))
}

/// Is a good matching `req` at hand or actually being made elsewhere right now (not merely makeable)?
fn supplied(w: &World, si: usize, req: &[u16]) -> bool {
    w.ground.iter().flatten().any(|it| it.matches(req))
        || w.sites.iter().any(|s| !s.dead && s.store.iter().chain(s.pending.iter()).any(|it| it.matches(req)))
        || w.sites.iter().enumerate().any(|(k, s)| k != si && !s.dead && s.built && s.current.map_or(false, |g| econ::could_match(g, req)))
        || w.sites.iter().any(|s| !s.dead && s.built && s.d().kind == SiteKind::Field && econ::could_match(s.crop, req))
        || w.land.wilds.iter().any(|wl| wl.x >= 0 && econ::def_matches(wl.g, req) && w.reachable(wl.x, wl.y))
}

/// Could anything other than site `si` supply a good matching `req`: one lying about or in a bin,
/// a wild spot or field growing it, or another built workshop able to make it?
fn others_can(w: &World, b: &Board, si: usize, req: &[u16]) -> bool {
    if w.ground.iter().flatten().any(|it| it.matches(req)) || w.sites.iter().any(|s| !s.dead && s.store.iter().chain(s.pending.iter()).any(|it| it.matches(req))) {
        return true;
    }
    if w.land.wilds.iter().any(|wl| wl.x >= 0 && econ::def_matches(wl.g, req) && w.reachable(wl.x, wl.y)) {
        return true;
    }
    w.sites.iter().enumerate().any(|(k, s)| {
        k != si && !s.dead && s.built && s.d().recipes.iter().any(|g| econ::could_match(*g, req) && (s.d().kind == SiteKind::Field || feasible(b, s.d(), *g)))
    })
}

/// Does a workshop have all it needs to start `g`?
fn ready_to_craft(w: &World, si: usize, g: u16) -> bool {
    let s = &w.sites[si];
    let d = &GOODS[g as usize];
    if s.hopper.len() < d.ins.len() || s.hopper.iter().any(|h| h.is_none()) {
        return false;
    }
    d.tools.iter().all(|req| {
        s.d().lends.iter().any(|l| req.iter().all(|t| l.contains(t))) || s.tools.iter().any(|t| t.matches(req) && t.dur > 0.0)
    })
}

/// Pick what each "auto" workshop makes: the recipe most wanted right now. A workshop keeps its
/// recipe while its hopper holds anything; a pinned one always makes its pin, until KEEP of it
/// lie about unwanted.
fn choose_recipes(w: &mut World, b: &Board) {
    let mut counts: HashMap<u16, usize> = HashMap::new();
    for it in w.ground.iter().flatten() {
        if !b.reserved.contains(&it.id) {
            *counts.entry(it.g).or_insert(0) += 1;
        }
    }
    for s in &w.sites {
        for it in &s.store {
            *counts.entry(it.g).or_insert(0) += 1;
        }
    }
    let have: Vec<u16> = counts.keys().copied().collect();
    let mut claimed: Vec<bool> = vec![false; b.open_demand.len()];
    for si in 0..w.sites.len() {
        let s = &w.sites[si];
        if s.dead || !s.built || s.d().kind != SiteKind::Work || s.job.is_some() {
            continue;
        }
        let mut busy = s.hopper.iter().any(|h| h.is_some());
        // a half-loaded recipe nobody wants any more is handed back, so the workshop can turn to
        // what is wanted
        if busy && s.pin.is_none() {
            let cur = s.current.unwrap_or(NO_GOOD);
            let wanted = cur != NO_GOOD && b.demand.iter().any(|(r, _, _)| r.could(cur));
            let other = s.d().recipes.iter().any(|g| *g != cur && feasible(b, s.d(), *g) && b.demand.iter().any(|(r, _, wsi)| *wsi != si && r.could(*g)));
            if !wanted && other {
                let back: Vec<Item> = w.sites[si].hopper.iter_mut().filter_map(|h| h.take()).collect();
                for it in back {
                    w.sites[si].pending.push_back(it);
                }
                busy = false;
            }
        }
        let s = &w.sites[si];
        if let Some(p) = s.pin {
            if !busy {
                // other sites' wants come before the standing order
                let mut best: Option<(i32, u16, usize)> = None;
                for &g in s.d().recipes {
                    if g == p || !feasible(b, s.d(), g) {
                        continue;
                    }
                    for (k, (r, prio, wsi)) in b.open_demand.iter().enumerate() {
                        if claimed[k] || *wsi == si || !r.could(g) {
                            continue;
                        }
                        if best.map_or(true, |(bp, _, _)| *prio > bp) {
                            best = Some((*prio, g, k));
                        }
                    }
                }
                let pin_wanted = b.open_demand.iter().any(|(r, _, wsi)| *wsi != si && r.could(p));
                if let (Some((_, g, k)), false) = (best, pin_wanted) {
                    claimed[k] = true;
                    if w.sites[si].current != Some(g) {
                        w.sites[si].current = Some(g);
                        w.sites[si].hopper = vec![None; GOODS[g as usize].ins.len()];
                        w.sites[si].idle = 0;
                    }
                    continue;
                }
                let unwanted = counts.get(&p).copied().unwrap_or(0) >= KEEP && !b.demand.iter().any(|(r, _, _)| r.could(p));
                // an input of the pin nothing else can supply: make that here first
                // (and that input's own input, down the chain, as far as it goes)
                let mut make = p;
                for _ in 0..4 {
                    let need = GOODS[make as usize].ins.iter().find(|r| !supplied(w, si, r)).copied();
                    let alt = need.and_then(|r| s.d().recipes.iter().copied().find(|g2| *g2 != make && *g2 != p && econ::could_match(*g2, r) && feasible(b, s.d(), *g2)));
                    match alt {
                        Some(g2) => make = g2,
                        None => break,
                    }
                }
                let next = if unwanted { None } else { Some(make) };
                if w.sites[si].current != next {
                    w.sites[si].current = next;
                    w.sites[si].idle = 0;
                    if let Some(g) = next {
                        w.sites[si].hopper = vec![None; GOODS[g as usize].ins.len()];
                    }
                }
            }
            continue;
        }
        if busy {
            continue;
        }
        let cur = s.current;
        // a recipe whose inputs haven't come for a long while is given up for a time
        if let Some(g) = cur {
            let gd = &GOODS[g as usize];
            let missing_only_here = gd.ins.iter().enumerate().any(|(k, r)| {
                s.hopper.get(k).map_or(true, |h| h.is_none()) && !others_can(w, b, si, r)
            });
            if missing_only_here {
                // make the missing input here first: switch to it, handing back what's loaded
                let need = gd.ins.iter().enumerate().find(|(k, r)| s.hopper.get(*k).map_or(true, |h| h.is_none()) && !others_can(w, b, si, r)).map(|(_, r)| *r);
                let alt = need.and_then(|r| s.d().recipes.iter().copied().find(|g2| *g2 != g && econ::could_match(*g2, r) && feasible(b, s.d(), *g2)));
                let back: Vec<Item> = w.sites[si].hopper.iter_mut().filter_map(|h| h.take()).collect();
                let s = &mut w.sites[si];
                for it in back {
                    s.pending.push_back(it);
                }
                match alt {
                    Some(g2) => {
                        s.current = Some(g2);
                        s.hopper = vec![None; GOODS[g2 as usize].ins.len()];
                    }
                    None => {
                        s.skip = g;
                        s.skip_until = w.t + 2700;
                        s.current = None;
                    }
                }
                s.idle = 0;
                continue;
            }
            if s.idle > 6000 && w.t > s.skip_until {
                let s = &mut w.sites[si];
                s.skip = g;
                s.skip_until = w.t + 2700;
                s.current = None;
                s.idle = 0;
                continue;
            }
        }
        // keep making it while there's more demand for it than there's supply about
        let still = cur.map_or(false, |g| {
            let want = b.demand.iter().filter(|(r, _, wsi)| *wsi != si && r.could(g)).count();
            let supply = counts.get(&g).copied().unwrap_or(0) + w.sites.iter().map(|o| o.pending.iter().filter(|i| i.g == g).count()).sum::<usize>();
            want > supply
        });
        if still {
            continue;
        }
        // the most wanted recipe this workshop can make, that isn't its own input
        let mut best: Option<(i32, u16, usize)> = None;
        for &g in s.d().recipes {
            if !feasible(b, s.d(), g) || (g == s.skip && w.t < s.skip_until) {
                continue;
            }
            // inputs already lying about make a recipe readier
            let ready = GOODS[g as usize].ins.iter().filter(|r| have.iter().any(|h| econ::could_match(*h, r))).count() as i32;
            for (k, (r, prio, wsi)) in b.open_demand.iter().enumerate() {
                if claimed[k] || *wsi == si || !r.could(g) {
                    continue;
                }
                // prefer simpler recipes when tied, so the bootstrap finds its feet
                let score = prio * 10 - GOODS[g as usize].ins.len() as i32 * 2 + ready * 3;
                if best.map_or(true, |(bs, _, _)| score > bs) {
                    best = Some((score, g, k));
                }
            }
        }
        match best {
            Some((_, g, k)) => {
                claimed[k] = true;
                let s = &mut w.sites[si];
                if s.current != Some(g) {
                    s.idle = 0;
                }
                s.current = Some(g);
                s.hopper = vec![None; GOODS[g as usize].ins.len()];
            }
            None => {
                w.sites[si].current = None;
            }
        }
    }
}

/// A gather job for `req`: the nearest ripe plant or spot growing a matching good, with the tools
/// it needs. Err(tool req) when a tool is missing everywhere.
fn find_gather(w: &World, b: &Board, req: Req, near: (i32, i32)) -> Option<Result<(JobKind, u16), Req>> {
    let mut best: Option<(i32, JobKind, u16)> = None;
    let taken_wild: HashSet<usize> = b
        .jobs
        .iter()
        .filter_map(|j| if let JobKind::Gather { wild: Some(wi), .. } = j.kind { Some(wi) } else { None })
        .collect();
    let taken_plant: HashSet<(usize, usize)> = b
        .jobs
        .iter()
        .filter_map(|j| if let JobKind::Gather { field: Some(p), .. } = j.kind { Some(p) } else { None })
        .collect();
    for (wi, wl) in w.land.wilds.iter().enumerate() {
        if wl.x < 0 || !req.could(wl.g) || taken_wild.contains(&wi) || wl.worker != 0 || !wild_is_ripe(w, wi) || !w.reachable(wl.x, wl.y) {
            continue;
        }
        let d = dist((wl.x, wl.y), near);
        if best.as_ref().map_or(true, |(bd, _, _)| d < *bd) {
            best = Some((d, JobKind::Gather { wild: Some(wi), field: None, g: wl.g, tools: vec![] }, wl.g));
        }
    }
    for (si, s) in w.sites.iter().enumerate() {
        if s.dead || !s.built || s.d().kind != SiteKind::Field || s.crop == NO_GOOD || !req.could(s.crop) {
            continue;
        }
        let ripe = GOODS[s.crop as usize].time;
        for (k, p) in s.plants.iter().enumerate() {
            if p.growth >= ripe && p.pending == 0 && p.worker == 0 && !taken_plant.contains(&(si, k)) {
                let (px, py) = (s.x + k as i32 % s.d().w, s.y + k as i32 / s.d().w);
                let d = dist((px, py), near) - 6; // fields are meant for this: prefer them
                if best.as_ref().map_or(true, |(bd, _, _)| d < *bd) {
                    best = Some((d, JobKind::Gather { wild: None, field: Some((si, k)), g: s.crop, tools: vec![] }, s.crop));
                }
            }
        }
    }
    let (_, mut kind, g) = best?;
    // tools in hand (a planted field keeps its own in its shed)
    let gd = &GOODS[g as usize];
    let in_field = matches!(kind, JobKind::Gather { field: Some(_), .. });
    if !gd.tools.is_empty() && !in_field {
        // a tool for each need must exist somewhere: lying about, in a bin, or in a hand
        for req in gd.tools {
            let exists = w.ground.iter().flatten().any(|it| it.matches(req) && it.dur > 0.0)
                || w.sites.iter().any(|s| !s.dead && s.d().kind == SiteKind::Store && s.store.iter().any(|it| it.matches(req) && it.dur > 0.0))
                || w.folk.iter().any(|f| !f.gone && f.hands.iter().any(|h| h.matches(req) && h.dur > 0.0));
            if !exists {
                return Some(Err(Req::Tags(req)));
            }
        }
    }
    let _ = &mut kind;
    Some(Ok((kind, g)))
}

// ---- folk ---------------------------------------------------------------------------------------

pub fn crafter(f: &Folk) -> Crafter<'_> {
    let kd = kind_def(f.kind);
    let fire = false;
    let _ = fire;
    Crafter {
        stats: f.stats,
        skills: &f.skills,
        time_knack: if kd.ability == Ability::QuickHands { 0.85 } else { 1.0 },
        forget_knack: if kd.ability == Ability::LongMemory { 0.5 } else { 1.0 },
        scrounge: kd.ability == Ability::Scrounger,
    }
}

fn capacity(f: &Folk) -> f32 {
    let kd = kind_def(f.kind);
    let knack = if kd.ability == Ability::StrongBack { 1.5 } else { 1.0 };
    econ::move_capacity(f.stats, f.skills.applied(skill("hauling")), knack)
}

fn pull_ticks(f: &Folk) -> u32 {
    if kind_def(f.kind).ability == Ability::Shoulder {
        10
    } else {
        30
    }
}

/// How much this folk wants this job (higher is better).
fn job_score(w: &World, f: &Folk, j: &Job, pos: (i32, i32)) -> i32 {
    let kd = kind_def(f.kind);
    let likes = kd.likes.iter().any(|l| skill(l) == j.skill);
    let sk = f.skills.applied(j.skill);
    let at = job_place(w, j);
    let d = dist(pos, at);
    let mut s = j.prio * 4 - d * 2 + (sk * 60.0) as i32 + if likes { 25 } else { 0 };
    if let JobKind::Guard { .. } = j.kind {
        if kd.ability != Ability::Watchful {
            return i32::MIN;
        }
        s += 40;
    }
    if let JobKind::Gather { g, field: None, .. } = j.kind {
        let held = GOODS[g as usize].tools.iter().filter(|r| f.hands.iter().any(|h| h.matches(r) && h.dur > 0.0)).count() as i32;
        s += held * 40;
    }
    // heavy hauls are for the strong
    if let JobKind::Haul { item, from, .. } = j.kind {
        if let Some(it) = item_ref(w, item, from) {
            let cap = capacity(f);
            if it.weight > cap * 2.0 {
                s -= 30;
            }
        }
    }
    s
}

fn job_place(w: &World, j: &Job) -> (i32, i32) {
    match &j.kind {
        JobKind::Haul { from, .. } | JobKind::Tool { from, .. } => match from {
            Src::Ground(x, y) => (*x, *y),
            Src::Bin(si) => site_pad(w, *si),
        },
        JobKind::Gather { wild: Some(wi), .. } => (w.land.wilds[*wi].x, w.land.wilds[*wi].y),
        JobKind::Gather { field: Some((si, _)), .. } => (w.sites[*si].x, w.sites[*si].y),
        JobKind::Gather { .. } => (0, 0),
        JobKind::Craft { site } | JobKind::Build { site } | JobKind::Guard { site } => site_pad(w, *site),
    }
}

/// Stand still for `n` ticks, drawn where it stands (not re-playing its last step).
fn hold(f: &mut Folk, n: u32) {
    f.fx = f.x;
    f.fy = f.y;
    f.anim = n;
    f.anim_total = n;
}

fn set_bubble(f: &mut Folk, b: Bubble, t: u32) {
    f.bubble = b;
    f.bubble_t = t;
}

/// Start moving one tile (walking).
fn step_to(w: &mut World, i: usize, x: i32, y: i32) -> bool {
    if !w.stand_ok(x, y) || w.ground[idx(x, y)].is_some() {
        return false;
    }
    let ticks = crate::plan::Grid::walk_ticks(w, x, y);
    let f = &mut w.folk[i];
    let dx = x - f.x;
    let dy = y - f.y;
    f.face = DIRS.iter().position(|d| *d == (dx.signum(), dy.signum())).unwrap_or(f.face);
    f.fx = f.x;
    f.fy = f.y;
    f.x = x;
    f.y = y;
    f.anim = ticks;
    f.anim_total = ticks;
    f.pose = Pose::Walk;
    true
}

/// A creature standing still at (x, y) steps to a free tile beside it (not onto `avoid`).
fn nudge(w: &mut World, x: i32, y: i32, avoid: (i32, i32)) {
    let Some(k) = w.folk.iter().position(|f| !f.gone && f.x == x && f.y == y && f.anim == 0) else { return };
    let opts: Vec<(i32, i32)> = around(x, y)
        .filter(|&(a, b)| (a, b) != avoid && w.stand_ok(a, b) && w.ground[idx(a, b)].is_none() && !w.folk_at(a, b))
        .collect();
    let best = opts.iter().copied().find(|&(a, b)| w.role_at(a, b) == Role::None).or(opts.first().copied());
    if let Some((a, b)) = best {
        step_to(w, k, a, b);
    }
}

/// Push (or pull) the good at the folk's front one tile.
fn shove(w: &mut World, i: usize, m: Move) -> Result<(), bool> {
    let (fx, fy) = (w.folk[i].x, w.folk[i].y);
    if (fx, fy) != m.stand {
        return Err(false);
    }
    let d = DIRS[m.dir];
    let (bx, by) = if m.pull { (fx - d.0, fy - d.1) } else { (fx + d.0, fy + d.1) };
    let (nx, ny) = (bx + d.0, by + d.1);
    if !inside(nx, ny) || w.ground[idx(bx, by)].is_none() {
        return Err(false);
    }
    // where the pusher goes
    let (px, py) = if m.pull { (fx + d.0, fy + d.1) } else { (bx, by) };
    if m.pull && (!w.stand_ok(px, py) || w.ground[idx(px, py)].is_some() || w.folk_at(px, py)) {
        return Err(true);
    }
    // anyone standing where the good or the puller must go steps aside ("after you")
    if w.folk_at(nx, ny) {
        nudge(w, nx, ny, (fx, fy));
    }
    if m.pull && w.folk_at(px, py) {
        nudge(w, px, py, (fx, fy));
    }
    // the tile beyond: a pad absorbs a good its site wants; otherwise it must be free floor
    let into_site = w.site_of(nx, ny).filter(|_| matches!(w.role_at(nx, ny), Role::In));
    let free = w.floor_ok(nx, ny) && w.ground[idx(nx, ny)].is_none() && (!w.folk_at(nx, ny) || (m.pull && (nx, ny) == (fx, fy)));
    if !free {
        return Err(true);
    }
    let it = w.ground[idx(bx, by)].take().unwrap();
    let weight = it.weight;
    let cap = capacity(&w.folk[i]);
    let ticks = if m.pull { pull_ticks(&w.folk[i]) } else { econ::push_ticks(weight, cap) };
    let ticks = ticks * if w.flood[idx(nx, ny)] { 2 } else { 1 };
    w.ground[idx(nx, ny)] = Some(it);
    w.slides.push(Slide { x: nx, y: ny, fx: bx, fy: by, left: ticks, total: ticks });
    let _ = into_site;
    let f = &mut w.folk[i];
    f.fx = f.x;
    f.fy = f.y;
    f.x = px;
    f.y = py;
    f.face = if m.pull { opp(m.dir) } else { m.dir };
    f.anim = ticks;
    f.anim_total = ticks;
    f.pose = if m.pull { Pose::Pull } else { Pose::Push };
    let snapshot = f.skills.clone();
    let c = Crafter { stats: f.stats, skills: &snapshot, time_knack: 1.0, forget_knack: 1.0, scrounge: false };
    econ::practice_haul(ticks, &c, &mut f.skills);
    w.stats.pushes += 1;
    if w.t % 3 == 0 {
        w.fx.push(Fx { x: bx * 12 + 6, y: by * 12 + 10, t: 0, kind: FxKind::Dust });
    }
    w.sfx |= sfx::PUSH;
    Ok(())
}

/// Folk step: needs first (sleep, food), then the job.
fn folk_tick(w: &mut World, b: &mut Board, i: usize) {
    if w.folk[i].gone {
        return;
    }
    if w.folk[i].bubble_t > 0 {
        w.folk[i].bubble_t -= 1;
        if w.folk[i].bubble_t == 0 {
            w.folk[i].bubble = Bubble::None;
        }
    }
    if w.folk[i].anim > 0 {
        w.folk[i].anim -= 1;
        return;
    }
    {
        let f = &mut w.folk[i];
        f.fx = f.x;
        f.fy = f.y;
        f.cooldown = f.cooldown.saturating_sub(1);
    }
    if w.folk[i].carry.is_some() && w.folk[i].job == 0 {
        let it = w.folk[i].carry.take().unwrap();
        let (x, y) = (w.folk[i].x, w.folk[i].y);
        w.set_down(x, y, it);
    }
    if w.folk[i].leaving {
        leave_step(w, b, i);
        return;
    }
    // night: go home and sleep
    if w.is_night() {
        if !w.folk[i].asleep {
            let job = w.folk[i].job;
            let busy_at_door = job != 0 && b.job(job).map_or(false, |j| matches!(j.kind, JobKind::Craft { .. } | JobKind::Build { .. }) && b.phase.get(&job).map_or(false, |p| p.stage >= 2));
            if job != 0 && !busy_at_door {
                b.drop_job(w, job);
            }
            if !busy_at_door {
                go_sleep(w, b, i);
                return;
            }
        } else {
            return;
        }
    } else if w.folk[i].asleep {
        w.folk[i].asleep = false;
        w.folk[i].pose = Pose::Stand;
    }
    // hungry: drop what it's doing (unless at work in a building) and eat at the granary
    if w.folk[i].fed < 0 && w.folk[i].job != 0 && w.t % 30 == 0 {
        let job = w.folk[i].job;
        let at_work = b.job(job).map_or(false, |j| matches!(j.kind, JobKind::Craft { .. } | JobKind::Build { .. } | JobKind::Gather { .. })) && b.phase.get(&job).map_or(false, |p| p.stage >= 2);
        let food = w.sites.iter().any(|s| !s.dead && s.built && s.d().accepts == "food" && !s.store.is_empty());
        if !at_work && food {
            if let Some(j) = b.jobs.iter_mut().find(|j| j.id == job) {
                j.who = 0;
            }
            if let Some((t, _)) = b.phase.get(&job).and_then(|p| p.tool_item) {
                b.reserved.remove(&t);
            }
            b.phase.remove(&job);
            w.folk[i].job = 0;
        }
    }
    if w.folk[i].fed < 0 && w.folk[i].job == 0 {
        if go_eat(w, b, i) {
            return;
        }
    }
    if w.folk[i].job == 0 {
        if w.folk[i].steps.is_empty() {
            pick_job(w, b, i);
        }
        if w.folk[i].job == 0 {
            idle_step(w, b, i);
            return;
        }
    }
    run_job(w, b, i);
}

fn idle_step(w: &mut World, b: &mut Board, i: usize) {
    w.folk[i].idle_t += 1;
    if let Some(s) = w.folk[i].steps.front_mut() {
        if let Step::Walk(p) = s {
            if let Some(&(x, y)) = p.first() {
                p.remove(0);
                if p.is_empty() {
                    w.folk[i].steps.pop_front();
                }
                if !step_to(w, i, x, y) {
                    w.folk[i].steps.clear();
                }
                return;
            }
        }
        w.folk[i].steps.pop_front();
        return;
    }
    w.folk[i].pose = Pose::Stand;
    // tools it isn't using go down, for the bins and the workshops that want them
    if w.folk[i].idle_t > 45 && !w.folk[i].hands.is_empty() {
        let t = w.folk[i].hands.remove(0);
        let (x, y) = (w.folk[i].x, w.folk[i].y);
        if !w.set_down(x, y, t.clone()) {
            w.folk[i].hands.push(t);
        }
        return;
    }
    // stand aside if on a pad or mat or door, so goods can come and go
    let (x, y, fid) = (w.folk[i].x, w.folk[i].y, w.folk[i].id);
    let _ = fid;
    if w.role_at(x, y) != Role::None {
        let mut opts: Vec<(i32, i32)> = around(x, y).filter(|(a, c)| w.stand_ok(*a, *c) && w.ground[idx(*a, *c)].is_none() && w.role_at(*a, *c) == Role::None).collect();
        if !opts.is_empty() {
            let k = w.rng.below(opts.len() as u32) as usize;
            let (a, c) = opts.swap_remove(k);
            step_to(w, i, a, c);
            return;
        }
    }
    let _ = b;
    if w.folk[i].idle_t > 60 && w.folk[i].bubble == Bubble::None && w.t % 120 == 0 {
        // nothing to do: it shows what the town lacks, if anything
        if let Some((r, _, _)) = b.demand.first() {
            let g = r.icon_good();
            if g != NO_GOOD {
                set_bubble(&mut w.folk[i], Bubble::Wants(g), 40);
            }
        }
    }
}

fn pick_job(w: &mut World, b: &mut Board, i: usize) {
    if w.t % 3 != (w.folk[i].id % 3) || w.folk[i].cooldown > 0 {
        return;
    }
    let pos = (w.folk[i].x, w.folk[i].y);
    let f = &w.folk[i];
    let mut best: Option<(i32, usize)> = None;
    for (k, j) in b.jobs.iter().enumerate() {
        if j.who != 0 || j.id == f.last_failed {
            continue;
        }
        let s = job_score(w, f, j, pos);
        if s == i32::MIN {
            continue;
        }
        if best.map_or(true, |(bs, _)| s > bs) {
            best = Some((s, k));
        }
    }
    if let Some((_, k)) = best {
        let id = b.jobs[k].id;
        b.jobs[k].who = w.folk[i].id;
        w.folk[i].job = id;
        w.folk[i].idle_t = 0;
        w.folk[i].steps.clear();
        b.phase.insert(id, Phase::default());
    }
}

fn finish_job(w: &mut World, b: &mut Board, i: usize) {
    let id = w.folk[i].job;
    if let Some(k) = b.jobs.iter().position(|j| j.id == id) {
        let j = b.jobs.remove(k);
        b.release(&j);
    }
    w.folk[i].job = 0;
    w.folk[i].pose = Pose::Stand;
}

/// The job can't be done at all any more (its good is gone, its plant was taken): drop it from the
/// board rather than hand it on.
fn abandon(w: &mut World, b: &mut Board, i: usize) {
    let id = w.folk[i].job;
    b.drop_job(w, id);
    w.folk[i].job = 0;
    w.folk[i].pose = Pose::Stand;
}

#[track_caller]
fn fail_job(w: &mut World, b: &mut Board, i: usize, stuck: bool) {
    let id = w.folk[i].job;
    if std::env::var("MW_TRACE").is_ok() {
        eprintln!("  from line {}", std::panic::Location::caller().line());
        let j = b.job(id).map(|j| format!("{:?}", j.kind)).unwrap_or_default();
        let st = b.phase.get(&id).map(|p| (p.stage, p.replans, p.stale)).unwrap_or_default();
        eprintln!("t{} fail folk{} at ({},{}) stuck {} phase {:?} hands {:?} job {}", w.t, w.folk[i].id, w.folk[i].x, w.folk[i].y, stuck, st, w.folk[i].hands.iter().map(|h| GOODS[h.g as usize].id).collect::<Vec<_>>(), j.chars().take(160).collect::<String>());
    }
    if stuck {
        set_bubble(&mut w.folk[i], Bubble::Stuck, 45);
        w.sfx |= sfx::BLOCKED;
    }
    // the job goes back on the board for someone else (or later), unless it keeps failing
    let mut gone = false;
    if let Some(j) = b.jobs.iter_mut().find(|j| j.id == id) {
        j.who = 0;
        j.t = w.t;
        j.prio -= 3;
        gone = j.prio < -10;
    }
    if let Some((t, _)) = b.phase.get(&id).and_then(|p| p.tool_item) {
        b.reserved.remove(&t);
    }
    b.phase.remove(&id);
    if gone {
        b.drop_job(w, id);
    }
    w.folk[i].job = 0;
    w.folk[i].pose = Pose::Stand;
    w.folk[i].cooldown = 45;
    w.folk[i].last_failed = id;
}

/// Walk one step along the phase's path toward `goal` (re-planning as needed). Returns true when
/// standing where `goal` holds.
fn walk_toward(w: &mut World, b: &mut Board, i: usize, key: (i32, i32), goal: &dyn Fn(i32, i32) -> bool) -> Option<bool> {
    let (x, y) = (w.folk[i].x, w.folk[i].y);
    if goal(x, y) {
        return Some(true);
    }
    let id = w.folk[i].job;
    let ph = b.phase.entry(id).or_default();
    if ph.target != key {
        ph.path.clear();
        ph.target = key;
    }
    ph.stale += 1;
    if ph.stale > 2500 {
        return None;
    }
    if ph.path.is_empty() {
        let path = b.planner.walk(w, (x, y), goal, None, 20_000)?;
        let ph = b.phase.entry(id).or_default();
        ph.path = path.into();
        if ph.path.is_empty() {
            return Some(true);
        }
    }
    let ph = b.phase.get_mut(&id).unwrap();
    let (nx, ny) = *ph.path.front().unwrap();
    if w.ground[idx(nx, ny)].is_some() || !w.stand_ok(nx, ny) {
        ph.path.clear();
        ph.replans += 1;
        if ph.replans > 30 {
            return None;
        }
        return Some(false);
    }
    ph.path.pop_front();
    step_to(w, i, nx, ny);
    Some(false)
}

/// Fetch an item to the ground (from a bin: ask the bin to set it out on its chute). Returns its
/// tile once it lies on the ground.
fn fetch(w: &mut World, b: &mut Board, i: usize, item: u32, from: Src) -> Option<Option<(i32, i32)>> {
    match from {
        Src::Ground(x, y) => {
            if w.item(x, y).map_or(false, |it| it.id == item) {
                return Some(Some((x, y)));
            }
            // it may have been moved a little: look nearby
            for r in 0..3 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if w.item(x + dx, y + dy).map_or(false, |it| it.id == item) {
                            return Some(Some((x + dx, y + dy)));
                        }
                    }
                }
            }
            None
        }
        Src::Bin(si) => {
            let s = &w.sites[si];
            let (ox, oy) = site_tiles(s.d(), s.x, s.y).out.unwrap();
            if w.item(ox, oy).map_or(false, |it| it.id == item) {
                // now it lies on the chute: the job's source becomes the ground
                let id = w.folk[i].job;
                if let Some(j) = b.jobs.iter_mut().find(|j| j.id == id) {
                    match &mut j.kind {
                        JobKind::Haul { from, .. } | JobKind::Tool { from, .. } => *from = Src::Ground(ox, oy),
                        JobKind::Gather { tools, .. } => {
                            for t in tools.iter_mut() {
                                if t.0 == item {
                                    t.1 = Src::Ground(ox, oy);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                return Some(Some((ox, oy)));
            }
            if !s.store.iter().any(|it| it.id == item) && !s.outq.contains(&item) {
                return None;
            }
            if !s.outq.contains(&item) {
                w.sites[si].outq.push_back(item);
            }
            Some(None)
        }
    }
}

fn run_job(w: &mut World, b: &mut Board, i: usize) {
    let id = w.folk[i].job;
    let Some(job) = b.job(id).cloned() else {
        w.folk[i].job = 0;
        return;
    };
    match job.kind {
        JobKind::Haul { item, from, site } => haul(w, b, i, item, from, site),
        JobKind::Tool { item, from, site } => carry_tool(w, b, i, item, from, Some(site)),
        JobKind::Gather { wild, field, g, tools } => gather(w, b, i, wild, field, g, &tools),
        JobKind::Craft { site } => craft(w, b, i, site),
        JobKind::Build { site } => build(w, b, i, site),
        JobKind::Guard { site } => guard(w, b, i, site),
    }
}

fn haul(w: &mut World, b: &mut Board, i: usize, item: u32, from: Src, site: usize) {
    let id = w.folk[i].job;
    if b.phase.get(&id).map_or(false, |p| p.stage == 5) {
        return carry(w, b, i, item, site);
    }
    let at = match fetch(w, b, i, item, from) {
        None => return abandon(w, b, i),
        Some(None) => {
            // walk to the bin's chute and wait for the good
            let s = &w.sites[match from { Src::Bin(s) => s, _ => unreachable!() }];
            let (ox, oy) = site_tiles(s.d(), s.x, s.y).out.unwrap();
            match walk_toward(w, b, i, (ox, oy), &|x, y| dist((x, y), (ox, oy)) == 1) {
                None => fail_job(w, b, i, true),
                _ => {
                    if w.folk[i].x == ox && w.folk[i].y == oy {
                        // don't stand on the chute
                        let n: Vec<(i32, i32)> = around(ox, oy).filter(|(a, c)| w.stand_ok(*a, *c) && w.ground[idx(*a, *c)].is_none()).collect();
                        if let Some(&(a, c)) = n.first() {
                            step_to(w, i, a, c);
                        }
                    }
                }
            }
            return;
        }
        Some(Some(t)) => t,
    };
    let goal = site_pad(w, site);
    if at == goal {
        // arrived: the pad takes it if the site still wants it
        let it = w.ground[idx(at.0, at.1)].take().unwrap();
        match w.absorb(site, it) {
            Ok(()) => {
                w.folk[i].cheer = 6;
                if w.sites[site].d().kind == SiteKind::Drop && w.sites[site].d().accepts == "any" {
                    w.stats.sold += 1;
                }
            }
            Err(it) => {
                w.ground[idx(at.0, at.1)] = Some(it);
            }
        }
        return finish_job(w, b, i);
    }
    // plan the pushes if there's no plan, or the good isn't where the plan expects
    let need_plan = {
        let ph = b.phase.entry(id).or_default();
        ph.moves.is_empty() || ph.item_at != Some(at)
    };
    if need_plan {
        let cap = capacity(&w.folk[i]);
        let weight = w.item(at.0, at.1).map_or(50.0, |it| it.weight);
        let push = econ::push_ticks(weight, cap);
        let me = (w.folk[i].x, w.folk[i].y);
        let pull = Some(pull_ticks(&w.folk[i]));
        let moves = b.planner.push(w, me, at, goal, push, pull, 20_000);
        let ph = b.phase.entry(id).or_default();
        match moves {
            Some(m) => {
                ph.moves = m.into();
                ph.item_at = Some(at);
                ph.path.clear();
            }
            None => {
                ph.replans += 1;
                if ph.replans >= 2 {
                    // no push or pull can move it there: heave it onto a back and carry it, slowly
                    ph.stage = 5;
                    ph.path.clear();
                    ph.item_at = Some(at);
                    set_bubble(&mut w.folk[i], Bubble::Stuck, 20);
                }
                hold(&mut w.folk[i], 4);
                return;
            }
        }
    }
    let mv = *b.phase.get(&id).unwrap().moves.front().unwrap();
    let me = (w.folk[i].x, w.folk[i].y);
    if me != mv.stand {
        // walk to where the push starts (not through the good)
        let stand = mv.stand;
        match walk_toward(w, b, i, stand, &|x, y| (x, y) == stand) {
            None => {
                let ph = b.phase.get_mut(&id).unwrap();
                ph.moves.clear();
                ph.replans += 1;
                if ph.replans > 6 {
                    fail_job(w, b, i, true);
                }
            }
            Some(_) => {}
        }
        return;
    }
    match shove(w, i, mv) {
        Ok(()) => {
            let d = DIRS[mv.dir];
            let ph = b.phase.get_mut(&id).unwrap();
            ph.stale = 0;
            ph.moves.pop_front();
            let (ax, ay) = ph.item_at.unwrap();
            ph.item_at = Some((ax + d.0, ay + d.1));
            // a good arriving on its pad
            let (nx, ny) = (ax + d.0, ay + d.1);
            if (nx, ny) == goal {
                ph.moves.clear();
            }
            if let JobKind::Haul { from, .. } = &mut b.jobs.iter_mut().find(|j| j.id == id).unwrap().kind {
                *from = Src::Ground(nx, ny);
            }
        }
        Err(true) => {
            // blocked by someone standing there, or a good dropped in the way
            let ph = b.phase.get_mut(&id).unwrap();
            ph.wait += 1;
            if ph.wait > 20 {
                ph.wait = 0;
                ph.moves.clear();
                ph.replans += 1;
                if ph.replans > 8 {
                    fail_job(w, b, i, true);
                }
            }
            hold(&mut w.folk[i], 2);
            w.folk[i].pose = Pose::Stand;
        }
        Err(false) => {
            let ph = b.phase.get_mut(&id).unwrap();
            ph.moves.clear();
        }
    }
}

/// Carry a good that can't be pushed: walk beside it, heave it up, walk beside the pad, set it on.
fn carry(w: &mut World, b: &mut Board, i: usize, item: u32, site: usize) {
    let id = w.folk[i].job;
    let pad = site_pad(w, site);
    if w.folk[i].carry.is_none() {
        let at = b.phase.get(&id).and_then(|p| p.item_at).unwrap_or(pad);
        let here = w.item(at.0, at.1).map_or(false, |it| it.id == item);
        if !here {
            return abandon(w, b, i);
        }
        match walk_toward(w, b, i, at, &|x, y| dist((x, y), at) == 1) {
            None => return fail_job(w, b, i, true),
            Some(false) => return,
            Some(true) => {
                let it = w.ground[idx(at.0, at.1)].take().unwrap();
                w.folk[i].carry = Some(it);
                hold(&mut w.folk[i], 10);
                w.folk[i].pose = Pose::Work;
                if let Some(p) = b.phase.get_mut(&id) {
                    p.path.clear();
                }
                return;
            }
        }
    }
    // walking with a load is slow
    let small = w.sites[site].d().w == 1 && w.sites[site].d().h == 1;
    match walk_toward(w, b, i, pad, &|x, y| dist((x, y), pad) == 1 && (!small || true)) {
        None => {
            let it = w.folk[i].carry.take().unwrap();
            let (x, y) = (w.folk[i].x, w.folk[i].y);
            w.set_down(x, y, it);
            fail_job(w, b, i, true)
        }
        Some(false) => {
            w.folk[i].anim = w.folk[i].anim * 3 + 2;
            w.folk[i].anim_total = w.folk[i].anim;
        }
        Some(true) => {
            if w.ground[idx(pad.0, pad.1)].is_some() || w.folk_at(pad.0, pad.1) {
                hold(&mut w.folk[i], 6);
                if let Some(p) = b.phase.get_mut(&id) {
                    p.wait += 1;
                    if p.wait > 60 {
                        let it = w.folk[i].carry.take().unwrap();
                        let (x, y) = (w.folk[i].x, w.folk[i].y);
                        w.set_down(x, y, it);
                        return fail_job(w, b, i, true);
                    }
                }
                return;
            }
            let it = w.folk[i].carry.take().unwrap();
            match w.absorb(site, it) {
                Ok(()) => w.folk[i].cheer = 6,
                Err(it) => w.ground[idx(pad.0, pad.1)] = Some(it),
            }
            w.sfx |= sfx::PUSH;
            finish_job(w, b, i);
        }
    }
}

/// Pick up a tool (from the ground beside it) into a hand; then, if `site`, carry it to the
/// site's door and hang it there.
fn carry_tool(w: &mut World, b: &mut Board, i: usize, item: u32, from: Src, site: Option<usize>) {
    let holding = w.folk[i].hands.iter().any(|h| h.id == item);
    if !holding {
        let at = match fetch(w, b, i, item, from) {
            None => return fail_job(w, b, i, false),
            Some(None) => {
                let s = &w.sites[match from { Src::Bin(s) => s, _ => unreachable!() }];
                let (ox, oy) = site_tiles(s.d(), s.x, s.y).out.unwrap();
                if walk_toward(w, b, i, (ox, oy), &|x, y| dist((x, y), (ox, oy)) == 1).is_none() {
                    fail_job(w, b, i, true);
                }
                return;
            }
            Some(Some(t)) => t,
        };
        match walk_toward(w, b, i, at, &|x, y| dist((x, y), at) == 1) {
            None => return fail_job(w, b, i, true),
            Some(false) => return,
            Some(true) => {
                let hands = kind_def(w.folk[i].kind).hands as usize;
                if w.folk[i].hands.len() >= hands {
                    // set one down to free a hand
                    let old = w.folk[i].hands.remove(0);
                    let (x, y) = (w.folk[i].x, w.folk[i].y);
                    w.set_down(x, y, old);
                }
                let it = w.ground[idx(at.0, at.1)].take().unwrap();
                w.folk[i].hands.push(it);
                hold(&mut w.folk[i], 4);
                w.folk[i].pose = Pose::Work;
                return;
            }
        }
    }
    let Some(si) = site else { return };
    let door = site_tiles(w.sites[si].d(), w.sites[si].x, w.sites[si].y).door.unwrap_or(site_pad(w, si));
    match walk_toward(w, b, i, door, &|x, y| (x, y) == door) {
        None => fail_job(w, b, i, true),
        Some(false) => {}
        Some(true) => {
            let k = w.folk[i].hands.iter().position(|h| h.id == item).unwrap();
            let it = w.folk[i].hands.remove(k);
            if w.tool_wanted(si, &it) {
                w.sites[si].tools.push(it);
            } else {
                let (x, y) = (w.folk[i].x, w.folk[i].y);
                w.set_down(x, y, it);
            }
            finish_job(w, b, i);
        }
    }
}

fn gather(w: &mut World, b: &mut Board, i: usize, wild: Option<usize>, field: Option<(usize, usize)>, g: u16, tools: &[(u32, Src)]) {
    let id = w.folk[i].job;
    let gd = &GOODS[g as usize];
    // tools first: each tool group needs a hand holding a matching tool
    let missing: Vec<&'static [u16]> = if field.is_some() {
        vec![]
    } else {
        gd.tools.iter().copied().filter(|req| !w.folk[i].hands.iter().any(|h| h.matches(req) && h.dur > 0.0)).collect()
    };
    if !missing.is_empty() {
        // fetch the nearest free tool for the first missing need (reserving it for this job)
        let id = w.folk[i].job;
        let req = missing[0];
        let have = b.phase.get(&id).and_then(|p| p.tool_item);
        let pick = match have {
            Some(t) if b.reserved.contains(&t.0) => Some(t),
            _ => {
                let me = (w.folk[i].x, w.folk[i].y);
                let avail = available(w, b);
                let t = avail
                    .iter()
                    .filter(|a| item_ref(w, a.id, a.src).map_or(false, |it| it.matches(req) && it.dur > 0.0))
                    .min_by_key(|a| dist((a.x, a.y), me))
                    .map(|a| (a.id, a.src));
                if let Some(t) = t {
                    b.reserved.insert(t.0);
                    b.phase.entry(id).or_default().tool_item = Some(t);
                }
                t
            }
        };
        match pick {
            Some((tid, src)) => {
                let before = w.folk[i].hands.len();
                carry_tool(w, b, i, tid, src, None);
                if w.folk[i].hands.len() > before || w.folk[i].job == 0 {
                    b.reserved.remove(&tid);
                    if let Some(p) = b.phase.get_mut(&id) {
                        p.tool_item = None;
                    }
                }
                return;
            }
            None => {
                let _ = tools;
                return fail_job(w, b, i, false);
            }
        }
    }
    let spot = match (wild, field) {
        (Some(wi), _) => (w.land.wilds[wi].x, w.land.wilds[wi].y),
        (_, Some((si, k))) => {
            let s = &w.sites[si];
            (s.x + k as i32 % s.d().w, s.y + k as i32 / s.d().w)
        }
        _ => return fail_job(w, b, i, false),
    };
    let ph_stage = b.phase.get(&id).map_or(0, |p| p.stage);
    if ph_stage < 2 {
        // ripe still?
        let ok = match (wild, field) {
            (Some(wi), _) => wild_is_ripe(w, wi) && (w.land.wilds[wi].worker == 0 || w.land.wilds[wi].worker == w.folk[i].id),
            (_, Some((si, k))) => {
                let s = &w.sites[si];
                s.crop == g && s.plants[k].growth >= GOODS[g as usize].time && s.plants[k].pending == 0
            }
            _ => false,
        };
        if !ok {
            return abandon(w, b, i);
        }
        // stand on it (plants and spots don't block walking), or beside it if it can't be stood on
        let beside = !w.stand_ok(spot.0, spot.1);
        match walk_toward(w, b, i, spot, &|x, y| (x, y) == spot || (beside && dist((x, y), spot) == 1)) {
            None => return fail_job(w, b, i, true),
            Some(false) => return,
            Some(true) => {
                let c = crafter(&w.folk[i]);
                let mut t = econ::job_ticks(g, &c);
                if kind_def(w.folk[i].kind).ability == Ability::Climber && (gd.wild.starts_with("tree_") || gd.wild.starts_with("wild_") || field.is_some()) {
                    t /= 2;
                }
                let me = w.folk[i].id;
                match (wild, field) {
                    (Some(wi), _) => w.land.wilds[wi].worker = me,
                    (_, Some((si, k))) => w.sites[si].plants[k].worker = me,
                    _ => {}
                }
                let ph = b.phase.get_mut(&id).unwrap();
                ph.stage = 2;
                ph.wait = t.max(2);
                w.folk[i].pose = Pose::Work;
                return;
            }
        }
    }
    // working
    let ph = b.phase.get_mut(&id).unwrap();
    if ph.wait > 0 {
        ph.wait -= 1;
        w.folk[i].pose = Pose::Work;
        if ph.wait % 10 == 0 {
            w.sfx |= sfx::GATHER;
        }
        return;
    }
    // done: roll the yield
    let snapshot = w.folk[i].skills.clone();
    let c = Crafter { skills: &snapshot, ..crafter(&w.folk[i]) };
    let mut tool_uses = vec![];
    for (k, req) in gd.tools.iter().enumerate() {
        if field.is_some() {
            tool_uses.push(ToolUse { q: econ::LENT_TOOL_QUALITY, w: gd.tool_w.get(k).copied().unwrap_or(1) });
        } else if let Some(h) = w.folk[i].hands.iter().find(|h| h.matches(req)) {
            tool_uses.push(ToolUse { q: h.q, w: gd.tool_w.get(k).copied().unwrap_or(1) });
        }
    }
    let mut nid = w.next_id;
    let made = econ::produce(g, &[], &tool_uses, None, &c, w.folk[i].id, &mut w.rng, &mut nid);
    w.next_id = nid;
    let n = made.len() as u8;
    econ::learn(g, &c, &mut w.folk[i].skills);
    // tools wear
    let mut broke = vec![];
    for (k, req) in gd.tools.iter().enumerate() {
        if field.is_some() {
            break;
        }
        let wt = gd.tool_w.get(k).copied().unwrap_or(1) as f32;
        if let Some(h) = w.folk[i].hands.iter_mut().find(|h| h.matches(req)) {
            h.dur -= wt;
            if h.dur <= 0.0 {
                broke.push(h.id);
            }
        }
    }
    for bid in broke {
        if let Some(k) = w.folk[i].hands.iter().position(|h| h.id == bid) {
            let it = w.folk[i].hands.remove(k);
            let (x, y) = (w.folk[i].x, w.folk[i].y);
            w.news(NewsIcon::Broke, it.g, x, y, 0);
        }
    }
    match (wild, field) {
        (Some(wi), _) => {
            w.land.wilds[wi].pending = n;
        }
        (_, Some((si, k))) => {
            let s = &mut w.sites[si];
            s.plants[k].pending = n;
            s.plants[k].growth = 0;
            s.plants[k].worker = 0;
        }
        _ => {}
    }
    w.known[g as usize] = true;
    w.made[g as usize] += n as u32;
    w.stats.made += n as u32;
    w.fx.push(Fx { x: spot.0 * 12 + 1, y: spot.1 * 12 - 4, t: 0, kind: FxKind::Made(g) });
    w.sfx |= sfx::GATHER;
    // step off the spot so the goods can come out
    let (x, y) = (w.folk[i].x, w.folk[i].y);
    if let Some((a, c2)) = around(x, y).find(|(a, c2)| w.stand_ok(*a, *c2) && w.ground[idx(*a, *c2)].is_none() && w.role_at(*a, *c2) == Role::None) {
        step_to(w, i, a, c2);
    }
    finish_job(w, b, i);
}

fn door_of(w: &World, si: usize) -> (i32, i32) {
    let s = &w.sites[si];
    let d = s.d();
    if d.w == 1 && d.h == 1 && d.kind != SiteKind::Tower {
        return (s.x, s.y + 1);
    }
    site_tiles(d, s.x, s.y).door.unwrap_or((s.x, s.y + d.h))
}

fn craft(w: &mut World, b: &mut Board, i: usize, si: usize) {
    let id = w.folk[i].job;
    let stage = b.phase.get(&id).map_or(0, |p| p.stage);
    if stage < 2 {
        let Some(g) = w.sites[si].current else { return fail_job(w, b, i, false) };
        if !ready_to_craft(w, si, g) || w.sites[si].job.is_some() {
            return fail_job(w, b, i, false);
        }
        let door = door_of(w, si);
        match walk_toward(w, b, i, door, &|x, y| (x, y) == door) {
            None => return fail_job(w, b, i, true),
            Some(false) => return,
            Some(true) => {}
        }
        let c = crafter(&w.folk[i]);
        let mut t = econ::job_ticks(g, &c);
        if kind_def(w.folk[i].kind).ability == Ability::Fireborn && matches!(SKILLS[GOODS[g as usize].skill as usize], "firing" | "casting" | "blacksmithing" | "chemistry") {
            t = t * 7 / 10;
        }
        // a bullfrog's work song nearby
        let (x, y) = (w.folk[i].x, w.folk[i].y);
        if w.folk.iter().any(|o| !o.gone && o.id != w.folk[i].id && kind_def(o.kind).ability == Ability::WorkSong && dist((o.x, o.y), (x, y)) <= 4) {
            t = t * 9 / 10;
        }
        let me = w.folk[i].id;
        w.sites[si].job = Some(Work { who: me, left: t.max(1), total: t.max(1) });
        if w.sites[si].purse > 0 {
            let p = w.sites[si].purse;
            w.folk[i].earned += p as f32;
            w.sites[si].purse = 0;
        }
        b.phase.get_mut(&id).unwrap().stage = 2;
        w.folk[i].pose = Pose::Work;
        w.folk[i].face = 0;
        return;
    }
    // working
    let done = {
        let Some(job) = w.sites[si].job.as_mut() else { return fail_job(w, b, i, false) };
        job.left = job.left.saturating_sub(1);
        job.left == 0
    };
    w.folk[i].pose = Pose::Work;
    if !done {
        return;
    }
    finish_craft(w, si, i);
    finish_job(w, b, i);
}

fn finish_craft(w: &mut World, si: usize, i: usize) {
    let g = w.sites[si].current.unwrap();
    let gd = &GOODS[g as usize];
    let inputs: Vec<Item> = w.sites[si].hopper.iter_mut().filter_map(|h| h.take()).collect();
    let d = w.sites[si].d();
    // tools: lent ones at 0.5, hung ones at their quality
    let mut uses = vec![];
    let mut worn: Vec<(usize, f32)> = vec![];
    for (k, req) in gd.tools.iter().enumerate() {
        let wt = gd.tool_w.get(k).copied().unwrap_or(1);
        if let Some(ti) = w.sites[si].tools.iter().position(|t| t.matches(req) && t.dur > 0.0) {
            uses.push(ToolUse { q: w.sites[si].tools[ti].q, w: wt });
            worn.push((ti, wt as f32));
        } else {
            uses.push(ToolUse { q: econ::LENT_TOOL_QUALITY, w: wt });
        }
    }
    let building = !matches!(d.id, "workbench" | "builders_bench" | "mason_bench" | "sawpit" | "weavers_hut" | "cake_press" | "threshing_floor" | "salt_pans" | "charcoal_mound" | "lime_pit" | "beehives");
    let bq = if building { Some(w.sites[si].q) } else { None };
    let snapshot = w.folk[i].skills.clone();
    let c = Crafter { skills: &snapshot, ..crafter(&w.folk[i]) };
    let mut nid = w.next_id;
    let made = econ::produce(g, &inputs, &uses, bq, &c, w.folk[i].id, &mut w.rng, &mut nid);
    w.next_id = nid;
    econ::learn(g, &c, &mut w.folk[i].skills);
    let mut broke = vec![];
    for (ti, wt) in worn {
        if let Some(t) = w.sites[si].tools.get_mut(ti) {
            t.dur -= wt;
            if t.dur <= 0.0 {
                broke.push(t.id);
            }
        }
    }
    let (sx, sy) = (w.sites[si].x, w.sites[si].y);
    for bid in broke {
        if let Some(k) = w.sites[si].tools.iter().position(|t| t.id == bid) {
            let t = w.sites[si].tools.remove(k);
            w.news(NewsIcon::Broke, t.g, sx, sy, 0);
        }
    }
    let first = !w.known[g as usize];
    w.known[g as usize] = true;
    w.made[g as usize] += made.len() as u32;
    let n = made.len();
    for it in made {
        w.sites[si].pending.push_back(it);
    }
    w.sites[si].job = None;
    w.sites[si].made += n as u32;
    // an order is filled a craft at a time; when it's done the pin lifts
    if w.sites[si].pin == Some(g) {
        let left = w.sites[si].order_left.saturating_sub(n as u32);
        w.sites[si].order_left = left;
        if left == 0 {
            w.sites[si].pin = None;
        }
    }
    w.sites[si].idle = 0;
    w.sites[si].hopper = vec![None; gd.ins.len()];
    w.stats.made += n as u32;
    let dw = d.w;
    w.fx.push(Fx { x: sx * 12 + dw * 6 - 5, y: sy * 12 - 6, t: 0, kind: FxKind::Made(g) });
    w.sfx |= sfx::MADE;
    if first || gd.qty > 0 && w.t % 1 == 0 && first {
        w.news(NewsIcon::Made, g, sx + dw / 2, sy, 0);
    }
    w.folk[i].cheer = 8;
}

fn build(w: &mut World, b: &mut Board, i: usize, si: usize) {
    let id = w.folk[i].job;
    if w.sites[si].built {
        return finish_job(w, b, i);
    }
    let stage = b.phase.get(&id).map_or(0, |p| p.stage);
    if stage < 2 {
        let door = door_of(w, si);
        let (sx, sy) = (w.sites[si].x, w.sites[si].y);
        let small = w.sites[si].d().w == 1 && w.sites[si].d().h == 1 && w.sites[si].d().kind != SiteKind::Tower;
        match walk_toward(w, b, i, door, &|x, y| if small { dist((x, y), (sx, sy)) == 1 } else { (x, y) == door }) {
            None => return fail_job(w, b, i, true),
            Some(false) => return,
            Some(true) => {
                b.phase.get_mut(&id).unwrap().stage = 2;
            }
        }
    }
    w.folk[i].pose = Pose::Work;
    let sk = w.sites[si].d().skill;
    let skl = w.folk[i].skills.applied(sk);
    let step = if skl > 0.3 { 2 } else { 1 };
    let s = &mut w.sites[si];
    s.build_left = s.build_left.saturating_sub(step);
    if w.t % 8 == 0 {
        w.sfx |= sfx::GATHER;
        let (x, y) = (s.x, s.y);
        w.fx.push(Fx { x: x * 12 + 6, y: y * 12 + 4, t: 0, kind: FxKind::Thud });
    }
    if w.sites[si].build_left == 0 {
        w.finish_build(si, true);
        // practise
        let f = &mut w.folk[i];
        let v = f.skills.applied[sk as usize];
        f.skills.applied[sk as usize] = v + (1.0 - v) * 0.02;
        f.cheer = 10;
        finish_job(w, b, i);
    }
}

fn guard(w: &mut World, b: &mut Board, i: usize, si: usize) {
    let door = door_of(w, si);
    match walk_toward(w, b, i, door, &|x, y| (x, y) == door) {
        None => fail_job(w, b, i, true),
        Some(false) => {}
        Some(true) => {
            let me = w.folk[i].id;
            w.sites[si].keeper = me;
            w.folk[i].guard = Some(si);
            w.folk[i].pose = Pose::Stand;
            w.folk[i].face = 2;
            // keep watch until hungry; the job stays open while it watches
            if w.folk[i].fed < 0 {
                w.sites[si].keeper = 0;
                w.folk[i].guard = None;
                finish_job(w, b, i);
            } else {
                hold(&mut w.folk[i], 15);
            }
        }
    }
}

fn go_sleep(w: &mut World, b: &mut Board, i: usize) {
    let home = w.folk[i].home;
    let target = home.filter(|h| !w.sites[*h].dead).map(|h| door_of(w, h));
    if let Some(door) = target {
        let (x, y) = (w.folk[i].x, w.folk[i].y);
        if (x, y) != door {
            if w.folk[i].steps.is_empty() {
                if let Some(p) = b.planner.walk(w, (x, y), &|a, c| (a, c) == door, None, 20_000) {
                    w.folk[i].steps.push_back(Step::Walk(p));
                } else {
                    w.folk[i].asleep = true;
                    w.folk[i].pose = Pose::Sleep;
                    return;
                }
            }
            if let Some(Step::Walk(p)) = w.folk[i].steps.front_mut() {
                if let Some(&(nx, ny)) = p.first() {
                    p.remove(0);
                    if !step_to(w, i, nx, ny) {
                        w.folk[i].steps.clear();
                    }
                    return;
                }
            }
            w.folk[i].steps.clear();
            return;
        }
    }
    w.folk[i].steps.clear();
    w.folk[i].asleep = true;
    w.folk[i].pose = Pose::Sleep;
    if target.is_none() {
        set_bubble(&mut w.folk[i], Bubble::Homeless, 60);
    }
}

fn go_eat(w: &mut World, b: &mut Board, i: usize) -> bool {
    let granary = (0..w.sites.len()).filter(|si| {
        let s = &w.sites[*si];
        !s.dead && s.built && s.d().accepts == "food" && !s.store.is_empty()
    }).min_by_key(|si| dist(door_of(w, *si), (w.folk[i].x, w.folk[i].y)));
    let Some(g) = granary else {
        set_bubble(&mut w.folk[i], Bubble::Hungry, 30);
        return false;
    };
    let door = door_of(w, g);
    let (x, y) = (w.folk[i].x, w.folk[i].y);
    if dist((x, y), door) <= 1 {
        let it = w.sites[g].store.remove(0);
        let meals = it.def().food as i32;
        let treat = it.def().treat;
        w.folk[i].fed += meals;
        w.folk[i].pose = Pose::Eat;
        hold(&mut w.folk[i], 20);
        if treat {
            w.folk[i].mood += 2;
        }
        if w.folk[i].fed >= 0 {
            w.folk[i].hungry_days = 0;
        }
        w.folk[i].steps.clear();
        return true;
    }
    if w.folk[i].steps.is_empty() {
        match b.planner.walk(w, (x, y), &|a, c| dist((a, c), door) <= 1, None, 20_000) {
            Some(p) => w.folk[i].steps.push_back(Step::Walk(p)),
            None => return false,
        }
    }
    if let Some(Step::Walk(p)) = w.folk[i].steps.front_mut() {
        if let Some(&(nx, ny)) = p.first() {
            p.remove(0);
            if !step_to(w, i, nx, ny) {
                w.folk[i].steps.clear();
            }
            set_bubble(&mut w.folk[i], Bubble::Hungry, 10);
            return true;
        }
    }
    w.folk[i].steps.clear();
    true
}

fn leave_step(w: &mut World, b: &mut Board, i: usize) {
    if w.folk[i].job != 0 {
        let j = w.folk[i].job;
        b.drop_job(w, j);
    }
    // walk off the west edge
    let (x, y) = (w.folk[i].x, w.folk[i].y);
    if x <= 0 {
        w.folk[i].gone = true;
        for h in std::mem::take(&mut w.folk[i].hands) {
            w.set_down(x.max(1), y, h);
        }
        return;
    }
    if w.folk[i].steps.is_empty() {
        match b.planner.walk(w, (x, y), &|a, _| a == 0, None, 30_000) {
            Some(p) => w.folk[i].steps.push_back(Step::Walk(p)),
            None => {
                w.folk[i].gone = true;
                return;
            }
        }
    }
    if let Some(Step::Walk(p)) = w.folk[i].steps.front_mut() {
        if let Some(&(nx, ny)) = p.first() {
            p.remove(0);
            if !step_to(w, i, nx, ny) {
                w.folk[i].steps.clear();
            }
            return;
        }
    }
    w.folk[i].steps.clear();
}

pub fn send_away(w: &mut World, i: usize, why: NewsIcon) {
    let f = &mut w.folk[i];
    if f.leaving || f.gone {
        return;
    }
    f.leaving = true;
    f.asleep = false;
    f.bubble = Bubble::Leaving;
    f.bubble_t = 200;
    let (x, y) = (f.x, f.y);
    let g = match why {
        NewsIcon::Starving => good("plums"),
        _ => NO_GOOD,
    };
    w.stats.left += 1;
    w.sfx |= sfx::LEFT;
    w.news(NewsIcon::Left, g, x, y, 0);
}

// ---- days and seasons ---------------------------------------------------------------------------

fn dawn(w: &mut World) {
    let day = w.day();
    for g in w.glut.iter_mut() {
        *g *= 0.6;
    }
    for i in 0..w.folk.len() {
        if w.folk[i].gone || w.folk[i].leaving {
            continue;
        }
        let ap = kind_def(w.folk[i].kind).appetite as i32;
        w.folk[i].fed -= ap;
        if w.folk[i].fed < 0 {
            w.folk[i].hungry_days += 1;
            if w.folk[i].hungry_days >= 3 {
                send_away(w, i, NewsIcon::Starving);
                continue;
            }
        }
        if w.folk[i].home.is_none() {
            w.folk[i].homeless_nights += 1;
            if w.folk[i].homeless_nights >= 4 {
                send_away(w, i, NewsIcon::Left);
            }
        } else {
            w.folk[i].homeless_nights = 0;
        }
    }
    // a new season: upkeep, as in django's rules: ((the folk's worth / 10) - 100) ^ 1.5
    if day % SEASON_DAYS == 0 && day > 0 {
        let worth: i64 = w.folk.iter().filter(|f| !f.gone).map(|f| kind_def(f.kind).cost as i64).sum();
        let up = ((worth as f64 / 10.0 - 60.0).max(0.0)).powf(1.5).round() as i64;
        w.renown -= up;
        w.upkeep_paid += up;
        if up > 0 {
            let (x, y) = w.hall().map(|h| (w.sites[h].x + 2, w.sites[h].y)).unwrap_or((0, 0));
            w.news(NewsIcon::Upkeep, NO_GOOD, x, y, -up);
        }
        if w.renown < 0 {
            w.debt_seasons += 1;
            // unpaid, the newest folk leaves
            if let Some(i) = (0..w.folk.len()).rev().find(|i| !w.folk[*i].gone && !w.folk[*i].leaving) {
                send_away(w, i, NewsIcon::Left);
            }
            if w.debt_seasons >= 3 {
                w.lost = true;
            }
        } else {
            w.debt_seasons = 0;
        }
        w.refresh_applicants();
    }
    // a new year: the Court's tribute
    if day % YEAR_DAYS == 0 && day > 0 {
        let (g, n, got) = w.tribute;
        if g == NO_GOOD {
            // the first year is a grace year: no tribute asked
        } else if got >= n {
            w.rank += 1;
            let bonus = 400 * (w.rank as i64 + 1);
            let (x, y) = w.hall().map(|h| (w.sites[h].x + 2, w.sites[h].y)).unwrap_or((0, 0));
            w.score(bonus, x, y);
            w.news(NewsIcon::Tribute, g, x, y, bonus);
        } else {
            w.rank -= 1;
            let (x, y) = w.hall().map(|h| (w.sites[h].x + 2, w.sites[h].y)).unwrap_or((0, 0));
            w.news(NewsIcon::Tribute, g, x, y, 0);
            if w.rank <= -3 {
                w.lost = true;
            }
        }
        let year = day / YEAR_DAYS;
        let list = ["planks", "clay_tiles", "fabric", "dyed_fabric", "ceramic_cup", "sycee", "decorated_ceramic", "silk_thread"];
        let g = good(list[((year - 1) as usize).min(list.len() - 1)]);
        w.tribute = (g, 4 + (year - 1).min(4) as u8, 0);
    }
    // the town's founding pond: if there are beds free and food in store, a new amphibian may come
    // of its own accord (folk only: monsters must be hired)
    let food: i32 = w.sites.iter().filter(|s| !s.dead && s.d().accepts == "food").flat_map(|s| s.store.iter()).map(|i| i.def().food as i32).sum();
    let folk = w.folk.iter().filter(|f| !f.gone).count() as i32;
    if w.beds_free() > 0 && food > folk * 3 && w.rng.chance(1, 2) {
        if let Some(h) = w.hall() {
            let (x, y) = (w.sites[h].x + 1, w.sites[h].y + w.sites[h].d().h);
            let kinds = [Kind::Newt, Kind::Toad, Kind::TreeFrog, Kind::Axolotl, Kind::Salamander, Kind::Bullfrog];
            let k = kinds[w.rng.below(kinds.len() as u32) as usize];
            let mut f = w.make_folk(k, x, y);
            f.bubble = Bubble::Happy;
            f.bubble_t = 60;
            w.folk.push(f);
            w.news(NewsIcon::Joined, NO_GOOD, x, y, 0);
            w.sfx |= sfx::JOINED;
        }
    }
    assign_homes(w);
}

fn dusk(w: &mut World) {
    assign_homes(w);
}

fn assign_homes(w: &mut World) {
    let homes: Vec<usize> = (0..w.sites.len()).filter(|si| { let s = &w.sites[*si]; !s.dead && s.built && s.d().kind == SiteKind::Home }).collect();
    for i in 0..w.folk.len() {
        if w.folk[i].gone || w.folk[i].home.map_or(false, |h| !w.sites[h].dead) {
            continue;
        }
        w.folk[i].home = None;
        for &h in &homes {
            let used = w.folk.iter().filter(|f| !f.gone && f.home == Some(h)).count();
            if used < w.sites[h].d().beds as usize {
                w.folk[i].home = Some(h);
                break;
            }
        }
    }
}

// ---- the flood -----------------------------------------------------------------------------------

fn flood(w: &mut World) {
    let rains = w.season() == Season::Rains;
    let day_in = w.day() % SEASON_DAYS;
    // the water rises over the rains' first days and goes down at their end
    let level: i32 = if rains { [40, 75, 95, 60][day_in as usize] } else { 0 };
    let n = (MW * MH) as usize;
    let mut next = vec![false; n];
    if level > 0 {
        let mut q = VecDeque::new();
        for y in 0..MH {
            for x in 0..MW {
                if matches!(w.land.ter[idx(x, y)], Ter::Water | Ter::Shallow) {
                    q.push_back((x, y));
                }
            }
        }
        let mut seen = vec![false; n];
        while let Some((x, y)) = q.pop_front() {
            for (a, c) in around(x, y) {
                if !inside(a, c) {
                    continue;
                }
                let i = idx(a, c);
                if seen[i] || w.dike[i] || !w.land.low[i] || w.land.ter[i] == Ter::Hill {
                    continue;
                }
                if (w.land.elev[i] as i32) > level + 20 {
                    continue;
                }
                seen[i] = true;
                next[i] = true;
                q.push_back((a, c));
            }
        }
    }
    let was = std::mem::replace(&mut w.flood, next);
    // goods lying on flooded ground float away
    let mut lost = 0;
    for i in 0..n {
        if w.flood[i] && was[i] && w.ground[i].is_some() && w.rng.chance(1, 12) {
            let it = w.ground[i].take().unwrap();
            lost += 1;
            let (x, y) = ((i as i32) % MW, (i as i32) / MW);
            w.fx.push(Fx { x: x * 12, y: y * 12, t: 0, kind: FxKind::Splash });
            if lost == 1 {
                w.news(NewsIcon::Flooded, it.g, x, y, 0);
            }
        }
    }
    if lost > 0 {
        w.stats.flooded += lost;
        w.sfx |= sfx::FLOOD;
    }
}

// ---- herons and crows ----------------------------------------------------------------------------

fn birds(w: &mut World) {
    // by day, herons come in from the water for goods left lying about
    let day = !w.is_night();
    let rate = match w.season() {
        Season::Rains => 500,
        Season::Winter => 2000,
        _ => 900,
    };
    let folk = w.folk.iter().filter(|f| !f.gone).count() as u32;
    if day && w.day() >= 1 && w.t % rate == 0 && folk >= 3 {
        // a target: a good on open ground (not in a building, not on its pad)
        let mut targets = vec![];
        for y in 0..MH {
            for x in 0..MW {
                if let Some(it) = &w.ground[idx(x, y)] {
                    let d = it.def();
                    let plant = d.food > 0 || ["gathering", "harvesting"].contains(&SKILLS[d.skill as usize]);
                    if plant && w.role_at(x, y) == Role::None {
                        targets.push((x, y));
                    }
                }
            }
        }
        if !targets.is_empty() {
            let (tx, ty) = targets[w.rng.below(targets.len() as u32) as usize];
            let crow = w.season() == Season::Autumn && w.rng.chance(1, 2);
            let (sx, sy) = if w.rng.chance(1, 2) { (-2, ty + w.rng.range(-10, 10)) } else { (MW + 2, ty + w.rng.range(-10, 10)) };
            w.birds.push(Bird { crow, x: sx * 12, y: sy * 12, tx, ty, carrying: None, landed: 0, gone: false, scared: false });
            w.sfx |= sfx::HERON;
        }
    }
    let watch: Vec<(i32, i32, i32)> = w
        .folk
        .iter()
        .filter(|f| !f.gone && !f.asleep)
        .filter_map(|f| {
            if f.guard.is_some() {
                Some((f.x, f.y, 8))
            } else if kind_def(f.kind).ability == Ability::Watchful {
                Some((f.x, f.y, 4))
            } else {
                None
            }
        })
        .collect();
    for k in 0..w.birds.len() {
        let bd = w.birds[k].clone();
        if bd.gone {
            continue;
        }
        let (gx, gy) = (bd.tx * 12, bd.ty * 12);
        if bd.carrying.is_some() || bd.scared {
            // fly off
            let b = &mut w.birds[k];
            b.y -= 2;
            b.x += if b.x < MW * 6 { -3 } else { 3 };
            if b.x < -40 || b.x > MW * 12 + 40 || b.y < -40 {
                b.gone = true;
            }
            continue;
        }
        let near_watch = watch.iter().any(|(x, y, r)| dist((*x, *y), (bd.tx, bd.ty)) <= *r);
        if near_watch && dist((bd.x / 12, bd.y / 12), (bd.tx, bd.ty)) < 10 {
            w.birds[k].scared = true;
            let (tx, ty) = (bd.tx, bd.ty);
            w.fx.push(Fx { x: tx * 12, y: ty * 12, t: 0, kind: FxKind::Feather });
            continue;
        }
        if bd.landed > 0 {
            w.birds[k].landed += 1;
            if w.birds[k].landed > 40 {
                let it = w.take(bd.tx, bd.ty);
                if let Some(it) = it {
                    let g = it.g;
                    w.birds[k].carrying = Some(it);
                    w.stats.stolen += 1;
                    w.news(NewsIcon::Stolen, g, bd.tx, bd.ty, 0);
                } else {
                    w.birds[k].scared = true;
                }
            }
            continue;
        }
        let b = &mut w.birds[k];
        let (dx, dy) = (gx - b.x, gy - b.y);
        if dx.abs() <= 3 && dy.abs() <= 3 {
            b.x = gx;
            b.y = gy;
            b.landed = 1;
            // the good may have been taken in already
            if w.ground[idx(bd.tx, bd.ty)].is_none() {
                w.birds[k].scared = true;
            }
        } else {
            b.x += dx.signum() * dx.abs().min(3);
            b.y += dy.signum() * dy.abs().min(2);
        }
    }
    w.birds.retain(|b| !b.gone);
}
