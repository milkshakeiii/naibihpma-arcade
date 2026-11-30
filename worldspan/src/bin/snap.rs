//! Write a screenshot, headless, for checking the look at real pixels.
//!     cargo run --release --bin snap -- out.ppm [ticks] [face] [hover]
//! Runs the starting field for `ticks` frames with the tower turned to `face` (0 north .. 7,
//! clockwise), then writes the frame at 2x. With `hover`, the pointer rests on the tower.

use worldspan::fb::{FB_H, FB_W};
use worldspan::game::{Game, In};
use worldspan::sim::Order;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).map(String::as_str).unwrap_or("snap.ppm");
    let ticks: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let face: i32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut g = Game::new(11);
    g.world.apply(&Order::Turn(0, face - 2));
    for _ in 0..ticks {
        g.frame();
    }
    if args.get(4).is_some() {
        let t = &g.world.towers[0];
        g.push(In::Move(t.x, t.y - 4));
        g.frame();
    }
    let mut buf = vec![];
    let n = 2;
    g.fb.present(&mut buf, n, false, &worldspan::art::palette());
    let (w, h) = (FB_W as usize * n, FB_H as usize * n);
    let mut f = format!("P6 {w} {h} 255\n").into_bytes();
    for px in buf.chunks(4) {
        f.extend_from_slice(&px[..3]);
    }
    std::fs::write(out, f).unwrap();
}
