//! Shared drawing helpers and the colours of materials (the varieties goods are made of).
use crate::art::*;
use crate::defs::*;

/// A three-step colour ramp: dark, mid, light.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ramp {
    pub d: u8,
    pub m: u8,
    pub l: u8,
}

pub const fn r(d: u8, m: u8, l: u8) -> Ramp {
    Ramp { d, m, l }
}

/// Default materials for goods that carry no variety.
pub const OAKWOOD: Ramp = r(WOOD1, WOOD2, WOOD3);
pub const IRON: Ramp = r(IRON0, IRON1, STEEL);
pub const BAMBOO: Ramp = r(LEAF0, LEAF1, LEAF2);
pub const CLOTH: Ramp = r(WALL1, COTTON, EYE);
pub const GREYSTONE: Ramp = r(STONE0, STONE1, STONE2);
pub const REDCLAY: Ramp = r(BRICK0, RCLAY, BRICK2);
pub const GRAINS: Ramp = r(GRAIN0, GRAIN1, SILK);

/// The colours of a variety tag, by its name in `gen::TAGS`.
pub fn ramp_named(name: &str) -> Option<Ramp> {
    Some(match name {
        // ---- woods: the colour of the cut timber (bark is drawn darker)
        "oak" => r(WOOD1, WOOD2, WOOD3),
        "pine" => r(WOOD2, WOOD3, PAPER0),
        "hemlock" => r(BRICK0, BRICK1, WOOD3),
        "elm" => r(TOAD0, TOAD1, TOAD2),
        "jujube" => r(RED0, WOODRED, BRICK2),
        "scholartree" => r(THATCH0, THATCH1, YCLAY),
        "camphor" => r(WOOD0, TEABROWN, WOOD3),
        "sandalwood" => r(BRONZE0, YCLAY, PAPER0),
        "paulownia" => r(WALL0, PAPER0, PAPER1),
        "sappanwood" => r(RED0, RED1, RED2),
        "mulberry" => r(WOOD0, WOOD1, WOOD2),
        "willow" => r(REED0_FG, THATCH1, PAPER1),
        "palm" => r(THATCH0, THATCH1, PAPER0),
        "elder" => r(ORC0, ELF0, ELF1),
        "juniper" => r(BRICK0, COPPER0, COPPER1),
        "rhododendron" => r(PCLAY_D, PCLAY, AXO0),
        "berberine" => r(BRONZE0, GOLDYEL, CANARY),
        "smoke tree" => r(COPPER0, GOLDYEL, ROOFY2),
        "bayberry" => r(WOOD0, BRICK1, BRICK2),
        // ---- bamboos
        "arrow bamboo" => r(LEAF0, LEAF1, LEAF2),
        "moso bamboo" => r(BULL0, BULL1, BULL2),
        // ---- stones
        "granite" => r(STONE0, STONE1, STONE2),
        "basalt" => r(INK, COAL, IRON0),
        "limestone" => r(WALL0, WALL1, WALL2),
        "marble" => r(WALL1, WALL2, EYE),
        "sandstone" => r(BRICK0, BRICK1, BRICK2),
        "slate" => r(ROOFG0, ROOFG1, ROOFG2),
        // ---- metals
        "copper" => r(COPPER0, COPPER1, NEWT2),
        "tin" => r(STONE1, TIN, WALL2),
        "bronze" => r(BRONZE0, BRONZE1, ROOFY2),
        "cast iron" => r(COAL, IRON0, IRON1),
        "wrought iron" => r(IRON0, IRON1, TIN),
        "steel" => r(IRON1, STEEL, SILVER1),
        "silver" => r(STEEL, SILVER0, SILVER1),
        // ---- clays
        "red clay" => r(BRICK0, RCLAY, BRICK2),
        "yellow clay" => r(THATCH0, YCLAY, PAPER0),
        "blue clay" => r(IRON0, BCLAY, STEEL),
        "white clay" => r(WALL0, WCLAY, COTTON),
        "black clay" => r(INK, KCLAY, IRON0),
        "purple clay" => r(PCLAY_D, PCLAY, AXO0),
        "porcelain" => r(WALL1, WCLAY, SUGAR),
        // ---- dyes
        "crimson" => r(RED0, CRIMSON, RED2),
        "pink" => r(AXO0, PINK, BLOOM1_FG),
        "wood red" => r(RED0, WOODRED, BRICK2),
        "purple" => r(BLACKDYE, PURPLE, PCLAY),
        "canary yellow" => r(GOLDYEL, CANARY, HILITE),
        "golden yellow" => r(BRONZE0, GOLDYEL, ROOFY2),
        "tea brown" => r(WOOD0, TEABROWN, WOOD3),
        "dark green" => r(BLACKDYE, DKGREEN, LEAF0),
        "bright green" => r(LEAF0, BRGREEN, LTGREEN),
        "light green" => r(BRGREEN, LTGREEN, COTTON),
        "deep sky blue" => r(INDIGO, SKYBLUE, EGGBLUE),
        "eggshell blue" => r(BCLAY, EGGBLUE, COTTON),
        "black" => r(INK, BLACKDYE, IRON0),
        "indigo" => r(BLACKDYE, INDIGO, SKYBLUE),
        "royal blue" => r(INDIGO, ROYAL, SKYBLUE),
        // ---- textiles
        "cotton" => r(WALL1, COTTON, EYE),
        "silk" => r(PAPER0, SILK, PAPER1),
        "hemp" => r(THATCH0, THATCH1, PAPER0),
        "ramie" => r(WALL0, WALL1, WALL2),
        "velvetleaf" => r(TOAD1, TOAD2, PAPER0),
        "kudzu" => r(BULL1, BULL2, PAPER0),
        "climbing hempvine" => r(TEABROWN, WOOD3, SILK),
        // ---- grains
        "rice" => r(GRAIN0, GRAIN1, SILK),
        "wheat" => r(BRONZE0, GOLDYEL, GRAIN1),
        "barley" => r(THATCH0, THATCH1, PAPER0),
        "dark barley" => r(WOOD0, TEABROWN, THATCH1),
        "sorghum" => r(RED0, WOODRED, BRICK2),
        "little millet" => r(BRONZE0, YCLAY, CANARY),
        "sesame" => r(WALL0, PAPER0, SILK),
        // ---- oils
        "rapeseed" => r(BRONZE0, GOLDYEL, CANARY),
        "safflower" => r(COPPER0, NEWT1, NEWT2),
        "tung" => r(TEABROWN, BRONZE1, ROOFY2),
        // ---- indigo plants (leaves)
        "indigofera" => r(DKGREEN, JADE1, JADE2),
        "pigweed indigo" => r(LEAF0, LEAF1, LEAF2),
        "knotweed indigo" => r(FROG0, FROG1, FROG2),
        "woad" => r(BULL0, BULL1, BULL2),
        // ---- sugar canes
        "white sugar" => r(WALL1, SUGAR, EYE),
        "brown sugar" => r(WOOD1, TEABROWN, WOOD3),
        // ---- the rest
        "pumpkin" => r(COPPER0, NEWT1, NEWT2),
        "die" => r(WOOD1, WOOD2, WOOD3),
        "mirror" => r(WOOD1, WOOD2, WOOD3),
        _ => return None,
    })
}

