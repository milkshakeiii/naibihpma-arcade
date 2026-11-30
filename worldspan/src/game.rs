//! The game around the rules: screens, the planning tools, the turn flow (plan, then watch five
//! seconds of fighting), input, effects, sound cues, the guided first minute and the feedback
//! bar. Drawing is in `draw.rs`.

use crate::art::{self, Art};
use crate::bot::{facing_to, Bot, Style};
use crate::data::*;
use crate::fb::{Fb, FB_H, FB_W};
use crate::sim::orders::{check, No};
use crate::sim::{Ev, Order, World, MAP_H, MAP_W};

pub const TILE: i32 = 8;
pub const TOP: i32 = 14;
pub const PANEL: i32 = 56;
pub const VIEW_H: i32 = FB_H - TOP - PANEL;

/// The keys for the faction's pieces (then any Museum copies), left to right.
pub const TOWER_KEYS: [char; 10] = ['E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']'];
pub const TAP_KEY: char = 'F';
pub const RELAY_KEY: char = 'G';

/// The key for a card in the bottom bar: Tap and Relay have their own, everything else takes
/// the next key along E R T Y U I O P.
pub fn card_key(items: &[(Kind, Faction)], i: usize) -> Option<char> {
    match items.get(i)?.0 {
        Kind::Tap => Some(TAP_KEY),
        Kind::Relay => Some(RELAY_KEY),
        _ => {
            let n = items[..i].iter().filter(|it| !matches!(it.0, Kind::Tap | Kind::Relay)).count();
            TOWER_KEYS.get(n).copied()
        }
    }
}

/// Input from the page, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum In {
    Move(i32, i32),
    Down(u8, i32, i32),
    Up(u8, i32, i32),
    /// 1 Tab, 2 Enter, 3 Esc, 4 Backspace, 5-8 arrows pressed (up down left right), 9 F2, 10-16
    /// F3-F9, 17 Home, 18-21 arrows held (up left down right), 22-25 released.
    Key(u8, bool),
    Char(char),
    Wheel(i32),
}

/// Sound cues, as bits for the page.
pub mod sfx {
    pub const CLICK: u32 = 1;
    pub const PLACE: u32 = 2;
    pub const CANT: u32 = 4;
    pub const END_TURN: u32 = 8;
    pub const RING: u32 = 16;
    pub const LINE: u32 = 32;
    pub const LOB: u32 = 64;
    pub const BLAST: u32 = 128;
    pub const FALL: u32 = 256;
    pub const BREAK: u32 = 512;
    pub const BUILT: u32 = 1024;
    pub const LIGHT: u32 = 2048;
    pub const CROAK: u32 = 4096;
    pub const SPECIAL: u32 = 8192;
    pub const LEVEL: u32 = 16384;
    pub const WELL: u32 = 32768;
    pub const WON: u32 = 65536;
    pub const LOST: u32 = 131072;
    pub const AGE: u32 = 262144;
    pub const CLASH: u32 = 524288;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    Title,
    Plan,
    /// Hot seat: hand the screen to player n.
    Pass(u8),
    Fight,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Bot,
    Hotseat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    None,
    Bridge { slot: usize, rot: u8 },
    Build { kind: Kind, look: Faction, facing: u8 },
    Salvage,
    Turn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Btn {
    Rack(usize),
    Piece(Kind, Faction),
    Rotate,
    Salvage,
    Age,
    Turn,
    End,
    Replay,
    Slow,
    Fast,
    Minimap,
    Undo,
    Feedback,
    Faction(usize),
    Rival(usize),
    ModeBot,
    ModeHot,
    Guide,
    Start,
    Again,
}

/// The guided first minute.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Lesson {
    Tap,
    EndTurn,
    Watch,
    Bridge,
    Gun,
    EndTurn2,
    Goal,
    Reach,
    Siege,
    Done,
}

