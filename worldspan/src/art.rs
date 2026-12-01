//! The palette and every sprite. Colours are palette indices resolved at 6-bit VGA DAC precision
//! (`channel & 0xFC`); index 0 is transparent. Sprites come from the text grids in
//! `art/sprites.txt` (see `art/ART.md`), compiled in. The ground is painted by code.

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Sprite {
    pub fn new(w: i32, h: i32) -> Sprite {
        Sprite { w, h, px: vec![0; (w * h) as usize] }
    }
}

pub const INK: u8 = 1;
pub const BLACK: u8 = 2;
pub const WHITE: u8 = 3;
pub const TEXT: u8 = 4;
pub const DIM: u8 = 5;
pub const YELLOW: u8 = 6;
pub const RED: u8 = 7;
pub const GREEN: u8 = 8;
pub const UI0: u8 = 9;
pub const UI1: u8 = 10;
pub const UI2: u8 = 11;
pub const DIRT: [u8; 5] = [16, 17, 18, 19, 20];
pub const DUST: u8 = 21;
pub const DUST_LIGHT: u8 = 22;
pub const IRON: [u8; 4] = [28, 29, 30, 31];

/// Team ramps (dark, mid, light). Sprites are drawn in team 0's and remapped for team 1.
pub fn team(p: u8) -> [u8; 3] {
    if p == 0 {
        [32, 33, 34]
    } else {
        [35, 36, 37]
    }
}

/// A colour map that turns team 0's ramp into team `p`'s.
pub fn team_map(p: u8) -> [u8; 256] {
    let mut m = [0u8; 256];
    for (i, v) in m.iter_mut().enumerate() {
        *v = i as u8;
    }
    for (a, b) in team(0).iter().zip(team(p)) {
        m[*a as usize] = b;
    }
    m
}

const PALETTE: &str = include_str!("../art/palette.txt");
const SPRITES: &str = include_str!("../art/sprites.txt");

pub fn palette() -> [u32; 256] {
    let mut pal = [0u32; 256];
    for line in PALETTE.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let i: usize = it.next().unwrap().parse().unwrap();
        let v = u32::from_str_radix(it.next().unwrap(), 16).unwrap();
        pal[i] = v & 0xFC_FC_FC;
    }
    pal
}

pub fn rgb(i: u8) -> u32 {
    palette()[i as usize]
}

/// What each character in a sprite grid means (see `art/ART.md`).
fn key(ch: char) -> u8 {
    match ch {
        'o' => INK,
        'w' => TEXT,
        'W' => WHITE,
        'Y' => YELLOW,
        'a' => 24,
        'b' => 25,
        'c' => 26,
        'd' => 27,
        'i' => 28,
        'j' => 29,
        'k' => 30,
        'l' => 31,
        'p' => 32,
        'q' => 33,
        'r' => 34,
        'x' => 40,
        'y' => 41,
        'z' => 42,
        '1'..='7' => 16 + (ch as u8 - b'1'),
        _ => 0,
    }
}

fn parse(text: &str) -> HashMap<String, Sprite> {
    let mut out = HashMap::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("sprite ") else { continue };
        let mut it = rest.split_whitespace();
        let name = it.next().unwrap_or("?").to_string();
        let (w, h) = it
            .next()
            .and_then(|s| s.split_once('x'))
            .map(|(a, b)| (a.parse().unwrap_or(8), b.parse().unwrap_or(8)))
            .unwrap_or((8, 8));
        let mut s = Sprite::new(w, h);
        let mut y = 0;
        for row in lines.by_ref() {
            let row = row.trim();
            if row == "end" {
                break;
            }
            for (x, ch) in row.chars().enumerate() {
                if (x as i32) < w && y < h {
                    s.px[(y * w + x as i32) as usize] = key(ch);
                }
            }
            y += 1;
        }
        out.insert(name, s);
    }
    out
}

pub struct Art {
    sprites: HashMap<String, Sprite>,
}

impl Default for Art {
    fn default() -> Self {
        Art { sprites: parse(SPRITES) }
    }
}

impl Art {
    pub fn get(&self, name: &str) -> &Sprite {
        self.sprites.get(name).unwrap_or_else(|| panic!("no sprite {name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sprite_is_whole_and_grounded() {
        let mut n = 0;
        let mut lines = SPRITES.lines();
        while let Some(line) = lines.next() {
            let Some(rest) = line.trim().strip_prefix("sprite ") else { continue };
            let mut it = rest.split_whitespace();
            let name = it.next().unwrap();
            let (w, h) = it.next().unwrap().split_once('x').unwrap();
            let (w, h): (usize, usize) = (w.parse().unwrap(), h.parse().unwrap());
            let rows: Vec<&str> = lines.by_ref().map(str::trim).take_while(|r| *r != "end").collect();
            assert_eq!(rows.len(), h, "{name}: rows");
            for r in &rows {
                assert_eq!(r.chars().count(), w, "{name}: row {r:?}");
                assert!(r.chars().all(|c| c == '.' || key(c) != 0), "{name}: unknown character in {r:?}");
            }
            assert!(rows[h - 1].chars().any(|c| c != '.'), "{name}: bottom row empty");
            n += 1;
        }
        assert!(n >= 5);
        let art = Art::default();
        assert_eq!(art.get("drum").w, 20);
    }
}
