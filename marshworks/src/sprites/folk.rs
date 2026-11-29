//! The folk: eleven kinds of amphibian and monster, each a hand-drawn upper body (head, torso,
//! clothes) on legs and arms posed by code, so every kind gets every pose with the same care.
use super::kit::*;
use super::Pose;
use crate::art::*;
use crate::defs::*;

/// The inner canvas (the ink hull grows it to 12 x 14).
const W: i32 = 10;
const H: i32 = 12;

struct Look {
    /// The upper body, `W` wide and `H - leg_h` tall, facing right.
    upper: &'static [&'static str],
    key: &'static [(char, u8)],
    leg_h: i32,
    /// Hip x of the far (back) and near (front) legs.
    legs: (i32, i32),
    leg_w: i32,
    leg: u8,
    far_leg: u8,
    foot: u8,
    /// The shoulder, in canvas coordinates.
    shoulder: (i32, i32),
    arm: u8,
    far_arm: u8,
    hand: u8,
    /// Arm length in pixels (trolls reach low).
    reach: i32,
    /// A tail from the hip to the ground behind: (from x, colour, under colour).
    tail: Option<(i32, u8, u8)>,
    /// The mouth, for eating.
    mouth: (i32, i32),
    /// Rows of `upper` that are the head (for sleeping), and the eye pixels' letters.
    head: (usize, usize),
}

// Shared keys: d m l skin, e eye white, p pupil, k ink, b belly.
const NEWT: Look = Look {
    upper: &[
        "..........",
        "..........",
        "....dmmm..",
        "...dmmmmep",
        "...mmmmmmm",
        "....mllll.",
        "...jJJJ...",
        "...jJJJJ..",
        "...jsssJ..",
    ],
    key: &[('d', NEWT0), ('m', NEWT1), ('l', NEWT2), ('e', EYE), ('p', PUPIL), ('j', INDIGO),
        ('J', SKYBLUE), ('s', GOLDYEL)],
    leg_h: 3,
    legs: (4, 6),
    leg_w: 1,
    leg: NEWT1,
    far_leg: NEWT0,
    foot: NEWT0,
    shoulder: (6, 6),
    arm: SKYBLUE,
    far_arm: INDIGO,
    hand: NEWT2,
    reach: 3,
    tail: Some((3, NEWT1, NEWT0)),
    mouth: (8, 5),
    head: (2, 6),
};

const TOAD: Look = Look {
    upper: &[
        "....hHH...",
        "..hhHHHHh.",
        "hhhhhhhhhh",
        "..dmmmmep.",
        ".dmWmmmmmm",
        ".dmmmWkkkk",
        ".dmWmmbbb.",
        ".dmmmWbbb.",
        ".dmsssssb.",
    ],
    key: &[('d', TOAD0), ('m', TOAD1), ('l', TOAD2), ('W', TOAD2), ('e', EYE), ('p', PUPIL),
        ('k', TOAD0), ('b', BELLY), ('h', THATCH0), ('H', THATCH1), ('s', RED1)],
    leg_h: 3,
    legs: (2, 5),
    leg_w: 2,
    leg: TOAD1,
    far_leg: TOAD0,
    foot: TOAD0,
    shoulder: (5, 6),
    arm: TOAD2,
    far_arm: TOAD0,
    hand: TOAD2,
    reach: 3,
    tail: None,
    mouth: (8, 5),
    head: (0, 6),
};

const TREEFROG: Look = Look {
    upper: &[
        "..........",
        "......rr..",
        ".....rrpm.",
        "....dmmmmm",
        "....mmmmmm",
        ".....bbbk.",
        "....dmbb..",
        "....dmbb..",
        "....dyyy..",
    ],
    key: &[('d', FROG0), ('m', FROG1), ('l', FROG2), ('r', RED2), ('e', EYE), ('p', PUPIL),
        ('k', FROG0), ('b', FROG2), ('y', GOLDYEL)],
    leg_h: 3,
    legs: (4, 6),
    leg_w: 1,
    leg: FROG1,
    far_leg: FROG0,
    foot: NEWT2,
    shoulder: (6, 6),
    arm: FROG2,
    far_arm: FROG0,
    hand: NEWT2,
    reach: 3,
    tail: None,
    mouth: (8, 5),
    head: (1, 6),
};