#[derive(Clone, Debug)]
pub enum Fx {
    Beam { from: (i32, i32), to: (i32, i32), col: u8, t: i32 },
    Chain { from: (i32, i32), to: (i32, i32), t: i32 },
    Tracer { from: (i32, i32), to: (i32, i32), col: u8, t: i32 },
    Blast { at: (i32, i32), r: i32, t: i32 },
    Fall { kind: Kind, look: Faction, owner: u8, age: u8, at: (i32, i32), t: i32 },
    Ring { at: (i32, i32), r: i32, col: u8, t: i32 },
    Cross { at: (i32, i32), t: i32 },
    Rise { at: (i32, i32), sprite: &'static str, t: i32 },
    Dust { at: (i32, i32), t: i32 },
    Spark { at: (i32, i32), t: i32 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Feedback {
    Closed,
    Open,
    Typing(String),
    Sent(i32),
}

pub struct Game {
    pub screen: Screen,
    pub mode: Mode,
    pub picks: [usize; 2],
    pub guide: bool,
    pub seed: u64,
    pub world: World,
    pub preview: World,
    pub plans: [Vec<Order>; 2],
    pub active: u8,
    pub bot: Bot,
    pub snapshot: Option<World>,
    pub after: Option<World>,
    pub replaying: bool,
    pub tick_in_round: i32,
    pub speed: i32,
    pub sub: i32,
    pub paused: bool,
    pub cam: (i32, i32),
    pub mouse: (i32, i32),
    pub held: [bool; 4],
    pub tool: Tool,
    pub fx: Vec<Fx>,
    pub art: Art,
    pub fb: Fb,
    out: Vec<u8>,
    cursor_px: Vec<u8>,
    pub scanlines: bool,
    pub sfx: u32,
    pub outbox: Vec<String>,
    pub feedback: Feedback,
    pub lesson: Lesson,
    pub lesson_t: i32,
    pub t: u32,
    pub msg: Option<(String, i32)>,
    /// Where a message is about, if anywhere (drawn as a ring there).
    pub msg_at: Option<(i32, i32)>,
    /// A line of news at the top of the view (a Well ran dry, an Age dawned).
    pub news: Option<(String, i32)>,
    /// Where the viewer lost pieces in the last round, shown while planning.
    pub losses: Vec<(i32, i32)>,
    /// Each Core's health at the start of the last round.
    pub core_before: [i32; 2],
    pub last_light: [i32; 2],
    pub income: [i32; 2],
    pub drag: Option<(i32, i32, (i32, i32))>,
    pub games: u32,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let world = World::new(seed, [Faction::Forms, Faction::Electric]);
        Game {
            screen: Screen::Title,
            mode: Mode::Bot,
            picks: [0, 1],
            guide: true,
            seed,
            preview: world.clone(),
            world,
            plans: [vec![], vec![]],
            active: 0,
            bot: Bot::new(Style::Steady, seed),
            snapshot: None,
            after: None,
            replaying: false,
            tick_in_round: 0,
            speed: 1,
            sub: 0,
            paused: false,
            cam: (0, 0),
            mouse: (FB_W / 2, FB_H / 2),
            held: [false; 4],
            tool: Tool::None,
            fx: vec![],
            art: Art::new(),
            fb: Fb::default(),
            out: vec![],
            cursor_px: vec![],
            scanlines: true,
            sfx: 0,
            outbox: vec![],
            feedback: Feedback::Closed,
            lesson: Lesson::Done,
            lesson_t: 0,
            t: 0,
            msg: None,
            msg_at: None,
            news: None,
            losses: vec![],
            core_before: [5000, 5000],
            last_light: [0, 0],
            income: [0, 0],
            drag: None,
            games: 0,
        }
    }

    // ---- starting and the turn ----------------------------------------------------------------

    pub fn start(&mut self) {
        let f = [FACTIONS[self.picks[0]], FACTIONS[self.picks[1]]];
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 16;
        self.world = World::new(self.seed % 100_000, f);
        self.plans = [vec![], vec![]];
        self.active = 0;
        self.bot = Bot::new(Style::Steady, self.seed);
        self.snapshot = None;
        self.after = None;
        self.fx.clear();
        self.tool = Tool::None;
        self.lesson = if self.guide && self.mode == Mode::Bot { Lesson::Tap } else { Lesson::Done };
        self.lesson_t = 0;
        self.games += 1;
        self.last_light = [self.world.players[0].light, self.world.players[1].light];
        self.income = [0, 0];
        self.centre_on_core(0);
        self.rebuild_preview();
        self.screen = Screen::Plan;
    }

    pub fn centre_on_core(&mut self, p: u8) {
        if let Some(c) = self.world.core(p) {
            let (x, y) = c.centre_tile();
            // Look from the Core toward the middle of the map.
            let toward = if p == 0 { 14 } else { -14 };
            self.cam = ((x + toward) * TILE - FB_W / 2, y * TILE - VIEW_H / 2);
            self.clamp_cam();
        }
    }

    fn clamp_cam(&mut self) {
        self.cam.0 = self.cam.0.clamp(-TILE * 2, MAP_W * TILE - FB_W + TILE * 2);
        self.cam.1 = self.cam.1.clamp(-TILE * 2, MAP_H * TILE - VIEW_H + TILE * 2);
    }

    pub fn rebuild_preview(&mut self) {
        let mut v = self.world.clone();
        let a = self.active;
        let mut kept = vec![];
        for o in &self.plans[a as usize] {
            if o.apply(&mut v, a).is_ok() {
                kept.push(o.clone());
            }
        }
        self.plans[a as usize] = kept;
        self.preview = v;
    }

    fn try_order(&mut self, o: Order) {
        let a = self.active;
        match check(&self.preview, a, &o) {
            Ok(()) => {
                let _ = o.apply(&mut self.preview, a);
                self.plans[a as usize].push(o.clone());
                self.sfx |= sfx::PLACE;
                self.lesson_progress(&o);
                if let Order::Bridge { .. } = o {
                    // A used slot is empty now; leave the tool on another full slot.
                    if let Tool::Bridge { slot, rot } = self.tool {
                        if self.preview.players[a as usize].rack[slot].is_none() {
                            let _ = rot;
                            self.tool = match (0..RACK).find(|&s| self.preview.players[a as usize].rack[s].is_some()) {
                                Some(s) => Tool::Bridge { slot: s, rot: 0 },
                                None => Tool::None,
                            };
                        }
                    }
                }
            }
            Err(no) => self.refuse(no),
        }
    }

    /// The person looking at the screen is this player.
    pub fn viewer_is(&self, p: u8) -> bool {
        match self.mode {
            Mode::Bot => p == 0,
            Mode::Hotseat => true,
        }
    }

    pub fn refuse(&mut self, no: No) {
        self.sfx |= sfx::CANT;
        self.msg = Some((no.word().to_string(), 30));
    }

    pub fn undo(&mut self) {
        let a = self.active as usize;
        if self.plans[a].pop().is_some() {
            self.rebuild_preview();
            self.sfx |= sfx::CLICK;
        }
    }

    pub fn end_turn(&mut self) {
        if self.screen != Screen::Plan {
            return;
        }
        self.sfx |= sfx::END_TURN;
        self.tool = Tool::None;
        if self.lesson == Lesson::EndTurn {
            self.lesson = Lesson::Watch;
            self.lesson_t = 0;
        } else if self.lesson == Lesson::EndTurn2 {
            self.lesson = Lesson::Goal;
            self.lesson_t = 0;
        }
        match self.mode {
            Mode::Hotseat if self.active == 0 => {
                self.active = 1;
                self.screen = Screen::Pass(1);
                self.rebuild_preview();
                return;
            }
            Mode::Bot => {
                // The rival thinks with the same view of the world, without seeing this plan. In
                // the guided game it waits a few turns while the rules are learned.
                let quiet = self.guide && self.games == 1 && self.world.round < 4;
                self.plans[1] = if quiet { vec![] } else { self.bot.plan(&self.world, 1) };
            }
            _ => {}
        }
        self.last_light = [self.world.players[0].light, self.world.players[1].light];
        let plans = std::mem::take(&mut self.plans);
        let before_cancel = self.world.events.len();
        self.world.resolve([&plans[0], &plans[1]]);
        let clashes = self.world.events[before_cancel..].iter().filter(|e| matches!(e, Ev::Cancelled { .. })).count();
        if clashes > 0 {
            self.sfx |= sfx::CLASH;
        }
        self.plans = [vec![], vec![]];
        self.snapshot = Some(self.world.clone());
        self.losses.clear();
        self.core_before = [0, 1].map(|p| self.world.core(p).map(|c| c.hp).unwrap_or(0));
        self.after = None;
        self.replaying = false;
        self.tick_in_round = 0;
        self.paused = false;
        self.screen = Screen::Fight;
        self.take_events();
    }

    fn finish_round(&mut self) {
        self.world.end_round();
        self.take_events();
        self.income = [
            self.world.players[0].income - self.income_mark(0),
            self.world.players[1].income - self.income_mark(1),
        ];
        self.after = Some(self.world.clone());
        if self.world.winner.is_some() {
            self.screen = Screen::End;
            let me_won = self.world.winner == Some(Some(0)) || self.mode == Mode::Hotseat;
            self.sfx |= if me_won { sfx::WON } else { sfx::LOST };
            return;
        }
        self.active = 0;
        self.screen = if self.mode == Mode::Hotseat { Screen::Pass(0) } else { Screen::Plan };
        if self.lesson == Lesson::Watch {
            self.lesson = Lesson::Bridge;
            self.lesson_t = 0;
        }
        self.rebuild_preview();
    }

    fn income_mark(&self, p: usize) -> i32 {
        self.snapshot.as_ref().map(|s| s.players[p].income).unwrap_or(0)
    }

    pub fn replay(&mut self) {
        if !matches!(self.screen, Screen::Plan | Screen::End) || self.snapshot.is_none() {
            return;
        }
        self.after = Some(self.world.clone());
        self.world = self.snapshot.clone().unwrap();
        self.world.events.clear();
        self.replaying = true;
        self.tick_in_round = 0;
        self.fx.clear();
        self.screen = Screen::Fight;
        self.sfx |= sfx::CLICK;
    }

    fn fight_frame(&mut self) {
        if self.paused {
            return;
        }
        let ticks = match self.speed {
            0 => {
                self.sub ^= 1;
                self.sub
            }
            s => s,
        };
        for _ in 0..ticks {
            if self.tick_in_round >= ROUND_TICKS || self.world.winner.is_some() {
                break;
            }
            self.world.step();
            self.tick_in_round += 1;
            self.take_events();
        }
        if self.tick_in_round >= ROUND_TICKS || self.world.winner.is_some() {
            if self.replaying {
                // The replay ends where the round really ended.
                self.world = self.after.take().unwrap_or_else(|| self.world.clone());
                self.after = Some(self.world.clone());
                self.replaying = false;
                self.screen = if self.world.winner.is_some() { Screen::End } else { Screen::Plan };
                self.rebuild_preview();
            } else {
                self.finish_round();
            }
        }
    }

    /// Turn the world's events into effects and sound cues.
    fn take_events(&mut self) {
        let evs = std::mem::take(&mut self.world.events);
        let c = |t: (i32, i32)| (t.0 * TILE + TILE / 2, t.1 * TILE + TILE / 2);
        for e in evs {
            match e {
                Ev::Shot { owner, shape, kind, from, to } => {
                    let col = shot_colour(self.world.faction(owner), kind);
                    match shape {
                        Shape::Line => {
                            self.fx.push(Fx::Beam { from: c(from), to: c(to), col, t: 6 });
                            self.sfx |= sfx::LINE;
                        }
                        Shape::Lob => self.sfx |= sfx::LOB,
                        Shape::Drift => self.sfx |= sfx::SPECIAL,
                        _ => {
                            self.fx.push(Fx::Tracer { from: c(from), to: c(to), col, t: 4 });
                            self.sfx |= sfx::RING;
                        }
                    }
                }
                Ev::Chain { from, to } => self.fx.push(Fx::Chain { from: c(from), to: c(to), t: 4 }),
                Ev::Blast { at, size } => {
                    let p = (at.0 * TILE + size * TILE / 2 + if size == 0 { TILE / 2 } else { 0 }, at.1 * TILE + size * TILE / 2 + if size == 0 { TILE / 2 } else { 0 });
                    self.fx.push(Fx::Blast { at: p, r: 3 + size * 4, t: 0 });
                    self.sfx |= sfx::BLAST;
                }
                Ev::Fell { at, kind, owner } => {
                    if self.viewer_is(owner) && !self.replaying {
                        self.losses.push(at);
                    }
                    let look = self.world.faction(owner);
                    let age = self.world.players[owner as usize].age;
                    self.fx.push(Fx::Fall { kind, look, owner, age, at: (at.0 * TILE, at.1 * TILE), t: 0 });
                    self.sfx |= sfx::FALL;
                }
                Ev::Destroyed { at, owner, .. } => {
                    if self.viewer_is(owner) && !self.replaying {
                        self.losses.push(at);
                    }
                }
                Ev::BridgeBroken { at, owner } => {
                    self.fx.push(Fx::Dust { at: c(at), t: 0 });
                    self.fx.push(Fx::Ring { at: c(at), r: 10, col: art::RED, t: 0 });
                    self.sfx |= sfx::BREAK;
                    let _ = owner;
                }
                Ev::Hit { at, .. } => {
                    self.fx.push(Fx::Spark { at: (at.0 * TILE + 4, at.1 * TILE + 4), t: 0 });
                }
                Ev::Crumbled { at, .. } => {
                    self.fx.push(Fx::Dust { at: c(at), t: 0 });
                    self.sfx |= sfx::BREAK;
                }
                Ev::Built { owner, .. } => {
                    if owner == 0 || self.mode == Mode::Hotseat {
                        self.sfx |= sfx::BUILT;
                    }
                }
                Ev::Arrived { owner, .. } => {
                    if owner == 0 {
                        self.sfx |= sfx::LIGHT;
                    }
                }
                Ev::Croak { at, r } => {
                    self.fx.push(Fx::Ring { at: c(at), r: r * TILE, col: 58, t: 0 });
                    self.sfx |= sfx::CROAK;
                }
                Ev::Flare { at, r } => {
                    self.fx.push(Fx::Ring { at: c(at), r: r * TILE, col: 97, t: 0 });
                    self.sfx |= sfx::SPECIAL;
                }
                Ev::Annihilate { from, to } => {
                    self.fx.push(Fx::Beam { from: c(from), to: c(to), col: 103, t: 8 });
                    self.fx.push(Fx::Ring { at: c(to), r: 16, col: 102, t: 0 });
                    self.sfx |= sfx::BLAST | sfx::SPECIAL;
                }
                Ev::Derail { at } => {
                    self.fx.push(Fx::Blast { at: c(at), r: 14, t: 0 });
                    self.sfx |= sfx::BLAST;
                }
                Ev::Bewitch { at } => {
                    self.fx.push(Fx::Ring { at: c(at), r: 10, col: art::BEWITCHED, t: 0 });
                    self.sfx |= sfx::SPECIAL;
                }
                Ev::LevelUp { at } => {
                    self.fx.push(Fx::Rise { at: c(at), sprite: "common.st_level", t: 0 });
                    self.sfx |= sfx::LEVEL;
                }
                Ev::AgeUp { owner, age } => {
                    self.sfx |= sfx::AGE;
                    if self.viewer_is(owner) {
                        self.news = Some((format!("THE {} DAWNS", AGES[age as usize]), 60));
                    }
                }
                Ev::WellRose { at } => {
                    self.fx.push(Fx::Ring { at: c(at), r: 12, col: art::WELL2, t: 0 });
                    self.sfx |= sfx::WELL;
                }
                Ev::WellDry { at, owner } => {
                    self.fx.push(Fx::Ring { at: c(at), r: 10, col: art::ROCK2, t: 0 });
                    if owner == self.active || self.mode == Mode::Bot && owner == 0 {
                        self.news = Some(("ONE OF YOUR WELLS RAN DRY".into(), 60));
                        self.msg_at = Some(at);
                    }
                }
                Ev::Swallowed { at } => self.fx.push(Fx::Ring { at: c(at), r: 6, col: 66, t: 0 }),
                Ev::Respawn { at } => self.fx.push(Fx::Rise { at: c(at), sprite: "common.st_level", t: 0 }),
                Ev::Unlocked { .. } => self.sfx |= sfx::LEVEL,
                Ev::Cancelled { at } => self.fx.push(Fx::Cross { at: c(at), t: 0 }),
                Ev::Won { .. } => {}
            }
        }
        // Lobs in flight are drawn from the world; keep effects short.
        for f in self.fx.iter_mut() {
            match f {
                Fx::Beam { t, .. } | Fx::Chain { t, .. } | Fx::Tracer { t, .. } => *t -= 1,
                _ => {}
            }
        }
        self.fx.retain(|f| !matches!(f, Fx::Beam { t, .. } | Fx::Chain { t, .. } | Fx::Tracer { t, .. } if *t < 0));
    }

    fn age_fx(&mut self) {
        for f in self.fx.iter_mut() {
            match f {
                Fx::Blast { t, .. } | Fx::Fall { t, .. } | Fx::Ring { t, .. } | Fx::Cross { t, .. } | Fx::Rise { t, .. } | Fx::Dust { t, .. } | Fx::Spark { t, .. } => *t += 1,
                _ => {}
            }
        }
        self.fx.retain(|f| match f {
            Fx::Blast { t, .. } => *t < 6,
            Fx::Fall { t, .. } => *t < 14,
            Fx::Ring { t, .. } => *t < 8,
            Fx::Cross { t, .. } => *t < 20,
            Fx::Rise { t, .. } => *t < 14,
            Fx::Dust { t, .. } => *t < 6,
            Fx::Spark { t, .. } => *t < 3,
            _ => true,
        });
    }

    // ---- the frame --------------------------------------------------------------------------

    pub fn frame(&mut self) {
        self.t = self.t.wrapping_add(1);
        // Scrolling with held keys or at the screen's edge (not while the feedback bar is up).
        if self.feedback == Feedback::Closed && matches!(self.screen, Screen::Plan | Screen::Fight) {
            let sp = 8;
            let (mx, my) = self.mouse;
            let edge = 2;
            if self.held[0] || my <= edge {
                self.cam.1 -= sp;
            }
            if self.held[2] || my >= FB_H - 1 - edge {
                self.cam.1 += sp;
            }
            if self.held[1] || mx <= edge {
                self.cam.0 -= sp;
            }
            if self.held[3] || mx >= FB_W - 1 - edge {
                self.cam.0 += sp;
            }
            self.clamp_cam();
        }
        if self.screen == Screen::Fight && self.feedback == Feedback::Closed {
            self.fight_frame();
        } else {
            for f in self.fx.iter_mut() {
                if let Fx::Beam { t, .. } | Fx::Chain { t, .. } | Fx::Tracer { t, .. } = f {
                    *t -= 1;
                }
            }
            self.fx.retain(|f| !matches!(f, Fx::Beam { t, .. } | Fx::Chain { t, .. } | Fx::Tracer { t, .. } if *t < 0));
        }
        self.age_fx();
        if let Some((_, t)) = &mut self.msg {
            *t -= 1;
            if *t <= 0 {
                self.msg = None;
                self.msg_at = None;
            }
        }
        if let Some((_, t)) = &mut self.news {
            *t -= 1;
            if *t <= 0 {
                self.news = None;
            }
        }
        if let Feedback::Sent(t) = &mut self.feedback {
            *t -= 1;
            if *t <= 0 {
                self.feedback = Feedback::Closed;
            }
        }
        self.lesson_t += 1;
        if self.lesson == Lesson::Goal && self.lesson_t > 150 {
            self.lesson = Lesson::Reach;
            self.lesson_t = 0;
        }
        // After the first minute, two standing hints until they're done.
        if self.screen == Screen::Plan && matches!(self.lesson, Lesson::Reach | Lesson::Siege) {
            let w = &self.world;
            let them = w.core(1 - self.active).map(|c| c.centre_tile()).unwrap_or((0, 0));
            let on = &w.span.on[self.active as usize];
            let near = (0..MAP_H).any(|y| (0..MAP_W).any(|x| on[crate::sim::idx(x, y)] && (x - them.0).pow(2) + (y - them.1).pow(2) <= 26 * 26));
            if self.lesson == Lesson::Reach && near {
                self.lesson = Lesson::Siege;
                self.lesson_t = 0;
            }
            let hurt = w.core(1 - self.active).is_some_and(|c| c.hp < c.max_hp);
            if self.lesson == Lesson::Siege && (hurt || self.lesson_t > 15 * 60) {
                self.lesson = Lesson::Done;
            }
        }
        crate::draw::draw(self);
    }

    pub fn push(&mut self, i: In) {
        if self.feedback_input(i) {
            return;
        }
        match i {
            In::Move(x, y) => {
                self.mouse = (x, y);
                if let Some((sx, sy, cam0)) = self.drag {
                    self.cam = (cam0.0 - (x - sx), cam0.1 - (y - sy));
                    self.clamp_cam();
                }
            }
            In::Down(b, x, y) => {
                self.mouse = (x, y);
                if b == 1 {
                    self.drag = Some((x, y, self.cam));
                } else if b == 2 {
                    self.right_click();
                } else {
                    self.click(x, y);
                }
            }
            In::Up(b, ..) => {
                if b == 1 {
                    self.drag = None;
                }
            }
            In::Wheel(d) => {
                if d != 0 {
                    self.rotate(if d > 0 { 1 } else { 3 });
                }
            }
            In::Key(k, shift) => self.key(k, shift),
            In::Char(c) => self.char(c),
        }
    }

    fn key(&mut self, k: u8, shift: bool) {
        match k {
            18..=21 => self.held[(k - 18) as usize] = true,
            22..=25 => self.held[(k - 22) as usize] = false,
            9 => self.scanlines = !self.scanlines,
            16 => self.feedback = Feedback::Open,
            3 => {
                self.msg = None;
                if self.tool != Tool::None {
                    self.tool = Tool::None;
                } else if self.screen == Screen::Fight {
                    self.paused = !self.paused;
                }
            }
            4 => self.undo(),
            2 => match self.screen {
                Screen::Title => self.start(),
                Screen::Plan => self.end_turn(),
                Screen::Pass(_) => self.screen = Screen::Plan,
                Screen::End => self.screen = Screen::Title,
                Screen::Fight => {}
            },
            5..=8 => {
                if self.screen == Screen::Title {
                    match k {
                        7 => self.picks[0] = (self.picks[0] + 6) % 7,
                        8 => self.picks[0] = (self.picks[0] + 1) % 7,
                        5 => self.picks[1] = (self.picks[1] + 6) % 7,
                        _ => self.picks[1] = (self.picks[1] + 1) % 7,
                    }
                    self.sfx |= sfx::CLICK;
                }
                // Elsewhere the arrows scroll while held (codes 18-25).
                let _ = shift;
            }
            17 => self.centre_on_core(self.active),
            _ => {}
        }
    }

    fn char(&mut self, c: char) {
        let c = c.to_ascii_lowercase();
        match self.screen {
            Screen::Title => {
                match c {
                    ' ' => self.start(),
                    'm' => self.mode = if self.mode == Mode::Bot { Mode::Hotseat } else { Mode::Bot },
                    'g' => self.guide = !self.guide,
                    _ => {}
                }
                return;
            }
            Screen::End => {
                match c {
                    ' ' => self.screen = Screen::Title,
                    'z' => self.replay(),
                    _ => {}
                }
                return;
            }
            Screen::Pass(_) => {
                if c == ' ' {
                    self.screen = Screen::Plan;
                }
                return;
            }
            _ => {}
        }
        match c {
            '1'..='4' => self.pick_slot(c as usize - '1' as usize),
            'q' => self.rotate(1),
            'x' => self.tool = if self.tool == Tool::Salvage { Tool::None } else { Tool::Salvage },
            'c' => {
                if self.world.faction(self.active) == Faction::Lost {
                    self.tool = if self.tool == Tool::Turn { Tool::None } else { Tool::Turn };
                }
            }
            'h' => {
                if self.screen == Screen::Plan {
                    self.try_order(Order::Advance);
                }
            }
            ' ' => match self.screen {
                Screen::Plan => self.end_turn(),
                Screen::Fight => self.paused = !self.paused,
                _ => {}
            },
            'z' => self.replay(),
            ',' => self.speed = (self.speed - 1).max(0),
            '.' => self.speed = (self.speed + 1).min(4),
            _ => {
                // E R T Y U I O P pick the faction's pieces, F the Tap, G the Relay. Each card
                // shows its key.
                let w = if self.screen == Screen::Plan { &self.preview } else { &self.world };
                let items = crate::draw::palette_items(w, self.active);
                let hit = (0..items.len()).find(|&i| card_key(&items, i).is_some_and(|k| k.to_ascii_lowercase() == c));
                if let Some(i) = hit {
                    if let Some(&(k, f)) = items.get(i) {
                        // The same key again puts it down.
                        if matches!(self.tool, Tool::Build { kind, look, .. } if kind == k && look == f) {
                            self.tool = Tool::None;
                            self.sfx |= sfx::CLICK;
                        } else {
                            self.pick_piece(k, f);
                        }
                    }
                }
            }
        }
    }

    fn pick_slot(&mut self, s: usize) {
        if self.screen != Screen::Plan {
            return;
        }
        if self.preview.players[self.active as usize].rack[s].is_some() {
            let rot = match self.tool {
                Tool::Bridge { slot, rot } if slot == s => rot,
                _ => 0,
            };
            self.tool = Tool::Bridge { slot: s, rot };
            self.sfx |= sfx::CLICK;
        } else {
            self.refuse(No::Empty);
        }
    }

    fn pick_piece(&mut self, kind: Kind, look: Faction) {
        if self.screen != Screen::Plan {
            return;
        }
        let me = self.preview.core(self.active).map(|c| c.centre_tile()).unwrap_or((0, 0));
        let them = self.preview.core(1 - self.active).map(|c| c.centre_tile()).unwrap_or((0, 0));
        let facing = if kind == Kind::Beta || kind == Kind::Moonlet { 0 } else { facing_to(me, them) };
        self.tool = Tool::Build { kind, look, facing };
        self.sfx |= sfx::CLICK;
    }

    fn rotate(&mut self, by: u8) {
        match &mut self.tool {
            Tool::Bridge { rot, .. } => *rot = (*rot + by) % 4,
            Tool::Build { kind, facing, .. } => {
                let s = stats(*kind, 0);
                if *kind == Kind::Beta || *kind == Kind::Moonlet {
                    *facing = (*facing + 1) % 2;
                } else if s.facing {
                    *facing = (*facing + by) % 4;
                }
            }
            _ => return,
        }
        self.sfx |= sfx::CLICK;
    }

    fn right_click(&mut self) {
        match self.tool {
            Tool::Bridge { .. } | Tool::Build { .. } => {
                let s = matches!(self.tool, Tool::Bridge { .. }) || matches!(self.tool, Tool::Build { kind, .. } if stats(kind, 0).facing || kind == Kind::Beta || kind == Kind::Moonlet);
                if s {
                    self.rotate(1);
                } else {
                    self.tool = Tool::None;
                }
            }
            _ => self.tool = Tool::None,
        }
    }

    /// The map tile under the pointer.
    pub fn hover_tile(&self) -> Option<(i32, i32)> {
        let (mx, my) = self.mouse;
        if my < TOP || my >= FB_H - PANEL {
            return None;
        }
        let (wx, wy) = (mx + self.cam.0, my - TOP + self.cam.1);
        let t = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        crate::sim::inb(t.0, t.1).then_some(t)
    }

    /// Where the current tool would put things, for the tile under the pointer.
    pub fn tool_order(&self) -> Option<Order> {
        let (tx, ty) = self.hover_tile()?;
        match self.tool {
            Tool::Bridge { slot, rot } => {
                let r = self.preview.players[self.active as usize].rack[slot]?;
                let tiles = poly_tiles(r.poly, rot);
                let w = tiles.iter().map(|t| t.0).max().unwrap();
                let h = tiles.iter().map(|t| t.1).max().unwrap();
                Some(Order::Bridge { slot, rot, x: tx - w / 2, y: ty - h / 2 })
            }
            Tool::Build { kind, look, facing } => {
                if kind == Kind::Moonlet {
                    let a = self.preview.at(tx, ty).filter(|q| q.owner == self.active).map(|q| q.id);
                    return Some(Order::Build { kind, look, x: tx, y: ty, facing, anchor: a });
                }
                let s = stats(kind, 0).size;
                Some(Order::Build { kind, look, x: tx - (s - 1) / 2, y: ty - (s - 1) / 2, facing, anchor: None })
            }
            Tool::Salvage => self.preview.at(tx, ty).filter(|q| q.owner == self.active && q.kind != Kind::Core).map(|q| Order::Salvage { id: q.id }),
            Tool::Turn => Some(Order::Turn { x: tx, y: ty }),
            Tool::None => None,
        }
    }

    fn click(&mut self, x: i32, y: i32) {
        if let Some(b) = self.button_at(x, y) {
            self.press(b);
            return;
        }
        if self.screen != Screen::Plan {
            return;
        }
        if self.hover_tile().is_none() {
            return;
        }
        match self.tool_order() {
            Some(o) => self.try_order(o),
            None => {
                // With no tool: a Next Game takes a credit.
                if let Some((tx, ty)) = self.hover_tile() {
                    if let Some(q) = self.preview.at(tx, ty) {
                        if q.owner == self.active && q.kind == Kind::NextGame {
                            let id = q.id;
                            self.try_order(Order::Credit { id });
                        }
                    }
                }
            }
        }
    }

    pub fn press(&mut self, b: Btn) {
        self.sfx |= sfx::CLICK;
        match b {
            Btn::Rack(s) => self.pick_slot(s),
            Btn::Piece(k, f) => {
                if self.tool == (Tool::Build { kind: k, look: f, facing: 0 }) || matches!(self.tool, Tool::Build { kind, look, .. } if kind == k && look == f) {
                    self.tool = Tool::None;
                } else {
                    self.pick_piece(k, f);
                }
            }
            Btn::Rotate => self.rotate(1),
            Btn::Salvage => self.tool = if self.tool == Tool::Salvage { Tool::None } else { Tool::Salvage },
            Btn::Turn => self.tool = if self.tool == Tool::Turn { Tool::None } else { Tool::Turn },
            Btn::Age => {
                if self.screen == Screen::Plan {
                    self.try_order(Order::Advance)
                }
            }
            Btn::End => match self.screen {
                Screen::Plan => self.end_turn(),
                Screen::Fight => self.paused = !self.paused,
                _ => {}
            },
            Btn::Replay => self.replay(),
            Btn::Slow => self.speed = (self.speed - 1).max(0),
            Btn::Fast => self.speed = (self.speed + 1).min(4),
            Btn::Undo => self.undo(),
            Btn::Minimap => {
                let (mx, my) = self.mouse;
                let (ox, oy) = crate::draw::minimap_origin();
                let (tx, ty) = ((mx - ox) * 2, (my - oy) * 2);
                self.cam = (tx * TILE - FB_W / 2, ty * TILE - VIEW_H / 2);
                self.clamp_cam();
            }
            Btn::Feedback => self.feedback = Feedback::Open,
            Btn::Faction(i) => self.picks[0] = i,
            Btn::Rival(i) => self.picks[1] = i,
            Btn::ModeBot => self.mode = Mode::Bot,
            Btn::ModeHot => self.mode = Mode::Hotseat,
            Btn::Guide => self.guide = !self.guide,
            Btn::Start => self.start(),
            Btn::Again => self.screen = Screen::Title,
        }
    }

    pub fn button_at(&self, x: i32, y: i32) -> Option<Btn> {
        crate::draw::buttons(self).into_iter().find(|&(_, bx, by, bw, bh)| x >= bx && y >= by && x < bx + bw && y < by + bh).map(|b| b.0)
    }

    // ---- the guided first minute ----------------------------------------------------------

    fn lesson_progress(&mut self, o: &Order) {
        let next = match (self.lesson, o) {
            (Lesson::Tap, Order::Build { kind: Kind::Tap, .. }) => Some(Lesson::EndTurn),
            (Lesson::Bridge, Order::Bridge { .. }) if self.joined_islet() => Some(Lesson::Gun),
            (Lesson::Gun, Order::Build { kind, .. }) if matches!(stats(*kind, 0).role, Role::Gun | Role::Aura) => Some(Lesson::EndTurn2),
            _ => None,
        };
        if let Some(n) = next {
            self.lesson = n;
            self.lesson_t = 0;
        }
    }

    /// The plan has joined a neutral islet to the span.
    pub fn joined_islet(&self) -> bool {
        let a = self.active as usize;
        let w = &self.preview;
        w.map.islets.iter().any(|i| i.home.is_none() && i.tiles.iter().any(|&(x, y)| w.span.on[a][crate::sim::idx(x, y)]))
    }

    /// The lesson's suggested placement: what a steady player would do next.
    pub fn suggestion(&self) -> Option<Order> {
        // An eager player: it lays cracked pieces too, so there's always a bridge to show.
        let mut b = Bot::new(Style::Steady, 1).without(crate::bot::Without::Patience);
        let plan = b.plan(&self.preview, self.active);
        plan.into_iter().find(|o| match self.lesson {
            Lesson::Tap => matches!(o, Order::Build { kind: Kind::Tap, .. }),
            Lesson::Bridge => matches!(o, Order::Bridge { .. }),
            Lesson::Gun => matches!(o, Order::Build { kind, .. } if matches!(stats(*kind, 0).role, Role::Gun | Role::Aura)),
            _ => false,
        })
    }

    // ---- feedback -------------------------------------------------------------------------

    fn feedback_input(&mut self, i: In) -> bool {
        match self.feedback.clone() {
            Feedback::Closed | Feedback::Sent(_) => false,
            Feedback::Open => {
                match i {
                    In::Char(c) => match c.to_ascii_lowercase() {
                        'k' => self.send_feedback("keep", ""),
                        'c' => self.send_feedback("change", ""),
                        'd' => self.send_feedback("drop", ""),
                        'n' => self.feedback = Feedback::Typing(String::new()),
                        _ => {}
                    },
                    In::Key(3, _) => self.feedback = Feedback::Closed,
                    In::Down(0, x, y) => {
                        if let Some(b) = crate::draw::feedback_button(x, y) {
                            match b {
                                0 => self.send_feedback("keep", ""),
                                1 => self.send_feedback("change", ""),
                                2 => self.send_feedback("drop", ""),
                                3 => self.feedback = Feedback::Typing(String::new()),
                                _ => self.feedback = Feedback::Closed,
                            }
                        }
                    }
                    In::Move(x, y) => self.mouse = (x, y),
                    _ => {}
                }
                true
            }
            Feedback::Typing(mut s) => {
                match i {
                    In::Char(c) if s.len() < 300 => {
                        s.push(c);
                        self.feedback = Feedback::Typing(s);
                    }
                    In::Key(4, _) => {
                        s.pop();
                        self.feedback = Feedback::Typing(s);
                    }
                    In::Key(2, _) => self.send_feedback("note", &s),
                    In::Key(3, _) => self.feedback = Feedback::Open,
                    In::Move(x, y) => self.mouse = (x, y),
                    _ => {}
                }
                true
            }
        }
    }

    fn send_feedback(&mut self, kind: &str, text: &str) {
        let esc: String = text.chars().flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            c if (c as u32) < 32 => vec![' '],
            c => vec![c],
        }).collect();
        self.outbox.push(format!("{{\"kind\":\"{kind}\",\"text\":\"{esc}\",\"state\":\"{}\"}}", self.state_line()));
        self.feedback = Feedback::Sent(30);
        self.sfx |= sfx::CLICK;
    }

