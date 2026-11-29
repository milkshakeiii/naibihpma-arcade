//! The palette and every sprite. Colours are palette indices resolved at 6-bit VGA DAC precision
//! (`channel & 0xFC`); index 0 is transparent. Sprites come from the text grids in `art/*.txt`
//! (see `art/ART.md`), compiled in. Team colours are remapped at draw time; the void, islands and
//! bridges are painted by code.

use crate::data::{Faction, Kind};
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
pub const VOID0: u8 = 2;
pub const VOID1: u8 = 3;
pub const VOID2: u8 = 4;
pub const VOID3: u8 = 5;
pub const STAR_DIM: u8 = 6;
pub const STAR: u8 = 7;
pub const ROCK0: u8 = 8;
pub const ROCK1: u8 = 9;
pub const ROCK2: u8 = 10;
pub const ROCK3: u8 = 11;
pub const WELL0: u8 = 12;
pub const WELL1: u8 = 13;
pub const WELL2: u8 = 14;
pub const UI0: u8 = 15;
pub const UI1: u8 = 16;
pub const UI2: u8 = 17;
pub const DIM: u8 = 18;
pub const TEXT: u8 = 19;
pub const YELLOW: u8 = 20;
pub const RED: u8 = 21;
pub const GREEN: u8 = 22;
pub const BLUE: u8 = 23;
pub const WHITE: u8 = 30;
pub const BLACK: u8 = 31;
pub const VENOM: u8 = 116;
pub const HEAT: u8 = 117;
pub const BEAM: u8 = 118;
pub const CHARTED: u8 = 119;
pub const BEWITCHED: u8 = 120;
pub const DARK: u8 = 121;
pub const SPROUT: u8 = 122;

/// Team ramps (dark, mid, light).
pub fn team(p: u8) -> [u8; 3] {
    if p == 0 {
        [24, 25, 26]
    } else {
        [27, 28, 29]
    }
}

const PALETTE: &str = include_str!("../art/palette.txt");
const FILES: [(&str, &str); 8] = [
    ("forms", include_str!("../art/forms.txt")),
    ("electric", include_str!("../art/electric.txt")),
    ("marsh", include_str!("../art/marsh.txt")),
    ("carto", include_str!("../art/carto.txt")),
    ("chron", include_str!("../art/chron.txt")),
    ("rad", include_str!("../art/rad.txt")),
    ("lost", include_str!("../art/lost.txt")),
    ("common", include_str!("../art/common.txt")),
];

pub fn base_palette() -> [u32; 256] {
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

/// The palette at frame `t`: the Wells' gold glimmers slowly (palette cycling for ambience).
pub fn palette(t: u32) -> [u32; 256] {
    let mut p = base_palette();
    if (t / 8) % 2 == 1 {
        p.swap(WELL1 as usize, WELL2 as usize);
    }
    p
}

pub fn rgb(i: u8) -> u32 {
    base_palette()[i as usize]
}

fn key_for(faction: Option<&str>) -> HashMap<char, u8> {
    let mut k: HashMap<char, u8> = [
        ('.', 0),
        ('o', 1),
        ('w', 19),
        ('W', 30),
        ('y', 20),
        ('p', 24),
        ('q', 25),
        ('r', 26),
        ('g', 9),
        ('h', 10),
        ('j', 11),
        ('s', 7),
        ('n', 13),
        ('l', 14),
        ('v', 116),
        ('u', 117),
        ('b', 118),
        ('c', 119),
        ('m', 120),
        ('d', 121),
        ('e', 122),
    ]
    .into_iter()
    .collect();
    if let Some(f) = faction {
        let base = match f {
            "forms" => 32,
            "electric" => 44,
            "marsh" => 56,
            "carto" => 68,
            "chron" => 80,
            "rad" => 92,
            _ => 104,
        };
        for (i, ch) in "ABCDEFGHIJKL".chars().enumerate() {
            k.insert(ch, base + i as u8);
        }
    }
    k
}

fn parse(file: &str, text: &str, out: &mut HashMap<String, Sprite>) {
    let mut key = key_for(None);
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(f) = line.strip_prefix("faction ") {
            key = key_for(Some(f.trim()));
            continue;
        }
        if let Some(rest) = line.strip_prefix("sprite ") {
            let mut it = rest.split_whitespace();
            let name = it.next().unwrap_or("?").to_string();
            let (w, h) = it.next().and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap_or(8), b.parse().unwrap_or(8))).unwrap_or((8, 8));
            let mut s = Sprite::new(w, h);
            let mut y = 0;
            for row in lines.by_ref() {
                let row = row.trim();
                if row == "end" {
                    break;
                }
                for (x, ch) in row.chars().enumerate() {
                    if (x as i32) < w && y < h {
                        s.px[(y * w + x as i32) as usize] = *key.get(&ch).unwrap_or(&0);
                    }
                }
                y += 1;
            }
            out.insert(format!("{file}.{name}"), s);
        }
    }
}

pub struct Art {
    pub sprites: HashMap<String, Sprite>,
    blank: Sprite,
}

impl Default for Art {
    fn default() -> Self {
        Self::new()
    }
}

