//! The game around the rules: input, the clock, sound cues, the feedback bar, and handing frames
//! and the pointer to the page.

use crate::art::{self, Art};
use crate::fb::Fb;
use crate::sim::{Ev, Order, Tower, World};

/// One input event, latched by the page in the order it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum In {
    Move(i32, i32),
    /// Mouse button (0 left, 1 middle, 2 right) down or up at logical pixel (x, y).
    Down(u8, i32, i32),
    Up(u8, i32, i32),
    /// Wheel notches: positive is towards the player (down).
    Wheel(i32),
    /// 1 Tab, 2 Enter, 3 Esc, 4 Backspace, 5-8 arrows (up down left right), 9 F2, 10-16 F3-F9,
    /// 17 Home; with Shift held or not.
    Key(u8, bool),
    Char(char),
}

/// Sound cues, as bits the page turns into sounds.
pub mod sfx {
    pub const CLICK: u32 = 1;
    pub const LAUNCH: u32 = 2;
    pub const LAND: u32 = 4;
    pub const TURN: u32 = 8;
    pub const MOVE: u32 = 16;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Btn {
    Pause,
    Note,
}

pub const BUTTONS: [(Btn, i32, i32); 2] = [(Btn::Pause, crate::fb::FB_W - 42, 4), (Btn::Note, crate::fb::FB_W - 22, 4)];
pub const BTN_SIZE: i32 = 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Feedback {
    Closed,
    Open,
    Typing(String),
    /// "Saved" shows for this many more frames.
    Sent(i32),
}

pub struct Game {
    pub world: World,
    pub fb: Fb,
    pub art: Art,
    /// Frames since the start (the clock for drawing; the world keeps its own).
    pub t: u32,
    pub mouse: (i32, i32),
    pub paused: bool,
    pub scanlines: bool,
    pub sfx: u32,
    /// Feedback entries (JSON) waiting for the page to post.
    pub outbox: Vec<String>,
    pub feedback: Feedback,
    /// Orders waiting for the next tick.
    pub orders: Vec<Order>,
    /// The guide line goes once the player has moved and turned the tower.
    pub moved: bool,
    pub turned: bool,
    /// The dirt, painted once.
    pub ground: Vec<u8>,
    out: Vec<u8>,
    cursor_px: Vec<u8>,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        Game {
            world: World::new(),
            fb: Fb::default(),
            art: Art::default(),
            t: 0,
            mouse: (-100, -100),
            paused: false,
            scanlines: true,
            sfx: 0,
            outbox: vec![],
            feedback: Feedback::Closed,
            orders: vec![],
            moved: false,
            turned: false,
            ground: crate::draw::paint_ground(seed as u32),
            out: vec![],
            cursor_px: vec![],
        }
    }

    /// The world stands still while paused or while a note is being written.
    pub fn running(&self) -> bool {
        !self.paused && matches!(self.feedback, Feedback::Closed | Feedback::Sent(_))
    }

    /// One 15 FPS frame: apply the latched orders, step the world, draw.
    pub fn frame(&mut self) {
        self.t += 1;
        if self.running() {
            for o in std::mem::take(&mut self.orders) {
                self.world.apply(&o);
            }
            self.world.step();
            for e in std::mem::take(&mut self.world.events) {
                self.sfx |= match e {
                    Ev::Launch(_) => sfx::LAUNCH,
                    Ev::Land(..) => sfx::LAND,
                };
            }
        }
        if let Feedback::Sent(n) = &mut self.feedback {
            *n -= 1;
            if *n <= 0 {
                self.feedback = Feedback::Closed;
            }
        }
        crate::draw::draw(self);
    }

    /// The tower as it will be once the waiting orders apply (what the player sees and aims).
    pub fn tower(&self, i: usize) -> Option<Tower> {
        let mut w = World { towers: self.world.towers.clone(), ..World::default() };
        for o in &self.orders {
            w.apply(o);
        }
        w.towers.get(i).cloned()
    }

