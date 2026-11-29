//! Play a scripted scene headlessly and write the screen: `snap OUT.ppm SCALE "SCRIPT"`.
//! The script is `;`-separated: `start`, `wait N` (frames), `ticks N` (sim ticks, fast),
//! `click X Y` / `rclick X Y` (logical pixels), `move X Y`, `key CODE`, `char C`, `seed N`,
//! `cam TX TY` (centre on a tile), `build ID TX TY` (place a plan directly, paying for it),
//! `bot N` (let the scripted magistrate play N ticks), `sell GOOD`, `snap PATH` (write mid-script).
use marshworks::defs::*;
use marshworks::fb::{FB_H, FB_W};
use marshworks::game::{Game, In};
use std::io::Write;

fn write(g: &mut Game, path: &str, n: usize) {
    let px = g.present(n).clone();
    let (w, h) = (FB_W as usize * n, FB_H as usize * n);
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in px.chunks(4) {
        rgb.extend_from_slice(&p[..3]);
    }
    f.write_all(&rgb).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).cloned().unwrap_or("snap.ppm".into());
    let n: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let script = args.get(3).cloned().unwrap_or_default();
    let mut g = Game::new(1);
    let mut bot = marshworks::bot::Bot::new();
    for cmd in script.split(';').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let p: Vec<&str> = cmd.split_whitespace().collect();
        let num = |i: usize| p.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        match p[0] {
            "seed" => g = Game::new(num(1) as u64),
            "start" => {
                g.push(In::Key(2, false));
                g.frame();
            }
            "wait" => {
                for _ in 0..num(1) {
                    g.frame();
                }
            }
            "ticks" => {
                for _ in 0..num(1) {
                    marshworks::sim::tick(&mut g.w, &mut g.b);
                }
                g.frame();
            }
            "bot" => {
                for _ in 0..num(1) {
                    bot.step(&mut g.w);
                    marshworks::sim::tick(&mut g.w, &mut g.b);
                }
                g.frame();
            }
            "click" => {
                g.push(In::Move(num(1), num(2)));
                g.push(In::Down(0, num(1), num(2)));
                g.push(In::Up(0, num(1), num(2)));
                g.frame();
            }
            "rclick" => {
                g.push(In::Down(2, num(1), num(2)));
                g.push(In::Up(2, num(1), num(2)));
                g.frame();
            }
            "move" => {
                g.push(In::Move(num(1), num(2)));
                g.frame();
            }
            "key" => {
                g.push(In::Key(num(1) as u8, false));
                g.frame();
            }
            "char" => {
                g.push(In::Char(p[1].chars().next().unwrap()));
                g.frame();
            }
            "cam" => {
                let (tx, ty) = (num(1), num(2));
                g.centre(tx, ty);
                g.frame();
            }
            "home" => {
                let (x, y) = g.w.land.start;
                g.centre(x, y);
                g.frame();
            }
            "build" => {
                let d = site(p[1]);
                let (x, y) = (num(2), num(3));
                let (sx, sy) = g.w.land.start;
                g.w.add_site(d, sx + x, sy + y, false);
                g.frame();
            }
            "sell" => {
                let m = g.w.sites.iter().position(|s| SITES[s.def].id == "market").unwrap();
                g.w.sites[m].sell.push(good(p[1]));
            }
            "snap" => write(&mut g, p[1], n),
            other => eprintln!("unknown command {other}"),
        }
    }
    write(&mut g, &out, n);
}
