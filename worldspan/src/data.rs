//! Every number in the game, from design document 01 (draft 2), in one place. Times are in ticks:
//! 15 ticks are one game second, and a fight round is 75 ticks.

pub const TPS: i32 = 15;
pub const ROUND_TICKS: i32 = 5 * TPS;

pub const START_LIGHT: i32 = 900;
pub const WELL_LIGHT: i32 = 3000;
pub const PULSE: i32 = 100;
pub const PULSE_EVERY: i32 = 50;
/// Movers (pulses, build streams) travel `MOVE_BASE` progress per tick; a tile is `TILE_STEPS`.
pub const MOVE_BASE: i32 = 15;
pub const TILE_STEPS: i32 = 30;
pub const RACK: usize = 4;
pub const CRACKED_HP: i32 = 120;
pub const HARD_HP: i32 = 400;
pub const HARDEN_ROUNDS: i32 = 2;
pub const CRUMBLE_EVERY: i32 = 3 * TPS;
pub const DORMANT_TICKS: i32 = 45 * TPS;
pub const FIELD_R: i32 = 10;
pub const SIGHT: i32 = 8;
pub const REPAIR_WAIT: i32 = 10 * TPS;
pub const NEW_WELL_ROUNDS: i32 = 12;
pub const HIDE_R: i32 = 6;
pub const SITE_HP_PCT: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Faction {
    Forms,
    Electric,
    Marsh,
    Carto,
    Chron,
    Rad,
    Lost,
}

pub const FACTIONS: [Faction; 7] = [
    Faction::Forms,
    Faction::Electric,
    Faction::Marsh,
    Faction::Carto,
    Faction::Chron,
    Faction::Rad,
    Faction::Lost,
];

impl Faction {
    pub fn name(self) -> &'static str {
        match self {
            Faction::Forms => "THE FORMS",
            Faction::Electric => "TOMORROW ELECTRIC",
            Faction::Marsh => "THE MARSH",
            Faction::Carto => "THE CARTOGRAPHERS",
            Faction::Chron => "THE CHRONICLE",
            Faction::Rad => "THE RADIANTS",
            Faction::Lost => "THE LOST WING",
        }
    }
    pub fn album(self) -> &'static str {
        match self {
            Faction::Forms => "ABSTRACT OBJECTS",
            Faction::Electric => "THE MARVELOUS ELECTRICAL WORLD OF TOMORROW",
            Faction::Marsh => "THE ENCHANTED FOREST OF NAIBIHPMA",
            Faction::Carto => "STELLAR CARTOGRAPHY",
            Faction::Chron => "VIRTUAL HISTORY",
            Faction::Rad => "BACKGROUND MUSIC RADIATION",
            Faction::Lost => "LOST WING",
        }
    }
    /// The sprite file's key, and the music folder.
    pub fn key(self) -> &'static str {
        match self {
            Faction::Forms => "forms",
            Faction::Electric => "electric",
            Faction::Marsh => "marsh",
            Faction::Carto => "carto",
            Faction::Chron => "chron",
            Faction::Rad => "rad",
            Faction::Lost => "lost",
        }
    }
    /// First palette index of the faction's 12 colours (ramps A-C, D-F, G-I, J-L).
    pub fn pal(self) -> u8 {
        32 + 12 * self as u8
    }
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn roster(self) -> &'static [Kind] {
        use Kind::*;
        match self {
            Faction::Forms => &[Alpha, Epsilon, Beta, Delta, Gamma, Zeta],
            Faction::Electric => &[Junction, Streetlamp, Pylon, Tesla, Museum, Starbridge, Depot],
            Faction::Marsh => &[LeyStone, DewCup, Spitter, Bastion, StarPond, Loom, Croak],
            Faction::Carto => &[Beacon, Dish, Probe, Moonlet, Vesta, Launcher, Array],
            Faction::Chron => &[Hearth, Sling, WatchFire, Palisade, Standard, GreatWork],
            Faction::Rad => &[Solar, Ultraviolet, Gravitational, Nebular, Maser, Antimatter],
            Faction::Lost => &[Door, Cabinet, WrongTurn, Hours, Fog, LongHall, NextGame],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Core,
    Tap,
    Relay,
    Alpha,
    Epsilon,
    Beta,
    Delta,
    Gamma,
    Zeta,
    Junction,
    Streetlamp,
    Pylon,
    Tesla,
    Museum,
    Starbridge,
    Depot,
    LeyStone,
    DewCup,
    Spitter,
    Bastion,
    StarPond,
    Loom,
    Croak,
    Beacon,
    Dish,
    Probe,
    Moonlet,
    Vesta,
    Launcher,
    Array,
    Hearth,
    Sling,
    WatchFire,
    Palisade,
    Standard,
    GreatWork,
    Solar,
    Ultraviolet,
    Gravitational,
    Nebular,
    Maser,
    Antimatter,
    Door,
    Cabinet,
    WrongTurn,
    Hours,
    Fog,
    LongHall,
    NextGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    None,
    Ring,
    Cone,
    Line,
    Lob,
    Field,
    Aura,
    Drift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Source,
    Gun,
    Wall,
    Mirror,
    Field,
    Aura,
    Utility,
    Economy,
}

