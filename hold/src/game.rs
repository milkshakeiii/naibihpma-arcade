//! The game around the rules (document 04): the title, the play screen and its panel, the stock
//! window, building, rewards, the Ancient Magic, the information screens, the guided first
//! minute and hints (document 05), feedback and the end card. Everything is drawn into the
//! 400 x 300 indexed framebuffer at 15 FPS; input arrives latched, in order.
//!
//! Majesty-style mouse controls, and every button also has a key: its yellow letter. Tab steps
//! through what's on screen, arrows scroll (or move a map cursor while placing), Enter picks,
//! Esc or right-click backs out.

use crate::art::*;
use crate::data::*;
use crate::fb::{Fb, FB_W};
use crate::terrain::{dist, idx, on_map, Tile, MH, MW, SQ};
use crate::world::elder::Answer;
use crate::world::marsh::hint;
use crate::world::{clock, day_tick, is_night, is_orb, Bubble, Ev, Id, RKind, RTarget, Scen, Task, World, STARS_TO_LIGHT};

pub const K_TAB: u8 = 1;
pub const K_ENTER: u8 = 2;
pub const K_ESC: u8 = 3;
pub const K_BACK: u8 = 4;
pub const K_UP: u8 = 5;
pub const K_DOWN: u8 = 6;
pub const K_LEFT: u8 = 7;
pub const K_RIGHT: u8 = 8;
pub const K_F2: u8 = 9;
pub const K_F3: u8 = 10;
pub const K_F4: u8 = 11;
pub const K_F5: u8 = 12;
pub const K_F6: u8 = 13;
pub const K_F7: u8 = 14;
pub const K_F8: u8 = 15;
pub const K_F9: u8 = 16;
pub const K_HOME: u8 = 17;
/// W, A, S, D held down (18 to 21) and let go (22 to 25): they scroll the view.
pub const K_HOLD_W: u8 = 18;
pub const K_LET_W: u8 = 22;

pub const VIEW_H: i32 = 240;
/// The build menu's rows: where the first starts below the window's top, and how tall each is.
const BM_TOP: i32 = 16;
const BM_ROW: i32 = 34;
/// The game's speeds: world ticks a frame.
pub const SPEEDS: [u32; 4] = [1, 2, 4, 8];

/// Sound effects raised this frame, as bits (the page plays them).
pub mod sfx {
    pub const CLICK: u32 = 1;
    pub const POST: u32 = 2;
    pub const ACCEPT: u32 = 4;
    pub const REFUSE: u32 = 8;
    pub const HIT: u32 = 16;
    pub const PAID: u32 = 32;
    pub const HIRE: u32 = 64;
    pub const RAID: u32 = 128;
    pub const DOWN: u32 = 256;
    pub const BUILT: u32 = 512;
    pub const FELL: u32 = 1024;
    pub const WON: u32 = 2048;
    pub const CURSE: u32 = 4096;
    pub const LEVEL: u32 = 8192;
    pub const BOLT: u32 = 16384;
    pub const NOPE: u32 = 32768;
    pub const STAR: u32 = 65536;
    pub const MADE: u32 = 131072;
}

/// Map squares to a minimap pixel, and where the minimap sits.
const MINI: i32 = 2;
const MINI_AT: (i32, i32) = (314, 243);

/// How long a finished item's icon rises from its workshop, and holds, in frames.
const MADE_RISE: u32 = 12;
const MADE_HOLD: u32 = 8;
/// How long a failed strike's word shows: half a second.
const STRIKE_MARK: u32 = 8;

#[derive(Clone, Copy, Debug)]
pub enum In {
    Move(i32, i32),
    Down(u8, i32, i32),
    Up(u8, i32, i32),
    Key(u8, bool),
    Char(char),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Play,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sel {
    None,
    C(Id),
    B(Id),
    Flag(Id),
    Husk(Id),
    Ground(usize),
    /// A resource spot, by its place in `World::spots`.
    Spot(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Info {
    Heroes,
    Folk,
    Rewards,
    Log,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Normal,
    BuildMenu(Id),
    Place(Id, BKind),
    Route(Id),
    Puddle,
    Explore,
    Spells,
    Aim(Spell),
    Stock(Id),
    Info(Info),
    Menu,
    Feedback,
    Note,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    /// CALL HOME (document 07).
    Call,
    /// The Star Pond's REGROW switch (document 07).
    Regrow,
    Flow,
    Reward,
    More,
    Less,
    Withdraw,
    Build,
    Choose(BKind),
    Hatch,
    Stock,
    Route,
    Unroute,
    Puddle,
    Explore,
    CancelSite,
    Pause,
    Fast,
    Magic,
    Screens,
    Spell(Spell),
    Plus,
    Minus,
    Defaults,
    Keep,
    Change,
    Drop,
    Note,
    Back,
    Resume,
    Restart,
    Hints,
    Again,
    Start,
    FlagOf,
    Scenario,
}

#[derive(Clone, Debug)]
struct Button {
    label: String,
    key: char,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    act: Act,
    enabled: bool,
    icon: Option<UiLook>,
}

/// The guided first minute (document 05).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lesson {
    Elder,
    Offer,
    Weigh,
    Raise,
    Cave,
    Wait,
    // Starfall's (document 06).
    SfGoal,
    SfFetch,
    SfNight,
    SfDive,
    SfDiver,
    SfAlone,
    // Gorf's bog's (document 09).
    BgEye,
    BgWait,
    BgDusk,
    BgLight,
    // The Underbrush's (document 10).
    UbGoal,
    UbOffer,
    UbRefuse,
    UbLine,
    Done,
}

pub struct Game {
    pub world: World,
    pub fb: Fb,
    art: Art,
    out: Vec<u8>,
    cursor_px: Vec<u8>,
    pub screen: Screen,
    inputs: Vec<In>,
    pub sfx: u32,
    pub outbox: Vec<String>,
    pub mouse: (i32, i32),
    pub cam: (i32, i32),
    pub sel: Sel,
    pub mode: Mode,
    pub paused: bool,
    /// Which of `SPEEDS` the game runs at.
    pub speed: usize,
    scanlines: bool,
    pub hints_on: bool,
    pub lesson: Lesson,
    lesson_t: u32,
    /// ENTER on a first lesson's goal line moved it on to its second line.
    goal_seen: bool,
    line: Option<(String, u32)>,
    buttons: Vec<Button>,
    stock_line: usize,
    note: String,
    cursor_sq: Option<(i32, i32)>,
    tick: u32,
    seed: u64,
    message: Option<(String, u32)>,
    cam_goal: Option<(i32, i32)>,
    info_scroll: usize,
    pub frames: u32,
    shots: Vec<((i32, i32), (i32, i32), u8, u32)>,
    dew_hint: bool,
    /// Whether the one-off line about dew in brackets has been shown.
    bracket_hint: bool,
    /// W, A, S, D held.
    held: [bool; 4],
    /// Which scenario the title has chosen.
    pub scen: Scen,
    /// Stars falling: where they land, what they are, and when (for the streak).
    streaks: Vec<((i32, i32), Item, u32)>,
    /// The guided start's two stars, on the ground.
    lesson_g: [Option<usize>; 2],
    /// Items just made: where the icon rises from (map pixels), what it is, and when.
    mades: Vec<((i32, i32), Item, u32)>,
    /// Strikes that failed lately: where, how (1 block, 2 dodge, 3 resist) and when.
    strike_marks: Vec<((i32, i32), u8, u32)>,
    /// Where the top line's news happened, if it's news (document 07: jump to it).
    line_at: Option<(i32, i32)>,
    /// The latest news: where, and the frame it came (the minimap pings them; J steps back
    /// through them).
    news: Vec<((i32, i32), u32)>,
    news_pick: usize,
    /// News waiting for the top line, and when the current news went up.
    news_queue: Vec<(String, (i32, i32))>,
    line_since: u32,
}

fn text_w(s: &str) -> i32 {
    Fb::text_width(s, 1)
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut g = Game {
            world: World::new(seed),
            fb: Fb::default(),
            art: Art::new(),
            out: Vec::new(),
            cursor_px: Vec::new(),
            screen: Screen::Title,
            inputs: Vec::new(),
            sfx: 0,
            outbox: Vec::new(),
            mouse: (200, 150),
            cam: (0, 0),
            sel: Sel::None,
            mode: Mode::Normal,
            paused: false,
            speed: 0,
            scanlines: true,
            hints_on: true,
            lesson: Lesson::Elder,
            lesson_t: 0,
            goal_seen: false,
            line: None,
            buttons: Vec::new(),
            stock_line: 0,
            note: String::new(),
            cursor_sq: None,
            tick: 0,
            seed,
            message: None,
            cam_goal: None,
            info_scroll: 0,
            frames: 0,
            shots: Vec::new(),
            dew_hint: false,
            bracket_hint: false,
            held: [false; 4],
            scen: Scen::Hollow,
            streaks: Vec::new(),
            lesson_g: [None, None],
            mades: Vec::new(),
            strike_marks: Vec::new(),
            line_at: None,
            news: Vec::new(),
            news_pick: 0,
            news_queue: Vec::new(),
            line_since: 0,
        };
        g.centre_on_hall();
        g.draw();
        g
    }

    fn restart(&mut self, lesson: bool) {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.world = World::new_in(self.seed, self.scen);
        self.streaks.clear();
        self.shots.clear();
        self.mades.clear();
        self.strike_marks.clear();
        self.news.clear();
        self.news_queue.clear();
        self.line_at = None;
        self.lesson_g = [None, None];
        self.sel = Sel::None;
        self.mode = Mode::Normal;
        self.paused = false;
        self.speed = 0;
        self.line = None;
        self.message = None;
        self.lesson = if lesson { self.first_lesson() } else { Lesson::Done };
        self.world.lesson = lesson && self.lesson != Lesson::Done;
        self.lesson_t = 0;
        self.goal_seen = false;
        self.screen = Screen::Play;
        self.centre_on_hall();
    }

    fn first_lesson(&self) -> Lesson {
        match self.scen {
            Scen::Starfall => Lesson::SfGoal,
            Scen::Bog => Lesson::BgEye,
            Scen::Hollow => Lesson::Elder,
            Scen::Underbrush => Lesson::UbGoal,
        }
    }

    /// Choose the scenario (on the title screen): a fresh world for it.
    pub fn set_scen(&mut self, s: Scen) {
        if self.world.scen != s || self.scen != s {
            self.scen = s;
            self.world = World::new_in(self.seed, s);
            self.lesson_g = [None, None];
            self.centre_on_hall();
        }
    }

    pub fn start(&mut self, lesson: bool) {
        self.screen = Screen::Play;
        self.lesson = if lesson { self.first_lesson() } else { Lesson::Done };
        self.world.lesson = lesson && self.lesson != Lesson::Done;
        self.lesson_t = 0;
        self.goal_seen = false;
        self.centre_on_hall();
    }

    pub fn push(&mut self, i: In) {
        self.inputs.push(i);
    }

    pub fn pause(&mut self) {
        if self.screen == Screen::Play {
            self.paused = true;
        }
    }

    pub fn wants_music(&self) -> bool {
        self.screen != Screen::Title || self.frames > 0
    }

    pub fn typing(&self) -> bool {
        self.mode == Mode::Note
    }

    fn centre_on_hall(&mut self) {
        if let Some(h) = self.world.hall() {
            let c = self.world.b(h).centre();
            self.centre_on(c);
        }
    }

    /// Centre the view on a square (for screenshots and tests).
    pub fn look_at(&mut self, sq: (i32, i32)) {
        self.cam_goal = None;
        self.centre_on(sq);
    }

    pub fn centre_on(&mut self, sq: (i32, i32)) {
        self.cam = (sq.0 * SQ + 8 - FB_W / 2, sq.1 * SQ + 8 - VIEW_H / 2);
        self.clamp_cam();
    }

    fn clamp_cam(&mut self) {
        self.cam.0 = self.cam.0.clamp(0, MW * SQ - FB_W);
        self.cam.1 = self.cam.1.clamp(0, MH * SQ - VIEW_H);
    }

    fn say(&mut self, s: impl Into<String>) {
        self.line = Some((s.into(), self.tick + 75));
        self.line_at = None;
    }

    fn nope(&mut self, s: impl Into<String>) {
        self.message = Some((s.into(), self.tick + 45));
        self.sfx |= sfx::NOPE;
    }

    // ---- the frame -----------------------------------------------------------------------------

    pub fn frame(&mut self) {
        self.frames += 1;
        self.tick += 1;
        let inputs = std::mem::take(&mut self.inputs);
        for i in inputs {
            self.input(i);
        }
        if self.screen == Screen::Play {
            self.scroll();
            let steps = if self.paused || matches!(self.mode, Mode::Menu | Mode::Note | Mode::Feedback) {
                0
            } else {
                SPEEDS[self.speed]
            };
            for _ in 0..steps {
                self.world.tick();
                self.take_events();
            }
            self.lesson_step();
            // Queued news goes up once the current news has had six seconds.
            if !self.news_queue.is_empty() && (self.line_at.is_none() || self.tick >= self.line_since + 90) {
                let (s, at) = self.news_queue.remove(0);
                self.line = Some((s, self.tick + 300));
                self.line_at = Some(at);
                self.line_since = self.tick;
            }
            if self.lesson == Lesson::Done && self.hints_on && !self.dew_hint {
                if let Some(h) = self.world.hall() {
                    if self.world.b(h).has(Item::Dew) == 0 && self.world.played() > 2 * MINUTE {
                        self.dew_hint = true;
                        self.say("THE HALL'S DEW GOES TO BUILDING AND HATCHING. HATCH:N SAVES IT.");
                    }
                }
            }
            // The first time dew is set aside, say once what the brackets mean.
            if self.lesson == Lesson::Done && self.hints_on && !self.bracket_hint && self.world.held_dew() > 0 {
                self.bracket_hint = true;
                self.say("DEW IN BRACKETS IS SET ASIDE FOR SITES AND DELIVERIES.");
            }
            if let Some(won) = self.world.over {
                if self.screen == Screen::Play && self.world.t > 0 {
                    self.screen = Screen::End;
                    self.sfx |= if won { sfx::WON } else { sfx::FELL };
                }
            }
            self.validate_sel();
        }
        self.draw();
    }

    fn take_events(&mut self) {
        let evs = std::mem::take(&mut self.world.events);
        for e in evs {
            match e {
                Ev::Say(s) => {
                    // Routine lines don't push news off the top line (document 07).
                    let news_showing = self.line_at.is_some() && self.line.as_ref().is_some_and(|l| self.tick < l.1);
                    if !news_showing && (self.lesson == Lesson::Done || !s.starts_with("A SITE")) {
                        self.line = Some((s, self.tick + 75));
                        self.line_at = None;
                    }
                }
                Ev::News(s, at) => {
                    // News stays twenty seconds, or until more news comes; news that comes while
                    // other news is new waits its turn, so none is lost (document 07).
                    let fresh = self.line_at.is_some() && self.tick < self.line_since + 90;
                    if fresh {
                        self.news_queue.push((s, at));
                    } else {
                        self.line = Some((s, self.tick + 300));
                        self.line_at = Some(at);
                        self.line_since = self.tick;
                    }
                    self.news.push((at, self.tick));
                    if self.news.len() > 8 {
                        self.news.remove(0);
                    }
                    self.news_pick = 0;
                }
                Ev::Hit => self.sfx |= sfx::HIT,
                // At most eight at once, as with bubbles; a new one on the same square replaces.
                Ev::Struck(p, how) => {
                    self.strike_marks.retain(|m| m.0 != p);
                    if self.strike_marks.len() < 8 {
                        self.strike_marks.push((p, how, self.tick));
                    }
                }
                Ev::Bolt => self.sfx |= sfx::BOLT,
                Ev::Died(_, hold) => self.sfx |= if hold { sfx::FELL } else { sfx::DOWN },
                Ev::Paid(_) => self.sfx |= sfx::PAID,
                Ev::Built(_) => self.sfx |= sfx::BUILT,
                Ev::Hatched(_) => self.sfx |= sfx::HIRE,
                Ev::Raid(_) => self.sfx |= sfx::RAID,
                Ev::Took(..) => self.sfx |= sfx::ACCEPT,
                Ev::Refused => self.sfx |= sfx::REFUSE,
                Ev::Won | Ev::Lost => {}
                Ev::Shot(a, b, k) => {
                    if self.shots.len() < 60 {
                        self.shots.push((a, b, k, self.tick));
                    }
                }
                Ev::Star(p, it) => {
                    self.streaks.push((p, it, self.tick));
                    self.sfx |= sfx::STAR;
                }
                Ev::Made(b, it) => {
                    if let Some(bi) = self.world.bi(b) {
                        // From the middle of the workshop's front, just above the maker's head.
                        let bb = &self.world.bs[bi];
                        let p = (bb.pos.0 * SQ + bb.fp.0 * SQ / 2, (bb.pos.1 + bb.fp.1) * SQ);
                        let (cx, cy) = self.cam;
                        if p.0 >= cx && p.0 < cx + FB_W && p.1 >= cy && p.1 < cy + VIEW_H + SQ {
                            self.sfx |= sfx::MADE;
                        }
                        if self.mades.len() < 20 {
                            self.mades.push((p, it, self.tick));
                        }
                    }
                }
                Ev::Hint(h) => {
                    if self.hints_on && self.lesson == Lesson::Done {
                        let s = match h {
                            hint::NOON => Some("NOON. DEW ON OPEN FERNS DRIES."),
                            hint::WATER => Some("TOO DRY. AMPHIBIANS NEED WATER."),
                            hint::RAID => Some("AN ASSAULT COMES IN A MINUTE. GUARD ITS TARGET, OR CALL HOME (C)."),
                            hint::SNAKE => Some("A SNAKE. NEWT POISON WILL NOT STOP IT."),
                            hint::SUN_ORB => Some("A SUN ORB. THE STAR POND CAN BE RAISED."),
                            hint::STONE => Some("GORF'S STONE. ITS CURSE WILL SPREAD."),
                            hint::WISP_STAR => Some("A WISP IS TAKING A STAR TO GORF'S STONE. A REWARD ON THE STONE WINS IT BACK."),
                            hint::CROW_STAR => Some("CROWS TAKE WHAT'S LEFT LYING. THEIR ROOST KEEPS IT."),
                            hint::HERON_STAR => Some("A HERON SWALLOWED A STAR. KILL IT TO GET IT BACK."),
                            hint::STAR_SPENT => Some("EVERY STAR SPENT LEAVES THE POND. SEE ITS STOCK."),
                            hint::TWELVE => Some("TWELVE. THE POND WILL LIGHT AT DUSK. KEEP THEM ALL NIGHT."),
                            hint::DAWN => Some("DAWN. HERONS HUNT BY DAY: NIGHT IS SAFER FOR FETCHING."),
                            hint::BUBBLES => Some("BUBBLES: SKULL TOO DANGEROUS, DEW WANTS MORE, SPEAR OFF TO FIGHT."),
                            _ => None,
                        };
                        if let Some(s) = s {
                            self.line = Some((s.into(), self.tick + 90));
                            self.line_at = None;
                        }
                    }
                }
            }
        }
    }

    /// Whether a spot is on the map: wild, or its building stands finished.
    fn spot_stands(w: &World, s: &crate::world::Spot) -> bool {
        s.owner == crate::world::WILD || w.bi(s.owner).is_some_and(|bi| !w.bs[bi].dead && !w.bs[bi].site)
    }

    fn validate_sel(&mut self) {
        let w = &self.world;
        let ok = match self.sel {
            Sel::None => true,
            Sel::C(c) => w.ci(c).is_some_and(|k| !w.cs[k].dead),
            Sel::B(b) => w.bi(b).is_some_and(|k| !w.bs[k].dead),
            Sel::Flag(f) => w.flag(f).is_some(),
            Sel::Husk(h) => w.husks.iter().any(|x| x.id == h && !x.gone),
            Sel::Ground(g) => w.ground.get(g).is_some_and(|x| !x.gone),
            Sel::Spot(k) => w.spots.get(k).is_some_and(|s| Self::spot_stands(w, s)),
        };
        if !ok {
            self.sel = Sel::None;
            if matches!(self.mode, Mode::Stock(_) | Mode::BuildMenu(_) | Mode::Route(_)) {
                self.mode = Mode::Normal;
            }
        }
    }

    fn scroll(&mut self) {
        if let Some(goal) = self.cam_goal {
            // Quick across the big map, slowing as it arrives (document 07: the jump was slow).
            let step = |d: i32| if d.abs() > 60 { d / 5 } else { d.clamp(-12, 12) };
            let (dx, dy) = (step(goal.0 - self.cam.0), step(goal.1 - self.cam.1));
            self.cam.0 += dx;
            self.cam.1 += dy;
            self.clamp_cam();
            if dx == 0 && dy == 0 || (self.cam.0 - goal.0).abs() + (self.cam.1 - goal.1).abs() < 3 {
                self.cam_goal = None;
            }
            return;
        }
        if matches!(self.mode, Mode::Info(_) | Mode::Menu | Mode::Note | Mode::Feedback) {
            return;
        }
        // W, A, S, D held.
        let (dx, dy) = ((self.held[3] as i32) - (self.held[1] as i32), (self.held[2] as i32) - (self.held[0] as i32));
        if dx != 0 || dy != 0 {
            self.cam.0 += dx * 8;
            self.cam.1 += dy * 8;
            self.clamp_cam();
            self.cam_goal = None;
        }
        let (mx, my) = self.mouse;
        if mx < 0 || my < 0 || mx >= FB_W || my >= VIEW_H {
            return;
        }
        let edge = 4;
        if mx < edge {
            self.cam.0 -= 8;
        }
        if mx >= FB_W - edge {
            self.cam.0 += 8;
        }
        if my < edge {
            self.cam.1 -= 8;
        }
        if my >= VIEW_H - edge {
            self.cam.1 += 8;
        }
        self.clamp_cam();
    }

    fn pan_to(&mut self, sq: (i32, i32)) {
        let goal = (sq.0 * SQ + 8 - FB_W / 2, sq.1 * SQ + 8 - VIEW_H / 2);
        self.cam_goal = Some((goal.0.clamp(0, MW * SQ - FB_W), goal.1.clamp(0, MH * SQ - VIEW_H)));
    }

    // ---- the guided start ----------------------------------------------------------------------

    fn lesson_nest(&self) -> Option<Id> {
        self.world.bs.iter().find(|b| b.kind == BKind::LoneNest && !b.dead).map(|b| b.id)
    }

    pub fn lesson_line(&self) -> Option<&'static str> {
        let since = self.tick.saturating_sub(self.lesson_t);
        Some(match self.lesson {
            Lesson::Elder if since < 70 && !self.goal_seen => "YOUR GOAL: BREAK GORF'S HOLLOW, FAR TO THE EAST.",
            Lesson::Elder => "YOU ARE THE ELDER. YOU CANNOT ORDER ANYONE.",
            Lesson::Offer => "A HERON NESTS CLOSE. OFFER DEW FOR IT.",
            Lesson::Weigh => "PIP WILL GO. BUFO WANTS MORE.",
            Lesson::Raise => "RAISE IT, IF BUFO IS WORTH IT.",
            Lesson::Cave => "THE CHORUS LOG CAN BUILD AN IRONCAP CAVE, UNDER THE CLIFFS.",
            // The test `the_lesson_quotes_the_caves_price` keeps this in step with data.rs.
            Lesson::Wait => "IT WAITS FOR 60 DEW AND 4 FUNGIWOOD. NEWTS WILL CARRY THEM.",
            Lesson::SfGoal if since < 70 && !self.goal_seen => "THE STARS ARE FALLING. KEEP TWELVE IN THE STAR POND.",
            Lesson::SfGoal => "YOU ARE THE ELDER. YOU CANNOT ORDER ANYONE.",
            Lesson::SfFetch => "A STAR FELL FAR OUT, BY THE REEDS. OFFER DEW TO FETCH IT.",
            Lesson::SfNight => "AT NIGHT THE HERONS ROOST ON THEIR NESTS. A TOAD WILL GO.",
            Lesson::SfDive => "THAT ONE SANK. ONLY AXOLOTLS DIVE. OFFER DEW FOR IT TOO.",
            Lesson::SfDiver => "ONLY XOLO CAN DIVE. PRESS MORE IF XOLO WANTS MORE.",
            Lesson::SfAlone => "NEAR STARS THEY FETCH ALONE. BY DAY, THE HERONS HUNT.",
            Lesson::BgEye if since < 70 && !self.goal_seen => "YOUR GOAL: BREAK GORF'S SUNKEN CITADEL.",
            Lesson::BgEye => "THIS IS GORF'S BOG. THE LINE AT THE TOP IS GORF'S EYE.",
            // While Gorf declares, his own line shows.
            Lesson::BgWait => return None,
            Lesson::BgDusk => "HE SENDS WHAT YOUR HEROES ARE SLOWEST AGAINST. YOU HAVE TILL DUSK.",
            Lesson::BgLight => "LIGHT HURTS WISPS. NOW WATCH HIS EYE MOVE.",
            Lesson::UbGoal if since < 70 && !self.goal_seen => "YOUR GOAL: WIPE OUT THE THREE PACKS OF THE UNDERBRUSH.",
            Lesson::UbGoal => "A PACK'S DREAD SENDS HEROES RUNNING, UNLESS AS MANY WHO CAN HURT IT STAND TOGETHER.",
            Lesson::UbOffer => "TWO SHRIKES PERCH ON THE PATH. OFFER DEW FOR ONE OF THEM.",
            Lesson::UbRefuse => "THEY WON'T GO. ONLY BUFO'S SPEAR CAN HURT A SHRIKE, AND ONE AGAINST A PACK MEANS DREAD.",
            Lesson::UbLine => "THE LINE AT THE TOP: EACH PACK, AND HOW MANY OF YOURS CAN HURT IT.",
            Lesson::Done => return None,
        })
    }