const AXOLOTL: Look = Look {
    upper: &[
        "..g.g.....",
        "..gGgmmm..",
        "...gmmmmpm",
        "..gGmmmmmm",
        "...g.lllk.",
        "....lll...",
        "...uUUU...",
        "...uUUUU..",
        "...usssU..",
    ],
    key: &[('d', AXO0), ('m', AXO1), ('l', AXO2), ('g', CRIMSON), ('G', RED2), ('p', PUPIL),
        ('k', AXO0), ('u', BLACKDYE), ('U', PURPLE), ('s', PINK)],
    leg_h: 3,
    legs: (4, 6),
    leg_w: 1,
    leg: AXO1,
    far_leg: AXO0,
    foot: AXO0,
    shoulder: (6, 6),
    arm: PURPLE,
    far_arm: BLACKDYE,
    hand: AXO2,
    reach: 3,
    tail: Some((3, AXO1, AXO0)),
    mouth: (8, 4),
    head: (0, 5),
};

const SALAMANDER: Look = Look {
    upper: &[
        "..........",
        "..........",
        "....yyy...",
        "...mmmmmpm",
        "...lmmmmmm",
        "....lllll.",
        "...yaaAa..",
        "...maaAay.",
        "...maaAa..",
    ],
    key: &[('d', SALA0), ('m', SALA1), ('l', IRON0), ('y', SALAY), ('e', SALAY), ('p', EYE),
        ('a', WOOD3), ('A', WOOD2)],
    leg_h: 3,
    legs: (4, 6),
    leg_w: 1,
    leg: SALA1,
    far_leg: SALA0,
    foot: SALA0,
    shoulder: (5, 6),
    arm: IRON0,
    far_arm: SALA0,
    hand: SALAY,
    reach: 3,
    tail: Some((3, SALA1, SALA0)),
    mouth: (8, 5),
    head: (2, 6),
};

const BULLFROG: Look = Look {
    upper: &[
        "..........",
        "..........",
        "....dmm...",
        "...dmmep..",
        "..dmmmmmmm",
        ".dmlmmkkkk",
        ".rrrmbbbbb",
        ".rRrmbbbbb",
        ".rrrrbbbb.",
    ],
    key: &[('d', BULL0), ('m', BULL1), ('l', BULL2), ('e', EYE), ('p', PUPIL), ('k', BULL0),
        ('b', BELLY), ('r', RED0), ('R', RED1)],
    leg_h: 3,
    legs: (2, 5),
    leg_w: 2,
    leg: BULL1,
    far_leg: BULL0,
    foot: BULL0,
    shoulder: (5, 6),
    arm: BULL2,
    far_arm: BULL0,
    hand: BULL2,
    reach: 3,
    tail: None,
    mouth: (8, 5),
    head: (2, 6),
};

const CYCLOPS: Look = Look {
    upper: &[
        "...dmmm...",
        "..dmmmmml.",
        "..dmeeeml.",
        "..dmeppml.",
        "..dmmmmmm.",
        "..ddkwkwm.",
        ".dmmlmmmd.",
        "dmmlmmmmmd",
        ".drrsrrrd.",
    ],
    key: &[('d', CYC0), ('m', CYC1), ('l', CYC2), ('e', EYE), ('p', PUPIL), ('k', CYC0),
        ('w', WALL2), ('r', TEABROWN), ('s', THATCH1)],
    leg_h: 3,
    legs: (2, 5),
    leg_w: 2,
    leg: CYC1,
    far_leg: CYC0,
    foot: CYC0,
    shoulder: (5, 6),
    arm: CYC2,
    far_arm: CYC0,
    hand: CYC2,
    reach: 4,
    tail: None,
    mouth: (6, 5),
    head: (0, 6),
};

const ELF: Look = Look {
    upper: &[
        "....nn....",
        "...nnnn...",
        "...nlmmm..",
        ".lmnlmep..",
        "...nmmmm..",
        "...n.ml...",
        "...jJJJi..",
        "...jJsJi..",
        "...jJJJi..",
        "..jjJJJJi.",
    ],
    key: &[('d', ELF0), ('m', ELF1), ('l', ELF2), ('e', EYE), ('p', JADE0), ('n', BLACKDYE),
        ('j', JADE0), ('J', JADE1), ('i', JADE2), ('s', GOLDYEL)],
    leg_h: 2,
    legs: (4, 6),
    leg_w: 1,
    leg: ELF0,
    far_leg: ELF0,
    foot: BLACKDYE,
    shoulder: (6, 6),
    arm: JADE2,
    far_arm: JADE0,
    hand: ELF2,
    reach: 3,
    tail: None,
    mouth: (7, 4),
    head: (0, 5),
};

