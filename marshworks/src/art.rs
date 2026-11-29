//! The palette and the sprite primitives. Every colour is a palette index resolved through a
//! fixed table at 6-bit-per-channel VGA DAC precision (`channel & 0xFC`); index 0 is transparent.
//!
//! The palette has three groups:
//! - *background* ramps (terrain, crops, trees) are remapped by `palette(t, light)` for dusk,
//!   night and the rainy season, so the town's folk and lit windows stand out after dark;
//! - *glow* indices (lanterns, windows, fire, glints) keep their light whatever the hour;
//! - *foreground* colours (buildings, creatures, goods, the interface) never change.
//! A few glints and the fire rotate slowly: palette cycling, never a whole-screen flash.
//!
//! Sprites are character grids or painted by code with integer shapes; every foreground sprite gets
//! a 1 px ink hull.

#[derive(Clone, Debug)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Sprite {
    pub fn new(w: i32, h: i32) -> Sprite {
        Sprite {
            w,
            h,
            px: vec![0; (w * h) as usize],
        }
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            0
        } else {
            self.px[(y * self.w + x) as usize]
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    /// Filled ellipse with integer arithmetic.
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8) {
        for yy in cy - ry..=cy + ry {
            for xx in cx - rx..=cx + rx {
                let (dx, dy) = (xx - cx, yy - cy);
                if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry {
                    self.set(xx, yy, c);
                }
            }
        }
    }

    /// Recolour every pixel of colour `from` inside the ellipse to `to` on a checkerboard.
    pub fn dither_in(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, from: u8, to: u8) {
        for yy in cy - ry..=cy + ry {
            for xx in cx - rx..=cx + rx {
                let (dx, dy) = (xx - cx, yy - cy);
                if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
                    && (xx + yy) & 1 == 0
                    && self.get(xx, yy) == from
                {
                    self.set(xx, yy, to);
                }
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Grow the sprite by one pixel on every side and put an ink hull around it (AGENTS.md 4).
    pub fn outlined(&self) -> Sprite {
        self.outlined_with(INK)
    }

    /// As `outlined`, with a hull of colour `ink` (decorations use the background ink `BGINK`).
    pub fn outlined_with(&self, ink: u8) -> Sprite {
        let mut o = Sprite::new(self.w + 2, self.h + 2);
        for y in 0..self.h {
            for x in 0..self.w {
                o.set(x + 1, y + 1, self.get(x, y));
            }
        }
        let src = o.px.clone();
        let (ow, oh) = (o.w, o.h);
        let at = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= ow || y >= oh {
                0
            } else {
                src[(y * ow + x) as usize]
            }
        };
        for y in 0..o.h {
            for x in 0..o.w {
                if at(x, y) == 0
                    && (at(x - 1, y) != 0
                        || at(x + 1, y) != 0
                        || at(x, y - 1) != 0
                        || at(x, y + 1) != 0)
                    && [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)]
                        .iter()
                        .any(|&c| c != ink)
                {
                    o.set(x, y, ink);
                }
            }
        }
        o
    }

    /// The sprite mirrored left to right.
    pub fn flipped(&self) -> Sprite {
        let mut f = Sprite::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                f.set(self.w - 1 - x, y, self.get(x, y));
            }
        }
        f
    }

    /// The sprite mirrored top to bottom (a creature on its back).
    pub fn flipped_v(&self) -> Sprite {
        let mut f = Sprite::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                f.set(x, self.h - 1 - y, self.get(x, y));
            }
        }
        f
    }

    /// Every opaque pixel replaced by one colour (a silhouette, used for ghosts and hit marks).
    pub fn tinted(&self, c: u8) -> Sprite {
        let mut t = Sprite::new(self.w, self.h);
        for (i, &p) in self.px.iter().enumerate() {
            if p != 0 {
                t.px[i] = c;
            }
        }
        t
    }

    /// The sprite with some colours swapped for others (an older or poisoned look).
    pub fn recolored(&self, map: &[(u8, u8)]) -> Sprite {
        let mut t = Sprite::new(self.w, self.h);
        for (i, &p) in self.px.iter().enumerate() {
            t.px[i] = map.iter().find(|m| m.0 == p).map_or(p, |m| m.1);
        }
        t
    }

    /// Draw `s` onto this sprite with its top-left at (x, y); transparent pixels are skipped.
    pub fn blit(&mut self, s: &Sprite, x: i32, y: i32) {
        for sy in 0..s.h {
            for sx in 0..s.w {
                let c = s.get(sx, sy);
                if c != 0 {
                    self.set(x + sx, y + sy, c);
                }
            }
        }
    }

    /// Recolour pixels of `from` to `to` inside a rectangle on a checkerboard (2 x 2 dither).
    pub fn dither_rect(&mut self, x: i32, y: i32, w: i32, h: i32, from: u8, to: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                if (xx + yy) & 1 == 0 && self.get(xx, yy) == from {
                    self.set(xx, yy, to);
                }
            }
        }
    }

    /// Recolour every pixel of `from` to `to` inside a rectangle.
    pub fn swap_rect(&mut self, x: i32, y: i32, w: i32, h: i32, from: u8, to: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                if self.get(xx, yy) == from {
                    self.set(xx, yy, to);
                }
            }
        }
    }

    /// Set a pixel only where something is already drawn (texture inside a shape).
    pub fn over(&mut self, x: i32, y: i32, c: u8) {
        if self.get(x, y) != 0 {
            self.set(x, y, c);
        }
    }

    /// True when no pixel is drawn.
    pub fn is_empty(&self) -> bool {
        self.px.iter().all(|&p| p == 0)
    }
}

