//! The crafting rules, ported from Monster Workshop's `econ.rs` (and django's GAME_RULES.md):
//! tag matching with carried varieties, the quality and quantity rolls, value by refinement depth,
//! weight, tool durability by material, and learning and forgetting.

use crate::defs::*;
use crate::rng::Rng;

/// Game seconds per tick (Monster Workshop's single-player time scale).
pub const GAME_SECONDS_PER_TICK: f32 = 4.0;
pub const TOWN_WORKSHOP_QUALITY: f32 = 0.8;
pub const LENT_TOOL_QUALITY: f32 = 0.5;
pub const RENOWN_PER_VALUE: f32 = 10.0;

/// One good in the world: on a tile, in a bin, in a hand, on a peg, or loaded in a workshop.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: u32,
    pub g: u16,
    pub q: f32,
    /// Varieties carried in from inputs ("oak", "indigo", "bronze"...).
    pub carried: Vec<u16>,
    /// Sum of raw base values in its history (already scaled per unit).
    pub raw: f32,
    pub depth: u8,
    pub value: f32,
    pub weight: f32,
    /// Tool life left (100 x the material's durability).
    pub dur: f32,
    /// Who made it (creature id), for the inspect card and the great works' plaques.
    pub maker: u32,
}

impl Item {
    pub fn def(&self) -> &'static GoodDef {
        &GOODS[self.g as usize]
    }
    pub fn has(&self, t: u16) -> bool {
        self.def().tags.contains(&t) || self.carried.contains(&t)
    }
    pub fn matches(&self, req: &[u16]) -> bool {
        !req.is_empty() && req.iter().all(|t| self.has(*t))
    }
    pub fn renown(&self) -> i64 {
        (self.value * RENOWN_PER_VALUE).round() as i64
    }
}

pub fn def_matches(g: u16, req: &[u16]) -> bool {
    let d = &GOODS[g as usize];
    !req.is_empty() && req.iter().all(|t| d.tags.contains(t))
}

/// Could good `g` ever match `req`, counting varieties it may carry? (Used for planning: which
/// recipe could satisfy a need.) True if every required tag is one of its own tags, or a variety
/// tag at all (varieties come from inputs).
pub fn could_match(g: u16, req: &[u16]) -> bool {
    let d = &GOODS[g as usize];
    !req.is_empty()
        && req
            .iter()
            .all(|t| d.tags.contains(t) || (!d.carry.iter().all(|c| c.is_empty()) && !variety_of(*t).is_empty()))
}

fn variety_mult(t: u16) -> f32 {
    match TAGS[t as usize] {
        "steel" => 2.0,
        "bronze" | "hemp" => 1.5,
        "wrought iron" | "jujube" | "sandalwood" | "basalt" | "ramie" | "climbing hempvine" => 1.25,
        "copper" | "cast iron" | "hemlock" | "pine" | "arrow bamboo" | "willow" | "slate" | "sandstone"
        | "velvetleaf" => 0.75,
        "tin" | "silver" | "elder" | "paulownia" | "palm" | "silk" => 0.5,
        _ => 1.0,
    }
}

/// The tool's material: the first category, metal > stone > wood > bamboo > clay > textiles, that
/// its tags carry a variety of.
pub fn material(item: &Item) -> u16 {
    let mut all: Vec<u16> = item.def().tags.to_vec();
    all.extend(item.carried.iter().copied());
    if item.def().variety != NO_TAG {
        all.push(item.def().variety);
    }
    for cat in ["metal", "stone", "wood", "bamboo", "clay", "textiles"] {
        let c = tag(cat);
        if let Some(v) = all.iter().find(|t| variety_of(**t).contains(&c)) {
            return *v;
        }
    }
    NO_TAG
}

pub fn durability(item: &Item) -> f32 {
    let m = material(item);
    let mult = if m == NO_TAG {
        if TAGS.iter().any(|_| false) {
            1.0
        } else if item.carried.iter().any(|t| TAGS[*t as usize] == "clay") {
            0.5
        } else {
            1.0
        }
    } else if variety_of(m).contains(&tag("clay")) {
        0.5
    } else {
        variety_mult(m)
    };
    100.0 * mult
}

/// Weight in Monster Workshop's units (an oak log is 100).
pub fn weight_of(g: u16, mean_density: f32) -> f32 {
    let d = &GOODS[g as usize];
    let vol = d.volume10 as f32 / 10.0;
    let dens = if d.density > 0 { d.density as f32 } else { mean_density.max(1.0) };
    dens * vol
}