const GOBLIN: Look = Look {
    upper: &[
        "..........",
        "..........",
        "..........",
        "..........",
        "m.....dm..",
        "mm..dmmmm.",
        ".mmdmmymml",
        "...dmmmmll",
        "....tttr..",
        "....tttt..",
    ],
    key: &[('d', GOB0), ('m', GOB1), ('l', GOB2), ('y', CANARY), ('t', TEABROWN), ('r', WOOD0)],
    leg_h: 2,
    legs: (4, 6),
    leg_w: 1,
    leg: GOB1,
    far_leg: GOB0,
    foot: GOB0,
    shoulder: (6, 8),
    arm: GOB2,
    far_arm: GOB0,
    hand: GOB2,
    reach: 2,
    tail: None,
    mouth: (8, 7),
    head: (4, 8),
};

const ORC: Look = Look {
    upper: &[
        "....nn....",
        "...dmmm...",
        "...mmmrp..",
        "...mmmmmm.",
        "...dmmTkT.",
        ".ddmmmmmm.",
        "dmmmmvvvm.",
        "dmmmsssmm.",
        ".dmmvvvm..",
    ],
    key: &[('d', ORC1), ('m', ORC2), ('l', ORC2), ('r', RED2), ('p', PUPIL), ('n', BLACKDYE),
        ('T', WALL2), ('k', ORC0), ('v', WOOD2), ('s', RED1)],
    leg_h: 3,
    legs: (2, 5),
    leg_w: 2,
    leg: ORC2,
    far_leg: ORC1,
    foot: BLACKDYE,
    shoulder: (5, 6),
    arm: ORC2,
    far_arm: ORC0,
    hand: ORC2,
    reach: 4,
    tail: None,
    mouth: (7, 4),
    head: (0, 5),
};

const TROLL: Look = Look {
    upper: &[
        "..........",
        "..dmmm....",
        ".dmmmmmm..",
        ".dmmmmmmm.",
        ".dmmmmmep.",
        ".dmmmmmmml",
        ".ddmmmmkk.",
        "..dmmmmm..",
        "..drrrrm..",
    ],
    key: &[('d', TROLL0), ('m', TROLL1), ('l', TROLL2), ('e', EYE), ('p', PUPIL), ('k', TROLL0),
        ('r', TEABROWN)],
    leg_h: 3,
    legs: (3, 5),
    leg_w: 2,
    leg: TROLL1,
    far_leg: TROLL0,
    foot: TROLL0,
    shoulder: (6, 5),
    arm: TROLL2,
    far_arm: TROLL0,
    hand: TROLL2,
    reach: 5,
    tail: None,
    mouth: (8, 6),
    head: (1, 7),
};

fn look(k: Kind) -> &'static Look {
    match k {
        Kind::Newt => &NEWT,
        Kind::Toad => &TOAD,
        Kind::TreeFrog => &TREEFROG,
        Kind::Axolotl => &AXOLOTL,
        Kind::Salamander => &SALAMANDER,
        Kind::Bullfrog => &BULLFROG,
        Kind::Cyclops => &CYCLOPS,
        Kind::Elf => &ELF,
        Kind::Goblin => &GOBLIN,
        Kind::Orc => &ORC,
        Kind::Troll => &TROLL,
    }
}

/// Clamp a point to the canvas.
fn cl(p: (i32, i32)) -> (i32, i32) {
    (p.0.clamp(0, W - 1), p.1.clamp(0, H - 1))
}

fn arm(s: &mut Sprite, from: (i32, i32), to: (i32, i32), c: u8, hand: u8) {
    let to = cl(to);
    s.line(from.0, from.1, to.0, to.1, c);
    s.set(to.0, to.1, hand);
}

/// A leg from the hip (x, y) to the foot (fx, ground), `w` wide, toes forward.
fn leg(s: &mut Sprite, x: i32, y: i32, fx: i32, ground: i32, w: i32, c: u8, foot: u8) {
    for i in 0..w {
        s.line(x + i, y, fx + i, ground, c);
    }
    s.set(fx + w, ground, foot);
    s.set(fx + w - 1, ground, foot);
}

