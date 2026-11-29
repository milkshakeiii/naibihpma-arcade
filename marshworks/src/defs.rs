//! The shapes of the generated data (`gen.rs`, from Monster Workshop's tech tree plus Marshworks'
//! additions) and the hand-written tables: the creature kinds, the abilities, the seasons.

pub const NO_TAG: u16 = u16::MAX;
pub const NO_GOOD: u16 = u16::MAX;

#[derive(Debug)]
pub struct GoodDef {
    pub id: &'static str,
    pub name: &'static str,
    /// What the good is (tag ids into `gen::TAGS`).
    pub tags: &'static [u16],
    /// One tag group per input slot.
    pub ins: &'static [&'static [u16]],
    /// Per input slot, the categories whose varieties flow into the output.
    pub carry: &'static [&'static [u16]],
    pub tools: &'static [&'static [u16]],
    pub tool_w: &'static [u8],
    pub workshop: bool,
    /// Production time in game seconds (4 game seconds a tick); a plant's regrow time in ticks.
    pub time: u32,
    pub qty: u8,
    pub fixed: bool,
    pub quality: bool,
    pub skill: u8,
    pub sec: &'static [u8],
    pub destab: &'static [u8],
    pub transfer: &'static [u8],
    pub diff: u8,
    /// 0..5 = STR DEX CON INT WIS CHA
    pub ability: u8,
    /// Raw base value; 0 for crafted goods.
    pub value: u16,
    pub density: u16,
    pub rarity: u8,
    /// Storage volume x 10.
    pub volume10: u16,
    pub shares: u8,
    pub big: bool,
    /// The variety this good is, or NO_TAG.
    pub variety: u16,
    /// The wild feature it's gathered from ("" if it isn't wild).
    pub wild: &'static str,
    /// Meals it gives at the Granary (0 = not food).
    pub food: u8,
    pub treat: bool,
    /// Made from no inputs at a workshop (bees, slaking lime).
    pub from_nothing: bool,
}

impl GoodDef {
    pub fn is_raw(&self) -> bool {
        self.ins.is_empty() && !self.from_nothing
    }
    pub fn has_tag(&self, t: u16) -> bool {
        self.tags.contains(&t)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SiteKind {
    Hall,
    Work,
    Store,
    Drop,
    Home,
    Tower,
    Dike,
    Bridge,
    Road,
    Field,
    Plinth,
}

#[derive(Debug)]
pub struct SiteDef {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: SiteKind,
    pub w: i32,
    pub h: i32,
    pub start: bool,
    /// Goods (indices into GOODS) made here; for a field, the crops it can be planted with.
    pub recipes: &'static [u16],
    /// Tool tag groups always at hand here.
    pub lends: &'static [&'static [u16]],
    /// One good per tag group, pushed in, to build it.
    pub build: &'static [&'static [u16]],
    pub skill: u8,
    /// Renown paid when the plan is laid.
    pub renown: u16,
    pub slots: u16,
    pub beds: u8,
    pub comfort: u8,
    /// Drops: "any", "food", "treat".
    pub accepts: &'static str,
    /// Plinths: the great work they want, and how many.
    pub wants: u16,
    pub count: u8,
    pub need_water: bool,
    pub need_coast: bool,
}

pub use crate::gen::{GOODS, SITES, SKILLS, START_GOODS, TAGS, TRANSFER, VARIETY_OF};

pub fn tag(name: &str) -> u16 {
    TAGS.iter().position(|t| *t == name).map(|i| i as u16).unwrap_or(NO_TAG)
}

pub fn good(id: &str) -> u16 {
    GOODS.iter().position(|g| g.id == id).map(|i| i as u16).unwrap_or(NO_GOOD)
}

pub fn site(id: &str) -> usize {
    SITES.iter().position(|s| s.id == id).unwrap_or_else(|| panic!("no site {id}"))
}

pub fn skill(name: &str) -> u8 {
    SKILLS.iter().position(|s| *s == name).map(|i| i as u8).unwrap_or(0)
}

/// The categories a variety tag belongs to.
pub fn variety_of(t: u16) -> &'static [u16] {
    VARIETY_OF
        .iter()
        .find(|(v, _)| *v == t)
        .map(|(_, c)| *c)
        .unwrap_or(&[])
}

// ---- creature kinds ----------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Newt,
    Toad,
    TreeFrog,
    Axolotl,
    Salamander,
    Bullfrog,
    Cyclops,
    Elf,
    Goblin,
    Orc,
    Troll,
}

