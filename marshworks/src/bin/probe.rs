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
    let random = args.iter().any(|a| a == "--random");
    let campaign = args.iter().any(|a| a == "--campaign");
    let mut cbot = marshworks::bot::CampaignBot::new();
    let scripted = args.iter().any(|a| a == "--plan") || random;
    let mut w = World::new(seed);
    if args.iter().any(|a| a == "--sandbox") {
        sandbox(&mut w);
    }
    let mut b = Board::default();
    let mut bot = if random { marshworks::bot::Bot::random(seed) } else { marshworks::bot::Bot::new() };
    let ticks = mins * 60 * TPS;
    let t0 = std::time::Instant::now();
    for t in 0..ticks {
        if scripted {
            bot.step(&mut w);
        }
        if campaign {
            let before = cbot.chapter;
            cbot.step(&mut w);
            if cbot.chapter != before {
                println!("  >> chapter {} done at {}:{:02}", before + 1, t / TPS / 60, t / TPS % 60);
            }
        }
        sim::tick(&mut w, &mut b);
        if (t + 1) % (30 * TPS) == 0 {
            let folk = w.folk.iter().filter(|f| !f.gone).count();
            let ground = w.ground.iter().flatten().count();
            let built = w.sites.iter().filter(|s| s.built && !s.dead).count();
            let plans = w.sites.iter().filter(|s| !s.built && !s.dead).count();
            let known = w.known.iter().filter(|k| **k).count();
            let meals: i32 = w.sites.iter().filter(|s| !s.dead && SITES[s.def].accepts == "food").flat_map(|s| s.store.iter()).map(|i| GOODS[i.g as usize].food as i32).sum();
            println!(
                "{:>3}:{:02} day {:>2} {:?} renown {:>5} meals {:>3} folk {:>2} jobs {:>3} (open {:>3}) made {:>4} pushes {:>5} sold {:>3} ground {:>3} built {:>2} plans {:>2} known {:>3} stolen {} flooded {} left {} works {}",
                (t + 1) / TPS / 60, (t + 1) / TPS % 60, w.day(), w.season(), w.renown, meals, folk, b.jobs.len(),
                b.jobs.iter().filter(|j| j.who == 0).count(), w.stats.made, w.stats.pushes, w.stats.sold, ground, built, plans, known,
                w.stats.stolen, w.stats.flooded, w.stats.left, w.works_done()
            );
            if args.iter().any(|a| a == "--mix") {
                let mut h: std::collections::BTreeMap<String, usize> = Default::default();
                for f in w.folk.iter().filter(|f| !f.gone) {
                    let k = if f.asleep { "asleep".to_string() } else if f.leaving { "leaving".into() } else {
                        b.job(f.job).map(|j| match &j.kind {
                            JobKind::Haul { site, .. } => format!("haul>{}", SITES[w.sites[*site].def].kind as u8),
                            JobKind::Tool { .. } => "tool".into(),
                            JobKind::Gather { .. } => "gather".into(),
                            JobKind::Craft { .. } => "craft".into(),
                            JobKind::Build { .. } => "build".into(),
                            JobKind::Guard { .. } => "guard".into(),
                        }).unwrap_or_else(|| if f.fed < 0 { "idle-hungry".into() } else { "idle".into() })
                    };
                    *h.entry(k).or_default() += 1;
                }
                let open: std::collections::BTreeMap<String, usize> = b.jobs.iter().filter(|j| j.who == 0).fold(Default::default(), |mut m, j| { *m.entry(format!("{:?}", std::mem::discriminant(&j.kind)).chars().take(0).collect::<String>() + match j.kind { JobKind::Haul{..} => "haul", JobKind::Gather{..} => "gather", JobKind::Craft{..} => "craft", JobKind::Build{..} => "build", JobKind::Tool{..} => "tool", JobKind::Guard{..} => "guard" }).or_default() += 1; m });
                println!("    mix {:?} open {:?}", h, open);
            }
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
                        println!("    site {:<16} built {} tools {:?} cur {:?} hopper {}/{} pending {} made {} waiting {}", d.id, s.built, s.tools.iter().map(|t| (GOODS[t.g as usize].id, t.dur as i32)).collect::<Vec<_>>(),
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
                for j in &b.jobs {
                    if let JobKind::Craft { site } | JobKind::Build { site } = j.kind {
                        println!("      {} job {} who {} prio {} age {}", if matches!(j.kind, JobKind::Craft{..}) {"craft"} else {"build"}, SITES[w.sites[site].def].id, j.who, j.prio, w.t - j.t);
                    }
                }
                let mut dem: Vec<String> = b.demand.iter().take(12).map(|(r, p, _)| match r {
                    marshworks::sim::Req::Tags(t) => format!("[{}]:{}", t.iter().map(|x| TAGS[*x as usize]).collect::<Vec<_>>().join("+"), p),
                    marshworks::sim::Req::Good(g) => format!("{}:{}", GOODS[*g as usize].id, p),
                    o => format!("{:?}:{}", o, p) }).collect();
                let blocked: Vec<String> = b.blocked.iter().map(|(r, si)| format!("{}<-{}", r.icon_good().min(GOODS.len() as u16 - 1).to_string().replace(&r.icon_good().to_string(), GOODS.get(r.icon_good() as usize).map(|g| g.id).unwrap_or("?")), SITES[w.sites[*si].def].id)).collect();
                println!("    blocked {}", blocked.join(" "));
                println!("    open {:?}", b.open_demand.iter().map(|(r, p, si)| format!("{}:{}<-{}", GOODS.get(r.icon_good() as usize).map(|g| g.id).unwrap_or("?"), p, SITES[w.sites[*si].def].id)).collect::<Vec<_>>());
                {
                    let logs: Vec<_> = w.land.wilds.iter().enumerate().filter(|(_, wl)| wl.x >= 0 && GOODS[wl.g as usize].tags.contains(&tag("log"))).collect();
                    let ripe = logs.iter().filter(|(i, _)| marshworks::sim::wild_is_ripe(&w, *i)).count();
                    let reach = logs.iter().filter(|(i, wl)| marshworks::sim::wild_is_ripe(&w, *i) && w.reachable(wl.x, wl.y)).count();
                    println!("    log trees {} ripe {} ripe+reachable {}", logs.len(), ripe, reach);
                }
                if let Some(c) = w.sites.iter().find(|s| SITES[s.def].id == "carpenter") {
                    let wl = good("waist_loom");
                    println!("    carpenter: loom feasible {} skip {} until {} t {} makeable bamboo {} log {}", marshworks::sim::feasible(&b, &SITES[c.def], wl), c.skip, c.skip_until, w.t, b.makeable[good("arrow_bamboo") as usize] || b.makeable[good("moso_bamboo") as usize], b.makeable[good("pine_log") as usize]);
                }
                dem.dedup();
                println!("    demand {}", dem.join(" "));
            }
        }
        if w.lost || w.won {
            println!("{} at {} min", if w.won { "WON" } else { "LOST" }, t / TPS / 60);
            break;
        }
    }
    if let Some(k) = args.iter().position(|a| a == "--find") {
        let g = good(&args[k + 1]);
        for y in 0..marshworks::map::MH { for x in 0..marshworks::map::MW { if w.item(x, y).map_or(false, |i| i.g == g) { println!("  ground ({x},{y}) role {:?}", w.role_at(x, y)); } } }
        for s in &w.sites { for i in s.store.iter().chain(s.tools.iter()).chain(s.pending.iter()) { if i.g == g { println!("  in {} dur {}", SITES[s.def].id, i.dur); } } }
        for f in &w.folk { for i in f.hands.iter() { if i.g == g { println!("  hand of {} gone {} job {}", f.name, f.gone, f.job); } } }
        println!("  made {}", w.made[g as usize]);
    }
    if let Some(k) = args.iter().position(|a| a == "--wild") {
        let wi: usize = args[k + 1].parse().unwrap();
        let wl = &w.land.wilds[wi];
        println!("wild {wi}: {} {} at ({},{}) ter {:?} reach {} stand {} item {:?} site {:?} role {:?}", wl.feature, GOODS[wl.g as usize].id, wl.x, wl.y, w.ter(wl.x, wl.y), w.reachable(wl.x, wl.y), w.stand_ok(wl.x, wl.y), w.item(wl.x, wl.y).map(|i| GOODS[i.g as usize].id), w.site_of(wl.x, wl.y), w.role_at(wl.x, wl.y));
        for (a, c) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (x, y) = (wl.x + a, wl.y + c);
            println!("  nb ({x},{y}) ter {:?} stand {} item {:?} reach {}", w.ter(x, y), w.stand_ok(x, y), w.item(x, y).map(|i| GOODS[i.g as usize].id), w.reach[marshworks::map::idx(x, y)]);
        }
    }
    if let Some(k) = args.iter().position(|a| a == "--site") {
        let si: usize = args[k + 1].parse().unwrap();
        let s = &w.sites[si];
        println!("site {si}: {} at ({},{}) built {} dead {} pad {:?}", SITES[s.def].id, s.x, s.y, s.built, s.dead, marshworks::world::site_tiles(&SITES[s.def], s.x, s.y).ins);
    }
    if args.iter().any(|a| a == "--ground") {
        let mut h: std::collections::BTreeMap<String, usize> = Default::default();
        for y in 0..marshworks::map::MH { for x in 0..marshworks::map::MW {
            if let Some(it) = w.item(x, y) {
                *h.entry(format!("{}@{:?}", GOODS[it.g as usize].id, w.role_at(x, y))).or_default() += 1;
            }
        }}
        let mut v: Vec<_> = h.into_iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        println!("ground: {:?}", &v[..v.len().min(30)]);
        let bins: Vec<usize> = w.sites.iter().filter(|s| !s.dead && SITES[s.def].kind == SiteKind::Store).map(|s| s.store.len()).collect();
        println!("bins {:?}", bins);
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
    let mut ch = 0;
    while ch < marshworks::campaign::CHAPTERS.len() && marshworks::campaign::CHAPTERS[ch].goals.iter().all(|g| marshworks::campaign::done(&w, *g)) {
        ch += 1;
    }
    println!("chapters done (by end state): {ch}");
    eprintln!("{:.2}s for {} ticks", t0.elapsed().as_secs_f32(), ticks);
}

