//! Drawing: the Between, islands, viaducts, pieces, effects, fog, the planning overlays, the bars,
//! the title and end screens, the guided first minute and the feedback bar. Everything is integer
//! pixels in the 640 x 360 indexed framebuffer, and no colour is ever blended.

use crate::art::{self, *};
use crate::data::{rules as R, *};
use crate::fb::{Fb, FB_H, FB_W};
use crate::game::*;
use crate::sim::combat::{self, seen_by};
use crate::sim::orders::check;
use crate::sim::{idx, inb, Order, Piece, World, MAP_H, MAP_W};

fn hash(x: i32, y: i32, s: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (s as u32).wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

pub fn minimap_origin() -> (i32, i32) {
    (FB_W - MAP_W / 2 - 4, FB_H - PANEL + 6)
}

/// The base of each faction's viaduct deck ramp.
fn deck(f: Faction) -> u8 {
    let p = f.pal();
    match f {
        Faction::Electric => p + 6,
        Faction::Marsh => p + 3,
        Faction::Rad => p,
        _ => p,
    }
}

struct V<'a> {
    g: &'a Game,
    w: &'a World,
    viewer: Option<u8>,
    planning: bool,
}

impl V<'_> {
    fn sx(&self, px: i32) -> i32 {
        px - self.g.cam.0
    }
    fn sy(&self, py: i32) -> i32 {
        py - self.g.cam.1 + TOP
    }
    fn tile_seen(&self, x: i32, y: i32) -> bool {
        match self.viewer {
            None => true,
            Some(v) => inb(x, y) && self.w.sight.seen[v as usize][idx(x, y)],
        }
    }
    fn piece_visible(&self, q: &Piece) -> bool {
        match self.viewer {
            None => true,
            Some(v) => seen_by(self.w, v, q),
        }
    }
}

pub fn draw(g: &mut Game) {
    let mut fb = std::mem::take(&mut g.fb);
    match g.screen {
        Screen::Title => title(&mut fb, g),
        Screen::Pass(p) => pass(&mut fb, g, p),
        _ => {
            let planning = g.screen == Screen::Plan;
            let w = if planning { &g.preview } else { &g.world };
            let viewer = match g.mode {
                Mode::Bot => Some(0),
                Mode::Hotseat if planning => Some(g.active),
                Mode::Hotseat => None,
            };
            let v = V { g, w, viewer, planning };
            world(&mut fb, &v);
            if planning {
                tool_overlay(&mut fb, &v);
            }
            hover(&mut fb, &v);
            top_bar(&mut fb, &v);
            panel(&mut fb, &v);
            lesson(&mut fb, &v);
            button_tip(&mut fb, &v);
            if let (Some(at), Some(_)) = (g.msg_at, &g.msg) {
                fb.circle_dotted(v.sx(at.0 * TILE + 4), v.sy(at.1 * TILE + 4), 10, YELLOW, 2);
            }
            if let Some((m, _)) = &g.msg {
                let (mx, my) = g.mouse;
                let wdt = Fb::text_width(m, 1) + 6;
                let x = (mx + 10).min(FB_W - wdt - 2);
                fb.rect(x, my - 14, wdt, 11, UI0);
                fb.frame(x, my - 14, wdt, 11, RED);
                fb.text(m, x + 3, my - 12, RED, 1);
            }
            if g.screen == Screen::End {
                end(&mut fb, &v);
            }
        }
    }
    feedback(&mut fb, g);
    g.fb = fb;
}

// ---- the world -----------------------------------------------------------------------------