    fn next_lesson(l: Lesson) -> Lesson {
        match l {
            Lesson::Elder => Lesson::Offer,
            Lesson::Offer => Lesson::Weigh,
            Lesson::Weigh => Lesson::Raise,
            Lesson::Raise => Lesson::Cave,
            Lesson::Cave => Lesson::Wait,
            Lesson::SfGoal => Lesson::SfFetch,
            Lesson::SfFetch => Lesson::SfNight,
            Lesson::SfNight => Lesson::SfDive,
            Lesson::SfDive => Lesson::SfDiver,
            Lesson::SfDiver => Lesson::SfAlone,
            Lesson::BgEye => Lesson::BgWait,
            Lesson::BgWait => Lesson::BgDusk,
            Lesson::BgDusk => Lesson::BgLight,
            Lesson::UbGoal => Lesson::UbOffer,
            Lesson::UbOffer => Lesson::UbRefuse,
            Lesson::UbRefuse => Lesson::UbLine,
            _ => Lesson::Done,
        }
    }

    /// A Fetch reward on the guided start's star `k`, if one is posted.
    fn lesson_flag(&self, k: usize) -> Option<Id> {
        let g = self.lesson_g[k]?;
        self.world.flags.iter().find(|f| !f.done && f.kind == RKind::Fetch && f.target == RTarget::Ground(g)).map(|f| f.id)
    }

    /// Drop the guided start's star `k`, and show it.
    fn lesson_drop(&mut self, k: usize) {
        if self.lesson_g[k].is_some() {
            return;
        }
        let p = crate::terrain::starfall::LESSON_STARS[k];
        let it = if k == 0 { Item::SunOrb } else { Item::MeteorOrb };
        self.lesson_g[k] = self.world.drop_star(p, it, false);
        self.take_events();
        self.pan_to(p);
    }

    fn lesson_step(&mut self) {
        let t = self.tick;
        if self.lesson == Lesson::Done {
            return;
        }
        if self.lesson_t == 0 {
            self.lesson_t = t;
        }
        let since = t - self.lesson_t;
        let nest = self.lesson_nest();
        let flag = nest.and_then(|n| self.world.flags.iter().find(|f| !f.done && f.target == RTarget::Bldg(n)).map(|f| f.id));
        let taken = |g: &Game, k: usize| g.lesson_flag(k).and_then(|f| g.world.flag(f)).is_some_and(|f| !f.takers.is_empty());
        let next = match self.lesson {
            Lesson::SfGoal => since > 140,
            Lesson::SfFetch => {
                if since == 1 {
                    self.lesson_drop(0);
                }
                self.lesson_flag(0).is_some() || since > 1350
            }
            Lesson::SfNight => (taken(self, 0) && since > 45) || since > 200,
            Lesson::SfDive => {
                if since == 1 {
                    self.lesson_drop(1);
                }
                self.lesson_flag(1).is_some() || since > 1350
            }
            Lesson::SfDiver => (taken(self, 1) && since > 60) || since > 600,
            Lesson::SfAlone => since > 150,
            Lesson::BgEye => since > 140,
            Lesson::BgWait => !self.world.assaults.is_empty() && since > 30 || since > 1800,
            Lesson::BgDusk => {
                // Show the Star Pond, whose HATCH button makes the first axolotl.
                if since == 1 {
                    if let Some(p) = self.world.find_bld(BKind::StarPond) {
                        let c = self.world.b(p).centre();
                        self.pan_to(c);
                        self.sel = Sel::B(p);
                    }
                }
                self.world.cs.iter().any(|c| c.kind == Kind::Axolotl && c.alive()) || since > 1350
            }
            Lesson::BgLight => since > 150,
            Lesson::UbGoal => since > 160,
            Lesson::UbOffer => {
                // Show the two perched shrikes, and select one.
                let hall = self.world.hall().map(|h| self.world.b(h).centre()).unwrap_or((0, 0));
                let perched = self.world.cs.iter().filter(|c| c.alive() && c.kind == Kind::Shrike).min_by_key(|c| dist(c.pos, hall)).map(|c| (c.id, c.pos));
                if since == 1 {
                    if let Some((id, p)) = perched {
                        self.pan_to(p);
                        self.sel = Sel::C(id);
                    }
                }
                let offered = self.world.flags.iter().any(|f| !f.done && matches!(f.target, RTarget::Creature(c) if self.world.ci(c).is_some_and(|k| self.world.cs[k].kind == Kind::Shrike)));
                offered && since > 30 || since > 1350
            }
            Lesson::UbRefuse => since > 180,
            Lesson::UbLine => since > 150,
            Lesson::Elder => since > 140,
            Lesson::Offer => {
                if since == 1 {
                    if let Some(n) = nest {
                        let c = self.world.b(n).centre();
                        self.pan_to(c);
                    }
                }
                flag.is_some() || nest.is_none() || since > 1350
            }
            Lesson::Weigh => {
                let taken = flag.and_then(|f| self.world.flag(f)).is_some_and(|f| !f.takers.is_empty());
                (taken && since > 45) || since > 150 || flag.is_none()
            }
            Lesson::Raise => {
                let bufo = self.world.cs.iter().find(|c| c.name == "BUFO").map(|c| c.id);
                let took = match (flag.and_then(|f| self.world.flag(f)), bufo) {
                    (Some(f), Some(b)) => f.takers.contains(&b),
                    _ => true,
                };
                if took || since > 300 {
                    if let Some(c) = self.world.find_bld(BKind::ChorusLog) {
                        let p = self.world.b(c).centre();
                        // Show the Chorus Log and the cliffs where the cave can go.
                        let site = crate::bot::Bot::site_for(&self.world, BKind::IroncapCave, p).unwrap_or((p.0, p.1 - 4));
                        self.pan_to((site.0 + 1, site.1 + 4));
                        self.sel = Sel::B(c);
                    }
                    true
                } else {
                    false
                }
            }
            Lesson::Cave => self.world.bs.iter().any(|b| b.kind == BKind::IroncapCave && !b.dead) || since > 600,
            Lesson::Wait => since > 120,
            Lesson::Done => false,
        };
        if next {
            self.lesson = Self::next_lesson(self.lesson);
            self.lesson_t = t;
            // In the bog only the first line holds Gorf back: he declares while you learn.
            if matches!(self.lesson, Lesson::BgWait | Lesson::UbOffer) {
                self.world.lesson = false;
            }
            if self.lesson == Lesson::Done {
                self.world.lesson = false;
                self.say(match self.scen {
                    Scen::Starfall => "THE MARSH WAKES. MORE STARS WILL FALL TONIGHT.",
                    Scen::Bog => "THE BOG STIRS. WATCH HIS EYE.",
                    Scen::Hollow => "THE MARSH WAKES. HERONS AND WORSE WILL COME.",
                    Scen::Underbrush => "THE PACKS HUNT.",
                });
            }
        }
    }

    // ---- input ---------------------------------------------------------------------------------

    fn input(&mut self, i: In) {
        match i {
            In::Move(x, y) => self.mouse = (x, y),
            In::Down(b, x, y) => {
                self.mouse = (x, y);
                self.click(b, x, y);
            }
            In::Up(..) => {}
            In::Key(k, shift) => self.key(k, shift),
            In::Char(c) => self.char(c),
        }
    }

    fn click(&mut self, b: u8, x: i32, y: i32) {
        if self.screen != Screen::Play {
            if b == 0 {
                self.buttons_for_screen();
                if let Some(bt) = self.buttons.iter().find(|bt| bt.enabled && x >= bt.x && x < bt.x + bt.w && y >= bt.y && y < bt.y + bt.h).cloned() {
                    self.act(bt.act);
                }
            }
            return;
        }
        if b == 2 {
            self.back();
            return;
        }
        if b != 0 {
            return;
        }
        // Buttons first.
        if let Some(bt) = self.buttons.iter().find(|bt| x >= bt.x && x < bt.x + bt.w && y >= bt.y && y < bt.y + bt.h).cloned() {
            if bt.enabled {
                self.sfx |= sfx::CLICK;
                self.act(bt.act);
            } else if bt.act == Act::Call {
                // Say why it can't call yet, and when it can.
                self.act(bt.act);
            } else {
                self.sfx |= sfx::NOPE;
            }
            return;
        }
        // The Underbrush's packs line: clicking a pack goes to its lair (document 10).
        if self.world.scen == Scen::Underbrush && matches!(self.mode, Mode::Normal) {
            let ly = self.top_line_bottom();
            if y >= ly - 1 && y < ly + 8 {
                // Only a lair the Hold has found.
                let found = |w: &World, l: Id| { let c = w.b(l).centre(); w.map.explored[idx(c.0, c.1)] };
                let hit = self.packs_line_parts().into_iter().find(|p| p.2.is_some_and(|l| found(&self.world, l)) && x >= p.3 && x < p.3 + text_w(&p.0)).and_then(|p| p.2);
                if let Some(l) = hit {
                    let c = self.world.b(l).centre();
                    self.pan_to(c);
                    self.sel = Sel::B(l);
                    return;
                }
            }
        }
        // The top line: news jumps the view to where it happened (document 07).
        if y < 15 && self.lesson_line().is_none() {
            if let (Some(at), true) = (self.line_at, self.line.as_ref().is_some_and(|l| self.tick < l.1)) {
                self.sfx |= sfx::CLICK;
                self.pan_to(at);
                return;
            }
        }
        // The stock window's lines.
        if let Mode::Stock(_) = self.mode {
            if let Some(line) = self.stock_line_at(x, y) {
                self.stock_line = line;
                return;
            }
            let n = self.stock_items().len() as i32;
            if (100..300).contains(&x) && (30..30 + 28 + n * 10).contains(&y) {
                return;
            }
        }
        // The build menu: click a building's row to choose it.
        if let Mode::BuildMenu(src) = self.mode {
            let opts = World::buildable(self.world.b(src).kind);
            let (wx, wy, ww, h) = Self::build_menu_box(opts.len());
            if x >= wx && x < wx + ww && y >= wy && y < wy + h {
                let row = (y - wy - BM_TOP) / BM_ROW;
                if y >= wy + BM_TOP && (row as usize) < opts.len() {
                    self.sfx |= sfx::CLICK;
                    self.act(Act::Choose(opts[row as usize]));
                }
                return;
            }
        }
        // The spell list: click a spell to choose it.
        if self.mode == Mode::Spells {
            let (wx, wy, ww) = (20, 122, 360);
            if x >= wx && x < wx + ww && y >= wy && y < wy + 14 + 5 * 18 + 4 {
                let row = (y - wy - 14) / 18;
                if y >= wy + 14 && (0..5).contains(&row) {
                    self.sfx |= sfx::CLICK;
                    self.act(Act::Spell(SPELLS[row as usize]));
                }
                return;
            }
        }
        if let Mode::Info(info) = self.mode {
            if y < VIEW_H {
                let row = ((y - 30) / 10).max(0) as usize + self.info_scroll;
                self.pick_info_row(info, row);
            }
            return;
        }
        // The minimap, a pixel for every two squares.
        if (314..314 + MW / 2).contains(&x) && (243..243 + MH / 2).contains(&y) {
            let sq = ((x - 314) * 2 + 1, (y - 243) * 2 + 1);
            self.centre_on(sq);
            return;
        }
        if y >= VIEW_H {
            return;
        }
        let sq = ((x + self.cam.0) / SQ, (y + self.cam.1) / SQ);
        self.map_click(sq, (x + self.cam.0, y + self.cam.1));
    }

    fn map_click(&mut self, sq: (i32, i32), px: (i32, i32)) {
        match self.mode {
            Mode::Place(src, k) => {
                let fp = bld(k).fp;
                let pos = (sq.0 - fp.0 / 2, sq.1 - fp.1 / 2);
                match self.world.order_build(src, k, pos) {
                    Ok(id) => {
                        self.sfx |= sfx::POST;
                        self.mode = Mode::Normal;
                        self.sel = Sel::B(id);
                    }
                    Err(e) => self.nope(e),
                }
            }
            Mode::Route(a) => {
                if let Some(b) = self.world.bld_at(sq).filter(|b| self.world.b(*b).team == Team::Hold) {
                    self.world.route(a, b);
                    self.sfx |= sfx::POST;
                    self.say(format!("THE {} NOW FEEDS THE {}.", self.bname(a), self.bname(b)));
                    self.mode = Mode::Normal;
                } else {
                    self.nope("CLICK ONE OF YOUR BUILDINGS");
                }
            }
            Mode::Puddle => match self.world.mark_puddle(sq) {
                Ok(()) => self.sfx |= sfx::POST,
                Err(e) => self.nope(e),
            },
            Mode::Explore => {
                let dew = REWARD_FIRST;
                match self.world.post_reward(RKind::Explore, RTarget::Square(sq), dew) {
                    Ok(f) => {
                        self.sfx |= sfx::POST;
                        self.sel = Sel::Flag(f);
                        self.mode = Mode::Normal;
                    }
                    Err(e) => self.nope(e),
                }
            }
            Mode::Aim(s) => match self.world.cast(s, sq) {
                Ok(()) => {
                    self.sfx |= sfx::BOLT;
                    // Cast: back to normal (it used to stay aiming).
                    self.mode = Mode::Normal;
                }
                Err(e) => {
                    self.nope(e);
                    self.mode = Mode::Normal;
                }
            },
            _ => {
                self.sel = self.pick_at(sq, px);
                if self.sel != Sel::None {
                    self.sfx |= sfx::CLICK;
                }
                if !matches!(self.mode, Mode::Stock(_)) {
                    self.mode = Mode::Normal;
                } else if let Sel::B(b) = self.sel {
                    self.mode = Mode::Stock(b);
                } else {
                    self.mode = Mode::Normal;
                }
            }
        }
    }

    /// Where a reward's flag stands, in map pixels: on a creature it follows the creature as
    /// drawn, between squares, rather than the square it's stepping to.
    fn flag_at(&self, t: RTarget) -> Option<(i32, i32)> {
        let w = &self.world;
        if let RTarget::Creature(c) = t {
            let k = w.ci(c).filter(|&k| w.cs[k].alive())?;
            let (x, y) = w.cs[k].px();
            return Some((x + 10, y - 14));
        }
        let p = w.target_pos(t)?;
        Some((p.0 * SQ + 10, p.1 * SQ - 14))
    }

