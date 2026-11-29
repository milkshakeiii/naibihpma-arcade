//! Buildings: a small kit of Ming architecture (upswept tile roofs, plaster walls, red pillars,
//! paper lattice windows, lanterns, chimneys and smoke) composed into every site, each showing its
//! trade at the front. Fields, roads, bridges and dikes are ground tiles with no hull.
use super::kit::*;
use super::TILE;
use crate::art::*;
use crate::defs::*;

/// A building being painted: `s` is the body (hulled at the end), `o` the unhulled overlay of
/// smoke and spilled light, in the hulled sprite's coordinates.
struct C {
    s: Sprite,
    o: Sprite,
    lit: bool,
    f: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    Grey,
    Jade,
    Gold,
    Thatch,
}

fn roof_cols(r: Roof) -> (u8, u8, u8) {
    match r {
        Roof::Grey => (ROOFG0, ROOFG1, ROOFG2),
        Roof::Jade => (ROOFJ0, ROOFJ1, ROOFJ2),
        Roof::Gold => (ROOFY0, ROOFY1, ROOFY2),
        Roof::Thatch => (THATCH0, THATCH1, PAPER0),
    }
}

impl C {
    /// A canvas for a site `w` x `h` tiles with `rise` px above the footprint.
    fn new(w: i32, h: i32, rise: i32, f: u32, lit: bool) -> C {
        let (cw, ch) = (w * TILE - 2, h * TILE + rise - 2);
        C { s: Sprite::new(cw, ch), o: Sprite::new(cw + 2, ch + 2), lit, f }
    }
    fn w(&self) -> i32 {
        self.s.w
    }
    fn h(&self) -> i32 {
        self.s.h
    }
    fn finish(self) -> Sprite {
        let mut out = self.s.outlined();
        out.blit(&self.o, 0, 0);
        out
    }

    /// A Ming hip roof seen from above the front: the ridge two-fifths of the way down, the
    /// back slope above it, hip faces at the ends, the big front slope below with tile channels
    /// running down to a row of round tile ends, and the eave corners swept up. Leave 2 px either
    /// side of x0..x1 for the upswept corners.
    fn roof(&mut self, x0: i32, x1: i32, top: i32, eave: i32, r: Roof) {
        let (d, m, l) = roof_cols(r);
        let thatch = r == Roof::Thatch;
        let hgt = (eave - top).max(2);
        let w = x1 - x0 + 1;
        let yr = (hgt * 2 / 5).max(1);
        let inset = (w / 4).min(hgt).max(1);
        let hip = |t: i32| -> i32 {
            // how far in the hip line is at row t (0 at the eaves, `inset` at the ridge)
            if t <= yr {
                inset * t / yr
            } else {
                inset * (hgt - t) / (hgt - yr).max(1)
            }
        };
        for y in top..=eave {
            let t = y - top;
            // the back corners round off
            let cut = if t == 0 { 2 } else if t == 1 { 1 } else { 0 };
            let hx = hip(t);
            for x in x0 + cut..=x1 - cut {
                let c = if thatch {
                    let base = if x < x0 + hx {
                        l
                    } else if x > x1 - hx || t < yr {
                        d
                    } else {
                        m
                    };
                    if (y * 3 + x / 2) % 4 == 0 { d } else if base == m && (x * 7 + y * 3) % 6 == 0 { l } else { base }
                } else if x == x0 + hx || x == x1 - hx {
                    d
                } else if x < x0 + hx {
                    if (x + y) % 3 == 0 { m } else { l }
                } else if x > x1 - hx {
                    if (x + y) % 3 == 0 { INK } else { d }
                } else if t < yr {
                    if (x - x0) % 3 == 0 { d } else { m }
                } else if (x - x0) % 3 == 0 {
                    d
                } else if (x - x0) % 3 == 1 && t < yr + 3 {
                    l
                } else {
                    m
                };
                self.s.set(x, y, c);
            }
        }
        // the ridge beam, its curled ends
        let (rx0, rx1) = (x0 + inset, x1 - inset);
        let ry = top + yr;
        if thatch {
            self.s.rect(rx0 - 1, ry - 1, rx1 - rx0 + 3, 2, d);
            self.s.rect(rx0, ry - 1, rx1 - rx0 + 1, 1, m);
        } else {
            self.s.rect(rx0, ry - 1, rx1 - rx0 + 1, 2, d);
            self.s.rect(rx0 + 1, ry - 1, rx1 - rx0 - 1, 1, l);
            for (x, dir) in [(rx0, -1), (rx1, 1)] {
                self.s.set(x, ry - 2, d);
                self.s.set(x - dir, ry - 3, d);
                self.s.set(x - dir, ry - 2, m);
            }
            // the front eave: round tile ends and a shadow
            for x in x0..=x1 {
                self.s.set(x, eave, if (x - x0) % 3 == 1 { l } else { d });
            }
            // upswept corners, front and back
            for (x, dir) in [(x0, -1), (x1, 1)] {
                self.s.set(x + dir, eave - 1, m);
                self.s.set(x + dir, eave, d);
                self.s.set(x + 2 * dir, eave - 2, l);
                self.s.set(x + 2 * dir, eave - 1, d);
                self.s.set(x + 2 * dir, eave - 3, d);
                self.s.set(x + dir, top + 1, d);
            }
        }
        if thatch {
            for x in x0..=x1 {
                self.s.set(x, eave, if x % 2 == 0 { d } else { m });
                if x % 3 == 0 {
                    self.s.set(x, eave + 1, d);
                }
            }
        }
    }

    /// White plaster wall with a grey stone plinth and a shaded top under the eave.
    fn wall(&mut self, x0: i32, x1: i32, y0: i32, y1: i32) {
        self.s.rect(x0, y0, x1 - x0 + 1, y1 - y0 + 1, WALL2);
        self.s.rect(x0, y0, x1 - x0 + 1, 1, WALL0);
        self.s.dither_rect(x0, y0 + 1, x1 - x0 + 1, 1, WALL2, WALL1);
        self.s.rect(x0, y1 - 1, x1 - x0 + 1, 2, STONE1);
        self.s.rect(x0, y1, x1 - x0 + 1, 1, STONE0);
        for x in (x0 + 2..x1).step_by(4) {
            self.s.set(x, y1 - 1, STONE2);
        }
    }

    /// Red lacquer pillars at the given xs.
    fn pillars(&mut self, xs: &[i32], y0: i32, y1: i32) {
        for &x in xs {
            self.s.rect(x, y0, 1, y1 - y0 + 1, RED1);
            self.s.set(x, y0, RED0);
            self.s.set(x, y1, STONE0);
        }
    }

    /// Dark open interior under the eaves.
    fn interior(&mut self, x0: i32, x1: i32, y0: i32, y1: i32) {
        self.s.rect(x0, y0, x1 - x0 + 1, y1 - y0 + 1, WOOD0);
        self.s.rect(x0, y0, x1 - x0 + 1, 1, PANEL0);
        self.s.rect(x0, y1, x1 - x0 + 1, 1, WOOD1);
    }

    /// A paper lattice window, glowing when lit.
    fn window(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let pane = if self.lit { WINDOW } else { PAPER1 };
        self.s.rect(x - 1, y - 1, w + 2, h + 2, RED0);
        self.s.rect(x, y, w, h, pane);
        for yy in y..y + h {
            for xx in x..x + w {
                if (xx - x) % 2 == 1 && (yy - y) % 2 == 1 {
                    self.s.set(xx, yy, if self.lit { LANTERN1 } else { PAPER0 });
                }
            }
        }
        if self.lit {
            // light spilling below the sill
            for xx in x..x + w {
                if xx % 2 == 0 {
                    self.o.set(xx + 1, y + h + 2, WINDOW);
                }
            }
        }
    }

    /// A red double door with gold studs.
    fn door(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.s.rect(x - 1, y - 1, w + 2, h + 1, WOOD0);
        self.s.rect(x, y, w, h, RED1);
        self.s.rect(x + w / 2, y, 1, h, RED0);
        if w >= 4 {
            for yy in (y + 1..y + h - 1).step_by(2) {
                self.s.set(x + 1, yy, GOLDYEL);
                self.s.set(x + w - 2, yy, GOLDYEL);
            }
        }
        if self.lit {
            self.s.rect(x + w / 2, y + 1, 1, h - 1, WINDOW);
        }
    }

    /// An open doorway, warm inside at night.
    fn doorway(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.s.rect(x - 1, y - 1, w + 2, h + 1, WOOD1);
        self.s.rect(x, y, w, h, if self.lit { LANTERN1 } else { WOOD0 });
        if self.lit {
            self.s.rect(x, y, w, 1, LANTERN0);
        }
    }

    /// A red paper lantern hanging from (x, y).
    fn lantern(&mut self, x: i32, y: i32) {
        self.s.set(x, y, INK);
        self.s.rect(x - 1, y + 1, 3, 3, LANTERN0);
        self.s.set(x, y + 2, LANTERN1);
        self.s.set(x - 1, y + 1, RED1);
        self.s.set(x + 1, y + 3, RED1);
        self.s.set(x, y + 4, GOLDYEL);
        if self.lit {
            self.s.rect(x - 1, y + 2, 3, 1, LANTERN1);
            self.o.set(x, y + 7, LANTERN0);
            self.o.set(x + 2, y + 7, LANTERN0);
        }
    }