pub fn creature(k: Kind, pose: Pose, frame: u8) -> Sprite {
    if pose == Pose::Sleep {
        return sleeping(k).outlined();
    }
    let lk = look(k);
    let f = frame % super::pose_frames(pose);
    let mut s = Sprite::new(W, H);
    let upper = grid(lk.upper, lk.key);
    let hip = H - lk.leg_h;
    // How the upper body leans (dx for the head and shoulders) and bobs (dy for all of it).
    let (lean, bob) = match (pose, f) {
        (Pose::Walk, 0 | 2) => (0, 1),
        (Pose::Push, _) => (1, 1),
        (Pose::Pull, _) => (-1, 0),
        (Pose::Eat, 1) => (0, 0),
        _ => (0, 0),
    };
    // Feet offsets (far, near) and lifts.
    let (fb, ff, lift_b, lift_f) = match (pose, f) {
        (Pose::Walk, 0) => (-1, 1, 0, 0),
        (Pose::Walk, 1) => (0, 0, 0, 1),
        (Pose::Walk, 2) => (1, -1, 0, 0),
        (Pose::Walk, _) => (0, 0, 1, 0),
        (Pose::Push, 0) => (-2, 0, 0, 0),
        (Pose::Push, _) => (-1, 1, 0, 1),
        (Pose::Pull, 0) => (0, 2, 0, 0),
        (Pose::Pull, _) => (-1, 1, 1, 0),
        _ => (0, 0, 0, 0),
    };
    let (sx, sy) = (lk.shoulder.0 + lean, lk.shoulder.1 + bob);
    let r = lk.reach;
    // Hands (far, near).
    let (hf, hn) = match (pose, f) {
        (Pose::Walk, 0) => ((sx - 2, sy + r), (sx + 2, sy + r)),
        (Pose::Walk, 2) => ((sx + 2, sy + r), (sx - 2, sy + r)),
        (Pose::Push, _) | (Pose::Pull, _) => ((W - 1, sy), (W - 1, sy + 1)),
        (Pose::Work, 0) => ((sx + 2, sy - 2), (sx + 3, sy - 1)),
        (Pose::Work, _) => ((sx + 2, sy + 2), (sx + 3, sy + 1)),
        (Pose::Eat, 0) => ((sx - 1, sy + r), (lk.mouth.0, lk.mouth.1 + bob + 1)),
        (Pose::Eat, _) => ((sx - 1, sy + r), (sx + 2, sy + 2)),
        (Pose::Cheer, 0) => ((sx - 2, sy - r - 1), (sx + 1, sy - r - 1)),
        (Pose::Cheer, _) => ((sx - 1, sy - r - 1), (sx + 2, sy - r)),
        _ => ((sx - 1, sy + r), (sx + 1, sy + r)),
    };
    // Three layers, each with its own hull: far limbs, the body, the near arm.
    let mut far = Sprite::new(W, H);
    arm(&mut far, (sx - 1, sy), hf, lk.far_arm, lk.far_arm);
    let ground = H - 1;
    let (bx, fx) = lk.legs;
    leg(&mut far, bx, hip + bob.min(1), bx + fb, ground - lift_b, lk.leg_w, lk.far_leg, lk.foot);
    if let Some((tx, c, under)) = lk.tail {
        let ty = hip - 1 + bob;
        s.line(tx, ty, 0, ground, c);
        s.line(tx, ty + 1, 1, ground, under);
        s.set(0, ground, under);
        if k == Kind::Salamander {
            s.set((tx + 1) / 2, (ty + ground) / 2, SALAY);
        }
    }
    // The upper body, its head and shoulders leaning.
    for y in 0..upper.h {
        let dx = if y <= lk.shoulder.1 { lean } else if lean > 0 { lean } else { 0 };
        for x in 0..upper.w {
            let c = upper.get(x, y);
            if c != 0 {
                s.set(x + dx, y + bob, c);
            }
        }
    }
    leg(&mut s, fx, hip + bob.min(1), fx + ff, ground - lift_f, lk.leg_w, lk.leg, lk.foot);
    // The near arm in front, and what it holds.
    let mut near = Sprite::new(W, H);
    let s0 = &mut s;
    let s = &mut near;
    arm(s, (sx, sy), hn, lk.arm, lk.hand);
    if pose == Pose::Eat {
        let (x, y) = cl(hn);
        let (bx, by) = if f == 0 { (x - 1, y + 1) } else { (x, y) };
        s.rect(bx, by, 3, 1, WALL2);
        s.set(bx + 1, by + 1, WALL1);
        s.set(bx, by - 1, SUGAR);
        s.set(bx + 1, by - 1, SUGAR);
        if f == 1 {
            s.set(bx + 2, by - 1, SUGAR);
        }
    }
    let mut out = far.outlined();
    out.blit(&s0.outlined(), 0, 0);
    // The near arm's hull is ink against the ground, but a dark tone where it crosses the body.
    let n = near.outlined();
    for y in 0..n.h {
        for x in 0..n.w {
            let c = n.get(x, y);
            if c == INK && out.get(x, y) != 0 && out.get(x, y) != INK {
                out.set(x, y, lk.far_arm);
            } else if c != 0 {
                out.set(x, y, c);
            }
        }
    }
    out
}