/// A piece's numbers. Chronicle pieces depend on their Age; everything else ignores it.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub name: &'static str,
    pub faction: Option<Faction>,
    pub role: Role,
    pub shape: Shape,
    /// 0 for Sources and shared pieces; 1-3 otherwise (the Chronicle uses Ages instead).
    pub tier: u8,
    pub size: i32,
    pub tall: bool,
    pub hp: i32,
    pub cost: i32,
    pub range: i32,
    pub min_range: i32,
    pub dmg: i32,
    pub reload: i32,
    pub sight: i32,
    /// The piece needs a facing (Line, Cone, Drift, the Beta mirror, the Moonlet's direction).
    pub facing: bool,
}

const fn st(
    name: &'static str,
    faction: Option<Faction>,
    role: Role,
    shape: Shape,
    tier: u8,
    size: i32,
    tall: bool,
    hp: i32,
    cost: i32,
) -> Stats {
    Stats {
        name,
        faction,
        role,
        shape,
        tier,
        size,
        tall,
        hp,
        cost,
        range: 0,
        min_range: 0,
        dmg: 0,
        reload: 0,
        sight: SIGHT,
        facing: false,
    }
}

impl Stats {
    const fn gun(mut self, range: i32, dmg: i32, reload: i32) -> Stats {
        self.range = range;
        // A gun sees as far as it shoots (hidden pieces still hide beyond 6 tiles).
        if range > self.sight && dmg > 0 {
            self.sight = range;
        }
        self.dmg = dmg;
        self.reload = reload;
        self.facing = matches!(self.shape, Shape::Line | Shape::Cone | Shape::Drift);
        self
    }
    const fn min(mut self, m: i32) -> Stats {
        self.min_range = m;
        self
    }
    const fn sees(mut self, s: i32) -> Stats {
        self.sight = s;
        self
    }
    const fn faced(mut self) -> Stats {
        self.facing = true;
        self
    }
    pub fn is_source(&self) -> bool {
        self.role == Role::Source
    }
}

