use super::*;

fn world() -> World {
    World::new(3, [Faction::Forms, Faction::Electric])
}

/// Lay bridge tiles directly (tests only), hardened.
fn lay(w: &mut World, p: u8, tiles: &[(i32, i32)]) {
    for &(x, y) in tiles {
        w.bridges[idx(x, y)] = Some(Bridge { owner: p, hp: HARD_HP, hard: true, group: 999, cut: -1 });
    }
    w.span.dirty = true;
    w.refresh();
}

/// Row 31 east of player 0's home, with the void cleared of islets for `len` tiles and seven
/// rows either side (tests only).
fn lane(w: &mut World, len: i32) -> (i32, i32) {
    let y = 31;
    let ex = edge(w, y);
    for yy in y - 7..=y + 7 {
        for x in ex + 1..=ex + len + 2 {
            if w.map.islet_at(x, yy).is_some_and(|k| k != 0) {
                w.map.ground[idx(x, yy)] = -1;
            }
        }
    }
    w.span.dirty = true;
    w.refresh();
    (y, ex)
}

/// The east edge of player 0's home island on row y.
fn edge(w: &World, y: i32) -> i32 {
    (0..MAP_W / 2).filter(|&x| w.map.islets[0].tiles.contains(&(x, y))).max().unwrap()
}

/// Place a built piece directly (tests only).
fn put(w: &mut World, p: u8, kind: Kind, x: i32, y: i32, facing: u8) -> u32 {
    let f = w.faction(p);
    let id = w.spawn(p, kind, f, 0, x, y, facing);
    w.finish(id);
    w.refresh();
    id
}

fn run(w: &mut World, ticks: i32) {
    for _ in 0..ticks {
        w.step();
    }
}

#[test]
fn a_new_world_has_two_cores_and_a_span() {
    let w = world();
    assert!(w.core(0).is_some() && w.core(1).is_some());
    let (x, y) = w.map.cores[0];
    assert!(w.span.on[0][idx(x, y)]);
    assert!(!w.span.on[1][idx(x, y)]);
    assert_eq!(w.span.fields[0][idx(x + 1, y + 1)], 1);
}

#[test]
fn a_tap_on_the_home_well_brings_light_home() {
    let mut w = world();
    let (wx, wy) = w.map.islets[0].well.unwrap();
    let before = w.players[0].light;
    Order::Build { kind: Kind::Tap, look: Faction::Forms, x: wx, y: wy, facing: 0, anchor: None }.apply(&mut w, 0).unwrap();
    assert_eq!(w.players[0].light, before - 300);
    run(&mut w, 30 * TPS);
    assert!(w.piece(w.occ[idx(wx, wy)] - 1).unwrap().built, "the stream arrived");
    assert!(w.players[0].light > before - 300 + 300, "pulses arrived: {}", w.players[0].light);
}

#[test]
fn a_bridge_must_touch_the_span_and_joins_islets() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    // Far out in the void: refused.
    assert_eq!(check(&w, 0, &Order::Bridge { slot: 0, rot: 0, x: 40, y: 10 }), Err(orders::No::NotTouching));
    // A line from the home edge reaches into the void and is on the span.
    let tiles: Vec<(i32, i32)> = (ex + 1..ex + 6).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    for t in &tiles {
        assert!(w.span.on[0][idx(t.0, t.1)]);
    }
}

use orders::check;

#[test]
fn a_cut_limb_crumbles_and_its_towers_fall() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 6).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    let gun = put(&mut w, 0, Kind::Epsilon, ex + 6, y - 1, 0);
    // Break the neck.
    combat::damage_bridge(&mut w, ex + 1, y, 10_000);
    w.refresh();
    assert!(!w.span.on[0][idx(ex + 4, y)]);
    run(&mut w, 30 * TPS);
    assert!(w.piece(gun).is_none(), "the gun fell when its tile crumbled");
    assert!((ex + 2..=ex + 6).all(|x| w.bridge(x, y).is_none()), "the whole limb crumbled");
    assert!(w.events.iter().any(|e| matches!(e, Ev::Fell { kind: Kind::Epsilon, .. })));
}

#[test]
fn towers_never_shoot_bridges_but_shoot_enemy_pieces() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 8).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    let gun = put(&mut w, 0, Kind::Epsilon, ex + 2, y - 1, 0);
    // An enemy bridge nearby, and later an enemy piece on it.
    let foe: Vec<(i32, i32)> = (ex + 3..=ex + 6).map(|x| (x, y + 2)).collect();
    for &(x, yy) in &foe {
        w.bridges[idx(x, yy)] = Some(Bridge { owner: 1, hp: HARD_HP, hard: true, group: 5, cut: -1 });
    }
    w.span.dirty = true;
    run(&mut w, 2 * TPS);
    for &(x, yy) in &foe {
        assert_eq!(w.bridge(x, yy).map(|b| b.hp), Some(HARD_HP), "bridges are never targets");
    }
    let lamp = w.spawn(1, Kind::Streetlamp, Faction::Electric, 0, ex + 4, y + 3, 0);
    w.finish(lamp);
    w.piece_mut(lamp).unwrap().hp = 40;
    run(&mut w, 3 * TPS);
    let _ = gun;
    assert!(w.piece(lamp).is_none() || w.piece(lamp).unwrap().hp < 40, "the needle shot the lamp");
}

