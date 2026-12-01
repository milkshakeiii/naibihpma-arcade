// Replays an event script on the Rust Worldspan (for parity/run.sh) and prints one line per check:
// frame hash, present hashes (n=1,2,3), cursor hash, sfx bits, typing, state line, outbox.
use std::io::{BufRead, Write};
use worldspan::game::{Game, In};

fn fnv(b: &[u8]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &x in b {
        h ^= x as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let f = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    let mut g = Game::new(1);
    for line in f.lines() {
        let line = line.unwrap();
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.is_empty() { continue; }
        let n = |i: usize| p[i].parse::<i64>().unwrap();
        match p[0] {
            "seed" => g = Game::new(n(1) as u32 as u64),
            "move" => g.push(In::Move(n(1) as i32, n(2) as i32)),
            "down" => g.push(In::Down(n(1) as u8, n(2) as i32, n(3) as i32)),
            "up" => g.push(In::Up(n(1) as u8, n(2) as i32, n(3) as i32)),
            "wheel" => g.push(In::Wheel(n(1) as i32)),
            "key" => g.push(In::Key(n(1) as u8, n(2) != 0)),
            "char" => { if let Some(c) = char::from_u32(n(1) as u32) { g.push(In::Char(c)) } }
            "pause" => g.paused = true,
            "frames" => { for _ in 0..n(1) { g.frame(); } }
            "check" => {
                let fh = fnv(&g.fb.px);
                let p1 = fnv(g.present(1));
                let p2 = fnv(g.present(2));
                let p3 = fnv(g.present(3));
                let (cpx, cw, ch) = g.cursor(2);
                let c2 = fnv(cpx) ^ ((cw as u32) << 8) ^ ch as u32;
                let sfx = std::mem::take(&mut g.sfx);
                let ob: Vec<String> = std::mem::take(&mut g.outbox);
                writeln!(out, "{fh:08x} {p1:08x} {p2:08x} {p3:08x} {c2:08x} sfx={sfx} typing={} | {} | {}", g.typing() as u8, g.state_line(), ob.join(" || ")).unwrap();
            }
            "dump" => { std::fs::write(p[1], &g.fb.px).unwrap(); }
            _ => panic!("bad line {line}"),
        }
    }
}