    /// One line of game state for feedback notes.
    pub fn state_line(&self) -> String {
        let w = &self.world;
        format!(
            "{:?} {} vs {} round {} light {} cores {}/{} lesson {:?}",
            self.screen,
            w.faction(0).key(),
            w.faction(1).key(),
            w.round,
            w.players[0].light,
            w.core(0).map(|c| c.hp).unwrap_or(0),
            w.core(1).map(|c| c.hp).unwrap_or(0),
            self.lesson
        )
    }

    // ---- for the page -----------------------------------------------------------------------

    pub fn present(&mut self, n: usize) -> &[u8] {
        let pal = art::palette(self.t);
        self.fb.present(&mut self.out, n, self.scanlines, &pal);
        &self.out
    }

    pub fn cursor(&mut self, n: usize) -> (&[u8], usize, usize) {
        let s = self.art.get("common.pointer").clone();
        let (w, h) = (s.w as usize * n, s.h as usize * n);
        let mut px = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let c = s.px[(y / n) * s.w as usize + x / n];
                if c != 0 {
                    let v = art::rgb(c);
                    px[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
                }
            }
        }
        self.cursor_px = px;
        (&self.cursor_px, w, h)
    }

    pub fn pause(&mut self) {
        if self.screen == Screen::Fight {
            self.paused = true;
        }
    }

    pub fn wants_music(&self) -> bool {
        !matches!(self.screen, Screen::Title)
    }

    /// The album to play: player 0's faction (the person at the keyboard).
    pub fn album(&self) -> i32 {
        if self.screen == Screen::Title {
            -1
        } else {
            self.world.faction(0) as i32
        }
    }

    pub fn typing(&self) -> bool {
        matches!(self.feedback, Feedback::Typing(_))
    }
}

