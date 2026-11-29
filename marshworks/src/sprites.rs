//! All the pixel art for Marshworks: the folk, the goods they push, the buildings of the town, the
//! crops and wild things of the marsh, and the interface icons. Everything is a character grid or
//! painted by code with integer shapes in the fixed palette of `art.rs`; foreground sprites carry
//! a 1 px ink hull (AGENTS.md 4) and grounded ones stand on their bottom row (AGENTS.md 5).
use crate::art::*;
use crate::defs::*;

mod build;
mod folk;
mod goods;
mod kit;
mod nature;
mod ui;

pub use kit::{variety_ramp, Ramp};

/// A map tile is 12 x 12 logical pixels.
pub const TILE: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose { Stand, Walk, Push, Pull, Work, Sleep, Eat, Cheer }

/// Every pose, in sheet order.
pub const POSES: [Pose; 8] =
    [Pose::Stand, Pose::Walk, Pose::Push, Pose::Pull, Pose::Work, Pose::Sleep, Pose::Eat, Pose::Cheer];

/// How many distinct frames a pose has (`frame` wraps modulo this).
pub fn pose_frames(p: Pose) -> u8 {
    match p {
        Pose::Walk => 4,
        Pose::Stand | Pose::Sleep => 1,
        _ => 2,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Renown, Food, Bed, Heart, Zzz, Hammer, Question, Pause, Play, Fast, Bin, Hire, Build, Demolish,
    Road, Bridge, Dike, Sell, Pin, Star, Warning, Flood, Heron, Tool, Clock, Sun, Moon, Rain, Snow,
    Leaf, Stuck, Arrow, Cross, Check, Crown, Folk, Upkeep, Speech, Fist, Eye, Scroll, Auto,
}

/// Every icon, in declaration order.
pub const ICONS: [Icon; 42] = [
    Icon::Renown, Icon::Food, Icon::Bed, Icon::Heart, Icon::Zzz, Icon::Hammer, Icon::Question,
    Icon::Pause, Icon::Play, Icon::Fast, Icon::Bin, Icon::Hire, Icon::Build, Icon::Demolish,
    Icon::Road, Icon::Bridge, Icon::Dike, Icon::Sell, Icon::Pin, Icon::Star, Icon::Warning,
    Icon::Flood, Icon::Heron, Icon::Tool, Icon::Clock, Icon::Sun, Icon::Moon, Icon::Rain,
    Icon::Snow, Icon::Leaf, Icon::Stuck, Icon::Arrow, Icon::Cross, Icon::Check, Icon::Crown,
    Icon::Folk, Icon::Upkeep, Icon::Speech, Icon::Fist, Icon::Eye, Icon::Scroll, Icon::Auto,
];

/// A 10 x 10 icon of good `GOODS[g]` coloured by its own variety and the varieties it carries
/// (tag ids: a fabric dyed "indigo", a knife of "bronze", a kit of "oak").
pub fn good_icon(g: u16, carried: &[u16]) -> Sprite {
    goods::good_icon(g, carried)
}

/// One frame of a creature, at most 12 x 14 with its hull, standing on its bottom row, facing
/// right unless `left`. `frame` wraps by the pose's frame count.
pub fn creature(k: Kind, pose: Pose, frame: u8, left: bool) -> Sprite {
    let s = folk::creature(k, pose, frame);
    if left {
        s.flipped()
    } else {
        s
    }
}

/// A 16 x 16 bust of a kind for the creature panel.
pub fn portrait(k: Kind) -> Sprite {
    folk::portrait(k)
}

/// The old giant-salamander magistrate in his official's hat and robe, 24 x 24.
pub fn magistrate() -> Sprite {
    folk::magistrate()
}

/// The building of `SITES[site]`: `w * TILE` wide and `h * TILE` tall plus up to 14 px of roof
/// rising above the footprint; blit it with its bottom row on the footprint's bottom row.
/// `frame` animates smoke and wheels; `lit` lights the windows for the night.
pub fn building(site: usize, frame: u32, lit: bool) -> Sprite {
    build::building(site, frame, lit)
}

/// A 9 x 9 interface icon.
pub fn icon(i: Icon) -> Sprite {
    ui::icon(i)
}

/// A planted good growing on a field tile: 12 x 12 (trees taller, bottom-aligned), growth 0
/// (seedling) to 3 (ripe).
pub fn crop(g: u16, growth: u8) -> Sprite {
    nature::crop(g, growth)
}

/// A wild resource feature by its `wild` name (`GoodDef::wild`); `ripe` false is the
/// harvested, regrowing look. Ground features are 12 x 12, trees up to 14 x 22, bottom-aligned.
pub fn wild(feature: &str, ripe: bool) -> Sprite {
    nature::wild(feature, ripe)
}

/// A grey heron in flight, ~16 x 12, facing right unless `left`; 4 frames.
pub fn heron(frame: u8, left: bool) -> Sprite {
    let s = nature::heron(frame);
    if left {
        s.flipped()
    } else {
        s
    }
}

/// A heron standing in the shallows, facing right.
pub fn heron_standing() -> Sprite {
    nature::heron_standing()
}

/// A crow flapping, ~10 x 8; 2 frames.
pub fn crow(frame: u8, left: bool) -> Sprite {
    let s = nature::crow(frame);
    if left {
        s.flipped()
    } else {
        s
    }
}

/// The delivered great work `GOODS[g]` standing on its plinth, about 20 x 24.
pub fn great_work(g: u16) -> Sprite {
    goods::great_work(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hulled(s: &Sprite) -> bool {
        // every opaque pixel on the sprite's edge is ink (the hull closes the shape)
        (0..s.w).all(|x| {
            [s.get(x, 0), s.get(x, s.h - 1)].iter().all(|&c| c == 0 || c == INK)
        }) && (0..s.h).all(|y| [s.get(0, y), s.get(s.w - 1, y)].iter().all(|&c| c == 0 || c == INK))
    }

    #[test]
    fn creatures_fit_and_stand() {
        for k in KINDS {
            for p in POSES {
                for f in 0..4 {
                    for left in [false, true] {
                        let s = creature(k, p, f, left);
                        assert!(s.w <= 12 && s.h <= 14, "{k:?} {p:?} is {}x{}", s.w, s.h);
                        assert!(!s.is_empty());
                        // planted: something on the bottom row, and it is the hull under the feet
                        assert!((0..s.w).any(|x| s.get(x, s.h - 1) != 0), "{k:?} {p:?} floats");
                        assert!(hulled(&s), "{k:?} {p:?} has no hull");
                    }
                }
            }
            let p = portrait(k);
            assert_eq!((p.w, p.h), (16, 16));
        }
        let m = magistrate();
        assert_eq!((m.w, m.h), (24, 24));
    }

    #[test]
    fn every_good_has_an_icon() {
        for g in 0..GOODS.len() as u16 {
            let s = good_icon(g, &[]);
            assert_eq!((s.w, s.h), (10, 10), "{}", GOODS[g as usize].id);
            assert!(!s.is_empty(), "{}", GOODS[g as usize].id);
            assert!(hulled(&s), "{}", GOODS[g as usize].id);
        }
    }

    #[test]
    fn varieties_change_the_colour() {
        let fabric = good("dyed_fabric");
        let a = good_icon(fabric, &[tag("cotton"), tag("indigo")]);
        let b = good_icon(fabric, &[tag("cotton"), tag("crimson")]);
        assert_ne!(a.px, b.px);
        let knife = good("knife");
        assert_ne!(good_icon(knife, &[tag("bronze")]).px, good_icon(knife, &[tag("steel")]).px);
        for t in 0..TAGS.len() as u16 {
            if !variety_of(t).is_empty() {
                assert!(variety_ramp(t).is_some(), "no colour for variety {}", TAGS[t as usize]);
            }
        }
    }

    #[test]
    fn buildings_fit_their_footprints() {
        for (i, s) in SITES.iter().enumerate() {
            for lit in [false, true] {
                let b = building(i, 7, lit);
                assert_eq!(b.w, s.w * TILE, "{}", s.id);
                assert!(b.h >= s.h * TILE && b.h <= s.h * TILE + 14, "{} is {} tall", s.id, b.h);
                assert!(!b.is_empty(), "{}", s.id);
            }
        }
    }

    #[test]
    fn icons_crops_wilds_and_birds() {
        for i in ICONS {
            let s = icon(i);
            assert_eq!((s.w, s.h), (9, 9), "{i:?}");
            assert!(!s.is_empty());
        }
        for s in SITES.iter().filter(|s| s.kind == SiteKind::Field) {
            for &g in s.recipes {
                for growth in 0..4 {
                    let c = crop(g, growth);
                    assert!(c.w == 12 && c.h >= 12 && c.h <= 20, "{}", GOODS[g as usize].id);
                    assert!(!c.is_empty());
                }
            }
        }
        for g in GOODS.iter().filter(|g| !g.wild.is_empty()) {
            for ripe in [false, true] {
                let w = wild(g.wild, ripe);
                assert!(w.w <= 14 && w.h <= 22 && !w.is_empty(), "{}", g.wild);
            }
        }
        for f in 0..4 {
            assert!(!heron(f, false).is_empty() && !crow(f, true).is_empty());
        }
        assert!(!heron_standing().is_empty());
        for s in SITES.iter().filter(|s| s.wants != NO_GOOD) {
            let w = great_work(s.wants);
            assert!(w.w <= 24 && w.h <= 28 && !w.is_empty());
        }
    }
}