/// Build a sprite from rows of characters mapped to palette indices by `key` (`.` is transparent).
pub fn grid(rows: &[&str], key: &[(char, u8)]) -> Sprite {
    let w = rows[0].chars().count() as i32;
    let mut s = Sprite::new(w, rows.len() as i32);
    for (y, r) in rows.iter().enumerate() {
        assert_eq!(r.chars().count() as i32, w, "ragged sprite row {r}");
        for (x, ch) in r.chars().enumerate() {
            if ch != '.' {
                let c = key.iter().find(|k| k.0 == ch).map_or(0, |k| k.1);
                s.set(x as i32, y as i32, c);
            }
        }
    }
    s
}

// ---- the palette -------------------------------------------------------------------------------


// ---- the palette ------------------------------------------------------------------------

pub const CLEAR: u8 = 0;
pub const INK: u8 = 1;
pub const BGINK: u8 = 2;
pub const GRASS0: u8 = 3;
pub const GRASS1: u8 = 4;
pub const GRASS2: u8 = 5;
pub const GRASS3: u8 = 6;
pub const MARSH0: u8 = 7;
pub const MARSH1: u8 = 8;
pub const MARSH2: u8 = 9;
pub const WATER0: u8 = 10;
pub const WATER1: u8 = 11;
pub const WATER2: u8 = 12;
pub const DEEP: u8 = 13;
pub const SAND0: u8 = 14;
pub const SAND1: u8 = 15;
pub const SAND2: u8 = 16;
pub const MUD0: u8 = 17;
pub const MUD1: u8 = 18;
pub const MUD2: u8 = 19;
pub const ROCK0: u8 = 20;
pub const ROCK1: u8 = 21;
pub const ROCK2: u8 = 22;
pub const ROCK3: u8 = 23;
pub const DIRT0: u8 = 24;
pub const DIRT1: u8 = 25;
pub const DIRT2: u8 = 26;
pub const ROAD0: u8 = 27;
pub const ROAD1: u8 = 28;
pub const ROAD2: u8 = 29;
pub const SOIL0: u8 = 30;
pub const SOIL1: u8 = 31;
pub const SOIL2: u8 = 32;
pub const CANOPY0: u8 = 33;
pub const CANOPY1: u8 = 34;
pub const CANOPY2: u8 = 35;
pub const CANOPY3: u8 = 36;
pub const TRUNK0: u8 = 37;
pub const TRUNK1: u8 = 38;
pub const BAMBOO0: u8 = 39;
pub const BAMBOO1: u8 = 40;
pub const REED0: u8 = 41;
pub const REED1: u8 = 42;
pub const SPROUT: u8 = 43;
pub const RIPE0: u8 = 44;
pub const RIPE1: u8 = 45;
pub const BLOOM0: u8 = 46;
pub const BLOOM1: u8 = 47;
pub const BLOOMW: u8 = 48;
pub const BLOOMY: u8 = 49;
pub const BLOOMR: u8 = 50;
pub const BLOOMB: u8 = 51;
pub const FLOOD0: u8 = 52;
pub const FLOOD1: u8 = 53;
pub const SNOW: u8 = 54;
pub const GLINT0: u8 = 55;
pub const GLINT1: u8 = 56;
pub const GLINT2: u8 = 57;
pub const LANTERN0: u8 = 58;
pub const LANTERN1: u8 = 59;
pub const WINDOW: u8 = 60;
pub const FIRE0: u8 = 61;
pub const FIRE1: u8 = 62;
pub const FIRE2: u8 = 63;
pub const FIREFLY: u8 = 64;
pub const ROOFG0: u8 = 65;
pub const ROOFG1: u8 = 66;
pub const ROOFG2: u8 = 67;
pub const ROOFJ0: u8 = 68;
pub const ROOFJ1: u8 = 69;
pub const ROOFJ2: u8 = 70;
pub const ROOFY0: u8 = 71;
pub const ROOFY1: u8 = 72;
pub const ROOFY2: u8 = 73;
pub const RED0: u8 = 74;
pub const RED1: u8 = 75;
pub const RED2: u8 = 76;
pub const WALL0: u8 = 77;
pub const WALL1: u8 = 78;
pub const WALL2: u8 = 79;
pub const WOOD0: u8 = 80;
pub const WOOD1: u8 = 81;
pub const WOOD2: u8 = 82;
pub const WOOD3: u8 = 83;
pub const BRICK0: u8 = 84;
pub const BRICK1: u8 = 85;
pub const BRICK2: u8 = 86;
pub const STONE0: u8 = 87;
pub const STONE1: u8 = 88;
pub const STONE2: u8 = 89;
pub const STONE3: u8 = 90;
pub const PAPER0: u8 = 91;
pub const PAPER1: u8 = 92;
pub const THATCH0: u8 = 93;
pub const THATCH1: u8 = 94;
pub const SMOKE0: u8 = 95;
pub const SMOKE1: u8 = 96;
pub const SMOKE2: u8 = 97;
pub const NEWT0: u8 = 98;
pub const NEWT1: u8 = 99;
pub const NEWT2: u8 = 100;
pub const TOAD0: u8 = 101;
pub const TOAD1: u8 = 102;
pub const TOAD2: u8 = 103;
pub const FROG0: u8 = 104;
pub const FROG1: u8 = 105;
pub const FROG2: u8 = 106;
pub const AXO0: u8 = 107;
pub const AXO1: u8 = 108;
pub const AXO2: u8 = 109;
pub const SALA0: u8 = 110;
pub const SALA1: u8 = 111;
pub const SALAY: u8 = 112;
pub const BULL0: u8 = 113;
pub const BULL1: u8 = 114;
pub const BULL2: u8 = 115;
pub const CYC0: u8 = 116;
pub const CYC1: u8 = 117;
pub const CYC2: u8 = 118;
pub const ELF0: u8 = 119;
pub const ELF1: u8 = 120;
pub const ELF2: u8 = 121;
pub const GOB0: u8 = 122;
pub const GOB1: u8 = 123;
pub const GOB2: u8 = 124;
pub const ORC0: u8 = 125;
pub const ORC1: u8 = 126;
pub const ORC2: u8 = 127;
pub const TROLL0: u8 = 128;
pub const TROLL1: u8 = 129;
pub const TROLL2: u8 = 130;
pub const EYE: u8 = 131;
pub const PUPIL: u8 = 132;
pub const BELLY: u8 = 133;
pub const TONGUE: u8 = 134;
pub const JADE0: u8 = 135;
pub const JADE1: u8 = 136;
pub const JADE2: u8 = 137;
pub const COTTON: u8 = 138;
pub const SILK: u8 = 139;
pub const CRIMSON: u8 = 140;
pub const PINK: u8 = 141;
pub const WOODRED: u8 = 142;
pub const PURPLE: u8 = 143;
pub const CANARY: u8 = 144;
pub const GOLDYEL: u8 = 145;
pub const TEABROWN: u8 = 146;
pub const DKGREEN: u8 = 147;
pub const BRGREEN: u8 = 148;
pub const LTGREEN: u8 = 149;
pub const SKYBLUE: u8 = 150;
pub const EGGBLUE: u8 = 151;
pub const BLACKDYE: u8 = 152;
pub const INDIGO: u8 = 153;
pub const ROYAL: u8 = 154;
pub const COPPER0: u8 = 155;
pub const COPPER1: u8 = 156;
pub const TIN: u8 = 157;
pub const IRON0: u8 = 158;
pub const IRON1: u8 = 159;
pub const STEEL: u8 = 160;
pub const BRONZE0: u8 = 161;
pub const BRONZE1: u8 = 162;
pub const SILVER0: u8 = 163;
pub const SILVER1: u8 = 164;
pub const RCLAY: u8 = 165;
pub const YCLAY: u8 = 166;
pub const BCLAY: u8 = 167;
pub const WCLAY: u8 = 168;
pub const KCLAY: u8 = 169;
pub const PCLAY: u8 = 170;
pub const LEAF0: u8 = 171;
pub const LEAF1: u8 = 172;
pub const LEAF2: u8 = 173;
pub const GRAIN0: u8 = 174;
pub const GRAIN1: u8 = 175;
pub const COAL: u8 = 176;
pub const ORE: u8 = 177;
pub const SALT: u8 = 178;
pub const SUGAR: u8 = 179;
pub const PORC: u8 = 180;
pub const PANEL0: u8 = 181;
pub const PANEL1: u8 = 182;
pub const PANEL2: u8 = 183;
pub const TRIM: u8 = 184;
pub const TEXT: u8 = 185;
pub const TEXT_DIM: u8 = 186;
pub const GOOD: u8 = 187;
pub const WARN: u8 = 188;
pub const BAD: u8 = 189;
pub const HILITE: u8 = 190;
pub const SELECT: u8 = 191;
pub const GHOST_OK: u8 = 192;
pub const GHOST_NO: u8 = 193;
pub const SHADOW: u8 = 194;
pub const NIGHT: u8 = 195;
pub const BUBBLE: u8 = 196;
pub const BUBBLE_LO: u8 = 197;
pub const HEART: u8 = 198;
pub const ZZZ: u8 = 199;
pub const HERON0: u8 = 200;
pub const HERON1: u8 = 201;
pub const HERON2: u8 = 202;
pub const BEAK: u8 = 203;
pub const CROW0: u8 = 204;
pub const CROW1: u8 = 205;