pub const KINDS: [Kind; 11] = [
    Kind::Newt,
    Kind::Toad,
    Kind::TreeFrog,
    Kind::Axolotl,
    Kind::Salamander,
    Kind::Bullfrog,
    Kind::Cyclops,
    Kind::Elf,
    Kind::Goblin,
    Kind::Orc,
    Kind::Troll,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ability {
    /// Newt: crafting takes 15% less time.
    QuickHands,
    /// Toad: herons won't land within 6 tiles; keeps watch at a tower.
    Watchful,
    /// Tree frog: gathers from trees, groves and woodlots in half the time.
    Climber,
    /// Axolotl: wades water and flood, never drowns goods it pushes through shallows.
    Gills,
    /// Fire salamander: kiln, smelter, foundry and smithy work takes 30% less time.
    Fireborn,
    /// Bullfrog: a work song, 10% faster work for everyone working within 4 tiles.
    WorkSong,
    /// Cyclops: heavy goods slow it half as much (push capacity x1.5).
    StrongBack,
    /// Elf: forgets half as much of what it isn't practising.
    LongMemory,
    /// Goblin: one gather in five turns up one good more.
    Scrounger,
    /// Orc: pulls a stuck good three times as fast, and has a third hand.
    Shoulder,
    /// Troll: cheap, eats twice as much.
    Lumbering,
}

pub struct KindDef {
    pub kind: Kind,
    pub name: &'static str,
    pub monster: bool,
    /// STR DEX CON INT WIS CHA
    pub stats: [i32; 6],
    pub cost: i32,
    pub hands: u8,
    pub ability: Ability,
    /// Applied skills it would rather do (by name).
    pub likes: &'static [&'static str],
    /// Meals a day.
    pub appetite: u8,
}

pub const KIND_DEFS: [KindDef; 11] = [
    KindDef { kind: Kind::Newt, name: "Newt", monster: false, stats: [9, 15, 10, 12, 10, 10], cost: 30, hands: 2,
        ability: Ability::QuickHands, likes: &["spinning", "weaving", "textiles", "sericulture", "dyeing"], appetite: 1 },
    KindDef { kind: Kind::Toad, name: "Toad", monster: false, stats: [14, 8, 15, 8, 12, 8], cost: 40, hands: 2,
        ability: Ability::Watchful, likes: &["hauling", "harvesting", "threshing", "milling"], appetite: 1 },
    KindDef { kind: Kind::TreeFrog, name: "Tree Frog", monster: false, stats: [8, 17, 9, 11, 10, 13], cost: 45, hands: 2,
        ability: Ability::Climber, likes: &["gathering", "harvesting", "painting", "pottery"], appetite: 1 },
    KindDef { kind: Kind::Axolotl, name: "Axolotl", monster: false, stats: [9, 10, 12, 13, 16, 10], cost: 60, hands: 2,
        ability: Ability::Gills, likes: &["prospecting", "chemistry", "dyeing", "confectionery"], appetite: 1 },
    KindDef { kind: Kind::Salamander, name: "Fire Salamander", monster: false, stats: [12, 10, 16, 10, 11, 8], cost: 80, hands: 2,
        ability: Ability::Fireborn, likes: &["firing", "casting", "blacksmithing", "stone_carving"], appetite: 1 },
    KindDef { kind: Kind::Bullfrog, name: "Bullfrog", monster: false, stats: [13, 9, 13, 9, 9, 16], cost: 60, hands: 2,
        ability: Ability::WorkSong, likes: &["hauling", "confectionery", "wagon_driving", "carpentry"], appetite: 2 },
    KindDef { kind: Kind::Cyclops, name: "Cyclops", monster: true, stats: [18, 10, 16, 8, 10, 8], cost: 100, hands: 2,
        ability: Ability::StrongBack, likes: &["hauling", "stone_carving", "prospecting", "harvesting"], appetite: 2 },
    KindDef { kind: Kind::Elf, name: "Elf", monster: true, stats: [8, 16, 10, 18, 12, 10], cost: 150, hands: 2,
        ability: Ability::LongMemory, likes: &["painting", "weaving", "sericulture", "casting", "chemistry"], appetite: 1 },
    KindDef { kind: Kind::Goblin, name: "Goblin", monster: true, stats: [8, 18, 10, 10, 8, 16], cost: 50, hands: 2,
        ability: Ability::Scrounger, likes: &["gathering", "spinning", "textiles", "blacksmithing"], appetite: 1 },
    KindDef { kind: Kind::Orc, name: "Orc", monster: true, stats: [16, 10, 18, 8, 10, 8], cost: 300, hands: 3,
        ability: Ability::Shoulder, likes: &["hauling", "blacksmithing", "casting", "carpentry"], appetite: 2 },
    KindDef { kind: Kind::Troll, name: "Troll", monster: true, stats: [12, 8, 14, 8, 10, 8], cost: 15, hands: 2,
        ability: Ability::Lumbering, likes: &["hauling", "prospecting"], appetite: 2 },
];

pub fn kind_def(k: Kind) -> &'static KindDef {
    &KIND_DEFS[KINDS.iter().position(|x| *x == k).unwrap()]
}

// ---- time ----------------------------------------------------------------------------------------

/// 15 ticks a second.
pub const TPS: u32 = 15;
/// A day lasts three real minutes at 1x.
pub const DAY_TICKS: u32 = TPS * 180;
/// A season is four days; a year four seasons.
pub const SEASON_DAYS: u32 = 4;
pub const YEAR_DAYS: u32 = SEASON_DAYS * 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Spring,
    Rains,
    Autumn,
    Winter,
}

pub fn season_of_day(day: u32) -> Season {
    match (day % YEAR_DAYS) / SEASON_DAYS {
        0 => Season::Spring,
        1 => Season::Rains,
        2 => Season::Autumn,
        _ => Season::Winter,
    }
}