/// A raw good, freshly gathered, at quality `q` (raws are ungraded at 1.0 unless rolled).
pub fn raw(id: u32, g: u16, q: f32, maker: u32) -> Item {
    let d = &GOODS[g as usize];
    let base = d.value.max(1) as f32;
    let mut it = Item {
        id,
        g,
        q,
        carried: Vec::new(),
        raw: base,
        depth: 0,
        value: base * (q + 0.5).sqrt(),
        weight: weight_of(g, d.density as f32),
        dur: 0.0,
        maker,
    };
    it.dur = durability(&it);
    it
}

/// A good made plainly, for the starting stock.
pub fn plain(id: u32, g: u16) -> Item {
    let d = &GOODS[g as usize];
    if d.is_raw() {
        return raw(id, g, 1.0, 0);
    }
    let mut it = Item {
        id,
        g,
        q: 1.0,
        carried: Vec::new(),
        raw: 6.0,
        depth: 1,
        value: 6.0 * 1.5f32.powf(1.0),
        weight: weight_of(g, 80.0),
        dur: 0.0,
        maker: 0,
    };
    // a plain tool of the commonest material
    if d.tags.contains(&tag("metal")) {
        it.carried.push(tag("cast iron"));
    } else if d.ins.iter().any(|r| r.contains(&tag("log")) || r.contains(&tag("sticks")) || r.contains(&tag("plank"))) {
        it.carried.push(tag("pine"));
    }
    it.dur = durability(&it);
    it
}

// ---- the crafter --------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Skills {
    pub applied: Vec<f32>,
    pub specific: Vec<f32>,
    pub forgotten: f32,
    pub talents: [u8; 3],
}

impl Skills {
    pub fn new(talents: [u8; 3]) -> Skills {
        Skills { applied: vec![0.0; SKILLS.len()], specific: vec![0.0; GOODS.len()], forgotten: 0.0, talents }
    }
    pub fn applied(&self, s: u8) -> f32 {
        (self.applied[s as usize] - self.forgotten).max(0.0)
    }
    pub fn specific(&self, g: u16) -> f32 {
        (self.specific[g as usize] - self.forgotten).max(0.0)
    }
    fn talents_for(&self, d: &GoodDef) -> usize {
        d.transfer.iter().filter(|t| self.talents.contains(t)).count()
    }
}

/// What the crafter brings: stats (with gear), skills, and its kind's knacks.
pub struct Crafter<'a> {
    pub stats: [i32; 6],
    pub skills: &'a Skills,
    pub time_knack: f32,
    pub forget_knack: f32,
    pub scrounge: bool,
}

/// Production game-seconds for this crafter.
pub fn production_seconds(g: u16, c: &Crafter) -> f32 {
    let d = &GOODS[g as usize];
    let dex = c.stats[1].max(1) as f32;
    let int = c.stats[3] as f32;
    (d.time as f32 * (10.0 / dex) * (30.0 / (20.0 + int)) * c.time_knack).max(1.0)
}

pub fn job_ticks(g: u16, c: &Crafter) -> u32 {
    ((production_seconds(g, c) / GAME_SECONDS_PER_TICK).round() as u32).max(1)
}

fn gauss(rng: &mut Rng) -> f32 {
    // Box-Muller from two uniforms
    let u1 = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64).max(1e-9);
    let u2 = (rng.next() >> 11) as f64 / (1u64 << 53) as f64;
    ((-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()) as f32
}

fn soft_cap(m: f32) -> f32 {
    if m > 1.0 {
        1.0 + (1.0 - (-(m - 1.0)).exp())
    } else {
        m
    }
}

/// A tool as the roll sees it: its quality and recipe weight.
pub struct ToolUse {
    pub q: f32,
    pub w: u8,
}

/// Is a slot "spent" (adds value but not weight)?
fn spent_slot(req: &[u16]) -> bool {
    req.iter().any(|t| matches!(TAGS[*t as usize], "fuel" | "heat" | "coke" | "lye" | "lime" | "dye"))
}