pub const BG_LO: u8 = 2;
pub const BG_HI: u8 = 54;
pub const GLOW_LO: u8 = 55;
pub const GLOW_HI: u8 = 64;

pub const RGB: [u32; 206] = [
    0x000000, // CLEAR
    0x14101c, // INK
    0x1a1e16, // BGINK
    0x2c4a24, // GRASS0
    0x3a5e2a, // GRASS1
    0x4c7434, // GRASS2
    0x64883c, // GRASS3
    0x283e36, // MARSH0
    0x34504a, // MARSH1
    0x486858, // MARSH2
    0x1c3c5c, // WATER0
    0x24507a, // WATER1
    0x3a6c94, // WATER2
    0x142c48, // DEEP
    0x9c885a, // SAND0
    0xb8a46e, // SAND1
    0xd0c08a, // SAND2
    0x4a3a28, // MUD0
    0x5e4a32, // MUD1
    0x74603e, // MUD2
    0x3a3a42, // ROCK0
    0x52525a, // ROCK1
    0x6c6c72, // ROCK2
    0x8a8a8e, // ROCK3
    0x66503a, // DIRT0
    0x7c664a, // DIRT1
    0x947e5c, // DIRT2
    0x585450, // ROAD0
    0x726e68, // ROAD1
    0x8c887e, // ROAD2
    0x483220, // SOIL0
    0x5a4028, // SOIL1
    0x6c5034, // SOIL2
    0x1c361c, // CANOPY0
    0x284824, // CANOPY1
    0x385e2e, // CANOPY2
    0x4c7638, // CANOPY3
    0x3a281a, // TRUNK0
    0x583c24, // TRUNK1
    0x3a6428, // BAMBOO0
    0x64903c, // BAMBOO1
    0x66763a, // REED0
    0x8a984c, // REED1
    0x5c9c34, // SPROUT
    0xb0902c, // RIPE0
    0xd8bc54, // RIPE1
    0xd86c8c, // BLOOM0
    0xf0b0c4, // BLOOM1
    0xe8e4d0, // BLOOMW
    0xe8c840, // BLOOMY
    0xc03028, // BLOOMR
    0x5068c0, // BLOOMB
    0x2c5470, // FLOOD0
    0x40708c, // FLOOD1
    0xd8dce0, // SNOW
    0x6a98c0, // GLINT0
    0x90b8d8, // GLINT1
    0xc0d8ec, // GLINT2
    0xe0601c, // LANTERN0
    0xf8a838, // LANTERN1
    0xf0d890, // WINDOW
    0xc03010, // FIRE0
    0xf07020, // FIRE1
    0xf8d040, // FIRE2
    0xd8f070, // FIREFLY
    0x363a44, // ROOFG0
    0x50566a, // ROOFG1
    0x707a8c, // ROOFG2
    0x1c4838, // ROOFJ0
    0x2a6a50, // ROOFJ1
    0x4a8c68, // ROOFJ2
    0x8c6414, // ROOFY0
    0xc09020, // ROOFY1
    0xe8c048, // ROOFY2
    0x681c18, // RED0
    0x9c2c20, // RED1
    0xd04830, // RED2
    0x948c80, // WALL0
    0xbcb4a4, // WALL1
    0xe0d8c8, // WALL2
    0x48301e, // WOOD0
    0x684428, // WOOD1
    0x8a5c34, // WOOD2
    0xae7c48, // WOOD3
    0x6c3424, // BRICK0
    0x8c4630, // BRICK1
    0xac6040, // BRICK2
    0x58585e, // STONE0
    0x7a7a80, // STONE1
    0x9e9ea2, // STONE2
    0xc4c4c4, // STONE3
    0xc8b884, // PAPER0
    0xece0b0, // PAPER1
    0x7c6430, // THATCH0
    0xa8884a, // THATCH1
    0x5a5a62, // SMOKE0
    0x8a8a92, // SMOKE1
    0xb8b8bc, // SMOKE2
    0x8a3010, // NEWT0
    0xc8501c, // NEWT1
    0xf08030, // NEWT2
    0x4a3a20, // TOAD0
    0x6e5a30, // TOAD1
    0x96804a, // TOAD2
    0x1e5a20, // FROG0
    0x36882c, // FROG1
    0x6ab83c, // FROG2
    0xa85c70, // AXO0
    0xe08ca0, // AXO1
    0xf8c0c8, // AXO2
    0x1a181e, // SALA0
    0x302c36, // SALA1
    0xf0c020, // SALAY
    0x3c4a1c, // BULL0
    0x5a6a28, // BULL1
    0x7c8c3c, // BULL2
    0x7a5a3c, // CYC0
    0xa07c54, // CYC1
    0xc8a070, // CYC2
    0xa09478, // ELF0
    0xccc09c, // ELF1
    0xf0e8c8, // ELF2
    0x3a5c1c, // GOB0
    0x5a8228, // GOB1
    0x84ac3c, // GOB2
    0x3a4a3a, // ORC0
    0x546a50, // ORC1
    0x728c68, // ORC2
    0x3a4a5c, // TROLL0
    0x56687a, // TROLL1
    0x7a8c9e, // TROLL2
    0xf8f8f0, // EYE
    0x100c10, // PUPIL
    0xe8d8a0, // BELLY
    0xe06070, // TONGUE
    0x1c6450, // JADE0
    0x309070, // JADE1
    0x58c0a0, // JADE2
    0xf0ece0, // COTTON
    0xf0e0a8, // SILK
    0xb01830, // CRIMSON
    0xe87898, // PINK
    0x8c2818, // WOODRED
    0x6c2c78, // PURPLE
    0xf0e040, // CANARY
    0xe0a020, // GOLDYEL
    0x7c5430, // TEABROWN
    0x1c5030, // DKGREEN
    0x40a840, // BRGREEN
    0x9cd080, // LTGREEN
    0x2c70c8, // SKYBLUE
    0x9cd0d8, // EGGBLUE
    0x26262a, // BLACKDYE
    0x283c88, // INDIGO
    0x1c2ca0, // ROYAL
    0x8c4c24, // COPPER0
    0xc87c44, // COPPER1
    0xa8acb0, // TIN
    0x4a4c52, // IRON0
    0x6c7078, // IRON1
    0x9ca8b8, // STEEL
    0x7c5c24, // BRONZE0
    0xb08c40, // BRONZE1
    0xa8b0b8, // SILVER0
    0xe8ecf0, // SILVER1
    0xa04c30, // RCLAY
    0xc8a050, // YCLAY
    0x6c7c90, // BCLAY
    0xe0dcd0, // WCLAY
    0x3c3834, // KCLAY
    0x7c4c5c, // PCLAY
    0x2c5c24, // LEAF0
    0x4c8c30, // LEAF1
    0x7cb848, // LEAF2
    0xa8842c, // GRAIN0
    0xdcbc5c, // GRAIN1
    0x2a2a2e, // COAL
    0x6a5a50, // ORE
    0xe8e8e8, // SALT
    0xf4f0e4, // SUGAR
    0x2848a0, // PORC
    0x24160f, // PANEL0
    0x3c2418, // PANEL1
    0x5a3824, // PANEL2
    0xc89a3c, // TRIM
    0xf0e4c8, // TEXT
    0xa89880, // TEXT_DIM
    0x6ac850, // GOOD
    0xf0b030, // WARN
    0xe04030, // BAD
    0xf8f0a0, // HILITE
    0xf8f8f8, // SELECT
    0x50c850, // GHOST_OK
    0xd04030, // GHOST_NO
    0x0c0a08, // SHADOW
    0x0a0c18, // NIGHT
    0xf4f0e8, // BUBBLE
    0xb8b0a0, // BUBBLE_LO
    0xe04860, // HEART
    0x9cb4e0, // ZZZ
    0x7c8494, // HERON0
    0xb4bcc8, // HERON1
    0xe4e8ec, // HERON2
    0xe0a020, // BEAK
    0x18181e, // CROW0
    0x34343e, // CROW1
];

