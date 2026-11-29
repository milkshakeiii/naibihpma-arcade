//! Run the town headless and print what happens: `probe [seed] [minutes] [-v] [--plan]`.
//! --plan lays out a scripted set of buildings at the start (see `bot.rs`).
use marshworks::defs::*;
use marshworks::sim::{self, Board, JobKind};
use marshworks::world::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mins: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let verbose = args.iter().any(|a| a == "-v");
    let scripted = args.iter().any(|a| a == "--plan");
    let mut w = World::new(seed);
    let mut b = Board::default();
    let mut bot = marshworks::bot::Bot::new();
    let ticks = mins * 60 * TPS;
    let t0 = std::time::Instant::now();
    for t in 0..ticks {
        if scripted {
            bot.step(&mut w);
        }
        sim::tick(&mut w, &mut b);
        if (t + 1) % (30 * TPS) == 0 {
            let folk = w.folk.iter().filter(|f| !f.gone).count();
            let ground = w.ground.iter().flatten().count();
            let built = w.sites.iter().filter(|s| s.built && !s.dead).count();
            let plans = w.sites.iter().filter(|s| !s.built && !s.dead).count();
            let known = w.known.iter().filter(|k| **k).count();
            println!(
                "{:>3}:{:02} day {:>2} {:?} renown {:>5} folk {:>2} jobs {:>3} (open {:>3}) made {:>4} pushes {:>5} sold {:>3} ground {:>3} built {:>2} plans {:>2} known {:>3} stolen {} flooded {} left {} works {}",
                (t + 1) / TPS / 60, (t + 1) / TPS % 60, w.day(), w.season(), w.renown, folk, b.jobs.len(),
                b.jobs.iter().filter(|j| j.who == 0).count(), w.stats.made, w.stats.pushes, w.stats.sold, ground, built, plans, known,
                w.stats.stolen, w.stats.flooded, w.stats.left, w.works_done()
            );
            if verbose {
                for f in w.folk.iter().filter(|f| !f.gone) {
                    let j = b.job(f.job).map(|j| match &j.kind {
                        JobKind::Haul { item, site, .. } => format!("haul #{item} -> {}", SITES[w.sites[*site].def].id),
                        JobKind::Tool { site, .. } => format!("tool -> {}", SITES[w.sites[*site].def].id),
                        JobKind::Gather { g, .. } => format!("gather {}", GOODS[*g as usize].id),
                        JobKind::Craft { site } => format!("craft {:?} at {}", w.sites[*site].current.map(|g| GOODS[g as usize].id), SITES[w.sites[*site].def].id),
                        JobKind::Build { site } => format!("build {}", SITES[w.sites[*site].def].id),
                        JobKind::Guard { .. } => "guard".to_string(),
                    }).unwrap_or_else(|| "-".into());
                    println!("    {:<8} {:<16} ({:>3},{:>3}) fed {:>2} {:?} {}", f.name, kind_def(f.kind).name, f.x, f.y, f.fed, f.bubble, j);
                }
                for s in w.sites.iter().filter(|s| !s.dead) {
                    let d = &SITES[s.def];
                    if d.kind == SiteKind::Work || !s.built {
                        println!("    site {:<16} built {} cur {:?} hopper {}/{} pending {} made {} waiting {}", d.id, s.built,
                            s.current.map(|g| GOODS[g as usize].id), s.hopper.iter().flatten().count(), s.hopper.len(), s.pending.len(), s.made,
                            if s.waiting == NO_GOOD { "-" } else { GOODS[s.waiting as usize].id });
                    }
                }
                if args.iter().any(|a| a == "--why") {
                    let mut pl = marshworks::plan::Planner::default();
                    for j in &b.jobs {
                        if let JobKind::Haul { item, from, site } = &j.kind {
                            let at = match from { marshworks::sim::Src::Ground(x, y) => (*x, *y), marshworks::sim::Src::Bin(_) => continue };
                            let s = &w.sites[*site];
                            let pad = marshworks::world::site_tiles(&SITES[s.def], s.x, s.y).ins.first().copied().unwrap_or((s.x, s.y));
                            let here = w.item(at.0, at.1).map(|i| i.id == *item).unwrap_or(false);
                            let me = w.folk.iter().find(|f| f.id == j.who).map(|f| (f.x, f.y)).unwrap_or((at.0 + 1, at.1));
                            let plan = pl.push(&w, me, at, pad, 3, Some(30), 20000);
                            println!("      job {} #{item} at {:?} (there {}) -> {} pad {:?} role {:?} plan {:?}", j.id, at, here, SITES[s.def].id, pad, w.role_at(pad.0, pad.1), plan.map(|m| m.len()));
                        }
                    }
                }
                let mut dem: Vec<String> = b.demand.iter().take(12).map(|(r, p, _)| format!("{:?}:{}", r, p)).collect();
                dem.dedup();
                println!("    demand {}", dem.join(" "));
            }
        }
        if w.lost || w.won {
            println!("{} at {} min", if w.won { "WON" } else { "LOST" }, t / TPS / 60);
            break;
        }
    }
    if let Some(k) = args.iter().position(|a| a == "--ascii") {
        let cx: i32 = args[k + 1].parse().unwrap();
        let cy: i32 = args[k + 2].parse().unwrap();
        for y in cy - 14..cy + 14 {
            let mut line = String::new();
            for x in cx - 30..cx + 30 {
                use marshworks::world::Role;
                let c = if !marshworks::map::inside(x, y) { ' ' }
                    else if w.folk.iter().any(|f| !f.gone && f.x == x && f.y == y) { '@' }
                    else if w.item(x, y).is_some() { '$' }
                    else { match w.role_at(x, y) {
                        Role::Foot => '#', Role::In => 'i', Role::Out => 'o', Role::Door => 'd', Role::Crop => ',',
                        Role::None => if w.wild_of(x, y).is_some() { 'T' } else { match w.ter(x, y) {
                            marshworks::map::Ter::Water | marshworks::map::Ter::Deep => '~', marshworks::map::Ter::Shallow => '-',
                            marshworks::map::Ter::Hill => '^', marshworks::map::Ter::Marsh => '"', marshworks::map::Ter::Mud => ':', marshworks::map::Ter::Sand => '.', _ => ' ' } } } };
                line.push(c);
            }
            println!("{:>3} {}", y, line);
        }
    }
    eprintln!("{:.2}s for {} ticks", t0.elapsed().as_secs_f32(), ticks);
}
