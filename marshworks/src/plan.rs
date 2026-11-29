//! Paths: walking, and the sokoban planner that moves one good from where it lies to where it's
//! wanted by pushes (and, when it must, slow pulls). As in Monster Workshop: A* over (the good's
//! tile, the side its pusher stands on), with walking around the good to change sides, other goods
//! as walls, and a cap on the search.

use crate::map::{MH, MW};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

pub fn opp(d: usize) -> usize {
    (d + 2) % 4
}

pub trait Grid {
    /// A creature may stand here (terrain and buildings; goods are checked separately).
    fn walkable(&self, x: i32, y: i32) -> bool;
    /// A good may lie here (ignoring whether one already does).
    fn floor(&self, x: i32, y: i32) -> bool;
    /// A good lies here.
    fn has_item(&self, x: i32, y: i32) -> bool;
    fn walk_ticks(&self, x: i32, y: i32) -> u32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    /// Where the creature must stand.
    pub stand: (i32, i32),
    /// The direction the good moves.
    pub dir: usize,
    pub pull: bool,
}

fn ix(x: i32, y: i32) -> usize {
    (y * MW + x) as usize
}

fn inb(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MW && y < MH
}

pub struct Planner {
    dist: Vec<u32>,
    prev: Vec<u32>,
    seen: Vec<u32>,
    gen: u32,
    sdist: Vec<u32>,
    sprev: Vec<u32>,
    sact: Vec<u8>,
    sseen: Vec<u32>,
    sgen: u32,
}

impl Default for Planner {
    fn default() -> Self {
        let n = (MW * MH) as usize;
        Planner {
            dist: vec![0; n],
            prev: vec![0; n],
            seen: vec![0; n],
            gen: 0,
            sdist: vec![0; n * 4],
            sprev: vec![0; n * 4],
            sact: vec![0; n * 4],
            sseen: vec![0; n * 4],
            sgen: 0,
        }
    }
}

impl Planner {
    /// Cheapest walk from `from` to any tile where `goal` holds, standing only where a creature can
    /// and no good lies (except `free`, a tile treated as empty). Returns the tiles after `from`.
    pub fn walk(
        &mut self,
        g: &dyn Grid,
        from: (i32, i32),
        goal: &dyn Fn(i32, i32) -> bool,
        blocked: Option<(i32, i32)>,
        limit: u32,
    ) -> Option<Vec<(i32, i32)>> {
        if goal(from.0, from.1) {
            return Some(vec![]);
        }
        self.gen += 1;
        let gen = self.gen;
        let mut heap = BinaryHeap::new();
        let s = ix(from.0, from.1);
        self.seen[s] = gen;
        self.dist[s] = 0;
        self.prev[s] = u32::MAX;
        heap.push(Reverse((0u32, s as u32)));
        let mut expanded = 0;
        while let Some(Reverse((d, i))) = heap.pop() {
            let i = i as usize;
            if d > self.dist[i] {
                continue;
            }
            let (x, y) = ((i as i32) % MW, (i as i32) / MW);
            if goal(x, y) && i != s {
                let mut path = vec![];
                let mut c = i;
                while c != s {
                    path.push(((c as i32) % MW, (c as i32) / MW));
                    c = self.prev[c] as usize;
                }
                path.reverse();
                return Some(path);
            }
            expanded += 1;
            if expanded > limit {
                return None;
            }
            for (dx, dy) in DIRS {
                let (nx, ny) = (x + dx, y + dy);
                if !inb(nx, ny) || !g.walkable(nx, ny) || g.has_item(nx, ny) || Some((nx, ny)) == blocked {
                    // the goal tile itself may be a standing spot even if a good is being delivered there
                    if !(inb(nx, ny) && goal(nx, ny) && g.walkable(nx, ny) && !g.has_item(nx, ny) && Some((nx, ny)) != blocked) {
                        continue;
                    }
                }
                let ni = ix(nx, ny);
                let nd = d + g.walk_ticks(nx, ny);
                if self.seen[ni] != gen || nd < self.dist[ni] {
                    self.seen[ni] = gen;
                    self.dist[ni] = nd;
                    self.prev[ni] = i as u32;
                    heap.push(Reverse((nd, ni as u32)));
                }
            }
        }
        None
    }

