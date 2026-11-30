//! The rules: a field of plain dirt, towers standing on it, and what they throw. Integer-only and
//! deterministic, advanced in fixed 15 FPS ticks, so two machines given the same orders agree.
//!
//! Positions are whole pixels on the ground. Things in the air also have a height in pixels; the
//! screen shows them that many pixels above their ground point, with a shadow on the ground.

pub const TPS: i32 = 15;
pub const FIELD_W: i32 = 640;
pub const FIELD_H: i32 = 360;

// ---- the mortar: the one tower so far ---------------------------------------------------------

/// Ticks between discs (3 s).
pub const RELOAD: i32 = 45;
/// Ticks before the first disc, so something happens at once.
pub const FIRST_SHOT: i32 = 12;
/// Ground pixels from the muzzle to where a disc lands.
pub const RANGE: i32 = 120;
/// Ticks a disc is in the air (5 s): a slow lob.
pub const FLIGHT: i32 = 75;
/// How far the arc rises above the straight line from muzzle to landing point.
pub const PEAK: i32 = 32;
/// The muzzle: this many ground pixels out from the tower's centre, this high.
pub const MUZZLE: i32 = 8;
pub const MUZZLE_H: i32 = 13;
/// The height of the socket the tube turns in.
pub const SOCKET_H: i32 = 9;
/// Ticks the tube stays kicked back after a shot.
pub const KICK: i32 = 3;

/// Ticks a landing dent stays on the ground (10 s), and a landing puff of dust lasts.
pub const DENT_TICKS: i32 = 150;
pub const PUFF_TICKS: i32 = 12;

/// The eight facings, clockwise from north: a unit step on the ground, in thousandths.
pub const DIRS: [(i32, i32); 8] = [
    (0, -1000),
    (707, -707),
    (1000, 0),
    (707, 707),
    (0, 1000),
    (-707, 707),
    (-1000, 0),
    (-707, -707),
];

/// `len` pixels along facing `face`, rounded to the nearest whole pixel.
pub fn along(face: u8, len: i32) -> (i32, i32) {
    let (dx, dy) = DIRS[(face & 7) as usize];
    (round_div(dx * len, 1000), round_div(dy * len, 1000))
}

/// Division rounding halves away from zero, so a mirrored throw lands mirrored.
fn round_div(a: i32, b: i32) -> i32 {
    if a >= 0 {
        (a + b / 2) / b
    } else {
        -((-a + b / 2) / b)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tower {
    pub team: u8,
    /// The centre of the tower's base on the ground.
    pub x: i32,
    pub y: i32,
    pub face: u8,
    /// Ticks until the next disc.
    pub reload: i32,
    /// Ticks the tube stays kicked back.
    pub kick: i32,
}

impl Tower {
    pub fn new(team: u8, x: i32, y: i32, face: u8) -> Tower {
        Tower { team, x, y, face: face & 7, reload: FIRST_SHOT, kick: 0 }
    }

    /// The muzzle's ground point.
    pub fn muzzle(&self) -> (i32, i32) {
        let (dx, dy) = along(self.face, MUZZLE);
        (self.x + dx, self.y + dy)
    }

    /// Where a disc fired now would land.
    pub fn landing(&self) -> (i32, i32) {
        let (mx, my) = self.muzzle();
        let (dx, dy) = along(self.face, RANGE);
        (mx + dx, my + dy)
    }
}

/// A disc in flight. Where it is follows from `t` alone, so nothing builds up rounding error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disc {
    pub team: u8,
    /// The muzzle's ground point when it was fired.
    pub x0: i32,
    pub y0: i32,
    pub face: u8,
    /// Ticks since it was fired.
    pub t: i32,
}

impl Disc {
    /// Its ground point (where its shadow is).
    pub fn ground(&self) -> (i32, i32) {
        let (dx, dy) = DIRS[self.face as usize];
        let d = |v: i32| round_div(v * RANGE * self.t, 1000 * FLIGHT);
        (self.x0 + d(dx), self.y0 + d(dy))
    }

    /// Its height above the ground: from the muzzle's height down to 0 along a parabola.
    pub fn height(&self) -> i32 {
        let (t, f) = (self.t, FLIGHT);
        MUZZLE_H * (f - t) / f + 4 * PEAK * t * (f - t) / (f * f)
    }
}

/// A mark on the ground that lasts a while: a landing dent or a puff of dust.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub x: i32,
    pub y: i32,
    pub age: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ev {
    /// Tower `i` fired a disc.
    Launch(usize),
    /// A disc came down here.
    Land(i32, i32),
}

/// What a player can tell a tower to do. Orders are applied at the start of a tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Turn tower `i` by `by` eighths of a turn (positive is clockwise).
    Turn(usize, i32),
    /// Move tower `i` to stand at (x, y).
    Move(usize, i32, i32),
}

#[derive(Clone, Debug, Default)]
pub struct World {
    pub t: u32,
    pub towers: Vec<Tower>,
    pub discs: Vec<Disc>,
    pub dents: Vec<Mark>,
    pub puffs: Vec<Mark>,
    pub events: Vec<Ev>,
}