fn world(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    // The Between: a dark gulf with two layers of stars that drift at different depths.
    fb.rect(0, TOP, FB_W, FB_H - TOP - PANEL, VOID1);
    for (layer, div, cell, col) in [(0, 4, 24, STAR_DIM), (1, 2, 40, STAR), (2, 3, 64, VOID3)] {
        let (ox, oy) = (g.cam.0 / div, g.cam.1 / div);
        let x0 = ox.div_euclid(cell) - 1;
        let y0 = oy.div_euclid(cell) - 1;
        for cy in y0..y0 + (FB_H / cell) + 3 {
            for cx in x0..x0 + (FB_W / cell) + 3 {
                let h = hash(cx, cy, layer);
                let px = cx * cell + (h % cell as u32) as i32 - ox;
                let py = cy * cell + ((h >> 8) % cell as u32) as i32 - oy + TOP;
                if py < TOP || py >= FB_H - PANEL {
                    continue;
                }
                if layer == 2 {
                    // Faint nebular dust.
                    if h % 5 == 0 {
                        fb.checker(px, py, 6, 3, VOID2);
                    }
                } else if h % 3 != 0 {
                    fb.pset(px, py, col);
                    if layer == 1 && h % 11 == 0 {
                        fb.pset(px + 1, py, STAR_DIM);
                        fb.pset(px - 1, py, STAR_DIM);
                        fb.pset(px, py + 1, STAR_DIM);
                        fb.pset(px, py - 1, STAR_DIM);
                    }
                }
            }
        }
    }
    let tx0 = (g.cam.0.div_euclid(TILE) - 1).max(0);
    let ty0 = (g.cam.1.div_euclid(TILE) - 1).max(0);
    let tx1 = ((g.cam.0 + FB_W) / TILE + 2).min(MAP_W);
    let ty1 = ((g.cam.1 + VIEW_H) / TILE + 2).min(MAP_H);
    let land = |x: i32, y: i32| w.map.is_land(x, y);
    // Undersides first: rock hangs below every island edge, so islands float.
    for y in ty0..ty1 {
        for x in tx0..tx1 {
            if land(x, y) && !land(x, y + 1) {
                let (px, py) = (v.sx(x * TILE), v.sy((y + 1) * TILE));
                let depth = 2 + (hash(x, y, 9) % 2) as i32;
                for d in 0..depth {
                    let inset = d * 2 / depth;
                    let col = if d < depth / 2 { ROCK1 } else { ROCK0 };
                    fb.rect(px + inset, py + d, TILE - inset * 2, 1, col);
                }
                fb.rect(px + 1, py + depth, TILE - 2, 1, INK);
            }
            if let Some(b) = w.bridges[idx(x, y)] {
                let _ = b;
                if !land(x, y + 1) && w.bridges.get(idx(x, (y + 1).min(MAP_H - 1))).is_some_and(|o| o.is_none()) {
                    fb.checker(v.sx(x * TILE), v.sy((y + 1) * TILE), TILE, 2, VOID0);
                }
            }
        }
    }
    // Land.
    for y in ty0..ty1 {
        for x in tx0..tx1 {
            let Some(k) = w.map.islet_at(x, y) else { continue };
            let (px, py) = (v.sx(x * TILE), v.sy(y * TILE));
            let home = w.map.islets[k].home;
            // Every islet is debris of one of the seven worlds; a home island is all one world.
            let tint = match home {
                Some(p) => w.faction(p).pal(),
                None => FACTIONS[k % 7].pal(),
            };
            fb.rect(px, py, TILE, TILE, ROCK1);
            for i in 0..6 {
                let h = hash(x * 8 + i, y, 3);
                fb.pset(px + (h % 8) as i32, py + ((h >> 4) % 8) as i32, if i % 2 == 0 { ROCK0 } else { ROCK2 });
            }
            let specks = if home.is_some() { 5 } else { 1 };
            for i in 0..specks {
                let h = hash(x * 5 + i, y * 3, 11);
                let c = if home.is_some() && i % 2 == 1 { tint } else { tint + 1 };
                fb.pset(px + (h % 8) as i32, py + ((h >> 4) % 8) as i32, c);
            }
            if !land(x, y - 1) {
                fb.rect(px, py, TILE, 1, if home.is_some() { tint + 2 } else { ROCK3 });
                fb.rect(px, py + 1, TILE, 1, if home.is_some() { tint + 1 } else { ROCK2 });
                fb.rect(px, py - 1, TILE, 1, INK);
            }
            if !land(x - 1, y) {
                fb.rect(px, py, 1, TILE, INK);
            }
            if !land(x + 1, y) {
                fb.rect(px + TILE - 1, py, 1, TILE, INK);
            }
            if let Some(wt) = w.map.islets[k].well {
                if wt == (x, y) {
                    let s = g.art.get("common.well");
                    if w.map.islets[k].well_light > 0 {
                        fb.blit(s, px, py);
                    } else {
                        fb.blit_map(s, px, py, &dark_map(0), false, false);
                    }
                }
            }
        }
    }
    // Ley lines, panes and cables lie under the pieces.
    for &(o, a, b) in &w.span.ley_lines {
        if v.viewer.is_none_or(|vw| vw == o) || v.tile_seen(a.0, a.1) {
            fb.line_dotted(v.sx(a.0 * TILE + 4), v.sy(a.1 * TILE + 4), v.sx(b.0 * TILE + 4), v.sy(b.1 * TILE + 4), 67, 3, (g.t / 4) as i32);
        }
    }
    for &(o, a, b) in &w.span.pane_lines {
        if !v.tile_seen(a.0, a.1) && v.viewer != Some(o) {
            continue;
        }
        let col = team(o)[2];
        let (x0, y0, x1, y1) = (v.sx(a.0 * TILE + 4), v.sy(a.1 * TILE + 3), v.sx(b.0 * TILE + 4), v.sy(b.1 * TILE + 3));
        fb.line_dotted(x0, y0, x1, y1, col, 2, 0);
        fb.line_dotted(x0, y0 - 1, x1, y1 - 1, w.faction(o).pal() + 7, 2, 1);
    }
    for &(o, a, b) in &w.span.cables {
        let _ = o;
        fb.line(v.sx(a.0 * TILE + 4), v.sy(a.1 * TILE + 1), v.sx(b.0 * TILE + 4), v.sy(b.1 * TILE + 1), INK);
    }
    for q in w.pieces.iter().filter(|q| q.kind == Kind::Pylon && q.built && q.link.is_some() && q.prog < R::CABLE_TICKS) {
        if let Some(o) = q.link.and_then(|o| w.piece(o)) {
            if q.id < o.id {
                fb.line_dotted(v.sx(q.x * TILE + 4), v.sy(q.y * TILE + 1), v.sx(o.x * TILE + 4), v.sy(o.y * TILE + 1), team(q.owner)[1], 3, 0);
            }
        }
    }
    // Viaducts.
    let real = &g.world;
    for y in ty0..ty1 {
        for x in tx0..tx1 {
            let Some(b) = w.bridges[idx(x, y)] else { continue };
            if v.viewer.is_some_and(|vw| vw != b.owner) && !v.tile_seen(x, y) {
                continue;
            }
            let (px, py) = (v.sx(x * TILE), v.sy(y * TILE));
            let f = w.faction(b.owner);
            let d = deck(f);
            let same = |xx: i32, yy: i32| inb(xx, yy) && (w.bridges[idx(xx, yy)].is_some_and(|o| o.owner == b.owner) || w.map.is_land(xx, yy));
            let horiz = same(x - 1, y) || same(x + 1, y);
            fb.rect(px, py, TILE, TILE, d + 1);
            // Planks across the deck.
            for i in (0..TILE).step_by(2) {
                if horiz {
                    fb.rect(px + i, py + 1, 1, TILE - 2, d);
                } else {
                    fb.rect(px + 1, py + i, TILE - 2, 1, d);
                }
            }
            let t = team(b.owner);
            if !same(x, y - 1) {
                fb.rect(px, py, TILE, 1, INK);
                fb.rect(px, py + 1, TILE, 1, t[1]);
            }
            if !same(x, y + 1) {
                fb.rect(px, py + TILE - 1, TILE, 1, INK);
                fb.rect(px, py + TILE - 2, TILE, 1, t[0]);
            }
            if !same(x - 1, y) {
                fb.rect(px, py, 1, TILE, INK);
                fb.rect(px + 1, py, 1, TILE, d + 2);
            }
            if !same(x + 1, y) {
                fb.rect(px + TILE - 1, py, 1, TILE, INK);
            }
            if !b.hard {
                let h = hash(x, y, 7);
                let cx = px + 2 + (h % 3) as i32;
                fb.pset(cx, py + 2, INK);
                fb.pset(cx + 1, py + 3, INK);
                fb.pset(cx + 1, py + 4, INK);
                fb.pset(cx + 2, py + 5, INK);
                fb.pset(cx - 1, py + 5, INK);
            }
            if b.cut >= 0 {
                fb.checker(px, py, TILE, TILE, VOID0);
            }
            // A tile laid in this plan.
            if v.planning && real.bridges[idx(x, y)].is_none() {
                fb.frame_dotted(px, py, TILE, TILE, YELLOW);
            }
        }
    }
    // Pieces, back to front.
    let mut order: Vec<&Piece> = w.pieces.iter().filter(|q| !q.mobile).collect();
    order.sort_by_key(|q| (q.y + q.size(), q.x));
    for q in order {
        if !v.piece_visible(q) {
            continue;
        }
        draw_piece(fb, v, q);
    }
    // The Express.
    for e in &w.express {
        if e.wait > 0 || e.route.len() < 2 {
            continue;
        }
        let a = e.route[e.i];
        let nb = if e.forward { e.route.get(e.i + 1) } else if e.i > 0 { e.route.get(e.i - 1) } else { None };
        let (px, py) = match nb {
            Some(n) => (a.0 * TILE + (n.0 - a.0) * e.prog * TILE / TILE_STEPS, a.1 * TILE + (n.1 - a.1) * e.prog * TILE / TILE_STEPS),
            None => (a.0 * TILE, a.1 * TILE),
        };
        let horiz = nb.is_some_and(|n| n.1 == a.1);
        let s = g.art.get(if horiz { "electric.express_h" } else { "electric.express_v" });
        if v.tile_seen(a.0, a.1) || v.viewer == Some(e.owner) {
            fb.blit_map(s, v.sx(px), v.sy(py), &team_map(e.owner), false, false);
        }
    }
    // Moonlets and rogue bodies.
    for q in w.pieces.iter().filter(|q| q.mobile) {
        if !v.piece_visible(q) {
            continue;
        }
        let (px, py) = (v.sx(q.x * TILE), v.sy(q.y * TILE));
        if q.kind == Kind::Moonlet {
            fb.blit_map(g.art.get("carto.moonlet"), px + 1, py + 1, &team_map(q.owner), false, !q.built);
        } else {
            let s = g.art.get(if (g.t / 4) % 2 == 0 { "carto.rogue_a" } else { "carto.rogue_b" });
            let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][q.facing as usize % 4];
            let off = TILE - (q.cooldown * TILE / R::ROGUE_STEP).clamp(0, TILE);
            fb.blit_map(s, px - dx * (TILE - off), py - dy * (TILE - off), &team_map(q.owner), false, false);
        }
    }
    // Light and build streams on the move.
    for m in &w.movers {
        if v.viewer.is_some_and(|vw| vw != m.owner) && !v.tile_seen(m.x, m.y) {
            continue;
        }
        let (mut px, mut py) = (m.x * TILE + 3, m.y * TILE + 3);
        if let Some((nx, ny)) = m.next {
            px += (nx - m.x) * m.prog * TILE / TILE_STEPS;
            py += (ny - m.y) * m.prog * TILE / TILE_STEPS;
        }
        let (px, py) = (v.sx(px), v.sy(py));
        match m.kind {
            crate::sim::MoverKind::Pulse(_) => {
                fb.rect(px, py, 2, 2, WELL2);
                fb.pset(px - 1, py, WELL1);
                fb.pset(px + 2, py + 1, WELL1);
            }
            crate::sim::MoverKind::Stream(id) => {
                let t = team(m.owner);
                // A faint line to the site it's building.
                if v.viewer.is_none_or(|vw| vw == m.owner) {
                    if let Some(site) = w.piece(id) {
                        let s = site.size();
                        fb.line_dotted(px, py, v.sx(site.x * TILE + s * 4), v.sy(site.y * TILE + s * 4), t[0], 4, (g.t / 2) as i32);
                    }
                }
                fb.rect(px - 1, py - 1, 3, 3, t[2]);
                fb.pset(px, py, WHITE);
            }
        }
    }
    // Lobs in flight, on an arc.
    for l in &w.lobs {
        let (fx0, fy0) = (l.from.0 * TILE + 4, l.from.1 * TILE + 4);
        let (fx1, fy1) = (l.to.0 * TILE + 4, l.to.1 * TILE + 4);
        let t = l.t.min(l.total);
        let x = fx0 + (fx1 - fx0) * t / l.total.max(1);
        let lift = 4 * (12 + l.total) * t * (l.total - t) / (l.total * l.total).max(1);
        let y = fy0 + (fy1 - fy0) * t / l.total.max(1) - lift;
        let col = if l.venom { VENOM } else { combat_colour(w.faction(l.owner)) };
        let (sx, sy) = (v.sx(x), v.sy(y));
        fb.rect(sx - 1, sy - 1, 3, 3, INK);
        fb.pset(sx, sy, col);
        fb.checker(v.sx(x) - 1, v.sy(fy0 + (fy1 - fy0) * t / l.total.max(1)), 3, 1, VOID0);
    }
    // Effects.
    for f in &g.fx {
        match *f {
            Fx::Beam { from, to, col, t } => {
                fb.line(v.sx(from.0), v.sy(from.1), v.sx(to.0), v.sy(to.1), if t > 2 { BEAM } else { col });
                fb.line(v.sx(from.0) + 1, v.sy(from.1), v.sx(to.0) + 1, v.sy(to.1), col);
            }
            Fx::Tracer { from, to, col, t } => {
                // A dotted trail from the shooter, solid at the target end.
                fb.line_dotted(v.sx(from.0), v.sy(from.1), v.sx(to.0), v.sy(to.1), col, 2, t);
                let k = 3 - t.clamp(0, 3);
                let (x0, y0) = (from.0 + (to.0 - from.0) * k / 3, from.1 + (to.1 - from.1) * k / 3);
                fb.line(v.sx(x0), v.sy(y0), v.sx(to.0), v.sy(to.1), col);
            }
            Fx::Spark { at, t } => {
                let (x, y) = (v.sx(at.0), v.sy(at.1));
                let c = if t == 0 { WHITE } else { YELLOW };
                fb.pset(x, y, c);
                fb.pset(x - 1 - t, y, c);
                fb.pset(x + 1 + t, y, c);
                fb.pset(x, y - 1 - t, c);
                fb.pset(x, y + 1 + t, c);
            }
            Fx::Chain { from, to, .. } => {
                let (mx, my) = ((from.0 + to.0) / 2 + 3, (from.1 + to.1) / 2 - 3);
                fb.line(v.sx(from.0), v.sy(from.1), v.sx(mx), v.sy(my), BEAM);
                fb.line(v.sx(mx), v.sy(my), v.sx(to.0), v.sy(to.1), 52);
            }
            Fx::Blast { at, r, t } => {
                let rr = r * (t + 1) / 4 + 1;
                let col = [WHITE, YELLOW, HEAT, RED, ROCK1, ROCK0][t.clamp(0, 5) as usize];
                fb.circle_dotted(v.sx(at.0), v.sy(at.1), rr, col, 1);
                if t < 2 {
                    fb.rect(v.sx(at.0) - 1, v.sy(at.1) - 1, 3, 3, WHITE);
                }
            }
            Fx::Ring { at, r, col, t } => {
                fb.circle_dotted(v.sx(at.0), v.sy(at.1), (r * (t + 1) / 8).max(2), col, 2);
            }
            Fx::Fall { kind, look, owner, age, at, t } => {
                // Dropping into the void, smaller rows lost as it goes.
                let s = g.art.piece(kind, look, age, 1, false);
                let size = stats(kind, age).size;
                let px = v.sx(at.0 + size * 4 - s.w / 2);
                let py = v.sy(at.1 + size * TILE - s.h) + t * t / 2;
                fb.blit_map(s, px, py, &dark_map(owner), false, t > 6);
            }
            Fx::Cross { at, t } => {
                if t < 20 {
                    let (x, y) = (v.sx(at.0), v.sy(at.1));
                    fb.line(x - 3, y - 3, x + 3, y + 3, RED);
                    fb.line(x - 3, y + 3, x + 3, y - 3, RED);
                }
            }
            Fx::Rise { at, sprite, t } => {
                fb.blit(g.art.get(sprite), v.sx(at.0) - 2, v.sy(at.1) - 8 - t);
            }
            Fx::Dust { at, t } => {
                for i in 0..4 {
                    let h = hash(at.0, at.1, i);
                    fb.pset(v.sx(at.0) + (h % 7) as i32 - 3, v.sy(at.1) + t * 2 + ((h >> 4) % 3) as i32, ROCK2);
                }
            }
        }
    }
    // Fog: what the viewer can't see now is dimmed.
    if let Some(vw) = v.viewer {
        let seen = &w.sight.seen[vw as usize];
        if !seen.is_empty() {
            for y in ty0..ty1 {
                for x in tx0..tx1 {
                    if !seen[idx(x, y)] {
                        fb.checker(v.sx(x * TILE), v.sy(y * TILE), TILE, TILE, VOID0);
                    }
                }
            }
        }
    }
}