/// What each piece does, factually, for tooltips.
pub fn desc(kind: Kind) -> &'static str {
    use Kind::*;
    match kind {
        Core => "LOSE IT AND YOU LOSE",
        Tap => "ON A WELL: SENDS LIGHT HOME",
        Relay => "CLAIMS AN ISLET, COLLECTS LIGHT",
        Alpha | Door => "SOURCE: A FIELD TO BUILD IN",
        Epsilon | Probe => "SMALL GUN, FIRES ALL ROUND",
        Beta => "MIRROR: TURNS LINE SHOTS 90 DEG",
        Delta => "TWO IN A ROW: A PANE STOPS SHOTS",
        Gamma => "LINE GUN: EVERY OTHER SHOT PASSES WALLS",
        Zeta => "LINE BEAM: MORE PER ALIGNED FORM",
        Junction => "SOURCE: POWERS ELECTRIC PIECES",
        Streetlamp => "SMALL GUN, LIGHTS HIDDEN THINGS",
        Pylon => "TWO STRING A CABLE OVER THE VOID",
        Tesla => "ARCS TO 3 MORE NEARBY ENEMIES",
        Museum => "COPIES ENEMY TOWERS KILLED NEAR IT",
        Starbridge => "HEAVY LINE GUN",
        Depot => "RUNS THE EXPRESS ON YOUR RAILS",
        LeyStone => "SOURCE: LEY LINES GROW THINGS FAST",
        DewCup => "LIGHT FROM MIST, OUT IN THE VOID",
        Spitter => "LOBS VENOM OVER WALLS",
        Bastion => "WALL THAT REGROWS",
        StarPond => "HEALS NEAR IT, SWALLOWS LOBS",
        Loom => "TURNS AN ENEMY TOWER ON ITS OWN",
        Croak => "CRACKS ENEMY BRIDGES AROUND IT",
        Beacon => "SOURCE: SEES AND CHARTS",
        Dish => "CHARTS ENEMIES FOR YOUR ARRAYS",
        Moonlet => "ORBITS A TALL PIECE, BLOCKS SHOTS",
        Vesta => "WALL THAT PULLS IN LOBS",
        Launcher => "SENDS A ROCK DOWN A LANE",
        Array => "LONGEST LINE GUN, CHARTED ONLY",
        Hearth => "SOURCE: FIELD GROWS WITH THE AGES",
        Sling => "LOBS OVER WALLS",
        WatchFire => "FIRES ALL ROUND",
        Palisade => "WALL",
        Standard => "TWO IN A ROW: A SCREEN STOPS SHOTS",
        GreatWork => "HEAVY LINE GUN",
        Solar => "SOURCE: FLARES AT ENEMIES NEAR IT",
        Ultraviolet => "BURNS ALL NEAR IT, REVEALS",
        Gravitational => "PULLS IN LOBS AND ROCKS",
        Nebular => "HIDES YOUR PIECES INSIDE IT",
        Maser => "LINE BEAM, HOTTER ON ONE TARGET",
        Antimatter => "CHARGES, THEN DESTROYS ONE ENEMY",
        Cabinet => "GUN THAT LEVELS UP AS IT HITS",
        WrongTurn => "WALL THE RIVAL SEES AS A GUN",
        Hours => "ENEMIES INSIDE FIRE AT HALF SPEED",
        Fog => "ENEMIES INSIDE CAN'T SEE",
        LongHall => "LINE GUN THAT LEVELS UP",
        NextGame => "BRINGS BACK PIECES LOST NEAR IT",
    }
}

/// The Chronicle's Ages.
pub const AGES: [&str; 5] = ["PREHISTORY", "STONE AGE", "GOLDEN AGE", "SPACE AGE", "POSTHISTORY"];
pub const AGE_COST: [i32; 4] = [1000, 1600, 2200, 2800];
pub const AGE_TICKS: i32 = 45 * TPS;

