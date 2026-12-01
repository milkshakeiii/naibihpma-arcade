//! Play a scenario headless with a scripted Elder and print how it goes.
//!     cargo run --release --bin probe            five seeds, the summary
//!     cargo run --release --bin probe -- 3 -v    one seed, every five minutes and the log
//! Options: --starfall, --bog or --underbrush (document 10's prototype, with --no-dread as its control); --ten (seeds 1 to 10), --twenty (11 to 30); the Elder: --none, --idle, --random, --heroes,
//! --sprawl, --smart, --plus (steady plus one rule), --everything, or the steady one without a lever: --without=guard|call|stumps|gear|order.

use hold::bot::{Bot, Lever, Style};
use hold::data::*;
use hold::world::{clock, Scen, World};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let verbose = args.iter().any(|a| a == "-v");
    let has = |s: &str| args.iter().any(|a| a == s);
    let style = if has("--none") {
        Style::NoRewards
    } else if has("--idle") {
        Style::Idle
    } else if has("--random") {
        Style::Random
    } else if has("--heroes") {
        Style::HeroesOnly
    } else if has("--sprawl") {
        Style::Sprawl
    } else if has("--smart") {
        Style::Smart
    } else if has("--plus") {
        Style::SteadyPlus
    } else if has("--everything") {
        Style::Everything
    } else if has("--focus-order") {
        Style::FocusOrder
    } else if has("--focus-big") {
        Style::FocusBig
    } else if has("--balanced") {
        Style::Balanced
    } else {
        Style::Steady
    };
    let without = args.iter().find_map(|a| a.strip_prefix("--without=")).map(|l| match l {
        "guard" => Lever::Guard,
        "call" => Lever::Call,
        "stumps" => Lever::Stumps,
        "gear" => Lever::Gear,
        "order" => Lever::Order,
        other => panic!("no lever {other}"),
    });
    let scen = if args.iter().any(|a| a == "--starfall") {
        Scen::Starfall
    } else if args.iter().any(|a| a == "--bog") {
        Scen::Bog
    } else if args.iter().any(|a| a == "--underbrush") {
        Scen::Underbrush
    } else {
        Scen::Hollow
    };
    let seeds: Vec<u64> = match args.get(1).and_then(|s| s.parse().ok()) {
        Some(s) => vec![s],
        None if has("--ten") => (1..=10).collect(),
        None if has("--twenty") => (11..=30).collect(),
        None => (1..=5).collect(),
    };
    let mut rows = Vec::new();
    let (mut won, mut lost, mut open) = (0, 0, 0);
    for seed in seeds {
        let mut w = World::new_in(seed, scen);
        // The Underbrush's control: the same scenario without the packs' dread.
        w.no_dread = has("--no-dread");
        w.keep_log = verbose;
        let mut bot = match without {
            Some(l) => Bot::without(l),
            None => Bot::new(style),
        };
        let limit = 75 * MINUTE;
        while w.over.is_none() && w.played() < limit {
            bot.step(&mut w);
            w.tick();
            if verbose && w.played() % (5 * MINUTE) == 0 {
                report(&w);
            }
            w.events.clear();
        }
        if verbose {
            for f in w.flags.iter().filter(|f| !f.done) {
                println!("open reward {:?} {:?} {} dew, takers {:?}: {}", f.kind, f.target, f.dew, f.takers.len(), w.candidate_summary(f.id));
            }
            let turtles: Vec<String> = w.cs.iter().filter(|c| c.alive() && c.kind == Kind::Turtle).map(|c| format!("{:?} hp{} {:?}", c.pos, c.hp(), c.task)).collect();
            println!("turtles: {turtles:?}");
            for c in w.cs.iter().filter(|c| c.alive() && c.hero()) {
                println!("  {} {:?} L{} {:?} at {:?}: {}", c.name, c.kind, c.level, c.gear, c.pos, c.said);
            }
            for (t, s) in w.log.iter() {
                println!("  {} {}", clock(*t), s);
            }
        }
        let result = match w.over {
            Some(true) => format!("WON at {}", clock(w.played())),
            Some(false) => format!("LOST at {}", clock(w.played())),
            None => "unfinished at 75:00".into(),
        };
        match w.over {
            Some(true) => won += 1,
            Some(false) => lost += 1,
            None => open += 1,
        }
        let held = w.chronicle.iter().filter(|r| matches!(r, hold::world::Rec::Assault { held: true, .. })).count();
        let fell = w.chronicle.iter().filter(|r| matches!(r, hold::world::Rec::Assault { held: false, .. })).count();
        let lost = w.chronicle.iter().filter(|r| matches!(r, hold::world::Rec::Lost { .. })).count();
        let heroes = w.chronicle.iter().filter(|r| matches!(r, hold::world::Rec::Fell { hero: true, .. })).count();
        // Each assault in turn: its force's first letter, its size, + held or - not.
        let seq: Vec<String> = w
            .chronicle
            .iter()
            .filter_map(|r| if let hold::world::Rec::Assault { held, size, force, target, .. } = r { Some(format!("{}{}{}{}", &format!("{force:?}")[..1], size, if *held { "+" } else { "-" }, if *held { String::new() } else { format!("({})", &format!("{target:?}")[..4.min(format!("{target:?}").len())]) })) } else { None })
            .collect();
        println!("seed {seed}: {result}; deaths {}, kills {}; assaults held {held} fell {fell}; buildings lost {lost}; heroes died {heroes}  {}", w.stats.deaths, w.stats.kills, seq.join(" "));
        rows.push(w);
    }
    println!("won {won}, lost {lost}, unfinished {open}");
    let keys = [
        "IRONCAP CAVE built",
        "first CAP INGOT picked",
        "STAR POND built",
        "first IRON SPEAR bought",
        "first SPOTTED CAP picked",
        "first AXOLOTL hatched",
        "SPAWNING POOL built",
        "first BULLFROG hatched",
        "THE OLM'S CAVE built",
        "first THE OLM hatched",
    ];
    println!();
    for k in keys {
        let mut line = format!("{k:28}");
        for w in &rows {
            line += &format!(" {:>7}", w.stats.at(k).map_or("--".into(), clock));
        }
        println!("{line}");
    }
}