fn combat_colour(f: Faction) -> u8 {
    f.pal() + 7
}

fn piece_map(w: &World, q: &Piece) -> [u8; 256] {
    if q.bewitched > 0 {
        hex_map(q.owner)
    } else if combat::is_dark(w, q) {
        dark_map(q.owner)
    } else if q.look != w.faction(q.owner) {
        brass_map(q.owner)
    } else {
        team_map(q.owner)
    }
}

fn sprite_pos(q: &Piece, s: &Sprite) -> (i32, i32) {
    let size = q.size();
    (q.x * TILE + size * TILE / 2 - s.w / 2, (q.y + size) * TILE - s.h)
}

fn draw_piece(fb: &mut Fb, v: &V, q: &Piece) {
    let g = v.g;
    let w = v.w;
    let young = q.look == Faction::Marsh && w.grown_pct(q) < 70;
    // A Wrong Turn looks like a Long Hall to the enemy, with a facing that isn't real.
    let s = g.art.piece(q.kind, q.look, q.age, q.level, young);
    let (px, py) = sprite_pos(q, s);
    let (x, y) = (v.sx(px), v.sy(py));
    let planned = v.planning && g.world.piece(q.id).is_none();
    let flip = q.kind == Kind::Beta && q.facing == 1;
    fb.blit_map(s, x, y, &piece_map(w, q), flip, !q.built);
    if planned {
        let size = q.size();
        fb.frame_dotted(v.sx(q.x * TILE), v.sy(q.y * TILE), size * TILE, size * TILE, YELLOW);
    }
    let st = q.stats();
    let size = q.size();
    let (fx, fy) = (v.sx(q.x * TILE), v.sy(q.y * TILE));
    // Facing marker: a small arrow at the edge of the footprint.
    let faced = st.facing && !matches!(q.kind, Kind::Beta | Kind::Moonlet) || q.kind == Kind::WrongTurn;
    if faced {
        let c = team(q.owner)[2];
        let mid = size * TILE / 2;
        let f = if q.kind == Kind::WrongTurn { (q.id as u8 * 7 + 1) % 4 } else { q.facing };
        match f {
            0 => {
                fb.rect(fx + mid - 1, fy - 2, 2, 1, c);
                fb.rect(fx + mid - 2, fy - 1, 4, 1, c);
            }
            1 => {
                fb.rect(fx + size * TILE + 1, fy + mid - 1, 1, 2, c);
                fb.rect(fx + size * TILE, fy + mid - 2, 1, 4, c);
            }
            2 => {
                fb.rect(fx + mid - 1, fy + size * TILE + 1, 2, 1, c);
                fb.rect(fx + mid - 2, fy + size * TILE, 4, 1, c);
            }
            _ => {
                fb.rect(fx - 2, fy + mid - 1, 1, 2, c);
                fb.rect(fx - 1, fy + mid - 2, 1, 4, c);
            }
        }
    }
    // Health, when hurt.
    let top = y - 3;
    if q.hp < q.max_hp && q.built {
        let wdt = (size * TILE - 2).max(6);
        let bx = fx + 1;
        fb.rect(bx - 1, top - 1, wdt + 2, 3, INK);
        let fill = (q.hp.max(0) * wdt / q.max_hp.max(1)).max(1);
        let col = if q.hp * 2 > q.max_hp { GREEN } else if q.hp * 4 > q.max_hp { YELLOW } else { RED };
        fb.rect(bx, top, fill, 1, col);
    }
    // Status icons.
    let mut icons: Vec<&str> = vec![];
    if q.venom > 0 {
        icons.push("common.st_venom");
    }
    if q.bewitched > 0 {
        icons.push("common.st_bewitched");
    }
    if q.charted >= w.tick && w.faction(1 - q.owner) == Faction::Carto {
        icons.push("common.st_charted");
    }
    if combat::is_dark(w, q) {
        icons.push("common.st_dark");
    }
    if q.look == Faction::Marsh && q.built && q.grow < R::GROW_TICKS && q.kind != Kind::Core {
        icons.push("common.st_growing");
    }
    let mine = v.viewer.is_none_or(|vw| vw == q.owner);
    if mine && w.faction(q.owner) == Faction::Lost && !seen_by(w, 1 - q.owner, q) && q.kind != Kind::Core {
        icons.push("common.st_hidden");
    }
    let idle = mine && v.planning && q.built && st.shape == Shape::Line && w.tick - q.fired_at > ROUND_TICKS * 2 && w.tick > ROUND_TICKS * 3;
    for (i, k) in icons.iter().enumerate() {
        fb.blit(g.art.get(k), fx + i as i32 * 6, top - 7);
    }
    if idle {
        // A Line gun with nothing in its line: a grey "z".
        let ix = fx + icons.len() as i32 * 6;
        fb.text("Z", ix, top - 8, DIM, 1);
    }
    if q.kind == Kind::NextGame {
        for c in 0..q.credits {
            fb.rect(fx + 2 + c * 3, fy + size * TILE - 3, 2, 2, YELLOW);
        }
    }
    if q.kind == Kind::Antimatter && q.built {
        // Brighter as it charges.
        let r = 2 + (st.reload - q.cooldown).max(0) * 6 / st.reload.max(1);
        fb.circle_dotted(fx + TILE, fy + TILE - 2, r, 102, 2);
    }
}

// ---- planning overlays ---------------------------------------------------------------------

/// A hypothetical piece for previews.
fn ghost_piece(v: &V, kind: Kind, look: Faction, x: i32, y: i32, facing: u8) -> Piece {
    let age = if look == v.w.faction(v.g.active) { v.w.players[v.g.active as usize].age } else { 0 };
    let mut p = v.w.pieces[0].clone();
    p.id = u32::MAX - 1;
    p.owner = v.g.active;
    p.kind = kind;
    p.look = look;
    p.age = age;
    p.x = x;
    p.y = y;
    p.facing = facing;
    p.mobile = false;
    p.bewitched = 0;
    p.level = 1;
    p.hold = 0;
    p
}

fn reach(fb: &mut Fb, v: &V, q: &Piece, col: u8) {
    let st = q.stats();
    let (cx, cy) = q.c2();
    let (sx, sy) = (v.sx(cx * TILE / 2), v.sy(cy * TILE / 2));
    let r = match q.kind {
        Kind::Cabinet => [7, 9, 11][(q.level.clamp(1, 3) - 1) as usize],
        Kind::LongHall => [24, 27, 30][(q.level.clamp(1, 3) - 1) as usize],
        _ => st.range,
    };
    if st.is_source() {
        let fr = crate::sim::span::field_radius(q);
        fb.circle_dotted(sx, sy, fr * TILE, team(q.owner)[2], 3);
    }
    match st.shape {
        Shape::Ring | Shape::Lob | Shape::Aura => {
            if r > 0 {
                fb.circle_dotted(sx, sy, r * TILE, col, 2);
            }
            if st.min_range > 0 {
                fb.circle_dotted(sx, sy, st.min_range * TILE, RED, 3);
            }
        }
        Shape::Cone => {
            let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][q.facing as usize % 4];
            let (px, py) = (-dy, dx);
            let l = r * TILE;
            for s in [-1, 1] {
                fb.line_dotted(sx, sy, sx + dx * l + px * s * l * 577 / 1000, sy + dy * l + py * s * l * 577 / 1000, col, 2, 0);
            }
        }
        Shape::Line | Shape::Drift => {
            let (hits, path) = combat::ray(v.w, q, if q.kind == Kind::Zeta { R::ZETA_PIERCE } else { 1 }, false, false);
            let mut last = (sx, sy);
            for (i, &(tx, ty)) in path.iter().enumerate() {
                let p = (v.sx(tx * TILE + 4), v.sy(ty * TILE + 4));
                if i % 2 == 0 {
                    fb.pset(p.0, p.1, col);
                }
                last = p;
            }
            let _ = last;
            for h in hits {
                if let Some(t) = v.w.piece(h) {
                    let s = t.size();
                    fb.frame(v.sx(t.x * TILE) - 1, v.sy(t.y * TILE) - 1, s * TILE + 2, s * TILE + 2, RED);
                }
            }
        }
        _ => {}
    }
}