#[test]
fn a_line_gun_is_blind_outside_its_line() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 12).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    // A Gamma facing east, and an enemy piece north of it (blind) and one east (hit).
    let g = put(&mut w, 0, Kind::Gamma, ex + 1, y - 1, 1);
    w.span.fields[0][idx(ex + 1, y - 1)] = 2;
    let north = w.spawn(1, Kind::Bastion, Faction::Marsh, 0, ex + 1, y - 6, 0);
    w.finish(north);
    w.piece_mut(north).unwrap().grow = 900;
    let (e, _) = combat::ray(&w, w.piece(g).unwrap(), 1, false, false);
    assert!(e.is_empty(), "nothing east yet");
    let east = w.spawn(1, Kind::Bastion, Faction::Marsh, 0, ex + 9, y - 1, 0);
    w.finish(east);
    // Something of its own to stand on.
    w.bridges[idx(ex + 10, y - 1)] = Some(Bridge { owner: 1, hp: HARD_HP, hard: true, group: 7, cut: -1 });
    w.span.dirty = true;
    w.refresh();
    combat::compute_sight(&mut w);
    let (e, _) = combat::ray(&w, w.piece(g).unwrap(), 1, false, false);
    assert_eq!(e, vec![east]);
}

#[test]
fn a_beta_mirror_turns_a_line() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 12).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    let g = put(&mut w, 0, Kind::Gamma, ex + 1, y - 1, 1);
    // A '/' mirror east of it turns an eastward shot north.
    put(&mut w, 0, Kind::Beta, ex + 5, y - 1, 0);
    let target = w.spawn(1, Kind::Bastion, Faction::Marsh, 0, ex + 5, y - 5, 0);
    w.finish(target);
    combat::compute_sight(&mut w);
    let (hit, path) = combat::ray(&w, w.piece(g).unwrap(), 1, false, false);
    assert_eq!(hit, vec![target], "path {path:?}");
}

#[test]
fn clashing_plans_cancel_both() {
    let mut w = world();
    let (wx, wy) = w.map.islets[2].well.unwrap();
    // Pretend both can reach the centre Well.
    for p in 0..2u8 {
        w.span.on[p as usize][idx(wx, wy)] = true;
    }
    let o = Order::Build { kind: Kind::Tap, look: Faction::Forms, x: wx, y: wy, facing: 0, anchor: None };
    let o1 = Order::Build { kind: Kind::Tap, look: Faction::Electric, x: wx, y: wy, facing: 0, anchor: None };
    let before = [w.players[0].light, w.players[1].light];
    w.resolve([&[o], &[o1]]);
    assert_eq!(w.occ[idx(wx, wy)], 0);
    assert_eq!([w.players[0].light, w.players[1].light], before);
}

#[test]
fn explosions_chain_through_packed_towers() {
    let mut w = world();
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 6).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    let a = put(&mut w, 0, Kind::Epsilon, ex + 2, y - 1, 0);
    let b = put(&mut w, 0, Kind::Epsilon, ex + 3, y - 1, 0);
    w.piece_mut(b).unwrap().hp = 30;
    combat::hurt(&mut w, a, 10_000, None);
    assert!(w.piece(b).is_none(), "the neighbour went up too");
}

#[test]
fn a_whole_game_runs_without_panicking() {
    let mut w = World::new(7, [Faction::Marsh, Faction::Carto]);
    for _ in 0..40 {
        w.resolve([&[], &[]]);
        w.fight();
    }
    assert_eq!(w.round, 40);
}


#[test]
fn a_marsh_spitter_builds_and_spits() {
    let mut w = World::new(3, [Faction::Marsh, Faction::Electric]);
    let (y, ex) = lane(&mut w, 14);
    let tiles: Vec<(i32, i32)> = (ex + 1..=ex + 8).map(|x| (x, y)).collect();
    lay(&mut w, 0, &tiles);
    let o = Order::Build { kind: Kind::Spitter, look: Faction::Marsh, x: ex + 1, y: y - 1, facing: 1, anchor: None };
    o.apply(&mut w, 0).unwrap();
    let id = w.occ[idx(ex + 1, y - 1)] - 1;
    run(&mut w, 10 * TPS);
    assert!(w.piece(id).unwrap().built, "the stream arrived");
    let lamp = w.spawn(1, Kind::Streetlamp, Faction::Electric, 0, ex + 10, y - 1, 0);
    w.finish(lamp);
    w.bridges[idx(ex + 11, y - 1)] = Some(Bridge { owner: 1, hp: HARD_HP, hard: true, group: 7, cut: -1 });
    w.span.dirty = true;
    w.events.clear();
    run(&mut w, 5 * TPS);
    assert!(w.events.iter().any(|e| matches!(e, Ev::Shot { shape: Shape::Lob, .. })), "it spat");
}