pub fn stats(kind: Kind, age: u8) -> Stats {
    use Faction::*;
    use Kind::*;
    use Role as R;
    use Shape as S;
    let a = age.min(4) as usize;
    let f = Some;
    match kind {
        Core => st("CORE", None, R::Source, S::None, 0, 3, true, 5000, 0).sees(10),
        Tap => st("TAP", None, R::Economy, S::None, 0, 1, false, 600, 300),
        Relay => st("RELAY", None, R::Economy, S::None, 0, 2, true, 1500, 600),

        Alpha => st("ALPHA", f(Forms), R::Source, S::None, 0, 2, true, 700, 400),
        Epsilon => st("EPSILON", f(Forms), R::Gun, S::Ring, 1, 1, false, 250, 150).gun(7, 8, 7),
        Beta => st("BETA", f(Forms), R::Mirror, S::None, 1, 1, true, 900, 350).faced(),
        Delta => st("DELTA", f(Forms), R::Field, S::Field, 2, 1, false, 800, 600).gun(12, 0, 0),
        Gamma => st("GAMMA", f(Forms), R::Gun, S::Line, 2, 1, true, 900, 1000).gun(26, 70, 37),
        Zeta => st("ZETA", f(Forms), R::Gun, S::Line, 3, 2, true, 700, 1600).gun(30, 40, 90),

        Junction => st("JUNCTION", f(Electric), R::Source, S::None, 0, 2, true, 1000, 500),
        Streetlamp => st("STREETLAMP", f(Electric), R::Gun, S::Ring, 1, 1, false, 350, 150).gun(7, 10, 12).sees(12),
        Pylon => st("PYLON", f(Electric), R::Utility, S::None, 1, 1, true, 500, 250),
        Tesla => st("TESLA COIL", f(Electric), R::Gun, S::Ring, 2, 1, true, 700, 600).gun(9, 25, 30),
        Museum => st("MUSEUM", f(Electric), R::Utility, S::None, 2, 2, true, 1200, 800).gun(10, 0, 0),
        Starbridge => st("STARBRIDGE", f(Electric), R::Gun, S::Line, 3, 2, true, 1100, 1200).gun(34, 70, 45),
        Depot => st("DEPOT", f(Electric), R::Utility, S::None, 3, 2, true, 1500, 1500),

        LeyStone => st("LEY STONE", f(Marsh), R::Source, S::None, 0, 2, true, 2500, 450),
        DewCup => st("DEW CUP", f(Marsh), R::Economy, S::None, 1, 1, false, 300, 250),
        Spitter => st("SPITTER TOAD", f(Marsh), R::Gun, S::Lob, 1, 1, false, 450, 450).gun(14, 12, 52).min(4),
        Bastion => st("BARK BASTION", f(Marsh), R::Wall, S::None, 1, 1, true, 1300, 300),
        StarPond => st("STAR POND", f(Marsh), R::Aura, S::Aura, 2, 1, false, 700, 700).gun(6, 0, 0),
        Loom => st("DAOT'S LOOM", f(Marsh), R::Utility, S::None, 2, 1, true, 800, 900).gun(10, 0, 30 * TPS),
        Croak => st("GORF'S CROAK", f(Marsh), R::Aura, S::Aura, 3, 2, true, 1200, 1300).gun(12, 0, 20 * TPS),

        Beacon => st("BEACON", f(Carto), R::Source, S::None, 0, 2, true, 800, 350).sees(12),
        Dish => st("SURVEY DISH", f(Carto), R::Utility, S::None, 1, 1, true, 500, 250).sees(24),
        Probe => st("PROBE NEEDLE", f(Carto), R::Gun, S::Ring, 1, 1, false, 300, 150).gun(8, 12, 10),
        Moonlet => st("MOONLET", f(Carto), R::Wall, S::None, 1, 1, false, 900, 400).faced(),
        Vesta => st("VESTA BLOCK", f(Carto), R::Wall, S::None, 2, 1, true, 2800, 500),
        Launcher => st("'OUMUAMUA", f(Carto), R::Gun, S::Drift, 2, 1, true, 900, 800).gun(30, 300, 45 * TPS),
        Array => st("LONG BASELINE ARRAY", f(Carto), R::Gun, S::Line, 3, 2, true, 900, 1100).gun(40, 90, 45),

        Hearth => {
            let hp = [800, 900, 1000, 1100, 1200][a];
            st("HEARTH", f(Chron), R::Source, S::None, 0, 2, true, hp, 450)
        }
        Sling => {
            let (r, d, hp) = [(10, 8, 400), (14, 20, 500), (18, 32, 600), (22, 44, 700), (24, 54, 800)][a];
            st(["SLING", "CATAPULT", "BOMBARD", "ROCKET BATTERY", "RENDERED STRIKE"][a], f(Chron), R::Gun, S::Lob, 0, 1, false, hp, 300)
                .gun(r, d, 60)
                .min(4)
        }
        WatchFire => {
            let (r, d, hp) = [(6, 8, 350), (7, 12, 420), (8, 16, 500), (9, 20, 580), (9, 24, 650)][a];
            st(["SPEAR POST", "ARCHER TOWER", "MUSKET BASTION", "FLAK ARRAY", "LIGHT LATTICE"][a], f(Chron), R::Gun, S::Ring, 0, 1, true, hp, 200)
                .gun(r, d, 15)
        }
        Palisade => {
            let hp = [600, 1500, 2200, 2800, 3000][a];
            st(["STAKES", "STONE WALL", "CASTLE WALL", "BLAST SHIELD", "FIREWALL"][a], f(Chron), R::Wall, S::None, 0, 1, true, hp, 250)
        }
        Standard => {
            let hp = [600, 600, 750, 900, 1000][a];
            st(["BANNER", "BANNER LINE", "SILK SCREEN", "FORCE FENCE", "RENDER BOUNDARY"][a], f(Chron), R::Field, S::Field, 1, 1, false, hp, 500)
                .gun(12, 0, 0)
        }
        GreatWork => {
            let (r, d, hp) = [(26, 50, 1000), (26, 50, 1000), (26, 50, 1000), (32, 70, 1100), (36, 85, 1200)][a];
            st(["LIGHTHOUSE", "LIGHTHOUSE", "LIGHTHOUSE", "ORBITAL LASER", "RECURSION"][a], f(Chron), R::Gun, S::Line, 2, 2, true, hp, 1300)
                .gun(r, d, 45)
        }

        Solar => st("SOLAR", f(Rad), R::Source, S::Aura, 0, 2, true, 900, 450).gun(6, 60, 30 * TPS),
        Ultraviolet => st("ULTRAVIOLET", f(Rad), R::Aura, S::Aura, 1, 1, false, 500, 200).gun(6, 9, TPS),
        Gravitational => st("GRAVITATIONAL", f(Rad), R::Aura, S::Aura, 2, 1, false, 900, 700).gun(7, 0, TPS),
        Nebular => st("NEBULAR", f(Rad), R::Aura, S::Aura, 2, 1, false, 700, 650).gun(6, 0, 0),
        Maser => st("MICROWAVE MASER", f(Rad), R::Gun, S::Line, 2, 1, true, 800, 850).gun(26, 2, TPS),
        Antimatter => st("ANTIMATTER", f(Rad), R::Gun, S::Ring, 3, 2, true, 600, 1200).gun(10, 0, 40 * TPS),

        Door => st("DOOR", f(Lost), R::Source, S::None, 0, 2, true, 800, 400),
        Cabinet => st("LEVEL CABINET", f(Lost), R::Gun, S::Ring, 1, 1, false, 350, 200).gun(7, 8, 12),
        WrongTurn => st("WRONG TURN", f(Lost), R::Wall, S::None, 1, 1, true, 1200, 250).faced(),
        Hours => st("THE HOURS", f(Lost), R::Aura, S::Aura, 2, 1, true, 800, 700).gun(8, 0, 0),
        Fog => st("BECOMING LOST", f(Lost), R::Aura, S::Aura, 2, 1, false, 600, 600).gun(10, 0, 0),
        LongHall => st("LONG HALL", f(Lost), R::Gun, S::Line, 2, 1, true, 900, 1000).gun(24, 45, 45),
        NextGame => st("NEXT GAME", f(Lost), R::Utility, S::None, 3, 2, true, 1000, 1300).gun(8, 0, 0),
    }
}