    /// Smoke rising from (x, y): puffs drifting up and right as frames pass.
    fn smoke(&mut self, x: i32, y: i32) {
        for k in 0..3 {
            let age = ((self.f / 3 + k * 5) % 15) as i32;
            let py = y - age;
            let px = x + age / 4;
            if py < 0 {
                continue;
            }
            let c = if age < 5 { SMOKE0 } else if age < 10 { SMOKE1 } else { SMOKE2 };
            let r = if age < 3 { 1 } else if age < 9 { 2 } else { 3 };
            for dy in -r..=r {
                for dx in -r..=r {
                    let inside = dx * dx + dy * dy <= r * r;
                    let solid = age < 9 || (px + dx + py + dy) & 1 == 0;
                    if inside && solid {
                        self.o.set(px + dx + 1, py + dy + 1, c);
                    }
                }
            }
        }
    }

    /// A patch of fire (the palette cycles it).
    fn fire(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y..y + h {
            for xx in x..x + w {
                let k = (hash(xx, yy, 5) % 3) as u8;
                let c = if yy == y + h - 1 { FIRE0 } else { FIRE0 + k };
                self.s.set(xx, yy, c);
            }
        }
    }

    /// A wooden bench or table: top, front apron and legs.
    fn bench(&mut self, x: i32, y: i32, w: i32, legs: i32) {
        self.s.rect(x, y, w, 2, WOOD3);
        self.s.rect(x, y + 1, w, 1, WOOD2);
        self.s.rect(x, y + 2, w, 1, WOOD1);
        for lx in [x + 1, x + w - 2] {
            self.s.rect(lx, y + 3, 1, legs, WOOD0);
        }
    }

    /// A round vat of coloured liquid (staves and hoops).
    fn vat(&mut self, x: i32, y: i32, liquid: u8, hi: u8) {
        self.s.rect(x, y, 7, 6, WOOD2);
        self.s.rect(x, y + 5, 7, 1, WOOD1);
        self.s.rect(x, y + 2, 7, 1, IRON0);
        self.s.rect(x + 1, y, 5, 1, liquid);
        self.s.set(x + 2, y, hi);
        self.s.set(x, y + 3, WOOD3);
        self.s.rect(x + 1, y - 1, 5, 1, WOOD1);
        self.s.set(x + 2, y - 1, liquid);
        self.s.set(x + 3, y - 1, liquid);
    }

    /// A glazed storage jar.
    fn jar(&mut self, x: i32, y: i32, c: u8, hi: u8) {
        self.s.rect(x + 1, y, 2, 1, c);
        self.s.rect(x, y + 1, 4, 3, c);
        self.s.set(x, y + 1, hi);
        self.s.rect(x + 1, y + 4, 2, 1, c);
    }

    /// Cloth hung to dry on a pole between two posts.
    fn drying_line(&mut self, x: i32, y: i32, w: i32, cloths: &[u8]) {
        self.s.rect(x, y, w, 1, WOOD2);
        self.s.rect(x, y, 1, 10, WOOD1);
        self.s.rect(x + w - 1, y, 1, 10, WOOD1);
        for (i, &c) in cloths.iter().enumerate() {
            let cx = x + 2 + i as i32 * 3;
            if cx + 2 > x + w - 1 {
                break;
            }
            let len = 5 + (i % 2) as i32;
            self.s.rect(cx, y + 1, 2, len, c);
        }
    }

    /// A spoked wheel (spinning wheel, mill wheel) turning with the frame.
    fn wheel(&mut self, cx: i32, cy: i32, r: i32, rim: u8, spoke: u8, turn: bool) {
        for a in 0..32 {
            let (x, y) = circle_pt(cx, cy, r, a);
            self.s.set(x, y, rim);
        }
        let k = if turn { (self.f / 2 % 4) as i32 } else { 0 };
        for i in 0..4 {
            let (x, y) = circle_pt(cx, cy, r - 1, i * 4 + k);
            self.s.line(cx, cy, x, y, spoke);
            let (x, y) = circle_pt(cx, cy, r - 1, i * 4 + k + 16);
            self.s.line(cx, cy, x, y, spoke);
        }
        self.s.set(cx, cy, INK);
    }

    /// A low stone platform with steps.
    fn platform(&mut self, x0: i32, x1: i32, y: i32, h: i32) {
        self.s.rect(x0, y, x1 - x0 + 1, h, STONE2);
        self.s.rect(x0, y, x1 - x0 + 1, 1, STONE3);
        self.s.rect(x0, y + h - 1, x1 - x0 + 1, 1, STONE1);
        for x in (x0 + 3..x1).step_by(5) {
            self.s.rect(x, y + 1, 1, h - 1, STONE1);
        }
    }

    /// A plaque over a door: a black board with gold characters.
    fn plaque(&mut self, x: i32, y: i32, w: i32) {
        self.s.rect(x, y, w, 3, BLACKDYE);
        for xx in (x + 1..x + w - 1).step_by(2) {
            self.s.set(xx, y + 1, GOLDYEL);
        }
        self.s.rect(x, y + 3, w, 1, RED0);
    }
}

/// One of 32 points around a circle of radius r (integer, from a small sine table).
fn circle_pt(cx: i32, cy: i32, r: i32, a: i32) -> (i32, i32) {
    fn sin128(i: i32) -> i32 {
        const T: [i32; 9] = [0, 25, 49, 71, 90, 106, 118, 125, 128];
        let i = i.rem_euclid(32);
        match i {
            0..=8 => T[i as usize],
            9..=16 => T[(16 - i) as usize],
            17..=24 => -T[(i - 16) as usize],
            _ => -T[(32 - i) as usize],
        }
    }
    let (sn, cs) = (sin128(a), sin128(a + 8));
    let rd = |v: i32| (r * v + 64 * v.signum()) / 128;
    (cx + rd(cs), cy + rd(sn))
}

pub fn building(site: usize, f: u32, lit: bool) -> Sprite {
    let sd = &SITES[site];
    let (w, h) = (sd.w, sd.h);
    let s = match sd.id {
        "hall" => hall(f, lit),
        "workbench" => workbench(f, lit),
        "builders_bench" => builders_bench(f, lit),
        "mason_bench" => mason_bench(f, lit),
        "bin" => bin(f, lit),
        "sawpit" => sawpit(f, lit),
        "granary" => granary(f, lit),
        "market" => market(f, lit),
        "hut" => hut(f, lit),
        "house" => house(f, lit),
        "courtyard" => courtyard(f, lit),
        "teahouse" => teahouse(f, lit),
        "watchtower" => watchtower(f, lit),
        "dike" => dike(),
        "bridge" => bridge(),
        "road" => road(),
        "paddy" | "field" | "fibre_field" | "grove" | "woodlot" => field(sd.id, w, h),
        "weavers_hut" => weavers_hut(f, lit),
        "cake_press" => cake_press(f, lit),
        "threshing_floor" => threshing_floor(f, lit),
        "salt_pans" => salt_pans(f, lit),
        "lime_pit" => lime_pit(f, lit),
        "charcoal_mound" => charcoal_mound(f, lit),
        "beehives" => beehives(f, lit),
        "kiln" => kiln(f, lit),
        "porcelain_tower" => pagoda(f, lit),
        "statue_plinth" => statue_plinth(),
        "court_barge" => barge(f, lit),
        "temple" => temple(f, lit),
        "palace_gate" => palace_gate(f, lit),
        _ => workshop(sd.id, w, h, f, lit),
    };
    debug_assert_eq!(s.w, w * TILE, "{}", sd.id);
    if s.h < h * TILE {
        bottom_in(&s, s.w, h * TILE)
    } else {
        s
    }
}

// ---- civic and homes ------------------------------------------------------------------------------