/// Curled up asleep on the ground: the head resting at the front, eyes shut, the body a mound.
fn sleeping(k: Kind) -> Sprite {
    let lk = look(k);
    let mut s = Sprite::new(W, 7);
    let body = lk.key.iter().find(|c| c.0 == 'm').map_or(INK, |c| c.1);
    let dark = lk.key.iter().find(|c| c.0 == 'd').map_or(INK, |c| c.1);
    let cloth = match k {
        Kind::Elf => Some((JADE0, JADE1)),
        Kind::Cyclops | Kind::Goblin | Kind::Troll => Some((WOOD0, TEABROWN)),
        Kind::Orc => Some((WOOD0, WOOD1)),
        _ => None,
    };
    let (cd, cm) = cloth.unwrap_or((dark, body));
    // the mound of the body
    s.ellipse(4, 5, 4, 2, cm);
    s.rect(0, 5, 9, 2, cm);
    s.rect(0, 6, 9, 1, cd);
    s.dither_rect(0, 5, 9, 1, cm, cd);
    if let Some((_, c, under)) = lk.tail {
        s.rect(0, 6, 3, 1, c);
        s.set(0, 5, under);
    }
    // the head, eyes shut, resting at the right
    let (h0, h1) = lk.head;
    let rows: Vec<String> = lk.upper[h0..h1]
        .iter()
        .map(|r| {
            r.chars()
                .map(|c| match c {
                    'e' | 'r' | 'y' if k != Kind::Salamander => 'd',
                    'p' => 'k',
                    c => c,
                })
                .collect()
        })
        .collect();
    let refs: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let mut key = lk.key.to_vec();
    key.retain(|c| c.0 != 'k');
    key.push(('k', INK));
    let head = trim_top(&grid(&refs, &key));
    // keep only the head's own columns (crop the empty left side)
    let mut x0 = 0;
    while x0 < head.w - 1 && (0..head.h).all(|y| head.get(x0, y) == 0) {
        x0 += 1;
    }
    let hh = head.h.min(6);
    let hy = 7 - hh;
    for y in 0..hh {
        for x in x0..head.w {
            let c = head.get(x, y);
            if c != 0 {
                s.set(x - x0 + (W - (head.w - x0)), hy + y, c);
            }
        }
    }
    s
}

// ---- portraits ----------------------------------------------------------------------------------