/// Make good `g` from `inputs` (in slot order) with `tools`, in a building of quality `bq` (None
/// for an open bench). Returns the goods made; `next_id` hands out item ids.
pub fn produce(
    g: u16,
    inputs: &[Item],
    tools: &[ToolUse],
    bq: Option<f32>,
    c: &Crafter,
    maker: u32,
    rng: &mut Rng,
    next_id: &mut u32,
) -> Vec<Item> {
    let d = &GOODS[g as usize];
    let sk = c.skills;
    let k = sk.talents_for(d);
    let primary = sk.applied(d.skill);
    let mut secs: Vec<f32> = d.sec.iter().map(|s| sk.applied(*s)).collect();
    secs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let secs: Vec<f32> = secs.into_iter().skip(k).collect();
    let secondary = if secs.is_empty() { 1.0 } else { secs.iter().sum::<f32>() / secs.len() as f32 };
    let mut units: Vec<f32> = Vec::new();
    for t in tools {
        for _ in 0..t.w.max(1) {
            units.push(t.q);
        }
    }
    if let Some(q) = bq {
        for _ in 0..8 {
            units.push(q);
        }
    }
    units.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let units: Vec<f32> = units.into_iter().skip(2 * k).collect();
    let tool_q = if units.is_empty() { 1.0 } else { units.iter().sum::<f32>() / units.len() as f32 };
    let in_q = if inputs.is_empty() { 1.0 } else { inputs.iter().map(|i| i.q).sum::<f32>() / inputs.len() as f32 };
    let specific = sk.specific(g);
    let ab = c.stats[d.ability.min(5) as usize] as f32;
    let ab_factor = (ab / d.diff.max(1) as f32).min(1.2);

    let q = if d.quality {
        let material = in_q * primary * secondary;
        let tool = tool_q * specific * ab_factor;
        let mean = soft_cap((material + tool) / 2.0);
        let destab = if d.destab.is_empty() {
            0.0
        } else {
            d.destab.iter().map(|s| sk.applied(*s)).sum::<f32>() / d.destab.len() as f32
        };
        let sigma = 0.1 + 0.3 * destab;
        let mut q = (mean + sigma * gauss(rng)).max(0.0);
        q += (c.stats[4] as f32 + c.stats[0] as f32 / 4.0) / 25.0 * (1.0 - q).max(0.0) * 0.25;
        q
    } else {
        let ins: Vec<f32> = inputs.iter().map(|i| if i.def().quality { i.q } else { 1.0 }).collect();
        if ins.is_empty() {
            1.0
        } else {
            ins.iter().sum::<f32>() / ins.len() as f32
        }
    };

    // quantity
    let mu = d.qty.max(1) as f32;
    let mut n = if d.fixed {
        mu
    } else {
        let sq = mu * 0.05 * ab * primary * specific * tool_q * secondary;
        let base = mu + (gauss(rng) * sq).abs();
        base + (base * (c.stats[0] - 10) as f32 / 10.0).round() + (base * (c.stats[1] - 10) as f32 / 40.0).round()
    };
    n = n.round().max(1.0);
    if c.scrounge && d.is_raw() && rng.chance(1, 5) {
        n += 1.0;
    }
    let n = (n as usize).min(8);

    // carried varieties
    let mut carried: Vec<u16> = Vec::new();
    for (i, inp) in inputs.iter().enumerate() {
        let cats = d.carry.get(i).copied().unwrap_or(&[]);
        if cats.is_empty() {
            continue;
        }
        let mut tags: Vec<u16> = inp.def().tags.to_vec();
        tags.extend(inp.carried.iter().copied());
        for t in tags {
            let of = variety_of(t);
            if (of.iter().any(|c| cats.contains(c)) || cats.contains(&t)) && !carried.contains(&t) {
                carried.push(t);
            }
        }
    }
    // alloys: copper + tin carried become bronze
    let (cu, sn, br) = (tag("copper"), tag("tin"), tag("bronze"));
    if carried.contains(&cu) && carried.contains(&sn) {
        carried.retain(|t| *t != cu && *t != sn);
        if !carried.contains(&br) {
            carried.insert(0, br);
        }
    }
    carried.retain(|t| !d.tags.contains(t));

    // value and weight
    let mut raw_sum = 0.0;
    let mut depth = 0u8;
    let mut dens = (0.0f32, 0u32);
    for (i, inp) in inputs.iter().enumerate() {
        raw_sum += inp.raw;
        depth = depth.max(inp.depth);
        let spent = d.ins.get(i).map(|r| spent_slot(r)).unwrap_or(false);
        if !spent {
            let id = inp.def();
            let w = if id.density > 0 { id.density as f32 } else { inp.weight / (id.volume10.max(1) as f32 / 10.0) };
            dens.0 += w;
            dens.1 += 1;
        }
    }
    let raw_unit = if d.is_raw() || d.from_nothing {
        d.value.max(2) as f32
    } else {
        raw_sum / (d.qty.max(1) as f32).sqrt()
    };
    let depth = if d.is_raw() || d.from_nothing { 0 } else { depth + 1 };
    let value = if depth == 0 {
        raw_unit * (q + 0.5).sqrt()
    } else {
        raw_unit * (q + 0.5).powf(0.5 + 0.5 * depth as f32) * (10.0 + c.stats[5] as f32 / 2.0) / 10.0
    };
    let mean_dens = if dens.1 > 0 { dens.0 / dens.1 as f32 } else { d.density.max(50) as f32 };
    let weight = weight_of(g, mean_dens);

    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        *next_id += 1;
        let mut it = Item {
            id: *next_id,
            g,
            q,
            carried: carried.clone(),
            raw: raw_unit,
            depth,
            value,
            weight,
            dur: 0.0,
            maker,
        };
        it.dur = durability(&it);
        out.push(it);
    }
    out
}