/// The Gathering Hall: the magistrate's yamen, a double-eaved hall on a stone platform with a
/// plaque, a red gate, lanterns and the great drum by the door.
fn hall(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(4, 3, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    c.platform(1, w - 2, g - 3, 4);
    // wall and pillars
    c.wall(4, w - 5, g - 17, g - 4);
    c.pillars(&[4, 11, 34, w - 5], g - 16, g - 4);
    c.door(19, g - 13, 8, 9);
    c.plaque(18, g - 17, 10);
    c.window(7, g - 12, 3, 5);
    c.window(14, g - 12, 3, 5);
    c.window(29, g - 12, 3, 5);
    c.window(37, g - 12, 3, 5);
    // lower and upper roofs with a bracket band between them
    c.roof(2, w - 3, 20, g - 18, Roof::Grey);
    c.s.rect(8, 15, w - 16, 5, RED1);
    for x in (9..w - 8).step_by(3) {
        c.s.set(x, 16, JADE1);
        c.s.set(x, 17, GOLDYEL);
    }
    c.s.rect(8, 19, w - 16, 1, RED0);
    c.roof(6, w - 7, 2, 15, Roof::Grey);
    // ridge ornaments
    c.s.set(w / 2, 1, GOLDYEL);
    c.s.rect(w / 2 - 1, 2, 3, 1, ROOFG2);
    c.lantern(6, g - 17);
    c.lantern(w - 7, g - 17);
    // the drum on its stand, at the left front
    c.s.rect(0, g - 9, 1, 9, WOOD0);
    c.s.rect(5, g - 9, 1, 9, WOOD0);
    c.s.ellipse(3, g - 7, 2, 3, RED1);
    c.s.rect(2, g - 9, 3, 5, WALL2);
    c.s.set(3, g - 7, WALL1);
    c.s.rect(1, g - 10, 5, 1, WOOD1);
    c.finish()
}

fn workbench(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 8, f, lit);
    let g = c.h() - 1;
    // a tool rack behind
    c.s.rect(2, 0, 1, g - 4, WOOD1);
    c.s.rect(19, 0, 1, g - 4, WOOD1);
    c.s.rect(2, 1, 18, 1, WOOD2);
    // hanging saw, hammer, square
    c.s.rect(5, 2, 5, 1, STEEL);
    c.s.rect(5, 3, 5, 1, IRON1);
    c.s.set(4, 2, WOOD2);
    c.s.rect(12, 2, 1, 4, WOOD2);
    c.s.rect(11, 2, 3, 2, IRON0);
    c.s.rect(15, 2, 1, 4, IRON1);
    c.s.rect(15, 5, 3, 1, IRON1);
    c.bench(0, g - 7, 22, 5);
    // on the bench: a plank, shavings, a mallet, a vise
    c.s.rect(3, g - 9, 9, 2, WOOD3);
    c.s.rect(3, g - 8, 9, 1, WOOD2);
    c.s.set(13, g - 8, PAPER1);
    c.s.set(14, g - 8, PAPER0);
    c.s.rect(16, g - 9, 3, 2, WOOD1);
    c.s.rect(17, g - 11, 1, 2, WOOD2);
    c.s.rect(0, g - 9, 2, 2, IRON0);
    // shavings on the ground
    for x in [4, 9, 15] {
        c.s.set(x, g, PAPER0);
    }
    c.finish()
}

fn builders_bench(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 1, 10, f, lit);
    let g = c.h() - 1;
    // two trestles with a beam, a timber frame being joined
    for x in [3, 24] {
        c.s.line(x, g, x + 3, g - 6, WOOD1);
        c.s.line(x + 6, g, x + 3, g - 6, WOOD0);
    }
    c.s.rect(0, g - 8, 34, 2, WOOD3);
    c.s.rect(0, g - 7, 34, 1, WOOD1);
    c.s.set(0, g - 8, WOOD2);
    c.s.rect(12, g - 7, 2, 1, WOOD0);
    // the frame: posts and a bracket (dougong) on top
    c.s.rect(14, 2, 2, g - 10, WOOD2);
    c.s.rect(22, 2, 2, g - 10, WOOD2);
    c.s.rect(15, 2, 1, g - 10, WOOD1);
    c.s.rect(23, 2, 1, g - 10, WOOD1);
    c.s.rect(16, 6, 6, 1, WOOD1);
    c.s.rect(12, 1, 14, 2, WOOD2);
    c.s.rect(11, 0, 3, 1, WOOD3);
    c.s.rect(24, 0, 3, 1, WOOD3);
    c.s.rect(17, 0, 4, 1, WOOD3);
    c.s.set(18, 1, WOOD0);
    // a stack of planks and a roof-tile pile beside
    c.s.rect(28, g - 3, 6, 1, WOOD3);
    c.s.rect(28, g - 2, 6, 1, WOOD2);
    c.s.rect(29, g - 1, 5, 1, WOOD3);
    c.s.rect(29, g, 5, 1, WOOD1);
    c.s.rect(0, g - 2, 5, 3, ROOFG1);
    c.s.set(1, g - 2, ROOFG2);
    c.s.set(3, g - 2, ROOFG2);
    c.s.rect(0, g, 5, 1, ROOFG0);
    c.finish()
}

fn mason_bench(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 8, f, lit);
    let g = c.h() - 1;
    // a low stone bench with a block being carved into a lion
    c.s.rect(1, g - 4, 14, 5, STONE1);
    c.s.rect(1, g - 4, 14, 1, STONE2);
    c.s.rect(1, g, 14, 1, STONE0);
    c.s.rect(4, g - 13, 8, 9, STONE2);
    c.s.rect(4, g - 13, 8, 1, STONE3);
    c.s.rect(10, g - 12, 2, 8, STONE1);
    // the lion's curly head roughed out
    c.s.ellipse(7, g - 10, 2, 2, STONE1);
    c.s.set(6, g - 11, STONE3);
    c.s.set(8, g - 10, INK);
    c.s.rect(5, g - 7, 4, 1, STONE1);
    // chisel and mallet
    c.s.line(13, g - 8, 15, g - 10, IRON1);
    c.s.rect(16, g - 6, 4, 2, WOOD2);
    c.s.rect(17, g - 4, 1, 3, WOOD1);
    // chips
    for (x, y) in [(17, g), (19, g - 1), (2, g - 5), (20, g)] {
        c.s.set(x, y, STONE3);
    }
    c.finish()
}

fn bin(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 2, 6, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a slatted timber crib under a little shingle roof
    c.s.rect(1, 9, w - 2, g - 9, WOOD1);
    for x in (2..w - 2).step_by(3) {
        c.s.rect(x, 9, 2, g - 9, WOOD2);
        c.s.set(x, 10, WOOD3);
    }
    c.s.rect(1, 13, w - 2, 1, WOOD0);
    c.s.rect(1, g - 4, w - 2, 1, WOOD0);
    c.s.rect(0, 8, 1, g - 7, WOOD0);
    c.s.rect(w - 1, 8, 1, g - 7, WOOD0);
    // an opening at the front where goods go in
    c.s.rect(6, g - 9, 10, 6, PANEL0);
    c.s.rect(7, g - 6, 3, 3, THATCH1);
    c.s.rect(10, g - 5, 4, 2, WOOD3);
    c.s.rect(6, g - 10, 10, 1, WOOD3);
    c.roof(2, w - 3, 1, 8, Roof::Grey);
    c.finish()
}

fn sawpit(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 1, 10, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // the pit, two trestles, a log over it and a long frame saw standing in the log
    c.s.rect(4, g - 3, w - 8, 4, PANEL0);
    c.s.rect(4, g - 3, w - 8, 1, MUD0_FG);
    c.s.rect(2, g - 4, 3, 5, WOOD0);
    c.s.rect(w - 5, g - 4, 3, 5, WOOD0);
    c.s.rect(0, g - 9, w, 5, WOOD1);
    c.s.rect(0, g - 9, w, 1, WOOD2);
    c.s.rect(w - 4, g - 9, 4, 5, WOOD3);
    c.s.ellipse(w - 2, g - 7, 1, 2, WOOD2);
    c.s.set(w - 2, g - 7, WOOD0);
    c.s.rect(0, g - 5, w, 1, TRUNK_FG);
    // a sawn plank already split off
    c.s.rect(0, g - 10, 12, 1, WOOD3);
    // the saw
    let sx = 18 + (f / 4 % 2) as i32;
    c.s.rect(sx, 0, 1, g - 1, IRON1);
    c.s.rect(sx - 3, 0, 7, 1, WOOD2);
    c.s.rect(sx - 3, g - 1, 7, 1, WOOD2);
    c.s.rect(sx - 3, 0, 1, 3, WOOD2);
    c.s.rect(sx + 3, 0, 1, 3, WOOD2);
    // sawdust
    c.s.rect(sx - 2, g, 4, 1, PAPER0);
    c.finish()
}

const MUD0_FG: u8 = WOOD0;
const TRUNK_FG: u8 = WOOD0;

fn granary(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 2, 12, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // stilts and a ladder
    for x in [3, 11, 22, w - 4] {
        c.s.rect(x, g - 6, 2, 7, WOOD0);
        c.s.rect(x - 1, g - 6, 4, 1, STONE2);
    }
    // the store: plank walls with vents, raised off the damp
    c.s.rect(2, g - 19, w - 4, 13, WOOD2);
    for x in (3..w - 2).step_by(3) {
        c.s.rect(x, g - 19, 1, 13, WOOD1);
    }
    c.s.rect(2, g - 7, w - 4, 1, WOOD0);
    c.s.rect(2, g - 19, w - 4, 1, WOOD0);
    for x in [6, 26] {
        c.s.rect(x, g - 16, 3, 2, PANEL0);
    }
    c.s.rect(14, g - 16, 6, 9, WOOD1);
    c.s.rect(15, g - 15, 4, 8, if lit { LANTERN1 } else { WOOD0 });
    // ladder
    for y in (g - 6..=g).step_by(2) {
        c.s.rect(15, y, 4, 1, WOOD3);
    }
    c.s.rect(14, g - 6, 1, 7, WOOD2);
    c.s.rect(19, g - 6, 1, 7, WOOD2);
    // rice sacks under it
    for x in [5, 25] {
        c.s.rect(x, g - 3, 4, 4, THATCH1);
        c.s.rect(x + 1, g - 4, 2, 1, THATCH0);
        c.s.set(x, g, THATCH0);
    }
    // a thatched roof, big and steep
    c.roof(1, w - 2, 0, g - 20, Roof::Thatch);
    c.s.set(w / 2, 1, GOLDYEL);
    c.finish()
}