/// A 16 x 16 bust: shoulders and clothes, then the head painted with the kind's features.
pub fn portrait(k: Kind) -> Sprite {
    let lk = look(k);
    let kc = |ch: char, or: u8| lk.key.iter().find(|c| c.0 == ch).map_or(or, |c| c.1);
    let (d, m, l) = (kc('d', INK), kc('m', INK), kc('l', INK));
    let mut s = Sprite::new(14, 14);
    // shoulders and clothes
    let (cd, cm, trim) = match k {
        Kind::Elf => (JADE0, JADE1, GOLDYEL),
        Kind::Toad => (WOOD0, TEABROWN, RED1),
        Kind::Newt => (DKGREEN, JADE1, JADE2),
        Kind::Axolotl => (INDIGO, SKYBLUE, EGGBLUE),
        Kind::Salamander => (WOOD0, WOOD1, WOOD2),
        Kind::Bullfrog => (RED0, RED1, ROOFY2),
        Kind::Cyclops => (WOOD0, TEABROWN, THATCH1),
        Kind::Goblin => (WOOD0, TEABROWN, WOOD2),
        Kind::Orc => (WOOD0, WOOD1, RED1),
        Kind::Troll => (WOOD0, TEABROWN, WOOD2),
        Kind::TreeFrog => (BRONZE0, GOLDYEL, CANARY),
    };
    s.ellipse(7, 15, 7, 5, cm);
    shade_mass(&mut s, 7, 15, 7, 5, cm, cd, cm);
    // a crossed collar, Ming style
    s.line(5, 10, 8, 13, trim);
    s.line(9, 10, 7, 12, trim);
    // the head
    let (hx, hy, rx, ry) = match k {
        Kind::Bullfrog | Kind::Toad => (7, 7, 6, 4),
        Kind::Elf => (7, 6, 3, 4),
        Kind::Goblin => (7, 7, 4, 3),
        Kind::Troll => (7, 6, 5, 4),
        Kind::Orc | Kind::Cyclops => (7, 6, 5, 5),
        _ => (7, 7, 5, 4),
    };
    s.ellipse(hx, hy, rx, ry, m);
    shade_mass(&mut s, hx, hy, rx, ry, m, d, l);
    let eye = |s: &mut Sprite, x: i32, y: i32, iris: u8| {
        s.set(x, y, EYE);
        s.set(x + 1, y, iris);
        s.set(x, y + 1, EYE);
        s.set(x + 1, y + 1, PUPIL);
    };
    match k {
        Kind::Cyclops => {
            s.ellipse(7, 5, 2, 2, EYE);
            s.rect(7, 5, 2, 2, PUPIL);
            s.set(7, 5, CYC2);
            s.rect(5, 9, 5, 1, d);
            s.set(6, 9, WALL2);
            s.set(8, 9, WALL2);
        }
        Kind::TreeFrog => {
            for x in [3, 9] {
                s.ellipse(x + 1, 4, 2, 2, d);
                s.rect(x, 3, 3, 3, RED2);
                s.rect(x + 1, 4, 1, 2, PUPIL);
            }
            s.rect(4, 9, 7, 1, d);
        }
        Kind::Axolotl => {
            for (x, dir) in [(1, -1), (12, 1)] {
                for i in 0..3 {
                    s.line(x, 4 + i * 2, x + dir * 1, 3 + i * 2, CRIMSON);
                    s.set(x + dir, 2 + i * 2, RED2);
                }
            }
            s.set(5, 6, PUPIL);
            s.set(9, 6, PUPIL);
            s.line(5, 9, 7, 10, d);
            s.line(9, 9, 7, 10, d);
        }
        Kind::Salamander => {
            s.ellipse(4, 5, 1, 1, SALAY);
            s.ellipse(10, 5, 1, 1, SALAY);
            s.set(4, 6, PUPIL);
            s.set(10, 6, PUPIL);
            s.rect(6, 4, 2, 1, SALAY);
            s.rect(4, 9, 7, 1, d);
            s.rect(2, 12, 2, 1, SALAY);
            s.rect(11, 13, 2, 1, SALAY);
        }
        Kind::Elf => {
            // hair, topknot and long ears
            s.rect(4, 1, 7, 2, BLACKDYE);
            s.rect(4, 2, 1, 6, BLACKDYE);
            s.rect(10, 2, 1, 6, BLACKDYE);
            s.rect(6, 0, 3, 1, BLACKDYE);
            s.set(7, 0, JADE2);
            s.line(3, 5, 1, 2, l);
            s.line(11, 5, 13, 2, l);
            s.set(6, 5, JADE0);
            s.set(8, 5, JADE0);
            s.rect(7, 8, 1, 1, d);
        }
        Kind::Goblin => {
            for (x0, x1) in [(3, 0), (11, 13)] {
                s.line(x0, 6, x1, 3, m);
                s.line(x0, 7, x1, 4, d);
            }
            s.set(5, 6, CANARY);
            s.set(9, 6, CANARY);
            s.rect(7, 7, 1, 2, l);
            s.rect(5, 9, 5, 1, d);
        }
        Kind::Orc => {
            s.rect(5, 0, 5, 2, BLACKDYE);
            s.set(7, 0, RED1);
            s.set(5, 5, RED2);
            s.set(9, 5, RED2);
            s.rect(4, 8, 7, 1, d);
            s.rect(4, 7, 1, 1, WALL2);
            s.rect(10, 7, 1, 1, WALL2);
        }
        Kind::Troll => {
            s.set(4, 5, EYE);
            s.set(9, 5, EYE);
            s.set(5, 5, PUPIL);
            s.set(10, 5, PUPIL);
            s.rect(6, 6, 2, 3, l);
            s.rect(4, 9, 7, 1, d);
        }
        Kind::Toad | Kind::Bullfrog => {
            eye(&mut s, 3, 3, if k == Kind::Toad { GOLDYEL } else { BRONZE1 });
            eye(&mut s, 9, 3, if k == Kind::Toad { GOLDYEL } else { BRONZE1 });
            s.rect(2, 8, 11, 1, d);
            if k == Kind::Toad {
                for (x, y) in [(5, 6), (9, 7), (11, 5), (3, 6)] {
                    s.set(x, y, l);
                }
                // the conical straw hat
                s.rect(1, 2, 13, 1, THATCH0);
                s.rect(3, 1, 9, 1, THATCH1);
                s.rect(5, 0, 5, 1, THATCH1);
                s.set(7, 0, THATCH0);
            } else {
                s.ellipse(7, 11, 4, 2, BELLY);
            }
        }
        Kind::Newt => {
            s.set(5, 6, EYE);
            s.set(6, 6, PUPIL);
            s.set(9, 6, EYE);
            s.set(10, 6, PUPIL);
            s.rect(5, 9, 5, 1, d);
            for (x, y) in [(4, 4), (8, 3), (10, 8)] {
                s.set(x, y, NEWT0);
            }
        }
    }
    bottom_in(&s.outlined(), 16, 16)
}