    fn order(&mut self, o: Order) {
        match o {
            Order::Turn(..) => {
                self.turned = true;
                self.sfx |= sfx::TURN;
            }
            Order::Move(..) => {
                self.moved = true;
                self.sfx |= sfx::MOVE;
            }
        }
        self.orders.push(o);
        // While stopped, orders apply at once, so turning and moving still show.
        if !self.running() {
            for o in std::mem::take(&mut self.orders) {
                self.world.apply(&o);
            }
        }
    }

    pub fn push(&mut self, i: In) {
        if let In::Move(x, y) = i {
            self.mouse = (x, y);
        }
        if self.feedback_input(&i) {
            return;
        }
        match i {
            In::Move(..) | In::Up(..) => {}
            In::Down(0, x, y) => self.click(x, y),
            In::Down(..) => {}
            In::Wheel(d) => {
                if d != 0 {
                    self.order(Order::Turn(0, d.signum()));
                }
            }
            In::Key(9, _) => self.scanlines = !self.scanlines,
            In::Key(16, _) => self.press(Btn::Note),
            In::Key(..) => {}
            In::Char(c) => match c {
                ' ' => self.press(Btn::Pause),
                'q' => self.order(Order::Turn(0, 1)),
                'Q' => self.order(Order::Turn(0, -1)),
                _ => {}
            },
        }
    }