/// How close to the field's edges a tower may stand (its drum must stay on the field).
pub const EDGE: (i32, i32, i32, i32) = (11, 16, 11, 6);

pub fn clamp_to_field(x: i32, y: i32) -> (i32, i32) {
    let (l, t, r, b) = EDGE;
    (x.clamp(l, FIELD_W - 1 - r), y.clamp(t, FIELD_H - 1 - b))
}

impl World {
    /// The starting field: one blue mortar on the left, facing east.
    pub fn new() -> World {
        World { towers: vec![Tower::new(0, 160, 184, 2)], ..World::default() }
    }

    pub fn apply(&mut self, o: &Order) {
        match *o {
            Order::Turn(i, by) => {
                if let Some(tw) = self.towers.get_mut(i) {
                    tw.face = (tw.face as i32 + by).rem_euclid(8) as u8;
                }
            }
            Order::Move(i, x, y) => {
                if let Some(tw) = self.towers.get_mut(i) {
                    (tw.x, tw.y) = clamp_to_field(x, y);
                }
            }
        }
    }

    /// One tick: towers reload and fire, discs fly and land, marks age.
    pub fn step(&mut self) {
        self.t += 1;
        for (i, tw) in self.towers.iter_mut().enumerate() {
            tw.kick = (tw.kick - 1).max(0);
            tw.reload -= 1;
            if tw.reload <= 0 {
                tw.reload = RELOAD;
                tw.kick = KICK;
                let (x0, y0) = tw.muzzle();
                self.discs.push(Disc { team: tw.team, x0, y0, face: tw.face, t: 0 });
                self.events.push(Ev::Launch(i));
            }
        }
        for m in self.dents.iter_mut().chain(self.puffs.iter_mut()) {
            m.age += 1;
        }
        self.dents.retain(|m| m.age < DENT_TICKS);
        self.puffs.retain(|m| m.age < PUFF_TICKS);
        for d in &mut self.discs {
            d.t += 1;
        }
        let (landed, flying): (Vec<Disc>, Vec<Disc>) = std::mem::take(&mut self.discs).into_iter().partition(|d| d.t >= FLIGHT);
        self.discs = flying;
        for d in landed {
            let (x, y) = d.ground();
            self.dents.push(Mark { x, y, age: 0 });
            self.puffs.push(Mark { x, y, age: 0 });
            self.events.push(Ev::Land(x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disc_lands_range_pixels_beyond_the_muzzle_in_every_facing() {
        for face in 0..8u8 {
            let mut w = World { towers: vec![Tower::new(0, 320, 180, face)], ..World::default() };
            let expect = w.towers[0].landing();
            let mut landed = None;
            for _ in 0..FIRST_SHOT + FLIGHT + 1 {
                w.step();
                for e in w.events.drain(..) {
                    if let Ev::Land(x, y) = e {
                        landed = Some((x, y));
                    }
                }
            }
            assert_eq!(landed, Some(expect), "facing {face}");
            let (mx, my) = w.towers[0].muzzle();
            let d2 = (expect.0 - mx).pow(2) + (expect.1 - my).pow(2);
            assert!((d2 - RANGE * RANGE).abs() <= 2 * RANGE, "facing {face}: distance^2 {d2}");
        }
    }

    #[test]
    fn mirrored_towers_throw_mirrored() {
        for face in 0..8u8 {
            let a = Tower::new(0, 320, 180, face);
            let b = Tower::new(0, 320, 180, (8 - face) % 8);
            let (ax, ay) = a.landing();
            let (bx, by) = b.landing();
            assert_eq!((ax - 320, ay), (320 - bx, by), "facing {face}");
        }
    }

    #[test]
    fn the_arc_starts_at_the_muzzle_rises_and_comes_down() {
        let mut d = Disc { team: 0, x0: 0, y0: 0, face: 2, t: 0 };
        assert_eq!(d.height(), MUZZLE_H);
        let mut top = 0;
        for t in 0..=FLIGHT {
            d.t = t;
            top = top.max(d.height());
        }
        assert!(top >= PEAK, "top {top}");
        d.t = FLIGHT;
        assert_eq!(d.height(), 0);
    }

    #[test]
    fn a_tower_fires_every_reload() {
        let mut w = World::new();
        let mut shots = vec![];
        for _ in 0..FIRST_SHOT + 3 * RELOAD {
            w.step();
            for e in w.events.drain(..) {
                if e == Ev::Launch(0) {
                    shots.push(w.t);
                }
            }
        }
        assert_eq!(shots, vec![12, 57, 102, 147]);
    }

    #[test]
    fn orders_turn_and_move_within_the_field() {
        let mut w = World::new();
        w.apply(&Order::Turn(0, -3));
        assert_eq!(w.towers[0].face, 7);
        w.apply(&Order::Turn(0, 1));
        assert_eq!(w.towers[0].face, 0);
        w.apply(&Order::Move(0, -50, 9999));
        let (x, y) = (w.towers[0].x, w.towers[0].y);
        assert_eq!((x, y), clamp_to_field(-50, 9999));
        assert!(x > 0 && y < FIELD_H);
    }
}