    /// What's under the pointer: a creature, a reward flag, a husk, an item, then a building.
    fn pick_at(&self, sq: (i32, i32), px: (i32, i32)) -> Sel {
        let w = &self.world;
        if !self.seen(sq) {
            return Sel::None;
        }
        // Flags sit on their targets: a click on the flag itself selects the reward.
        for f in w.flags.iter().filter(|f| !f.done) {
            if let Some((fx, fy)) = self.flag_at(f.target) {
                if px.0 >= fx && px.0 < fx + 8 && px.1 >= fy && px.1 < fy + 12 {
                    return Sel::Flag(f.id);
                }
            }
        }
        let mut best: Option<(i32, Id)> = None;
        for c in w.cs.iter().filter(|c| c.alive() && self.shown(c)) {
            let (cx, cy) = c.px();
            let s = self.creature_sprite(c);
            let x0 = cx + 8 - s.w / 2;
            let y0 = cy + 16 - s.h;
            if px.0 >= x0 - 2 && px.0 < x0 + s.w + 2 && px.1 >= y0 - 2 && px.1 < y0 + s.h + 2 {
                let d = (px.0 - (x0 + s.w / 2)).abs() + (px.1 - (y0 + s.h / 2)).abs();
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, c.id));
                }
            }
        }
        if let Some((_, c)) = best {
            return Sel::C(c);
        }
        if let Some(h) = w.husks.iter().find(|h| !h.gone && h.pos == sq) {
            return Sel::Husk(h.id);
        }
        if let Some(g) = w.ground.iter().position(|g| !g.gone && g.pos == sq) {
            return Sel::Ground(g);
        }
        if let Some(k) = w.spots.iter().position(|s| s.pos == sq && Self::spot_stands(w, s)) {
            return Sel::Spot(k);
        }
        if let Some(b) = w.bld_at(sq) {
            return Sel::B(b);
        }
        for b in w.bs.iter().filter(|b| !b.dead && self.seen(b.centre())) {
            let s = self.art.building(Self::blook_of(b));
            let (x0, y1) = (b.pos.0 * SQ + b.fp.0 * SQ / 2 - s.w / 2, (b.pos.1 + b.fp.1) * SQ);
            if px.0 >= x0 && px.0 < x0 + s.w && px.1 >= y1 - s.h && px.1 < y1 {
                return Sel::B(b.id);
            }
        }
        Sel::None
    }

    fn back(&mut self) {
        self.message = None;
        match self.mode {
            Mode::Normal => {
                if self.sel != Sel::None {
                    self.sel = Sel::None;
                } else {
                    self.mode = Mode::Menu;
                }
            }
            Mode::Note | Mode::Feedback => self.mode = Mode::Normal,
            _ => self.mode = Mode::Normal,
        }
        self.cursor_sq = None;
    }

    fn key(&mut self, k: u8, shift: bool) {
        if self.mode == Mode::Note {
            self.held = [false; 4];
            match k {
                K_ENTER => {
                    let n = std::mem::take(&mut self.note);
                    if !n.trim().is_empty() {
                        self.send("note", &n);
                    }
                    self.mode = Mode::Normal;
                }
                K_ESC => {
                    self.note.clear();
                    self.mode = Mode::Normal;
                }
                K_BACK => {
                    self.note.pop();
                }
                _ => {}
            }
            return;
        }
        if self.screen != Screen::Play {
            if k == K_ENTER {
                self.act(if self.screen == Screen::Title { Act::Start } else { Act::Again });
            }
            if k == K_F2 {
                self.scanlines = !self.scanlines;
            }
            return;
        }
        if (K_HOLD_W..K_HOLD_W + 4).contains(&k) {
            self.held[(k - K_HOLD_W) as usize] = true;
            return;
        }
        if (K_LET_W..K_LET_W + 4).contains(&k) {
            self.held[(k - K_LET_W) as usize] = false;
            return;
        }
        match k {
            K_ESC => self.back(),
            K_F2 => self.scanlines = !self.scanlines,
            K_F3 => self.act(Act::Fast),
            K_F4 => self.act(Act::Magic),
            K_F5 => self.mode = Mode::Info(Info::Heroes),
            K_F6 => self.mode = Mode::Info(Info::Folk),
            K_F7 => self.mode = Mode::Info(Info::Rewards),
            K_F8 => self.mode = Mode::Info(Info::Log),
            K_F9 => self.mode = Mode::Feedback,
            K_HOME => self.centre_on_hall(),
            K_TAB => self.tab(shift),
            K_ENTER if self.lesson != Lesson::Done && self.lesson_line().is_some() && self.cursor_sq.is_none() && matches!(self.mode, Mode::Normal) => {
                // A first lesson's goal line goes on to its second line, not past it.
                let since = self.tick.saturating_sub(self.lesson_t);
                if matches!(self.lesson, Lesson::Elder | Lesson::SfGoal | Lesson::BgEye | Lesson::UbGoal) && since < 70 && !self.goal_seen {
                    self.goal_seen = true;
                    return;
                }
                self.lesson_t = 0;
                // Skipping a step that drops a star still drops it.
                if self.lesson == Lesson::SfFetch {
                    self.lesson_drop(0);
                }
                if self.lesson == Lesson::SfDive {
                    self.lesson_drop(1);
                }
                self.lesson = Self::next_lesson(self.lesson);
                // In the bog Gorf declares while you learn, from the second lesson on.
                if matches!(self.lesson, Lesson::Done | Lesson::BgWait | Lesson::UbOffer) {
                    self.world.lesson = false;
                }
            }
            K_ENTER => {
                if let Some(c) = self.cursor_sq {
                    let px = (c.0 * SQ + 8, c.1 * SQ + 8);
                    self.map_click(c, px);
                }
            }
            K_UP | K_DOWN | K_LEFT | K_RIGHT => {
                let (dx, dy) = match k {
                    K_UP => (0, -1),
                    K_DOWN => (0, 1),
                    K_LEFT => (-1, 0),
                    _ => (1, 0),
                };
                if let Mode::Stock(_) = self.mode {
                    if dy != 0 {
                        let n = self.stock_items().len().max(1);
                        self.stock_line = (self.stock_line as i32 + dy).rem_euclid(n as i32) as usize;
                        return;
                    }
                }
                if let Mode::Info(_) = self.mode {
                    self.info_scroll = (self.info_scroll as i32 + dy).max(0) as usize;
                    return;
                }
                let aiming = matches!(self.mode, Mode::Place(..) | Mode::Route(_) | Mode::Puddle | Mode::Explore | Mode::Aim(_));
                if aiming {
                    let c = self.cursor_sq.unwrap_or(((self.cam.0 + FB_W / 2) / SQ, (self.cam.1 + VIEW_H / 2) / SQ));
                    let c = ((c.0 + dx).clamp(0, MW - 1), (c.1 + dy).clamp(0, MH - 1));
                    self.cursor_sq = Some(c);
                    self.keep_in_view(c);
                } else {
                    self.cam.0 += dx * 16;
                    self.cam.1 += dy * 16;
                    self.clamp_cam();
                }
            }
            _ => {}
        }
    }

    fn keep_in_view(&mut self, c: (i32, i32)) {
        let (px, py) = (c.0 * SQ, c.1 * SQ);
        if px < self.cam.0 + 16 {
            self.cam.0 = px - 16;
        }
        if px > self.cam.0 + FB_W - 32 {
            self.cam.0 = px - FB_W + 32;
        }
        if py < self.cam.1 + 16 {
            self.cam.1 = py - 16;
        }
        if py > self.cam.1 + VIEW_H - 32 {
            self.cam.1 = py - VIEW_H + 32;
        }
        self.clamp_cam();
    }

    fn char(&mut self, c: char) {
        if self.mode == Mode::Note {
            if self.note.len() < 120 && (c.is_ascii_graphic() || c == ' ') {
                self.note.push(c.to_ascii_uppercase());
            }
            return;
        }
        if self.screen != Screen::Play {
            let c = c.to_ascii_uppercase();
            self.buttons_for_screen();
            if let Some(bt) = self.buttons.iter().find(|b| b.key == c && b.enabled).cloned() {
                self.act(bt.act);
            }
            return;
        }
        if c == ' ' {
            self.act(Act::Pause);
            return;
        }
        if matches!(c, '+' | '=') {
            if let Mode::Stock(_) = self.mode {
                self.act(Act::Plus);
            } else {
                self.act(Act::More);
            }
            return;
        }
        if c == '-' {
            if let Mode::Stock(_) = self.mode {
                self.act(Act::Minus);
            } else {
                self.act(Act::Less);
            }
            return;
        }
        if let Some(d) = c.to_digit(10) {
            if self.mode == Mode::Spells && (1..=5).contains(&d) {
                self.act(Act::Spell(SPELLS[d as usize - 1]));
                return;
            }
        }
        let c = c.to_ascii_uppercase();
        if let Some(bt) = self.buttons.iter().find(|b| b.key == c).cloned() {
            if bt.enabled {
                self.sfx |= sfx::CLICK;
                self.act(bt.act);
            } else if bt.act == Act::Call {
                // Say why it can't call yet, and when it can.
                self.act(bt.act);
            } else {
                self.sfx |= sfx::NOPE;
            }
            if matches!(c, 'W' | 'A' | 'S' | 'D') {
                // A button took the letter: don't scroll as well.
                self.held = [false; 4];
            }
            return;
        }
        if c == 'P' {
            self.act(Act::Pause);
        }
        if c == 'J' {
            self.jump();
        }
    }

    /// J: the view jumps to the latest news, then to the one before, and so on (document 07).
    fn jump(&mut self) {
        if self.news.is_empty() {
            self.nope("NOTHING TO JUMP TO YET");
            return;
        }
        let k = self.news.len() - 1 - self.news_pick % self.news.len();
        let at = self.news[k].0;
        self.news_pick += 1;
        self.sfx |= sfx::CLICK;
        self.pan_to(at);
    }

    /// Tab steps through what's on screen: buildings, then creatures, nearest the centre first.
    fn tab(&mut self, back: bool) {
        let w = &self.world;
        let mut list: Vec<(i32, Sel)> = Vec::new();
        let centre = (self.cam.0 + FB_W / 2, self.cam.1 + VIEW_H / 2);
        for b in w.bs.iter().filter(|b| !b.dead) {
            let c = b.centre();
            let p = (c.0 * SQ, c.1 * SQ);
            if self.on_screen(p) && self.seen(c) {
                list.push(((p.0 - centre.0).abs() + (p.1 - centre.1).abs(), Sel::B(b.id)));
            }
        }
        for c in w.cs.iter().filter(|c| c.alive() && self.shown(c)) {
            let p = c.px();
            if self.on_screen(p) {
                list.push(((p.0 - centre.0).abs() + (p.1 - centre.1).abs() + 10_000, Sel::C(c.id)));
            }
        }
        list.sort_by_key(|x| x.0);
        if list.is_empty() {
            return;
        }
        let at = list.iter().position(|x| x.1 == self.sel);
        let next = match at {
            Some(k) if back => (k + list.len() - 1) % list.len(),
            Some(k) => (k + 1) % list.len(),
            None => 0,
        };
        self.sel = list[next].1;
        self.sfx |= sfx::CLICK;
    }

    fn on_screen(&self, p: (i32, i32)) -> bool {
        p.0 >= self.cam.0 - 8 && p.0 < self.cam.0 + FB_W && p.1 >= self.cam.1 - 8 && p.1 < self.cam.1 + VIEW_H
    }

    fn seen(&self, sq: (i32, i32)) -> bool {
        on_map(sq.0, sq.1) && self.world.map.explored[idx(sq.0, sq.1)]
    }

    /// Whether to draw a creature: always our own; others only where the Hold can see now.
    fn shown(&self, c: &crate::world::Creature) -> bool {
        c.team == Team::Hold || self.world.visible(c.pos)
    }

    fn bname(&self, b: Id) -> String {
        bld(self.world.b(b).kind).name.trim_start_matches("THE ").to_string()
    }

    // ---- actions -------------------------------------------------------------------------------

    fn act(&mut self, a: Act) {
        match a {
            Act::Start => {
                self.frames = 1;
                self.start(true);
            }
            Act::Again => self.restart(false),
            Act::Restart => self.restart(false),
            Act::Resume => self.mode = Mode::Normal,
            Act::Hints => self.hints_on = !self.hints_on,
            Act::Scenario => {
                let s = match self.scen {
                    Scen::Hollow => Scen::Starfall,
                    Scen::Starfall => Scen::Bog,
                    Scen::Bog => Scen::Underbrush,
                    Scen::Underbrush => Scen::Hollow,
                };
                self.set_scen(s);
            }
            Act::Pause => self.paused = !self.paused,
            // Each press goes a speed faster, and from the fastest back to the first.
            Act::Fast => self.speed = (self.speed + 1) % SPEEDS.len(),
            Act::Magic => self.mode = if self.mode == Mode::Spells { Mode::Normal } else { Mode::Spells },
            Act::Screens => {
                self.mode = match self.mode {
                    Mode::Info(Info::Heroes) => Mode::Info(Info::Folk),
                    Mode::Info(Info::Folk) => Mode::Info(Info::Rewards),
                    Mode::Info(Info::Rewards) => Mode::Info(Info::Log),
                    Mode::Info(Info::Log) => Mode::Normal,
                    _ => Mode::Info(Info::Heroes),
                };
                self.info_scroll = 0;
            }
            Act::Spell(s) => match self.world.spell_state(s) {
                Ok(()) => {
                    if spell(s).aimed {
                        self.mode = Mode::Aim(s);
                    } else {
                        let at = self.world.hall().map(|h| self.world.b(h).centre()).unwrap_or((0, 0));
                        if let Err(e) = self.world.cast(s, at) {
                            self.nope(e);
                        } else {
                            self.sfx |= sfx::BOLT;
                        }
                        self.mode = Mode::Normal;
                    }
                }
                Err(e) if e == "NOT ENOUGH DEW" => {
                    let s = self.world.short_of_dew(spell(s).cost);
                    self.nope(s);
                }
                Err(e) => self.nope(e),
            },
            Act::Reward => self.post_reward(),
            Act::FlagOf => {
                if let Some(f) = self.flag_on_sel() {
                    self.sel = Sel::Flag(f);
                }
            }
            Act::More | Act::Less => {
                let f = match self.sel {
                    Sel::Flag(f) => Some(f),
                    _ => self.flag_on_sel(),
                };
                if let Some(f) = f {
                    let by = if a == Act::More { REWARD_STEP } else { -REWARD_STEP };
                    if let Err(e) = self.world.change_reward(f, by) {
                        self.nope(e);
                    }
                }
            }
            Act::Withdraw => {
                let f = match self.sel {
                    Sel::Flag(f) => Some(f),
                    _ => self.flag_on_sel(),
                };
                if let Some(f) = f {
                    self.world.cancel_reward(f);
                    self.sel = Sel::None;
                }
            }
            Act::Build => {
                if let Sel::B(b) = self.sel {
                    self.mode = Mode::BuildMenu(b);
                }
            }
            Act::Choose(k) => {
                if let Mode::BuildMenu(src) = self.mode {
                    match self.world.build_blocker(src, k) {
                        None => {
                            self.mode = Mode::Place(src, k);
                            self.cursor_sq = None;
                        }
                        Some(e) => self.nope(e),
                    }
                }
            }
            Act::Hatch => {
                if let Sel::B(b) = self.sel {
                    self.world.toggle_auto_hatch(b);
                }
            }
            Act::Regrow => {
                if let Sel::B(b) = self.sel {
                    self.world.toggle_regrow(b);
                }
            }
            Act::Flow => {
                if let Sel::B(b) = self.sel {
                    self.world.toggle_flow(b);
                }
            }
            Act::Call => {
                if let Err(e) = self.world.call_home() {
                    self.nope(e);
                }
            }
            Act::Stock => {
                if let Sel::B(b) = self.sel {
                    self.mode = if self.mode == Mode::Stock(b) { Mode::Normal } else { Mode::Stock(b) };
                    self.stock_line = 0;
                }
            }
            Act::Plus | Act::Minus => {
                if let Mode::Stock(b) = self.mode {
                    let items = self.stock_items();
                    if let Some(&it) = items.get(self.stock_line) {
                        let cur = self.world.b(b).keep(it);
                        let step = if it == Item::Dew { 5 } else { 1 };
                        let n = if a == Act::Plus { cur + step } else { cur - step };
                        self.world.set_keep(b, it, n);
                    }
                }
            }
            Act::Defaults => {
                if let Mode::Stock(b) = self.mode {
                    let k = self.world.b(b).kind;
                    for (it, _) in self.world.b(b).keeps.clone() {
                        let d = bld(k).keeps.iter().find(|x| x.0 == it).map_or(0, |x| x.1);
                        self.world.set_keep(b, it, d);
                    }
                }
            }
            Act::Route => {
                if let Sel::B(b) = self.sel {
                    self.mode = Mode::Route(b);
                }
            }
            Act::Unroute => {
                if let Sel::B(b) = self.sel {
                    self.world.unroute(b);
                }
            }
            Act::Puddle => self.mode = if self.mode == Mode::Puddle { Mode::Normal } else { Mode::Puddle },
            Act::Explore => self.mode = Mode::Explore,
            Act::CancelSite => {
                if let Sel::B(b) = self.sel {
                    self.world.cancel_site(b);
                    self.sel = Sel::None;
                }
            }
            Act::Keep => self.send("keep", ""),
            Act::Change => self.send("change", ""),
            Act::Drop => self.send("drop", ""),
            Act::Note => {
                self.note.clear();
                self.mode = Mode::Note;
            }
            Act::Back => self.back(),
        }
    }

    fn flag_on_sel(&self) -> Option<Id> {
        let t = match self.sel {
            Sel::C(c) => RTarget::Creature(c),
            Sel::B(b) => RTarget::Bldg(b),
            Sel::Husk(h) => RTarget::Husk(h),
            Sel::Ground(g) => RTarget::Ground(g),
            _ => return None,
        };
        self.world.flags.iter().find(|f| !f.done && f.target == t).map(|f| f.id)
    }

    fn post_reward(&mut self) {
        let w = &self.world;
        let (kind, target) = match self.sel {
            Sel::C(c) => (RKind::Attack, RTarget::Creature(c)),
            Sel::B(b) => {
                if w.b(b).team == Team::Hold {
                    (RKind::Guard, RTarget::Bldg(b))
                } else {
                    (RKind::Attack, RTarget::Bldg(b))
                }
            }
            Sel::Husk(h) => (RKind::Fetch, RTarget::Husk(h)),
            Sel::Ground(g) => (RKind::Fetch, RTarget::Ground(g)),
            _ => return,
        };
        match self.world.post_reward(kind, target, REWARD_FIRST) {
            Ok(f) => {
                self.sfx |= sfx::POST;
                self.sel = Sel::Flag(f);
            }
            Err(e) => self.nope(e),
        }
    }

    fn send(&mut self, kind: &str, text: &str) {
        let w = &self.world;
        let heroes = w.cs.iter().filter(|c| c.alive() && c.hero()).count();
        let dew = w.hall().map_or(0, |h| w.b(h).has(Item::Dew));
        let state = format!(
            "{} dew, {} heroes, {} buildings, {} lairs left, lesson {:?}, selected {:?}",
            dew,
            heroes,
            w.hold_count(),
            w.bs.iter().filter(|b| !b.dead && b.team == Team::Gorf).count(),
            self.lesson,
            self.sel
        );
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        self.outbox.push(format!(
            "{{\"kind\":\"{}\",\"note\":\"{}\",\"game_time\":\"{}\",\"state\":\"{}\"}}",
            esc(kind),
            esc(text),
            clock(w.t),
            esc(&state)
        ));
        self.say(format!("NOTED: {}", kind.to_uppercase()));
        self.mode = Mode::Normal;
    }

    // ---- what the stock window lists

    fn stock_items(&self) -> Vec<Item> {
        let Mode::Stock(b) = self.mode else { return Vec::new() };
        let bb = self.world.b(b);
        let k = bb.kind;
        let mut v: Vec<Item> = ITEMS.iter().copied().filter(|it| limit(k, *it) > 0 || bb.keep(*it) > 0).collect();
        if k == BKind::Hall {
            v.retain(|i| *i != Item::Dew);
        }
        v
    }

    fn stock_line_at(&self, x: i32, y: i32) -> Option<usize> {
        let n = self.stock_items().len() as i32;
        let (wx, wy) = (100, 30);
        if x >= wx && x < wx + 200 && y >= wy + 14 && y < wy + 14 + n * 10 {
            return Some(((y - wy - 14) / 10) as usize);
        }
        None
    }

    fn pick_info_row(&mut self, info: Info, row: usize) {
        // The hero and folk lists start with a header line.
        let row = if matches!(info, Info::Heroes | Info::Folk) {
            match row.checked_sub(1) {
                Some(r) => r,
                None => return,
            }
        } else {
            row
        };
        let ids: Vec<Id> = match info {
            Info::Heroes => self.world.cs.iter().filter(|c| c.alive() && c.hero() && c.team == Team::Hold).map(|c| c.id).collect(),
            Info::Folk => self.world.cs.iter().filter(|c| c.alive() && c.folk() && c.team == Team::Hold).map(|c| c.id).collect(),
            Info::Rewards => {
                if let Some(f) = self.world.flags.iter().filter(|f| !f.done).nth(row) {
                    self.sel = Sel::Flag(f.id);
                    if let Some(p) = self.world.target_pos(f.target) {
                        self.centre_on(p);
                    }
                    self.mode = Mode::Normal;
                }
                return;
            }
            Info::Log => return,
        };
        if let Some(&c) = ids.get(row) {
            self.sel = Sel::C(c);
            let p = self.world.c(c).pos;
            self.centre_on(p);
            self.mode = Mode::Normal;
        }
    }

    // ---- drawing -------------------------------------------------------------------------------

    fn sky(&self) -> Sky {
        let dt = day_tick(self.world.t);
        let dark = if dt < 300 {
            1
        } else if dt < DUSK {
            0
        } else if dt < DUSK + 300 {
            1
        } else {
            2
        };
        Sky { dark, rain: self.world.weather.rain, dry: self.world.weather.dry }
    }

    pub fn present(&mut self, n: usize) -> &[u8] {
        let pal = palette(self.tick, self.sky());
        self.fb.present(&mut self.out, n, self.scanlines, &pal);
        &self.out
    }

    /// The pointer as RGBA at scale `n`: each logical pixel an exact n x n block, index 0 fully
    /// transparent, everything else fully opaque. Returns (pixels, w, h).
    pub fn cursor(&mut self, n: usize) -> (&[u8], usize, usize) {
        let s = self.art.pointer();
        let (w, h) = (s.w as usize * n, s.h as usize * n);
        let mut px = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let c = s.px[(y / n) * s.w as usize + x / n];
                if c != 0 {
                    let v = rgb(c);
                    px[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
                }
            }
        }
        self.cursor_px = px;
        (&self.cursor_px, w, h)
    }

    fn creature_sprite(&self, c: &crate::world::Creature) -> &Sprite {
        let look = match c.kind {
            Kind::Newt => Look::Newt,
            Kind::Caecilian => Look::Caecilian,
            Kind::TreeFrog => Look::TreeFrog,
            Kind::Salamander => Look::Salamander,
            Kind::ChorusToad => Look::ChorusToad,
            Kind::Toad => Look::Toad,
            Kind::Axolotl => Look::Axolotl,
            Kind::Bullfrog => Look::Bullfrog,
            Kind::Goliath => Look::Goliath,
            Kind::Olm => Look::Olm,
            Kind::Daot => Look::Daot,
            Kind::Heron => Look::Heron,
            Kind::Shrike => Look::Shrike,
            Kind::LeopardFrog => Look::LeopardFrog,
            Kind::Snake => Look::Snake,
            Kind::Crow => Look::Crow,
            Kind::Wisp => Look::Wisp,
            Kind::Turtle => Look::Turtle,
            Kind::Gorf => Look::Gorf,
        };
        let age = match c.age() {
            0 => Age::Young,
            1 => Age::Adult,
            _ => Age::Old,
        };
        let moving = c.step_t < c.step_len;
        let frame = (self.tick / 4) % 2 == 0;
        let pose = if c.dug_in {
            Pose::DugIn
        } else if c.stacks(Cond::Dreaming) >= 1.0 {
            Pose::Dream
        } else if c.info().flies && moving {
            if frame {
                Pose::Fly0
            } else {
                Pose::Fly1
            }
        } else if moving {
            if frame {
                Pose::Walk0
            } else {
                Pose::Walk1
            }
        } else if c.used.iter().any(|u| self.world.t < u.1 + 6 && ability(u.0).kind == AKind::Attack) {
            Pose::Strike
        } else if matches!(c.task, Task::Harvest { .. } | Task::Plant { .. } | Task::Tend { .. } | Task::Craft { .. } | Task::Repair { .. } | Task::DigPuddle { .. } | Task::Widen { .. }) {
            if (self.tick / 6) % 2 == 0 {
                Pose::Work0
            } else {
                Pose::Work1
            }
        } else {
            Pose::Walk0
        };
        let left = c.pos.0 < c.from.0 || (c.pos.0 == c.from.0 && c.id % 2 == 0);
        self.art.creature(look, age, pose, left)
    }

    /// A building's look as it stands now: a dew fountain shut off is dry.
    fn blook_of(b: &crate::world::Building) -> BLook {
        if b.kind == BKind::DewFountain && !b.flowing {
            return BLook::DewFountainDry;
        }
        Self::blook(b.kind)
    }

    fn blook(k: BKind) -> BLook {
        use BKind::*;
        match k {
            Hall => BLook::Hall,
            Burrow => BLook::Burrow,
            TwigLoft => BLook::TwigLoft,
            MorelCave => BLook::MorelCave,
            FairyRing => BLook::FairyRing,
            ChorusLog => BLook::ChorusLog,
            EmberLog => BLook::EmberLog,
            IroncapCave => BLook::IroncapCave,
            ToadHall => BLook::ToadHall,
            ShellForge => BLook::ShellForge,
            Cauldron => BLook::Cauldron,
            StarPond => BLook::StarPond,
            NewtHouse => BLook::NewtHouse,
            SpawningPool => BLook::SpawningPool,
            DaotsGrotto => BLook::DaotsGrotto,
            OlmsCave => BLook::OlmsCave,
            Nest => BLook::Nest,
            LoneNest => BLook::LoneNest,
            GorfStone => BLook::GorfStone,
            Wallow => BLook::Wallow,
            Rookery => BLook::Rookery,
            WispRing => BLook::WispRing,
            LeechPool => BLook::LeechPool,
            CrowRoost => BLook::CrowRoost,
            GorfHollow => BLook::GorfHollow,
            Citadel => BLook::Citadel,
            WatchStump => BLook::WatchStump,
            FernBed => BLook::FernBed,
            Lookout => BLook::Lookout,
            DewFountain => BLook::DewFountain,
        }
    }

    pub fn item_look(i: Item) -> ItemLook {
        use Item::*;
        match i {
            Dew => ItemLook::Dew,
            Fungiwood => ItemLook::Fungiwood,
            CapIngot => ItemLook::CapIngot,
            SpottedCap => ItemLook::SpottedCap,
            GlowSpores => ItemLook::GlowSpores,
            SunOrb => ItemLook::SunOrb,
            ClargentOrb => ItemLook::ClargentOrb,
            MeteorOrb => ItemLook::MeteorOrb,
            WoodenShovel => ItemLook::WoodenShovel,
            IronShovel => ItemLook::IronShovel,
            VenomwoodShovel => ItemLook::VenomwoodShovel,
            Slingshot => ItemLook::Slingshot,
            Catapult => ItemLook::Catapult,
            IronSpear => ItemLook::IronSpear,
            VenomwoodSpear => ItemLook::VenomwoodSpear,
            VenomironSpear => ItemLook::VenomironSpear,
            Chanfron => ItemLook::Chanfron,
            Peytral => ItemLook::Peytral,
            Croupiere => ItemLook::Croupiere,
            VenomironChanfron => ItemLook::VenomironChanfron,
            DewBead => ItemLook::DewBead,
            GlowCharm => ItemLook::GlowCharm,
            StarPearl => ItemLook::StarPearl,
        }
    }

    fn cond_look(c: Cond) -> CondLook {
        match c {
            Cond::Bolstered => CondLook::Bolstered,
            Cond::Poisoned => CondLook::Poisoned,
            Cond::Blinded => CondLook::Blinded,
            Cond::Regenerating => CondLook::Regenerating,
            Cond::Altered => CondLook::Altered,
            Cond::Dry => CondLook::Dry,
            Cond::Dreaming => CondLook::Dreaming,
            Cond::Leeched => CondLook::Leeched,
            Cond::Frightened => CondLook::Frightened,
        }
    }

    fn draw(&mut self) {
        self.fb.clear(INK);
        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::Play => {
                if let Mode::Info(info) = self.mode {
                    self.draw_info(info);
                } else {
                    self.draw_map();
                }
                self.draw_panel();
                self.draw_overlays();
            }
            Screen::End => self.draw_end(),
        }
    }

    fn draw_map(&mut self) {
        let (cx, cy) = self.cam;
        let w = &self.world;
        let x0 = cx / SQ;
        let y0 = cy / SQ;
        // Ground.
        for sy in y0..=(y0 + VIEW_H / SQ + 1) {
            for sx in x0..=(x0 + FB_W / SQ + 1) {
                if !on_map(sx, sy) {
                    continue;
                }
                let i = idx(sx, sy);
                let px = sx * SQ - cx;
                let py = sy * SQ - cy;
                if !w.map.explored[i] {
                    continue;
                }
                let t = if w.map.curse[i] > 0 {
                    TileLook::Cursed
                } else if w.map.puddle[i] > 0 {
                    TileLook::Puddle
                } else {
                    match w.map.t[i] {
                        Tile::Water => TileLook::Water,
                        Tile::Deep => TileLook::Deep,
                        Tile::Moss => TileLook::Moss,
                        Tile::Fern => TileLook::Fern,
                        Tile::Mud => TileLook::Mud,
                        Tile::Path => TileLook::Path,
                        Tile::Sand => TileLook::Sand,
                        Tile::Rock => TileLook::Rock,
                        Tile::Reeds => TileLook::Reeds,
                    }
                };
                let v = ((((sx as u32).wrapping_mul(2654435761) ^ (sy as u32).wrapping_mul(40503)) >> 7) % TILE_VARIANTS as u32) as u8;
                let s = self.art.tile(t, v);
                self.fb.blit(s, px, py);
                if w.map.leech[i] != 0 && w.map.wet(sx, sy) {
                    for (dx, dy) in [(3, 4), (10, 8), (6, 12)] {
                        self.fb.rect(px + dx, py + dy, 3, 1, HP_LOW);
                        self.fb.pset(px + dx + 1, py + dy + 1, HP_LOW);
                    }
                }
            }
        }
        // Things, sorted by their bottom edge.
        let mut draws: Vec<(i32, i32, u8, u32)> = Vec::new(); // (bottom y, x, kind, id/index)
        for sy in y0 - 3..=(y0 + VIEW_H / SQ + 4) {
            for sx in x0 - 2..=(x0 + FB_W / SQ + 2) {
                if on_map(sx, sy) && w.map.deco[idx(sx, sy)].is_some() && w.map.explored[idx(sx, sy)] {
                    draws.push((sy * SQ + 15, sx, 0, idx(sx, sy) as u32));
                }
            }
        }
        for (k, b) in w.bs.iter().enumerate() {
            let c = b.centre();
            if (b.pos.0 + b.fp.0) * SQ < cx - 32 || b.pos.0 * SQ > cx + FB_W + 32 || !self.seen(c) {
                continue;
            }
            if b.dead && b.team != Team::Hold {
                continue;
            }
            draws.push(((b.pos.1 + b.fp.1) * SQ - 1, b.pos.0, 1, k as u32));
        }
        for (k, s) in w.spots.iter().enumerate() {
            if self.seen(s.pos) && Self::spot_stands(w, s) {
                draws.push((s.pos.1 * SQ + 14, s.pos.0, 2, k as u32));
            }
        }
        for (k, h) in w.husks.iter().enumerate() {
            if !h.gone && self.seen(h.pos) {
                draws.push((h.pos.1 * SQ + 13, h.pos.0, 3, k as u32));
            }
        }
        for (k, g) in w.ground.iter().enumerate() {
            if !g.gone && self.seen(g.pos) {
                draws.push((g.pos.1 * SQ + 12, g.pos.0, 4, k as u32));
            }
        }
        for (k, c) in w.cs.iter().enumerate() {
            if c.alive() && self.shown(c) {
                let p = c.px();
                draws.push((p.1 + 15, p.0 / SQ, 5, k as u32));
            }
        }
        draws.sort_by_key(|d| (d.0, d.2));
        for (bottom, _, kind, id) in draws {
            match kind {
                0 => {
                    let i = id as usize;
                    let sx = (i as i32) % MW;
                    let d = match self.world.map.deco[i].unwrap() {
                        crate::terrain::Deco::BigTree => Deco::BigTree,
                        crate::terrain::Deco::Tree => Deco::Tree,
                        crate::terrain::Deco::Stump => Deco::Stump,
                        crate::terrain::Deco::Stone => Deco::Stone,
                        crate::terrain::Deco::LeyStone => Deco::LeyStone,
                        crate::terrain::Deco::Lily => Deco::Lily,
                        crate::terrain::Deco::ReedClump => Deco::ReedClump,
                        crate::terrain::Deco::Mushroom => Deco::Mushroom,
                        crate::terrain::Deco::Log => Deco::Log,
                    };
                    let s = self.art.deco(d);
                    self.fb.blit(s, sx * SQ + 8 - s.w / 2 - cx, bottom + 1 - s.h - cy);
                }
                1 => self.draw_bld(id as usize),
                2 => {
                    let sp = &self.world.spots[id as usize];
                    let stage = match sp.state {
                        0 | 3 => 0,
                        1 => {
                            if sp.progress * 2 < spot(sp.kind).ripen {
                                1
                            } else {
                                2
                            }
                        }
                        _ => 3,
                    };
                    let look = match sp.kind {
                        SpotKind::Fern => SpotLook::Fern,
                        SpotKind::Red => SpotLook::RedFungus,
                        SpotKind::White => SpotLook::WhiteFungus,
                        SpotKind::Hybrid => SpotLook::HybridFungus,
                        SpotKind::Puff => SpotLook::Puffball,
                    };
                    let s = self.art.spot(look, stage);
                    self.fb.blit(s, sp.pos.0 * SQ + 8 - s.w / 2 - cx, sp.pos.1 * SQ + 16 - s.h - cy);
                }
                3 => {
                    let h = &self.world.husks[id as usize];
                    let s = self.art.husk();
                    self.fb.blit(s, h.pos.0 * SQ + 8 - s.w / 2 - cx, h.pos.1 * SQ + 15 - s.h - cy);
                }
                4 => {
                    let g = self.world.ground[id as usize].clone();
                    let s = self.art.item(Self::item_look(g.item));
                    let (gx, gy) = (g.pos.0 * SQ + 4 - cx, g.pos.1 * SQ + 6 - cy);
                    let (sw, sh) = (s.w, s.h);
                    self.fb.blit(s, gx, gy);
                    if self.world.starfall() && is_orb(g.item) {
                        if self.world.sunk(g.pos) {
                            // Under the water: the deep shows through, every other pixel.
                            self.fb.checker(gx, gy, sw, sh, DEEP1);
                        }
                        if is_night(self.world.t) {
                            self.star_glow(gx + sw / 2, gy + sh / 2, g.item);
                        }
                    }
                }
                _ => self.draw_creature(id as usize),
            }
        }
        let w = &self.world;
        // Blows: a pebble in flight, a spark where it lands, lightning, a ring of pond light.
        let tick = self.tick;
        self.shots.retain(|s| tick < s.3 + 8);
        for &(a, b, k, born) in self.shots.clone().iter() {
            let age = (tick - born) as i32;
            let (ax, ay) = (a.0 * SQ + 8 - cx, a.1 * SQ + 6 - cy);
            let (bx, by) = (b.0 * SQ + 8 - cx, b.1 * SQ + 6 - cy);
            match k {
                1 if age < 4 => {
                    let (px, py) = (ax + (bx - ax) * (age + 1) / 4, ay + (by - ay) * (age + 1) / 4);
                    self.fb.rect(px, py, 2, 2, STONE2);
                }
                2 if age < 3 => {
                    let steps = 6;
                    let mut last = (ax, ay - 4);
                    for s in 1..=steps {
                        let jig = if s % 2 == 0 { 2 } else { -2 };
                        let p = (ax + (bx - ax) * s / steps + if s < steps { jig } else { 0 }, ay - 4 + (by - ay + 4) * s / steps);
                        self.fb.line(last.0, last.1, p.0, p.1, DEW);
                        last = p;
                    }
                }
                // Dew from a fountain: three drops arcing to the hero.
                4 => {
                    for d in 0..3 {
                        let s = (age - d).clamp(0, 6);
                        if age - d < 0 || age - d > 6 {
                            continue;
                        }
                        let px = ax + (bx - ax) * s / 6;
                        let py = ay + (by - ay) * s / 6 - (s * (6 - s)) * 2 / 3;
                        self.fb.rect(px, py, 2, 2, DEW);
                    }
                }
                3 if age < 5 => {
                    let r = 8 + age * 6;
                    for t in 0..32 {
                        let (dx, dy) = ([0, 2, 4, 5, 6, 5, 4, 2][t % 8], [6, 5, 4, 2, 0, -2, -4, -5][t % 8]);
                        let q = t / 8;
                        let (sx, sy) = match q {
                            0 => (dx, dy),
                            1 => (dy, -dx),
                            2 => (-dx, -dy),
                            _ => (-dy, dx),
                        };
                        self.fb.pset(bx + sx * r / 6, by + sy * r / 6, GLOW);
                    }
                }
                _ => {}
            }
            // The spark where it lands.
            let land = match k {
                1 => 3,
                _ => 0,
            };
            if age >= land && age < land + 3 {
                for (dx, dy) in [(0, 0), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                    self.fb.pset(bx + dx * (1 + age - land), by + dy * (1 + age - land), if k == 0 { TEXT } else { KEY });
                }
            }
        }
        // Items just made rise a pixel a frame from their workshop's front, then hold.
        self.mades.retain(|m| tick < m.2 + MADE_RISE + MADE_HOLD);
        for &(p, it, born) in self.mades.clone().iter() {
            let rise = ((tick - born).min(MADE_RISE)) as i32;
            let s = self.art.item(Self::item_look(it)).clone();
            self.fb.blit(&s, p.0 - s.w / 2 - cx, p.1 - s.h - 8 - rise - cy);
        }
        // A failed strike's word, BLOCK, DODGE or RESIST, rising a pixel a frame for half a
        // second over its target: calm, no flashing (document 08, section 6).
        self.strike_marks.retain(|m| tick < m.2 + STRIKE_MARK);
        for &(p, how, born) in self.strike_marks.clone().iter() {
            if !self.seen(p) {
                continue;
            }
            let word = match how {
                1 => "BLOCK",
                2 => "DODGE",
                _ => "RESIST",
            };
            let rise = (tick - born) as i32;
            let x = p.0 * SQ + SQ / 2 - text_w(word) / 2 - cx;
            self.fb.text_shadow(word, x, p.1 * SQ - 9 - rise - cy, TEXT_DIM, 1);
        }
        // Marks left by assaults: a heron's feather where one fell, a pennant where it held.
        for &(p, held) in self.world.marks.clone().iter() {
            let m = self.art.mark(if held { MarkLook::Pennant } else { MarkLook::Ruin }).clone();
            self.fb.blit(&m, p.0 * SQ + SQ / 2 - m.w / 2 - cx, p.1 * SQ + SQ - m.h - cy);
        }
        // Fog: seen-but-not-now is dithered; never seen is black.
        for sy in y0..=(y0 + VIEW_H / SQ + 1) {
            for sx in x0..=(x0 + FB_W / SQ + 1) {
                if !on_map(sx, sy) {
                    continue;
                }
                let i = idx(sx, sy);
                let (px, py) = (sx * SQ - cx, sy * SQ - cy);
                if !w.map.explored[i] {
                    self.fb.rect(px, py, SQ, SQ, INK);
                } else if !w.map.visible[i] {
                    self.fb.checker(px, py, SQ, SQ, SHADE);
                }
            }
        }
        // Gorf's assaults, over the fog: where each comes from, where it's going, and when.
        self.draw_assaults();
        // Speech bubbles, over the fog.
        self.draw_bubbles();
        // Reward flags on their targets, over the fog so their numbers stay readable.
        for f in self.world.flags.clone().iter().filter(|f| !f.done) {
            if let Some((fx, fy)) = self.flag_at(f.target) {
                let (fx, fy) = (fx - cx, fy - cy);
                let s = self.art.flag();
                self.fb.blit(s, fx, fy);
                let t = format!("{}", f.dew);
                self.fb.text_shadow(&t, fx + 9, fy, KEY, 1);
                if self.sel == Sel::Flag(f.id) {
                    self.fb.frame_dotted(fx - 2, fy - 2, s.w + 4 + text_w(&t) + 2, s.h + 4, HILITE);
                }
            }
        }
        if self.world.starfall() {
            self.draw_star_things();
        }
        let w = &self.world;
        // The selection, drawn over the fog so its dots are never hidden by the fog's dither.
        match self.sel {
            Sel::B(b) => {
                if let Some(k) = self.world.bi(b) {
                    let bb = &self.world.bs[k];
                    let (x0, y0, w, h) = (bb.pos.0 * SQ - cx, bb.pos.1 * SQ - cy, bb.fp.0 * SQ, bb.fp.1 * SQ);
                    self.fb.frame(x0 - 1, y0 - 1, w + 2, h + 2, HILITE);
                }
            }
            Sel::C(c) => {
                if let Some(k) = self.world.ci(c) {
                    let cr = self.world.cs[k].clone();
                    let (px, py) = cr.px();
                    let s = self.creature_sprite(&cr);
                    let (sw, sh) = (s.w, s.h);
                    let (x, y) = (px + 8 - sw / 2 - cx, py + 16 - sh - cy);
                    for (dx, dy) in [(-2, -2), (sw + 1, -2), (-2, sh + 1), (sw + 1, sh + 1)] {
                        self.fb.pset(x + dx, y + dy, HILITE);
                        self.fb.pset(x + dx + if dx < 0 { 1 } else { -1 }, y + dy, HILITE);
                        self.fb.pset(x + dx, y + dy + if dy < 0 { 1 } else { -1 }, HILITE);
                    }
                }
            }
            Sel::Spot(k) => {
                // Corner marks round its square, as a creature's.
                if let Some(sp) = self.world.spots.get(k) {
                    let (x, y, n) = (sp.pos.0 * SQ - cx, sp.pos.1 * SQ - cy, SQ - 1);
                    for (dx, dy) in [(0, 0), (n, 0), (0, n), (n, n)] {
                        self.fb.pset(x + dx, y + dy, HILITE);
                        self.fb.pset(x + dx + if dx == 0 { 1 } else { -1 }, y + dy, HILITE);
                        self.fb.pset(x + dx, y + dy + if dy == 0 { 1 } else { -1 }, HILITE);
                    }
                }
            }
            _ => {}
        }
        // The placing ghost, and the keyboard cursor.
        let ptr_sq = self.cursor_sq.unwrap_or(((self.mouse.0 + cx) / SQ, (self.mouse.1 + cy) / SQ));
        if let Mode::Place(_, k) = self.mode {
            // Mark every place in view where it can go.
            let info = bld(k);
            for sy in y0..=(y0 + VIEW_H / SQ) {
                for sx in x0..=(x0 + FB_W / SQ) {
                    if w.map.explored[idx(sx.clamp(0, MW - 1), sy.clamp(0, MH - 1))] && w.map.can_place(sx, sy, info.fp.0, info.fp.1, info.place) && w.hold_blds().any(|b| b.dist_to((sx, sy)) <= 20) {
                        let (px, py) = ((sx + info.fp.0 / 2) * SQ + 5 - cx, (sy + info.fp.1 / 2) * SQ + 5 - cy);
                        self.fb.frame(px, py, 6, 6, GHOST_OK);
                        self.fb.rect(px + 2, py + 2, 2, 2, GHOST_OK);
                    }
                }
            }
        }
        match self.mode {
            Mode::Place(_, k) => {
                let info = bld(k);
                let pos = (ptr_sq.0 - info.fp.0 / 2, ptr_sq.1 - info.fp.1 / 2);
                let ok = w.map.can_place(pos.0, pos.1, info.fp.0, info.fp.1, info.place);
                let col = if ok { GHOST_OK } else { GHOST_NO };
                self.fb.checker(pos.0 * SQ - cx, pos.1 * SQ - cy, info.fp.0 * SQ, info.fp.1 * SQ, col);
                self.fb.frame(pos.0 * SQ - cx, pos.1 * SQ - cy, info.fp.0 * SQ, info.fp.1 * SQ, col);
            }
            Mode::Puddle | Mode::Explore | Mode::Aim(_) | Mode::Route(_) => {
                let r = if let Mode::Aim(s) = self.mode { spell(s).radius } else { 0 };
                let col = if let Mode::Aim(_) = self.mode { DEW } else { HILITE };
                self.fb.frame_dotted((ptr_sq.0 - r) * SQ - cx, (ptr_sq.1 - r) * SQ - cy, (2 * r + 1) * SQ, (2 * r + 1) * SQ, col);
            }
            _ => {}
        }
        if let Some(c) = self.cursor_sq {
            self.fb.frame(c.0 * SQ - cx, c.1 * SQ - cy, SQ, SQ, KEY);
        }
        // Routes from the selected building.
        if let Sel::B(b) = self.sel {
            let bb = w.b(b).clone();
            for r in bb.routes.iter().filter_map(|r| w.bi(*r)) {
                let a = bb.centre();
                let c = w.bs[r].centre();
                let steps = dist(a, c).max(1) * 4;
                for s in 0..=steps {
                    if s % 2 == 0 {
                        let x = (a.0 * SQ + 8) + ((c.0 - a.0) * SQ) * s / steps - cx;
                        let y = (a.1 * SQ + 8) + ((c.1 - a.1) * SQ) * s / steps - cy;
                        self.fb.pset(x, y, KEY);
                    }
                }
            }
        }
    }

    /// A star's colour: Sun yellow, Clargent pale blue, Meteor copper.
    fn star_col(it: Item) -> u8 {
        match it {
            Item::SunOrb => KEY,
            Item::ClargentOrb => DEW,
            _ => COPPER1,
        }
    }

    /// The glow round a lying star at night: four points, still (no flashing).
    fn star_glow(&mut self, x: i32, y: i32, it: Item) {
        let c = Self::star_col(it);
        for (dx, dy) in [(0, -4), (0, 4), (-4, 0), (4, 0)] {
            self.fb.pset(x + dx, y + dy, STAR);
        }
        for (dx, dy) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
            self.fb.pset(x + dx, y + dy, c);
        }
    }

    /// Starfall's things drawn over the fog: stars glowing out in the dark, falling streaks, the
    /// lit Pond, and the stones holding stars.
    fn draw_star_things(&mut self) {
        let (cx, cy) = self.cam;
        let night = is_night(self.world.t);
        let cloudy = self.world.sky.cloudy;
        // A star lying out glows through the dark at night, even over ground never seen.
        if night && !cloudy {
            let stars: Vec<((i32, i32), Item)> = self.world.ground.iter().filter(|g| !g.gone && is_orb(g.item)).map(|g| (g.pos, g.item)).collect();
            for (p, it) in stars {
                if !self.world.visible(p) {
                    let (x, y) = (p.0 * SQ + 8 - cx, p.1 * SQ + 9 - cy);
                    if (-8..FB_W + 8).contains(&x) && (-8..VIEW_H + 8).contains(&y) {
                        self.fb.rect(x - 1, y - 1, 3, 3, Self::star_col(it));
                        self.fb.pset(x, y, STAR);
                        self.star_glow(x, y, it);
                    }
                }
            }
        }
        // Falling streaks: from up and to the left down to where each lands, then a flash.
        let tick = self.tick;
        self.streaks.retain(|s| tick < s.2 + 12);
        for &(p, it, born) in self.streaks.clone().iter() {
            let age = (tick - born) as i32;
            let (bx, by) = (p.0 * SQ + 8 - cx, p.1 * SQ + 9 - cy);
            let (ax, ay) = (bx - 120, by - 90);
            if age < 8 {
                let head = (ax + (bx - ax) * (age + 1) / 8, ay + (by - ay) * (age + 1) / 8);
                let tail = (ax + (bx - ax) * age.saturating_sub(3).max(0) / 8, ay + (by - ay) * age.saturating_sub(3).max(0) / 8);
                self.fb.line(tail.0, tail.1, head.0, head.1, Self::star_col(it));
                self.fb.pset(head.0, head.1, STAR);
            } else {
                let r = age - 7;
                for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                    self.fb.pset(bx + dx * r * 2, by + dy * r * 2, STAR);
                }
            }
        }
        // The lit Pond: a ring of stars round it, turning slowly.
        if let Some(sp) = self.world.star_pond() {
            let b = self.world.b(sp).clone();
            let (x0, y0) = (b.pos.0 * SQ - cx, b.pos.1 * SQ - cy);
            let (w, h) = (b.fp.0 * SQ, b.fp.1 * SQ);
            if self.world.sky.lit {
                // Twelve points on a ring round the Pond, half of them bright at a time.
                let (mx, my) = (x0 + w / 2, y0 + h / 2);
                let (rx, ry) = (w / 2 + 10, h / 2 + 8);
                let ring = [(0, -6), (3, -5), (5, -3), (6, 0), (5, 3), (3, 5), (0, 6), (-3, 5), (-5, 3), (-6, 0), (-5, -3), (-3, -5)];
                let phase = (self.tick / 10) as usize % 2;
                for (k, (dx, dy)) in ring.iter().enumerate() {
                    let (px, py) = (mx + dx * rx / 6, my + dy * ry / 6);
                    let c = if k % 2 == phase { STAR } else { KEY };
                    self.fb.pset(px, py, c);
                    if k % 2 == phase {
                        for (ex, ey) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            self.fb.pset(px + ex, py + ey, KEY);
                        }
                    }
                }
            }
        }
        // A stone or the roost holding stars glows through the dark too, so the Elder can find it.
        if night && !cloudy {
            let banks: Vec<((i32, i32), Item)> = self
                .world
                .bs
                .iter()
                .filter(|b| !b.dead && matches!(b.kind, BKind::GorfStone | BKind::CrowRoost) && !self.world.visible(b.centre()))
                .filter_map(|b| [Item::SunOrb, Item::ClargentOrb, Item::MeteorOrb].into_iter().find(|o| b.has(*o) > 0).map(|o| (b.centre(), o)))
                .collect();
            for (p, it) in banks {
                let (x, y) = (p.0 * SQ + 8 - cx, p.1 * SQ + 4 - cy);
                if (-8..FB_W + 8).contains(&x) && (-8..VIEW_H + 8).contains(&y) {
                    self.fb.rect(x - 1, y - 1, 3, 3, Self::star_col(it));
                    self.fb.pset(x, y, STAR);
                    self.star_glow(x, y, it);
                }
            }
        }
        // A Gorf's Stone holding stars shows them as points above it.
        let stones: Vec<((i32, i32), i32)> = self
            .world
            .bs
            .iter()
            .filter(|b| !b.dead && matches!(b.kind, BKind::GorfStone | BKind::CrowRoost) && self.seen(b.centre()))
            .map(|b| (b.pos, b.has(Item::SunOrb) + b.has(Item::ClargentOrb) + b.has(Item::MeteorOrb)))
            .filter(|s| s.1 > 0)
            .collect();
        for (p, n) in stones {
            for k in 0..n.min(6) {
                self.fb.pset(p.0 * SQ - cx + 2 + k * 3, p.1 * SQ - cy - 4, STAR);
            }
        }
    }

    /// The goal line (Starfall): what counts, and where the Hold knows the others are.
    fn draw_goal_line(&mut self) {
        let w = &self.world;
        let n = w.pond_stars();
        let lit = if w.sky.lit { "  LIT: KEEP THEM TILL DAWN" } else { "" };
        let dt = day_tick(w.t);
        let when = if is_night(w.t) { format!("  DAWN IN {}", clock(DAY - dt)) } else { format!("  DUSK IN {}", clock(DUSK - dt)) };
        let top = format!("POND {n}/{STARS_TO_LIGHT}{lit}{when}");
        let known = |p: (i32, i32)| w.map.explored[idx(p.0, p.1)];
        let carried = w.cs.iter().filter(|c| c.alive() && c.team == Team::Hold && c.carry.is_some_and(|x| is_orb(x.0))).count();
        let sunk = w.ground.iter().filter(|g| !g.gone && is_orb(g.item) && w.sunk(g.pos) && known(g.pos)).count();
        let lying = w.ground.iter().filter(|g| !g.gone && is_orb(g.item) && !w.sunk(g.pos) && (known(g.pos) || is_night(w.t) && !w.sky.cloudy)).count();
        let held = |k: BKind| -> i32 { w.bs.iter().filter(|b| !b.dead && b.kind == k && known(b.centre())).map(|b| b.has(Item::SunOrb) + b.has(Item::ClargentOrb) + b.has(Item::MeteorOrb)).sum() };
        let (roost, stones) = (held(BKind::CrowRoost), held(BKind::GorfStone));
        let mut parts = Vec::new();
        for (name, v) in [("LYING", lying as i32), ("CARRIED", carried as i32), ("SUNK", sunk as i32), ("ROOST", roost), ("STONES", stones)] {
            if v > 0 {
                parts.push(format!("{name} {v}"));
            }
        }
        let y = self.top_line_bottom();
        self.fb.text_shadow(&top, 4, y, if n >= STARS_TO_LIGHT { GOOD } else { KEY }, 1);
        if !parts.is_empty() {
            self.fb.text_shadow(&parts.join("  "), 4, y + 9, TEXT, 1);
        }
    }

    /// The top line, split in two at a space if it's too wide for the screen.
    fn split_line(s: &str) -> Vec<String> {
        if Fb::text_width(s, 1) <= FB_W - 8 {
            return vec![s.to_string()];
        }
        let mid = s.len() / 2;
        let cut = s[..mid].rfind(' ').or_else(|| s[mid..].find(' ').map(|k| k + mid)).unwrap_or(mid);
        vec![s[..cut].trim().to_string(), s[cut..].trim().to_string()]
    }

    /// How far down the top line reaches, so the goal line can sit below it.
    fn top_line_bottom(&self) -> i32 {
        let text = self.lesson_line().map(|s| s.to_string()).or_else(|| self.line.as_ref().filter(|l| self.tick < l.1).map(|l| l.0.clone()));
        match text {
            Some(t) if Self::split_line(&t).len() > 1 => 27,
            _ => 18,
        }
    }

    /// A dotted line between two points, a dot every `gap` pixels (integer only).
    fn dotted(&mut self, a: (i32, i32), b: (i32, i32), gap: i32, col: u8) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        let mut k = 0;
        while k <= n {
            self.fb.pset(a.0 + (b.0 - a.0) * k / n, a.1 + (b.1 - a.1) * k / n, col);
            k += gap;
        }
    }

    /// Each assault Gorf has declared: a dotted line from its nest to its target, and at the
    /// target how many herons and how long until they come (document 07).
    fn draw_assaults(&mut self) {
        let (cx, cy) = self.cam;
        let w = &self.world;
        let t = w.t;
        let marks: Vec<((i32, i32), (i32, i32), i32, String)> = w
            .assaults
            .iter()
            .filter(|a| !a.done)
            .filter_map(|a| {
                let from = w.bi(a.from).map(|bi| w.bs[bi].centre())?;
                let tb = w.bi(a.target).filter(|bi| !w.bs[*bi].dead).map(|bi| &w.bs[bi])?;
                let (to, top) = (tb.centre(), tb.pos.1);
                // Which force, how many, and when: "6 HERONS IN 1:55", "3 WISPS HAUNTING".
                let label = if a.herons.is_empty() {
                    format!("{} IN {}", a.force.count(a.size), clock(a.at.saturating_sub(t)))
                } else {
                    let left = a.herons.iter().filter(|h| w.ci(**h).is_some_and(|i| w.cs[i].alive() && w.cs[i].wave)).count() as i32;
                    let doing = if a.force == crate::world::Force::Wisps { "HAUNTING" } else { "ATTACKING" };
                    format!("{} {doing}", a.force.count(left))
                };
                Some((from, to, top, label))
            })
            .collect();
        for (from, to, top, label) in marks {
            let (a, b) = ((from.0 * SQ + 8 - cx, from.1 * SQ + 8 - cy), (to.0 * SQ + 8 - cx, to.1 * SQ + 8 - cy));
            self.dotted(a, b, 4, WARN);
            // Above the target, clear of its roof, and kept on screen.
            let lx = (b.0 - text_w(&label) / 2).clamp(2, FB_W - text_w(&label) - 2);
            // Below the goal line and the top line's notes, never over them.
            let ly = (top * SQ - cy - 26).max(self.top_line_bottom() + 20);
            self.fb.text_shadow(&label, lx, ly, WARN, 1);
        }
    }

    /// Speech bubbles (document 07): for two seconds after something changes, one icon over the
    /// creature's head, eight at most on screen, alarms, refusals and fights first.
    fn draw_bubbles(&mut self) {
        let (cx, cy) = self.cam;
        let w = &self.world;
        let t = w.t;
        let rank = |b: Bubble| match b {
            Bubble::Alarm | Bubble::Skull | Bubble::Dew => 0,
            Bubble::Spear | Bubble::Feet => 1,
            _ => 2,
        };
        let mut show: Vec<(i32, u32, usize, Bubble)> = w
            .cs
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive() && w.visible(c.pos))
            .filter_map(|(k, c)| c.bubble.filter(|(_, at)| t < at + 30).map(|(b, at)| (rank(b), u32::MAX - at, k, b)))
            .filter(|(_, _, k, _)| {
                let (px, py) = w.cs[*k].px();
                px + 16 > cx && px < cx + FB_W && py + 16 > cy && py < cy + VIEW_H
            })
            .collect();
        show.sort_by_key(|e| (e.0, e.1, e.2));
        show.truncate(8);
        for (_, _, k, b) in show {
            let c = self.world.cs[k].clone();
            let (px, py) = c.px();
            let s = self.creature_sprite(&c);
            let (x, top) = (px + 8 - s.w / 2 - cx, py + 16 - s.h - cy);
            let frame = self.art.bubble().clone();
            let icon = match b {
                Bubble::Alarm => self.art.bubble_icon(BubbleLook::Alarm).clone(),
                Bubble::Skull => self.art.bubble_icon(BubbleLook::Skull).clone(),
                Bubble::Feet => self.art.bubble_icon(BubbleLook::Feet).clone(),
                Bubble::Heart => self.art.bubble_icon(BubbleLook::Heart).clone(),
                Bubble::Sun => self.art.bubble_icon(BubbleLook::Sun).clone(),
                Bubble::Dew => self.art.item(ItemLook::Dew).clone(),
                Bubble::Spear => self.art.item(ItemLook::IronSpear).clone(),
                Bubble::Flag => self.art.flag().clone(),
                Bubble::Item(it) => self.art.item(Self::item_look(it)).clone(),
            };
            let (bx, by) = (x + s.w / 2 - 2, top - frame.h);
            self.fb.blit(&frame, bx, by);
            self.fb.blit(&icon, bx + 2 + (9 - icon.w) / 2, by + 1 + (10 - icon.h).max(0) / 2);
        }
    }

    /// The first scenario's progress toward winning (document 07): nests cleared, and the
    /// Hollow's health once it's been seen.
    /// The bog's goal line (document 09): the citadel's health, then Gorf's eye, how many rounds
    /// the Hold would need against each force, the slowest (the one he'll send) in red.
    fn draw_eye_line(&mut self) {
        use crate::world::Force;
        let w = &self.world;
        // The citadel's health is on its own bar and its panel; this line is only the eye, so it
        // fits beside the lessons' ENTER: NEXT.
        let pick = w.eye_pick();
        let mut parts: Vec<(String, u8)> = vec![("GORF'S EYE:".to_string(), KEY)];
        for f in [Force::Herons, Force::Turtles, Force::Wisps] {
            let n = match w.gorf_eye(f) {
                Some(r) if r > 99 => "99+".to_string(),
                Some(r) => r.to_string(),
                None => "NEVER".to_string(),
            };
            parts.push((format!("{} {n}", World::force_word(f)), if f == pick { BAD } else { KEY }));
        }
        let y = self.top_line_bottom();
        let mut x = 4;
        for (k, (s, col)) in parts.iter().enumerate() {
            if k > 1 {
                // A dot between the forces, as the build menu's facts have.
                self.fb.rect(x + 1, y + 3, 2, 2, TEXT_DIM);
                x += 6;
            }
            self.fb.text_shadow(s, x, y, *col, 1);
            x += text_w(s) + 6;
        }
    }

    /// The Underbrush (document 10): each pack's size and, in brackets, how many of the Hold's
    /// heroes can hurt it well. A pack they outnumber is in the good colour; the next to raid,
    /// in Gorf's.
    /// The packs line's parts: each one's text, colour, lair (if standing), and x where it
    /// starts. Shared by drawing it and by clicking a pack on it to go there.
    fn packs_line_parts(&self) -> Vec<(String, u8, Option<Id>, i32)> {
        use crate::world::Force;
        let w = &self.world;
        let next = w.next_assault().map(|a| a.force);
        let mut parts: Vec<(String, u8, Option<Id>)> = vec![("PACKS:".to_string(), KEY, None)];
        for f in [Force::Shrikes, Force::Turtles, Force::Wisps] {
            let Some(l) = w.force_lair(f) else {
                parts.push((format!("{} GONE", World::force_word(f)), TEXT_DIM, None));
                continue;
            };
            let (able, size) = w.pack_odds(l);
            let col = if Some(f) == next { BAD } else if able >= size { GOOD } else { KEY };
            parts.push((format!("{} {size} ({able})", World::force_word(f)), col, Some(l)));
        }
        let mut x = 4;
        let mut out = Vec::new();
        for (k, (s, col, l)) in parts.into_iter().enumerate() {
            if k > 1 {
                x += 6;
            }
            let w = text_w(&s);
            out.push((s, col, l, x));
            x += w + 6;
        }
        out
    }

    fn draw_packs_line(&mut self) {
        let y = self.top_line_bottom();
        for (k, (s, col, _, x)) in self.packs_line_parts().into_iter().enumerate() {
            if k > 1 {
                self.fb.rect(x - 5, y + 3, 2, 2, TEXT_DIM);
            }
            self.fb.text_shadow(&s, x, y, col, 1);
        }
    }

    fn draw_progress_line(&mut self) {
        if self.world.scen == Scen::Bog {
            self.draw_eye_line();
            return;
        }
        if self.world.scen == Scen::Underbrush {
            self.draw_packs_line();
            return;
        }
        let w = &self.world;
        let nests: Vec<&crate::world::Building> = w.bs.iter().filter(|b| matches!(b.kind, BKind::Nest | BKind::LoneNest)).collect();
        let cleared = nests.iter().filter(|b| b.dead).count();
        let mut s = format!("NESTS CLEARED {cleared}/{}", nests.len());
        if let Some(h) = w.bs.iter().find(|b| b.kind == BKind::GorfHollow) {
            if w.map.explored[idx(h.centre().0, h.centre().1)] {
                s += &format!("   HOLLOW {}/{}", h.hp.max(0), h.max_hp);
            } else {
                // Say where to look, until it's found.
                s += &format!("   THE HOLLOW: FAR {}, NOT YET SEEN", w.direction(h.centre()));
            }
        }
        let y = self.top_line_bottom();
        self.fb.text_shadow(&s, 4, y, KEY, 1);
    }

    fn draw_bld(&mut self, k: usize) {
        let (cx, cy) = self.cam;
        let b = self.world.bs[k].clone();
        let (x0, y0) = (b.pos.0 * SQ - cx, b.pos.1 * SQ - cy);
        let (w, h) = (b.fp.0 * SQ, b.fp.1 * SQ);
        let s = if b.dead {
            self.art.ruin(b.fp.0, b.fp.1)
        } else if b.site || (b.grown == 0 && b.hp < b.max_hp && b.team == Team::Hold) {
            self.art.site(b.fp.0, b.fp.1)
        } else {
            self.art.building(Self::blook_of(&b))
        };
        self.fb.blit(s, x0 + w / 2 - s.w / 2, y0 + h - s.h);
        if !b.dead {
            if b.hatching.is_some() {
                let stage = (self.world.t % 900 / 300) as u8;
                let e = self.art.eggs(stage);
                self.fb.blit(e, x0 + w / 2 - e.w / 2, y0 + h - 2);
            }
            let show_bar = b.hp < b.max_hp && (b.grown != 0 || b.team != Team::Hold) || self.sel == Sel::B(b.id) || b.site;
            if show_bar && !b.site {
                let fill = (w - 4) * b.hp / b.max_hp.max(1);
                self.fb.rect(x0 + 2, y0 - 4, w - 4, 3, INK);
                self.fb.rect(x0 + 2, y0 - 4, fill, 3, if b.hp * 3 < b.max_hp { HP_LOW } else { HP_OK });
            }
        }
    }

    fn draw_creature(&mut self, k: usize) {
        let (cx, cy) = self.cam;
        let c = self.world.cs[k].clone();
        let (px, py) = c.px();
        let s = self.creature_sprite(&c);
        let (sw, sh) = (s.w, s.h);
        let x = px + 8 - sw / 2 - cx;
        let y = py + 16 - sh - cy;
        let s = self.creature_sprite(&c).clone();
        self.fb.blit(&s, x, y);
        // Daot at work: sparks rise from the tip of its staff while it makes something, drift
        // and wink out, a calm loop at the game's cadence. Its own two work frames were too small
        // to read at the game's scale (Henry, 2026-11-30).
        if c.kind == Kind::Daot && matches!(c.task, crate::world::Task::Craft { until, .. } if until > 0) {
            let left = c.pos.0 < c.from.0 || (c.pos.0 == c.from.0 && c.id % 2 == 0);
            let tip = if left { x + 1 } else { x + sw - 2 };
            const SWAY: [i32; 8] = [0, 0, 1, 1, 0, 0, -1, -1];
            for k in 0..5i32 {
                let phase = ((self.tick / 3) as i32 + k * 4) % 20;
                // A spark lives 14 steps of the 20, rising a pixel a step; the rest it's gone.
                if phase >= 14 {
                    continue;
                }
                let sx = tip + SWAY[((phase + k * 3) % 8) as usize];
                let sy = y - phase;
                // Cyan dew among the star-pale and gold, so they read against a lit doorway.
                let col = [DEW, STAR, KEY][(k % 3) as usize];
                // Fresh sparks are 2 x 2, older ones a single pixel.
                let size = if phase < 4 { 2 } else { 1 };
                self.fb.rect(sx, sy, size, size, col);
            }
        }
        if let Some((it, n)) = c.carry {
            if n > 0 {
                let ic = self.art.item(Self::item_look(it));
                self.fb.blit(ic, x + sw / 2 - 3, y - 8);
            }
        }
        if c.dmg > 0 && (self.world.t < c.last_hit + 120 || self.sel == Sel::C(c.id)) {
            let bw = 12;
            let fill = bw * c.hp() / c.max_hp().max(1);
            self.fb.rect(x + sw / 2 - bw / 2, y - 3, bw, 2, INK);
            self.fb.rect(x + sw / 2 - bw / 2, y - 3, fill.max(1), 2, if c.hp() * 3 < c.max_hp() { HP_LOW } else { HP_OK });
        }
        if c.stacks(Cond::Dry) >= 3.0 && c.team == Team::Hold {
            let d = self.art.cond(CondLook::Dry);
            self.fb.blit(d, x + sw, y - 2);
        }
    }

    fn draw_overlays(&mut self) {
        let window_open = matches!(self.mode, Mode::Info(_) | Mode::BuildMenu(_) | Mode::Stock(_) | Mode::Menu | Mode::Feedback | Mode::Note);
        if !window_open {
            if self.world.starfall() {
                self.draw_goal_line();
            } else {
                self.draw_progress_line();
            }
        }
        // The event line (or the lesson), above the panel.
        let lesson = self.lesson_line();
        let line = lesson.map(|s| s.to_string()).or_else(|| self.line.as_ref().filter(|l| self.tick < l.1).map(|l| l.0.clone()));
        if let Some(text) = line {
            if !matches!(self.mode, Mode::Info(_)) {
                self.fb.rect(0, 0, FB_W, 14, SHADE);
                self.fb.rect(0, 14, FB_W, 1, INK);
                let news = lesson.is_none() && self.line_at.is_some();
                let col = if lesson.is_some() || news { KEY } else { TEXT };
                // A line too long for the screen goes on two (it used to run off both edges).
                let lines = Self::split_line(&text);
                if lines.len() > 1 {
                    self.fb.rect(0, 0, FB_W, 23, SHADE);
                    self.fb.rect(0, 23, FB_W, 1, INK);
                }
                for (n, l) in lines.iter().enumerate() {
                    self.fb.text_centered(l, FB_W / 2, 4 + n as i32 * 9, col, 1);
                }
                let below = if lines.len() > 1 { 27 } else { 18 };
                if lesson.is_some() {
                    self.fb.text_shadow("ENTER: NEXT", FB_W - 70, below, TEXT_DIM, 1);
                } else if news {
                    self.fb.text_shadow("J: GO THERE", FB_W - 70, below, TEXT_DIM, 1);
                }
            }
        }
        if let Some((m, until)) = self.message.clone() {
            if self.tick < until {
                let wd = text_w(&m) + 12;
                self.fb.bevel(FB_W / 2 - wd / 2, 100, wd, 15, PANEL, PANEL_HI, PANEL_LO);
                self.fb.text_centered(&m, FB_W / 2, 104, WARN, 1);
            }
        }
        if self.paused && !matches!(self.mode, Mode::Menu | Mode::Info(_)) {
            // Below Gorf's eye in the bog, so it doesn't cover the numbers.
            let y = if matches!(self.world.scen, Scen::Bog | Scen::Underbrush) { self.top_line_bottom() + 11 } else { 18 };
            self.fb.bevel(FB_W / 2 - 30, y, 60, 13, PANEL, PANEL_HI, PANEL_LO);
            self.fb.text_centered("PAUSED", FB_W / 2, y + 3, KEY, 1);
        }
        match self.mode {
            Mode::Stock(b) => self.draw_stock(b),
            Mode::BuildMenu(src) => self.draw_build_menu(src),
            Mode::Spells => self.draw_spells(),
            Mode::Menu => self.draw_menu(),
            Mode::Feedback | Mode::Note => self.draw_feedback(),
            _ => {}
        }
        let hint = match self.mode {
            Mode::Place(_, k) => Some(format!("PLACE THE {}: CLICK, OR ARROWS AND ENTER", bld(k).name.trim_start_matches("THE "))),
            Mode::Route(_) => Some("CLICK THE BUILDING IT SHOULD FEED".into()),
            Mode::Puddle => Some("CLICK DRY GROUND FOR A PUDDLE (5 DEW). ESC TO STOP".into()),
            Mode::Explore => Some("CLICK WHERE A HERO SHOULD GO".into()),
            Mode::Aim(s) => Some(format!("{}: CLICK WHERE. ESC TO STOP", spell(s).name)),
            _ => None,
        };
        if let Some(h) = hint {
            self.fb.rect(0, VIEW_H - 13, FB_W, 13, SHADE);
            self.fb.text_shadow(&h, 4, VIEW_H - 11, KEY, 1);
        }
    }

    /// Draw fact lines (from `flow_lines`), `lh` pixels apart. Returns how many it drew.
    fn draw_facts(&mut self, groups: &[Vec<Seg>], x: i32, y: i32, w: i32, lh: i32, max: usize, col: u8) -> usize {
        let lines = flow_lines(groups, w);
        for (n, line) in lines.iter().take(max).enumerate() {
            let ly = y + n as i32 * lh;
            let mut lx = x;
            for (gi, g) in line.iter().enumerate() {
                if gi > 0 {
                    self.fb.rect(lx + FACT_GAP / 2 - 1, ly + 2, 2, 2, TEXT_DIM);
                    lx += FACT_GAP;
                }
                for (si, s) in g.iter().enumerate() {
                    if si > 0 {
                        lx += seg_gap(&g[si - 1], s);
                    }
                    match s {
                        Seg::T(t) => {
                            self.fb.text(t, lx, ly, col, 1);
                            lx += text_w(t);
                        }
                        Seg::I(it) => {
                            let ic = self.art.item(Self::item_look(*it)).clone();
                            self.fb.blit(&ic, lx, ly - 1);
                            lx += ic.w;
                        }
                    }
                }
            }
        }
        lines.len().min(max)
    }

    /// Amounts as icons and numbers ("[dew]60 [fungiwood]4"), each number red when `short` says
    /// the Hold hasn't got it. Returns the width drawn.
    fn draw_amounts(&mut self, x: i32, y: i32, amounts: &[(Item, String, bool)]) -> i32 {
        let mut lx = x;
        for (n, (it, s, short)) in amounts.iter().enumerate() {
            if n > 0 {
                lx += 6;
            }
            let ic = self.art.item(Self::item_look(*it)).clone();
            self.fb.blit(&ic, lx, y - 1);
            lx += ic.w + 1;
            self.fb.text(s, lx, y, if *short { BAD } else { TEXT }, 1);
            lx += text_w(s);
        }
        lx - x
    }

    fn amounts_w(amounts: &[(Item, String, bool)]) -> i32 {
        amounts.iter().map(|(_, s, _)| 10 + text_w(s)).sum::<i32>() + 6 * (amounts.len() as i32 - 1).max(0)
    }

    /// A building's price, red where the Hold hasn't got it: dew against the free dew, other
    /// things against what all the Hold's buildings hold.
    fn price_amounts(&self, cost: &[(Item, i32)]) -> Vec<(Item, String, bool)> {
        let w = &self.world;
        cost.iter()
            .map(|(it, n)| {
                let have = if *it == Item::Dew { w.free_dew() } else { w.hold_blds().map(|b| b.has(*it)).sum::<i32>() };
                (*it, format!("{n}"), have < *n)
            })
            .collect()
    }

    /// The one way dew is shown: the icon, what's free, and what's set aside in dim brackets.
    fn draw_dew(&mut self, x: i32, y: i32) -> i32 {
        let (free, held) = (self.world.free_dew(), self.world.held_dew());
        let ic = self.art.item(ItemLook::Dew).clone();
        self.fb.blit(&ic, x, y - 1);
        let s = format!("{free}");
        self.fb.text(&s, x + ic.w + 1, y, TEXT, 1);
        let mut w = ic.w + 1 + text_w(&s);
        if held > 0 {
            let h = format!("({held})");
            self.fb.text(&h, x + w + 4, y, TEXT_DIM, 1);
            w += 4 + text_w(&h);
        }
        w
    }

    fn window(&mut self, x: i32, y: i32, w: i32, h: i32, title: &str) {
        self.fb.bevel(x, y, w, h, PANEL, PANEL_HI, PANEL_LO);
        self.fb.text(title, x + 5, y + 4, KEY, 1);
        self.fb.rect(x + 3, y + 12, w - 6, 1, PANEL_LO);
    }

    fn draw_stock(&mut self, b: Id) {
        let items = self.stock_items();
        let (wx, wy, ww) = (100, 30, 200);
        let h = 14 + items.len() as i32 * 10 + 14;
        let title = format!("{}: STOCK", self.bname(b));
        self.window(wx, wy, ww, h, &title);
        let bb = self.world.b(b).clone();
        for (n, it) in items.iter().enumerate() {
            let y = wy + 15 + n as i32 * 10;
            if n == self.stock_line {
                self.fb.rect(wx + 3, y - 1, ww - 6, 9, BTN_ON);
            }
            let ic = self.art.item(Self::item_look(*it));
            self.fb.blit(ic, wx + 6, y);
            self.fb.text(self.world.item_name(*it), wx + 16, y + 1, TEXT, 1);
            let t = format!("{}/{}", bb.has(*it), bb.keep(*it));
            self.fb.text(&t, wx + ww - 8 - text_w(&t), y + 1, if bb.has(*it) < bb.keep(*it) { WARN } else { TEXT }, 1);
        }
        let why = items.get(self.stock_line).map(|it| self.why_short(&bb, *it)).unwrap_or_default();
        self.fb.text(&why, wx + 6, wy + h - 11, TEXT_DIM, 1);
    }

    /// Why a stock line is short, in plain words (documents 02 and 04).
    fn why_short(&self, b: &crate::world::Building, it: Item) -> String {
        let w = &self.world;
        if b.has(it) >= b.keep(it) {
            return "NEWTS FETCH UP TO WHAT IT KEEPS".into();
        }
        if let Some(maker) = HOLD_BUILDINGS.iter().find(|k| bld(**k).makes.contains(&it)) {
            let ii = item(it);
            if *maker == b.kind {
                let skill = ii.craft.unwrap();
                let best = w.cs.iter().filter(|c| c.alive()).map(|c| c.skill(skill)).max().unwrap_or(-9);
                if best < ii.craft_lvl {
                    return "NOBODY SKILLED ENOUGH YET".into();
                }
                if let Some((inp, _)) = ii.inputs.iter().find(|(inp, n)| b.has(*inp) < *n) {
                    return format!("WAITING FOR {}", item(*inp).name);
                }
                return "BEING MADE".into();
            }
        }
        if w.total_want(it) > 0 && !w.bs.iter().any(|o| o.id != b.id && w.spare(o, it) > 0) && !w.ground.iter().any(|g| !g.gone && g.item == it) {
            let ripening = w.spots.iter().any(|s| spot(s.kind).gives == it && s.state == 1);
            return if ripening { "NONE SPARE. IT'S RIPENING".into() } else { "NONE SPARE".into() };
        }
        "NEWTS WILL CARRY IT".into()
    }

    /// The build menu: one row a building, its name and price on top and its facts below.
    /// Returns the window (x, y, w, h); row n starts at y + BM_TOP + n * BM_ROW.
    fn build_menu_box(n: usize) -> (i32, i32, i32, i32) {
        (8, 10, FB_W - 16, BM_TOP + n.max(1) as i32 * BM_ROW + 2)
    }

    fn draw_build_menu(&mut self, src: Id) {
        let k = self.world.b(src).kind;
        let opts = World::buildable(k);
        let (wx, wy, ww, h) = Self::build_menu_box(opts.len());
        let title = format!("BUILD FROM THE {}", self.bname(src));
        self.window(wx, wy, ww, h, &title);
        if opts.is_empty() {
            self.fb.text("NOTHING IS BUILT FROM HERE", wx + 6, wy + BM_TOP + 2, TEXT_DIM, 1);
        }
        for (n, o) in opts.iter().enumerate() {
            let y = wy + BM_TOP + n as i32 * BM_ROW;
            if n > 0 {
                self.fb.rect(wx + 4, y - 2, ww - 8, 1, PANEL_LO);
            }
            let block = self.world.build_blocker(src, *o);
            let name = bld(*o).name.trim_start_matches("THE ");
            let key = (b'1' + n as u8) as char;
            self.fb.text(&format!("{key}"), wx + 6, y + 2, KEY, 1);
            self.fb.text(name, wx + 16, y + 2, if block.is_none() { KEY } else { TEXT_DIM }, 1);
            // Why it can't be built yet, beside the name; the price on the right.
            if let Some(b) = &block {
                self.fb.text(b, wx + 16 + text_w(name) + 8, y + 2, BAD, 1);
            }
            let price = self.price_amounts(bld(*o).cost);
            let pw = Self::amounts_w(&price);
            self.draw_amounts(wx + ww - 6 - pw, y + 2, &price);
            let facts = bld_facts_in(*o, ww - 22, 2);
            self.draw_facts(&facts, wx + 16, y + 13, ww - 22, 10, 2, TEXT);
        }
    }

    fn draw_spells(&mut self) {
        let (wx, wy, ww) = (20, 122, 360);
        self.window(wx, wy, ww, 14 + 5 * 18 + 4, "THE ANCIENT MAGIC (1-5)");
        for (n, s) in SPELLS.iter().enumerate() {
            let y = wy + 15 + n as i32 * 18;
            let state = self.world.spell_state(*s);
            let si = spell(*s);
            let ic = self.art.ui(match s {
                Spell::RainCall => UiLook::RainCall,
                Spell::OldSong => UiLook::OldSong,
                Spell::Starlight => UiLook::Starlight,
                Spell::LeyLight => UiLook::LeyLight,
                Spell::DeepCalling => UiLook::DeepCalling,
            });
            let _ = ic;
            self.fb.text(&format!("{}", n + 1), wx + 6, y, KEY, 1);
            self.fb.text(si.name, wx + 16, y, if state.is_ok() { TEXT } else { TEXT_DIM }, 1);
            let what = match s {
                Spell::RainCall => "RAIN ON A PLACE: NO DRYING",
                Spell::OldSong => "BOLSTERS HEROES AT THE LOG",
                Spell::Starlight => "SHOWS A PLACE, AND CARRIERS",
                Spell::LeyLight => "LIFTS GORF'S CURSE THERE",
                Spell::DeepCalling => "WAKES THE OLM",
            };
            self.fb.text(what, wx + 16, y + 8, TEXT_DIM, 1);
            let right = match state {
                Ok(()) => format!("{} DEW", si.cost),
                Err(e) => e,
            };
            self.fb.text(&right, wx + ww - 6 - text_w(&right), y, TEXT_DIM, 1);
        }
    }

    fn draw_menu(&mut self) {
        let (wx, wy, ww, wh) = (130, 70, 140, 80);
        self.window(wx, wy, ww, wh, "THE HOLD");
        self.fb.text(&format!("DAY {}  {}", self.world.t / DAY + 1, clock(self.world.t)), wx + 6, wy + 18, TEXT_DIM, 1);
    }

    fn draw_feedback(&mut self) {
        let (wx, wy, ww, wh) = (50, 80, 300, 60);
        self.window(wx, wy, ww, wh, "FEEDBACK FOR HENRY'S PLAYTEST");
        if self.mode == Mode::Note {
            self.fb.text("TYPE A NOTE, THEN ENTER:", wx + 6, wy + 18, TEXT_DIM, 1);
            let n = format!("{}_", self.note);
            let shown: String = n.chars().rev().take(46).collect::<Vec<_>>().into_iter().rev().collect();
            self.fb.text(&shown, wx + 6, wy + 30, TEXT, 1);
        } else {
            self.fb.text("KEEP, CHANGE, DROP OR A NOTE:", wx + 6, wy + 18, TEXT_DIM, 1);
        }
    }

    /// How much of a bar `bw` wide a creature's experience fills: a level takes level squared.
    fn xp_width(c: &crate::world::Creature, bw: i32) -> i32 {
        (bw * c.xp.max(0) / (c.level * c.level).max(1)).clamp(0, bw)
    }

    fn draw_info(&mut self, info: Info) {
        self.fb.rect(0, 0, FB_W, VIEW_H, PANEL_LO);
        let title = match info {
            Info::Heroes => "HEROES (F5)",
            Info::Folk => "FOLK (F6)",
            Info::Rewards => "REWARDS (F7)",
            Info::Log => "LOG (F8)",
        };
        self.fb.text(title, 6, 6, KEY, 1);
        let help = if matches!(info, Info::Log) { "ESC CLOSES." } else { "ESC CLOSES. CLICK A LINE TO GO THERE." };
        self.fb.text(help, 120, 6, TEXT_DIM, 1);
        let w = &self.world;
        let mut lines: Vec<String> = Vec::new();
        // Each line's experience bar, if it has one (the header has none).
        let mut xp_bars: Vec<Option<i32>> = vec![None];
        match info {
            Info::Heroes | Info::Folk => {
                let heroes = info == Info::Heroes;
                // Heroes get an experience bar in the four spaces after their level.
                lines.push(format!("{:<11} {:<11} {:<3} {:<4} {:<7} {} {}", "NAME", "KIND", "LVL", if heroes { "XP" } else { "" }, "NATURE", if heroes { "PURSE" } else { "     " }, "DOING"));
                for c in w.cs.iter().filter(|c| c.alive() && c.team == Team::Hold && (c.hero() == heroes)) {
                    let purse = if c.hero() { format!("{:>4}", c.purse) } else { "    ".into() };
                    let mut s = format!("{:<11} {:<11} L{:<2} {:<4} {:<7} {} {}", c.name, c.info().name, c.level, "", c.trait_.name(), purse, w.doing(c));
                    s.truncate(64);
                    lines.push(s);
                    xp_bars.push(heroes.then(|| Self::xp_width(c, 22)));
                }
            }
            Info::Rewards => {
                for f in w.flags.iter().filter(|f| !f.done) {
                    let what = match f.target {
                        RTarget::Creature(c) => w.ci(c).map_or("?", |k| w.cs[k].info().name).to_string(),
                        RTarget::Bldg(b) => bld(w.b(b).kind).name.to_string(),
                        RTarget::Square(p) => format!("SQUARE {},{}", p.0, p.1),
                        RTarget::Husk(_) => "A HUSK".into(),
                        RTarget::Ground(g) => w.item_name(w.ground[g].item).to_string(),
                    };
                    let mut what = what;
                    what.truncate(14);
                    let mut s = format!("{:<7} {:<14} {:>3} {}", f.kind.name(), what, f.dew, w.candidate_summary(f.id));
                    s.truncate(64);
                    lines.push(s);
                }
            }
            Info::Log => {
                // Long lines wrap onto a second, indented line (they used to be cut off).
                for (t, s) in w.log.iter().rev() {
                    let mut first = format!("{:>6} ", clock(t.saturating_sub(w.t0)));
                    let mut cur = std::mem::take(&mut first);
                    for word in s.split(' ') {
                        if cur.len() + word.len() + 1 > 64 && cur.trim().len() > 6 {
                            lines.push(cur);
                            cur = "       ".to_string();
                        }
                        if !cur.ends_with(' ') {
                            cur.push(' ');
                        }
                        cur.push_str(word);
                    }
                    lines.push(cur);
                }
            }
        }
        let start = self.info_scroll.min(lines.len().saturating_sub(1));
        for (n, l) in lines.iter().skip(start).take(20).enumerate() {
            let ly = 30 + n as i32 * 10;
            self.fb.text(l, 6, ly, TEXT, 1);
            if let Some(Some(fill)) = xp_bars.get(start + n) {
                // At column 28, where the four spaces after the level are.
                let bx = 6 + 28 * 6;
                self.fb.rect(bx, ly + 2, 22, 3, PANEL_HI);
                self.fb.rect(bx, ly + 2, *fill, 3, KEY);
            }
        }
        if lines.is_empty() {
            self.fb.text("NOTHING YET.", 6, 30, TEXT_DIM, 1);
        }
    }

    fn draw_title(&mut self) {
        self.fb.rect(0, 0, FB_W, 300, NIGHT);
        let hall = self.art.building(BLook::Hall).clone();
        self.fb.blit(&hall, 200 - hall.w / 2, 170 - hall.h);
        self.fb.text_centered("NAIBIHPMA HOLD", 200, 60, KEY, 3);
        self.fb.text_centered("THE ENCHANTED FOREST OF NAIBIHPMA", 200, 92, TEXT, 1);
        self.fb.text_centered("YOU ARE THE ELDER. THE HOLD DECIDES FOR ITSELF.", 200, 186, TEXT_DIM, 1);
        self.fb.text_centered(&format!("{}: {}", self.scen.name(), self.scen.goal()), 200, 200, KEY, 1);
        self.buttons_for_screen();
        let bts = self.buttons.clone();
        for b in bts {
            self.draw_button(&b);
        }
    }

    fn draw_end(&mut self) {
        self.fb.rect(0, 0, FB_W, 300, NIGHT);
        let won = self.world.over == Some(true);
        let won_text = if self.world.scen == Scen::Starfall { "THE STAR POND IS LIT" } else { "THE MARSH IS FREE" };
        self.fb.text_centered(if won { won_text } else { "THE HALL HAS FALLEN" }, 200, 70, if won { GOOD } else { BAD }, 2);
        // The end account: what decided it (document 07).
        let account = self.world.end_account();
        let mut y = 100;
        for l in account {
            self.wrap(&l, 20, y, 60, 2, TEXT);
            y += if Fb::text_width(&l, 1) > 60 * 6 { 22 } else { 13 };
        }
        self.buttons_for_screen();
        let bts = self.buttons.clone();
        for b in bts {
            self.draw_button(&b);
        }
    }

    fn buttons_for_screen(&mut self) {
        let mut v = Vec::new();
        match self.screen {
            Screen::Title => {
                v.push(Button { label: "START".into(), key: 'S', x: 152, y: 220, w: 96, h: 15, act: Act::Start, enabled: true, icon: None });
                let ml = format!("MAP: {}", match self.scen {
                    Scen::Starfall => "STARFALL",
                    Scen::Bog => "BOG",
                    Scen::Hollow => "HOLLOW",
                    Scen::Underbrush => "UNDERBRUSH",
                });
                v.push(Button { label: ml, key: 'M', x: 152, y: 238, w: 96, h: 15, act: Act::Scenario, enabled: true, icon: None });
                let hl = if self.hints_on { "HINTS ON" } else { "HINTS OFF" };
                v.push(Button { label: hl.into(), key: 'H', x: 152, y: 256, w: 96, h: 15, act: Act::Hints, enabled: true, icon: None });
            }
            Screen::End => {
                v.push(Button { label: "AGAIN".into(), key: 'A', x: 160, y: 200, w: 80, h: 15, act: Act::Again, enabled: true, icon: None });
                v.push(Button { label: "FEEDBACK".into(), key: 'F', x: 160, y: 220, w: 80, h: 15, act: Act::Note, enabled: true, icon: None });
            }
            Screen::Play => {}
        }
        self.buttons = v;
    }

    fn draw_button(&mut self, b: &Button) {
        let fill = if b.enabled { BTN } else { BTN_LO };
        self.fb.bevel(b.x, b.y, b.w, b.h, fill, BTN_HI, BTN_LO);
        if let Some(ic) = b.icon {
            let s = self.art.ui(ic).clone();
            self.fb.blit(&s, b.x + 1, b.y + 1);
            return;
        }
        let tw = text_w(&b.label);
        let x = b.x + b.w / 2 - tw / 2;
        let y = b.y + (b.h - 7) / 2;
        let col = if b.enabled { TEXT } else { TEXT_DIM };
        self.fb.text(&b.label, x, y, col, 1);
        if let Some(k) = b.label.chars().position(|c| c == b.key) {
            let ch: String = b.label.chars().nth(k).unwrap().to_string();
            self.fb.text(&ch, x + k as i32 * 6, y, if b.enabled { KEY } else { TEXT_DIM }, 1);
        }
    }

    // ---- the panel -----------------------------------------------------------------------------

    fn panel_buttons(&self) -> Vec<(String, char, Act, bool)> {
        let w = &self.world;
        let mut v: Vec<(String, char, Act, bool)> = Vec::new();
        match self.mode {
            Mode::Stock(_) => {
                v.push(("MORE +".into(), '+', Act::Plus, true));
                v.push(("LESS -".into(), '-', Act::Minus, true));
                v.push(("RESET".into(), 'R', Act::Defaults, true));
                v.push(("CLOSE".into(), 'C', Act::Back, true));
                return v;
            }
            Mode::BuildMenu(src) => {
                for (n, o) in World::buildable(w.b(src).kind).iter().enumerate() {
                    let key = (b'1' + n as u8) as char;
                    let ok = w.build_blocker(src, *o).is_none();
                    v.push((format!("{key}"), key, Act::Choose(*o), ok));
                }
                v.push(("BACK".into(), 'B', Act::Back, true));
                return v;
            }
            Mode::Feedback => {
                v.push(("KEEP".into(), 'K', Act::Keep, true));
                v.push(("CHANGE".into(), 'C', Act::Change, true));
                v.push(("DROP".into(), 'D', Act::Drop, true));
                v.push(("NOTE".into(), 'N', Act::Note, true));
                v.push(("BACK".into(), 'B', Act::Back, true));
                return v;
            }
            Mode::Menu => {
                v.push(("RESUME".into(), 'R', Act::Resume, true));
                v.push(("RESTART".into(), 'E', Act::Restart, true));
                let hl = if self.hints_on { "HINTS ON" } else { "HINTS OFF" };
                v.push((hl.into(), 'H', Act::Hints, true));
                v.push(("FEEDBACK".into(), 'F', Act::Note, true));
                return v;
            }
            Mode::Place(..) | Mode::Route(_) | Mode::Puddle | Mode::Explore | Mode::Aim(_) | Mode::Spells => {
                v.push(("BACK".into(), 'B', Act::Back, true));
                return v;
            }
            _ => {}
        }
        let flag = self.flag_on_sel();
        match self.sel {
            Sel::Flag(_) => {
                v.push(("MORE".into(), 'M', Act::More, true));
                v.push(("LESS".into(), 'L', Act::Less, true));
                v.push(("CANCEL".into(), 'C', Act::Withdraw, true));
            }
            Sel::C(c) => {
                let cr = w.c(c);
                if cr.team != Team::Hold {
                    if let Some(_f) = flag {
                        v.push(("REWARD".into(), 'R', Act::FlagOf, true));
                        v.push(("MORE".into(), 'M', Act::More, true));
                        v.push(("LESS".into(), 'L', Act::Less, true));
                    } else {
                        v.push(("REWARD".into(), 'R', Act::Reward, true));
                    }
                }
            }
            // A spot is only looked at: folk pick it of their own accord.
            Sel::Spot(_) => {}
            Sel::Husk(_) | Sel::Ground(_) => {
                if flag.is_some() {
                    v.push(("REWARD".into(), 'R', Act::FlagOf, true));
                } else {
                    v.push(("REWARD".into(), 'R', Act::Reward, true));
                }
            }
            Sel::B(b) => {
                let bb = w.b(b);
                if bb.team != Team::Hold {
                    if flag.is_some() {
                        v.push(("REWARD".into(), 'R', Act::FlagOf, true));
                        v.push(("MORE".into(), 'M', Act::More, true));
                        v.push(("LESS".into(), 'L', Act::Less, true));
                    } else {
                        v.push(("REWARD".into(), 'R', Act::Reward, true));
                    }
                } else if bb.site {
                    v.push(("CANCEL".into(), 'C', Act::CancelSite, true));
                } else {
                    if !World::buildable(bb.kind).is_empty() {
                        v.push(("BUILD".into(), 'B', Act::Build, bb.done()));
                    }
                    v.push(("STOCK".into(), 'T', Act::Stock, true));
                    if !bb.info().houses.is_empty() {
                        let l = if bb.auto_hatch { "HATCH:Y" } else { "HATCH:N" };
                        v.push((l.into(), 'H', Act::Hatch, true));
                    }
                    if bb.kind == BKind::StarPond {
                        let l = if bb.regrow { "REGROW:Y" } else { "REGROW:N" };
                        v.push((l.into(), 'R', Act::Regrow, true));
                    }
                    if bb.kind == BKind::DewFountain {
                        let l = if bb.flowing { "FLOW:Y" } else { "FLOW:N" };
                        v.push((l.into(), 'W', Act::Flow, true));
                    }
                    if matches!(bb.kind, BKind::Hall | BKind::ChorusLog) {
                        v.push(("CALL".into(), 'C', Act::Call, w.call_ready()));
                    }
                    if bb.routes.is_empty() {
                        v.push(("ROUTE".into(), 'O', Act::Route, true));
                    } else {
                        v.push(("UNROUTE".into(), 'N', Act::Unroute, true));
                    }
                    if flag.is_some() {
                        v.push(("GUARD".into(), 'G', Act::FlagOf, true));
                    } else {
                        v.push(("GUARD".into(), 'G', Act::Reward, true));
                    }
                    if bb.kind == BKind::Hall {
                        v.push(("PUDDLE".into(), 'U', Act::Puddle, true));
                        v.push(("EXPLORE".into(), 'X', Act::Explore, true));
                    }
                }
            }
            Sel::None => {
                v.push(("EXPLORE".into(), 'X', Act::Explore, true));
                v.push(("PUDDLE".into(), 'U', Act::Puddle, true));
                v.push(("CALL".into(), 'C', Act::Call, w.call_ready()));
            }
        }
        v
    }

    fn draw_panel(&mut self) {
        let y0 = VIEW_H;
        self.fb.rect(0, y0, FB_W, 300 - y0, PANEL);
        self.fb.rect(0, y0, FB_W, 1, PANEL_HI);
        self.fb.rect(0, y0 + 1, FB_W, 1, INK);
        // Selection box.
        self.fb.rect(2, 243, 133, 55, PANEL_LO);
        self.fb.frame(2, 243, 133, 55, PANEL_HI);
        self.draw_selection();
        // Buttons: two or three rows of three.
        let mut bts = Vec::new();
        for (n, (label, key, act, ok)) in self.panel_buttons().into_iter().enumerate() {
            let (col, row) = ((n % 3) as i32, (n / 3) as i32);
            if row > 2 {
                break;
            }
            bts.push(Button { label, key, x: 138 + col * 48, y: 244 + row * 18, w: 46, h: 15, act, enabled: ok, icon: None });
        }
        // The icon column.
        let icons = [(UiLook::Pause, 'P', Act::Pause), (UiLook::Fast, '\u{1}', Act::Fast), (UiLook::Magic, '\u{2}', Act::Magic), (UiLook::Screens, '\u{3}', Act::Screens)];
        for (n, (ic, key, act)) in icons.iter().enumerate() {
            let look = if *ic == UiLook::Pause && self.paused { UiLook::Play } else { *ic };
            bts.push(Button { label: String::new(), key: *key, x: 284, y: 243 + n as i32 * 14, w: 13, h: 13, act: *act, enabled: true, icon: Some(look) });
        }
        for b in &bts {
            self.draw_button(b);
        }
        if self.speed > 0 {
            self.fb.frame(284, 257, 13, 13, KEY);
        }
        self.buttons = bts;
        // The minimap and the status line.
        self.draw_minimap();
        self.draw_pings();
        let w = &self.world;
        let night = is_night(w.t);
        // Starfall starts at night: night n is followed by day n.
        let n = if w.scen == Scen::Starfall && !night { w.t / DAY } else { w.t / DAY + 1 };
        let s = format!("{} {}", if night { "NIGHT" } else { "DAY" }, n);
        // Under the minimap: the day and the speed (when it isn't 1X), then the dew, free and
        // (set aside), as everywhere.
        self.fb.text(&s, 300, 281, TEXT_DIM, 1);
        if self.speed > 0 {
            let sp = format!("{}X", SPEEDS[self.speed]);
            self.fb.text(&sp, FB_W - 3 - text_w(&sp), 281, KEY, 1);
        }
        self.draw_dew(300, 290);
    }

    /// Where a map square is on the minimap.
    fn mini_at(p: (i32, i32)) -> (i32, i32) {
        (MINI_AT.0 + p.0 / MINI, MINI_AT.1 + p.1 / MINI)
    }

    /// The minimap marks where each piece of news happened, for five seconds, and the wild
    /// patches found (document 07).
    fn draw_pings(&mut self) {
        let found: Vec<(i32, i32)> = self.world.map.wild.iter().enumerate().filter(|(k, _)| self.world.wild_found.get(*k).copied().unwrap_or(false)).map(|(_, p)| p.1[0]).collect();
        for p in found {
            let (x, y) = Self::mini_at(p);
            self.fb.pset(x, y, GOOD);
        }
        let tick = self.tick;
        for &(at, born) in self.news.clone().iter() {
            if tick < born + 75 {
                let (x, y) = Self::mini_at(at);
                for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                    self.fb.pset(x + dx, y + dy, KEY);
                }
            }
        }
    }

    /// The whole map at one pixel for every two squares (document 07), in the panel's corner.
    /// Each pixel takes the colour most of its four squares have (the Hold has seen), so nothing
    /// is blended.
    fn draw_minimap(&mut self) {
        let (mx, my) = (314, 243);
        let w = &self.world;
        for py in 0..MH / 2 {
            for px in 0..MW / 2 {
                let (mut cols, mut n) = ([(0u8, 0i32); 4], 0);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = idx(px * 2 + dx, py * 2 + dy);
                    let c = if !w.map.explored[i] {
                        INK
                    } else if w.map.curse[i] > 0 {
                        CURSE1
                    } else {
                        match w.map.t[i] {
                            Tile::Water | Tile::Deep => WATER2,
                            Tile::Rock => STONE1,
                            Tile::Sand | Tile::Path => PATH1,
                            Tile::Reeds => LEAF0,
                            Tile::Mud => PATH0,
                            _ => MOSS3,
                        }
                    };
                    match cols[..n].iter_mut().find(|e| e.0 == c) {
                        Some(e) => e.1 += 1,
                        None => {
                            cols[n] = (c, 1);
                            n += 1;
                        }
                    }
                }
                // Most squares wins; on a tie, the first square's.
                let c = cols[..n].iter().fold(cols[0], |best, e| if e.1 > best.1 { *e } else { best }).0;
                self.fb.pset(mx + px, my + py, c);
            }
        }
        let blds: Vec<((i32, i32), (i32, i32), u8)> = w
            .bs
            .iter()
            .filter(|b| !b.dead && w.map.explored[idx(b.centre().0, b.centre().1)])
            .map(|b| (b.pos, b.fp, if b.team == Team::Hold { CREAM } else { BAD }))
            .collect();
        let foes: Vec<(i32, i32)> = w.cs.iter().filter(|c| c.alive() && c.team != Team::Hold && w.visible(c.pos)).map(|c| c.pos).collect();
        for (p, fp, col) in blds {
            // The pixels its footprint touches, at most two by two.
            let (x0, y0) = (p.0 / 2, p.1 / 2);
            let (x1, y1) = ((p.0 + fp.0 - 1) / 2, (p.1 + fp.1 - 1) / 2);
            self.fb.rect(mx + x0, my + y0, (x1 - x0 + 1).min(2), (y1 - y0 + 1).min(2), col);
        }
        for p in foes {
            self.fb.pset(mx + p.0 / 2, my + p.1 / 2, WARN);
        }
        if w.starfall() {
            let glow = is_night(w.t) && !w.sky.cloudy;
            let stars: Vec<((i32, i32), Item)> = w.ground.iter().filter(|g| !g.gone && is_orb(g.item) && (glow || w.map.explored[idx(g.pos.0, g.pos.1)])).map(|g| (g.pos, g.item)).collect();
            for (p, it) in stars {
                self.fb.pset(mx + p.0 / 2, my + p.1 / 2, Self::star_col(it));
            }
            let banks: Vec<(i32, i32)> = w
                .bs
                .iter()
                .filter(|b| !b.dead && matches!(b.kind, BKind::GorfStone | BKind::CrowRoost) && (glow || w.map.explored[idx(b.centre().0, b.centre().1)]))
                .filter(|b| b.has(Item::SunOrb) + b.has(Item::ClargentOrb) + b.has(Item::MeteorOrb) > 0)
                .map(|b| b.centre())
                .collect();
            for p in banks {
                self.fb.pset(mx + p.0 / 2, my + p.1 / 2 - 1, STAR);
            }
        }
        // The view: the pixels of the first and last squares it shows.
        let (vx0, vy0) = (self.cam.0 / SQ / 2, self.cam.1 / SQ / 2);
        let (vx1, vy1) = ((self.cam.0 + FB_W - 1) / SQ / 2, (self.cam.1 + VIEW_H - 1) / SQ / 2);
        self.fb.frame(mx + vx0, my + vy0, vx1 - vx0 + 1, vy1 - vy0 + 1, TEXT);
    }

    fn draw_selection(&mut self) {
        let (x, y) = (6, 247);
        let w = &self.world;
        match self.sel {
            Sel::None => {
                let lines = if w.scen == Scen::Starfall {
                    ["GOAL: KEEP TWELVE", "STARS IN THE POND.", "CLICK A STAR: FETCH.", "F5 HEROES F7 REWARDS", "F4 ANCIENT MAGIC"]
                } else if w.scen == Scen::Bog {
                    ["GOAL: BREAK GORF'S", "SUNKEN CITADEL.", "CLICK THINGS, OR TAB.", "F5 HEROES F7 REWARDS", "F4 ANCIENT MAGIC"]
                } else if w.scen == Scen::Underbrush {
                    ["GOAL: WIPE OUT THE", "THREE PACKS.", "CLICK THINGS, OR TAB.", "F5 HEROES F7 REWARDS", "F4 ANCIENT MAGIC"]
                } else {
                    ["GOAL: BREAK GORF'S", "HOLLOW, FAR EAST.", "CLICK THINGS, OR TAB.", "F5 HEROES F7 REWARDS", "F4 ANCIENT MAGIC"]
                };
                for (n, l) in lines.iter().enumerate() {
                    self.fb.text(l, x, y + n as i32 * 10, if n < 2 { KEY } else { TEXT_DIM }, 1);
                }
            }
            Sel::C(c) => {
                let cr = w.c(c).clone();
                self.fb.text(&cr.name, x, y, KEY, 1);
                let sub = if cr.role() == crate::data::Role::Enemy {
                    format!("{} L{}", cr.info().name, cr.level)
                } else {
                    format!("{} L{} {}", cr.info().name, cr.level, cr.trait_.name())
                };
                self.fb.text(&sub, x, y + 9, TEXT_DIM, 1);
                // Health, and for a hero its experience towards the next level under it.
                let bw = 60;
                self.fb.rect(x, y + 19, bw, 3, INK);
                self.fb.rect(x, y + 19, bw * cr.hp().max(0) / cr.max_hp().max(1), 3, HP_OK);
                // A hero's experience bar takes two rows; the rest of the panel moves down as
                // little as it can, so a two-line status still fits.
                let down = if cr.hero() { 2 } else { 0 };
                if cr.hero() {
                    // The empty part shows too (on the panel, ink was invisible, so a new hero's
                    // bar looked absent).
                    self.fb.rect(x, y + 23, bw, 2, PANEL_HI);
                    self.fb.rect(x, y + 23, Self::xp_width(&cr, bw), 2, KEY);
                    let p = format!("{}", cr.purse);
                    let ic = self.art.item(ItemLook::Dew).clone();
                    self.fb.blit(&ic, x + 66, y + 17);
                    self.fb.text(&p, x + 75, y + 17, TEXT, 1);
                }
                // Gear and conditions.
                let mut gx = x;
                for (_, it) in &cr.gear {
                    let s = self.art.item(Self::item_look(*it)).clone();
                    self.fb.blit(&s, gx, y + 24 + down);
                    gx += s.w + 1;
                }
                let mut cx = x + 70;
                for (cnd, st, _) in &cr.conds {
                    if *st >= 1.0 {
                        let s = self.art.cond(Self::cond_look(*cnd)).clone();
                        self.fb.blit(&s, cx, y + 25 + down);
                        cx += s.w + 2;
                    }
                }
                let mut doing = w.doing(&cr);
                if let Some(o) = cr.orb.filter(|_| w.cs.iter().any(|h| h.dreamt == Some(crate::world::Vision::Orb(cr.id)))) {
                    doing = format!("CARRIES {}", with_a(item(o).name));
                }
                // A pack creature's dread: its pack's size, and how many of yours can hurt it well.
                if let Some(lair) = cr.home.filter(|h| w.bi(*h).is_some_and(|bi| w.bs[bi].pack > 0)) {
                    let (able, size) = w.pack_odds(lair);
                    let s = format!("DREAD: PACK OF {size}. {able} OF YOURS CAN HURT IT.");
                    self.wrap(&s, x, y + 25, 21, 2, if able >= size { GOOD } else { BAD });
                    let beat = World::beat_with(cr.kind);
                    self.wrap(&beat, x, y + 43, 21, 1, TEXT_DIM);
                    return;
                }
                if cr.role() == crate::data::Role::Enemy {
                    // What beats it, from its three defences (RockCollector), then what it's doing.
                    let beat = World::beat_with(cr.kind);
                    self.wrap(&beat, x, y + 25, 21, 2, GOOD);
                    self.wrap(&doing, x, y + 44, 21, 1, TEXT);
                    return;
                }
                self.wrap(&doing, x, y + 34 + down / 2, 21, 2, TEXT);
            }
            Sel::B(b) => {
                let bb = w.b(b).clone();
                self.fb.text(bld(bb.kind).name, x, y, KEY, 1);
                let bw = 60;
                self.fb.rect(x, y + 10, bw, 3, INK);
                self.fb.rect(x, y + 10, bw * bb.hp / bb.max_hp.max(1), 3, HP_OK);
                let houses = bb.info().houses;
                if !houses.is_empty() && bb.team == Team::Hold {
                    let n = w.cs.iter().filter(|c| c.home == Some(b) && c.alive()).count();
                    let cap: i32 = houses.iter().map(|h| h.1).sum();
                    self.fb.text(&format!("{n}/{cap} HOME"), x + 66, y + 8, TEXT_DIM, 1);
                }
                // Progress towards a price, the one way: a label, then each thing as its icon
                // and "have/need".
                let progress = |label: String, need: &[(Item, i32)], at: &crate::world::Building| -> (String, Vec<(Item, String, bool)>) {
                    (label, need.iter().map(|(i, n)| (*i, format!("{}/{n}", at.has(*i).min(*n)), false)).collect())
                };
                // A haunted building says so, and what drives the wisps out (document 08).
                let ghosts = w.haunted(b);
                if ghosts > 0 && !bb.site {
                    let s = format!("HAUNTED BY {}. IT STOPS WORKING TILL LIGHT DRIVES THEM OUT.", count_of(ghosts as i32, "WISP"));
                    self.wrap(&s, x, y + 18, 21, 3, BAD);
                    return;
                }
                let mut shown: Option<(String, Vec<(Item, String, bool)>)> = None;
                // A site whose building was destroyed waits for another (see `move_site`).
                if let Some(gone) = bb.src.and_then(|s| w.bi(s)).map(|k| &w.bs[k]).filter(|s| bb.site && s.dead) {
                    let name = bld(gone.kind).name.trim_start_matches("THE ");
                    let s = format!("ITS {name} WAS DESTROYED. IT WAITS FOR A NEW ONE.");
                    self.wrap(&s, x, y + 18, 21, 3, BAD);
                    return;
                }
                if bb.site {
                    let src = bb.src.and_then(|s| w.bi(s)).map(|k| w.bs[k].clone());
                    if let Some(s) = src {
                        // This site's own share, after the sites placed before it.
                        let bi = w.bi(b).unwrap();
                        let amounts: Vec<(Item, String, bool)> = w.site_shares(false).iter().filter(|x| x.0 == bi).map(|x| (x.1, format!("{}/{}", x.2, x.3), false)).collect();
                        let ahead = w.bs.iter().filter(|o| o.site && !o.dead && o.src == bb.src && o.id < bb.id).count();
                        let _ = s;
                        let label = match ahead {
                            0 => "MATERIALS".to_string(),
                            1 => "1 SITE AHEAD OF IT".to_string(),
                            n => format!("{n} SITES AHEAD OF IT"),
                        };
                        shown = Some((label, amounts));
                    }
                } else if let (None, Some(k), Team::Hold, true) = (bb.hatching, bb.hatch_res, bb.team, bb.auto_hatch) {
                    let label = format!("NEXT {}", kind(k).name.trim_start_matches("THE "));
                    shown = Some(progress(label, &crate::world::econ::hatch_cost(k), &bb));
                }
                if let Some((label, amounts)) = shown {
                    self.fb.text(&label, x, y + 18, TEXT_DIM, 1);
                    self.draw_amounts(x, y + 28, &amounts);
                    return;
                }
                if bb.kind == BKind::Hall && !bb.site {
                    // The Hall's dew as the bar shows it, then the rest of its stock.
                    let rest: Vec<String> = bb.stock.iter().filter(|s| s.1 > 0 && s.0 != Item::Dew).take(4).map(|(i, n)| format!("{n} {}", w.item_name(*i))).collect();
                    let rest = rest.join(", ");
                    self.draw_dew(x, y + 18);
                    self.wrap(&rest, x, y + 28, 21, 2, TEXT);
                    return;
                }
                let status = if bb.site {
                    "WAITING".to_string()
                } else if bb.grown == 0 && bb.hp < bb.max_hp && bb.team == Team::Hold {
                    format!("BEING DUG UP: {}%", 100 * bb.hp / bb.max_hp)
                } else if w.starfall() && bb.kind == BKind::StarPond {
                    let hatch = if bb.auto_hatch { "HATCH:Y SPENDS A SUN STAR PER AXOLOTL." } else { "HATCH:N KEEPS THEM. HATCH:Y SPENDS ONE PER AXOLOTL." };
                    format!("{}/{} STARS. {hatch}", w.pond_stars(), STARS_TO_LIGHT)
                } else if let (Some((k, ready)), Team::Hold) = (bb.hatching, bb.team) {
                    let a = if matches!(kind(k).name.chars().next(), Some('A' | 'E' | 'I' | 'O' | 'U')) { "AN" } else { "A" };
                    format!("HATCHING {a} {} ({})", kind(k).name, clock(ready.saturating_sub(w.t)))
                } else if bb.pack > 0 {
                    // A pack's lair (document 10).
                    let (able, size) = w.pack_odds(b);
                    format!("PACK OF {size}, {able} OF YOURS CAN HURT IT. IT FALLS WITH ITS LAST.")
                } else if bb.team != Team::Hold {
                    let n = w.cs.iter().filter(|c| c.home == Some(b) && c.alive() && dist(c.pos, bb.centre()) <= 3).count();
                    format!("{n} AT HOME")
                } else {
                    let st: Vec<String> = bb.stock.iter().filter(|s| s.1 > 0).take(4).map(|(i, n)| format!("{n} {}", w.item_name(*i))).collect();
                    if st.is_empty() {
                        // Nothing in stock: what the building is, as the build menu says it.
                        let facts = bld_facts_in(bb.kind, 128, 3);
                        self.draw_facts(&facts, x, y + 18, 128, 10, 3, TEXT);
                        return;
                    }
                    st.join(", ")
                };
                self.wrap(&status, x, y + 18, 21, 3, TEXT);
            }
            Sel::Flag(f) => {
                if let Some(fl) = w.flag(f).cloned() {
                    let title = format!("{} REWARD", fl.kind.name());
                    self.fb.text(&title, x, y, KEY, 1);
                    // Its dew, as the build menu shows prices.
                    let ic = self.art.item(ItemLook::Dew).clone();
                    let tx = x + text_w(&title) + 6;
                    self.fb.blit(&ic, tx, y - 1);
                    self.fb.text(&format!("{}", fl.dew), tx + ic.w + 1, y, TEXT, 1);
                    let taken = fl.takers.iter().filter_map(|t| w.ci(*t)).map(|k| w.cs[k].name.clone()).collect::<Vec<_>>().join(", ");
                    // Who took it, and why the others pass (document 07).
                    let why = w.candidate_summary(f).split(", ").filter(|p| !p.ends_with("TAKEN")).collect::<Vec<_>>().join(", ");
                    let s = match (taken.is_empty(), why.is_empty()) {
                        (true, _) => why,
                        (false, true) => format!("TAKEN BY {taken}"),
                        (false, false) => format!("TAKEN BY {taken}. {why}"),
                    };
                    let s = if s.is_empty() { "NOBODY HAS SEEN IT YET".into() } else { s };
                    self.wrap(&s, x, y + 12, 21, 4, TEXT_DIM);
                    // What each hero wants, for the lesson's Bufo and the like.
                    let _ = Answer::Taken;
                }
            }
            Sel::Husk(h) => {
                if let Some(hk) = w.husks.iter().find(|x| x.id == h).cloned() {
                    self.fb.text(&format!("{}'S HUSK", hk.was.name), x, y, KEY, 1);
                    let cost = crate::data::REGROW_PER_LEVEL * hk.was.level;
                    let left = (crate::data::HUSK_TICKS + hk.was.level as u32 * 300 + hk.since).saturating_sub(w.t);
                    let regrow = w.star_pond_bld().is_some_and(|sp| w.b(sp).regrow);
                    let s = if hk.home && regrow {
                        format!("AT THE STAR POND. REGROWING COSTS {cost} DEW.")
                    } else if hk.home {
                        format!("REGROW:Y AT THE POND REGROWS IT: {cost} DEW. RESTS IN {}", clock(left))
                    } else {
                        format!("CARRY IT TO THE STAR POND WITHIN {}", clock(left))
                    };
                    self.wrap(&s, x, y + 12, 21, 3, TEXT);
                }
            }
            Sel::Spot(k) => {
                let Some(sp) = w.spots.get(k).cloned() else { return };
                let info = spot(sp.kind);
                let name = spot_name(sp.kind);
                let wild = sp.owner == crate::world::WILD;
                let title = if wild {
                    format!("WILD {name}")
                } else if sp.bonus {
                    name.to_string()
                } else {
                    format!("{name} BED")
                };
                // What it's doing now.
                let mut lines: Vec<String> = Vec::new();
                lines.push(match sp.state {
                    0 => "EMPTY. CAECILIANS PLANT IT.".into(),
                    1 => {
                        let pct = 100 * sp.progress / info.ripen.max(1);
                        let tended = if sp.tender.is_some() { " TENDED," } else { "" };
                        match w.spot_why_not(&sp) {
                            None => format!("GROWING,{tended} {pct}%."),
                            Some(why) => format!("{pct}% GROWN.{tended} {why}."),
                        }
                    }
                    2 => match sp.claim.and_then(|c| w.ci(c)) {
                        Some(c) => format!("RIPE. {} IS PICKING IT.", w.cs[c].name),
                        None if sp.kind == SpotKind::Fern && !w.map.damp(sp.pos.0, sp.pos.1) => "RIPE. ON OPEN GROUND IT DRIES AT NOON.".into(),
                        None => "RIPE.".into(),
                    },
                    _ => format!("PICKED. BACK IN {}.", clock(sp.gone_until.saturating_sub(w.t))),
                });
                // Who picks it, and for whom.
                let who = match info.skill {
                    Skill::Gathering => "NEWTS",
                    _ => "CAECILIANS",
                };
                let picking = sp.state == 2 && sp.claim.is_some();
                lines.push(if picking {
                    String::new()
                } else if !wild {
                    format!("{who} OF THE {} PICK IT.", bld(w.b(sp.owner).kind).name.trim_start_matches("THE "))
                } else if w.spot_open(&sp) {
                    format!("{who} PICK IT: IT'S IN REACH.")
                } else {
                    format!("OUT OF REACH: BUILD WITHIN {}.", crate::world::WILD_REACH)
                });
                let text = lines.join(" ");
                // The title, then what a pick gives, as prices are shown.
                let left = (w.pick_yield(&sp) - sp.drained).max(0);
                self.fb.text(&title, x, y, KEY, 1);
                let pick = if w.shaded(sp.kind) { format!("{left} A PICK, SHADED: HALF") } else { format!("{left} A PICK") };
                self.draw_amounts(x, y + 10, &[(info.gives, pick, false)]);
                self.wrap(&text, x, y + 20, 21, 3, TEXT);
            }
            Sel::Ground(g) => {
                if let Some(gr) = w.ground.get(g).cloned() {
                    self.fb.text(&format!("{} {}", gr.n, w.item_name(gr.item)), x, y, KEY, 1);
                    let note = if w.starfall() && is_orb(gr.item) {
                        if w.sunk(gr.pos) {
                            "SUNK IN DEEP WATER. ONLY AN AXOLOTL CAN DIVE FOR IT."
                        } else if w.near_hold(gr.pos, crate::world::FOLK_STAR_RANGE) {
                            "NEAR THE HOLD: NEWTS WILL CARRY IT TO THE STAR POND."
                        } else {
                            "FAR OUT. TOADS FETCH STARS AT NIGHT, OR OFFER DEW."
                        }
                    } else {
                        "LYING ON THE GROUND. FOLK CARRY WHAT'S WANTED."
                    };
                    self.wrap(note, x, y + 12, 21, 3, TEXT_DIM);
                }
            }
        }
    }

    /// Text wrapped to `width` characters, at most `lines` lines.
    fn wrap(&mut self, s: &str, x: i32, y: i32, width: usize, lines: usize, col: u8) {
        let mut out: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in s.split(' ') {
            if !cur.is_empty() && cur.len() + 1 + word.len() > width {
                out.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        for (n, l) in out.iter().take(lines).enumerate() {
            self.fb.text(l, x, y + n as i32 * 9, col, 1);
        }
    }
}

/// What a building is for, in a line (for the build menu and the panel).
/// A piece of a fact line: words, or an item's icon.
#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    T(String),
    I(Item),
}

