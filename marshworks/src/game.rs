//! The game around the town: the camera, the magistrate's tools (build, select, set what a
//! workshop makes, purses, hiring, what the market sells), the guided first minute, and drawing
//! all of it into the 480 x 360 indexed frame. Text is kept to numbers and the odd hover name;
//! everything else is icons, bubbles and animation.

use crate::art::*;
use crate::campaign;
use crate::defs::*;
use crate::econ::{self, Item};
use crate::fb::{Fb, FB_H, FB_W};
use crate::map::{idx, inside, Ter, MH, MW};
use crate::sim::{self, Board, JobKind, Req};
use crate::sprites::{self, Icon, Pose, TILE};
use crate::world::*;
use std::collections::VecDeque;

pub const TOP: i32 = 13;
pub const PANEL: i32 = 50;
pub const VIEW_H: i32 = FB_H - TOP - PANEL;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum In {
    Move(i32, i32),
    Down(u8, i32, i32),
    Up(u8, i32, i32),
    /// 1 Tab, 2 Enter, 3 Esc, 4 Backspace, 5-8 arrows (up down left right), 9 F2, 10 F3 ... 16 F9,
    /// 17 Home, 18-21 WASD held down, 22-25 WASD released
    Key(u8, bool),
    Char(char),
    Wheel(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Play,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    None,
    Site(usize),
    Folk(u32),
    Good(i32, i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Look,
    Build(usize),
    Demolish,
}

pub const TABS: [(&str, &[&str]); 8] = [
    ("town", &["hut", "house", "courtyard", "granary", "market", "teahouse", "bin", "watchtower"]),
    ("land", &["paddy", "field", "fibre_field", "grove", "woodlot", "beehives"]),
    ("wood", &["workbench", "builders_bench", "mason_bench", "sawpit", "carpenter", "wagonwright", "weavers_hut", "lime_pit"]),
    ("cloth", &["spinnery", "loom_house", "hemp_house", "silk_house", "cake_press", "indigo_house", "dye_kitchen", "dye_house"]),
    ("food", &["threshing_floor", "mill", "water_mill", "oil_press", "sugar_house", "salt_pans", "boiling_house", "apothecary"]),
    ("fire", &["kiln", "charcoal_mound", "tile_kiln", "pottery", "painters_studio", "smelter", "smithy", "foundry"]),
    ("works", &["temple", "statue_plinth", "mirror_hall", "palace_gate", "court_barge", "treasury", "porcelain_tower"]),
    ("ways", &["road", "bridge", "dike"]),
];

/// A clickable rectangle drawn this frame.
#[derive(Clone, Copy, Debug)]
struct Btn {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    act: Act,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Tab(usize),
    Pick(usize),
    Demolish,
    Pause,
    Speed(u8),
    Recipe(u16),
    Auto,
    Crop(u16),
    Sell(u16),
    Purse,
    Hire(usize),
    Remove,
    Close,
    Minimap,
    Feedback(u8),
    Start,
    Restart,
    Scan,
    Folk(u32),
    Site(usize),
    Tribute,
    Goto(i32, i32),
    Works,
    Buy(u16),
}

/// The commissions from the Court (see `campaign.rs`) and the cards that tell their story.
pub struct Tut {
    pub chapter: usize,
    pub card: Option<Card>,
    pub t: u32,
    pub done: bool,
    /// Seasons in debt when last warned.
    pub warned: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    /// The decree that opens the game, page by page.
    Intro(u8),
    /// A chapter begins (after the one before is complete).
    Chapter,
    /// The Court warns of debt: the number of seasons in debt so far.
    Debt(u32),
}

pub struct Game {
    pub w: World,
    pub b: Board,
    pub fb: Fb,
    pub screen: Screen,
    pub seed: u64,
    cam: (i32, i32),
    mouse: (i32, i32),
    down: [bool; 3],
    drag_from: Option<(i32, i32)>,
    held: [bool; 4],
    pub speed: u8,
    pub paused: bool,
    pub mode: Mode,
    pub sel: Sel,
    tab: Option<usize>,
    pub scan: bool,
    out: Vec<u8>,
    cur: Vec<u8>,
    pub sfx: u32,
    pub outbox: Vec<String>,
    pub tut: Tut,
    frame: u32,
    terrain: Vec<u8>,
    terrain_key: u64,
    inbox: VecDeque<In>,
    btns: Vec<Btn>,
    feedback: Option<(u8, String)>,
    sprite_cache: std::collections::HashMap<(u16, u64), Sprite>,
    bcache: std::collections::HashMap<(usize, u32, bool), Sprite>,
    news_seen: usize,
    toast: Option<(News, u32)>,
    market_page: usize,
    last_paint: Option<(i32, i32)>,
    tip: Option<String>,
    show_works: bool,
    star_x: i32,
    hots: Vec<(i32, i32, i32, i32, String)>,
    pub labels: bool,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let w = World::new(seed);
        let (sx, sy) = w.land.start;
        let mut g = Game {
            w,
            b: Board::default(),
            fb: Fb::default(),
            screen: Screen::Title,
            seed,
            cam: (sx * TILE - FB_W / 2, sy * TILE - VIEW_H / 2),
            mouse: (FB_W / 2, FB_H / 2),
            down: [false; 3],
            drag_from: None,
            held: [false; 4],
            speed: 1,
            paused: false,
            mode: Mode::Look,
            sel: Sel::None,
            tab: None,
            scan: true,
            out: Vec::new(),
            cur: Vec::new(),
            sfx: 0,
            outbox: Vec::new(),
            tut: Tut { chapter: 0, card: None, t: 0, done: false, warned: 0 },
            frame: 0,
            terrain: vec![0; (MW * TILE * MH * TILE) as usize],
            terrain_key: u64::MAX,
            inbox: VecDeque::new(),
            btns: Vec::new(),
            feedback: None,
            sprite_cache: Default::default(),
            bcache: Default::default(),
            news_seen: 0,
            toast: None,
            market_page: 0,
            last_paint: None,
            tip: None,
            show_works: false,
            star_x: 150,
            hots: Vec::new(),
            labels: true,
        };
        g.clamp_cam();
        g
    }

    pub fn push(&mut self, i: In) {
        self.inbox.push_back(i);
    }

    pub fn pause(&mut self) {
        if self.screen == Screen::Play {
            self.paused = true;
        }
    }

    pub fn wants_music(&self) -> bool {
        self.screen != Screen::Title || self.frame > 0
    }

    pub fn typing(&self) -> bool {
        self.feedback.as_ref().map_or(false, |(k, _)| *k == 3)
    }

    fn clamp_cam(&mut self) {
        self.cam.0 = self.cam.0.clamp(0, MW * TILE - FB_W);
        self.cam.1 = self.cam.1.clamp(0, MH * TILE - VIEW_H);
    }

    /// The tile under a screen pixel, if it's over the map.
    fn tile_at(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if y < TOP || y >= TOP + VIEW_H {
            return None;
        }
        let (tx, ty) = ((x + self.cam.0).div_euclid(TILE), (y - TOP + self.cam.1).div_euclid(TILE));
        inside(tx, ty).then_some((tx, ty))
    }

    pub fn centre(&mut self, tx: i32, ty: i32) {
        self.centre_on(tx, ty);
    }

    fn centre_on(&mut self, tx: i32, ty: i32) {
        self.cam = (tx * TILE - FB_W / 2, ty * TILE - VIEW_H / 2);
        self.clamp_cam();
    }

    // ---- the frame ---------------------------------------------------------------------------

    pub fn frame(&mut self) {
        self.frame += 1;
        while let Some(i) = self.inbox.pop_front() {
            let click = matches!(i, In::Down(..));
            self.input(i);
            // a click can change the buttons: redraw them before the next one
            if click && !self.inbox.is_empty() {
                self.draw();
            }
        }
        if self.screen == Screen::Play {
            // scrolling: held keys, or the pointer at an edge
            let sp = 6;
            let (mx, my) = self.mouse;
            let mut dx = 0;
            let mut dy = 0;
            if self.held[0] {
                dy -= sp;
            }
            if self.held[2] {
                dy += sp;
            }
            if self.held[1] {
                dx -= sp;
            }
            if self.held[3] {
                dx += sp;
            }
            if self.feedback.is_none() && my >= TOP && my < TOP + VIEW_H {
                if mx <= 1 {
                    dx -= sp;
                }
                if mx >= FB_W - 2 {
                    dx += sp;
                }
            }
            if my >= TOP && my <= TOP + 1 {
                dy -= sp;
            }
            self.cam.0 += dx;
            self.cam.1 += dy;
            self.clamp_cam();
            if !self.paused && self.feedback.is_none() && self.tut.card.is_none() {
                let n = match self.speed {
                    1 => 1,
                    2 => 2,
                    3 => 4,
                    _ => 8,
                };
                for _ in 0..n {
                    sim::tick(&mut self.w, &mut self.b);
                    if self.w.won || self.w.lost {
                        break;
                    }
                }
                self.tutorial();
            }
            self.sfx |= std::mem::take(&mut self.w.sfx);
            if (self.w.won || self.w.lost) && self.screen == Screen::Play {
                self.screen = Screen::End;
            }
            // news toast
            if self.w.news.len() > self.news_seen || self.news_seen > self.w.news.len() {
                if let Some(n) = self.w.news.last() {
                    self.toast = Some((n.clone(), 90));
                }
                self.news_seen = self.w.news.len();
            }
            if let Some((_, t)) = &mut self.toast {
                *t = t.saturating_sub(1);
                if *t == 0 {
                    self.toast = None;
                }
            }
        }
        self.draw();
    }

    // ---- input --------------------------------------------------------------------------------

    fn input(&mut self, i: In) {
        match i {
            In::Move(x, y) => {
                self.mouse = (x, y);
                if self.down[0] && self.screen == Screen::Play {
                    if let Mode::Build(d) = self.mode {
                        if SITES[d].w == 1 && SITES[d].h == 1 {
                            if let Some(t) = self.tile_at(x, y) {
                                self.paint_line(d, t);
                            }
                        }
                    }
                }
                if self.down[2] {
                    if let Some((ax, ay)) = self.drag_from {
                        self.cam.0 -= x - ax;
                        self.cam.1 -= y - ay;
                        self.clamp_cam();
                        self.drag_from = Some((x, y));
                    }
                }
            }
            In::Down(b, x, y) => {
                self.mouse = (x, y);
                self.down[b as usize] = true;
                if b == 2 {
                    self.drag_from = Some((x, y));
                }
                self.click(b, x, y);
            }
            In::Up(b, x, y) => {
                self.mouse = (x, y);
                self.down[b as usize] = false;
                if b == 2 {
                    self.drag_from = None;
                }
                self.last_paint = None;
            }
            In::Wheel(d) => {
                if self.screen == Screen::Play {
                    self.cam.1 += d.signum() * 24;
                    self.clamp_cam();
                }
            }
            In::Key(k, shift) => self.key(k, shift),
            In::Char(c) => self.char(c),
        }
    }

    fn key(&mut self, k: u8, _shift: bool) {
        if let Some((kind, text)) = &mut self.feedback {
            if *kind == 3 {
                match k {
                    2 => {
                        let t = text.clone();
                        self.send_feedback("note", &t);
                        self.feedback = None;
                    }
                    3 => self.feedback = None,
                    4 => {
                        text.pop();
                    }
                    _ => {}
                }
                return;
            }
            if k == 3 || k == 16 {
                self.feedback = None;
            }
            return;
        }
        match k {
            9 => self.scan = !self.scan,
            16 => self.feedback = Some((0, String::new())),
            18..=21 => self.held[(k - 18) as usize] = true,
            22..=25 => self.held[(k - 22) as usize] = false,
            _ => {}
        }
        if self.screen != Screen::Play {
            if k == 2 {
                self.start();
            }
            return;
        }
        if self.tut.card.is_some() {
            if k == 2 || k == 3 {
                self.next_card();
            }
            return;
        }
        match k {
            1 => {
                // next folk
                let ids: Vec<u32> = self.w.folk.iter().filter(|f| !f.gone).map(|f| f.id).collect();
                if !ids.is_empty() {
                    let cur = if let Sel::Folk(id) = self.sel { ids.iter().position(|x| *x == id).map_or(0, |p| (p + 1) % ids.len()) } else { 0 };
                    self.sel = Sel::Folk(ids[cur]);
                    if let Some(f) = self.w.folk.iter().find(|f| f.id == ids[cur]) {
                        let (x, y) = (f.x, f.y);
                        self.centre_on(x, y);
                    }
                }
            }
            3 => {
                if self.mode != Mode::Look {
                    self.mode = Mode::Look;
                } else if self.sel != Sel::None {
                    self.sel = Sel::None;
                } else {
                    self.tab = None;
                }
            }
            5 => self.cam.1 -= 24,
            6 => self.cam.1 += 24,
            7 => self.cam.0 -= 24,
            8 => self.cam.0 += 24,
            10 => self.speed = self.speed % 4 + 1,
            17 => {
                let (x, y) = self.w.land.start;
                self.centre_on(x, y);
            }
            _ => {}
        }
        self.clamp_cam();
    }

    fn char(&mut self, c: char) {
        if let Some((kind, text)) = &mut self.feedback {
            match kind {
                3 => {
                    if text.len() < 200 && (c.is_ascii_graphic() || c == ' ') {
                        text.push(c);
                    }
                }
                _ => match c.to_ascii_lowercase() {
                    'k' => {
                        self.send_feedback("keep", "");
                        self.feedback = None;
                    }
                    'c' => {
                        self.send_feedback("change", "");
                        self.feedback = Some((3, String::new()));
                    }
                    'd' => {
                        self.send_feedback("drop", "");
                        self.feedback = None;
                    }
                    'n' => self.feedback = Some((3, String::new())),
                    _ => {}
                },
            }
            return;
        }
        if self.screen != Screen::Play {
            if c == ' ' {
                self.start();
            }
            return;
        }
        if self.tut.card.is_some() {
            if c == ' ' {
                self.next_card();
            }
            return;
        }
        match c.to_ascii_lowercase() {
            ' ' | 'p' => self.paused = !self.paused,
            '1' => self.speed = 1,
            '2' => self.speed = 2,
            '3' => self.speed = 3,
            '4' => self.speed = 4,
            'b' => self.tab = Some(self.tab.map_or(0, |t| (t + 1) % TABS.len())),
            'x' => self.mode = Mode::Demolish,
            'l' => self.labels = !self.labels,
            _ => {}
        }
    }

    fn send_feedback(&mut self, kind: &str, text: &str) {
        let esc: String = text.chars().map(|c| if c == '"' || c == '\\' { '\'' } else { c }).collect();
        self.outbox.push(format!(
            "{{\"kind\":\"{kind}\",\"text\":\"{esc}\",\"game\":\"marshworks\",\"day\":{},\"renown\":{},\"folk\":{},\"works\":{}}}",
            self.w.day(),
            self.w.renown,
            self.w.folk.iter().filter(|f| !f.gone).count(),
            self.w.works_done()
        ));
    }

    fn start(&mut self) {
        if self.screen == Screen::End {
            let seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *self = Game::new(seed);
        }
        self.screen = Screen::Play;
        self.sfx |= sfx::CLICK;
        if self.tut.chapter == 0 && !self.tut.done {
            self.tut.card = Some(Card::Intro(0));
        }
    }

    fn click(&mut self, b: u8, x: i32, y: i32) {
        if self.feedback.is_some() {
            // feedback buttons are drawn as Act::Feedback
            for btn in self.btns.clone() {
                if x >= btn.x && y >= btn.y && x < btn.x + btn.w && y < btn.y + btn.h {
                    if let Act::Feedback(k) = btn.act {
                        match k {
                            0 => {
                                self.send_feedback("keep", "");
                                self.feedback = None;
                            }
                            1 => {
                                self.send_feedback("change", "");
                                self.feedback = Some((3, String::new()));
                            }
                            2 => {
                                self.send_feedback("drop", "");
                                self.feedback = None;
                            }
                            _ => self.feedback = Some((3, String::new())),
                        }
                    }
                }
            }
            return;
        }
        if self.screen != Screen::Play {
            if b == 0 {
                self.start();
            }
            return;
        }
        if self.tut.card.is_some() {
            self.next_card();
            return;
        }
        if b == 2 {
            if self.mode != Mode::Look {
                self.mode = Mode::Look;
            } else {
                self.sel = Sel::None;
            }
            return;
        }
        // buttons first
        for btn in self.btns.clone().iter().rev() {
            if x >= btn.x && y >= btn.y && x < btn.x + btn.w && y < btn.y + btn.h {
                self.act(btn.act);
                self.sfx |= sfx::CLICK;
                return;
            }
        }
        let Some((tx, ty)) = self.tile_at(x, y) else { return };
        match self.mode {
            Mode::Build(d) => {
                let (ox, oy) = self.plan_origin(d, tx, ty);
                self.try_place(d, ox, oy);
            }
            Mode::Demolish => {
                if let Some(si) = self.w.site_of(tx, ty) {
                    if self.w.sites[si].d().kind != SiteKind::Hall {
                        self.w.remove_site(si);
                        self.sfx |= sfx::BUILT;
                        if self.sel == Sel::Site(si) {
                            self.sel = Sel::None;
                        }
                    }
                } else if self.w.road[idx(tx, ty)] || self.w.dike[idx(tx, ty)] || self.w.bridge[idx(tx, ty)] {
                    let i = idx(tx, ty);
                    self.w.road[i] = false;
                    self.w.dike[i] = false;
                    self.w.bridge[i] = false;
                    self.terrain_key = u64::MAX;
                }
            }
            Mode::Look => {
                // folk first (they stand over things), then goods, then sites
                let px = (x + self.cam.0, y - TOP + self.cam.1);
                let hit = self.w.folk.iter().filter(|f| !f.gone).find(|f| {
                    let (fx, fy) = self.folk_px(f);
                    px.0 >= fx && px.0 < fx + 12 && px.1 >= fy - 14 && px.1 < fy + 1
                });
                if let Some(f) = hit {
                    self.sel = Sel::Folk(f.id);
                } else if self.w.item(tx, ty).is_some() {
                    self.sel = Sel::Good(tx, ty);
                } else if let Some(si) = self.w.site_of(tx, ty) {
                    self.sel = Sel::Site(si);
                    self.market_page = 0;
                } else {
                    self.sel = Sel::None;
                }
            }
        }
    }

    fn plan_origin(&self, d: usize, tx: i32, ty: i32) -> (i32, i32) {
        let sd = &SITES[d];
        (tx - (sd.w - 1) / 2, ty - (sd.h - 1) / 2)
    }

    fn try_place(&mut self, d: usize, x: i32, y: i32) -> bool {
        let cost = SITES[d].renown as i64;
        if self.w.renown < cost || !self.w.can_place(d, x, y) {
            self.sfx |= sfx::CANT;
            return false;
        }
        self.w.renown -= cost;
        let si = self.w.add_site(d, x, y, false);
        self.sfx |= sfx::BUILT;
        if !(SITES[d].w == 1 && SITES[d].h == 1) {
            self.mode = Mode::Look;
            self.sel = Sel::Site(si);
        }
        true
    }

    fn paint_line(&mut self, d: usize, t: (i32, i32)) {
        if self.last_paint == Some(t) {
            return;
        }
        let from = self.last_paint.unwrap_or(t);
        self.last_paint = Some(t);
        // every tile between the last sample and this one, so fast strokes leave no gaps
        let (mut x, mut y) = from;
        loop {
            if self.w.can_place(d, x, y) && self.w.renown >= SITES[d].renown as i64 {
                self.w.renown -= SITES[d].renown as i64;
                self.w.add_site(d, x, y, false);
            }
            if (x, y) == t {
                break;
            }
            if x != t.0 {
                x += (t.0 - x).signum();
            } else {
                y += (t.1 - y).signum();
            }
        }
    }

    fn act(&mut self, a: Act) {
        match a {
            Act::Tab(t) if !self.tab_open(t) => {
                self.sfx |= sfx::CANT;
            }
            Act::Tab(t) => {
                self.tab = if self.tab == Some(t) { None } else { Some(t) };
                self.mode = Mode::Look;
                self.sel = Sel::None;
            }
            Act::Pick(d) => {
                self.mode = Mode::Build(d);
                self.sel = Sel::None;
            }
            Act::Demolish => self.mode = Mode::Demolish,
            Act::Pause => self.paused = !self.paused,
            Act::Speed(s) => {
                self.speed = s;
                self.paused = false;
            }
            Act::Recipe(g) => {
                if let Sel::Site(si) = self.sel {
                    let s = &mut self.w.sites[si];
                    if s.pin == Some(g) {
                        // another six on the order
                        s.order_left += 6;
                    } else {
                        s.pin = Some(g);
                        s.order_left = 6;
                        if s.current != Some(g) && s.hopper.iter().all(|h| h.is_none()) && s.job.is_none() {
                            s.current = Some(g);
                            s.hopper = vec![None; GOODS[g as usize].ins.len()];
                        }
                    }
                }
            }
            Act::Auto => {
                if let Sel::Site(si) = self.sel {
                    self.w.sites[si].pin = None;
                    self.w.sites[si].crop_pin = false;
                }
            }
            Act::Crop(g) => {
                if let Sel::Site(si) = self.sel {
                    let s = &mut self.w.sites[si];
                    if s.crop != g {
                        s.crop = g;
                        for p in s.plants.iter_mut() {
                            p.growth = 0;
                        }
                    }
                    s.crop_pin = true;
                }
            }
            Act::Sell(g) => {
                if let Sel::Site(si) = self.sel {
                    let s = &mut self.w.sites[si];
                    if let Some(k) = s.sell.iter().position(|x| *x == g) {
                        s.sell.remove(k);
                    } else {
                        s.sell.push(g);
                    }
                }
            }
            Act::Purse => {
                if let Sel::Site(si) = self.sel {
                    if self.w.renown >= 20 {
                        self.w.renown -= 20;
                        self.w.sites[si].purse += 20;
                    } else {
                        self.sfx |= sfx::CANT;
                    }
                }
            }
            Act::Hire(i) => {
                if self.w.hire(i) {
                    self.sel = Sel::Folk(self.w.folk.last().unwrap().id);
                }
            }
            Act::Remove => {
                if let Sel::Site(si) = self.sel {
                    if self.w.sites[si].d().kind != SiteKind::Hall {
                        self.w.remove_site(si);
                        self.sel = Sel::None;
                    }
                }
            }
            Act::Close => {
                self.sel = Sel::None;
                self.mode = Mode::Look;
            }
            Act::Minimap => {}
            Act::Feedback(_) => {}
            Act::Start => self.start(),
            Act::Restart => {
                let seed = self.seed.wrapping_add(1);
                *self = Game::new(seed);
                self.screen = Screen::Play;
            }
            Act::Scan => self.scan = !self.scan,
            Act::Folk(id) => {
                self.sel = Sel::Folk(id);
                if let Some(f) = self.w.folk.iter().find(|f| f.id == id) {
                    let (x, y) = (f.x, f.y);
                    self.centre_on(x, y);
                }
            }
            Act::Site(si) => {
                self.sel = Sel::Site(si);
                let s = &self.w.sites[si];
                let (x, y) = (s.x, s.y);
                self.centre_on(x, y);
            }
            Act::Tribute => {
                if let Some(h) = self.w.hall() {
                    self.sel = Sel::Site(h);
                }
            }
            Act::Goto(x, y) => self.centre_on(x, y),
            Act::Buy(g) => {
                self.w.peddle(g);
            }
            Act::Works => {
                self.show_works = !self.show_works;
                self.sel = Sel::None;
                self.tab = None;
            }
        }
    }

    // ---- the commissions ---------------------------------------------------------------------

    pub fn tab_open(&self, t: usize) -> bool {
        campaign::OPEN_AT_START.contains(&t) || campaign::CHAPTERS.iter().take(self.tut.chapter + 1).any(|c| c.opens.contains(&t))
    }

    fn next_card(&mut self) {
        self.sfx |= sfx::CLICK;
        self.tut.card = match self.tut.card {
            Some(Card::Intro(p)) if p < 2 => Some(Card::Intro(p + 1)),
            Some(Card::Intro(_)) => Some(Card::Chapter),
            _ => None,
        };
    }

    fn tutorial(&mut self) {
        // the Court's warnings about debt come whatever the chapter
        if self.w.debt_seasons != self.tut.warned {
            if self.w.debt_seasons > self.tut.warned && self.tut.card.is_none() {
                self.tut.card = Some(Card::Debt(self.w.debt_seasons));
                self.sfx |= sfx::CANT;
            }
            self.tut.warned = self.w.debt_seasons;
        }
        if self.tut.done {
            return;
        }
        self.tut.t += 1;
        let ch = &campaign::CHAPTERS[self.tut.chapter];
        if ch.goals.iter().all(|g| campaign::done(&self.w, *g)) {
            if self.tut.chapter + 1 >= campaign::CHAPTERS.len() {
                self.tut.done = true;
                return;
            }
            let reward = ch.reward;
            self.w.renown += reward;
            self.w.earned_total += reward;
            self.tut.chapter += 1;
            self.tut.t = 0;
            self.tut.card = Some(Card::Chapter);
            self.sfx |= sfx::GREAT;
        }
    }

    // ---- drawing --------------------------------------------------------------------------------

    pub fn folk_px(&self, f: &Folk) -> (i32, i32) {
        let total = f.anim_total.max(1) as i32;
        let done = total - f.anim as i32;
        let x = f.fx * TILE + (f.x - f.fx) * TILE * done / total;
        let y = f.fy * TILE + (f.y - f.fy) * TILE * done / total;
        (x, y + TILE - 1)
    }

    fn icon_of(&mut self, it: &Item) -> Sprite {
        let mut h: u64 = 0;
        for t in &it.carried {
            h = h.wrapping_mul(1_000_003).wrapping_add(*t as u64 + 1);
        }
        self.sprite_cache.entry((it.g, h)).or_insert_with(|| sprites::good_icon(it.g, &it.carried)).clone()
    }

    fn good_sprite(&mut self, g: u16) -> Sprite {
        self.sprite_cache.entry((g, 0)).or_insert_with(|| sprites::good_icon(g, &[])).clone()
    }

    fn bld(&mut self, def: usize, lit: bool) -> Sprite {
        let fr = (self.frame / 4) % 4;
        self.bcache.entry((def, fr, lit)).or_insert_with(|| sprites::building(def, fr, lit)).clone()
    }

    /// A rectangle that names itself when the pointer is over it.
    fn hot(&mut self, x: i32, y: i32, w: i32, h: i32, text: impl Into<String>) {
        self.hots.push((x, y, w, h, text.into()));
    }

    pub fn draw(&mut self) {
        self.btns.clear();
        self.hots.clear();
        self.tip = None;
        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::Play => {
                self.draw_map();
                self.draw_top();
                self.draw_panel();
                self.draw_hints();
                self.draw_card();
            }
            Screen::End => {
                self.draw_map();
                self.draw_end();
            }
        }
        if self.screen == Screen::Play {
            if self.tip.is_none() {
                let (mx, my) = self.mouse;
                self.tip = self.hots.iter().rev().find(|(x, y, w, h, _)| mx >= *x && my >= *y && mx < x + w && my < y + h).map(|h| h.4.clone());
            }
            if self.tip.is_none() && self.mode == Mode::Look {
                self.tip = self.map_tip();
            }
            if let Mode::Build(d) = self.mode {
                if let Some((tx, ty)) = self.tile_at(self.mouse.0, self.mouse.1) {
                    let (ox, oy) = self.plan_origin(d, tx, ty);
                    let why = if self.w.renown < SITES[d].renown as i64 { Some("NOT ENOUGH RENOWN") } else { self.w.place_reason(d, ox, oy) };
                    self.tip = why.map(|w| w.to_string());
                }
            }
            if let Some(t) = self.tip.clone() {
                let t: String = t.to_uppercase().chars().take(78).collect();
                let w = Fb::text_width(&t, 1) + 6;
                let x = (self.mouse.0 + 10).min(FB_W - w - 1).max(0);
                let y = if self.mouse.1 >= FB_H - PANEL { FB_H - PANEL - 13 } else { (self.mouse.1 - 14).max(TOP + 1) };
                self.fb.rect(x, y, w, 11, PANEL0);
                self.fb.frame(x, y, w, 11, TRIM);
                self.fb.text(&t, x + 3, y + 2, TEXT, 1);
            }
        }
        if let Some(fbk) = self.feedback.clone() {
            self.draw_feedback(&fbk);
        }
    }

    /// The name of whatever is under the pointer on the map.
    fn map_tip(&self) -> Option<String> {
        let (tx, ty) = self.tile_at(self.mouse.0, self.mouse.1)?;
        let px = (self.mouse.0 + self.cam.0, self.mouse.1 - TOP + self.cam.1);
        if let Some(f) = self.w.folk.iter().filter(|f| !f.gone).find(|f| {
            let (fx, fy) = self.folk_px(f);
            px.0 >= fx && px.0 < fx + 12 && px.1 >= fy - 14 && px.1 < fy + 1
        }) {
            let mood = match f.bubble {
                Bubble::Hungry => " - HUNGRY".to_string(),
                Bubble::Homeless => " - NO BED".to_string(),
                Bubble::Stuck => " - STUCK".to_string(),
                Bubble::Leaving => " - LEAVING".to_string(),
                Bubble::Wants(g) | Bubble::Tool(g) if g != NO_GOOD => format!(" - WANTS {}", GOODS[g as usize].name),
                _ if f.hungry_days > 0 => " - HUNGRY".to_string(),
                _ => format!(" - {}", self.doing(f)),
            };
            return Some(format!("{} {}{}", f.name, kind_def(f.kind).name, mood));
        }
        if let Some(it) = self.w.item(tx, ty) {
            return Some(it.def().name.to_string());
        }
        if let Some(si) = self.w.site_of(tx, ty) {
            let s = &self.w.sites[si];
            let waiting = if s.waiting != NO_GOOD && (!s.built || s.current.is_none() || self.b.blocked.iter().any(|(_, bs)| *bs == si)) {
                format!(" - WAITS FOR {}", good_and_source(s.waiting))
            } else if let Some(g) = s.current {
                format!(" - MAKING {}", GOODS[g as usize].name)
            } else {
                String::new()
            };
            return Some(format!("{}{}", s.d().label, waiting));
        }
        if let Some(wi) = self.w.wild_of(tx, ty) {
            return Some(GOODS[self.w.land.wilds[wi].g as usize].name.to_string());
        }
        None
    }

    fn rebuild_terrain(&mut self) {
        let key = self.w.road.iter().enumerate().filter(|(_, r)| **r).map(|(i, _)| i as u64).sum::<u64>()
            ^ self.w.bridge.iter().enumerate().filter(|(_, r)| **r).map(|(i, _)| (i as u64) << 20).sum::<u64>()
            ^ self.w.dike.iter().enumerate().filter(|(_, r)| **r).map(|(i, _)| (i as u64) << 40).sum::<u64>();
        if key == self.terrain_key {
            return;
        }
        self.terrain_key = key;
        let pw = MW * TILE;
        let h = |x: i32, y: i32, s: u32| -> u32 {
            let mut v = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ s.wrapping_mul(2246822519);
            v = (v ^ (v >> 13)).wrapping_mul(1274126177);
            v ^ (v >> 16)
        };
        for ty in 0..MH {
            for tx in 0..MW {
                let i = idx(tx, ty);
                let t = self.w.land.ter[i];
                for py in 0..TILE {
                    for px in 0..TILE {
                        let (gx, gy) = (tx * TILE + px, ty * TILE + py);
                        let r = h(gx, gy, 7) % 100;
                        let c = match t {
                            Ter::Grass | Ter::Meadow => {
                                // soft patches of two greens, with a sparse grain of tufts and flecks
                                // organic blobs of the lighter green, dithered at their edges
                                let n = crate::map::noise(self.seed ^ 77, gx, gy, 9);
                                let base = if n > 0.62 || (n > 0.58 && (gx + gy) % 2 == 0) { GRASS2 } else if n < 0.22 || (n < 0.26 && (gx + gy) % 2 == 0) { GRASS0 } else { GRASS1 };
                                if r < 2 { GRASS3 } else if r < 5 { GRASS0 } else if t == Ter::Meadow && r < 7 { if r % 2 == 0 { BLOOMY } else { BLOOMW } } else { base }
                            }
                            Ter::Marsh => {
                                let n = crate::map::noise(self.seed ^ 78, gx, gy, 7);
                                if r < 6 { REED0 } else if r < 9 { MARSH2 } else if n > 0.6 || (n > 0.55 && (gx + gy) % 2 == 0) { MARSH0 } else { MARSH1 }
                            }
                            Ter::Mud => if r < 6 { MUD2 } else if h(gx / 3, gy / 2, 13) % 3 == 0 { MUD0 } else { MUD1 },
                            Ter::Sand => if r < 5 { SAND2 } else if r < 8 { SAND0 } else { SAND1 },
                            Ter::Hill => {
                                let n = crate::map::noise(self.seed ^ 79, gx, gy, 6);
                                if r < 4 { ROCK3 } else if r < 8 { ROCK0 } else if n > 0.6 || (n > 0.55 && (gx + gy) % 2 == 0) { ROCK2 } else { ROCK1 }
                            }
                            Ter::Shallow => if r < 5 { GLINT0 } else if r < 50 { WATER2 } else { WATER1 },
                            Ter::Water => if r < 3 { GLINT1 } else if r < 6 { GLINT0 } else if r < 60 { WATER1 } else { WATER0 },
                            Ter::Deep => if r < 2 { GLINT2 } else if r < 40 { WATER0 } else { DEEP },
                        };
                        let mut c = c;
                        // grass tufts and pebbles in a regular 1-px grain
                        if matches!(t, Ter::Grass | Ter::Meadow) && h(gx / 4, gy / 4, 3) % 17 == 0 && (gx % 4 == 1) && (gy % 4 < 2) {
                            c = GRASS0;
                        }
                        if self.w.road[i] {
                            let edge = px == 0 || py == 0 || px == TILE - 1 || py == TILE - 1;
                            let joint = (px + if (py / 4) % 2 == 0 { 0 } else { 3 }) % 6 == 0 || py % 4 == 0;
                            c = if edge && r < 40 { ROAD0 } else if joint { ROAD0 } else if r < 30 { ROAD2 } else { ROAD1 };
                        }
                        if self.w.bridge[i] {
                            c = if py % 3 == 0 { WOOD0 } else if px == 0 || px == TILE - 1 { WOOD1 } else if r < 40 { WOOD3 } else { WOOD2 };
                        }
                        if self.w.dike[i] {
                            let joint = (px + if (py / 4) % 2 == 0 { 0 } else { 3 }) % 6 == 0 || py % 4 == 0;
                            c = if py >= TILE - 2 { ROCK0 } else if joint { ROCK1 } else if r < 40 { ROCK3 } else { ROCK2 };
                        }
                        self.terrain[(gy * pw + gx) as usize] = c;
                    }
                }
                // shorelines: a lighter lip where land meets water
                if t.walk() {
                    for (k, (dx, dy)) in crate::plan::DIRS.iter().enumerate() {
                        let (nx, ny) = (tx + dx, ty + dy);
                        if inside(nx, ny) && !self.w.land.ter[idx(nx, ny)].walk() && !self.w.bridge[idx(nx, ny)] {
                            for q in 0..TILE {
                                let (px, py) = match k {
                                    0 => (q, 0),
                                    1 => (TILE - 1, q),
                                    2 => (q, TILE - 1),
                                    _ => (0, q),
                                };
                                let (gx, gy) = (tx * TILE + px, ty * TILE + py);
                                self.terrain[(gy * pw + gx) as usize] = if h(gx, gy, 1) % 3 == 0 { SAND1 } else { MUD0 };
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_map(&mut self) {
        self.rebuild_terrain();
        let pw = MW * TILE;
        let (cx, cy) = self.cam;
        // terrain
        for y in 0..VIEW_H {
            let src = ((y + cy) * pw + cx) as usize;
            let dst = ((y + TOP) * FB_W) as usize;
            self.fb.px[dst..dst + FB_W as usize].copy_from_slice(&self.terrain[src..src + FB_W as usize]);
        }
        let tx0 = cx / TILE - 1;
        let ty0 = cy / TILE - 1;
        let tx1 = (cx + FB_W) / TILE + 1;
        let ty1 = (cy + VIEW_H) / TILE + 3;
        let sx = |x: i32| x - cx;
        let sy = |y: i32| y - cy + TOP;
        // flood
        for ty in ty0.max(0)..ty1.min(MH) {
            for tx in tx0.max(0)..tx1.min(MW) {
                if self.w.flood[idx(tx, ty)] {
                    for py in 0..TILE {
                        for px in 0..TILE {
                            let (x, y) = (sx(tx * TILE + px), sy(ty * TILE + py));
                            if y >= TOP && y < TOP + VIEW_H && (px + py + (self.frame / 8) as i32) % 3 != 0 {
                                self.fb.pset(x, y, if (px * 7 + py * 3) % 11 == 0 { GLINT1 } else { FLOOD0 });
                            }
                        }
                    }
                }
            }
        }
        // pads, doors and mats under everything
        for si in 0..self.w.sites.len() {
            let s = &self.w.sites[si];
            if s.dead {
                continue;
            }
            let d = s.d();
            let tl = site_tiles(d, s.x, s.y);
            for (x, y) in tl.ins.iter() {
                self.pad(sx(x * TILE), sy(y * TILE), 0);
            }
            if let Some((x, y)) = tl.door {
                self.pad(sx(x * TILE), sy(y * TILE), 1);
            }
            if let Some((x, y)) = tl.out {
                self.pad(sx(x * TILE), sy(y * TILE), 2);
            }
        }
        // draw back to front: one row of tiles at a time, everything whose feet are on that row
        let lit = self.w.darkness() > 90;
        let fr = self.frame;
        for ty in ty0.max(0)..ty1.min(MH) {
            // wild spots
            for tx in tx0.max(0)..tx1.min(MW) {
                if let Some(wi) = self.w.wild_of(tx, ty) {
                    let wl = &self.w.land.wilds[wi];
                    let ripe = sim::wild_is_ripe(&self.w, wi);
                    let spr = sprites::wild(wl.feature, ripe);
                    let x = sx(tx * TILE) + (TILE - spr.w) / 2;
                    let y = sy(ty * TILE + TILE) - spr.h;
                    self.blit_view(&spr, x, y);
                }
            }
            // sites whose bottom row is this row
            for si in 0..self.w.sites.len() {
                let (dead, sxx, syy, def) = {
                    let s = &self.w.sites[si];
                    (s.dead, s.x, s.y, s.def)
                };
                if dead || syy + SITES[def].h - 1 != ty {
                    continue;
                }
                if sxx + SITES[def].w < tx0 || sxx > tx1 {
                    continue;
                }
                self.draw_site(si, sx(sxx * TILE), sy(syy * TILE), lit);
            }
            // goods
            for tx in tx0.max(0)..tx1.min(MW) {
                if let Some(it) = self.w.item(tx, ty).cloned() {
                    let (mut px, mut py) = (tx * TILE, ty * TILE);
                    if let Some(sl) = self.w.slides.iter().find(|s| s.x == tx && s.y == ty) {
                        let done = (sl.total - sl.left) as i32;
                        let tot = sl.total.max(1) as i32;
                        px = sl.fx * TILE + (tx - sl.fx) * TILE * done / tot;
                        py = sl.fy * TILE + (ty - sl.fy) * TILE * done / tot;
                    }
                    let spr = self.icon_of(&it);
                    let (x, y) = (sx(px) + 1, sy(py) + 1);
                    // a little shadow
                    for k in 1..9 {
                        if (k + y) % 2 == 0 {
                            self.pset_view(x + k, y + 10, SHADOW);
                        }
                    }
                    self.blit_view(&spr, x, y);
                    if it.q >= 1.25 && (fr / 6 + tx as u32) % 8 == 0 {
                        self.pset_view(x + 8, y, HILITE);
                    }
                    if self.sel == Sel::Good(tx, ty) {
                        self.frame_view(x - 2, y - 2, 14, 14, SELECT);
                    }
                }
            }
            // folk on this row
            let folk: Vec<Folk> = self.w.folk.iter().filter(|f| !f.gone && f.y == ty).cloned().collect();
            for f in folk {
                self.draw_folk(&f);
            }
        }
        // birds above everything
        for bd in self.w.birds.clone() {
            let left = bd.x > bd.tx * TILE;
            let spr = if bd.landed > 0 && bd.carrying.is_none() { sprites::heron_standing() } else if bd.crow { sprites::crow((fr / 3 % 4) as u8, left) } else { sprites::heron((fr / 3 % 4) as u8, left) };
            let (x, y) = (sx(bd.x) + (TILE - spr.w) / 2, sy(bd.y) + TILE - spr.h);
            if bd.landed == 0 {
                for k in 0..spr.w {
                    if k % 2 == 0 {
                        self.pset_view(x + k, y + spr.h + 12, SHADOW);
                    }
                }
            }
            self.blit_view(&spr, x, y);
            if let Some(it) = &bd.carrying {
                let s = self.icon_of(it);
                self.blit_view(&s, x + 3, y + spr.h - 2);
            }
        }
        // effects
        for f in self.w.fx.clone() {
            let (x, y) = (sx(f.x), sy(f.y));
            match f.kind {
                FxKind::Dust => {
                    let r = (f.t / 3) as i32;
                    if f.t < 12 {
                        for (dx, dy) in [(-r - 1, 0), (r + 1, -1), (0, -r)] {
                            self.pset_view(x + dx, y + dy, if f.t < 6 { SMOKE2 } else { SMOKE1 });
                        }
                    }
                }
                FxKind::Made(g) => {
                    if f.t < 36 {
                        let s = self.good_sprite(g);
                        self.blit_view(&s, x, y - (f.t as i32) / 3);
                    }
                }
                FxKind::Coin(n) => {
                    if f.t < 36 && n != 0 {
                        let s = sprites::icon(Icon::Renown);
                        let yy = y - (f.t as i32) / 2;
                        self.blit_view(&s, x, yy);
                        let txt = format!("{}{}", if n > 0 { "+" } else { "" }, n);
                        if yy > TOP && yy < TOP + VIEW_H - 8 {
                            self.fb.text_shadow(&txt, x + 11, yy + 1, if n > 0 { ROOFY2 } else { BAD }, 1);
                        }
                    }
                }
                FxKind::Sparkle => {
                    if f.t < 30 {
                        for k in 0..6 {
                            let a = (k * 60 + f.t as i32 * 12) % 360;
                            let r = 4 + f.t as i32 / 2;
                            let (dx, dy) = (cos_i(a) * r / 100, sin_i(a) * r / 100);
                            self.pset_view(x + dx, y + dy, if k % 2 == 0 { HILITE } else { ROOFY2 });
                        }
                    }
                }
                FxKind::Splash => {
                    if f.t < 16 {
                        let r = f.t as i32 / 2;
                        self.pset_view(x + 6 - r, y + 8, GLINT2);
                        self.pset_view(x + 6 + r, y + 8, GLINT2);
                        self.pset_view(x + 6, y + 6 - r / 2, GLINT1);
                    }
                }
                FxKind::Thud => {
                    if f.t < 6 {
                        self.pset_view(x - 2, y, SMOKE2);
                        self.pset_view(x + 2, y - 1, SMOKE2);
                    }
                }
                FxKind::Feather => {
                    if f.t < 30 {
                        self.pset_view(x + (f.t as i32 % 5) - 2, y + f.t as i32 / 3, HERON2);
                    }
                }
            }
        }
        // names over buildings (skipping any that would overlap one already drawn)
        if self.labels {
            let mut taken: Vec<(i32, i32, i32)> = vec![];
            for si in 0..self.w.sites.len() {
                let (dead, def, built) = (self.w.sites[si].dead, self.w.sites[si].def, self.w.sites[si].built);
                if dead {
                    continue;
                }
                let d = &SITES[def];
                if d.w == 1 && d.h == 1 && d.kind != SiteKind::Tower {
                    continue;
                }
                let sprite_h = if built { self.bld(def, false).h } else { d.h * TILE };
                let s = &self.w.sites[si];
                let name = if d.kind == SiteKind::Field && s.built && s.crop != NO_GOOD {
                    GOODS[s.crop as usize].name.to_uppercase()
                } else {
                    d.label.to_uppercase()
                };
                let w = Fb::text_width(&name, 1);
                let cx = s.x * TILE + d.w * TILE / 2 - self.cam.0;
                let y = (s.y + d.h) * TILE - sprite_h - self.cam.1 + TOP - 9;
                let x = cx - w / 2;
                if y < TOP || y > TOP + VIEW_H - 8 || x + w < 0 || x > FB_W {
                    continue;
                }
                if taken.iter().any(|(tx, ty, tw)| (y - ty).abs() < 9 && x < tx + tw + 2 && tx < &(x + w + 2)) {
                    continue;
                }
                taken.push((x, y, w));
                self.fb.text_shadow(&name, x, y, if s.built { TEXT } else { TEXT_DIM }, 1);
            }
        }
        // the plan under the pointer
        if let Mode::Build(d) = self.mode {
            if let Some((tx, ty)) = self.tile_at(self.mouse.0, self.mouse.1) {
                let (ox, oy) = self.plan_origin(d, tx, ty);
                let ok = self.w.can_place(d, ox, oy) && self.w.renown >= SITES[d].renown as i64;
                self.ghost(d, ox, oy, ok);
            }
        }
        if self.mode == Mode::Demolish {
            if let Some((tx, ty)) = self.tile_at(self.mouse.0, self.mouse.1) {
                if let Some(si) = self.w.site_of(tx, ty) {
                    let s = &self.w.sites[si];
                    let d = s.d();
                    let (x, y) = (sx(s.x * TILE), sy(s.y * TILE));
                    self.frame_view(x - 1, y - 1, d.w * TILE + 2, (d.h + 1) * TILE + 2, GHOST_NO);
                }
            }
        }
        // the selection's outline
        if let Sel::Site(si) = self.sel {
            if let Some(s) = self.w.sites.get(si) {
                if !s.dead {
                    let d = s.d();
                    let (x, y) = (sx(s.x * TILE), sy(s.y * TILE));
                    self.dotted_view(x - 1, y - 1, d.w * TILE + 2, d.h * TILE + 2, SELECT);
                }
            }
        }
        // night: lanterns of the folk (a ring of light is beyond the palette; the windows glow)
    }

    fn pad(&mut self, x: i32, y: i32, kind: u8) {
        // 0 in (a flagstone with an inward chevron), 1 door (a straw mat), 2 out (a flagstone, chevron out)
        for py in 1..TILE - 1 {
            for px in 1..TILE - 1 {
                let c = match kind {
                    1 => if (px + py) % 3 == 0 { THATCH0 } else { THATCH1 },
                    _ => if px == 1 || py == 1 { STONE2 } else if px == TILE - 2 || py == TILE - 2 { STONE0 } else { STONE1 },
                };
                self.pset_view(x + px, y + py, c);
            }
        }
        if kind != 1 {
            let col = if kind == 0 { JADE2 } else { ROOFY2 };
            // a chevron: up (into the building) for in, down for out
            for k in 0..3 {
                let (yy, dx) = if kind == 0 { (y + 4 + k, 2 - k) } else { (y + 4 + k, k) };
                self.pset_view(x + 6 - dx - 1, yy, col);
                self.pset_view(x + 5 + dx, yy, col);
            }
        }
    }

    fn draw_site(&mut self, si: usize, x: i32, y: i32, lit: bool) {
        let s = self.w.sites[si].clone();
        let d = s.d();
        let fw = d.w * TILE;
        let fh = d.h * TILE;
        if s.built {
            let spr = self.bld(s.def, lit && d.kind != SiteKind::Field);
            self.blit_view(&spr, x, y + fh - spr.h);
            if d.kind == SiteKind::Field {
                for (k, p) in s.plants.iter().enumerate() {
                    if s.crop == NO_GOOD {
                        break;
                    }
                    let ripe = GOODS[s.crop as usize].time.max(1);
                    let gr = ((p.growth * 3) / ripe).min(3) as u8;
                    let c = sprites::crop(s.crop, if p.pending > 0 { 0 } else { gr });
                    let (px, py) = (x + (k as i32 % d.w) * TILE + (TILE - c.w) / 2, y + (k as i32 / d.w) * TILE + TILE - c.h);
                    self.blit_view(&c, px, py);
                }
            }
            // plinths show their great works
            if d.kind == SiteKind::Plinth && !s.works.is_empty() {
                let gw = sprites::great_work(d.wants);
                self.blit_view(&gw, x + (fw - gw.w) / 2, y + fh - gw.h - 2);
            }
            // a workshop's sign: what it makes, and how far along
            if d.kind == SiteKind::Work {
                if let Some(g) = s.current {
                    let ic = self.good_sprite(g);
                    let (bx, by) = (x + fw - 12, y - 10);
                    self.bubble_box(bx, by, 12, 12, s.pin.is_some());
                    self.blit_view(&ic, bx + 1, by + 1);
                    if let Some(j) = &s.job {
                        let w = (fw - 4) * (j.total - j.left) as i32 / j.total.max(1) as i32;
                        self.rect_view(x + 2, y + fh - 3, fw - 4, 2, INK);
                        self.rect_view(x + 2, y + fh - 3, w, 2, GOOD);
                        // smoke or sparks from a working building
                        if self.frame % 6 < 3 {
                            self.pset_view(x + fw / 2 + (self.frame as i32 / 6 % 3) - 1, y - 2 - (self.frame as i32 / 2 % 6), SMOKE2);
                        }
                    } else {
                        // the hopper as a row of dots: filled or waiting
                        let n = s.hopper.len().max(GOODS[g as usize].ins.len()) as i32;
                        for k in 0..n {
                            let got = s.hopper.get(k as usize).map_or(false, |h| h.is_some());
                            let px = x + 2 + k * 3;
                            if px < x + fw - 2 {
                                self.rect_view(px, y + fh - 3, 2, 2, if got { GOOD } else { INK });
                            }
                        }
                    }
                } else if s.waiting != NO_GOOD && self.b.blocked.iter().any(|(_, bs)| *bs == si) {
                    self.waiting_bubble(x + fw - 12, y - 12, s.waiting);
                }
                if !s.tools.is_empty() {
                    for (k, t) in s.tools.iter().enumerate().take(3) {
                        let ic = self.icon_of(t);
                        // tools hang on the wall: drawn small, top-left
                        self.blit_view(&ic, x + 1 + k as i32 * 6, y + fh - 14);
                    }
                }
            }
            if d.kind == SiteKind::Store && !s.store.is_empty() {
                // what's inside, a peek over the top
                let mut kinds: Vec<u16> = s.store.iter().map(|i| i.g).collect();
                kinds.dedup();
                for (k, g) in kinds.iter().take(2).enumerate() {
                    let ic = self.good_sprite(*g);
                    self.blit_view(&ic, x + 2 + k as i32 * 10, y + 2);
                }
                let n = s.store.len();
                self.fb.text_shadow(&format!("{n}"), (x + fw - 10).max(0), y + fh - 9, TEXT, 1);
            }
            if s.purse > 0 {
                let ic = sprites::icon(Icon::Renown);
                self.blit_view(&ic, x, y - 9);
            }
        } else {
            // a plan: a dotted footprint, scaffolding as it fills, and the goods still wanted
            let n = d.build.len().max(1) as i32;
            let got = s.got.iter().filter(|g| g.is_some()).count() as i32;
            for py in 0..fh {
                for px in 0..fw {
                    if (px + py) % 4 == 0 {
                        self.pset_view(x + px, y + py, SOIL0);
                    }
                }
            }
            self.dotted_view(x, y, fw, fh, WOOD3);
            // scaffold poles rise with the goods in
            let rise = fh * got / n;
            for k in [2, fw - 3] {
                self.rect_view(x + k, y + fh - rise, 1, rise, WOOD2);
            }
            if got > 0 {
                self.rect_view(x + 2, y + fh - rise, fw - 4, 1, WOOD1);
            }
            if s.build_left > 0 && got == n {
                let total = (d.build.len() as i32 * 30).max(75);
                let wdt = (fw - 4) * (total - s.build_left as i32) / total;
                self.rect_view(x + 2, y + fh - 3, fw - 4, 2, INK);
                self.rect_view(x + 2, y + fh - 3, wdt, 2, GOOD);
            }
            // the next wanted goods as ghost icons
            let mut k = 0;
            for (slot, req) in d.build.iter().enumerate() {
                if s.got[slot].is_some() {
                    continue;
                }
                if k >= (fw / 11).max(1) {
                    break;
                }
                let g = Req::Tags(req).icon_good();
                if g != NO_GOOD {
                    let ic = self.good_sprite(g);
                    let gh = ghostly(&ic);
                    self.blit_view(&gh, x + 1 + k * 11, y + 1);
                }
                k += 1;
            }
            if self.b.blocked.iter().any(|(_, bs)| *bs == si) && s.waiting != NO_GOOD {
                self.waiting_bubble(x + fw - 12, y - 12, s.waiting);
            }
        }
    }

    fn waiting_bubble(&mut self, x: i32, y: i32, g: u16) {
        self.bubble_box(x, y, 12, 12, false);
        let ic = self.good_sprite(g);
        self.blit_view(&ic, x + 1, y + 1);
        let q = sprites::icon(Icon::Question);
        self.blit_view(&q, x + 7, y - 4);
    }

    fn bubble_box(&mut self, x: i32, y: i32, w: i32, h: i32, pinned: bool) {
        self.rect_view(x, y, w, h, if pinned { ROOFY2 } else { BUBBLE });
        self.frame_view(x - 1, y - 1, w + 2, h + 2, INK);
        self.pset_view(x + 3, y + h + 1, INK);
        self.pset_view(x + 3, y + h, if pinned { ROOFY2 } else { BUBBLE });
    }

    fn draw_folk(&mut self, f: &Folk) {
        let (x, y) = self.folk_px(f);
        let (sx, sy) = (x - self.cam.0, y - self.cam.1 + TOP);
        let pose = if f.cheer > 0 && f.anim == 0 && f.job == 0 { Pose::Cheer } else { f.pose };
        let walking = f.anim > 0;
        let frame = if walking || matches!(pose, Pose::Work | Pose::Push | Pose::Pull | Pose::Eat) { (self.frame / 3) as u8 } else { 0 };
        let pose = if !walking && matches!(pose, Pose::Walk) { Pose::Stand } else { pose };
        let left = f.face == 3;
        let spr = sprites::creature(f.kind, pose, frame, left);
        let bx = sx + (TILE - spr.w) / 2;
        let by = sy - spr.h + 1;
        // shadow
        for k in 2..spr.w - 2 {
            if (k + sy) % 2 == 0 {
                self.pset_view(bx + k, sy + 1, SHADOW);
            }
        }
        self.blit_view(&spr, bx, by);
        // a good carried on its back
        if let Some(it) = &f.carry {
            let ic = self.icon_of(it);
            self.blit_view(&ic, bx + (spr.w - 10) / 2, by - 6);
        }
        // tools in hand
        if let Some(t) = f.hands.first() {
            let ic = self.icon_of(t);
            let small = half(&ic);
            self.blit_view(&small, bx + if left { -2 } else { spr.w - 3 }, by + 5);
        }
        if self.sel == Sel::Folk(f.id) {
            self.frame_view(bx - 2, by - 2, spr.w + 4, spr.h + 4, SELECT);
        }
        // the bubble
        let bub = match f.bubble {
            Bubble::None => {
                if f.asleep {
                    Some(Icon::Zzz)
                } else if f.hungry_days > 0 && self.frame % 60 < 40 {
                    Some(Icon::Food)
                } else {
                    None
                }
            }
            Bubble::Hungry => Some(Icon::Food),
            Bubble::Sleepy => Some(Icon::Zzz),
            Bubble::Homeless => Some(Icon::Bed),
            Bubble::Stuck => Some(Icon::Stuck),
            Bubble::Happy => Some(Icon::Heart),
            Bubble::Leaving => Some(Icon::Cross),
            Bubble::Heron => Some(Icon::Heron),
            Bubble::Music => Some(Icon::Heart),
            Bubble::Wants(_) | Bubble::Tool(_) => None,
        };
        if let Some(ic) = bub {
            let s = sprites::icon(ic);
            self.bubble_box(bx + 4, by - 12, 10, 10, false);
            self.blit_view(&s, bx + 4, by - 12);
        } else if let Bubble::Wants(g) | Bubble::Tool(g) = f.bubble {
            if g != NO_GOOD {
                self.bubble_box(bx + 3, by - 13, 12, 12, false);
                let s = self.good_sprite(g);
                self.blit_view(&s, bx + 4, by - 12);
            }
        }
    }

    fn ghost(&mut self, d: usize, x: i32, y: i32, ok: bool) {
        let sd = &SITES[d];
        let (px, py) = (x * TILE - self.cam.0, y * TILE - self.cam.1 + TOP);
        let spr = self.bld(d, false);
        // the building dithered over the land, so you see what it covers
        for yy in 0..spr.h {
            for xx in 0..spr.w {
                let c = spr.get(xx, yy);
                if c != 0 && (xx + yy) % 2 == 0 {
                    self.pset_view(px + xx, py + sd.h * TILE - spr.h + yy, c);
                }
            }
        }
        let col = if ok { GHOST_OK } else { GHOST_NO };
        self.frame_view(px, py, sd.w * TILE, sd.h * TILE, col);
        let tl = site_tiles(sd, x, y);
        for (a, b) in tl.ins {
            self.pad(a * TILE - self.cam.0, b * TILE - self.cam.1 + TOP, 0);
        }
        if let Some((a, b)) = tl.door {
            self.pad(a * TILE - self.cam.0, b * TILE - self.cam.1 + TOP, 1);
        }
        if let Some((a, b)) = tl.out {
            self.pad(a * TILE - self.cam.0, b * TILE - self.cam.1 + TOP, 2);
        }
        // the cost by the pointer: materials as icons, renown as a number
        let (mx, my) = (px + sd.w * TILE + 3, py);
        let mut k = 0;
        for req in sd.build.iter().take(8) {
            let g = Req::Tags(req).icon_good();
            if g != NO_GOOD {
                let ic = self.good_sprite(g);
                let have = self.b.makeable.get(g as usize).copied().unwrap_or(true);
                self.rect_view(mx + k * 11 - 1, my - 1, 12, 12, if have { PANEL1 } else { RED0 });
                self.blit_view(&ic, mx + k * 11, my);
            }
            k += 1;
        }
        let c = sprites::icon(Icon::Renown);
        self.blit_view(&c, mx, my + 13);
        let col = if self.w.renown >= sd.renown as i64 { TEXT } else { BAD };
        self.fb.text_shadow(&format!("{}", sd.renown), mx + 11, my + 14, col, 1);
    }

    fn draw_top(&mut self) {
        let w = FB_W;
        self.fb.rect(0, 0, w, TOP, PANEL0);
        self.fb.rect(0, TOP - 1, w, 1, TRIM);
        let mut x = 2;
        let renown = self.w.renown;
        let s = sprites::icon(Icon::Renown);
        self.fb.blit(&s, x, 2);
        self.fb.text(&format!("{renown}"), x + 11, 3, if renown < 0 { BAD } else { ROOFY2 }, 1);
        self.hot(0, 0, x + 50, TOP, "RENOWN");
        x += 11 + 6 * 7;
        let folk = self.w.folk.iter().filter(|f| !f.gone).count();
        self.hot(x, 0, 28, TOP, "FOLK");
        let beds = self.w.beds_free();
        let s = sprites::icon(Icon::Folk);
        self.fb.blit(&s, x, 2);
        self.fb.text(&format!("{folk}"), x + 11, 3, TEXT, 1);
        x += 11 + 6 * 3;
        let s = sprites::icon(Icon::Bed);
        self.fb.blit(&s, x, 2);
        self.fb.text(&format!("{}", beds.max(0)), x + 11, 3, if beds < 0 { BAD } else { TEXT }, 1);
        self.hot(x, 0, 28, TOP, if beds < 0 { "FREE BEDS: SOME FOLK HAVE NONE" } else { "FREE BEDS" });
        x += 11 + 6 * 3;
        let meals: i32 = self.w.sites.iter().filter(|s| !s.dead && s.d().accepts == "food").flat_map(|s| s.store.iter()).map(|i| i.def().food as i32).sum();
        let s = sprites::icon(Icon::Food);
        self.fb.blit(&s, x, 2);
        self.hot(x, 0, 34, TOP, "MEALS IN THE GRANARY");
        let hungry = self.w.folk.iter().any(|f| !f.gone && f.fed < 0);
        self.fb.text(&format!("{meals}"), x + 11, 3, if hungry { WARN } else { TEXT }, 1);
        x += 11 + 6 * 4;
        // the tribute: the Court's good and how many are in
        let (tg, tn, tgot) = self.w.tribute;
        if tg != NO_GOOD {
            let ic = self.good_sprite(tg);
            self.btns.push(Btn { x, y: 0, w: 50, h: TOP, act: Act::Tribute });
            let c = sprites::icon(Icon::Crown);
            self.fb.blit(&c, x, 2);
            self.fb.blit(&ic, x + 10, 1);
            let t = format!("THE COURT'S TRIBUTE THIS YEAR: {} {}, TO THE HALL", tn, GOODS[tg as usize].name);
            self.hot(x, 0, 50, TOP, t);
            self.fb.text(&format!("{tgot}/{tn}"), x + 22, 3, if tgot >= tn { GOOD } else { TEXT }, 1);
            x += 22 + 6 * 4;
        }
        // the works of heaven
        self.star_x = x;
        self.btns.push(Btn { x, y: 0, w: 40, h: TOP, act: Act::Works });
        self.hot(x, 0, 40, TOP, "THE WORKS OF HEAVEN (CLICK)");
        let s = sprites::icon(Icon::Star);
        self.fb.blit(&s, x, 2);
        self.fb.text(&format!("{}/7", self.w.works_done()), x + 11, 3, ROOFY2, 1);
        x += 11 + 6 * 4;
        // the season and the hour
        let season = self.w.season();
        let ic = match season {
            Season::Spring => Icon::Leaf,
            Season::Rains => Icon::Rain,
            Season::Autumn => Icon::Sun,
            Season::Winter => Icon::Snow,
        };
        let s = sprites::icon(ic);
        self.fb.blit(&s, x, 2);
        let sname = match season {
            Season::Spring => "SPRING",
            Season::Rains => "THE RAINS: LOW GROUND FLOODS",
            Season::Autumn => "AUTUMN: THE GRANARY FILLS FOR WINTER",
            Season::Winter => "WINTER: NOTHING GROWS",
        };
        self.hot(x, 0, 44, TOP, format!("{sname}  DAY {}", self.w.day() % SEASON_DAYS + 1));
        // a day dial: a bar with the sun moving across
        let f = (self.w.t % DAY_TICKS) as i32 * 30 / DAY_TICKS as i32;
        self.fb.rect(x + 11, 5, 30, 3, INK);
        self.fb.rect(x + 11, 5, 19, 3, ROOFY1);
        self.fb.rect(x + 30, 5, 11, 3, NIGHT);
        self.fb.rect(x + 11 + f, 4, 1, 5, if self.w.is_night() { ZZZ } else { HILITE });
        let day = self.w.day() % SEASON_DAYS + 1;
        for k in 0..SEASON_DAYS as i32 {
            self.fb.pset(x + 12 + k * 3, 10, if k < day as i32 { TEXT } else { PANEL2 });
        }
        // speed controls on the right
        let mut bx = w - 4 * 12 - 14;
        let pz = sprites::icon(if self.paused { Icon::Play } else { Icon::Pause });
        self.fb.blit(&pz, bx, 2);
        if self.paused && self.frame % 30 < 20 {
            self.fb.frame(bx - 1, 1, 11, 11, WARN);
        }
        self.btns.push(Btn { x: bx - 1, y: 0, w: 12, h: TOP, act: Act::Pause });
        bx += 13;
        for sp in 1..=4u8 {
            let on = self.speed == sp && !self.paused;
            self.fb.rect(bx, 2, 11, 9, if on { TRIM } else { PANEL1 });
            for k in 0..sp {
                let ax = bx + 2 + k as i32 * 2;
                for r in 0..3 {
                    self.fb.pset(ax + r / 2, 4 + r, if on { PANEL0 } else { TEXT_DIM });
                    self.fb.pset(ax + r / 2, 8 - r, if on { PANEL0 } else { TEXT_DIM });
                }
            }
            self.btns.push(Btn { x: bx, y: 0, w: 12, h: TOP, act: Act::Speed(sp) });
            bx += 12;
        }
    }

    fn panel_btn(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool, act: Act) {
        let hover = self.mouse.0 >= x && self.mouse.1 >= y && self.mouse.0 < x + w && self.mouse.1 < y + h;
        if hover {
            self.tip = match act {
                Act::Recipe(g) => Some(format!("{} (CLICK TO ORDER 6)", GOODS[g as usize].name)),
                Act::Crop(g) | Act::Sell(g) => Some(GOODS[g as usize].name.to_string()),
                Act::Pick(_) => None,
                Act::Tab(t) => Some(if self.tab_open(t) {
                    ["TOWN", "LAND", "WOOD AND STONE", "CLOTH", "FOOD", "FIRE", "WORKS OF HEAVEN", "WAYS"][t].to_string()
                } else {
                    format!("OPENS IN CHAPTER {}: {}", campaign::tab_chapter(t) + 1, campaign::CHAPTERS[campaign::tab_chapter(t)].title)
                }),
                Act::Hire(i) => self.w.applicants.get(i).map(|f| kind_def(f.kind).name.to_string()),
                Act::Auto => Some("LET THE TOWN CHOOSE".to_string()),
                Act::Purse => Some("PURSE: 20".to_string()),
                Act::Demolish => Some("CLEAR".to_string()),
                Act::Remove => Some("PULL DOWN".to_string()),
                Act::Site(si) => Some(self.w.sites[si].d().label.to_string()),
                Act::Buy(g) => Some(format!("BUY {} : {}", GOODS[g as usize].name, peddler_price(g))),
                _ => None,
            };
        }
        self.fb.bevel(x, y, w, h, if on { TRIM } else if hover { PANEL2 } else { PANEL1 }, if on { ROOFY2 } else { PANEL2 }, PANEL0);
        self.btns.push(Btn { x, y, w, h, act });
    }

    fn draw_panel(&mut self) {
        let y0 = FB_H - PANEL;
        self.fb.rect(0, y0, FB_W, PANEL, PANEL0);
        self.fb.rect(0, y0, FB_W, 1, TRIM);
        // the magistrate in the corner
        let m = sprites::magistrate();
        self.fb.blit(&m, 2, y0 + 3);
        // the build tabs: 2 rows of 4, plus demolish
        for (t, (_, list)) in TABS.iter().enumerate() {
            let (bx, by) = (30 + (t as i32 % 4) * 15, y0 + 3 + (t as i32 / 4) * 15);
            self.panel_btn(bx, by, 14, 14, self.tab == Some(t), Act::Tab(t));
            let face = site_face(site(list[0]));
            if self.tab_open(t) {
                self.face_icon(face, bx + 2, by + 2);
            } else {
                let ic = match face {
                    Face::Good(g) => self.good_sprite(g),
                    Face::Icon(i) => sprites::icon(i),
                };
                let gh = ghostly(&ic);
                self.fb.blit(&gh, bx + 2, by + 2);
            }
        }
        self.panel_btn(30, y0 + 33, 29, 14, self.mode == Mode::Demolish, Act::Demolish);
        let s = sprites::icon(Icon::Demolish);
        self.fb.blit(&s, 40, y0 + 35);
        self.panel_btn(60, y0 + 33, 29, 14, false, Act::Close);
        let s = sprites::icon(Icon::Cross);
        self.fb.blit(&s, 70, y0 + 35);
        self.fb.rect(92, y0 + 2, 1, PANEL - 4, TRIM);
        let cx = 96;
        if self.show_works && self.sel == Sel::None && self.tab.is_none() {
            self.draw_works(cx, y0);
        } else { match self.sel {
            Sel::None => {
                if let Some(t) = self.tab {
                    self.draw_build_list(t, cx, y0);
                } else {
                    self.draw_overview(cx, y0);
                }
            }
            Sel::Site(si) => self.draw_site_panel(si, cx, y0),
            Sel::Folk(id) => self.draw_folk_panel(id, cx, y0),
            Sel::Good(x, y) => self.draw_good_panel(x, y, cx, y0),
        } }
        // the news toast, just above the panel
        if let Some((n, _)) = self.toast.clone() {
            self.draw_news(&n, y0 - 15);
        }
    }

    /// The seven Works of Heaven: each great work, how many are in, and whether its plinth stands.
    fn draw_works(&mut self, x0: i32, y0: i32) {
        let plinths: Vec<usize> = (0..SITES.len()).filter(|d| SITES[*d].kind == SiteKind::Plinth).collect();
        for (k, d) in plinths.iter().enumerate() {
            let sd = &SITES[*d];
            let (bx, by) = (x0 + k as i32 * 54, y0 + 4);
            let site = self.w.sites.iter().position(|s| !s.dead && s.def == *d);
            let have = site.map_or(0, |si| self.w.sites[si].works.len());
            let done = have >= sd.count as usize;
            let act = match site {
                Some(si) => Act::Site(si),
                None => Act::Pick(*d),
            };
            self.panel_btn(bx, by, 52, 42, done, act);
            let gw = sprites::great_work(sd.wants);
            let gx = bx + (52 - gw.w) / 2;
            if site.is_some() {
                self.fb.blit(&gw, gx, by + 2);
            } else {
                let gh = ghostly(&gw);
                self.fb.blit(&gh, gx, by + 2);
            }
            let made = self.w.known[sd.wants as usize];
            let col = if done { ROOFY2 } else if made { TEXT } else { TEXT_DIM };
            self.fb.text(&format!("{have}/{}", sd.count), bx + 3, by + 33, col, 1);
            if done {
                let st = sprites::icon(Icon::Star);
                self.fb.blit(&st, bx + 40, by + 31);
            }
        }
    }

    fn face_icon(&mut self, face: Face, x: i32, y: i32) {
        match face {
            Face::Good(g) => {
                let s = self.good_sprite(g);
                self.fb.blit(&s, x, y);
            }
            Face::Icon(i) => {
                let s = sprites::icon(i);
                self.fb.blit(&s, x + 1, y + 1);
            }
        }
    }

    fn draw_build_list(&mut self, t: usize, x0: i32, y0: i32) {
        let list = TABS[t].1;
        for (k, id) in list.iter().enumerate() {
            let d = site(id);
            let sd = &SITES[d];
            let (bx, by) = (x0 + (k as i32 / 4) * 192, y0 + 3 + (k as i32 % 4) * 11);
            let on = self.mode == Mode::Build(d);
            self.panel_btn(bx, by, 190, 11, on, Act::Pick(d));
            let face = site_face(d);
            match face {
                Face::Good(g) => {
                    let s = self.good_sprite(g);
                    self.fb.blit(&s, bx + 1, by + 1);
                }
                Face::Icon(i) => {
                    let s = sprites::icon(i);
                    self.fb.blit(&s, bx + 1, by + 1);
                }
            }
            self.fb.text(&sd.label.to_uppercase(), bx + 14, by + 2, if on { PANEL0 } else { TEXT }, 1);
            let cost = sd.renown as i64;
            let ct = format!("{cost}");
            self.fb.text(&ct, bx + 188 - Fb::text_width(&ct, 1), by + 2, if self.w.renown >= cost { ROOFY2 } else { BAD }, 1);
            // what it makes and what it's built of, on hover
            let makes: Vec<&str> = if sd.kind == SiteKind::Plinth { vec![GOODS[sd.wants as usize].name] } else { sd.recipes.iter().take(4).map(|g| GOODS[*g as usize].name).collect() };
            let mut needs: Vec<String> = vec![];
            for req in sd.build.iter() {
                let g = Req::Tags(req).icon_good();
                if g != NO_GOOD {
                    needs.push(GOODS[g as usize].name.to_string());
                }
            }
            let more = if sd.recipes.len() > 4 { " ..." } else { "" };
            let tip = if makes.is_empty() { format!("BUILT OF {}", needs.join(", ")) } else { format!("{}{} - BUILT OF {}", makes.join(", "), more, needs.join(", ")) };
            self.hot(bx, by, 190, 11, tip);
        }
    }

    fn draw_overview(&mut self, x0: i32, y0: i32) {
        // the folk as a row of portraits, each showing what it's doing
        let folk: Vec<Folk> = self.w.folk.iter().filter(|f| !f.gone).cloned().collect();
        for (k, f) in folk.iter().enumerate().take(22) {
            let (bx, by) = (x0 + (k as i32 % 11) * 34, y0 + 3 + (k as i32 / 11) * 23);
            self.panel_btn(bx, by, 33, 22, false, Act::Folk(f.id));
            let t = format!("{} {}: {}", f.name, kind_def(f.kind).name, self.doing(f));
            self.hot(bx, by, 33, 22, t);
            let p = sprites::portrait(f.kind);
            self.fb.blit(&p, bx + 2, by + 3);
            // what it's on: the job's good or an icon
            let what = self.job_face(f);
            if let Some(face) = what {
                self.face_icon(face, bx + 20, by + 6);
            }
            if f.fed < 0 {
                self.fb.rect(bx + 2, by + 19, 16, 1, WARN);
            }
        }
        if folk.len() > 22 {
            self.fb.text(&format!("+{}", folk.len() - 22), FB_W - 26, y0 + 38, TEXT_DIM, 1);
        }
    }

    /// What a creature is doing, in a few words.
    fn doing(&self, f: &Folk) -> String {
        if f.leaving {
            return "LEAVING TOWN".into();
        }
        if f.asleep {
            return "ASLEEP".into();
        }
        if let Some(it) = &f.carry {
            return format!("CARRYING {}", it.def().name);
        }
        let site = |si: usize| self.w.sites[si].d().label.to_uppercase();
        let Some(j) = self.b.job(f.job) else {
            return if f.hungry_days > 0 { "HUNGRY".into() } else { "IDLE".into() };
        };
        let item_name = |item: u32, from: &sim::Src| -> String {
            let g = match from {
                sim::Src::Ground(x, y) => self.w.item(*x, *y).filter(|i| i.id == item).map(|i| i.g),
                sim::Src::Bin(si) => self.w.sites[*si].store.iter().find(|i| i.id == item).map(|i| i.g),
            };
            g.map(|g| GOODS[g as usize].name.to_uppercase()).unwrap_or_else(|| "A GOOD".into())
        };
        match &j.kind {
            JobKind::Haul { item, from, site: si } => format!("PUSHING {} TO {}", item_name(*item, from), site(*si)),
            JobKind::Tool { item, from, site: si } => format!("BRINGING {} TO {}", item_name(*item, from), site(*si)),
            JobKind::Gather { g, .. } => format!("GATHERING {}", GOODS[*g as usize].name.to_uppercase()),
            JobKind::Craft { site: si } => format!("MAKING {}", self.w.sites[*si].current.map(|g| GOODS[g as usize].name.to_uppercase()).unwrap_or_default()),
            JobKind::Build { site: si } => format!("BUILDING {}", site(*si)),
            JobKind::Guard { .. } => "KEEPING WATCH".into(),
        }
    }

    fn job_face(&self, f: &Folk) -> Option<Face> {
        if f.asleep {
            return Some(Face::Icon(Icon::Zzz));
        }
        let j = self.b.job(f.job)?;
        Some(match &j.kind {
            JobKind::Haul { item, from, .. } | JobKind::Tool { item, from, .. } => {
                let g = match from {
                    sim::Src::Ground(x, y) => self.w.item(*x, *y).filter(|i| i.id == *item).map(|i| i.g),
                    sim::Src::Bin(si) => self.w.sites[*si].store.iter().find(|i| i.id == *item).map(|i| i.g),
                };
                match g {
                    Some(g) => Face::Good(g),
                    None => Face::Icon(Icon::Arrow),
                }
            }
            JobKind::Gather { g, .. } => Face::Good(*g),
            JobKind::Craft { site } => self.w.sites[*site].current.map(Face::Good).unwrap_or(Face::Icon(Icon::Hammer)),
            JobKind::Build { .. } => Face::Icon(Icon::Hammer),
            JobKind::Guard { .. } => Face::Icon(Icon::Eye),
        })
    }

    fn draw_site_panel(&mut self, si: usize, x0: i32, y0: i32) {
        let s = self.w.sites[si].clone();
        let d = s.d();
        self.fb.text(d.label, x0, y0 + 3, TEXT, 1);
        let lw = Fb::text_width(d.label, 1);
        // what it's doing, in words
        let blocked = self.b.blocked.iter().any(|(_, bs)| *bs == si);
        let status = if !s.built {
            let left = s.got.iter().filter(|g| g.is_none()).count();
            if left > 0 {
                if blocked && s.waiting != NO_GOOD { format!("PLAN: NEEDS {} (NOTHING MAKES IT YET)", GOODS[s.waiting as usize].name) } else { format!("PLAN: {left} GOODS STILL TO PUSH IN") }
            } else {
                "BEING BUILT".to_string()
            }
        } else {
            match d.kind {
                SiteKind::Work if s.pin.is_some() && s.current == s.pin => format!("ORDER: {} MORE {}", s.order_left, GOODS[s.pin.unwrap() as usize].name),
                SiteKind::Work => match (s.current, &s.job) {
                    (Some(g), Some(_)) => format!("MAKING {}", GOODS[g as usize].name),
                    (Some(g), None) => format!("LOADING FOR {}", GOODS[g as usize].name),
                    (None, _) if s.waiting != NO_GOOD && blocked => format!("WANTS {}", GOODS[s.waiting as usize].name),
                    _ => "IDLE: NOTHING WANTED".to_string(),
                },
                SiteKind::Field => format!("GROWING {}", if s.crop != NO_GOOD { GOODS[s.crop as usize].name } else { "-" }),
                SiteKind::Drop if d.accepts == "any" => "CLICK GOODS TO SELL THEM. RIGHT: BUY TOOLS".to_string(),
                SiteKind::Drop => format!("{} STORED", s.store.len()),
                SiteKind::Hall => "CLICK A NEWCOMER TO HIRE".to_string(),
                SiteKind::Home => format!("{} BEDS", d.beds),
                SiteKind::Plinth => format!("WANTS {} x{}", GOODS[d.wants as usize].name, d.count),
                SiteKind::Tower => "A TOAD ON WATCH KEEPS HERONS OFF".to_string(),
                _ => String::new(),
            }
        };
        let st: String = status.to_uppercase().chars().take(((FB_W - 60 - x0 - lw - 40) / 6).max(0) as usize).collect();
        self.fb.text(&st, x0 + lw + 36, y0 + 3, if blocked { WARN } else { TEXT_DIM }, 1);
        // demolish and purse buttons on the right
        if d.kind != SiteKind::Hall {
            self.panel_btn(FB_W - 16, y0 + 3, 14, 14, false, Act::Remove);
            let ic = sprites::icon(Icon::Demolish);
            self.fb.blit(&ic, FB_W - 14, y0 + 5);
        }
        if !s.built {
            // the plan: goods in and wanted
            let mut k = 0;
            for (slot, req) in d.build.iter().enumerate() {
                let (bx, by) = (x0 + k * 13, y0 + 16);
                self.fb.rect(bx, by, 12, 12, PANEL1);
                let gg = Req::Tags(req).icon_good();
                if gg != NO_GOOD {
                    self.hot(bx, by, 12, 12, good_and_source(gg));
                }
                match &s.got[slot] {
                    Some(it) => {
                        let ic = self.icon_of(it);
                        self.fb.blit(&ic, bx + 1, by + 1);
                    }
                    None => {
                        let g = Req::Tags(req).icon_good();
                        if g != NO_GOOD {
                            let ic = self.good_sprite(g);
                            let gh = ghostly(&ic);
                            self.fb.blit(&gh, bx + 1, by + 1);
                            if !self.b.makeable.get(g as usize).copied().unwrap_or(true) {
                                self.fb.frame(bx - 1, by - 1, 14, 14, BAD);
                            }
                        }
                    }
                }
                k += 1;
            }
            if s.build_left > 0 {
                let ic = sprites::icon(Icon::Hammer);
                self.fb.blit(&ic, x0, y0 + 32);
                let total = (d.build.len() as i32 * 30).max(75);
                self.fb.rect(x0 + 12, y0 + 35, 60, 3, INK);
                self.fb.rect(x0 + 12, y0 + 35, 60 * (total - s.build_left as i32) / total, 3, GOOD);
            }
            self.purse_btn(&s, x0 + lw + 8, y0 + 1);
            return;
        }
        match d.kind {
            SiteKind::Work => {
                // the recipes as icon buttons: click to pin one; AUTO lets the town choose
                let mut k = 0;
                let auto = s.pin.is_none();
                self.panel_btn(x0, y0 + 14, 14, 14, auto, Act::Auto);
                let a = sprites::icon(Icon::Auto);
                self.fb.blit(&a, x0 + 2, y0 + 16);
                for &g in d.recipes.iter() {
                    let (bx, by) = (x0 + 16 + (k % 19) * 15, y0 + 14 + (k / 19) * 15);
                    let on = s.pin == Some(g) || (auto && s.current == Some(g));
                    self.panel_btn(bx, by, 14, 14, on, Act::Recipe(g));
                    let ic = self.good_sprite(g);
                    if s.pin == Some(g) {
                        self.hot(bx, by, 14, 14, format!("ORDERED: {} MORE {} (CLICK FOR 6 MORE)", s.order_left, GOODS[g as usize].name));
                    }
                    if sim::feasible(&self.b, d, g) {
                        self.fb.blit(&ic, bx + 2, by + 2);
                    } else {
                        let gh = ghostly(&ic);
                        self.fb.blit(&gh, bx + 2, by + 2);
                    }
                    k += 1;
                }
                // what's loaded, what's missing, tools, output waiting
                let row = y0 + 14 + ((k + 18) / 19).max(1) * 15 + 1;
                if let Some(g) = s.current {
                    let gd = &GOODS[g as usize];
                    let mut x = x0;
                    for (slot, req) in gd.ins.iter().enumerate() {
                        let gg = Req::Tags(req).icon_good();
                        if gg != NO_GOOD {
                            self.hot(x, row, 11, 11, good_and_source(gg));
                        }
                        match s.hopper.get(slot).and_then(|h| h.as_ref()) {
                            Some(it) => {
                                let ic = self.icon_of(it);
                                self.fb.blit(&ic, x, row);
                            }
                            None => {
                                let gg = Req::Tags(req).icon_good();
                                if gg != NO_GOOD {
                                    let ic = self.good_sprite(gg);
                                    let gh = ghostly(&ic);
                                    self.fb.blit(&gh, x, row);
                                }
                            }
                        }
                        x += 11;
                        if x > FB_W - 60 {
                            break;
                        }
                    }
                    let arrow = sprites::icon(Icon::Arrow);
                    self.fb.blit(&arrow, x + 1, row);
                    let ic = self.good_sprite(g);
                    self.fb.blit(&ic, x + 12, row);
                    if let Some(j) = &s.job {
                        self.fb.rect(x + 24, row + 4, 30, 3, INK);
                        self.fb.rect(x + 24, row + 4, 30 * (j.total - j.left) as i32 / j.total.max(1) as i32, 3, GOOD);
                    }
                    // tools: lent (dim) or hung
                    let mut tx = x + 58;
                    for req in gd.tools.iter() {
                        let gg = Req::Tags(req).icon_good();
                        let lent = d.lends.iter().any(|l| req.iter().all(|t| l.contains(t)));
                        let hung = s.tools.iter().find(|t| t.matches(req));
                        if gg != NO_GOOD && tx < FB_W - 12 {
                            let t = format!("TOOL {}", if lent { "(KEPT HERE)".to_string() } else { good_and_source(gg) });
                            self.hot(tx, row, 11, 11, t);
                            let ic = match hung {
                                Some(t) => self.icon_of(t),
                                None => self.good_sprite(gg),
                            };
                            if lent || hung.is_some() {
                                self.fb.blit(&ic, tx, row);
                            } else {
                                let gh = ghostly(&ic);
                                self.fb.blit(&gh, tx, row);
                                self.fb.frame(tx - 1, row - 1, 12, 12, BAD);
                            }
                        }
                        tx += 11;
                    }
                }
                self.fb.text(&format!("{}", s.made), FB_W - 40, y0 + 6, TEXT_DIM, 1);
                self.purse_btn(&s, x0 + lw + 8, y0 + 1);
            }
            SiteKind::Field => {
                let auto = !s.crop_pin;
                self.panel_btn(x0, y0 + 14, 14, 14, auto, Act::Auto);
                let a = sprites::icon(Icon::Auto);
                self.fb.blit(&a, x0 + 2, y0 + 16);
                for (k, &g) in d.recipes.iter().enumerate() {
                    let (bx, by) = (x0 + 16 + (k as i32 % 19) * 15, y0 + 14 + (k as i32 / 19) * 15);
                    self.panel_btn(bx, by, 14, 14, s.crop == g, Act::Crop(g));
                    let ic = self.good_sprite(g);
                    self.fb.blit(&ic, bx + 2, by + 2);
                }
                let ripe = s.plants.iter().filter(|p| s.crop != NO_GOOD && p.growth >= GOODS[s.crop as usize].time).count();
                let ic = sprites::icon(Icon::Leaf);
                self.fb.blit(&ic, x0, y0 + 34);
                self.fb.text(&format!("{ripe}/{}", s.plants.len()), x0 + 11, y0 + 35, TEXT, 1);
            }
            SiteKind::Store | SiteKind::Drop => {
                let selling = d.accepts == "any";
                if selling {
                    // the market: every good the town has made, click to sell it
                    let known: Vec<u16> = (0..GOODS.len() as u16).filter(|g| self.w.known[*g as usize]).collect();
                    let per = 25;
                    let pages = (known.len() + per * 2 - 1) / (per * 2);
                    let page = self.market_page.min(pages.saturating_sub(1));
                    for (k, &g) in known.iter().skip(page * per * 2).take(per * 2).enumerate() {
                        let (bx, by) = (x0 + (k as i32 % per as i32) * 14, y0 + 14 + (k as i32 / per as i32) * 15);
                        let on = s.sell.contains(&g);
                        self.panel_btn(bx, by, 13, 14, on, Act::Sell(g));
                        let ic = self.good_sprite(g);
                        self.fb.blit(&ic, bx + 1, by + 2);
                    }
                    if known.is_empty() {
                        let ic = sprites::icon(Icon::Sell);
                        self.fb.blit(&ic, x0, y0 + 16);
                    }
                    // the peddler's tools, for renown
                    let px0 = FB_W - 8 * 14 - 20;
                    let c = sprites::icon(Icon::Renown);
                    self.fb.blit(&c, px0 - 12, y0 + 3);
                    for (k, id) in PEDDLER.iter().enumerate() {
                        let g = good(id);
                        let bx = px0 + k as i32 * 14;
                        let afford = self.w.renown >= peddler_price(g);
                        self.panel_btn(bx, y0 + 1, 13, 12, false, Act::Buy(g));
                        let ic = self.good_sprite(g);
                        if afford {
                            self.fb.blit(&ic, bx + 1, y0 + 2);
                        } else {
                            let gh = ghostly(&ic);
                            self.fb.blit(&gh, bx + 1, y0 + 2);
                        }
                    }
                    let _ = pages;
                } else {
                    let mut kinds: Vec<(u16, usize)> = vec![];
                    for it in &s.store {
                        if let Some(e) = kinds.iter_mut().find(|(g, _)| *g == it.g) {
                            e.1 += 1;
                        } else {
                            kinds.push((it.g, 1));
                        }
                    }
                    for (k, (g, n)) in kinds.iter().enumerate().take(18) {
                        let (bx, by) = (x0 + (k as i32 % 9) * 40, y0 + 15 + (k as i32 / 9) * 14);
                        let ic = self.good_sprite(*g);
                        self.fb.blit(&ic, bx, by);
                        self.fb.text(&format!("{n}"), bx + 12, by + 2, TEXT, 1);
                        self.hot(bx, by, 36, 11, GOODS[*g as usize].name);
                    }
                    if d.kind == SiteKind::Store {
                        self.fb.text(&format!("{}/{}", s.store.len(), d.slots), FB_W - 60, y0 + 6, TEXT_DIM, 1);
                    }
                }
            }
            SiteKind::Hall => {
                // the applicants: hire one for renown
                let apps: Vec<Folk> = self.w.applicants.clone();
                for (k, f) in apps.iter().enumerate() {
                    let (bx, by) = (x0 + k as i32 * 62, y0 + 14);
                    let cost = self.w.hire_cost(f.kind);
                    self.panel_btn(bx, by, 60, 32, false, Act::Hire(k));
                    let p = sprites::portrait(f.kind);
                    self.fb.blit(&p, bx + 2, by + 2);
                    let c = sprites::icon(Icon::Renown);
                    self.fb.blit(&c, bx + 20, by + 3);
                    self.fb.text(&format!("{cost}"), bx + 30, by + 4, if self.w.renown >= cost { ROOFY2 } else { BAD }, 1);
                    // their best stats as bars
                    for (si2, col) in [(0, RED2), (1, JADE2), (3, SKYBLUE), (5, ROOFY2)].iter() {
                        let v = f.stats[*si2];
                        self.fb.rect(bx + 20, by + 14 + *si2 as i32 * 0 + [0, 4, 0, 8, 0, 12][*si2] , v * 2, 2, *col);
                    }
                }
                // the tribute
                let (tg, tn, tgot) = self.w.tribute;
                let x = x0 + 4 * 62 + 4;
                let c = sprites::icon(Icon::Crown);
                self.fb.blit(&c, x, y0 + 16);
                if tg != NO_GOOD {
                    let ic = self.good_sprite(tg);
                    self.fb.blit(&ic, x + 11, y0 + 15);
                    self.fb.text(&format!("{tgot}/{tn}"), x + 24, y0 + 17, TEXT, 1);
                }
                let r = self.w.rank;
                for k in 0..(r.max(0)) {
                    let st = sprites::icon(Icon::Star);
                    self.fb.blit(&st, x + k * 10, y0 + 30);
                }
            }
            SiteKind::Home => {
                let res: Vec<Folk> = self.w.folk.iter().filter(|f| !f.gone && f.home == Some(si)).cloned().collect();
                for k in 0..d.beds as i32 {
                    let (bx, by) = (x0 + k * 20, y0 + 16);
                    self.fb.rect(bx, by, 18, 18, PANEL1);
                    if let Some(f) = res.get(k as usize) {
                        let p = sprites::portrait(f.kind);
                        self.fb.blit(&p, bx + 1, by + 1);
                        self.btns.push(Btn { x: bx, y: by, w: 18, h: 18, act: Act::Folk(f.id) });
                    } else {
                        let ic = sprites::icon(Icon::Bed);
                        self.fb.blit(&ic, bx + 5, by + 5);
                    }
                }
            }
            SiteKind::Plinth => {
                let ic = self.good_sprite(d.wants);
                self.fb.blit(&ic, x0, y0 + 16);
                for k in 0..d.count as i32 {
                    let done = (k as usize) < s.works.len();
                    let st = sprites::icon(if done { Icon::Star } else { Icon::Question });
                    self.fb.blit(&st, x0 + 14 + k * 11, y0 + 17);
                }
                if let Some(it) = s.works.last() {
                    let maker = self.w.folk.iter().find(|f| f.id == it.maker).map(|f| f.name.clone()).unwrap_or_default();
                    self.fb.text(&format!("{} {}", maker, quality_word(it.q)), x0, y0 + 32, TEXT_DIM, 1);
                }
            }
            SiteKind::Tower => {
                let k = self.w.folk.iter().find(|f| f.id == s.keeper).cloned();
                let ic = sprites::icon(Icon::Eye);
                self.fb.blit(&ic, x0, y0 + 16);
                if let Some(f) = k {
                    let p = sprites::portrait(f.kind);
                    self.fb.blit(&p, x0 + 12, y0 + 14);
                }
            }
            _ => {}
        }
    }

    fn purse_btn(&mut self, s: &Site, x: i32, y: i32) {
        self.panel_btn(x, y, 24, 11, s.purse > 0, Act::Purse);
        let c = sprites::icon(Icon::Renown);
        self.fb.blit(&c, x + 1, y + 1);
        self.fb.text(if s.purse > 0 { "!" } else { "+" }, x + 12, y + 2, TEXT, 1);
    }

    fn draw_folk_panel(&mut self, id: u32, x0: i32, y0: i32) {
        let Some(f) = self.w.folk.iter().find(|f| f.id == id).cloned() else {
            self.sel = Sel::None;
            return;
        };
        let p = sprites::portrait(f.kind);
        self.fb.blit(&p, x0, y0 + 4);
        let kd = kind_def(f.kind);
        self.fb.text(&f.name, x0 + 20, y0 + 4, TEXT, 1);
        self.fb.text(kd.name, x0 + 20, y0 + 13, TEXT_DIM, 1);
        // the six abilities as bars, coloured
        let cols = [RED2, JADE2, BRICK2, SKYBLUE, PURPLE, ROOFY2];
        for (k, v) in f.stats.iter().enumerate() {
            let y = y0 + 23 + k as i32 * 4;
            self.hot(x0, y, 40, 4, format!("{} {}", ["STRENGTH", "DEXTERITY", "CONSTITUTION", "INTELLIGENCE", "WISDOM", "CHARISMA"][k], v));
            self.fb.rect(x0, y, 40, 3, INK);
            self.fb.rect(x0, y, v * 2, 3, cols[k]);
        }
        // its skills: the best five, each as its most familiar good and a bar
        let mut best: Vec<(f32, u8)> = (0..SKILLS.len()).map(|s| (f.skills.applied(s as u8), s as u8)).collect();
        best.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        for (k, (v, s)) in best.iter().take(5).enumerate() {
            let g = GOODS.iter().position(|d| d.skill == *s).map(|i| i as u16).unwrap_or(NO_GOOD);
            let (bx, by) = (x0 + 110 + k as i32 * 34, y0 + 4);
            self.hot(bx, by, 32, 15, format!("{} {}{}", SKILLS[*s as usize].replace('_', " ").to_uppercase(), (v * 1000.0) as i32, if kd.likes.iter().any(|l| skill(l) == *s) { " (LIKES IT)" } else { "" }));
            if g != NO_GOOD {
                let ic = self.good_sprite(g);
                self.fb.blit(&ic, bx, by);
            }
            self.fb.rect(bx, by + 12, 30, 2, INK);
            self.fb.rect(bx, by + 12, (v * 30.0) as i32, 2, GOOD);
            if kd.likes.iter().any(|l| skill(l) == *s) {
                let h = sprites::icon(Icon::Heart);
                self.fb.blit(&h, bx + 13, by);
            }
        }
        // what it's doing, hungry, home
        if let Some(face) = self.job_face(&f) {
            self.face_icon(face, x0 + 110, y0 + 24);
        }
        self.hot(x0 + 128, y0 + 24, 20, 11, "FED (BELOW 0 IS HUNGRY)");
        self.hot(x0 + 158, y0 + 24, 12, 11, if f.home.is_some() { "HAS A BED" } else { "NO BED" });
        self.hot(x0 + 178, y0 + 24, 40, 11, "RENOWN EARNED FROM PURSES");
        self.hot(x0 + 108, y0 + 34, 12, 12, ability_name(kd.ability));
        let ic = sprites::icon(Icon::Food);
        self.fb.blit(&ic, x0 + 130, y0 + 25);
        self.fb.text(&format!("{}", f.fed), x0 + 141, y0 + 26, if f.fed < 0 { WARN } else { TEXT }, 1);
        let ic = sprites::icon(if f.home.is_some() { Icon::Bed } else { Icon::Warning });
        self.fb.blit(&ic, x0 + 160, y0 + 25);
        let ic = sprites::icon(Icon::Renown);
        self.fb.blit(&ic, x0 + 180, y0 + 25);
        self.fb.text(&format!("{}", f.earned as i64), x0 + 191, y0 + 26, TEXT_DIM, 1);
        for (k, h) in f.hands.iter().enumerate() {
            let ic = self.icon_of(h);
            self.fb.blit(&ic, x0 + 230 + k as i32 * 12, y0 + 24);
        }
        let ab = sprites::icon(ability_icon(kd.ability));
        self.fb.blit(&ab, x0 + 110, y0 + 36);
        let doing: String = self.doing(&f).chars().take(40).collect();
        self.fb.text(&doing, x0 + 124, y0 + 38, HILITE, 1);
    }

    fn draw_good_panel(&mut self, x: i32, y: i32, x0: i32, y0: i32) {
        let Some(it) = self.w.item(x, y).cloned() else {
            self.sel = Sel::None;
            return;
        };
        let ic = self.icon_of(&it);
        self.fb.blit(&ic, x0, y0 + 5);
        let mut name = String::new();
        for t in &it.carried {
            name.push_str(TAGS[*t as usize]);
            name.push(' ');
        }
        name.push_str(it.def().name);
        self.fb.text(&name, x0 + 14, y0 + 6, TEXT, 1);
        self.fb.text(quality_word(it.q), x0 + 14, y0 + 16, quality_col(it.q), 1);
        let c = sprites::icon(Icon::Renown);
        self.fb.blit(&c, x0 + 14, y0 + 26);
        self.fb.text(&format!("{}", it.renown()), x0 + 25, y0 + 27, ROOFY2, 1);
        self.fb.text(&format!("{}", it.weight as i32), x0 + 70, y0 + 27, TEXT_DIM, 1);
        if let Some(m) = self.w.folk.iter().find(|f| f.id == it.maker) {
            let p = sprites::portrait(m.kind);
            self.fb.blit(&p, x0 + 110, y0 + 22);
        }
        if it.def().food > 0 {
            let f = sprites::icon(Icon::Food);
            self.fb.blit(&f, x0 + 130, y0 + 26);
        }
    }

    fn draw_news(&mut self, n: &News, y: i32) {
        let icon = match n.icon {
            NewsIcon::Made => Icon::Hammer,
            NewsIcon::Sold => Icon::Sell,
            NewsIcon::Built => Icon::Build,
            NewsIcon::Joined => Icon::Folk,
            NewsIcon::Left => Icon::Cross,
            NewsIcon::Stolen => Icon::Heron,
            NewsIcon::Flooded => Icon::Flood,
            NewsIcon::Broke => Icon::Tool,
            NewsIcon::Work => Icon::Star,
            NewsIcon::Upkeep => Icon::Upkeep,
            NewsIcon::Tribute => Icon::Crown,
            NewsIcon::Starving => Icon::Food,
        };
        let w = 60;
        let x = FB_W / 2 - w / 2;
        self.fb.rect(x, y, w, 13, PANEL0);
        self.fb.frame(x, y, w, 13, TRIM);
        let s = sprites::icon(icon);
        self.fb.blit(&s, x + 2, y + 2);
        if n.good != NO_GOOD {
            let g = self.good_sprite(n.good);
            self.fb.blit(&g, x + 13, y + 1);
        }
        if n.renown != 0 {
            self.fb.text(&format!("{}{}", if n.renown > 0 { "+" } else { "" }, n.renown), x + 26, y + 3, if n.renown > 0 { ROOFY2 } else { BAD }, 1);
        }
        self.btns.push(Btn { x, y, w, h: 13, act: Act::Goto(n.x, n.y) });
        let what = match n.icon {
            NewsIcon::Made => "FIRST MADE",
            NewsIcon::Sold => "SOLD",
            NewsIcon::Built => "BUILT",
            NewsIcon::Joined => "A NEWCOMER",
            NewsIcon::Left => "SOMEONE LEFT",
            NewsIcon::Stolen => "A HERON STOLE",
            NewsIcon::Flooded => "WASHED AWAY",
            NewsIcon::Broke => "A TOOL BROKE",
            NewsIcon::Work => "A WORK OF HEAVEN",
            NewsIcon::Upkeep => "UPKEEP PAID",
            NewsIcon::Tribute => "THE COURT'S TRIBUTE",
            NewsIcon::Starving => "HUNGRY",
        };
        let t = if n.good != NO_GOOD { format!("{what}: {} (CLICK TO SEE)", GOODS[n.good as usize].name) } else { format!("{what} (CLICK TO SEE)") };
        self.hot(x, y, w, 13, t);
    }

    /// The chapter's goals, top left: each with its progress, the first unfinished one with a line
    /// on what to do next and an arrow at the button or building to use.
    fn draw_hints(&mut self) {
        if self.tut.done || self.tut.card.is_some() {
            return;
        }
        let ch = &campaign::CHAPTERS[self.tut.chapter];
        let goals: Vec<campaign::Goal> = ch.goals.to_vec();
        let next = goals.iter().copied().find(|g| !campaign::done(&self.w, *g));
        let (hint, target) = match next {
            Some(g) => self.goal_hint(g),
            None => (String::new(), None),
        };
        let w = 250;
        let (x, y) = (3, TOP + 3);
        let h = 13 + goals.len() as i32 * 10 + if hint.is_empty() { 0 } else { 11 };
        self.fb.rect(x, y, w, h, PANEL0);
        self.fb.frame(x, y, w, h, TRIM);
        self.fb.text(&format!("{}. {}", self.tut.chapter + 1, ch.title), x + 4, y + 3, ROOFY2, 1);
        for (k, g) in goals.iter().enumerate() {
            let gy = y + 13 + k as i32 * 10;
            let (have, need) = campaign::progress(&self.w, *g);
            let ok = have >= need;
            let mark = sprites::icon(if ok { Icon::Check } else { Icon::Arrow });
            self.fb.blit(&mark, x + 3, gy - 1);
            let t: String = campaign::text(*g).chars().take(32).collect();
            self.fb.text(&t, x + 14, gy, if ok { TEXT_DIM } else { TEXT }, 1);
            if need > 1 {
                let p = format!("{}/{}", have.min(need), need);
                self.fb.text(&p, x + w - 4 - Fb::text_width(&p, 1), gy, if ok { GOOD } else { TEXT_DIM }, 1);
            }
            self.hot(x, gy - 1, w, 10, "CLICK TO SEE WHERE");
            if let Some((tx, ty)) = self.goal_place(*g) {
                self.btns.push(Btn { x, y: gy - 1, w, h: 10, act: Act::Goto(tx, ty) });
            }
        }
        if !hint.is_empty() {
            let t: String = hint.chars().take(40).collect();
            self.fb.text(&t, x + 4, y + h - 10, HILITE, 1);
        }
        if let Some((ax, ay)) = target {
            let bob = (self.frame as i32 / 4) % 4;
            let bob = if bob > 2 { 4 - bob } else { bob };
            if let Some(bt) = self.btns.iter().find(|b| b.x + b.w / 2 == ax && b.y == ay).copied() {
                self.fb.frame(bt.x - 1, bt.y - 1, bt.w + 2, bt.h + 2, HILITE);
                // a wide row in the panel: point at it from the left
                if bt.y >= FB_H - PANEL && bt.w > 40 {
                    let a = sprites::icon(Icon::Arrow);
                    self.fb.blit(&a, bt.x - 11 - bob, bt.y + 1);
                    return;
                }
            }
            let a = sprites::icon(Icon::Arrow);
            let down = rotate_down(&a);
            if ay < TOP + 4 {
                let up = down.flipped_v();
                self.fb.blit(&up, ax - 4, TOP + 1 + bob);
            } else {
                self.fb.blit(&down, ax - 4, ay - 10 - bob);
            }
        }
    }

    /// Where on the map a goal is about (for jump-to).
    fn goal_place(&self, g: campaign::Goal) -> Option<(i32, i32)> {
        use campaign::Goal::*;
        let at = |id: &str| self.w.sites.iter().find(|s| !s.dead && s.d().id == id).map(|s| (s.x, s.y));
        match g {
            Build(id) => at(id),
            Make(id, _) => {
                let gg = good(id);
                self.w.sites.iter().find(|s| !s.dead && s.d().recipes.contains(&gg)).map(|s| (s.x, s.y))
            }
            Meals(_) => at("granary"),
            Hire(_) | Folk(_) => at("hall"),
            Sell(_) => at("market"),
            Works(_) => None,
        }
    }

    /// If a site is stuck for a good nothing in town makes, the building to lay out for it, as a hint.
    fn lacking_hint(&self, si: Option<usize>) -> Option<(String, Option<(i32, i32)>)> {
        let mine: Vec<u16> = self.b.blocked.iter().filter(|(_, bs)| si.map_or(true, |x| *bs == x)).map(|(r, _)| r.icon_good()).filter(|g| *g != NO_GOOD).collect();
        let g = *mine.first()?;
        let who = si.map(|x| self.w.sites[x].d().label.to_uppercase()).unwrap_or_else(|| "THE TOWN".into());
        let name = GOODS[g as usize].name.to_uppercase();
        match campaign::producer_of(g) {
            Some(id) => {
                let d = site(id);
                if self.w.sites.iter().any(|s| !s.dead && s.def == d) {
                    return Some((format!("{who} WAITS FOR {name}"), None));
                }
                let label = SITES[d].label.to_uppercase();
                let t = campaign::tab_of(id).unwrap_or(0);
                if !self.tab_open(t) {
                    return Some((format!("{name}: A {label} (LATER CHAPTER)"), None));
                }
                let target = if self.mode == Mode::Build(d) {
                    None
                } else if self.tab == Some(t) {
                    self.btns.iter().find(|b| b.act == Act::Pick(d)).map(|b| (b.x + b.w / 2, b.y))
                } else {
                    self.btns.iter().find(|b| b.act == Act::Tab(t)).map(|b| (b.x + b.w / 2, b.y))
                };
                Some((format!("NEEDS {name}: BUILD A {label}"), target))
            }
            None => Some((format!("{name} IS OUT OF REACH: BUILD A BRIDGE"), None)),
        }
    }

    /// What to do next for a goal, and where to point.
    fn goal_hint(&self, g: campaign::Goal) -> (String, Option<(i32, i32)>) {
        use campaign::Goal::*;
        let btn = |act: Act| self.btns.iter().find(|b| b.act == act).map(|b| (b.x + b.w / 2, b.y));
        let on_map = |x: i32, y: i32, w: i32| -> Option<(i32, i32)> {
            let (sx, sy) = (x * TILE + w * TILE / 2 - self.cam.0, y * TILE - self.cam.1 + TOP - 6);
            (sx > 4 && sx < FB_W - 4 && sy > TOP + 10 && sy < TOP + VIEW_H).then_some((sx, sy))
        };
        let site_at = |id: &str| self.w.sites.iter().position(|s| !s.dead && s.d().id == id);
        match g {
            Build(id) => {
                let d = site(id);
                if let Some(si) = self.w.sites.iter().position(|s| !s.dead && s.d().id == id && !s.built) {
                    if let Some(h) = self.lacking_hint(Some(si)) {
                        return h;
                    }
                    let s = &self.w.sites[si];
                    let left = s.got.iter().filter(|x| x.is_none()).count();
                    let t = if left > 0 { format!("FOLK ARE BRINGING ITS GOODS ({left} TO GO)") } else { "FOLK ARE BUILDING IT".into() };
                    return (t, on_map(s.x, s.y, s.d().w));
                }
                if self.mode == Mode::Build(d) {
                    return ("CLICK ON GREEN GROUND TO LAY IT OUT".into(), None);
                }
                let t = campaign::tab_of(id).unwrap_or(0);
                if self.tab == Some(t) {
                    (format!("CLICK {}", SITES[d].label.to_uppercase()), btn(Act::Pick(d)))
                } else {
                    (format!("OPEN THE {} TAB, BOTTOM LEFT", ["TOWN", "LAND", "WOOD", "CLOTH", "FOOD", "FIRE", "WORKS", "WAYS"][t]), btn(Act::Tab(t)))
                }
            }
            Make(id, _) => {
                let gg = good(id);
                match self.w.sites.iter().position(|s| !s.dead && s.built && s.d().recipes.contains(&gg)) {
                    Some(si) => {
                        let s = &self.w.sites[si];
                        if s.pin == Some(gg) || s.current == Some(gg) {
                            if let Some(h) = self.lacking_hint(Some(si)) {
                                return h;
                            }
                            if s.current == Some(gg) && s.job.is_none() && s.waiting != NO_GOOD {
                                return (format!("WAITING FOR {}", GOODS[s.waiting as usize].name.to_uppercase()), on_map(s.x, s.y, s.d().w));
                            }
                            return ("YOUR FOLK ARE AT WORK ON IT".into(), on_map(s.x, s.y, s.d().w));
                        }
                        if self.sel == Sel::Site(si) {
                            ("CLICK ITS ICON TO ORDER SIX".into(), btn(Act::Recipe(gg)))
                        } else {
                            (format!("CLICK THE {}", s.d().label.to_uppercase()), on_map(s.x, s.y, s.d().w))
                        }
                    }
                    None => ("FIRST BUILD WHERE IT'S MADE".into(), None),
                }
            }
            Meals(_) => ("FOLK FILL THE GRANARY THEMSELVES".into(), site_at("granary").and_then(|si| on_map(self.w.sites[si].x, self.w.sites[si].y, 3))),
            Hire(_) | Folk(_) => {
                let h = site_at("hall");
                if h.is_some() && self.sel == Sel::Site(h.unwrap()) {
                    ("CLICK A NEWCOMER. BUILD HOMES TOO".into(), btn(Act::Hire(0)))
                } else {
                    ("CLICK THE GATHERING HALL".into(), h.and_then(|si| on_map(self.w.sites[si].x, self.w.sites[si].y, 4)))
                }
            }
            Sell(_) => {
                let m = site_at("market");
                if m.is_some() && self.sel == Sel::Site(m.unwrap()) {
                    ("CLICK GOODS TO SELL THEM".into(), None)
                } else {
                    ("CLICK THE MARKET".into(), m.and_then(|si| on_map(self.w.sites[si].x, self.w.sites[si].y, 3)))
                }
            }
            Works(_) => ("CLICK THE STAR FOR THE WORKS".into(), Some((self.star_x + 4, TOP))),
        }
    }

    /// The decree and the chapter cards, over the town.
    fn draw_card(&mut self) {
        let Some(card) = self.tut.card else { return };
        for y in TOP..FB_H {
            for x in 0..FB_W {
                if (x + y) % 2 == 0 {
                    self.fb.pset(x, y, SHADOW);
                }
            }
        }
        let (w, h) = (360, 150);
        let (x, y) = ((FB_W - w) / 2, 70);
        self.fb.rect(x, y, w, h, PAPER1);
        self.fb.frame(x, y, w, h, INK);
        self.fb.frame(x + 2, y + 2, w - 4, h - 4, RED1);
        self.fb.rect(x, y, w, 4, RED1);
        self.fb.rect(x, y + h - 4, w, 4, RED1);
        let m = sprites::magistrate();
        self.fb.blit(&m, x + 12, y + 16);
        let tx = x + 46;
        let (title, lines): (String, Vec<String>) = match card {
            Card::Intro(0) => ("A DECREE FROM THE COURT".into(), vec![
                "OLD MAGISTRATE, THE EMPEROR SENDS YOU".into(),
                "TO THE MARSH OF NAIBIHPMA.".into(),
                "MAKE IT A PREFECTURE WORTHY OF HEAVEN.".into(),
            ]),
            Card::Intro(1) => ("YOU DO NOT GIVE ORDERS".into(), vec![
                "YOU LAY OUT THE TOWN AND HIRE ITS FOLK.".into(),
                "THEY CHOOSE THEIR OWN WORK: THEY GATHER,".into(),
                "PUSH EVERY GOOD TO WHERE IT IS WANTED,".into(),
                "AND MAKE IT, AT FIELDS AND WORKSHOPS.".into(),
            ]),
            Card::Intro(_) => ("WHAT THE COURT ASKS".into(), vec![
                "FEED YOUR FOLK AND HOUSE THEM, OR THEY GO.".into(),
                "PAY THEIR UPKEEP IN RENOWN, EARNED AT THE".into(),
                "MARKET. RAISE THE SEVEN WORKS OF HEAVEN.".into(),
                "FALL INTO DEBT TOO LONG AND YOU ARE DISMISSED.".into(),
            ]),
            Card::Debt(n) => ("A WARNING FROM THE COURT".into(), vec![
                format!("THE TREASURY IS IN DEBT: {} SEASON{} IN A ROW.", n, if n == 1 { "" } else { "S" }),
                if n >= 2 { "ONE MORE SEASON IN DEBT AND YOU ARE DISMISSED.".into() } else { "THREE SEASONS IN DEBT AND YOU ARE DISMISSED.".into() },
                "UPKEEP GROWS WITH YOUR FOLK. SELL GOODS AT THE MARKET (ORDER MORE AT THEIR WORKSHOPS), OR HIRE FEWER HANDS.".into(),
            ]),
            Card::Chapter => {
                let k = self.tut.chapter;
                let ch = &campaign::CHAPTERS[k];
                let mut v: Vec<String> = vec![];
                if k > 0 {
                    let prev = &campaign::CHAPTERS[k - 1];
                    if prev.reward > 0 {
                        v.push(format!("WELL DONE. THE COURT SENDS {} RENOWN.", prev.reward));
                    }
                    if prev.rank != ch.rank {
                        v.push(format!("YOU ARE NOW {}.", ch.rank));
                    }
                }
                v.push(ch.story[0].to_string());
                v.push(ch.story[1].to_string());
                for t in ch.opens {
                    v.push(format!("NEW BUILDINGS: {}", ["TOWN", "LAND", "WOOD AND STONE", "CLOTH", "FOOD", "FIRE", "WORKS OF HEAVEN", "WAYS"][*t]));
                }
                (format!("CHAPTER {}: {}", k + 1, ch.title), v)
            }
        };
        self.fb.text(&title, tx, y + 14, RED1, 1);
        let lines: Vec<String> = lines.iter().flat_map(|l| wrap(l, 50)).collect();
        for (k, l) in lines.iter().enumerate() {
            self.fb.text(l, tx, y + 30 + k as i32 * 11, INK, 1);
        }
        if let Card::Chapter = card {
            let ch = &campaign::CHAPTERS[self.tut.chapter];
            for (k, g) in ch.goals.iter().enumerate() {
                let gy = y + 30 + lines.len() as i32 * 11 + 5 + k as i32 * 10;
                let a = sprites::icon(Icon::Arrow);
                self.fb.blit(&a, tx, gy - 1);
                self.fb.text(&campaign::text(*g), tx + 12, gy, RED0, 1);
            }
        }
        let more = if self.frame % 40 < 28 { TEXT_DIM } else { PAPER0 };
        self.fb.text("CLICK TO GO ON", x + w - 92, y + h - 14, more, 1);
    }

    fn draw_title(&mut self) {
        // the marsh at dusk behind the title
        self.draw_map();
        for y in 0..FB_H {
            for x in 0..FB_W {
                if (x + y) % 2 == 0 {
                    self.fb.pset(x, y, SHADOW);
                }
            }
        }
        let t = "MARSHWORKS";
        self.fb.text_centered(t, FB_W / 2, 70, ROOFY2, 4);
        self.fb.text_centered("OF NAIBIHPMA", FB_W / 2, 104, TEXT, 2);
        let m = sprites::magistrate();
        self.fb.blit(&m, FB_W / 2 - 12, 130);
        // the folk in a row
        for (k, kd) in KIND_DEFS.iter().enumerate() {
            let s = sprites::creature(kd.kind, Pose::Walk, ((self.frame / 3) as usize + k) as u8, false);
            self.fb.blit(&s, FB_W / 2 - 11 * 14 / 2 + k as i32 * 14, 180 - s.h);
        }
        self.fb.text_centered("CLICK OR PRESS ENTER", FB_W / 2, 220, if self.frame % 40 < 30 { TEXT } else { TEXT_DIM }, 1);
        self.fb.text_centered("F2 SCANLINES  F9 FEEDBACK", FB_W / 2, 340, TEXT_DIM, 1);
    }

    fn draw_end(&mut self) {
        for y in 0..FB_H {
            for x in 0..FB_W {
                if (x + y) % 2 == 0 {
                    self.fb.pset(x, y, SHADOW);
                }
            }
        }
        let (title, col) = if self.w.won { ("THE WORKS OF HEAVEN", ROOFY2) } else { ("THE COURT DISMISSES YOU", BAD) };
        self.fb.text_centered(title, FB_W / 2, 80, col, 2);
        let rows: [(Icon, String); 6] = [
            (Icon::Star, format!("{}/7", self.w.works_done())),
            (Icon::Renown, format!("{}", self.w.earned_total)),
            (Icon::Folk, format!("{}", self.w.folk.iter().filter(|f| !f.gone).count())),
            (Icon::Hammer, format!("{}", self.w.stats.made)),
            (Icon::Heron, format!("{}", self.w.stats.stolen)),
            (Icon::Clock, format!("{}", self.w.day())),
        ];
        for (k, (ic, v)) in rows.iter().enumerate() {
            let s = sprites::icon(*ic);
            let (x, y) = (FB_W / 2 - 40, 120 + k as i32 * 16);
            self.fb.blit(&s, x, y);
            self.fb.text(v, x + 14, y + 1, TEXT, 1);
        }
        self.fb.text_centered("CLICK FOR A NEW MARSH", FB_W / 2, 240, TEXT_DIM, 1);
    }

    fn draw_feedback(&mut self, f: &(u8, String)) {
        let (x, y, w, h) = (FB_W / 2 - 120, FB_H / 2 - 40, 240, 80);
        self.fb.rect(x, y, w, h, PANEL0);
        self.fb.frame(x, y, w, h, TRIM);
        if f.0 == 3 {
            self.fb.text("NOTE (ENTER TO SEND)", x + 8, y + 8, TEXT, 1);
            let shown: String = f.1.chars().rev().take(36).collect::<Vec<_>>().into_iter().rev().collect();
            self.fb.text(&shown, x + 8, y + 26, HILITE, 1);
            if self.frame % 20 < 12 {
                self.fb.rect(x + 8 + Fb::text_width(&shown, 1) + 2, y + 26, 5, 7, HILITE);
            }
            return;
        }
        self.fb.text("FEEDBACK", x + 8, y + 8, TEXT, 1);
        for (k, label) in ["K KEEP", "C CHANGE", "D DROP", "N NOTE"].iter().enumerate() {
            let (bx, by) = (x + 8 + k as i32 * 57, y + 30);
            self.fb.bevel(bx, by, 54, 20, PANEL1, PANEL2, PANEL0);
            self.fb.text(label, bx + 4, by + 7, TEXT, 1);
            self.btns.push(Btn { x: bx, y: by, w: 54, h: 20, act: Act::Feedback(k as u8) });
        }
    }

    // ---- view-clipped drawing ------------------------------------------------------------------

    fn pset_view(&mut self, x: i32, y: i32, c: u8) {
        if y >= TOP && y < TOP + VIEW_H {
            self.fb.pset(x, y, c);
        }
    }

    fn rect_view(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y.max(TOP)..(y + h).min(TOP + VIEW_H) {
            for xx in x..x + w {
                self.fb.pset(xx, yy, c);
            }
        }
    }

    fn frame_view(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for k in 0..w {
            self.pset_view(x + k, y, c);
            self.pset_view(x + k, y + h - 1, c);
        }
        for k in 0..h {
            self.pset_view(x, y + k, c);
            self.pset_view(x + w - 1, y + k, c);
        }
    }

    fn dotted_view(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for k in 0..w {
            if k % 2 == 0 {
                self.pset_view(x + k, y, c);
                self.pset_view(x + k, y + h - 1, c);
            }
        }
        for k in 0..h {
            if k % 2 == 0 {
                self.pset_view(x, y + k, c);
                self.pset_view(x + w - 1, y + k, c);
            }
        }
    }

    fn blit_view(&mut self, s: &Sprite, x: i32, y: i32) {
        for yy in 0..s.h {
            let py = y + yy;
            if py < TOP || py >= TOP + VIEW_H {
                continue;
            }
            for xx in 0..s.w {
                let c = s.px[(yy * s.w + xx) as usize];
                if c != 0 {
                    self.fb.pset(x + xx, py, c);
                }
            }
        }
    }

    // ---- presenting -----------------------------------------------------------------------------

    pub fn present(&mut self, n: usize) -> &Vec<u8> {
        let pal = palette(self.frame, if self.screen == Screen::Title { 120 } else { self.w.darkness() });
        // the panels never darken: they're foreground colours
        self.fb.present(&mut self.out, n, self.scan, &pal);
        &self.out
    }

    /// The pointer sprite at scale n: RGBA, opaque or clear, with its size.
    pub fn cursor(&mut self, n: usize) -> (&Vec<u8>, usize, usize) {
        let rows = [
            "X..........",
            "XX.........",
            "XWX........",
            "XWWX.......",
            "XWWWX......",
            "XWWWWX.....",
            "XWWWWWX....",
            "XWWWWWWX...",
            "XWWWWWWWX..",
            "XWWWWXXXXX.",
            "XWXWWX.....",
            "XX.XWWX....",
            "X...XWX....",
            ".....XX....",
        ];
        let (w, h) = (rows[0].len(), rows.len());
        self.cur.clear();
        self.cur.resize(w * n * h * n * 4, 0);
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.chars().enumerate() {
                let c = match ch {
                    'X' => rgb(INK),
                    'W' => rgb(BUBBLE),
                    _ => continue,
                };
                for dy in 0..n {
                    for dx in 0..n {
                        let o = ((y * n + dy) * w * n + x * n + dx) * 4;
                        self.cur[o] = (c >> 16) as u8;
                        self.cur[o + 1] = (c >> 8) as u8;
                        self.cur[o + 2] = c as u8;
                        self.cur[o + 3] = 255;
                    }
                }
            }
        }
        (&self.cur, w * n, h * n)
    }
}

#[derive(Clone, Copy, Debug)]
enum Face {
    Good(u16),
    Icon(Icon),
}

fn site_face(d: usize) -> Face {
    let sd = &SITES[d];
    match sd.kind {
        SiteKind::Home => Face::Icon(Icon::Bed),
        SiteKind::Store => Face::Icon(Icon::Bin),
        SiteKind::Drop => match sd.accepts {
            "food" => Face::Icon(Icon::Food),
            "treat" => Face::Good(good("shaped_candy")),
            _ => Face::Icon(Icon::Sell),
        },
        SiteKind::Tower => Face::Icon(Icon::Eye),
        SiteKind::Road => Face::Icon(Icon::Road),
        SiteKind::Bridge => Face::Icon(Icon::Bridge),
        SiteKind::Dike => Face::Icon(Icon::Dike),
        SiteKind::Plinth => Face::Good(sd.wants),
        SiteKind::Hall => Face::Icon(Icon::Crown),
        _ => sd.recipes.first().map(|g| Face::Good(*g)).unwrap_or(Face::Icon(Icon::Hammer)),
    }
}

fn ability_name(a: Ability) -> &'static str {
    match a {
        Ability::QuickHands => "QUICK HANDS: CRAFTS FASTER",
        Ability::Watchful => "WATCHFUL: HERONS KEEP AWAY",
        Ability::Climber => "CLIMBER: GATHERS FROM PLANTS FASTER",
        Ability::Gills => "GILLS: AT HOME IN WATER",
        Ability::Fireborn => "FIREBORN: FIRE WORK FASTER",
        Ability::WorkSong => "WORK SONG: SPEEDS ITS NEIGHBOURS",
        Ability::StrongBack => "STRONG BACK: HEAVY GOODS SLOW IT LESS",
        Ability::LongMemory => "LONG MEMORY: FORGETS LESS",
        Ability::Scrounger => "SCROUNGER: SOMETIMES GATHERS MORE",
        Ability::Shoulder => "SHOULDER: PULLS FAST, THREE HANDS",
        Ability::Lumbering => "LUMBERING: CHEAP, EATS TWICE",
    }
}

fn ability_icon(a: Ability) -> Icon {
    match a {
        Ability::QuickHands => Icon::Clock,
        Ability::Watchful => Icon::Eye,
        Ability::Climber => Icon::Leaf,
        Ability::Gills => Icon::Flood,
        Ability::Fireborn => Icon::Sun,
        Ability::WorkSong => Icon::Speech,
        Ability::StrongBack => Icon::Fist,
        Ability::LongMemory => Icon::Scroll,
        Ability::Scrounger => Icon::Star,
        Ability::Shoulder => Icon::Fist,
        Ability::Lumbering => Icon::Food,
    }
}

/// A good's name and where it comes from, for hover names.
pub fn good_and_source(g: u16) -> String {
    let d = &GOODS[g as usize];
    let from = if !d.wild.is_empty() {
        "GATHERED IN THE WILD".to_string()
    } else if let Some(sd) = SITES.iter().find(|s| s.recipes.contains(&g)) {
        match sd.kind {
            SiteKind::Field => format!("GROWN IN A {}", sd.label),
            _ => format!("MADE AT THE {}", sd.label),
        }
    } else {
        String::new()
    };
    if from.is_empty() { d.name.to_string() } else { format!("{}: {}", d.name, from) }
}

pub fn quality_word(q: f32) -> &'static str {
    ["POOR", "PLAIN", "GOOD", "FINE", "EXCEPTIONAL", "MASTERWORK"][econ::quality_tier(q) as usize]
}

fn quality_col(q: f32) -> u8 {
    [TEXT_DIM, TEXT, GOOD, JADE2, ROOFY2, HILITE][econ::quality_tier(q) as usize]
}

/// A sprite dithered to half its pixels: a ghost of a good still wanted.
fn ghostly(s: &Sprite) -> Sprite {
    let mut o = s.clone();
    for y in 0..s.h {
        for x in 0..s.w {
            if (x + y) % 2 == 1 {
                o.px[(y * s.w + x) as usize] = 0;
            }
        }
    }
    o
}

/// Every other pixel of a sprite in each direction: a tool shown small in a hand. (A fixed 2:1
/// pick, never a filtered scale.)
fn half(s: &Sprite) -> Sprite {
    let mut o = Sprite::new((s.w + 1) / 2, (s.h + 1) / 2);
    for y in 0..o.h {
        for x in 0..o.w {
            o.px[(y * o.w + x) as usize] = s.get(x * 2, y * 2);
        }
    }
    o.outlined()
}

fn rotate_down(s: &Sprite) -> Sprite {
    // arrows are drawn pointing right: turn a quarter clockwise
    let mut o = Sprite::new(s.h, s.w);
    for y in 0..s.h {
        for x in 0..s.w {
            o.px[(x * o.w + (s.h - 1 - y)) as usize] = s.get(x, y);
        }
    }
    o
}

/// Split text into lines of at most `n` characters at spaces.
fn wrap(s: &str, n: usize) -> Vec<String> {
    let mut out = vec![];
    let mut line = String::new();
    for word in s.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > n {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn cos_i(deg: i32) -> i32 {
    // integer cosine x100 from a small table
    const T: [i32; 7] = [100, 87, 50, 0, -50, -87, -100];
    let d = deg.rem_euclid(360);
    if d <= 180 {
        T[(d / 30) as usize]
    } else {
        T[((360 - d) / 30) as usize]
    }
}

fn sin_i(deg: i32) -> i32 {
    cos_i(deg - 90)
}