/// The first weapon the guided minute teaches: the faction's cheapest tier-1 piece that hurts.
pub fn lesson_gun(f: Faction) -> Kind {
    f.roster()
        .iter()
        .copied()
        .filter(|&k| matches!(stats(k, 0).role, Role::Gun | Role::Aura) && stats(k, 0).tier <= 1 && stats(k, 0).dmg > 0)
        .min_by_key(|&k| stats(k, 0).cost)
        .unwrap_or(f.roster()[1])
}

pub fn shot_colour(f: Faction, kind: Kind) -> u8 {
    match kind {
        Kind::Maser => art::HEAT,
        Kind::Ultraviolet => 93,
        _ => f.pal() + 7,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(g: &mut Game, x: i32, y: i32) {
        g.push(In::Move(x, y));
        g.push(In::Down(0, x, y));
        g.push(In::Up(0, x, y));
        g.frame();
    }

    fn click_btn(g: &mut Game, b: Btn) {
        let (_, x, y, w, h) = crate::draw::buttons(g).into_iter().find(|r| r.0 == b).expect("button on screen");
        click(g, x + w / 2, y + h / 2);
    }

    /// Click the tile where an order would go, scrolling it into view first.
    fn click_order(g: &mut Game, o: &Order) {
        let (tx, ty) = match *o {
            Order::Bridge { slot, rot, x, y } => {
                let r = g.preview.players[0].rack[slot].unwrap();
                let t = poly_tiles(r.poly, rot);
                let w = t.iter().map(|p| p.0).max().unwrap();
                let h = t.iter().map(|p| p.1).max().unwrap();
                (x + w / 2, y + h / 2)
            }
            Order::Build { kind, x, y, .. } => {
                let s = stats(kind, 0).size;
                (x + (s - 1) / 2, y + (s - 1) / 2)
            }
            _ => panic!(),
        };
        g.cam = (tx * TILE - FB_W / 2, ty * TILE - VIEW_H / 2);
        let (sx, sy) = (tx * TILE + 4 - g.cam.0, ty * TILE + 4 - g.cam.1 + TOP);
        click(g, sx, sy);
    }

    #[test]
    fn the_guided_minute_plays_through_with_the_mouse() {
        for f in 0..7 {
            let mut g = Game::new(5);
            g.picks = [f, (f + 3) % 7];
            g.start();
            let fac = g.world.faction(0);
            assert_eq!(g.lesson, Lesson::Tap);
            click_btn(&mut g, Btn::Piece(Kind::Tap, fac));
            let o = g.suggestion().expect("a Tap to suggest");
            click_order(&mut g, &o);
            assert_eq!(g.lesson, Lesson::EndTurn, "{fac:?}");
            click_btn(&mut g, Btn::End);
            assert_eq!(g.screen, Screen::Fight);
            for _ in 0..ROUND_TICKS + 2 {
                g.frame();
            }
            assert_eq!(g.screen, Screen::Plan);
            assert_eq!(g.lesson, Lesson::Bridge);
            // Bridge until an islet joins, ending turns when the rack runs out.
            for _ in 0..30 {
                if g.lesson != Lesson::Bridge {
                    break;
                }
                match g.suggestion() {
                    Some(o) => {
                        g.tool = match o {
                            Order::Bridge { slot, rot, .. } => Tool::Bridge { slot, rot },
                            _ => unreachable!(),
                        };
                        click_order(&mut g, &o);
                    }
                    None => {
                        click_btn(&mut g, Btn::End);
                        for _ in 0..ROUND_TICKS + 2 {
                            g.frame();
                        }
                    }
                }
            }
            assert_eq!(g.lesson, Lesson::Gun, "{fac:?}: {:?}", g.msg);
            let gun = lesson_gun(fac);
            click_btn(&mut g, Btn::Piece(gun, fac));
            // Anywhere legal will do: find a spot the bot would pick for this gun.
            let mut v = g.preview.clone();
            let spot = (0..MAP_H).flat_map(|y| (0..MAP_W).map(move |x| (x, y))).find(|&(x, y)| {
                let o = Order::Build { kind: gun, look: fac, x, y, facing: 1, anchor: None };
                check(&v, 0, &o).is_ok()
            });
            let (x, y) = spot.expect("somewhere to build a gun");
            let o = Order::Build { kind: gun, look: fac, x, y, facing: 1, anchor: None };
            if let Tool::Build { facing, .. } = &mut g.tool {
                *facing = 1;
            }
            click_order(&mut g, &o);
            v = g.preview.clone();
            let _ = v;
            assert_eq!(g.lesson, Lesson::EndTurn2, "{fac:?}: {:?}", g.msg);
            click_btn(&mut g, Btn::End);
            assert_eq!(g.lesson, Lesson::Goal);
            for _ in 0..200 {
                g.frame();
            }
            assert_eq!(g.lesson, Lesson::Reach);
        }
    }

    #[test]
    fn keys_alone_can_start_and_end_a_turn() {
        let mut g = Game::new(3);
        g.guide = false;
        g.push(In::Char(' '));
        assert_eq!(g.screen, Screen::Plan);
        g.push(In::Char('1'));
        assert!(matches!(g.tool, Tool::Bridge { slot: 0, .. }));
        g.push(In::Char('q'));
        assert!(matches!(g.tool, Tool::Bridge { rot: 1, .. }));
        g.push(In::Key(3, false));
        assert_eq!(g.tool, Tool::None);
        // E picks the first card, the faction's Source; T the third; F the Tap.
        let f = g.world.faction(0);
        g.push(In::Char('e'));
        assert!(matches!(g.tool, Tool::Build { kind, .. } if kind == f.roster()[0]));
        g.push(In::Char('t'));
        assert!(matches!(g.tool, Tool::Build { kind, .. } if kind == f.roster()[2]));
        g.push(In::Char('f'));
        assert!(matches!(g.tool, Tool::Build { kind: Kind::Tap, .. }));
        g.push(In::Char('f'));
        assert_eq!(g.tool, Tool::None);
        g.push(In::Char(' '));
        assert_eq!(g.screen, Screen::Fight);
    }

    #[test]
    fn feedback_goes_to_the_outbox() {
        let mut g = Game::new(3);
        g.push(In::Key(16, false));
        g.push(In::Char('n'));
        for c in "too \"slow\"".chars() {
            g.push(In::Char(c));
        }
        g.push(In::Key(2, false));
        assert_eq!(g.outbox.len(), 1);
        assert!(g.outbox[0].contains("\\\"slow\\\""));
    }
}