impl Art {
    pub fn new() -> Art {
        let mut sprites = HashMap::new();
        for (f, t) in FILES {
            parse(f, t, &mut sprites);
        }
        let mut blank = Sprite::new(8, 12);
        for y in 5..12 {
            for x in 1..7 {
                blank.px[(y * 8 + x) as usize] = if y == 5 || y == 11 || x == 1 || x == 6 { INK } else { ROCK2 };
            }
        }
        blank.px[(8 * 8 + 3) as usize] = 25;
        Art { sprites, blank }
    }

    pub fn get(&self, key: &str) -> &Sprite {
        self.sprites.get(key).unwrap_or(&self.blank)
    }

    pub fn has(&self, key: &str) -> bool {
        self.sprites.contains_key(key)
    }

    /// The sprite for a piece as it looks now.
    pub fn piece_key(kind: Kind, look: Faction, age: u8, level: u8, young: bool) -> String {
        use Kind::*;
        let f = look.key();
        let a = age.min(4);
        let base: String = match kind {
            Core if look == Faction::Chron => format!("core_{a}"),
            Core => "core".into(),
            Tap => return "common.tap".into(),
            Relay => return "common.relay".into(),
            Alpha => "alpha".into(),
            Epsilon => "epsilon".into(),
            Beta => "beta".into(),
            Delta => "delta".into(),
            Gamma => "gamma".into(),
            Zeta => "zeta".into(),
            Junction => "junction".into(),
            Streetlamp => "streetlamp".into(),
            Pylon => "pylon".into(),
            Tesla => "tesla".into(),
            Museum => "museum".into(),
            Starbridge => "starbridge".into(),
            Depot => "depot".into(),
            LeyStone => "leystone".into(),
            DewCup => "dewcup".into(),
            Spitter => "spitter".into(),
            Bastion => "bastion".into(),
            StarPond => "starpond".into(),
            Loom => "loom".into(),
            Croak => "croak".into(),
            Beacon => "beacon".into(),
            Dish => "dish".into(),
            Probe => "probe".into(),
            Moonlet => "moonlet".into(),
            Vesta => "vesta".into(),
            Launcher => "launcher".into(),
            Array => "array".into(),
            Hearth => format!("hearth_{a}"),
            Sling => format!("sling_{a}"),
            WatchFire => format!("watch_{a}"),
            Palisade => format!("palisade_{a}"),
            Standard => format!("standard_{}", a.max(1)),
            GreatWork => format!("great_{}", a.max(2)),
            Solar => "solar".into(),
            Ultraviolet => "ultraviolet".into(),
            Gravitational => "gravitational".into(),
            Nebular => "nebular".into(),
            Maser => "maser".into(),
            Antimatter => "antimatter".into(),
            Door => "door".into(),
            Cabinet => format!("cabinet_{}", level.clamp(1, 3)),
            WrongTurn | LongHall => "longhall".into(),
            Hours => "hours".into(),
            Fog => "lost".into(),
            NextGame => "nextgame".into(),
        };
        let k = format!("{f}.{base}");
        if young && look == Faction::Marsh && kind != Core {
            return format!("{k}_young");
        }
        k
    }

    pub fn piece(&self, kind: Kind, look: Faction, age: u8, level: u8, young: bool) -> &Sprite {
        let k = Self::piece_key(kind, look, age, level, young);
        if let Some(s) = self.sprites.get(&k) {
            return s;
        }
        if young {
            return self.piece(kind, look, age, level, false);
        }
        &self.blank
    }
}

/// The colour map for drawing a piece of player `p`.
pub fn team_map(p: u8) -> [u8; 256] {
    let mut m = [0u8; 256];
    for (i, v) in m.iter_mut().enumerate() {
        *v = i as u8;
    }
    let t = team(p);
    m[24] = t[0];
    m[25] = t[1];
    m[26] = t[2];
    m
}

/// A brass copy from the Museum: everything but the outline and team colours becomes brass.
pub fn brass_map(p: u8) -> [u8; 256] {
    let mut m = team_map(p);
    let pal = base_palette();
    for i in 2..256usize {
        if (24..=29).contains(&i) {
            continue;
        }
        let v = pal[i];
        let l = ((v >> 16) & 255) * 3 + ((v >> 8) & 255) * 6 + (v & 255);
        m[i] = if l < 900 { 44 } else if l < 1800 { 45 } else { 46 };
    }
    m
}

/// An unpowered piece: greys.
pub fn dark_map(p: u8) -> [u8; 256] {
    let mut m = team_map(p);
    let pal = base_palette();
    for i in 2..256usize {
        let v = pal[i];
        let l = ((v >> 16) & 255) * 3 + ((v >> 8) & 255) * 6 + (v & 255);
        m[i] = if l < 900 { ROCK0 } else if l < 1600 { DARK } else { ROCK2 };
    }
    m
}

/// Bewitched: violet.
pub fn hex_map(p: u8) -> [u8; 256] {
    let mut m = team_map(p);
    let pal = base_palette();
    for i in 2..256usize {
        let v = pal[i];
        let l = ((v >> 16) & 255) * 3 + ((v >> 8) & 255) * 6 + (v & 255);
        m[i] = if l < 1200 { 35 } else if l < 2000 { BEWITCHED } else { 37 };
    }
    m
}