/// After a craft or gather: practice grows the skills used, and forgetting wears the rest.
pub fn learn(g: u16, c: &Crafter, sk: &mut Skills) {
    let d = &GOODS[g as usize];
    let secs = production_seconds(g, c);
    let steps = (secs / 10.0).floor().max(1.0) as i32;
    let af = (0.8 * c.stats[3] as f32 + 0.2 * c.stats[2] as f32) / 20.0;
    let talents = sk.talents_for(d) as f32;
    let grow = |v: f32, rate: f32| -> f32 {
        let mut v = v;
        for _ in 0..steps {
            v += (1.0 - v) * rate;
        }
        v
    };
    let p = sk.applied[d.skill as usize];
    let primary_now = sk.applied(d.skill);
    sk.applied[d.skill as usize] = grow(p, 0.001 * af * (1.0 + talents / 4.0));
    let s = sk.specific[g as usize];
    sk.specific[g as usize] = grow(s, 0.002 * af * primary_now.max(0.05));
    for s2 in d.sec {
        let v = sk.applied[*s2 as usize];
        sk.applied[*s2 as usize] = grow(v, 0.0005 * af);
    }
    sk.forgotten += steps as f32 * 0.0001 * (1.0 - c.stats[4] as f32 / 80.0) * c.forget_knack;
    let f = sk.forgotten;
    for v in sk.applied.iter_mut() {
        *v = v.max(f);
    }
}

/// Hauling practice from `ticks` of pushing.
pub fn practice_haul(ticks: u32, c: &Crafter, sk: &mut Skills) {
    let h = skill("hauling") as usize;
    let steps = ((ticks as f32 * GAME_SECONDS_PER_TICK) / 10.0) as i32;
    let af = (0.8 * c.stats[3] as f32 + 0.2 * c.stats[2] as f32) / 20.0;
    for _ in 0..steps {
        sk.applied[h] += (1.0 - sk.applied[h]) * 0.001 * af;
    }
}

/// Push capacity: 10 x (STR+CON)/2 x (1 + hauling) x knack.
pub fn move_capacity(stats: [i32; 6], hauling: f32, knack: f32) -> f32 {
    10.0 * (stats[0] + stats[2]) as f32 / 2.0 * (1.0 + hauling) * knack
}

/// Ticks for one push of a good of weight `w` by a pusher of capacity `cap`.
pub fn push_ticks(w: f32, cap: f32) -> u32 {
    if w <= cap {
        3
    } else {
        3 + (((w - cap) / cap * 6.0).ceil() as u32).min(27)
    }
}