    /// Plan to move the good at `bx` to `goal` for a creature at `me`. `push` and `pull` are the
    /// ticks each costs; `pull` of None means it won't pull. The good's own tile counts as free once
    /// it has moved off it. Returns the pushes and pulls in order. The search is confined to a box
    /// round the creature, the good and the goal, over a passability grid built once.
    pub fn push(
        &mut self,
        g: &dyn Grid,
        me: (i32, i32),
        bx: (i32, i32),
        goal: (i32, i32),
        push: u32,
        pull: Option<u32>,
        limit: u32,
    ) -> Option<Vec<Move>> {
        if bx == goal {
            return Some(vec![]);
        }
        const M: i32 = 10;
        let x0 = (me.0.min(bx.0).min(goal.0) - M).max(0);
        let y0 = (me.1.min(bx.1).min(goal.1) - M).max(0);
        let x1 = (me.0.max(bx.0).max(goal.0) + M).min(MW - 1);
        let y1 = (me.1.max(bx.1).max(goal.1) + M).min(MH - 1);
        let bw = x1 - x0 + 1;
        let bh = y1 - y0 + 1;
        let n = (bw * bh) as usize;
        let li = |x: i32, y: i32| ((y - y0) * bw + (x - x0)) as usize;
        let inb2 = |x: i32, y: i32| x >= x0 && y >= y0 && x <= x1 && y <= y1;
        // pass: a pusher may stand; boxok: the good may lie
        let mut pass = vec![false; n];
        let mut boxok = vec![false; n];
        for y in y0..=y1 {
            for x in x0..=x1 {
                let item = (x, y) != bx && g.has_item(x, y);
                let k = li(x, y);
                pass[k] = !item && g.walkable(x, y);
                boxok[k] = (x, y) == goal || (!item && g.floor(x, y));
            }
        }
        let ok_pass = |x: i32, y: i32| inb2(x, y) && pass[li(x, y)];
        let ok_box = |x: i32, y: i32| inb2(x, y) && boxok[li(x, y)];

        // local BFS distances (in tiles) from `from`, with `block` impassable, within `r` of it
        let mut ldist = vec![u16::MAX; n];
        let mut touched: Vec<usize> = Vec::new();
        let bfs = |from: (i32, i32), block: (i32, i32), r: i32, ldist: &mut Vec<u16>, touched: &mut Vec<usize>| {
            for k in touched.drain(..) {
                ldist[k] = u16::MAX;
            }
            if !ok_pass(from.0, from.1) {
                return;
            }
            let mut q = VecDeque::new();
            let k0 = li(from.0, from.1);
            ldist[k0] = 0;
            touched.push(k0);
            q.push_back(from);
            while let Some((x, y)) = q.pop_front() {
                let d = ldist[li(x, y)];
                for (dx, dy) in DIRS {
                    let (nx, ny) = (x + dx, y + dy);
                    if (nx, ny) == block || !ok_pass(nx, ny) || (nx - from.0).abs() > r || (ny - from.1).abs() > r {
                        continue;
                    }
                    let k = li(nx, ny);
                    if ldist[k] == u16::MAX {
                        ldist[k] = d + 1;
                        touched.push(k);
                        q.push_back((nx, ny));
                    }
                }
            }
        };

        self.sgen += 1;
        let sgen = self.sgen;
        let mut heap: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();
        let h = |x: i32, y: i32| ((x - goal.0).abs() + (y - goal.1).abs()) as u32 * push;
        // the walk from the creature to each side of the good
        bfs(me, bx, 200, &mut ldist, &mut touched);
        for s in 0..4 {
            let (px, py) = (bx.0 + DIRS[s].0, bx.1 + DIRS[s].1);
            if !inb2(px, py) {
                continue;
            }
            let d = ldist[li(px, py)];
            if d == u16::MAX {
                continue;
            }
            let st = (ix(bx.0, bx.1) * 4 + s) as u32;
            let c = d as u32 * 2;
            self.sseen[st as usize] = sgen;
            self.sdist[st as usize] = c;
            self.sprev[st as usize] = u32::MAX;
            heap.push(Reverse((c + h(bx.0, bx.1), c, st)));
        }
        let mut expanded = 0u32;
        let mut found = None;
        while let Some(Reverse((_, c, st))) = heap.pop() {
            let sti = st as usize;
            if c > self.sdist[sti] {
                continue;
            }
            let b = sti / 4;
            let s = sti % 4;
            let (bx2, by2) = ((b as i32) % MW, (b as i32) / MW);
            if (bx2, by2) == goal {
                found = Some(sti);
                break;
            }
            expanded += 1;
            if expanded > limit {
                break;
            }
            let (px, py) = (bx2 + DIRS[s].0, by2 + DIRS[s].1);
            let mut relax = |this: &mut Planner, nst: usize, nc: u32, act: u8, nb: (i32, i32)| {
                if this.sseen[nst] != sgen || nc < this.sdist[nst] {
                    this.sseen[nst] = sgen;
                    this.sdist[nst] = nc;
                    this.sprev[nst] = sti as u32;
                    this.sact[nst] = act;
                    heap.push(Reverse((nc + h(nb.0, nb.1), nc, nst as u32)));
                }
            };
            let d = opp(s);
            let (nx, ny) = (bx2 + DIRS[d].0, by2 + DIRS[d].1);
            if ok_box(nx, ny) {
                relax(self, ix(nx, ny) * 4 + s, c + push, 0, (nx, ny));
            }
            if let Some(pc) = pull {
                let (qx, qy) = (px + DIRS[s].0, py + DIRS[s].1);
                if ok_box(px, py) && ok_pass(qx, qy) && (qx, qy) != (bx2, by2) {
                    relax(self, ix(px, py) * 4 + s, c + pc, 1, (px, py));
                }
            }
            // walk round to another side
            bfs((px, py), (bx2, by2), 4, &mut ldist, &mut touched);
            for s2 in 0..4 {
                if s2 == s {
                    continue;
                }
                let (sx, sy) = (bx2 + DIRS[s2].0, by2 + DIRS[s2].1);
                if !inb2(sx, sy) {
                    continue;
                }
                let wd = ldist[li(sx, sy)];
                if wd != u16::MAX {
                    relax(self, b * 4 + s2, c + wd as u32 * 2, 2, (bx2, by2));
                }
            }
        }
        let end = found?;
        let mut moves = vec![];
        let mut cur = end;
        while self.sprev[cur] != u32::MAX {
            let prev = self.sprev[cur] as usize;
            let act = self.sact[cur];
            let pb = prev / 4;
            let ps = prev % 4;
            let (pbx, pby) = ((pb as i32) % MW, (pb as i32) / MW);
            let stand = (pbx + DIRS[ps].0, pby + DIRS[ps].1);
            match act {
                0 => moves.push(Move { stand, dir: opp(ps), pull: false }),
                1 => moves.push(Move { stand, dir: ps, pull: true }),
                _ => {}
            }
            cur = prev;
        }
        moves.reverse();
        Some(moves)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Room {
        walls: Vec<(i32, i32)>,
        items: Vec<(i32, i32)>,
    }
    impl Grid for Room {
        fn walkable(&self, x: i32, y: i32) -> bool {
            x > 0 && y > 0 && x < 20 && y < 20 && !self.walls.contains(&(x, y))
        }
        fn floor(&self, x: i32, y: i32) -> bool {
            self.walkable(x, y)
        }
        fn has_item(&self, x: i32, y: i32) -> bool {
            self.items.contains(&(x, y))
        }
        fn walk_ticks(&self, _: i32, _: i32) -> u32 {
            2
        }
    }

    #[test]
    fn pushes_a_good_round_a_corner() {
        let room = Room { walls: vec![(5, 4), (5, 5), (5, 6)], items: vec![(3, 5)] };
        let mut p = Planner::default();
        let moves = p.push(&room, (1, 5), (3, 5), (8, 5), 3, None, 20000).expect("a plan");
        // replay
        let mut b = (3, 5);
        for m in &moves {
            let d = DIRS[m.dir];
            assert_eq!((m.stand.0 + if m.pull { -d.0 } else { d.0 }, m.stand.1 + if m.pull { -d.1 } else { d.1 }), b, "{moves:?}");
            b = (b.0 + d.0, b.1 + d.1);
            assert!(room.walkable(b.0, b.1));
        }
        assert_eq!(b, (8, 5));
    }

    #[test]
    fn pulls_a_good_out_of_a_corner() {
        // the good sits in the corner (1,1): no push can move it, a pull can
        let room = Room { walls: vec![], items: vec![(1, 1)] };
        let mut p = Planner::default();
        assert!(p.push(&room, (5, 5), (1, 1), (6, 6), 3, None, 20000).is_none());
        let moves = p.push(&room, (5, 5), (1, 1), (6, 6), 3, Some(30), 20000).expect("a plan with pulls");
        assert!(moves.iter().any(|m| m.pull));
    }

    #[test]
    fn walks_round_goods() {
        let room = Room { walls: vec![], items: vec![(3, 1), (3, 2), (3, 3)] };
        let mut p = Planner::default();
        let path = p.walk(&room, (2, 2), &|x, y| (x, y) == (4, 2), None, 10000).unwrap();
        assert!(!path.iter().any(|t| room.items.contains(t)));
        assert_eq!(*path.last().unwrap(), (4, 2));
    }
}