/// Every kind of building, built, round the start; forty folk; full stores. The plinths' wants then
/// pull the whole tree through the town.
fn sandbox(w: &mut World) {
    use marshworks::bot::Bot;
    w.renown = 100_000;
    for (d, sd) in SITES.iter().enumerate() {
        if sd.start || matches!(sd.kind, SiteKind::Road | SiteKind::Bridge | SiteKind::Dike | SiteKind::Hall) {
            continue;
        }
        let n = if matches!(sd.id, "paddy" | "field" | "bin" | "house" | "grove" | "woodlot" | "fibre_field") { 3 } else { 1 };
        for _ in 0..n {
            if let Some((x, y)) = Bot::spot(w, d) {
                w.add_site(d, x, y, true);
            } else {
                eprintln!("no room for {}", sd.id);
            }
        }
    }
    let (sx, sy) = w.land.start;
    for k in 0..40 {
        let kind = KINDS[k % KINDS.len()];
        let f = w.make_folk(kind, sx + (k as i32 % 8) - 4, sy - 1);
        w.folk.push(f);
    }
    if let Some(gi) = w.sites.iter().position(|s| SITES[s.def].id == "granary") {
        for _ in 0..80 {
            let id = w.new_id();
            let it = marshworks::econ::plain(id, good("hulled_grain"));
            w.sites[gi].store.push(it);
        }
    }
}
