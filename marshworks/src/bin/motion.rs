//! Count jerky motion: per frame at 1x, each creature's drawn position should move at most a tile,
//! and should only ever move toward the tile it stands on (never back toward where it was).
use marshworks::game::{Game, In};
use std::collections::HashMap;

fn main() {
    let mut g = Game::new(1);
    g.push(In::Key(2, false));
    g.frame();
    // the opening decree and the first chapter's card
    for _ in 0..4 {
        g.push(In::Key(2, false));
        g.frame();
    }
    let mut last: HashMap<u32, (i32, i32)> = HashMap::new();
    let (mut jumps, mut backs, mut moves) = (0, 0, 0);
    for _ in 0..6000 {
        g.frame();
        for f in g.w.folk.iter().filter(|f| !f.gone) {
            let p = g.folk_px(f);
            let target = (f.x * 12, f.y * 12 + 11);
            if let Some(&q) = last.get(&f.id) {
                let d = (p.0 - q.0).abs() + (p.1 - q.1).abs();
                if d > 0 {
                    moves += 1;
                }
                if d > 12 {
                    jumps += 1;
                }
                let before = (q.0 - target.0).abs() + (q.1 - target.1).abs();
                let after = (p.0 - target.0).abs() + (p.1 - target.1).abs();
                if d > 0 && d <= 12 && after > before {
                    backs += 1;
                }
            }
            last.insert(f.id, p);
        }
    }
    println!("moves {moves} jumps {jumps} slide-backs {backs}");
}