/// What a building is, as plain facts read from data.rs, each led by a verb: who it houses, what
/// grows by it, what it makes and casts, what else it does, and where it goes. Each inner list
/// stays on one line. Made things are named beside their icons when `w` pixels allow `lines`
/// lines; otherwise they're icons only.
pub fn bld_facts_in(k: BKind, w: i32, lines: usize) -> Vec<Vec<Seg>> {
    let named = bld_facts(k, true);
    if flow_lines(&named, w).len() <= lines {
        named
    } else {
        bld_facts(k, false)
    }
}

pub fn bld_facts(k: BKind, named: bool) -> Vec<Vec<Seg>> {
    use Seg::*;
    let info = bld(k);
    let mut v: Vec<Vec<Seg>> = Vec::new();
    for (kd, n) in info.houses {
        v.push(vec![T(format!("HOUSES {}", count_of(*n, kind(*kd).name)))]);
    }
    for (s, n) in info.spots {
        // What each gives a pick, as prices are shown: "GROWS 3 FERNS [dew]10".
        v.push(vec![T(format!("GROWS {}", count_of(*n, spot_name(*s)))), I(spot(*s).gives), T(format!("{}", spot_yield(Some(k), *s)))]);
    }
    if let Some((s, n)) = info.plot {
        v.push(vec![T(format!("PLANTS {}", count_of(n, spot_name(s)))), I(spot(s).gives), T(format!("{}", spot_yield(Some(k), s)))]);
    }
    if !info.makes.is_empty() {
        let mut g = vec![T("MAKES".into())];
        for i in info.makes {
            g.push(I(*i));
            if named {
                g.push(T(item(*i).name.into()));
            }
        }
        v.push(g);
    }
    for s in SPELLS.iter().filter(|s| spell(**s).from == k) {
        v.push(vec![T(format!("CASTS {}", spell(*s).name))]);
    }
    // What data.rs can't say: the few buildings with a job of their own.
    let own: &[&str] = match k {
        BKind::ChorusLog => &["CALLS HEROES HOME"],
        BKind::StarPond => &["REGROWS FALLEN HEROES"],
        BKind::WatchStump => &["SLINGS AT RAIDERS", "A REFUGE"],
        BKind::Lookout => &["SLINGS AT RAIDERS"],
        BKind::DewFountain => &["GIVES DEW TO HEROES"],
        BKind::Hall => &["A REFUGE"],
        _ => &[],
    };
    v.extend(own.iter().map(|s| vec![T(s.to_string())]));
    match info.place {
        Place::Rock => v.push(vec![T("UNDER CLIFFS".into())]),
        Place::Pond => v.push(vec![T("ON THE DEEP POND".into())]),
        Place::Anywhere if k == BKind::FernBed => v.push(vec![T("ON DAMP GROUND".into())]),
        Place::Anywhere => {}
    }
    v
}