fn market(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 2, 10, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a small tiled stall-house behind
    c.wall(4, w - 5, 12, 21);
    c.window(8, 15, 3, 3);
    c.window(24, 15, 3, 3);
    c.roof(2, w - 3, 2, 11, Roof::Grey);
    c.plaque(14, 13, 6);
    // three awninged stalls in front, each with its wares
    let stalls: [(i32, u8, u8, [u8; 3]); 3] = [
        (0, RED1, WALL2, [NEWT1, BRGREEN, PURPLE]),
        (12, INDIGO, WALL2, [WALL2, SKYBLUE, PORC]),
        (23, GOLDYEL, RED1, [WOOD3, THATCH1, GRAIN1]),
    ];
    for (x, a, b, wares) in stalls {
        // awning
        for i in 0..11 {
            c.s.rect(x + i, g - 13, 1, 3, if i % 2 == 0 { a } else { b });
        }
        c.s.rect(x, g - 10, 11, 1, a);
        // posts and table
        c.s.rect(x, g - 9, 1, 10, WOOD1);
        c.s.rect(x + 10, g - 9, 1, 10, WOOD1);
        c.s.rect(x + 1, g - 5, 9, 2, WOOD3);
        c.s.rect(x + 1, g - 3, 9, 1, WOOD1);
        c.s.rect(x + 2, g - 2, 7, 3, WOOD0);
        for (k, &col) in wares.iter().enumerate() {
            let wx = x + 2 + k as i32 * 3;
            c.s.rect(wx, g - 7, 2, 2, col);
            c.s.set(wx, g - 7, EYE);
        }
    }
    c.finish()
}

fn hut(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 2, 8, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // reed walls
    c.s.rect(2, g - 11, w - 4, 12, THATCH1);
    for x in (2..w - 2).step_by(2) {
        c.s.rect(x, g - 11, 1, 12, THATCH0);
    }
    c.s.rect(2, g - 6, w - 4, 1, WOOD1);
    c.doorway(9, g - 8, 4, 9);
    c.s.rect(4, g - 9, 3, 3, WOOD0);
    c.s.set(5, g - 8, if lit { WINDOW } else { THATCH0 });
    // a big shaggy thatched roof
    c.roof(0, w - 1, 1, g - 11, Roof::Thatch);
    c.s.rect(w / 2 - 2, 0, 5, 2, THATCH0);
    c.s.set(w / 2, 0, WOOD1);
    c.finish()
}

fn house(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 2, 10, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    c.wall(3, w - 4, g - 13, g);
    c.pillars(&[3, w - 4], g - 12, g);
    c.door(15, g - 9, 4, 9);
    c.window(6, g - 9, 4, 4);
    c.window(24, g - 9, 4, 4);
    c.roof(1, w - 2, 1, g - 14, Roof::Grey);
    c.lantern(13, g - 13);
    c.finish()
}