/// The old giant-salamander magistrate: a wide flat mottled head, tiny eyes, a black gauze
/// official's cap with its two wings, and a red robe with a crane on its rank badge.
pub fn magistrate() -> Sprite {
    let mut s = Sprite::new(22, 22);
    // robe
    s.ellipse(11, 24, 11, 7, RED1);
    shade_mass(&mut s, 11, 24, 11, 7, RED1, RED0, RED2);
    s.line(7, 17, 11, 21, ROOFY2);
    s.line(15, 17, 11, 21, ROOFY2);
    // the rank badge: a square with a white crane
    s.rect(8, 18, 7, 4, GOLDYEL);
    s.rect(9, 19, 5, 3, ROYAL);
    s.rect(10, 19, 2, 1, EYE);
    s.set(12, 20, EYE);
    s.set(11, 20, RED2);
    // the head: broad and flat, brown with darker mottles, a pale lip and chin
    s.ellipse(11, 12, 10, 5, TOAD1);
    shade_mass(&mut s, 11, 12, 10, 5, TOAD1, TOAD0, TOAD2);
    for (x, y) in [(4, 10), (16, 9), (18, 13), (8, 14)] {
        s.over(x, y, TOAD0);
    }
    s.rect(5, 15, 13, 2, BELLY);
    s.rect(7, 17, 9, 1, BELLY);
    // a wide closed mouth, its corners turned up
    s.line(3, 14, 19, 14, INK);
    s.set(2, 13, INK);
    s.set(20, 13, INK);
    // nostrils and little old eyes with a glint
    s.set(9, 11, TOAD0);
    s.set(13, 11, TOAD0);
    for x in [5, 16] {
        s.rect(x, 9, 2, 2, PUPIL);
        s.set(x, 9, EYE);
        s.rect(x - 1, 8, 4, 1, TOAD2);
    }
    // the official's cap: a black gauze crown and two flat wings
    s.rect(6, 3, 10, 5, BLACKDYE);
    s.rect(7, 1, 8, 3, BLACKDYE);
    s.rect(8, 1, 6, 1, IRON0);
    s.rect(6, 7, 10, 1, INK);
    for (x, dir) in [(5, -1), (16, 1)] {
        s.rect(if dir < 0 { 0 } else { x }, 5, 6, 2, BLACKDYE);
        s.set(if dir < 0 { 0 } else { x + 5 }, 4, BLACKDYE);
        s.set(if dir < 0 { 1 } else { x + 4 }, 5, IRON0);
    }
    s.set(11, 4, GOLDYEL);
    s.outlined()
}