fn tool_overlay(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    let a = g.active;
    let Some(o) = g.tool_order() else {
        return;
    };
    let ok = check(w, a, &o);
    // Why not, beside the pointer, all the time it's red.
    if let Err(no) = ok {
        {
            let (mx, my) = g.mouse;
            let m = no.word();
            let wdt = Fb::text_width(m, 1) + 6;
            let x = (mx + 10).min(FB_W - wdt - 2);
            fb.rect(x, my + 10, wdt, 11, UI0);
            fb.frame(x, my + 10, wdt, 11, RED);
            fb.text(m, x + 3, my + 12, RED, 1);
        }
    }
    match o {
        Order::Bridge { slot, rot, x, y } => {
            if let Some(r) = w.players[a as usize].rack[slot] {
                let hard = r.rounds >= HARDEN_ROUNDS;
                // The islets this piece would join light up in yellow.
                if ok.is_ok() {
                    let mut joined: Vec<usize> = vec![];
                    for (dx, dy) in poly_tiles(r.poly, rot) {
                        for (ex, ey) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let (nx, ny) = (x + dx + ex, y + dy + ey);
                            if let Some(k) = w.map.islet_at(nx, ny) {
                                if !w.span.on[a as usize][idx(nx, ny)] && w.map.islets[k].home.is_none() && !joined.contains(&k) {
                                    joined.push(k);
                                }
                            }
                        }
                    }
                    for k in joined {
                        for &(tx, ty) in &w.map.islets[k].tiles {
                            fb.frame_dotted(v.sx(tx * TILE), v.sy(ty * TILE), TILE, TILE, YELLOW);
                        }
                        if let Some(wt) = w.map.islets[k].well {
                            fb.blit(g.art.get("common.icon_light"), v.sx(wt.0 * TILE), v.sy(wt.1 * TILE) - 9);
                        }
                    }
                }
                for (dx, dy) in poly_tiles(r.poly, rot) {
                    let (px, py) = (v.sx((x + dx) * TILE), v.sy((y + dy) * TILE));
                    if ok.is_ok() {
                        fb.checker(px, py, TILE, TILE, team(a)[if hard { 2 } else { 1 }]);
                        fb.frame(px, py, TILE, TILE, team(a)[1]);
                    } else {
                        fb.checker(px, py, TILE, TILE, RED);
                    }
                }
            }
        }
        Order::Build { kind, look, x, y, facing, anchor } => {
            // Where the fields allow this tier.
            let st = stats(kind, w.players[a as usize].age);
            let need = if look == Faction::Chron { if kind == Kind::GreatWork { 2 } else { 1 } } else { st.tier.max(1) };
            if !matches!(kind, Kind::Tap | Kind::Relay) {
                let f = &w.span.fields[a as usize];
                let tx0 = (g.cam.0 / TILE).max(0);
                let ty0 = (g.cam.1 / TILE).max(0);
                for ty in ty0..(ty0 + VIEW_H / TILE + 2).min(MAP_H) {
                    for tx in tx0..(tx0 + FB_W / TILE + 2).min(MAP_W) {
                        let n = f[idx(tx, ty)];
                        if n >= need {
                            fb.pset(v.sx(tx * TILE + 4), v.sy(tx * 0 + ty * TILE + 4), team(a)[1]);
                            if n >= 2 {
                                fb.pset(v.sx(tx * TILE + 3), v.sy(ty * TILE + 3), team(a)[2]);
                            }
                        }
                    }
                }
            }
            if kind == Kind::Moonlet {
                if let Some(an) = anchor.and_then(|id| w.piece(id)) {
                    let (cx, cy) = an.c2();
                    fb.circle_dotted(v.sx(cx * TILE / 2), v.sy(cy * TILE / 2), R::MOON_R * TILE, if ok.is_ok() { team(a)[2] } else { RED }, 2);
                }
                return;
            }
            if st.shape == Shape::Line {
                // Guides along the rival Core's rows and columns: where a Line gun hits it.
                if let Some(c) = w.core(1 - a) {
                    let col = team(1 - a)[1];
                    for k in 0..3 {
                        fb.line_dotted(0, v.sy((c.y + k) * TILE + 4), FB_W - 1, v.sy((c.y + k) * TILE + 4), col, 4, k);
                        fb.line_dotted(v.sx((c.x + k) * TILE + 4), TOP, v.sx((c.x + k) * TILE + 4), FB_H - PANEL - 1, col, 4, k);
                    }
                }
            }
            let gp = ghost_piece(v, kind, look, x, y, facing);
            let s = g.art.piece(kind, look, gp.age, 1, false);
            let (px, py) = sprite_pos(&gp, s);
            if ok.is_ok() {
                fb.blit_map(s, v.sx(px), v.sy(py), &if look != w.faction(a) { brass_map(a) } else { team_map(a) }, kind == Kind::Beta && facing == 1, true);
                reach(fb, v, &gp, YELLOW);
            } else {
                for sy in 0..s.h {
                    for sx in 0..s.w {
                        if s.px[(sy * s.w + sx) as usize] != 0 && (sx + sy) % 2 == 0 {
                            fb.pset(v.sx(px) + sx, v.sy(py) + sy, RED);
                        }
                    }
                }
            }
            if st.facing && kind != Kind::Beta {
                let size = st.size;
                let (cx, cy) = (v.sx(x * TILE + size * 4), v.sy(y * TILE + size * 4));
                let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][facing as usize % 4];
                fb.line(cx, cy, cx + dx * (size * 4 + 6), cy + dy * (size * 4 + 6), YELLOW);
            }
        }
        Order::Salvage { id } => {
            if let Some(q) = w.piece(id) {
                let s = q.size();
                fb.frame(v.sx(q.x * TILE) - 1, v.sy(q.y * TILE) - 1, s * TILE + 2, s * TILE + 2, RED);
                let (cx, cy) = (v.sx(q.x * TILE + s * 4), v.sy(q.y * TILE + s * 4));
                fb.line(cx - 3, cy - 3, cx + 3, cy + 3, RED);
                fb.line(cx - 3, cy + 3, cx + 3, cy - 3, RED);
            }
        }
        Order::Turn { x, y } => {
            if let Some((old, new)) = crate::sim::orders::turned(w, a, x, y) {
                for (tx, ty) in old {
                    fb.frame_dotted(v.sx(tx * TILE), v.sy(ty * TILE), TILE, TILE, RED);
                }
                for (tx, ty) in new {
                    fb.checker(v.sx(tx * TILE), v.sy(ty * TILE), TILE, TILE, if ok.is_ok() { team(a)[2] } else { RED });
                }
            }
        }
        _ => {}
    }
}

fn hover(fb: &mut Fb, v: &V) {
    let g = v.g;
    if g.tool != Tool::None {
        return;
    }
    let Some((tx, ty)) = g.hover_tile() else { return };
    let w = v.w;
    let q = w.at(tx, ty).or_else(|| w.pieces.iter().find(|q| q.mobile && q.x == tx && q.y == ty));
    let mut lines: Vec<(Option<&str>, String)> = vec![];
    let mut title = String::new();
    let mut col = TEXT;
    if let Some(q) = q.filter(|q| v.piece_visible(q)) {
        reach(fb, v, q, team(q.owner)[2]);
        let st = q.stats();
        // A Wrong Turn is reported to the enemy as a Long Hall.
        let enemy_view = v.viewer.is_some_and(|vw| vw != q.owner);
        let shown = if q.kind == Kind::WrongTurn && enemy_view { stats(Kind::LongHall, 0) } else { st };
        title = shown.name.to_string();
        col = team(q.owner)[2];
        let shape_icon = match shown.shape {
            Shape::Ring => Some("common.icon_ring"),
            Shape::Cone => Some("common.icon_cone"),
            Shape::Line => Some("common.icon_line"),
            Shape::Lob => Some("common.icon_lob"),
            Shape::Field => Some("common.icon_field"),
            Shape::Aura => Some("common.icon_aura"),
            Shape::Drift => Some("common.icon_drift"),
            Shape::None => None,
        };
        lines.push((Some("common.icon_hp"), format!("{}/{}", q.hp.max(0), q.max_hp)));
        if shown.dmg > 0 {
            lines.push((shape_icon, format!("{}", shown.dmg)));
        } else if let Some(i) = shape_icon {
            lines.push((Some(i), String::new()));
        }
        if shown.range > 0 {
            lines.push((Some("common.icon_range"), format!("{}", shown.range)));
        }
        if q.kind == Kind::Tap {
            if let Some(k) = w.map.islet_at(q.x, q.y) {
                lines.push((Some("common.icon_light"), format!("{} LEFT", w.map.islets[k].well_light)));
            }
        }
        if !q.built {
            lines.push((Some("common.icon_time"), "BUILDING".into()));
        }
    } else if let Some(b) = w.bridge(tx, ty).filter(|b| v.viewer.is_none_or(|vw| vw == b.owner) || v.tile_seen(tx, ty)) {
        title = if b.hard { "VIADUCT".into() } else { "CRACKED VIADUCT".into() };
        col = team(b.owner)[2];
        lines.push((Some("common.icon_hp"), format!("{}", b.hp)));
        if b.cut >= 0 {
            lines.push((None, "CUT OFF".into()));
        }
    } else if let Some(k) = w.map.islet_at(tx, ty) {
        let i = &w.map.islets[k];
        if i.well == Some((tx, ty)) {
            title = "LIGHT WELL".into();
            col = WELL2;
            lines.push((Some("common.icon_light"), format!("{}", i.well_light)));
        }
    }
    if title.is_empty() {
        return;
    }
    let (mx, my) = g.mouse;
    let wdt = lines.iter().map(|l| Fb::text_width(&l.1, 1) + 10).max().unwrap_or(0).max(Fb::text_width(&title, 1)) + 6;
    let h = 12 + lines.len() as i32 * 9;
    let x = if mx + 12 + wdt < FB_W { mx + 12 } else { mx - wdt - 4 };
    let y = (my + 8).min(FB_H - PANEL - h - 2);
    fb.rect(x, y, wdt, h, UI0);
    fb.frame(x, y, wdt, h, UI2);
    fb.text(&title, x + 3, y + 3, col, 1);
    for (i, (icon, t)) in lines.iter().enumerate() {
        let ly = y + 12 + i as i32 * 9;
        if let Some(ic) = icon {
            fb.blit(g.art.get(ic), x + 3, ly);
        }
        fb.text(t, x + 12, ly, TEXT, 1);
    }
}

// ---- bars ----------------------------------------------------------------------------------

fn core_bar(fb: &mut Fb, w: &World, p: u8, x: i32, y: i32, wdt: i32) {
    let hp = w.core(p).map(|c| c.hp).unwrap_or(0);
    fb.rect(x, y, wdt, 5, INK);
    let fill = (hp.max(0) * (wdt - 2) / 5000).max(0);
    fb.rect(x + 1, y + 1, fill, 3, team(p)[1]);
    fb.rect(x + 1, y + 1, fill, 1, team(p)[2]);
}