/// The gap between two pieces of a fact: an icon sits close to the name after it.
fn seg_gap(a: &Seg, b: &Seg) -> i32 {
    match (a, b) {
        (Seg::I(_), Seg::T(_)) => 2,
        (Seg::I(_), Seg::I(_)) => 2,
        _ => 5,
    }
}

/// How wide a fact group draws: words are 6 pixels a letter, icons 9, and the gaps.
fn group_w(g: &[Seg]) -> i32 {
    let mut w = 0;
    for (n, s) in g.iter().enumerate() {
        if n > 0 {
            w += seg_gap(&g[n - 1], s);
        }
        w += match s {
            Seg::T(t) => text_w(t),
            Seg::I(_) => 9,
        };
    }
    w
}

/// The space between facts on a line, with a dot in its middle.
const FACT_GAP: i32 = 11;

/// Lay fact groups into lines of at most `w` pixels, `FACT_GAP` apart.
pub fn flow_lines(groups: &[Vec<Seg>], w: i32) -> Vec<Vec<Vec<Seg>>> {
    let mut lines: Vec<Vec<Vec<Seg>>> = Vec::new();
    let mut cur: Vec<Vec<Seg>> = Vec::new();
    let mut used = 0;
    for g in groups {
        let gw = group_w(g);
        if !cur.is_empty() && used + FACT_GAP + gw > w {
            lines.push(std::mem::take(&mut cur));
            used = 0;
        }
        used += if cur.is_empty() { gw } else { FACT_GAP + gw };
        cur.push(g.clone());
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(g: &mut Game, n: u32) {
        for _ in 0..n {
            g.frame();
        }
    }

    fn click_world(g: &mut Game, sq: (i32, i32)) {
        let (x, y) = (sq.0 * SQ + 8 - g.cam.0, sq.1 * SQ + 8 - g.cam.1);
        g.push(In::Down(0, x, y));
        g.push(In::Up(0, x, y));
        frames(g, 1);
    }

    #[test]
    fn the_guided_start_plays_with_the_mouse() {
        let mut g = Game::new(7);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        assert_eq!(g.screen, Screen::Play);
        frames(&mut g, 160);
        assert_eq!(g.lesson, Lesson::Offer);
        // Select the lone nest and post a reward on it.
        let nest = g.lesson_nest().unwrap();
        let c = g.world.b(nest).centre();
        g.centre_on(c);
        click_world(&mut g, c);
        assert_eq!(g.sel, Sel::B(nest));
        g.push(In::Char('r'));
        frames(&mut g, 2);
        assert!(g.world.flags.iter().any(|f| f.target == RTarget::Bldg(nest)), "a reward on the nest");
        frames(&mut g, 400);
        assert!(matches!(g.lesson, Lesson::Raise | Lesson::Cave), "lesson at {:?}", g.lesson);
        // Raise it a couple of times.
        g.push(In::Char('m'));
        g.push(In::Char('m'));
        frames(&mut g, 400);
        assert_eq!(g.lesson, Lesson::Cave);
        // Build the Ironcap Cave from the Chorus Log, by keys.
        let chorus = g.world.find_bld(BKind::ChorusLog).unwrap();
        g.sel = Sel::B(chorus);
        g.mode = Mode::Normal;
        frames(&mut g, 1);
        g.push(In::Char('b'));
        frames(&mut g, 1);
        assert_eq!(g.mode, Mode::BuildMenu(chorus));
        let n = World::buildable(BKind::ChorusLog).iter().position(|k| *k == BKind::IroncapCave).unwrap();
        g.push(In::Char((b'1' + n as u8) as char));
        frames(&mut g, 1);
        assert!(matches!(g.mode, Mode::Place(_, BKind::IroncapCave)));
        let site = crate::bot::Bot::site_for(&g.world, BKind::IroncapCave, g.world.b(chorus).centre()).expect("a cave site");
        let fp = bld(BKind::IroncapCave).fp;
        click_world(&mut g, (site.0 + fp.0 / 2, site.1 + fp.1 / 2));
        assert!(g.world.bs.iter().any(|b| b.kind == BKind::IroncapCave), "the cave was ordered: {:?}", g.message);
        frames(&mut g, 200);
        assert_eq!(g.lesson, Lesson::Done);
        assert!(!g.world.lesson);
    }

    /// Starfall's guided start (document 06), with the mouse: choose the map, fetch a star, then a
    /// sunk one, which only the axolotl takes.
    #[test]
    fn the_bogs_guided_start_survives_enter() {
        let mut g = Game::new(7);
        g.push(In::Char('m'));
        g.push(In::Char('m'));
        frames(&mut g, 1);
        assert_eq!(g.scen, Scen::Bog);
        g.push(In::Char('s'));
        frames(&mut g, 5);
        assert_eq!(g.lesson, Lesson::BgEye);
        // ENTER on the goal line shows the eye line, not past it.
        g.push(In::Key(K_ENTER, false));
        frames(&mut g, 1);
        assert_eq!(g.lesson, Lesson::BgEye);
        assert_eq!(g.lesson_line(), Some("THIS IS GORF'S BOG. THE LINE AT THE TOP IS GORF'S EYE."));
        // ENTER again: Gorf is free to declare, and does within the first minute or so.
        g.push(In::Key(K_ENTER, false));
        frames(&mut g, 1);
        assert_eq!(g.lesson, Lesson::BgWait);
        assert!(!g.world.lesson, "the world isn't held for the lessons any more");
        // ENTER while no lesson line shows does nothing.
        g.push(In::Key(K_ENTER, false));
        frames(&mut g, 1);
        assert_eq!(g.lesson, Lesson::BgWait);
        frames(&mut g, 1100);
        assert!(!g.world.assaults.is_empty(), "Gorf declared");
        assert_eq!(g.lesson, Lesson::BgDusk);
    }

    #[test]
    fn the_underbrush_guided_start_shows_the_dread() {
        let mut g = Game::new(7);
        for _ in 0..3 {
            g.push(In::Char('m'));
        }
        frames(&mut g, 1);
        assert_eq!(g.scen, Scen::Underbrush);
        g.push(In::Char('s'));
        frames(&mut g, 200);
        assert_eq!(g.lesson, Lesson::UbOffer);
        assert!(!g.world.lesson, "the packs' dread works while you learn");
        // The lesson selects a perched shrike; post a reward on it.
        let Sel::C(shrike) = g.sel else { panic!("a shrike is selected, not {:?}", g.sel) };
        assert_eq!(g.world.c(shrike).kind, Kind::Shrike);
        g.push(In::Char('r'));
        frames(&mut g, 2);
        let f = g.world.flags.iter().find(|f| !f.done && f.target == RTarget::Creature(shrike)).map(|f| f.id).expect("a reward on the shrike");
        // Pip and Bufo won't go: Pip's sling can't hurt a shrike, and Bufo's spear is one against
        // a pack, so dread.
        use crate::world::elder::Answer;
        let answers = g.world.candidates(f);
        assert!(answers.iter().all(|(_, a)| matches!(a, Answer::Dread(..) | Answer::CantHurt)), "{answers:?}");
        assert!(answers.iter().any(|(_, a)| matches!(a, Answer::Dread(1, _))), "{answers:?}");
        frames(&mut g, 60);
        assert_eq!(g.lesson, Lesson::UbRefuse);
        frames(&mut g, 400);
        assert_eq!(g.lesson, Lesson::Done);
    }

    #[test]
    fn starfalls_guided_start_plays_with_the_mouse() {
        let mut g = Game::new(7);
        g.push(In::Char('m'));
        frames(&mut g, 1);
        assert_eq!(g.scen, Scen::Starfall);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        assert_eq!(g.screen, Screen::Play);
        assert!(g.world.starfall());
        frames(&mut g, 160);
        assert_eq!(g.lesson, Lesson::SfFetch);
        frames(&mut g, 2);
        let g0 = g.lesson_g[0].expect("the lesson's first star fell");
        let p = g.world.ground[g0].pos;
        g.centre_on(p);
        click_world(&mut g, p);
        assert_eq!(g.sel, Sel::Ground(g0));
        g.push(In::Char('r'));
        frames(&mut g, 2);
        assert!(g.lesson_flag(0).is_some(), "a reward on the star");
        frames(&mut g, 260);
        assert!(matches!(g.lesson, Lesson::SfDive), "lesson at {:?}", g.lesson);
        frames(&mut g, 2);
        let g1 = g.lesson_g[1].expect("the lesson's second star fell");
        let p = g.world.ground[g1].pos;
        assert!(g.world.sunk(p));
        g.centre_on(p);
        click_world(&mut g, p);
        g.push(In::Char('r'));
        frames(&mut g, 2);
        let f = g.lesson_flag(1).expect("a reward on the sunk star");
        let toad = g.world.cs.iter().position(|c| c.name == "PIP").unwrap();
        assert_eq!(g.world.asking(toad, g.world.flag(f).unwrap()), Answer::CantDive);
        // Xolo wants a little more than the first offer: raise it.
        g.sel = Sel::Flag(f);
        frames(&mut g, 1);
        g.push(In::Char('m'));
        // Xolo may be busy a while (following a toad to heal it) before it takes the dive.
        let xolo = g.world.cs.iter().find(|c| c.name == "XOLO").unwrap().id;
        for _ in 0..12 {
            frames(&mut g, 100);
            if g.world.flag(f).is_none_or(|x| x.takers.contains(&xolo)) {
                break;
            }
        }
        assert!(g.world.flag(f).is_none_or(|x| x.takers.contains(&xolo)), "Xolo takes the dive");
        frames(&mut g, 400);
        assert_eq!(g.lesson, Lesson::Done);
        assert!(!g.world.lesson);
        // The stars come home to the Pond.
        frames(&mut g, 1500);
        assert!(g.world.pond_stars() >= 1, "no star reached the Pond");
    }

    #[test]
    fn clicking_a_name_in_the_build_menu_chooses_it() {
        let mut g = Game::new(4);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        g.lesson = Lesson::Done;
        g.world.lesson = false;
        let chorus = g.world.find_bld(BKind::ChorusLog).unwrap();
        g.sel = Sel::B(chorus);
        g.mode = Mode::BuildMenu(chorus);
        frames(&mut g, 1);
        let n = World::buildable(BKind::ChorusLog).iter().position(|k| *k == BKind::IroncapCave).unwrap() as i32;
        let y = 20 + 16 + n * 29 + 3;
        g.push(In::Down(0, 150, y));
        g.push(In::Up(0, 150, y));
        frames(&mut g, 1);
        assert_eq!(g.mode, Mode::Place(chorus, BKind::IroncapCave));
    }

    /// Every building's facts fit the build menu's two lines, so none is cut off.
    #[test]
    fn every_buildings_facts_fit_the_build_menu() {
        let (_, _, ww, h) = Game::build_menu_box(6);
        assert!(10 + h <= VIEW_H, "six rows fit above the panel");
        for k in HOLD_BUILDINGS {
            let lines = flow_lines(&bld_facts(k, false), ww - 22);
            assert!(lines.len() <= 2, "{}: {} lines", bld(k).name, lines.len());
        }
    }

    /// A click on a fern selects it, and its panel says what it is and what a pick gives.
    #[test]
    fn a_resource_spot_can_be_selected() {
        let mut g = Game::new(3);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        g.lesson = Lesson::Done;
        g.world.lesson = false;
        let hall = g.world.hall().unwrap();
        let k = g.world.spots.iter().position(|s| s.owner == hall).expect("the Hall's ferns");
        let at = g.world.spots[k].pos;
        g.centre_on(at);
        frames(&mut g, 1);
        click_world(&mut g, at);
        assert_eq!(g.sel, Sel::Spot(k));
        assert!(g.buttons.iter().all(|b| b.act != Act::Reward), "a spot has nothing to reward");
    }

    /// The speed button goes 1X, 2X, 4X, 8X and back, and the world runs that many ticks a frame.
    #[test]
    fn four_speeds_cycle_and_run_the_world_faster() {
        let mut g = Game::new(3);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        for want in [2u32, 4, 8, 1] {
            g.act(Act::Fast);
            assert_eq!(SPEEDS[g.speed], want);
            let t = g.world.t;
            frames(&mut g, 3);
            assert_eq!(g.world.t - t, 3 * want);
        }
    }

    /// The guided start names the Ironcap Cave's real price, whatever data.rs says it is.
    #[test]
    fn the_lesson_quotes_the_caves_price() {
        let mut g = Game::new(3);
        g.lesson = Lesson::Wait;
        let cost: Vec<String> = bld(BKind::IroncapCave).cost.iter().map(|(it, n)| format!("{n} {}", item(*it).name)).collect();
        let line = g.lesson_line().unwrap();
        assert!(line.contains(&cost.join(" AND ")), "{line} vs {cost:?}");
    }

    /// A top line too long for the screen goes on two lines that each fit (document 07's
    /// fresh-player test found news running off both edges).
    #[test]
    fn a_long_top_line_splits_into_two_that_fit() {
        let s = "THE FAR NORTH NEST WILL SEND 12 HERONS AT THE SPAWNING POOL TOMORROW IN THE AFTERNOON.";
        let lines = Game::split_line(s);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| Fb::text_width(l, 1) <= FB_W - 8), "{lines:?}");
        assert_eq!(lines.join(" "), s);
        assert_eq!(Game::split_line("SHORT.").len(), 1);
    }

    #[test]
    fn holding_wasd_scrolls_the_view() {
        let mut g = Game::new(4);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        g.lesson = Lesson::Done;
        g.world.lesson = false;
        g.mouse = (200, 120);
        g.cam = (200, 200);
        g.push(In::Key(K_HOLD_W + 3, false));
        g.push(In::Char('d'));
        frames(&mut g, 5);
        assert_eq!(g.cam.0, 240, "D held scrolls right");
        g.push(In::Key(K_LET_W + 3, false));
        frames(&mut g, 5);
        assert_eq!(g.cam.0, 240, "and stops when let go");
        g.push(In::Key(K_HOLD_W, false));
        frames(&mut g, 3);
        assert_eq!(g.cam.1, 176, "W held scrolls up");
    }

    #[test]
    fn every_key_and_button_works_without_a_panic() {
        let mut g = Game::new(3);
        g.push(In::Char('s'));
        frames(&mut g, 2);
        g.lesson = Lesson::Done;
        g.world.lesson = false;
        for k in [K_F3, K_F4, K_ESC, K_F5, K_DOWN, K_ESC, K_F6, K_ESC, K_F7, K_ESC, K_F8, K_ESC, K_F9, K_ESC, K_HOME, K_TAB, K_TAB, K_LEFT, K_RIGHT, K_UP, K_DOWN] {
            g.push(In::Key(k, false));
            frames(&mut g, 1);
        }
        for c in "pbsohgux+-mlcpdrn123 ".chars() {
            g.push(In::Char(c));
            frames(&mut g, 2);
        }
        frames(&mut g, 3000);
    }
}