/// Faction-specific numbers.
pub mod rules {
    use super::TPS;
    pub const ALIGN_R: i32 = 8;
    pub const ALIGN_PCT: i32 = 25;
    pub const ALIGN_MAX: i32 = 3;
    pub const GAMMA_WAVE: i32 = 15;
    pub const ZETA_PIERCE: usize = 4;
    pub const TESLA_JUMPS: usize = 3;
    pub const TESLA_HOP: i32 = 2;
    pub const PYLON_SPAN: i32 = 10;
    pub const CABLE_TICKS: i32 = 20 * TPS;
    pub const EXPRESS_FIRE: i32 = 20;
    pub const EXPRESS_R: i32 = 3;
    pub const DERAIL_DMG: i32 = 300;
    pub const EXPRESS_RESPAWN: i32 = 30 * TPS;
    pub const GROW_TICKS: i32 = 60 * TPS;
    pub const GROW_START: i32 = 40;
    pub const LEY_SPAN: i32 = 12;
    pub const MARSH_HARDEN: i32 = 2;
    pub const DEW: i32 = 30;
    pub const DEW_EVERY: i32 = 10 * TPS;
    pub const DEW_MIN_DIST: i32 = 15;
    pub const DEW_SHARE_R: i32 = 4;
    pub const VENOM_DPS: i32 = 3;
    pub const VENOM_TICKS: i32 = 8 * TPS;
    pub const REGROW_TICKS: i32 = 30 * TPS;
    pub const POND_HEAL_PCT: i32 = 1;
    pub const BEWITCH_TICKS: i32 = 10 * TPS;
    pub const CHART_TICKS: i32 = 20 * TPS;
    pub const CHART_PCT: i32 = 25;
    pub const MOON_R: i32 = 2;
    pub const MOON_PERIOD: i32 = 8 * TPS;
    pub const VESTA_PULL: i32 = 3;
    pub const ROGUE_HP: i32 = 600;
    pub const ROGUE_HIT_COST: i32 = 200;
    pub const ROGUE_STEP: i32 = TPS;
    pub const UV_SEE: i32 = 5;
    pub const TIDE_DPS: i32 = 2;
    pub const MASER_STEP: i32 = 4 * TPS;
    pub const MASER_MAX: i32 = 20;
    pub const ANTI_CORE: i32 = 1500;
    pub const FIRED_SEEN: i32 = 5 * TPS;
    pub const LEVEL_DMG: i32 = 400;
    pub const TURN_EVERY: i32 = 30 * TPS;
    pub const FOG_SIGHT: i32 = 2;
    pub const CREDITS: i32 = 3;
    pub const CREDIT_COST: i32 = 300;
    pub const RESPAWN_TICKS: i32 = 5 * TPS;
    pub const EXPLODE_PCT: i32 = 25;
}