fn top_bar(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    let me = g.active;
    fb.rect(0, 0, FB_W, TOP, UI0);
    fb.rect(0, TOP - 1, FB_W, 1, UI2);
    let f = w.faction(me);
    fb.blit(g.art.get(&format!("{}.emblem", f.key())), 1, 1);
    fb.blit(g.art.get("common.icon_light"), 16, 3);
    let light = w.players[me as usize].light;
    fb.text(&format!("{light}"), 25, 3, WELL2, 1);
    let inc = g.income[me as usize];
    let lw = Fb::text_width(&format!("{light}"), 1);
    let mut x = 30 + lw;
    if inc > 0 {
        let t = format!("+{inc}");
        fb.text(&t, x, 3, DIM, 1);
        x += Fb::text_width(&t, 1);
    }
    x += 10;
    if f == Faction::Chron {
        let pl = &w.players[me as usize];
        fb.blit(g.art.get("common.btn_age"), x, 1);
        fb.text(AGES[pl.age as usize], x + 14, 3, 85, 1);
        if pl.advancing > 0 {
            // The next Age dawning: a bar under the name.
            let p = (AGE_TICKS - pl.advancing) * 60 / AGE_TICKS;
            fb.rect(x + 14, 11, 60, 2, UI1);
            fb.rect(x + 14, 11, p, 2, YELLOW);
        }
    }
    if f == Faction::Lost {
        let ready = w.players[me as usize].turn_ready <= w.tick;
        fb.blit(g.art.get("common.btn_rotate"), x, 1);
        fb.rect(x + 13, 5, 3, 3, if ready { GREEN } else { UI1 });
    }
    // The two Cores, mine on the left of centre and the rival's on the right.
    let rival = 1 - me;
    fb.blit(g.art.get("common.icon_hp"), 236, 3);
    core_bar(fb, w, me, 246, 4, 60);
    fb.text(&format!("{}", w.round + 1), 314 - Fb::text_width(&format!("{}", w.round + 1), 1) / 2 + 6, 3, TEXT, 1);
    core_bar(fb, w, rival, 334, 4, 60);
    // What each Core lost in the last round.
    if g.screen == Screen::Plan {
        for (p, x) in [(me, 246), (rival, 334)] {
            let now = w.core(p).map(|c| c.hp).unwrap_or(0);
            let lost = g.core_before[p as usize] - now;
            if lost > 0 && g.snapshot.is_some() {
                let t = format!("-{lost}");
                fb.text(&t, x + 30 - Fb::text_width(&t, 1) / 2, 15 + 2, RED, 1);
            }
        }
    }
    fb.blit(g.art.get(&format!("{}.emblem", w.faction(rival).key())), 398, 1);
    // Phase: planning or fighting.
    let phase = if g.screen == Screen::Fight {
        if g.replaying {
            "common.btn_replay"
        } else {
            "common.btn_fast"
        }
    } else {
        "common.btn_end"
    };
    fb.blit(g.art.get(phase), FB_W - 30, 1);
    fb.blit(g.art.get("common.btn_feedback"), FB_W - 15, 1);
    if g.screen == Screen::Fight {
        let p = g.tick_in_round * 60 / ROUND_TICKS;
        fb.rect(FB_W - 100, 6, 60, 2, UI1);
        fb.rect(FB_W - 100, 6, p, 2, YELLOW);
    }
}

pub fn buttons(g: &Game) -> Vec<(Btn, i32, i32, i32, i32)> {
    let mut b = vec![];
    match g.screen {
        Screen::Title => {
            for i in 0..7 {
                b.push((Btn::Faction(i), 6 + i as i32 * 90, 54, 86, 100));
                b.push((Btn::Rival(i), 216 + i as i32 * 30, 254, 26, 18));
            }
            b.push((Btn::ModeBot, 150, 292, 100, 16));
            b.push((Btn::ModeHot, 260, 292, 110, 16));
            b.push((Btn::Guide, 380, 292, 100, 16));
            b.push((Btn::Start, 250, 320, 140, 24));
        }
        Screen::End => {
            b.push((Btn::Again, FB_W / 2 - 50, 236, 100, 20));
        }
        Screen::Pass(_) => {}
        _ => {
            let w = if g.screen == Screen::Plan { &g.preview } else { &g.world };
            let a = g.active;
            let py = FB_H - PANEL + 4;
            for s in 0..RACK {
                b.push((Btn::Rack(s), 4 + s as i32 * 36, py, 34, 40));
            }
            for (i, (k, f)) in palette_items(w, a).into_iter().enumerate() {
                b.push((Btn::Piece(k, f), 152 + i as i32 * 28, py - 1, 27, 50));
            }
            let tx = 466;
            b.push((Btn::Undo, tx, py, 15, 15));
            b.push((Btn::Rotate, tx + 16, py, 15, 15));
            b.push((Btn::Salvage, tx, py + 16, 15, 15));
            match w.faction(a) {
                Faction::Chron => b.push((Btn::Age, tx + 16, py + 16, 15, 15)),
                Faction::Lost => b.push((Btn::Turn, tx + 16, py + 16, 15, 15)),
                _ => {}
            }
            b.push((Btn::End, 500, py, 32, 32));
            b.push((Btn::Replay, 536, py, 15, 15));
            b.push((Btn::Slow, 536, py + 16, 15, 15));
            b.push((Btn::Fast, 552, py + 16, 15, 15));
            let (mx, my) = minimap_origin();
            b.push((Btn::Minimap, mx, my, MAP_W / 2, MAP_H / 2));
            b.push((Btn::Feedback, FB_W - 15, 0, 14, 13));
        }
    }
    b
}

/// What the build palette shows: the faction's roster, Tap, Relay, then Museum copies.
pub fn palette_items(w: &World, a: u8) -> Vec<(Kind, Faction)> {
    let f = w.faction(a);
    let mut v: Vec<(Kind, Faction)> = f.roster().iter().map(|&k| (k, f)).collect();
    v.push((Kind::Tap, f));
    v.push((Kind::Relay, f));
    for d in &w.players[a as usize].designs {
        v.push((d.0, d.1));
    }
    v.truncate(11);
    v
}

fn button_frame(fb: &mut Fb, x: i32, y: i32, w: i32, h: i32, on: bool, enabled: bool) {
    let (fill, hi, lo) = if on { (UI2, TEXT, UI1) } else if enabled { (UI1, UI2, UI0) } else { (UI0, UI1, UI0) };
    fb.bevel(x, y, w, h, fill, hi, lo);
}

fn panel(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    let a = g.active;
    let y0 = FB_H - PANEL;
    fb.rect(0, y0, FB_W, PANEL, UI0);
    fb.rect(0, y0, FB_W, 1, UI2);
    let planning = g.screen == Screen::Plan;
    let f = w.faction(a);
    let (mx, my) = g.mouse;
    for (btn, x, y, bw, bh) in buttons(g) {
        let hover = mx >= x && my >= y && mx < x + bw && my < y + bh;
        match btn {
            Btn::Rack(s) => {
                let on = matches!(g.tool, Tool::Bridge { slot, .. } if slot == s);
                button_frame(fb, x, y, bw, 34, on || hover, planning);
                if let Some(r) = w.players[a as usize].rack[s] {
                    let rot = if let Tool::Bridge { slot, rot } = g.tool { if slot == s { rot } else { 0 } } else { 0 };
                    let tiles = poly_tiles(r.poly, rot);
                    let tw = tiles.iter().map(|t| t.0).max().unwrap() + 1;
                    let th = tiles.iter().map(|t| t.1).max().unwrap() + 1;
                    let cell = 6;
                    let (ox, oy) = (x + bw / 2 - tw * cell / 2, y + 17 - th * cell / 2);
                    let hard = r.rounds >= HARDEN_ROUNDS;
                    let d = deck(f);
                    for (tx, ty) in tiles {
                        let (cx, cy) = (ox + tx * cell, oy + ty * cell);
                        fb.rect(cx, cy, cell, cell, INK);
                        fb.rect(cx + 1, cy + 1, cell - 2, cell - 2, if hard { d + 2 } else { d + 1 });
                        if !hard {
                            fb.pset(cx + 2, cy + 2, INK);
                            fb.pset(cx + 3, cy + 3, INK);
                        }
                    }
                    // Hardening: four steps.
                    for k in 0..HARDEN_ROUNDS {
                        let c = if k < r.rounds { team(a)[2] } else { UI1 };
                        fb.rect(x + 2 + k * 8, y + 36, 7, 3, c);
                    }
                }
                fb.text(&format!("{}", s + 1), x + 2, y + 2, YELLOW, 1);
            }
            Btn::Piece(k, look) => {
                let on = matches!(g.tool, Tool::Build { kind, look: l, .. } if kind == k && l == look);
                let age = if look == f { w.players[a as usize].age } else { w.players[a as usize].designs.iter().find(|d| d.0 == k && d.1 == look).map(|d| d.2).unwrap_or(0) };
                let st = stats(k, age);
                let afford = w.players[a as usize].light >= st.cost;
                button_frame(fb, x, y, bw, bh, on || hover, planning && afford);
                let s = g.art.piece(k, look, age, 1, false);
                // Fit big sprites by showing their bottom-centre.
                let sx = x + bw / 2 - s.w.min(bw - 2) / 2;
                let clip = if s.w > bw - 2 { (s.w - (bw - 2)) / 2 } else { 0 };
                let map = if look != f { brass_map(a) } else { team_map(a) };
                let sy = y + 30 - s.h.min(28);
                for yy in (s.h - s.h.min(28))..s.h {
                    for xx in clip..s.w - clip {
                        let c = s.px[(yy * s.w + xx) as usize];
                        if c != 0 {
                            fb.pset(sx + xx - clip, sy + yy - (s.h - s.h.min(28)), map[c as usize]);
                        }
                    }
                }
                let cost = format!("{}", st.cost);
                fb.text(&cost, x + bw / 2 - Fb::text_width(&cost, 1) / 2, y + 33, if afford { WELL2 } else { DIM }, 1);
                // Its key, in the top-left corner.
                let items = palette_items(w, a);
                if let Some(i) = items.iter().position(|&(pk, pf)| pk == k && pf == look) {
                    if let Some(c) = card_key(&items, i) {
                        fb.text(&c.to_string(), x + 2, y + 2, YELLOW, 1);
                    }
                }
                // Tier pips.
                let tier = if look == Faction::Chron { 0 } else { st.tier };
                for t in 0..tier {
                    fb.rect(x + 3 + t as i32 * 4, y + 43, 3, 3, team(a)[2]);
                }
            }
            Btn::Undo => {
                button_frame(fb, x, y, bw, bh, hover, planning && !g.plans[a as usize].is_empty());
                fb.text("<", x + 5, y + 4, TEXT, 1);
            }
            Btn::Rotate => {
                button_frame(fb, x, y, bw, bh, hover, planning);
                fb.blit(g.art.get("common.btn_rotate"), x + 1, y + 1);
            }
            Btn::Salvage => {
                button_frame(fb, x, y, bw, bh, hover || g.tool == Tool::Salvage, planning);
                fb.blit(g.art.get("common.btn_salvage"), x + 1, y + 1);
            }
            Btn::Age => {
                let pl = &w.players[a as usize];
                let can = pl.age < 4 && pl.advancing == 0 && pl.light >= AGE_COST[(pl.age.min(3)) as usize];
                button_frame(fb, x, y, bw, bh, hover, planning && can);
                fb.blit(g.art.get("common.btn_age"), x + 1, y + 1);
            }
            Btn::Turn => {
                button_frame(fb, x, y, bw, bh, hover || g.tool == Tool::Turn, planning && w.players[a as usize].turn_ready <= w.tick);
                fb.blit(g.art.get("common.btn_rotate"), x + 1, y + 1);
                fb.pset(x + 12, y + 12, YELLOW);
            }
            Btn::End => {
                button_frame(fb, x, y, bw, bh, hover, true);
                let k = if g.screen == Screen::Fight { if g.paused { "common.btn_end" } else { "common.btn_slow" } } else { "common.btn_end" };
                let s = g.art.get(k);
                fb.blit(s, x + bw / 2 - s.w / 2, y + bh / 2 - s.h / 2);
            }
            Btn::Replay => {
                button_frame(fb, x, y, bw, bh, hover, planning && g.snapshot.is_some());
                fb.blit(g.art.get("common.btn_replay"), x + 1, y + 1);
            }
            Btn::Slow => {
                button_frame(fb, x, y, bw, bh, hover, true);
                fb.blit(g.art.get("common.btn_slow"), x + 1, y + 1);
            }
            Btn::Fast => {
                button_frame(fb, x, y, bw, bh, hover, true);
                fb.blit(g.art.get("common.btn_fast"), x + 1, y + 1);
            }
            Btn::Minimap => minimap(fb, v, x, y),
            _ => {}
        }
    }
    // Speed, as filled pips (½, 1, 2, 3, 4).
    for s in 0..5 {
        fb.rect(538 + s * 6, y0 + 40, 4, 4, if s <= g.speed { YELLOW } else { UI1 });
    }
}