fn courtyard(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(4, 3, 10, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // the paved courtyard
    c.s.rect(4, 14, w - 8, g - 14, STONE2);
    for y in (15..g).step_by(3) {
        for x in (5..w - 4).step_by(4) {
            c.s.set(x + (y % 2) * 2, y, STONE1);
        }
    }
    // the main hall at the back
    c.wall(6, w - 7, 11, 22);
    c.pillars(&[6, 15, 30, w - 7], 12, 22);
    c.door(21, 15, 4, 7);
    c.window(10, 15, 3, 4);
    c.window(33, 15, 3, 4);
    c.roof(4, w - 5, 0, 10, Roof::Grey);
    // side wings
    for x0 in [0, w - 9] {
        c.wall(x0 + 1, x0 + 7, 26, g - 9);
        c.window(x0 + 3, 29, 3, 3);
        c.roof(x0 + 2, x0 + 6, 20, 25, Roof::Grey);
    }
    // a little tree in the yard
    c.s.rect(14, 28, 1, 6, WOOD1);
    c.s.ellipse(14, 26, 3, 2, LEAF1);
    c.s.set(13, 25, LEAF2);
    c.s.set(15, 27, BLOOM_FG);
    // the front wall and its gate
    c.wall(0, w - 1, g - 7, g);
    c.s.rect(0, g - 8, w, 1, ROOFG1);
    c.s.rect(0, g - 9, w, 1, ROOFG0);
    c.door(20, g - 6, 6, 6);
    c.roof(18, 27, g - 12, g - 7, Roof::Grey);
    c.lantern(17, g - 7);
    c.lantern(29, g - 7);
    c.finish()
}

const BLOOM_FG: u8 = PINK;

fn teahouse(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 2, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // two storeys: an open ground floor with tables, a balcony above
    c.interior(3, w - 4, g - 9, g - 1);
    c.pillars(&[3, 12, 21, w - 4], g - 9, g);
    for x in [6, 15, 25] {
        c.s.rect(x, g - 3, 4, 1, WOOD3);
        c.s.rect(x + 1, g - 2, 1, 2, WOOD1);
        c.s.set(x + 1, g - 4, WALL2);
        c.s.set(x + 3, g - 4, TEABROWN);
    }
    c.roof(1, w - 2, g - 13, g - 10, Roof::Grey);
    c.wall(4, w - 5, g - 21, g - 14);
    c.window(7, g - 19, 4, 3);
    c.window(15, g - 19, 4, 3);
    c.window(23, g - 19, 4, 3);
    // balcony rail
    c.s.rect(3, g - 15, w - 6, 1, RED1);
    for x in (4..w - 4).step_by(2) {
        c.s.set(x, g - 16, RED0);
    }
    c.roof(2, w - 3, 0, g - 22, Roof::Grey);
    // lanterns along the eaves and a tea banner
    for x in [4, 11, 22, w - 5] {
        c.lantern(x, g - 10);
    }
    c.s.rect(w - 1, 2, 1, g - 12, WOOD1);
    c.s.rect(w - 1, 3, 1, 1, WOOD2);
    c.finish()
}

fn watchtower(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(1, 1, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // four bamboo poles with nodes, cross braces, a ladder
    for x in [1, w - 2] {
        c.s.rect(x, 7, 1, g - 6, BAMBOO_FG1);
        for y in (8..g).step_by(4) {
            c.s.set(x, y, BAMBOO_FG0);
        }
    }
    c.s.line(1, 12, w - 2, 18, BAMBOO_FG0);
    c.s.line(w - 2, 12, 1, 18, BAMBOO_FG0);
    for y in (10..g).step_by(3) {
        c.s.rect(3, y, 4, 1, THATCH1);
    }
    // the platform with a rail, and a little thatched hat
    c.s.rect(0, 9, w, 2, WOOD2);
    c.s.rect(0, 10, w, 1, WOOD1);
    c.s.rect(0, 6, 1, 3, BAMBOO_FG1);
    c.s.rect(w - 1, 6, 1, 3, BAMBOO_FG1);
    c.s.rect(0, 6, w, 1, BAMBOO_FG0);
    c.roof(1, w - 2, 1, 4, Roof::Thatch);
    c.s.rect(4, 0, 2, 1, THATCH0);
    if lit {
        c.s.set(5, 8, LANTERN1);
    }
    c.finish()
}

const BAMBOO_FG0: u8 = LEAF0;
const BAMBOO_FG1: u8 = LEAF2;

// ---- ground tiles ---------------------------------------------------------------------------------

fn road() -> Sprite {
    let mut s = Sprite::new(TILE, TILE);
    s.rect(0, 0, TILE, TILE, ROAD1);
    // flagstones in staggered courses, with dark joints
    for y in 0..TILE {
        for x in 0..TILE {
            let course = y / 4;
            let off = if course % 2 == 0 { 0 } else { 3 };
            if y % 4 == 3 || (x + off) % 6 == 5 {
                s.set(x, y, ROAD0);
            } else if y % 4 == 0 && (x + off) % 6 < 3 {
                s.set(x, y, ROAD2);
            }
        }
    }
    s
}

fn bridge() -> Sprite {
    let mut s = Sprite::new(TILE, TILE);
    // planks across, rails at top and bottom on posts; gaps show the water
    for y in 2..TILE - 2 {
        if y % 3 != 1 {
            s.rect(0, y, TILE, 1, if y % 3 == 0 { WOOD3 } else { WOOD2 });
        } else {
            s.rect(0, y, TILE, 1, WOOD0);
        }
    }
    for x in [0, 5, 11] {
        s.rect(x, 0, 1, 3, WOOD1);
        s.rect(x, TILE - 3, 1, 3, WOOD1);
    }
    s.rect(0, 0, TILE, 1, RED1);
    s.rect(0, TILE - 3, TILE, 1, RED1);
    s
}

fn dike() -> Sprite {
    let mut s = Sprite::new(TILE - 2, TILE + 2);
    // a dressed stone block: the top face, then two courses of masonry
    s.rect(0, 0, TILE - 2, 4, STONE2);
    s.rect(0, 0, TILE - 2, 1, STONE3);
    s.rect(0, 4, TILE - 2, TILE - 2, STONE1);
    for y in [4, 8, 12] {
        s.rect(0, y, TILE - 2, 1, STONE0);
    }
    for (y, x) in [(5, 4), (9, 1), (9, 7), (13, 4)] {
        s.rect(x, y, 1, 3, STONE0);
    }
    s.set(2, 2, STONE1);
    s.set(7, 1, STONE1);
    s.outlined()
}

/// A field plot: ground only (the crops are drawn on it).
fn field(id: &str, w: i32, h: i32) -> Sprite {
    let (pw, ph) = (w * TILE, h * TILE);
    let mut s = Sprite::new(pw, ph);
    match id {
        "paddy" => {
            s.rect(0, 0, pw, ph, MUD1);
            s.rect(2, 2, pw - 4, ph - 4, WATER1);
            for y in 2..ph - 2 {
                for x in 2..pw - 2 {
                    let h = hash(x / 3, y, 17) % 23;
                    if h == 0 {
                        s.set(x, y, WATER2);
                    } else if h == 1 {
                        s.set(x, y, GLINT0 + (x % 3) as u8);
                    } else if h < 4 {
                        s.set(x, y, WATER0);
                    }
                }
            }
            // the low dikes around and across it
            s.rect(0, 0, pw, 2, MUD2);
            s.rect(0, 0, 2, ph, MUD2);
            s.rect(0, ph - 2, pw, 2, MUD0);
            s.rect(pw - 2, 0, 2, ph, MUD0);
            s.rect(pw / 2 - 1, 2, 2, ph - 4, MUD1);
            s.rect(pw / 2 - 1, 2, 1, ph - 4, MUD2);
            s.rect(2, 2, pw - 4, 1, MUD0);
        }
        "field" | "fibre_field" => {
            s.rect(0, 0, pw, ph, SOIL1);
            for y in 0..ph {
                for x in 0..pw {
                    let furrow = if id == "field" { y % 3 } else { (x + y / 6) % 3 };
                    let c = match furrow {
                        0 => SOIL0,
                        1 => SOIL2,
                        _ => SOIL1,
                    };
                    s.set(x, y, c);
                }
            }
            // a grass verge and a footpath border
            s.rect(0, 0, pw, 1, GRASS2);
            s.rect(0, ph - 1, pw, 1, GRASS0);
            s.rect(0, 0, 1, ph, GRASS1);
            s.rect(pw - 1, 0, 1, ph, GRASS0);
            if id == "fibre_field" {
                for x in (0..pw).step_by(6) {
                    s.rect(x, 0, 1, 2, DIRT0);
                    s.rect(x, ph - 2, 1, 2, DIRT0);
                }
            }
        }
        _ => {
            s.rect(0, 0, pw, ph, DIRT1);
            for y in 0..ph {
                for x in 0..pw {
                    let h = hash(x, y, 23) % 13;
                    if h == 0 {
                        s.set(x, y, DIRT2);
                    } else if h == 1 {
                        s.set(x, y, DIRT0);
                    } else if h == 2 && id == "grove" {
                        s.set(x, y, GRASS2);
                    }
                }
            }
            // a low fence of stakes and a rail
            let post = if id == "grove" { THATCH0 } else { WOOD1 };
            for x in (0..pw).step_by(4) {
                s.rect(x, 0, 1, 3, post);
                s.rect(x, ph - 3, 1, 3, post);
            }
            for y in (0..ph).step_by(4) {
                s.rect(0, y, 2, 1, post);
                s.rect(pw - 2, y, 2, 1, post);
            }
            s.rect(0, 1, pw, 1, WOOD2);
            s.rect(0, ph - 2, pw, 1, WOOD2);
            s.rect(0, 0, 1, ph, WOOD2);
            s.rect(pw - 1, 0, 1, ph, WOOD2);
        }
    }
    s
}

// ---- open-air workplaces ----------------------------------------------------------------------------

fn weavers_hut(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 10, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a reed mat, a little thatch shade on poles, baskets and a half-woven one
    c.s.rect(0, g - 2, w, 3, THATCH1);
    for x in (0..w).step_by(2) {
        c.s.set(x, g - 1, THATCH0);
    }
    c.s.rect(1, 6, 1, g - 7, BAMBOO_FG1);
    c.s.rect(w - 2, 6, 1, g - 7, BAMBOO_FG1);
    c.roof(1, w - 2, 0, 5, Roof::Thatch);
    for (x, y, big) in [(3, g - 6, true), (11, g - 5, false), (15, g - 7, true)] {
        let bw = if big { 5 } else { 4 };
        c.s.rect(x, y, bw, g - 2 - y, THATCH1);
        for yy in (y..g - 2).step_by(2) {
            c.s.rect(x, yy, bw, 1, THATCH0);
        }
        c.s.rect(x, y, bw, 1, BRONZE0);
    }
    // loose withies
    c.s.line(8, g - 2, 11, g - 8, BAMBOO_FG1);
    c.s.line(9, g - 2, 13, g - 9, THATCH1);
    c.finish()
}

fn cake_press(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 10, f, lit);
    let g = c.h() - 1;
    // a timber press frame with a lever beam and a weight, dye cakes drying on a board
    c.s.rect(2, 2, 2, g - 1, WOOD1);
    c.s.rect(12, 2, 2, g - 1, WOOD1);
    c.s.rect(1, 1, 14, 2, WOOD2);
    let dy = (f / 5 % 2) as i32;
    c.s.rect(4, 7 + dy, 8, 2, WOOD3);
    c.s.rect(7, 3, 2, 4 + dy, WOOD0);
    c.s.rect(4, g - 4, 8, 4, WOOD2);
    c.s.rect(5, g - 5, 6, 1, CRIMSON);
    c.s.line(14, 3, 21, 0, WOOD2);
    c.s.rect(19, 1, 3, 3, STONE1);
    // the drying board of red and yellow cakes
    c.s.rect(15, g - 2, 7, 1, WOOD3);
    c.s.rect(15, g - 1, 7, 2, WOOD1);
    for (x, col) in [(15, CRIMSON), (18, GOLDYEL), (20, RED2)] {
        c.s.rect(x, g - 3, 2, 1, col);
    }
    c.finish()
}

fn threshing_floor(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 1, 8, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a stamped earthen floor, straw strewn, a golden grain pile, flails and a winnowing basket
    c.s.ellipse(w / 2, g - 3, w / 2, 3, DIRT_FG);
    c.s.rect(0, g - 3, w, 4, DIRT_FG);
    c.s.rect(0, g, w, 1, WOOD1);
    for x in (1..w).step_by(3) {
        c.s.set(x, g - 2 + (x % 2), THATCH1);
    }
    c.s.ellipse(10, g - 4, 5, 3, GRAIN1);
    c.s.rect(5, g - 4, 11, 3, GRAIN1);
    c.s.dither_rect(5, g - 3, 11, 2, GRAIN1, GRAIN0);
    c.s.set(9, g - 7, SILK);
    // flail swung up and down
    let up = f / 5 % 2 == 0;
    c.s.line(20, g - 1, 24, g - 8, WOOD2);
    if up {
        c.s.line(24, g - 8, 28, g - 10, WOOD3);
    } else {
        c.s.line(24, g - 8, 29, g - 6, WOOD3);
    }
    // straw stack at the end
    c.s.ellipse(w - 4, g - 4, 3, 4, THATCH1);
    c.s.rect(w - 7, g - 4, 7, 4, THATCH0);
    c.s.dither_rect(w - 7, g - 7, 7, 7, THATCH1, THATCH0);
    c.finish()
}

const DIRT_FG: u8 = YCLAY;

fn salt_pans(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 1, 4, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // shallow square pans of brine, low clay walls, white salt raked into heaps
    c.s.rect(0, g - 7, w, 8, RCLAY);
    for (i, x) in [0, 12, 23].iter().enumerate() {
        c.s.rect(x + 1, g - 6, 9, 5, if i == 1 { SALT } else { SKYBLUE });
        if i != 1 {
            c.s.rect(x + 2, g - 5, 3, 1, EGGBLUE);
            c.s.rect(x + 5, g - 3, 3, 1, SALT);
        } else {
            c.s.rect(x + 1, g - 6, 9, 1, WALL1);
            c.s.set(x + 4, g - 4, WALL1);
        }
    }
    c.s.rect(0, g, w, 1, BRICK0);
    // salt heaps and a rake
    for x in [3, 27] {
        c.s.rect(x, g - 9, 3, 2, SALT);
        c.s.set(x + 1, g - 10, SALT);
    }
    c.s.line(14, g - 9, 18, 0, WOOD2);
    c.s.rect(12, g - 9, 5, 1, WOOD1);
    c.finish()
}

fn lime_pit(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 6, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a stone-lined pit of slaking lime, steaming, with a paddle
    c.s.rect(0, g - 6, w, 7, STONE1);
    c.s.rect(0, g - 6, w, 1, STONE2);
    c.s.rect(2, g - 5, w - 4, 4, WALL2);
    c.s.dither_rect(2, g - 5, w - 4, 4, WALL2, SALT);
    c.s.rect(2, g - 5, w - 4, 1, WALL1);
    c.s.rect(0, g, w, 1, STONE0);
    c.s.line(14, g - 3, 19, 0, WOOD2);
    // a heap of quicklime lumps beside
    c.s.rect(1, g - 8, 4, 2, WALL2);
    c.s.set(2, g - 9, WALL1);
    let mut o = std::mem::replace(&mut c.o, Sprite::new(1, 1));
    for k in 0..3 {
        let age = ((f / 4 + k * 3) % 8) as i32;
        let x = 6 + k as i32 * 4 + age / 3;
        if (age + k as i32) % 2 == 0 {
            o.set(x + 1, g - 6 - age + 1, SMOKE2);
        }
    }
    c.o = o;
    c.finish()
}

fn charcoal_mound(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 8, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a turf-covered mound smouldering, a vent glowing, stacked wood waiting beside
    c.s.ellipse(9, g, 9, 8, MUD_FG1);
    shade_mass(&mut c.s, 9, g, 9, 8, MUD_FG1, MUD_FG0, MUD_FG2);
    for (x, y) in [(5, g - 4), (12, g - 6), (9, g - 2), (14, g - 2)] {
        c.s.set(x, y, LEAF0);
    }
    c.fire(8, g - 3, 2, 2);
    c.s.rect(8, g - 8, 2, 1, COAL);
    c.s.rect(w - 4, g - 5, 4, 6, WOOD1);
    for y in (g - 5..=g).step_by(2) {
        c.s.rect(w - 4, y, 4, 1, WOOD3);
    }
    c.smoke(9, g - 9);
    c.finish()
}

const MUD_FG0: u8 = TOAD0;
const MUD_FG1: u8 = TOAD1;
const MUD_FG2: u8 = TOAD2;

fn beehives(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 1, 8, f, lit);
    let g = c.h() - 1;
    // three log-and-straw skep hives on a bench, bees about
    c.bench(0, g - 5, 22, 3);
    for x in [1, 8, 15] {
        c.s.ellipse(x + 3, g - 9, 3, 4, THATCH1);
        c.s.rect(x, g - 9, 7, 4, THATCH1);
        for y in [g - 11, g - 8] {
            c.s.rect(x, y, 7, 1, THATCH0);
        }
        c.s.rect(x + 3, g - 7, 1, 1, INK);
    }
    let k = (f / 2 % 3) as i32;
    for (x, y) in [(6 + k, 2), (14 - k, 0), (20, 3 + k)] {
        c.o.set(x, y, CANARY);
        c.o.set(x + 1, y, INK);
    }
    c.finish()
}