fn report(w: &World) {
    let hall = w.hall().map(|h| w.b(h).has(Item::Dew)).unwrap_or(0);
    let mut kinds: Vec<(Kind, usize)> = Vec::new();
    for c in w.cs.iter().filter(|c| c.alive()) {
        if let Some(e) = kinds.iter_mut().find(|e| e.0 == c.kind) {
            e.1 += 1;
        } else {
            kinds.push((c.kind, 1));
        }
    }
    kinds.sort();
    let hold = w.hold_count();
    let nests = w.bs.iter().filter(|b| !b.dead && matches!(b.kind, BKind::Nest | BKind::LoneNest)).count();
    let heroes: Vec<String> = w.cs.iter().filter(|c| c.alive() && c.hero()).map(|c| format!("{}{}:{}", &c.name[..2.min(c.name.len())], c.level, c.purse)).collect();
    let stars = if w.starfall() {
        let lying = w.ground.iter().filter(|g| !g.gone && hold::world::is_orb(g.item)).count();
        let held = |k: BKind| -> i32 { w.bs.iter().filter(|b| !b.dead && b.kind == k).map(|b| b.has(Item::SunOrb) + b.has(Item::ClargentOrb) + b.has(Item::MeteorOrb)).sum() };
        let herons = w.cs.iter().filter(|c| c.alive() && c.orb.is_some()).count();
        format!(" pond {} lying {lying} roost {} stones {} herons {herons} fallen {}", w.pond_stars(), held(BKind::CrowRoost), held(BKind::GorfStone), w.sky.fallen)
    } else {
        String::new()
    };
    println!(
        "{} dew {hall:4} buildings {hold:2} nests {nests}{stars} {:?}\n      heroes {}",
        clock(w.played()),
        kinds.iter().map(|(k, n)| format!("{}{}", &format!("{k:?}")[..3], n)).collect::<Vec<_>>(),
        heroes.join(" ")
    );
}