/// What a button does, when the pointer rests on it: a name, a factual line, and numbers as
/// icons.
fn button_tip(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    let a = g.active;
    let (mx, my) = g.mouse;
    let Some(b) = g.button_at(mx, my) else { return };
    let mut title = String::new();
    let mut line = String::new();
    let mut stats_row: Vec<(&str, String)> = vec![];
    match b {
        Btn::Rack(s) => match w.players[a as usize].rack[s] {
            Some(r) => {
                let hard = r.rounds >= HARDEN_ROUNDS;
                title = format!("BRIDGE PIECE ({})", s + 1);
                line = if hard {
                    "HARDENED".into()
                } else {
                    let n = HARDEN_ROUNDS - r.rounds;
                    format!("CRACKED: HARDENS IN {n} TURN{}", if n == 1 { "" } else { "S" })
                };
                stats_row.push(("common.icon_hp", format!("{}", if hard { HARD_HP } else { CRACKED_HP })));
            }
            None => {
                title = "EMPTY SLOT".into();
                line = "REFILLS AFTER THE ROUND".into();
            }
        },
        Btn::Piece(k, look) => {
            let age = if look == w.faction(a) { w.players[a as usize].age } else { w.players[a as usize].designs.iter().find(|d| d.0 == k && d.1 == look).map(|d| d.2).unwrap_or(0) };
            let st = stats(k, age);
            let items = palette_items(w, a);
            let key = items.iter().position(|&(pk, pf)| pk == k && pf == look).and_then(|i| card_key(&items, i)).map(|c| format!(" ({c})")).unwrap_or_default();
            title = if look != w.faction(a) { format!("{} (BRASS COPY){key}", st.name) } else { format!("{}{key}", st.name) };
            line = desc(k).to_string();
            stats_row.push(("common.icon_light", format!("{}", st.cost)));
            stats_row.push(("common.icon_hp", format!("{}", st.hp)));
            let icon = match st.shape {
                Shape::Ring => "common.icon_ring",
                Shape::Cone => "common.icon_cone",
                Shape::Line => "common.icon_line",
                Shape::Lob => "common.icon_lob",
                Shape::Field => "common.icon_field",
                Shape::Aura => "common.icon_aura",
                Shape::Drift => "common.icon_drift",
                Shape::None => "",
            };
            if !icon.is_empty() {
                stats_row.push((icon, if st.dmg > 0 { format!("{}", st.dmg) } else { String::new() }));
            }
            if st.range > 0 {
                stats_row.push(("common.icon_range", format!("{}", st.range)));
            }
            let need = match (look, k) {
                (Faction::Chron, Kind::GreatWork) => "2 FIELDS, GOLDEN AGE".to_string(),
                (Faction::Chron, Kind::Standard) => "STONE AGE".to_string(),
                (Faction::Chron, _) => String::new(),
                (_, Kind::Tap) => "ON A WELL IN YOUR SPAN".into(),
                (_, Kind::Relay) => "ON AN ISLET IN YOUR SPAN".into(),
                _ if st.tier >= 2 => format!("{} FIELDS OVERLAPPING", st.tier),
                _ => String::new(),
            };
            if !need.is_empty() {
                stats_row.push(("common.icon_tier", need));
            }
        }
        Btn::Undo => title = "UNDO (BACKSPACE)".into(),
        Btn::Rotate => title = "TURN IT (Q, RIGHT CLICK, WHEEL)".into(),
        Btn::Salvage => {
            title = "SALVAGE (X)".into();
            line = "25% BACK; ITS BLAST CRACKS BRIDGES".into();
        }
        Btn::Age => {
            let pl = &w.players[a as usize];
            title = "ADVANCE AN AGE (H)".into();
            line = if pl.age < 4 { format!("TO {}: EVERY PIECE CHANGES", AGES[pl.age as usize + 1]) } else { "THE LAST AGE".into() };
            if pl.age < 4 {
                stats_row.push(("common.icon_light", format!("{}", AGE_COST[pl.age as usize])));
                stats_row.push(("common.icon_time", "6 TURNS".into()));
            }
        }
        Btn::Turn => {
            title = "TURN A CORRIDOR (C)".into();
            line = "A LAID PIECE TURNS IN PLACE, CRACKED".into();
        }
        Btn::End => title = if g.screen == Screen::Fight { "PAUSE (ESC)".into() } else { "END TURN (SPACE)".into() },
        Btn::Replay => title = "REPLAY THE LAST ROUND (Z)".into(),
        Btn::Slow => title = "SLOWER (,)".into(),
        Btn::Fast => title = "FASTER (.)".into(),
        Btn::Minimap => title = "THE MAP: CLICK TO LOOK".into(),
        Btn::Feedback => title = "FEEDBACK (F9)".into(),
        _ => return,
    }
    let wd = [Fb::text_width(&title, 1), Fb::text_width(&line, 1), stats_row.iter().map(|s| 10 + Fb::text_width(&s.1, 1) + 6).sum::<i32>()]
        .into_iter()
        .max()
        .unwrap()
        + 8;
    let h = 12 + if line.is_empty() { 0 } else { 9 } + if stats_row.is_empty() { 0 } else { 10 };
    let x = (mx - wd / 2).clamp(2, FB_W - wd - 2);
    let y = FB_H - PANEL - h - 2;
    fb.rect(x, y, wd, h, UI0);
    fb.frame(x, y, wd, h, UI2);
    fb.text(&title, x + 4, y + 3, TEXT, 1);
    let mut ly = y + 12;
    if !line.is_empty() {
        fb.text(&line, x + 4, ly, DIM, 1);
        ly += 9;
    }
    let mut lx = x + 4;
    for (icon, t) in stats_row {
        fb.blit(g.art.get(icon), lx, ly);
        fb.text(&t, lx + 9, ly, if icon == "common.icon_light" { WELL2 } else { TEXT }, 1);
        lx += 10 + Fb::text_width(&t, 1) + 6;
    }
}

fn minimap(fb: &mut Fb, v: &V, x0: i32, y0: i32) {
    let w = v.w;
    let g = v.g;
    fb.rect(x0 - 1, y0 - 1, MAP_W / 2 + 2, MAP_H / 2 + 2, INK);
    fb.rect(x0, y0, MAP_W / 2, MAP_H / 2, VOID1);
    for y in (0..MAP_H).step_by(2) {
        for x in (0..MAP_W).step_by(2) {
            let (px, py) = (x0 + x / 2, y0 + y / 2);
            let seen = v.tile_seen(x, y);
            if let Some(k) = w.map.islet_at(x, y) {
                let c = match w.map.islets[k].home {
                    Some(p) => team(p)[0],
                    None => ROCK2,
                };
                fb.pset(px, py, c);
                if w.map.islets[k].well.is_some_and(|wt| wt.0 / 2 == x / 2 && wt.1 / 2 == y / 2) && w.map.islets[k].well_light > 0 {
                    fb.pset(px, py, WELL2);
                }
            }
            for dy in 0..2 {
                for dx in 0..2 {
                    if let Some(b) = w.bridge(x + dx, y + dy) {
                        if seen || v.viewer == Some(b.owner) || v.viewer.is_none() {
                            fb.pset(px, py, team(b.owner)[1]);
                        }
                    }
                }
            }
        }
    }
    for q in &w.pieces {
        if !q.mobile && v.piece_visible(q) {
            fb.pset(x0 + q.x / 2, y0 + q.y / 2, team(q.owner)[2]);
        }
    }
    let (cx, cy) = (x0 + g.cam.0 / TILE / 2, y0 + g.cam.1 / TILE / 2);
    fb.frame_dotted(cx, cy, FB_W / TILE / 2, VIEW_H / TILE / 2, TEXT);
}

// ---- the guided first minute -----------------------------------------------------------------