// ---- kilns, furnaces and workshops --------------------------------------------------------------

fn kiln(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 2, 12, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a brick dome kiln, its firing mouth roaring, a chimney smoking, pots waiting
    c.s.ellipse(10, g - 6, 9, 12, BRICK1);
    c.s.rect(1, g - 6, 19, 7, BRICK1);
    shade_mass(&mut c.s, 10, g - 8, 10, 12, BRICK1, BRICK0, BRICK2);
    for y in (g - 16..g).step_by(3) {
        for x in 1..20 {
            if (x + y / 3 * 2) % 4 == 0 && c.s.get(x, y) != 0 {
                c.s.set(x, y, BRICK0);
            }
        }
    }
    c.s.ellipse(10, g - 2, 4, 4, INK);
    c.s.rect(6, g - 2, 9, 3, INK);
    c.fire(7, g - 4, 7, 4);
    c.s.rect(16, 3, 4, g - 10, BRICK1);
    c.s.rect(16, 3, 1, g - 10, BRICK2);
    c.s.rect(15, 2, 6, 2, BRICK0);
    c.smoke(18, 1);
    for x in [w - 2, w - 5] {
        c.s.rect(x - 1, g - 3, 3, 4, RCLAY);
        c.s.set(x - 1, g - 3, BRICK2);
    }
    c.finish()
}