/// Bridge piece shapes: 2 to 5 tiles, as offsets from the first tile.
pub const POLYS: &[&[(i32, i32)]] = &[
    &[(0, 0), (1, 0)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (1, 0), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (1, 0), (2, 0), (2, 1)],
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
    &[(0, 0), (1, 0), (1, 1), (2, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (3, 1)],
    &[(0, 0), (1, 0), (2, 0), (1, 1), (1, 2)],
    &[(0, 0), (1, 0), (1, 1), (2, 1), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)],
    &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
    &[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)],
];

/// The piece's tiles after `rot` quarter turns clockwise, shifted so the minimum is (0,0).
pub fn poly_tiles(poly: usize, rot: u8) -> Vec<(i32, i32)> {
    let mut t: Vec<(i32, i32)> = POLYS[poly]
        .iter()
        .map(|&(x, y)| match rot % 4 {
            0 => (x, y),
            1 => (-y, x),
            2 => (-x, -y),
            _ => (y, -x),
        })
        .collect();
    let mx = t.iter().map(|p| p.0).min().unwrap();
    let my = t.iter().map(|p| p.1).min().unwrap();
    for p in &mut t {
        p.0 -= mx;
        p.1 -= my;
    }
    t.sort();
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roster_kind_belongs_to_its_faction() {
        for f in FACTIONS {
            for &k in f.roster() {
                assert_eq!(stats(k, 0).faction, Some(f), "{k:?}");
            }
            assert!(f.roster().iter().any(|&k| stats(k, 0).is_source()));
        }
    }

    #[test]
    fn no_gun_reaches_past_forty() {
        for f in FACTIONS {
            for &k in f.roster() {
                for a in 0..5 {
                    assert!(stats(k, a).range <= 40);
                }
            }
        }
    }

    #[test]
    fn rotations_keep_tile_counts() {
        for p in 0..POLYS.len() {
            for r in 0..4 {
                assert_eq!(poly_tiles(p, r).len(), POLYS[p].len());
            }
        }
    }
}