fn arrow_down(fb: &mut Fb, x: i32, y: i32, t: u32) {
    let bob = ((t / 10) % 2) as i32;
    for i in 0..5 {
        fb.rect(x - 4 + i, y - 8 + i + bob, 9 - 2 * i, 1, YELLOW);
    }
    fb.rect(x - 1, y - 12 + bob, 3, 4, YELLOW);
}

fn hint(fb: &mut Fb, text: &str, x: i32, y: i32) {
    let wdt = Fb::text_width(text, 1) + 8;
    let x = (x - wdt / 2).clamp(2, FB_W - wdt - 2);
    let y = y.clamp(TOP + 2, FB_H - 12);
    fb.rect(x, y, wdt, 11, UI0);
    fb.frame(x, y, wdt, 11, YELLOW);
    fb.text(text, x + 4, y + 2, YELLOW, 1);
}

/// Standing alerts while planning: news, losses in the last round, a cut-off limb of your span.
fn alerts(fb: &mut Fb, v: &V) {
    let g = v.g;
    if let Some((n, _)) = &g.news {
        hint_col(fb, n, FB_W / 2, TOP + 22, WELL2);
    }
    if g.screen != Screen::Plan {
        return;
    }
    for &(x, y) in g.losses.iter().take(12) {
        let (sx, sy) = (v.sx(x * TILE + 4), v.sy(y * TILE + 4));
        let (ex, ey) = (sx.clamp(6, FB_W - 6), sy.clamp(TOP + 6, FB_H - PANEL - 6));
        fb.line(ex - 2, ey - 2, ex + 2, ey + 2, RED);
        fb.line(ex - 2, ey + 2, ex + 2, ey - 2, RED);
        if (ex, ey) != (sx, sy) {
            fb.frame(ex - 4, ey - 4, 9, 9, RED);
        }
    }
    let w = v.w;
    let a = g.active;
    let mut cut: Option<(i32, i32)> = None;
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            if w.bridges[idx(x, y)].is_some_and(|b| b.owner == a && b.cut >= 0) {
                cut = Some((x, y));
            }
        }
    }
    if let Some((x, y)) = cut {
        let (sx, sy) = (v.sx(x * TILE + 4), v.sy(y * TILE + 4));
        let (ex, ey) = (sx.clamp(12, FB_W - 12), sy.clamp(TOP + 12, FB_H - PANEL - 12));
        fb.circle_dotted(ex, ey, 8, RED, 2);
        fb.rect(ex - 1, ey - 4, 2, 5, RED);
        fb.rect(ex - 1, ey + 2, 2, 2, RED);
        hint_col(fb, "CUT OFF: RECONNECT IT OR IT CRUMBLES", FB_W / 2, FB_H - PANEL - 14, RED);
    }
}

fn hint_col(fb: &mut Fb, text: &str, x: i32, y: i32, col: u8) {
    let wdt = Fb::text_width(text, 1) + 8;
    let x = (x - wdt / 2).clamp(2, FB_W - wdt - 2);
    fb.rect(x, y, wdt, 11, UI0);
    fb.frame(x, y, wdt, 11, col);
    fb.text(text, x + 4, y + 2, col, 1);
}

fn lesson(fb: &mut Fb, v: &V) {
    let g = v.g;
    alerts(fb, v);
    if g.lesson == Lesson::Done || g.screen == Screen::End {
        return;
    }
    let find = |pred: &dyn Fn(Btn) -> bool| buttons(g).into_iter().find(|b| pred(b.0));
    let at_btn = |fb: &mut Fb, b: Option<(Btn, i32, i32, i32, i32)>, text: &str| {
        if let Some((_, x, y, w, _)) = b {
            arrow_down(fb, x + w / 2, y - 1, g.t);
            hint(fb, text, x + w / 2, y - 26);
        }
    };
    let at_tiles = |fb: &mut Fb, o: &Order| {
        let tiles: Vec<(i32, i32)> = match *o {
            Order::Bridge { slot, rot, x, y } => g.preview.players[g.active as usize].rack[slot].map(|r| poly_tiles(r.poly, rot).into_iter().map(|(dx, dy)| (x + dx, y + dy)).collect()).unwrap_or_default(),
            Order::Build { kind, x, y, .. } => {
                let s = stats(kind, 0).size;
                (0..s * s).map(|i| (x + i % s, y + i / s)).collect()
            }
            _ => vec![],
        };
        for (tx, ty) in &tiles {
            fb.frame_dotted(v.sx(tx * TILE), v.sy(ty * TILE), TILE, TILE, YELLOW);
        }
        if let Some(&(tx, ty)) = tiles.first() {
            arrow_down(fb, v.sx(tx * TILE + 4), v.sy(ty * TILE) - 2, g.t);
        }
    };
    match g.lesson {
        Lesson::Tap => {
            if matches!(g.tool, Tool::Build { kind: Kind::Tap, .. }) {
                if let Some(o) = g.suggestion() {
                    at_tiles(fb, &o);
                }
                hint(fb, "CLICK THE WELL", FB_W / 2, TOP + 8);
            } else {
                at_btn(fb, find(&|b| b == Btn::Piece(Kind::Tap, g.preview.faction(g.active))), "TAP YOUR LIGHT WELL");
            }
        }
        Lesson::EndTurn | Lesson::EndTurn2 => at_btn(fb, find(&|b| b == Btn::End), "END TURN"),
        Lesson::Watch => {
            if g.screen == Screen::Fight {
                hint(fb, "LIGHT FLOWS HOME TO YOUR CORE", FB_W / 2, TOP + 8);
            }
        }
        Lesson::Bridge => {
            if matches!(g.tool, Tool::Bridge { .. }) {
                if let Some(o) = g.suggestion() {
                    at_tiles(fb, &o);
                }
                hint(fb, "BRIDGE UNTIL YOU TOUCH AN ISLET (IT LIGHTS UP)  Q TURNS IT", FB_W / 2, TOP + 8);
            } else {
                let slot = (0..RACK).find(|&s| g.preview.players[g.active as usize].rack[s].is_some()).unwrap_or(0);
                at_btn(fb, find(&|b| b == Btn::Rack(slot)), "LAY A BRIDGE");
            }
        }
        Lesson::Gun => {
            let gun = lesson_gun(g.preview.faction(g.active));
            if matches!(g.tool, Tool::Build { .. }) {
                hint(fb, "PLACE IT INSIDE YOUR FIELDS (DOTS)", FB_W / 2, TOP + 8);
            } else {
                let f = g.preview.faction(g.active);
                at_btn(fb, find(&|b| b == Btn::Piece(gun, f)), "BUILD A GUN");
            }
        }
        Lesson::Goal => {
            if let Some(c) = v.w.core(1 - g.active) {
                let (cx, cy) = (v.sx(c.x * TILE + 12), v.sy(c.y * TILE + 12));
                let (ex, ey) = (cx.clamp(16, FB_W - 16), cy.clamp(TOP + 16, FB_H - PANEL - 16));
                fb.blit(g.art.get(&format!("{}.emblem", v.w.faction(1 - g.active).key())), ex - 6, ey - 6);
                fb.frame(ex - 8, ey - 8, 16, 16, team(1 - g.active)[2]);
                hint(fb, "BREAK THEIR CORE TO WIN", FB_W / 2, TOP + 8);
            }
        }
        Lesson::Reach => {
            if g.screen == Screen::Plan && g.tool == Tool::None {
                hint(fb, "BRIDGE TOWARD THEIR CORE. A SOURCE MAKES A NEW FIELD WHERE YOU REACH", FB_W / 2, TOP + 8);
            }
        }
        Lesson::Siege => {
            if g.screen == Screen::Plan && g.tool == Tool::None {
                hint(fb, "LINE GUNS FIRE ONE WAY: LINE ONE UP WITH THEIR CORE", FB_W / 2, TOP + 8);
            }
        }
        Lesson::Done => {}
    }
}

// ---- screens -------------------------------------------------------------------------------

fn starfield(fb: &mut Fb, t: u32) {
    fb.clear(VOID1);
    for i in 0..220 {
        let h = hash(i, 3, 1);
        let x = (h % FB_W as u32) as i32;
        let y = ((h >> 10) % FB_H as u32) as i32;
        let x = (x + (t as i32 / (8 + i % 3 * 6))) % FB_W;
        fb.pset(x, y, if i % 4 == 0 { STAR } else { STAR_DIM });
    }
}

