//! Headless matches between scripted players.
//!     cargo run --release --bin probe -- [options]
//!   --a forms|electric|...   player 0's faction (default: every faction in turn)
//!   --b forms|...            player 1's faction (default: every faction in turn)
//!   --style0 steady|random|idle, --style1 ...   (default steady vs steady)
//!   --without0 facing|walls|sources|patience|spacing|expansion|signature
//!   --seeds N (default 4), --rounds N (default 300), -v (a line every 20 rounds)
//!   --matrix  every faction against every other, steady vs steady

use worldspan::bot::{Bot, Style, Without};
use worldspan::data::{Faction, FACTIONS};
use worldspan::sim::World;

fn faction(s: &str) -> Faction {
    *FACTIONS.iter().find(|f| f.key() == s).unwrap_or_else(|| panic!("unknown faction {s}"))
}
fn style(s: &str) -> Style {
    match s {
        "random" => Style::Random,
        "idle" => Style::Idle,
        _ => Style::Steady,
    }
}
fn without(s: &str) -> Without {
    match s {
        "facing" => Without::Facing,
        "walls" => Without::Walls,
        "sources" => Without::Sources,
        "patience" => Without::Patience,
        "spacing" => Without::Spacing,
        "expansion" => Without::Expansion,
        "signature" => Without::Signature,
        _ => Without::Nothing,
    }
}

pub struct Res {
    pub winner: Option<Option<u8>>,
    pub rounds: i32,
    pub light: [i32; 2],
    pub pieces: [usize; 2],
    pub income: [i32; 2],
}