    /// The tower under logical pixel (x, y), if any: the drum's outline box.
    pub fn tower_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.world.towers.len()).rev().find(|&i| {
            let tw = self.tower(i).unwrap();
            x >= tw.x - 10 && x < tw.x + 10 && y >= tw.y - 15 && y < tw.y + 6
        })
    }

    pub fn button_at(&self, x: i32, y: i32) -> Option<Btn> {
        BUTTONS
            .iter()
            .find(|(_, bx, by)| x >= *bx && y >= *by && x < bx + BTN_SIZE && y < by + BTN_SIZE)
            .map(|(b, ..)| *b)
    }

    fn click(&mut self, x: i32, y: i32) {
        if let Some(b) = self.button_at(x, y) {
            self.press(b);
        } else if let Some(i) = self.tower_at(x, y) {
            self.order(Order::Turn(i, 1));
        } else {
            self.order(Order::Move(0, x, y));
        }
    }

    pub fn press(&mut self, b: Btn) {
        self.sfx |= sfx::CLICK;
        match b {
            Btn::Pause => self.paused = !self.paused,
            Btn::Note => self.feedback = Feedback::Open,
        }
    }

    // ---- feedback -------------------------------------------------------------------------

    fn feedback_input(&mut self, i: &In) -> bool {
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
                    In::Down(0, x, y) => match crate::draw::feedback_button(*x, *y) {
                        Some(0) => self.send_feedback("keep", ""),
                        Some(1) => self.send_feedback("change", ""),
                        Some(2) => self.send_feedback("drop", ""),
                        Some(3) => self.feedback = Feedback::Typing(String::new()),
                        Some(_) => self.feedback = Feedback::Closed,
                        None => {}
                    },
                    _ => {}
                }
                true
            }
            Feedback::Typing(mut s) => {
                match i {
                    In::Char(c) if s.len() < 300 => {
                        s.push(*c);
                        self.feedback = Feedback::Typing(s);
                    }
                    In::Key(4, _) => {
                        s.pop();
                        self.feedback = Feedback::Typing(s);
                    }
                    In::Key(2, _) => self.send_feedback("note", &s),
                    In::Key(3, _) => self.feedback = Feedback::Open,
                    _ => {}
                }
                true
            }
        }
    }

    fn send_feedback(&mut self, kind: &str, text: &str) {
        let esc: String = text
            .chars()
            .flat_map(|c| match c {
                '"' => vec!['\\', '"'],
                '\\' => vec!['\\', '\\'],
                c if (c as u32) < 32 => vec![' '],
                c => vec![c],
            })
            .collect();
        self.outbox.push(format!("{{\"kind\":\"{kind}\",\"text\":\"{esc}\",\"state\":\"{}\"}}", self.state_line()));
        self.feedback = Feedback::Sent(30);
        self.sfx |= sfx::CLICK;
    }

    /// One line of game state for feedback notes.
    pub fn state_line(&self) -> String {
        let w = &self.world;
        let towers: Vec<String> = w.towers.iter().map(|t| format!("({},{}) facing {}", t.x, t.y, t.face)).collect();
        format!("tick {} towers {} discs in the air {}", w.t, towers.join(" "), w.discs.len())
    }

    // ---- for the page -----------------------------------------------------------------------

    pub fn present(&mut self, n: usize) -> &[u8] {
        let pal = art::palette();
        self.fb.present(&mut self.out, n, self.scanlines, &pal);
        &self.out
    }

    /// The pointer as RGBA at scale `n`: each logical pixel an n x n block, fully opaque or clear.
    pub fn cursor(&mut self, n: usize) -> (&[u8], usize, usize) {
        let s = self.art.get("pointer").clone();
        let pal = art::palette();
        let (w, h) = (s.w as usize * n, s.h as usize * n);
        let mut px = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let c = s.px[(y / n) * s.w as usize + x / n];
                if c != 0 {
                    let v = pal[c as usize];
                    px[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
                }
            }
        }
        self.cursor_px = px;
        (&self.cursor_px, w, h)
    }

    pub fn typing(&self) -> bool {
        matches!(self.feedback, Feedback::Typing(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(g: &mut Game, x: i32, y: i32) {
        g.push(In::Move(x, y));
        g.push(In::Down(0, x, y));
        g.push(In::Up(0, x, y));
    }

    #[test]
    fn clicking_ground_moves_the_tower_and_clicking_it_turns_it() {
        let mut g = Game::new(1);
        click(&mut g, 300, 100);
        g.frame();
        assert_eq!((g.world.towers[0].x, g.world.towers[0].y), (300, 100));
        let face = g.world.towers[0].face;
        click(&mut g, 300, 96);
        g.frame();
        assert_eq!(g.world.towers[0].face, (face + 1) % 8);
        g.push(In::Wheel(-1));
        g.push(In::Char('q'));
        g.push(In::Char('Q'));
        g.frame();
        assert_eq!(g.world.towers[0].face, face);
        assert!(g.moved && g.turned);
    }

    #[test]
    fn pause_stops_the_world_but_not_the_controls() {
        let mut g = Game::new(1);
        g.push(In::Char(' '));
        let t = g.world.t;
        g.frame();
        assert_eq!(g.world.t, t);
        g.push(In::Char('q'));
        assert_eq!(g.world.towers[0].face, 3);
        click(&mut g, BUTTONS[0].1 + 5, BUTTONS[0].2 + 5);
        g.frame();
        assert_eq!(g.world.t, t + 1);
    }

    #[test]
    fn the_tower_lobs_discs_on_its_own() {
        let mut g = Game::new(1);
        let mut launched = 0;
        let mut landed = 0;
        for _ in 0..200 {
            g.frame();
            let s = std::mem::take(&mut g.sfx);
            launched += (s & sfx::LAUNCH != 0) as i32;
            landed += (s & sfx::LAND != 0) as i32;
        }
        assert!(launched >= 4 && landed >= 2, "{launched} {landed}");
    }

    #[test]
    fn feedback_goes_to_the_outbox() {
        let mut g = Game::new(1);
        g.push(In::Key(16, false));
        g.push(In::Char('n'));
        for c in "slow \"disc\"".chars() {
            g.push(In::Char(c));
        }
        g.push(In::Key(2, false));
        assert_eq!(g.outbox.len(), 1);
        assert!(g.outbox[0].contains("\\\"disc\\\""), "{}", g.outbox[0]);
        assert!(g.outbox[0].contains("\"kind\":\"note\""));
    }
}