// A few stand-ins for colours the foreground lacks (the background ramps darken at night).
pub const REED0_FG: u8 = BULL1;
pub const PCLAY_D: u8 = BRICK0;
pub const BLOOM1_FG: u8 = AXO2;

/// The colours of variety tag `t`, if it is a variety.
pub fn variety_ramp(t: u16) -> Option<Ramp> {
    TAGS.get(t as usize).and_then(|n| ramp_named(n))
}

/// Is variety tag `t` one of category `cat` (a tag name such as "metal")?
pub fn is_cat(t: u16, cat: &str) -> bool {
    let c = tag(cat);
    c != NO_TAG && (t == c || variety_of(t).contains(&c))
}

/// The ramp of the first tag in `ts` that is a variety of `cat`.
pub fn find(ts: &[u16], cat: &str) -> Option<Ramp> {
    ts.iter().find(|&&t| is_cat(t, cat)).and_then(|&t| variety_ramp(t))
}

pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// Texture a region already filled with `base`: a lit top-left, a shaded bottom-right.
#[allow(clippy::too_many_arguments)]
pub fn shade_mass(s: &mut Sprite, cx: i32, cy: i32, rx: i32, ry: i32, base: u8, lo: u8, hi: u8) {
    for y in cy - ry..=cy + ry {
        for x in cx - rx..=cx + rx {
            if s.get(x, y) != base {
                continue;
            }
            let (dx, dy) = (x - cx, y - cy);
            let d = dx * ry + dy * rx;
            let edge = rx * ry;
            if d > edge * 2 / 5 || (d > edge / 6 && (x + y) & 1 == 0) {
                s.set(x, y, lo);
            } else if d < -edge * 3 / 5 && (x + y) & 1 == 0 || d < -edge * 4 / 5 {
                s.set(x, y, hi);
            }
        }
    }
}

/// Crop transparent rows from the top (never the bottom: grounded sprites keep their feet).
pub fn trim_top(s: &Sprite) -> Sprite {
    let mut top = 0;
    while top < s.h - 1 && (0..s.w).all(|x| s.get(x, top) == 0) {
        top += 1;
    }
    let mut t = Sprite::new(s.w, s.h - top);
    t.blit(s, 0, -top);
    t
}

/// A copy of `s` grown to `w` x `h`, with `s` bottom-aligned and centred.
pub fn bottom_in(s: &Sprite, w: i32, h: i32) -> Sprite {
    let mut t = Sprite::new(w, h);
    t.blit(s, (w - s.w) / 2, h - s.h);
    t
}
