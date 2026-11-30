//! Play Worldspan from a script, headless, and take screenshots: for fresh-player tests when no
//! browser can show the page. The game is the same every run (fixed seed), so add lines to the
//! script and run it again to keep playing.
//!     cargo run --release --bin play -- script.txt
//! Script lines (logical 640x360 pixels; # starts a comment):
//!     move X Y        point at X,Y
//!     click X Y       left click        rclick X Y   right click
//!     key NAME        enter, esc, backspace, up, down, left, right, f2, f9, home
//!     type TEXT       type characters (a space is "type  " or use key space)
//!     space           press the space bar
//!     hold w|a|s|d N  hold an arrow key (up, left, down, right) for N frames
//!     wait N          let N frames pass (15 a second)
//!     shot FILE.png   save the screen (2x)
//!     state           print a line of game state

use worldspan::fb::{FB_H, FB_W};
use worldspan::game::{Game, In};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let script = std::fs::read_to_string(args.get(1).expect("script file")).expect("read script");
    let mut g = Game::new(7);
    g.frame();
    for (n, line) in script.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim_end();
        if line.trim().is_empty() {
            continue;
        }
        let mut it = line.trim_start().splitn(2, ' ');
        let cmd = it.next().unwrap();
        let rest = it.next().unwrap_or("");
        let nums: Vec<i32> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        match cmd {
            "move" => g.push(In::Move(nums[0], nums[1])),
            "click" | "rclick" => {
                let b = if cmd == "click" { 0 } else { 2 };
                g.push(In::Move(nums[0], nums[1]));
                g.push(In::Down(b, nums[0], nums[1]));
                g.push(In::Up(b, nums[0], nums[1]));
            }
            "key" => {
                let k = match rest.trim() {
                    "tab" => 1,
                    "enter" => 2,
                    "esc" => 3,
                    "backspace" => 4,
                    "up" => 5,
                    "down" => 6,
                    "left" => 7,
                    "right" => 8,
                    "f2" => 9,
                    "f9" => 16,
                    "home" => 17,
                    "space" => {
                        g.push(In::Char(' '));
                        0
                    }
                    other => panic!("line {}: unknown key {other}", n + 1),
                };
                if k > 0 {
                    g.push(In::Key(k, false));
                }
            }
            "space" => g.push(In::Char(' ')),
            "type" => {
                for c in rest.chars() {
                    g.push(In::Char(c));
                }
            }
            "hold" => {
                let d = match rest.trim().chars().next().unwrap() {
                    'w' => 0,
                    'a' => 1,
                    's' => 2,
                    _ => 3,
                };
                g.push(In::Key(18 + d, false));
                for _ in 0..nums.first().copied().unwrap_or(5) {
                    g.frame();
                }
                g.push(In::Key(22 + d, false));
            }
            "wait" => {
                for _ in 0..nums.first().copied().unwrap_or(1) {
                    g.frame();
                }
            }
            "shot" => {
                g.frame();
                let path = rest.trim();
                let mut buf = vec![];
                g.fb.present(&mut buf, 2, false, &worldspan::art::palette(g.t));
                let (w, h) = (FB_W as usize * 2, FB_H as usize * 2);
                let mut f = format!("P6 {w} {h} 255\n").into_bytes();
                for px in buf.chunks(4) {
                    f.extend_from_slice(&px[..3]);
                }
                let ppm = format!("{path}.ppm");
                std::fs::write(&ppm, f).unwrap();
                let ok = std::process::Command::new("ffmpeg").args(["-v", "error", "-y", "-i", &ppm, path]).status().map(|s| s.success()).unwrap_or(false);
                if ok {
                    let _ = std::fs::remove_file(&ppm);
                }
                println!("shot {path}");
            }
            "state" => println!("{}", g.state_line()),
            other => panic!("line {}: unknown command {other}", n + 1),
        }
    }
    g.frame();
}