fn play(seed: u64, f: [Faction; 2], s: [Style; 2], wo: [Without; 2], rounds: i32, verbose: bool) -> Res {
    let mut w = World::new(seed, f);
    let mut shots: std::collections::BTreeMap<String, i32> = Default::default();
    let mut bots = [Bot::new(s[0], seed).without(wo[0]), Bot::new(s[1], seed + 99).without(wo[1])];
    while w.winner.is_none() && w.round < rounds {
        let a = bots[0].plan(&w, 0);
        let b = bots[1].plan(&w, 1);
        w.resolve([&a, &b]);
        w.fight();
        for e in &w.events {
            if let worldspan::sim::Ev::Shot { owner, kind, .. } = e {
                *shots.entry(format!("P{owner} {kind:?}")).or_insert(0) += 1;
            }
            if let worldspan::sim::Ev::Hit { .. } = e {}
        }
        w.events.clear();
        if std::env::args().any(|a| a == format!("--dump={}", w.round)) {
            println!("{}", w.ascii());
            for pl in 0..2u8 {
                let f = w.faction(pl);
                for &k in f.roster() {
                    let mut why = std::collections::BTreeMap::new();
                    for y in 0..worldspan::sim::MAP_H {
                        for x in 0..worldspan::sim::MAP_W {
                            let o = worldspan::sim::Order::Build { kind: k, look: f, x, y, facing: 1, anchor: None };
                            let r = worldspan::sim::orders::check(&w, pl, &o);
                            if r != Err(worldspan::sim::orders::No::Blocked) && r != Err(worldspan::sim::orders::No::NotTouching) {
                                *why.entry(format!("{:?}", r)).or_insert(0) += 1;
                            }
                        }
                    }
                    println!("P{pl} {k:?}: {why:?}");
                }
                println!("P{pl} light {}", w.players[pl as usize].light);
                for q in w.pieces.iter().filter(|q| q.owner == pl && q.stats().shape == worldspan::data::Shape::Line) {
                    let (h, path) = worldspan::sim::combat::ray(&w, q, 1, false, false);
                    println!("  {:?} at {},{} facing {} built {} hits {:?} path end {:?}", q.kind, q.x, q.y, q.facing, q.built, h, path.last());
                }
                if let Some(c) = w.core(1 - pl) {
                    println!("  rival core at {},{} charted {} now {} seen {}", c.x, c.y, c.charted, w.tick, worldspan::sim::combat::seen_by(&w, pl, c));
                }
                for q in w.pieces.iter().filter(|q| q.owner == pl && q.kind == worldspan::data::Kind::Dish) {
                    println!("  dish at {},{} built {}", q.x, q.y, q.built);
                }
            }
        }
        if verbose && w.round % 20 == 0 {
            let cnt = |p: u8| w.pieces.iter().filter(|q| q.owner == p && !q.mobile).count();
            let hp = |p: u8| w.core(p).map(|c| c.hp).unwrap_or(0);
            println!(
                "  r{:3}  P0 light {:5} inc {:6} pieces {:3} core {:4} | P1 light {:5} inc {:6} pieces {:3} core {:4}",
                w.round, w.players[0].light, w.players[0].income, cnt(0), hp(0), w.players[1].light, w.players[1].income, cnt(1), hp(1)
            );
        }
    }
    if verbose {
        println!("  shots: {shots:?}");
        let mut kinds: std::collections::BTreeMap<String, i32> = Default::default();
        for q in &w.pieces {
            *kinds.entry(format!("P{} {:?}", q.owner, q.kind)).or_insert(0) += 1;
        }
        println!("  pieces: {kinds:?}");
    }
    Res {
        winner: w.winner,
        rounds: w.round,
        light: [w.players[0].light, w.players[1].light],
        pieces: [0, 1].map(|p| w.pieces.iter().filter(|q| q.owner == p && !q.mobile).count()),
        income: [w.players[0].income, w.players[1].income],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let seeds: u64 = get("--seeds").and_then(|s| s.parse().ok()).unwrap_or(4);
    let rounds: i32 = get("--rounds").and_then(|s| s.parse().ok()).unwrap_or(300);
    let verbose = args.iter().any(|a| a == "-v");
    let s = [style(&get("--style0").unwrap_or_default()), style(&get("--style1").unwrap_or_default())];
    let wo = [without(&get("--without0").unwrap_or_default()), without(&get("--without1").unwrap_or_default())];
    let a_list: Vec<Faction> = get("--a").map(|x| vec![faction(&x)]).unwrap_or(FACTIONS.to_vec());
    let b_list: Vec<Faction> = get("--b").map(|x| vec![faction(&x)]).unwrap_or(FACTIONS.to_vec());
    let matrix = args.iter().any(|a| a == "--matrix");
    let mut total = [0, 0, 0, 0];
    let mut per: std::collections::BTreeMap<&str, (i32, i32)> = Default::default();
    for &fa in &a_list {
        let mut row = String::new();
        for &fb in &b_list {
            if !matrix && get("--b").is_none() && get("--a").is_none() && fa != fb {
                continue;
            }
            let mut wins = [0, 0, 0, 0];
            let mut len = 0;
            for seed in 0..seeds {
                if verbose {
                    println!("{} vs {} seed {}", fa.key(), fb.key(), seed);
                }
                let r = play(seed, [fa, fb], s, wo, rounds, verbose);
                len += r.rounds;
                if fa != fb {
                    let e = per.entry(fa.key()).or_default();
                    e.1 += 1;
                    let e = per.entry(fb.key()).or_default();
                    e.1 += 1;
                    match r.winner {
                        Some(Some(0)) => per.get_mut(fa.key()).unwrap().0 += 1,
                        Some(Some(_)) => per.get_mut(fb.key()).unwrap().0 += 1,
                        _ => {}
                    }
                }
                match r.winner {
                    Some(Some(0)) => wins[0] += 1,
                    Some(Some(_)) => wins[1] += 1,
                    Some(None) => wins[2] += 1,
                    None => wins[3] += 1,
                }
                if verbose {
                    println!("  -> {:?} after {} rounds, income {:?}, pieces {:?}", r.winner, r.rounds, r.income, r.pieces);
                }
            }
            for i in 0..4 {
                total[i] += wins[i];
            }
            if matrix {
                row.push_str(&format!(" {}-{}{}", wins[0], wins[1], if wins[3] > 0 { format!("({})", wins[3]) } else { String::new() }));
            } else {
                println!("{:>9} vs {:<9} P0 wins {}  P1 wins {}  draws {}  unfinished {}  avg rounds {}", fa.key(), fb.key(), wins[0], wins[1], wins[2], wins[3], len / seeds as i32);
            }
        }
        if matrix {
            println!("{:>9}:{}", fa.key(), row);
        }
    }
    println!("total: P0 {} P1 {} draws {} unfinished {}", total[0], total[1], total[2], total[3]);
    if matrix {
        for (k, (wins, games)) in per {
            println!("  {k:>9}: won {wins} of {games}");
        }
    }
}