fn title(fb: &mut Fb, g: &Game) {
    starfield(fb, g.t);
    let art = &g.art;
    fb.text_centered("WORLDSPAN", FB_W / 2, 10, TEXT, 4);
    fb.text_centered("SEVEN BROKEN WORLDS. BRIDGE THE GULF. BREAK THEIR CORE.", FB_W / 2, 42, DIM, 1);
    let (mx, my) = g.mouse;
    for (btn, x, y, w, h) in buttons(g) {
        let hover = mx >= x && my >= y && mx < x + w && my < y + h;
        match btn {
            Btn::Faction(i) => {
                let f = FACTIONS[i];
                let on = g.picks[0] == i;
                fb.bevel(x, y, w, h, if on { UI2 } else { UI0 }, if on { team(0)[2] } else { UI1 }, UI0);
                if on {
                    fb.frame(x - 1, y - 1, w + 2, h + 2, team(0)[2]);
                }
                if hover && !on {
                    fb.frame(x, y, w, h, TEXT);
                }
                let s = art.piece(Kind::Core, f, 0, 1, false);
                fb.blit_map(s, x + w / 2 - s.w / 2, y + 8, &team_map(0), false, false);
                let e = art.get(&format!("{}.emblem", f.key()));
                fb.blit(e, x + w / 2 - 6, y + 44);
                // The name, in up to two lines.
                let name = f.name();
                let (a, b) = match name.split_once(' ') {
                    Some((a, b)) if Fb::text_width(name, 1) > w - 4 => (a, b),
                    _ => (name, ""),
                };
                fb.text_centered(a, x + w / 2, y + 62, if on { TEXT } else { DIM }, 1);
                fb.text_centered(b, x + w / 2, y + 71, if on { TEXT } else { DIM }, 1);
                // Its pieces, small.
                let roster = f.roster();
                for (k, &kind) in roster.iter().take(7).enumerate() {
                    let s = art.piece(kind, f, 0, 1, false);
                    let px = x + 4 + k as i32 * 11;
                    if s.w <= 10 {
                        fb.blit_map(s, px, y + 84 + (12 - s.h.min(12)), &team_map(0), false, false);
                    } else {
                        fb.rect(px + 2, y + 92, 4, 4, f.pal() + 1);
                    }
                }
            }
            Btn::Rival(i) => {
                let on = g.picks[1] == i;
                fb.bevel(x, y, w, h, if on { UI2 } else { UI0 }, if on { team(1)[2] } else { UI1 }, UI0);
                fb.blit(art.get(&format!("{}.emblem", FACTIONS[i].key())), x + w / 2 - 6, y + 3);
                if on {
                    fb.frame(x - 1, y - 1, w + 2, h + 2, team(1)[2]);
                }
            }
            Btn::ModeBot | Btn::ModeHot | Btn::Guide => {
                let (label, on) = match btn {
                    Btn::ModeBot => ("VS A RIVAL", g.mode == Mode::Bot),
                    Btn::ModeHot => ("TWO PLAYERS", g.mode == Mode::Hotseat),
                    _ => (if g.guide { "GUIDE: ON" } else { "GUIDE: OFF" }, g.guide),
                };
                fb.bevel(x, y, w, h, if on { UI2 } else { UI0 }, if on { TEXT } else { UI1 }, UI0);
                if hover {
                    fb.frame(x, y, w, h, YELLOW);
                }
                fb.text_centered(label, x + w / 2, y + 5, if on { TEXT } else { DIM }, 1);
            }
            Btn::Start => {
                fb.bevel(x, y, w, h, if hover { team(0)[1] } else { team(0)[0] }, team(0)[2], UI0);
                fb.text_centered("START", x + w / 2, y + 6, WHITE, 2);
            }
            _ => {}
        }
    }
    let f = FACTIONS[g.picks[0]];
    fb.text_centered(f.album(), FB_W / 2, 160, team(0)[2], 1);
    fb.text_centered(&format!("VS {}", FACTIONS[g.picks[1]].name()), FB_W / 2, 240, team(1)[2], 1);
    // The picked faction's roster, with what each does, as icons.
    let roster = f.roster();
    let n = roster.len() as i32;
    let x0 = FB_W / 2 - n * 50 / 2;
    for (i, &k) in roster.iter().enumerate() {
        let st = stats(k, 0);
        let s = art.piece(k, f, 0, 1, false);
        let x = x0 + i as i32 * 50 + 5;
        fb.blit_map(s, x + 20 - s.w / 2, 200 - s.h, &team_map(0), false, false);
        let icon = match st.shape {
            Shape::Ring => "common.icon_ring",
            Shape::Cone => "common.icon_cone",
            Shape::Line => "common.icon_line",
            Shape::Lob => "common.icon_lob",
            Shape::Field => "common.icon_field",
            Shape::Aura => "common.icon_aura",
            Shape::Drift => "common.icon_drift",
            Shape::None => "",
        };
        if !icon.is_empty() {
            fb.blit(art.get(icon), x + 16, 204);
        }
        let _ = st;
    }
    // The roster's names and what each piece does, on hover.
    let (mx, my) = g.mouse;
    if my >= 176 && my < 214 && mx >= x0 && mx < x0 + n * 50 {
        let i = ((mx - x0) / 50) as usize;
        if let Some(&k) = roster.get(i) {
            let st = stats(k, 0);
            let lines = [st.name.to_string(), desc(k).to_string(), format!("{} LIGHT", st.cost)];
            let wd = lines.iter().map(|l| Fb::text_width(l, 1)).max().unwrap() + 8;
            let x = (mx - wd / 2).clamp(2, FB_W - wd - 2);
            fb.rect(x, 216, wd, 30, UI0);
            fb.frame(x, 216, wd, 30, UI2);
            for (j, l) in lines.iter().enumerate() {
                fb.text(l, x + 4, 219 + j as i32 * 9, [TEXT, DIM, WELL2][j], 1);
            }
        }
    }
    fb.text_centered("ARROWS PICK   M MODE   G GUIDE   SPACE START   F2 SCANLINES", FB_W / 2, FB_H - 10, UI2, 1);
}

fn pass(fb: &mut Fb, g: &Game, p: u8) {
    starfield(fb, g.t);
    let f = g.world.faction(p);
    let s = g.art.piece(Kind::Core, f, g.world.players[p as usize].age, 1, false);
    fb.blit_map(s, FB_W / 2 - s.w / 2, 120, &team_map(p), false, false);
    fb.text_centered(&format!("PLAYER {}", p + 1), FB_W / 2, 160, team(p)[2], 3);
    fb.text_centered(f.name(), FB_W / 2, 190, TEXT, 1);
    fb.text_centered("SPACE: PLAN YOUR TURN", FB_W / 2, 220, DIM, 1);
}

fn end(fb: &mut Fb, v: &V) {
    let g = v.g;
    let w = v.w;
    let (x, y, wd, h) = (FB_W / 2 - 150, 90, 300, 190);
    fb.checker(0, TOP, FB_W, FB_H - TOP - PANEL, VOID0);
    fb.bevel(x, y, wd, h, UI0, UI2, UI1);
    let winner = w.winner.flatten();
    let (text, col) = match (g.mode, winner) {
        (_, None) => ("BOTH CORES FELL".to_string(), TEXT),
        (Mode::Bot, Some(0)) => ("VICTORY".to_string(), team(0)[2]),
        (Mode::Bot, Some(_)) => ("DEFEAT".to_string(), team(1)[2]),
        (Mode::Hotseat, Some(p)) => (format!("PLAYER {} WINS", p + 1), team(p)[2]),
    };
    fb.text_centered(&text, FB_W / 2, y + 10, col, 3);
    if let Some(p) = winner {
        let f = w.faction(p);
        fb.blit(g.art.get(&format!("{}.emblem", f.key())), FB_W / 2 - 6, y + 32);
    }
    // The account: both players, side by side, as icons and numbers.
    fb.blit(g.art.get("common.icon_time"), FB_W / 2 - 4, y + 48);
    fb.text(&format!("{}", w.round), FB_W / 2 + 6, y + 48, TEXT, 1);
    let rows: [(&str, Box<dyn Fn(usize) -> i32>); 3] = [
        ("common.icon_light", Box::new(|p| w.players[p].income)),
        ("common.icon_dmg", Box::new(|p| w.players[p].killed)),
        ("common.icon_hp", Box::new(|p| w.players[p].lost_pieces)),
    ];
    let labels = ["LIGHT EARNED", "PIECES DESTROYED", "PIECES LOST"];
    for (i, (icon, f)) in rows.iter().enumerate() {
        let ry = y + 72 + i as i32 * 22;
        fb.blit(g.art.get(icon), FB_W / 2 - 4, ry);
        fb.text_centered(labels[i], FB_W / 2, ry + 9, UI2, 1);
        for p in 0..2 {
            let t = format!("{}", f(p));
            let tx = if p == 0 { FB_W / 2 - 16 - Fb::text_width(&t, 1) } else { FB_W / 2 + 14 };
            fb.text(&t, tx, ry, team(p as u8)[2], 1);
        }
    }
    fb.blit(g.art.get(&format!("{}.emblem", w.faction(0).key())), FB_W / 2 - 80, y + 86);
    fb.blit(g.art.get(&format!("{}.emblem", w.faction(1).key())), FB_W / 2 + 68, y + 86);
    let (mx, my) = g.mouse;
    for (btn, bx, by, bw, bh) in buttons(g) {
        if btn == Btn::Again {
            let hover = mx >= bx && my >= by && mx < bx + bw && my < by + bh;
            fb.bevel(bx, by, bw, bh, if hover { UI2 } else { UI1 }, TEXT, UI0);
            fb.text_centered("AGAIN", bx + bw / 2, by + 6, TEXT, 1);
        }
    }
    fb.text_centered("Z REPLAYS THE LAST ROUND   F9 FEEDBACK", FB_W / 2, y + h - 12, DIM, 1);
}

// ---- feedback ------------------------------------------------------------------------------

const FB_BAR: (i32, i32, i32, i32) = (FB_W / 2 - 170, FB_H / 2 - 30, 340, 60);

pub fn feedback_button(x: i32, y: i32) -> Option<u8> {
    let (bx, by, _, _) = FB_BAR;
    for i in 0..5 {
        let (x0, y0) = (bx + 8 + i * 66, by + 28);
        if x >= x0 && y >= y0 && x < x0 + 60 && y < y0 + 20 {
            return Some(i as u8);
        }
    }
    None
}

fn feedback(fb: &mut Fb, g: &Game) {
    let (bx, by, bw, bh) = FB_BAR;
    match &g.feedback {
        Feedback::Closed => {}
        Feedback::Sent(_) => {
            fb.rect(bx + 100, by + 20, 140, 16, UI0);
            fb.frame(bx + 100, by + 20, 140, 16, GREEN);
            fb.text_centered("SAVED", FB_W / 2, by + 25, GREEN, 1);
        }
        Feedback::Open => {
            fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
            fb.text_centered("THIS GAME:", FB_W / 2, by + 8, TEXT, 1);
            for (i, l) in ["K KEEP", "C CHANGE", "D DROP", "N NOTE", "ESC"].iter().enumerate() {
                let x0 = bx + 8 + i as i32 * 66;
                fb.bevel(x0, by + 28, 60, 20, UI1, UI2, UI0);
                fb.text_centered(l, x0 + 30, by + 34, YELLOW, 1);
            }
        }
        Feedback::Typing(s) => {
            fb.bevel(bx, by, bw, bh, UI0, UI2, UI1);
            fb.text("NOTE (ENTER SAVES, ESC BACK):", bx + 8, by + 8, TEXT, 1);
            let shown: String = s.chars().rev().take(52).collect::<Vec<_>>().into_iter().rev().collect();
            fb.text(&shown, bx + 8, by + 28, YELLOW, 1);
            if (g.t / 8) % 2 == 0 {
                fb.rect(bx + 8 + Fb::text_width(&shown, 1) + 2, by + 28, 5, 7, YELLOW);
            }
        }
    }
}

// Keep the compiler quiet about unused helpers used only in some builds.
#[allow(dead_code)]
fn _unused(fb: &mut Fb) {
    let _ = art::rgb(0);
    fb.clear(0);
}