/// One colour at DAC precision.
pub fn rgb(i: u8) -> u32 {
    RGB.get(i as usize).copied().unwrap_or(0) & 0xFC_FC_FC
}

fn scale(c: u32, num: u32, tint: (u32, u32, u32)) -> u32 {
    let r = ((c >> 16) & 255) * num / 256 + tint.0;
    let g = ((c >> 8) & 255) * num / 256 + tint.1;
    let b = (c & 255) * num / 256 + tint.2;
    (r.min(255) << 16 | g.min(255) << 8 | b.min(255)) & 0xFC_FC_FC
}

/// The palette at frame `t` and daylight `light` (0 noon .. 255 darkest night). Background ramps
/// darken and cool toward night; glow indices stay lit; water glints and fire rotate slowly.
pub fn palette(t: u32, light: u8) -> [u32; 256] {
    let mut p = [0u32; 256];
    for (i, c) in RGB.iter().enumerate() {
        p[i] = c & 0xFC_FC_FC;
    }
    let dark = light as u32;
    if dark > 0 {
        let num = 256 - dark * 150 / 255;
        let tint = (0, dark * 4 / 255, dark * 22 / 255);
        for i in BG_LO..=BG_HI {
            p[i as usize] = scale(RGB[i as usize], num, tint);
        }
        // the ink hull of foreground sprites stays; their colours stay.
    }
    // slow ambient cycling (a step every 10 frames, under a second at 15 FPS)
    let k = (t / 10) as usize;
    let gl = [RGB[GLINT0 as usize], RGB[GLINT1 as usize], RGB[GLINT2 as usize]];
    for j in 0..3 {
        p[(GLINT0 as usize) + j] = gl[(j + k) % 3] & 0xFC_FC_FC;
    }
    let fi = [RGB[FIRE0 as usize], RGB[FIRE1 as usize], RGB[FIRE2 as usize]];
    let kf = (t / 4) as usize;
    for j in 0..3 {
        p[(FIRE0 as usize) + j] = fi[(j + kf) % 3] & 0xFC_FC_FC;
    }
    // fireflies only show at night: by day they match the canopy
    if dark < 120 {
        p[FIREFLY as usize] = p[CANOPY2 as usize];
    } else if (t / 7 + 3) % 5 == 0 {
        p[FIREFLY as usize] = p[CANOPY1 as usize];
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_is_dac_exact() {
        for t in [0, 37, 500] {
            for l in [0, 128, 255] {
                for c in palette(t, l) {
                    assert_eq!(c & 0x03_03_03, 0);
                }
            }
        }
    }
}