pub fn quality_tier(q: f32) -> u8 {
    match q {
        q if q < 0.25 => 0,
        q if q < 0.5 => 1,
        q if q < 0.9 => 2,
        q if q < 1.25 => 3,
        q if q < 1.5 => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goblin() -> Skills {
        let mut s = Skills::new([6, 1, 2]);
        s.applied[skill("spinning") as usize] = 0.3;
        s.applied[skill("textiles") as usize] = 0.3;
        s
    }

    #[test]
    fn thread_takes_a_goblin_about_42_ticks() {
        let sk = goblin();
        let c = Crafter { stats: [8, 18, 10, 10, 8, 16], skills: &sk, time_knack: 1.0, forget_knack: 1.0, scrounge: false };
        let t = job_ticks(good("thread"), &c);
        assert!((38..=46).contains(&t), "{t}");
    }

    #[test]
    fn fabric_carries_cotton_and_dyed_fabric_carries_the_dye() {
        let sk = goblin();
        let c = Crafter { stats: [8, 18, 10, 10, 8, 16], skills: &sk, time_knack: 1.0, forget_knack: 1.0, scrounge: false };
        let mut rng = Rng::new(1);
        let mut id = 0;
        let bolls = raw(1, good("cotton_bolls"), 1.0, 0);
        let sliv = produce(good("cotton_slivers"), &[bolls], &[], None, &c, 1, &mut rng, &mut id).remove(0);
        assert!(sliv.has(tag("cotton")));
        let thread = produce(good("thread"), &[sliv], &[], None, &c, 1, &mut rng, &mut id).remove(0);
        let fabric = produce(good("fabric"), &[thread], &[], Some(0.8), &c, 1, &mut rng, &mut id).remove(0);
        assert!(fabric.carried.contains(&tag("cotton")));
        let leaves = raw(9, good("indigofera_leaves"), 1.0, 0);
        let lye = plain(10, good("lye"));
        let lime = plain(11, good("quicklime"));
        let fuel = raw(12, good("oak_log"), 1.0, 0);
        let indigo = produce(good("indigo"), &[leaves, lye, lime.clone(), lime, fuel], &[], Some(0.8), &c, 1, &mut rng, &mut id).remove(0);
        let dyed = produce(good("dyed_fabric"), &[fabric, indigo], &[], Some(0.8), &c, 1, &mut rng, &mut id).remove(0);
        assert!(dyed.carried.contains(&tag("indigo")), "{:?}", dyed.carried.iter().map(|t| TAGS[*t as usize]).collect::<Vec<_>>());
        assert!(dyed.depth >= 4);
        assert!(dyed.value > 10.0);
    }

    #[test]
    fn copper_and_tin_make_bronze() {
        let sk = goblin();
        let c = Crafter { stats: [8, 18, 10, 10, 8, 16], skills: &sk, time_knack: 1.0, forget_knack: 1.0, scrounge: false };
        let mut rng = Rng::new(2);
        let mut id = 0;
        let cu = plain(1, good("copper_ingot"));
        let mut cu = cu;
        cu.carried = vec![];
        let ore = |i| raw(i, good("copper_ore"), 1.0, 0);
        let coal = raw(5, good("coal"), 1.0, 0);
        let cu1 = produce(good("copper_ingot"), &[ore(3), ore(4), coal.clone()], &[], Some(0.8), &c, 1, &mut rng, &mut id).remove(0);
        let tin = produce(good("tin_ingot"), &[raw(6, good("tin_sand"), 1.0, 0), raw(7, good("tin_sand"), 1.0, 0), coal.clone()], &[], Some(0.8), &c, 1, &mut rng, &mut id).remove(0);
        let mut br = produce(good("bronze_ingot"), &[cu1.clone(), cu1, tin, coal], &[], Some(0.8), &c, 1, &mut rng, &mut id);
        assert!(br.len() >= 3);
        let b = br.remove(0);
        // bronze ingot has bronze as its own tag
        assert!(b.has(tag("bronze")));
        assert!(b.weight > 40.0, "{}", b.weight);
    }

    #[test]
    fn learning_grows_the_primary_and_specific_skills() {
        let mut sk = goblin();
        let before = sk.applied(skill("spinning"));
        for _ in 0..50 {
            let snapshot = sk.clone();
            let c = Crafter { stats: [8, 18, 10, 10, 8, 16], skills: &snapshot, time_knack: 1.0, forget_knack: 1.0, scrounge: false };
            learn(good("thread"), &c, &mut sk);
        }
        assert!(sk.applied(skill("spinning")) > before);
        assert!(sk.specific(good("thread")) > 0.01);
    }

    #[test]
    fn heavy_goods_slow_the_push() {
        assert_eq!(push_ticks(50.0, 90.0), 3);
        assert!(push_ticks(250.0, 90.0) > 10);
        assert_eq!(push_ticks(10_000.0, 90.0), 30);
    }
}