fn pagoda(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(2, 2, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a white porcelain pagoda, blue-trimmed, four storeys of upswept eaves under a gold finial
    let tiers = [(g - 9, 1, g - 1), (g - 18, 3, g - 11), (g - 26, 5, g - 20)];
    for (i, &(top, inset, bottom)) in tiers.iter().enumerate() {
        c.s.rect(inset + 2, top + 2, w - 2 * inset - 4, bottom - top - 1, WALL2);
        c.s.rect(inset + 2, top + 2, 1, bottom - top - 1, WALL1);
        let wx = w / 2 - 1;
        c.s.rect(wx, top + 4, 2, 3, if lit { WINDOW } else { PORC });
        c.s.rect(inset + 2, bottom, w - 2 * inset - 4, 1, PORC);
        if i == 0 {
            c.door(w / 2 - 2, g - 5, 4, 5);
        }
        c.roof(inset, w - 1 - inset, top - 1, top + 1, Roof::Jade);
        for x in (inset..w - inset).step_by(2) {
            c.s.set(x, top + 1, PORC);
        }
    }
    c.roof(7, w - 8, 3, g - 27, Roof::Jade);
    c.s.rect(w / 2 - 1, 0, 2, 4, GOLDYEL);
    c.s.set(w / 2 - 1, 0, ROOFY2);
    c.finish()
}

fn statue_plinth() -> Sprite {
    let mut s = Sprite::new(3 * TILE - 2, 3 * TILE - 2);
    let (w, h) = (s.w, s.h);
    // a stepped white marble plinth on a paved square, balustrade corners, empty and waiting
    s.rect(0, h - 12, w, 12, STONE2);
    for y in (h - 11..h).step_by(3) {
        for x in (y % 2 * 2..w).step_by(4) {
            s.set(x, y, STONE1);
        }
    }
    s.rect(6, h - 22, w - 12, 12, WALL2);
    s.rect(6, h - 22, w - 12, 1, EYE);
    s.rect(6, h - 11, w - 12, 1, WALL0);
    s.rect(w - 9, h - 21, 3, 10, WALL1);
    s.rect(9, h - 28, w - 18, 6, WALL2);
    s.rect(9, h - 28, w - 18, 1, EYE);
    s.rect(w - 12, h - 27, 3, 5, WALL1);
    for x in (8..w - 8).step_by(4) {
        s.set(x, h - 16, BCLAY);
    }
    for x in [0, w - 3] {
        s.rect(x, h - 16, 3, 6, WALL1);
        s.rect(x, h - 17, 3, 1, WALL2);
        s.set(x + 1, h - 18, GOLDYEL);
    }
    s.outlined()
}

fn barge(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(3, 2, 8, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a long lacquered barge on the water with a canopied cabin and a dragon prow
    let bob = (f / 8 % 2) as i32;
    let y0 = g - 7 + bob;
    c.s.rect(2, y0, w - 4, 5, RED1);
    c.s.rect(2, y0, w - 4, 1, ROOFY2);
    c.s.rect(4, y0 + 4, w - 8, 2, RED0);
    c.s.rect(2, y0 + 2, w - 4, 1, GOLDYEL);
    // prow and stern sweep up
    c.s.line(w - 3, y0, w - 1, y0 - 5, RED1);
    c.s.rect(w - 3, y0 - 6, 2, 2, GOLDYEL);
    c.s.set(w - 2, y0 - 6, INK);
    c.s.line(2, y0, 0, y0 - 3, RED1);
    // the cabin: pillars and a canopy roof
    c.interior(8, w - 10, y0 - 9, y0 - 1);
    c.pillars(&[8, w / 2, w - 10], y0 - 9, y0 - 1);
    c.window(11, y0 - 7, 3, 3);
    c.window(w - 15, y0 - 7, 3, 3);
    c.roof(6, w - 8, 3, y0 - 10, Roof::Gold);
    c.lantern(5, y0 - 10);
    c.lantern(w - 6, y0 - 10);
    // ripples under the hull
    for x in (0..w).step_by(4) {
        c.o.set(x + 1 + bob, g + 1, GLINT1);
        c.o.set(x + 2 + bob, g + 1, GLINT2);
    }
    c.finish()
}

fn temple(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(4, 3, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a great hall on a high white terrace, red walls, gold-trimmed double eaves, a bell frame
    c.platform(0, w - 1, g - 5, 6);
    c.s.rect(18, g - 5, 10, 6, STONE3);
    for y in (g - 4..=g).step_by(2) {
        c.s.rect(18, y, 10, 1, STONE2);
    }
    c.s.rect(4, g - 18, w - 8, 13, RED1);
    c.s.rect(4, g - 18, w - 8, 1, RED0);
    c.pillars(&[4, 12, 33, w - 5], g - 17, g - 6);
    c.door(19, g - 15, 8, 10);
    c.window(7, g - 14, 3, 5);
    c.window(36, g - 14, 3, 5);
    c.plaque(19, g - 18, 8);
    c.s.rect(2, g - 20, w - 4, 1, GOLDYEL);
    c.roof(2, w - 3, 19, g - 21, Roof::Gold);
    c.s.rect(8, 14, w - 16, 5, RED1);
    for x in (9..w - 8).step_by(3) {
        c.s.set(x, 15, GOLDYEL);
        c.s.set(x, 17, JADE1);
    }
    c.roof(6, w - 7, 2, 14, Roof::Gold);
    c.s.rect(w / 2 - 1, 0, 3, 2, GOLDYEL);
    c.s.set(w / 2, 0, RED2);
    for x in [2, w - 3] {
        c.s.rect(x - 1, g - 9, 3, 4, STONE2);
        c.s.rect(x - 1, g - 10, 3, 1, STONE3);
        c.s.set(x, g - 11, lit_or(lit, LANTERN1, STONE1));
    }
    c.finish()
}

fn lit_or(lit: bool, a: u8, b: u8) -> u8 {
    if lit {
        a
    } else {
        b
    }
}

fn palace_gate(f: u32, lit: bool) -> Sprite {
    let mut c = C::new(4, 2, 14, f, lit);
    let (w, h) = (c.w(), c.h());
    let g = h - 1;
    // a red gate tower with three arches under an imperial yellow roof
    c.s.rect(0, g - 16, w, 17, RED1);
    c.s.rect(0, g - 16, w, 1, RED0);
    c.s.rect(0, g, w, 1, RED0);
    c.s.rect(0, g - 2, w, 2, STONE1);
    for (x, aw) in [(5, 6), (w / 2 - 4, 8), (w - 11, 6)] {
        c.s.ellipse(x + aw / 2, g - 9, aw / 2, 3, INK);
        c.s.rect(x, g - 9, aw, 9, INK);
        c.s.rect(x + 1, g - 8, aw - 2, 8, RED0);
        for yy in (g - 7..g).step_by(2) {
            c.s.set(x + 2, yy, GOLDYEL);
            c.s.set(x + aw - 3, yy, GOLDYEL);
        }
        if lit {
            c.s.rect(x + aw / 2, g - 7, 1, 7, WINDOW);
        }
    }
    c.plaque(w / 2 - 5, g - 15, 10);
    c.s.rect(0, g - 18, w, 2, JADE1);
    for x in (0..w).step_by(3) {
        c.s.set(x, g - 18, GOLDYEL);
    }
    c.roof(2, w - 3, 6, g - 19, Roof::Gold);
    c.roof(10, w - 11, 0, 6, Roof::Gold);
    c.finish()
}

/// A tiled workshop hall with an open front showing its trade, plus any yard gear.
fn workshop(id: &str, w: i32, h: i32, f: u32, lit: bool) -> Sprite {
    let mut c = C::new(w, h, 10, f, lit);
    let (cw, ch) = (c.w(), c.h());
    let g = ch - 1;
    let roof = match id {
        "apothecary" | "painters_studio" | "silk_house" => Roof::Jade,
        "treasury" | "mirror_hall" => Roof::Gold,
        "hemp_house" | "oil_press" | "carpenter" | "wagonwright" => Roof::Thatch,
        _ => Roof::Grey,
    };
    // the hall: back wall, open front under the eave, pillars
    let wall_top = g - 15;
    let (x0, x1) = (3, cw - 4);
    // yard gear takes the right end of some
    let yard = matches!(
        id,
        "dye_house" | "water_mill" | "smelter" | "foundry" | "smithy" | "tile_kiln" | "pottery"
            | "carpenter" | "wagonwright" | "hemp_house" | "boiling_house" | "sugar_house"
    );
    let hx1 = if yard { x1 - 12 } else { x1 };
    let closed = matches!(id, "treasury" | "apothecary" | "indigo_house" | "mirror_hall");
    if closed {
        c.wall(x0, hx1, wall_top, g);
        c.pillars(&[x0, hx1], wall_top + 1, g);
    } else {
        c.interior(x0, hx1, wall_top + 1, g - 1);
        c.s.rect(x0, g, hx1 - x0 + 1, 1, STONE1);
        c.pillars(&[x0, hx1], wall_top + 1, g);
    }
    // the trade, inside or in front
    let mid = (x0 + hx1) / 2;
    match id {
        "spinnery" => {
            for x in [x0 + 5, mid + 4] {
                c.wheel(x, g - 6, 4, WOOD3, WOOD2, true);
                c.s.rect(x + 4, g - 4, 3, 1, WOOD2);
                c.s.rect(x + 6, g - 5, 1, 5, WOOD1);
                c.s.set(x + 6, g - 6, COTTON);
            }
            c.s.rect(mid - 1, g - 3, 2, 3, COTTON);
        }
        "loom_house" => {
            // a big loom with a bright warp
            c.s.rect(x0 + 3, g - 11, 1, 11, WOOD2);
            c.s.rect(hx1 - 4, g - 11, 1, 11, WOOD2);
            c.s.rect(x0 + 3, g - 11, hx1 - x0 - 6, 1, WOOD3);
            c.s.rect(x0 + 3, g - 3, hx1 - x0 - 6, 1, WOOD3);
            for x in x0 + 5..hx1 - 4 {
                let col = [CRIMSON, WALL2, INDIGO, GOLDYEL][((x / 2) % 4) as usize];
                c.s.rect(x, g - 10, 1, 4, col);
                c.s.rect(x, g - 6, 1, 3, if x % 2 == 0 { col } else { WALL2 });
            }
            let k = (f / 4 % 2) as i32;
            c.s.rect(x0 + 4, g - 7 + k, hx1 - x0 - 8, 1, WOOD1);
        }
        "hemp_house" => {
            // bundles of fibre hung from the beam, retting tubs outside
            for x in (x0 + 2..hx1 - 1).step_by(3) {
                c.s.rect(x, wall_top + 2, 2, 7, THATCH1);
                c.s.set(x, wall_top + 2, THATCH0);
                c.s.set(x + 1, wall_top + 8, PAPER0);
            }
            c.vat(x1 - 9, g - 5, MARSH_FG, BULL2);
            c.vat(x1 - 4, g - 9, MARSH_FG, BULL2);
        }
        "silk_house" => {
            // racks of silkworm trays with green leaves and white cocoons
            for y in (wall_top + 3..g - 1).step_by(3) {
                c.s.rect(x0 + 2, y, hx1 - x0 - 3, 2, THATCH1);
                for x in (x0 + 3..hx1 - 1).step_by(2) {
                    c.s.set(x, y, if (x + y) % 3 == 0 { COTTON } else { LEAF1 });
                }
            }
        }
        "indigo_house" => {
            c.door(mid - 2, g - 8, 4, 8);
            c.window(x0 + 3, g - 9, 3, 3);
            c.window(hx1 - 5, g - 9, 3, 3);
            c.vat(mid - 12, g - 5, INDIGO, SKYBLUE);
            c.vat(mid + 6, g - 5, INDIGO, SKYBLUE);
        }
        "dye_kitchen" => {
            for (x, col, hi) in [(x0 + 3, CRIMSON, RED2), (mid - 2, GOLDYEL, CANARY), (hx1 - 9, DKGREEN, BRGREEN)] {
                c.s.rect(x, g - 2, 7, 2, BRICK1);
                c.fire(x + 2, g - 2, 3, 1);
                c.s.ellipse(x + 3, g - 4, 3, 2, IRON0);
                c.s.rect(x + 1, g - 6, 5, 1, col);
                c.s.set(x + 2, g - 6, hi);
            }
        }
        "dye_house" => {
            c.vat(x0 + 2, g - 6, CRIMSON, RED2);
            c.vat(x0 + 10, g - 6, INDIGO, SKYBLUE);
            c.drying_line(x1 - 11, 4, 12, &[CRIMSON, SKYBLUE, GOLDYEL, PURPLE]);
        }
        "threshing_floor" | "mill" => {
            // the millstones turned by a pole
            c.s.ellipse(mid, g - 3, 7, 2, STONE1);
            c.s.rect(mid - 7, g - 3, 15, 3, STONE1);
            c.s.ellipse(mid, g - 6, 5, 2, STONE2);
            c.s.rect(mid - 5, g - 6, 11, 2, STONE2);
            c.s.set(mid, g - 7, INK);
            let k = (f / 3 % 4) as i32;
            c.s.line(mid, g - 7, mid - 8 + k * 4, g - 9, WOOD2);
            c.s.rect(x0 + 2, g - 4, 3, 4, WALL2);
            c.s.rect(hx1 - 4, g - 4, 3, 4, WALL2);
        }
        "water_mill" => {
            c.s.ellipse(mid, g - 3, 5, 2, STONE1);
            c.s.rect(mid - 5, g - 3, 11, 3, STONE1);
            c.s.rect(x0 + 2, g - 4, 3, 4, WALL2);
            // the great wheel turning in its race
            c.s.rect(x1 - 11, g - 2, 13, 3, WATER_FG);
            c.wheel(x1 - 5, g - 9, 7, WOOD1, WOOD2, true);
            c.wheel(x1 - 5, g - 9, 5, WOOD2, WOOD3, true);
        }
        "oil_press" => {
            // a hollowed log press with wedges, and oil jars
            c.s.rect(x0 + 2, g - 7, hx1 - x0 - 3, 4, WOOD2);
            c.s.rect(x0 + 2, g - 7, hx1 - x0 - 3, 1, WOOD3);
            c.s.rect(mid - 1, g - 10, 2, 4, WOOD1);
            c.s.rect(mid + 3, g - 9, 2, 3, WOOD1);
            for x in [x0 + 2, x0 + 7, hx1 - 5] {
                c.jar(x, g - 4, BRONZE1, CANARY);
            }
        }
        "sugar_house" => {
            c.s.rect(x0 + 2, g - 5, hx1 - x0 - 3, 2, WOOD3);
            for x in [x0 + 3, mid - 2, hx1 - 7] {
                c.s.rect(x, g - 9, 4, 4, SUGAR);
                c.s.rect(x + 1, g - 10, 2, 1, SUGAR);
                c.s.set(x, g - 8, WALL1);
            }
            // cane crusher: two upright stone rollers
            c.s.rect(x1 - 10, g - 9, 3, 9, STONE1);
            c.s.rect(x1 - 6, g - 9, 3, 9, STONE2);
            c.s.rect(x1 - 11, g - 10, 9, 1, WOOD1);
            c.s.line(x1 - 7, g - 10, x1, g - 12, WOOD2);
            for x in [x1 - 2, x1] {
                c.s.rect(x, g - 8, 1, 8, BULL1);
                c.s.set(x, g - 5, BULL0);
            }
        }
        "boiling_house" => {
            for x in [x0 + 2, mid - 3, hx1 - 8] {
                c.s.rect(x, g - 2, 7, 2, BRICK1);
                c.fire(x + 2, g - 2, 3, 1);
                c.s.rect(x, g - 4, 7, 2, IRON0);
                c.s.rect(x + 1, g - 4, 5, 1, GOLDYEL);
            }
            c.s.rect(x1 - 8, 4, 4, g - 4, BRICK1);
            c.s.rect(x1 - 9, 3, 6, 2, BRICK0);
            c.smoke(x1 - 6, 2);
            c.jar(x1 - 3, g - 4, WALL1, EYE);
        }
        "apothecary" => {
            c.door(mid - 2, g - 8, 4, 8);
            c.window(x0 + 3, g - 9, 3, 4);
            c.window(hx1 - 5, g - 9, 3, 4);
            c.lantern(x0 + 1, wall_top);
            // hanging herb bundles and a gourd sign
            for x in [mid - 6, mid + 5] {
                c.s.rect(x, wall_top + 1, 2, 3, LEAF1);
                c.s.set(x, wall_top + 3, LEAF2);
            }
            c.s.ellipse(hx1 + 2, wall_top + 4, 1, 1, GOLDYEL);
            c.s.ellipse(hx1 + 2, wall_top + 7, 2, 2, GOLDYEL);
        }
        "kiln" | "tile_kiln" => {
            // a long dragon kiln up the slope beside the shed
            for x in (x0 + 2..hx1 - 1).step_by(4) {
                c.s.rect(x, g - 6, 3, 6, ROOFG1);
                c.s.rect(x, g - 6, 3, 1, ROOFG2);
            }
            c.s.ellipse(x1 - 6, g - 4, 6, 6, BRICK1);
            c.s.rect(x1 - 12, g - 4, 13, 5, BRICK1);
            shade_mass(&mut c.s, x1 - 6, g - 4, 6, 6, BRICK1, BRICK0, BRICK2);
            c.s.rect(x1 - 8, g - 3, 4, 3, INK);
            c.fire(x1 - 7, g - 2, 2, 2);
            c.s.rect(x1 - 3, 2, 3, g - 9, BRICK1);
            c.s.rect(x1 - 4, 1, 5, 2, BRICK0);
            c.smoke(x1 - 2, 0);
        }
        "pottery" => {
            c.s.rect(mid - 3, g - 3, 6, 3, WOOD1);
            c.s.ellipse(mid, g - 4, 3, 1, WOOD2);
            c.s.rect(mid - 1, g - 7, 3, 3, RCLAY);
            c.s.set(mid - 1, g - 7, BRICK2);
            for x in [x0 + 2, x0 + 6, hx1 - 5] {
                c.jar(x, g - 4, RCLAY, BRICK2);
            }
            // a small kiln in the yard
            c.s.ellipse(x1 - 5, g - 4, 5, 5, BRICK1);
            c.s.rect(x1 - 10, g - 4, 11, 5, BRICK1);
            shade_mass(&mut c.s, x1 - 5, g - 4, 5, 5, BRICK1, BRICK0, BRICK2);
            c.s.rect(x1 - 7, g - 3, 4, 3, INK);
            c.fire(x1 - 6, g - 2, 2, 2);
            c.smoke(x1 - 5, g - 10);
        }
        "painters_studio" => {
            // scrolls hung on the back wall, an easel table with brushes and bowls
            for (x, col) in [(x0 + 2, JADE1), (mid - 1, PORC), (hx1 - 4, RED1)] {
                c.s.rect(x, wall_top + 2, 3, 7, PAPER1);
                c.s.rect(x, wall_top + 1, 3, 1, WOOD0);
                c.s.set(x + 1, wall_top + 4, col);
                c.s.set(x + 1, wall_top + 5, col);
                c.s.set(x, wall_top + 6, col);
            }
            c.bench(x0 + 2, g - 3, hx1 - x0 - 3, 0);
            c.s.set(mid - 3, g - 4, PORC);
            c.s.set(mid + 2, g - 4, CRIMSON);
        }
        "carpenter" | "wagonwright" => {
            c.bench(x0 + 2, g - 5, hx1 - x0 - 3, 2);
            c.s.rect(x0 + 3, g - 7, 6, 2, WOOD3);
            if id == "wagonwright" {
                c.wheel(x1 - 5, g - 6, 5, WOOD1, WOOD2, false);
                c.wheel(mid, g - 9, 3, WOOD1, WOOD2, false);
            } else {
                for y in [g - 2, g - 4, g - 6] {
                    c.s.rect(x1 - 10, y, 11, 2, WOOD3);
                    c.s.rect(x1 - 10, y + 1, 11, 1, WOOD1);
                    c.s.set(x1 - 10, y, WOOD2);
                }
            }
        }
        "smithy" | "smelter" | "foundry" => {
            // the forge's fire under a hood, an anvil, and a tall chimney in the yard
            c.s.rect(x0 + 2, g - 4, 7, 4, BRICK1);
            c.fire(x0 + 3, g - 5, 5, 2);
            c.s.rect(mid, g - 3, 5, 2, IRON1);
            c.s.rect(mid + 1, g - 1, 3, 1, IRON0);
            c.s.rect(mid, g - 3, 5, 1, STEEL);
            let ch_x = x1 - 7;
            let tall = if id == "smithy" { 6 } else { 2 };
            c.s.rect(ch_x - 3, g - 7, 10, 8, BRICK1);
            shade_mass(&mut c.s, ch_x + 2, g - 3, 5, 4, BRICK1, BRICK0, BRICK2);
            if id == "smelter" {
                // a tapering blast furnace, banded in iron
                for y in tall..g - 6 {
                    let hw = 2 + (y - tall) * 3 / (g - 6 - tall).max(1);
                    c.s.rect(ch_x + 2 - hw, y, 2 * hw, 1, BRICK1);
                    c.s.set(ch_x + 2 - hw, y, BRICK2);
                    c.s.set(ch_x + 1 + hw, y, BRICK0);
                    if (y - tall) % 5 == 4 {
                        c.s.rect(ch_x + 2 - hw, y, 2 * hw, 1, IRON0);
                    }
                }
            } else {
                c.s.rect(ch_x, tall, 4, g - 7 - tall, BRICK1);
                c.s.rect(ch_x, tall, 1, g - 7 - tall, BRICK2);
            }
            c.s.rect(ch_x - 1, tall - 1, 6, 2, BRICK0);
            if id == "foundry" {
                c.s.rect(ch_x - 6, 5, 3, g - 12, BRICK1);
                c.s.rect(ch_x - 7, 4, 5, 2, BRICK0);
                c.smoke(ch_x - 5, 3);
            }
            c.fire(ch_x, g - 4, 4, 3);
            c.smoke(ch_x + 2, tall - 2);
            if id == "foundry" {
                // a crucible pouring into moulds
                for x in (mid - 8..mid - 1).step_by(3) {
                    c.s.rect(x, g - 2, 2, 2, SANDY_FG);
                    c.s.set(x, g - 2, FIRE1);
                }
            }
            if id == "smelter" {
                c.s.rect(mid - 7, g - 3, 4, 3, ORE);
                c.s.set(mid - 6, g - 3, COPPER1);
            }
        }
        "treasury" => {
            c.door(mid - 3, g - 9, 6, 9);
            c.plaque(mid - 4, wall_top + 1, 8);
            c.s.rect(x0 + 2, g - 6, 4, 6, IRON0);
            c.s.rect(hx1 - 5, g - 6, 4, 6, IRON0);
            c.s.set(x0 + 3, g - 4, GOLDYEL);
            c.s.set(hx1 - 4, g - 4, GOLDYEL);
            c.lantern(x0 + 1, wall_top);
            c.lantern(hx1 - 1, wall_top);
        }
        "mirror_hall" => {
            // an open pavilion, a round window like a mirror
            c.s.ellipse(mid, g - 7, 4, 4, RED0);
            c.s.ellipse(mid, g - 7, 3, 3, if lit { WINDOW } else { SILVER0 });
            c.s.set(mid - 1, g - 8, EYE);
            c.window(x0 + 3, g - 9, 3, 5);
            c.window(hx1 - 5, g - 9, 3, 5);
        }
        _ => {
            c.bench(x0 + 2, g - 4, hx1 - x0 - 3, 1);
        }
    }
    c.roof(1, cw - 2 - if yard { 12 } else { 0 }, 0, wall_top, roof);
    c.finish()
}

const MARSH_FG: u8 = BULL1;
const WATER_FG: u8 = SKYBLUE;
const SANDY_FG: u8 = PAPER0;
