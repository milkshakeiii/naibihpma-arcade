//! Write a screenshot of the game after a scripted start, for checking the look headless.
//!     cargo run --release --bin snap -- <scene> out.ppm
//! Scenes: title, start (the guided start), hold (ten minutes in, no lesson), night, stock, info,
//! made (the next item a workshop finishes, its icon rising), dew (a refused reward and the
//! Hall's set-aside dew), hero (the most practised hero's panel), scouts (a Lookout, its leopard frogs and a dew fountain), declared and attack (an assault coming, and under way), hatch (the Toad
//! Hall waiting for a toad's price).
//! Prefix any scene with `sf-` for Starfall (`sf-start`, `sf-night`, `sf-lit`) or `bg-` for Gorf's bog, and add `x,y` to
//! centre the view on a square.

use hold::art::palette;
use hold::fb::{FB_H, FB_W};
use hold::game::{Game, In, Mode, Screen};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scene = args.get(1).map(String::as_str).unwrap_or("hold");
    let out = args.get(2).map(String::as_str).unwrap_or("snap.ppm");
    let at: Option<(i32, i32)> = args.get(3).and_then(|s| s.split_once(',')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
    let mut g = Game::new(5);
    let scene = match (scene.strip_prefix("sf-"), scene.strip_prefix("bg-")) {
        (Some(rest), _) => {
            g.set_scen(hold::world::Scen::Starfall);
            rest
        }
        (_, Some(rest)) => {
            g.set_scen(hold::world::Scen::Bog);
            rest
        }
        _ => scene,
    };
    match scene {
        "title" => {}
        "start" => {
            g.push(In::Char('s'));
            let n = if g.world.starfall() { 167 } else { 60 };
            for _ in 0..n {
                g.frame();
            }
        }
        _ => {
            g.push(In::Char('s'));
            g.frame();
            g.lesson = hold::game::Lesson::Done;
            g.world.lesson = false;
            let mut bot = hold::bot::Bot::new(hold::bot::Style::Steady);
            let mins = match scene { "night" => 4, "day" => 2, "late" => 25, "daot" => 20, "cloudy" => 12, "lit" => 0, "hatch" => 1, _ => 10 };
            while g.world.played() < mins * 900 + 60 || scene == "lit" && !g.world.sky.lit && g.world.played() < 60 * 900 {
                bot.step(&mut g.world);
                g.world.tick();
                g.world.events.clear();
            }
            if scene == "stock" {
                let b = g.world.find_bld(hold::data::BKind::ToadHall).unwrap();
                g.sel = hold::game::Sel::B(b);
                g.mode = Mode::Stock(b);
            }
            if scene == "info" {
                g.mode = Mode::Info(hold::game::Info::Heroes);
            }
            if scene == "daot" {
                // Daot at work: run on until it's making something, then look at it.
                for _ in 0..50 * 900 {
                    bot.step(&mut g.world);
                    g.world.tick();
                    g.world.events.clear();
                    if g.world.cs.iter().any(|c| c.alive() && c.kind == hold::data::Kind::Daot && matches!(c.task, hold::world::Task::Craft { until, .. } if until > 0)) {
                        break;
                    }
                }
                if let Some(c) = g.world.cs.iter().find(|c| c.alive() && c.kind == hold::data::Kind::Daot).map(|c| (c.id, c.pos)) {
                    g.sel = hold::game::Sel::C(c.0);
                    g.centre_on(c.1);
                }
                // DAOT_FRAMES lets a second snapshot catch another moment of its work.
                let extra: usize = std::env::var("DAOT_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
                for _ in 0..extra {
                    g.frame();
                }
            }
            if scene == "scouts" || scene == "scouts-dry" {
                // A Lookout with its leopard frogs and a dew fountain beside the Hall.
                use hold::data::{BKind, Kind, Team};
                let w = &mut g.world;
                let hc = w.b(w.hall().unwrap()).centre();
                let p = w.free_near((hc.0 + 5, hc.1 + 4));
                let look = w.place_bld(BKind::Lookout, p, true);
                let p = w.free_near((hc.0 - 5, hc.1 + 4));
                let f = w.place_bld(BKind::DewFountain, p, true);
                if scene == "scouts-dry" {
                    w.toggle_flow(f);
                }
                let lc = w.b(look).centre();
                for k in 0..3 {
                    let q = w.free_near((lc.0 - 2 + 2 * k, lc.1 + 3));
                    w.spawn_at(Kind::LeopardFrog, Some(look), q, Team::Hold);
                }
                for _ in 0..30 {
                    w.tick();
                    w.events.clear();
                }
                g.look_at(hc);
            }
            if scene == "hero" {
                // The most practised hero, selected, to show its panel and experience bar.
                if let Some(c) = g.world.cs.iter().filter(|c| c.alive() && c.hero()).max_by_key(|c| (c.level, c.xp)).map(|c| (c.id, c.pos)) {
                    g.sel = hold::game::Sel::C(c.0);
                    g.centre_on(c.1);
                }
            }
            if scene == "lit" {
                for _ in 0..400 {
                    bot.step(&mut g.world);
                    g.world.tick();
                    g.world.events.clear();
                }
            }
            if scene == "declared" || scene == "attack" {
                // The next assault: declared (its line and countdown), or under way (herons,
                // bubbles, the stump). Steps frame by frame so the screen's own state follows.
                let launched = |g: &Game| g.world.assaults.iter().any(|a| !a.done && !a.herons.is_empty());
                let declared = |g: &Game| g.world.assaults.iter().any(|a| !a.done);
                for _ in 0..40 * 900 {
                    bot.step(&mut g.world);
                    g.frame();
                    if scene == "declared" && declared(&g) || scene == "attack" && launched(&g) {
                        break;
                    }
                }
                if scene == "attack" {
                    for _ in 0..90 {
                        bot.step(&mut g.world);
                        g.frame();
                    }
                }
                let target = g.world.assaults.iter().rev().find(|a| !a.done).map(|a| a.target);
                if let Some(b) = target {
                    let c = g.world.b(b).centre();
                    g.look_at(if scene == "declared" { (c.0 + 8, c.1) } else { c });
                }
            }
            if scene == "build" || scene == "build-chorus" || scene == "build-pond" {
                // The build menu from the Hall (or the Chorus Log, or the Star Pond), at ten minutes.
                let k = match scene { "build" => hold::data::BKind::Hall, "build-pond" => hold::data::BKind::StarPond, _ => hold::data::BKind::ChorusLog };
                let b = g.world.find_bld(k).unwrap();
                g.sel = hold::game::Sel::B(b);
                g.mode = Mode::BuildMenu(b);
            }
            if scene == "spot" {
                // A fern of the Hall's selected, at 4X, with dew set aside for a site.
                let hall = g.world.hall().unwrap();
                let k = g.world.spots.iter().position(|s| s.owner == hall).unwrap();
                g.sel = hold::game::Sel::Spot(k);
                g.look_at(g.world.spots[k].pos);
                g.speed = 2;
            }
            if scene == "haunt" {
                // The first wisp procession haunting its target, one of its wisps selected.
                use hold::world::Force;
                let haunting = |g: &Game| g.world.assaults.iter().find(|a| !a.done && a.force == Force::Wisps && !a.herons.is_empty()).map(|a| a.target).filter(|t| g.world.haunted(*t) > 0);
                // A stone, and the Hold's growth answered with its procession.
                if g.world.force_lair(Force::Wisps).is_none() {
                    let hc = g.world.b(g.world.hall().unwrap()).centre();
                    g.world.place_bld(hold::data::BKind::GorfStone, (hc.0 + 24, hc.1 + 6), true);
                }
                g.world.stirs.insert(0, Force::Wisps);
                g.world.last_declared = 0;
                for _ in 0..3 * 5400 {
                    bot.step(&mut g.world);
                    g.frame();
                    if haunting(&g).is_some() {
                        break;
                    }
                }
                if let Some(t) = haunting(&g) {
                    let tc = g.world.b(t).centre();
                    g.look_at(tc);
                    let wisp = g.world.cs.iter().find(|c| c.alive() && c.wave && c.aim == Some(t)).map(|c| c.id);
                    if let Some(c) = wisp {
                        g.sel = hold::game::Sel::C(c);
                    }
                    println!("haunting at {}", hold::world::clock(g.world.played()));
                }
            }
            if scene == "queue" {
                // Two sites from the Hall with 50 dew there: a Burrow, then a Twig Loft, which
                // is selected and shows that it waits behind the Burrow.
                use hold::data::{BKind, Item};
                let hall = g.world.hall().unwrap();
                let dew = g.world.b(hall).has(Item::Dew);
                g.world.b_mut(hall).add(Item::Dew, 50 - dew);
                let hc = g.world.b(hall).centre();
                let at = hold::bot::Bot::site_for(&g.world, BKind::Burrow, hc).unwrap();
                g.world.order_build(hall, BKind::Burrow, at).unwrap();
                let at = hold::bot::Bot::site_for(&g.world, BKind::TwigLoft, hc).unwrap();
                let second = g.world.order_build(hall, BKind::TwigLoft, at).unwrap();
                g.sel = hold::game::Sel::B(second);
                g.look_at(g.world.b(second).centre());
            }
            if scene == "hatch" {
                // The Toad Hall waiting for a toad's price, its panel saying how much has come.
                let b = g.world.find_bld(hold::data::BKind::ToadHall).unwrap();
                g.sel = hold::game::Sel::B(b);
                g.look_at(g.world.b(b).centre());
            }
            if scene == "dew" {
                // A Burrow site waiting on fungiwood sets its dew aside, leaving at most 10 of the
                // Hall's dew free, so an Explore reward (20) is refused, and the Hall's panel says
                // what's set aside.
                use hold::data::{BKind, Item};
                let hall = g.world.hall().unwrap();
                let fw = g.world.b(hall).has(Item::Fungiwood);
                g.world.b_mut(hall).add(Item::Fungiwood, -fw);
                let dew = g.world.b(hall).has(Item::Dew);
                let price = hold::data::bld(BKind::Burrow).cost.iter().find(|x| x.0 == Item::Dew).unwrap().1;
                g.world.b_mut(hall).add(Item::Dew, price + 10 - dew);
                let at = hold::bot::Bot::site_for(&g.world, BKind::Burrow, g.world.b(hall).centre()).unwrap();
                g.world.order_build(hall, BKind::Burrow, at).unwrap();
                g.sel = hold::game::Sel::B(hall);
                g.look_at(g.world.b(hall).centre());
                g.push(In::Char('x'));
                g.push(In::Down(0, 200, 60));
                g.push(In::Up(0, 200, 60));
            }
            if scene == "made" {
                // The next item a workshop finishes, with its icon partway up.
                for _ in 0..20 * 900 {
                    bot.step(&mut g.world);
                    g.world.tick();
                    let made = g.world.events.iter().find_map(|e| match e {
                        hold::world::Ev::Made(b, it) => Some((*b, *it)),
                        _ => None,
                    });
                    if let Some((b, it)) = made {
                        let bb = g.world.b(b);
                        println!("{} made at {} {:?}", hold::data::item(it).name, bb.info().name, bb.door());
                        g.look_at(bb.door());
                        for _ in 0..7 {
                            g.frame();
                        }
                        break;
                    }
                    g.world.events.clear();
                }
            }
            g.frame();
        }
    }
    if let Some(p) = at {
        g.look_at(p);
        g.frame();
    }
    let _ = Screen::Play;
    let n = 2usize;
    let mut rgba = Vec::new();
    let pal = palette(g.frames, Default::default());
    let _ = pal;
    let px = g.present(n).to_vec();
    rgba.extend_from_slice(&px);
    let (w, h) = (FB_W as usize * n, FB_H as usize * n);
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    for p in rgba.chunks(4) {
        ppm.extend_from_slice(&p[..3]);
    }
    std::fs::write(out, ppm).expect("write");
    println!("wrote {out}");
}
