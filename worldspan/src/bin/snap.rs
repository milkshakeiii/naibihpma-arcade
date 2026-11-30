//! Write a screenshot of a scripted scene, headless, for checking the look at real pixels.
//!     cargo run --release --bin snap -- <scene> out.ppm [factions a,b] [rounds]
//! Scenes: title, start (the guided start), mid (both sides played by bots for N rounds, then
//! planning), fight (the same, halfway through a fight round), end, tool (planning with a gun
//! picked up).

use worldspan::bot::{Bot, Style};
use worldspan::data::{Faction, FACTIONS};
use worldspan::fb::{FB_H, FB_W};
use worldspan::game::{Game, In, Screen};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scene = args.get(1).map(String::as_str).unwrap_or("mid");
    let out = args.get(2).map(String::as_str).unwrap_or("snap.ppm");
    let fac: Vec<usize> = args
        .get(3)
        .map(|s| s.split(',').map(|k| FACTIONS.iter().position(|f| f.key() == k).unwrap_or(0)).collect())
        .unwrap_or(vec![0, 1]);
    let rounds: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(40);
    let mut g = Game::new(11);
    g.picks = [fac[0], fac[1]];
    match scene {
        "title" => {
            g.mouse = (300, 100);
        }
        "start" => {
            g.start();
            g.mouse = (320, 200);
        }
        _ => {
            g.guide = false;
            g.start();
            let mut bots = [Bot::new(Style::Steady, 1), Bot::new(Style::Steady, 2)];
            for _ in 0..rounds {
                let a = bots[0].plan(&g.world, 0);
                let b = bots[1].plan(&g.world, 1);
                g.world.resolve([&a, &b]);
                g.world.fight();
                g.world.events.clear();
                if g.world.winner.is_some() {
                    break;
                }
            }
            g.rebuild_preview();
            // Look at the busiest front: the player-0 piece nearest the rival Core.
            let them = g.world.core(1).map(|c| c.centre_tile()).unwrap_or((90, 32));
            if let Some(q) = g.world.pieces.iter().filter(|q| q.owner == 0).min_by_key(|q| (q.x - them.0).pow(2) + (q.y - them.1).pow(2)) {
                g.cam = (q.x * 8 - 260, q.y * 8 - 140);
            }
            g.mouse = (330, 160);
            match scene {
                "fight" => {
                    g.end_turn();
                    for _ in 0..40 {
                        g.frame();
                    }
                }
                "end" => {
                    g.screen = Screen::End;
                }
                "tool" | "line" => {
                    let f: Faction = g.world.faction(0);
                    let gun = if scene == "line" {
                        *f.roster().iter().find(|&&k| worldspan::data::stats(k, 0).shape == worldspan::data::Shape::Line).unwrap()
                    } else {
                        f.roster()[1]
                    };
                    g.press(worldspan::game::Btn::Piece(gun, f));
                    g.push(In::Move(330, 160));
                }
                _ => {}
            }
        }
    }
    g.frame();
    let mut buf = vec![];
    let n = 2;
    g.fb.present(&mut buf, n, false, &worldspan::art::palette(0));
    let (w, h) = (FB_W as usize * n, FB_H as usize * n);
    let mut f = format!("P6 {w} {h} 255\n").into_bytes();
    for px in buf.chunks(4) {
        f.extend_from_slice(&px[..3]);
    }
    std::fs::write(out, f).unwrap();
}
