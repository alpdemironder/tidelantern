//! What has been dug out of an island: the strokes, the ground they leave, the ore they lay bare, and a mesh of it all.
//! Heights here are above the sea and places are the island's own.
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The ground is meshed in blocks this wide, which is so many cells of the height field.
pub const BLOCK: f32 = 6.0;
pub const ACROSS: usize = 8;
/// Points of the mesh are twice as close as those of the height field.
const FINE: f32 = CELL * 0.5;
/// Most strokes one island takes from its visitors.
pub const MOST: usize = 2600;
/// Side of the squares that strokes are looked up by.
const NEAR: f32 = 3.0;
/// Beyond this a stroke is not felt.
const FAR: f32 = 0.8;
/// Ground this near a hole is drawn up to its edge.
const RIM: f32 = 0.30;

/// Radius, height and rounding of each kind of stroke. Without a height it is a ball round its middle;
/// the others are upright, with a level floor and a vaulted top.
const CUTS: [(f32, f32, f32); 10] = [
    (0.95, 0.0, 0.0),   // up with the pick
    (0.82, 2.20, 0.45), // straight on, or down
    (1.15, 2.60, 0.80), // an old gallery
    (2.70, 3.60, 1.40), // an old hall
    (2.50, 0.0, 0.0),   // a blast
    (1.30, 3.40, 0.10), // a shaft, tall enough to break through a slope
    (1.55, 0.0, 0.0),   // a cave, and its halls
    (3.00, 0.0, 0.0),
    (1.90, 3.00, 1.00), // an old chamber
    (1.05, 2.40, 0.60), // with the drill
];
pub const UP: u8 = 0;
pub const ON: u8 = 1;
pub const GALLERY: u8 = 2;
pub const HALL: u8 = 3;
pub const BLAST: u8 = 4;
pub const SHAFT: u8 = 5;
pub const CAVE: u8 = 6;
pub const CAVERN: u8 = 7;
pub const CHAMBER: u8 = 8;
pub const DRILL: u8 = 9;

/// One stroke, in tenths of a metre: x, z, y and kind in 39 bits.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Bite(pub u64);
const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
impl Bite {
    pub fn new(p: Vec3, kind: u8) -> Bite {
        let q = |v: f32, off: f32, top: f32| ((v + off) * 10.0).round().clamp(0.0, top) as u64;
        Bite(q(p.x, 204.8, 4095.0) | q(p.z, 204.8, 4095.0) << 12 | q(p.y, 60.0, 2047.0) << 24 | (kind as u64) << 35)
    }
    pub fn at(self) -> Vec3 {
        let g = |s: u32, m: u64, off: i64| ((self.0 >> s & m) as i64 - off) as f32 * 0.1;
        vec3(g(0, 4095, 2048), g(24, 2047, 600), g(12, 4095, 2048))
    }
    pub fn kind(self) -> u8 { ((self.0 >> 35 & 15) as usize % CUTS.len()) as u8 }
    pub fn radius(self) -> f32 { CUTS[self.kind() as usize].0 }
    /// Its lowest and highest points.
    pub fn span(self) -> (f32, f32) { let (r, tall, _) = CUTS[self.kind() as usize]; let y = self.at().y; if tall == 0.0 { (y - r, y + r) } else { (y, y + tall) } }
    /// For messages between games: two numbers that fit an `i32` each.
    pub fn halves(self) -> (i32, i32) { ((self.0 & 0x3fff_ffff) as i32, (self.0 >> 30) as i32) }
    pub fn whole(a: i32, b: i32) -> Bite { Bite((a as u64 & 0x3fff_ffff) | (b as u64 & 0x1ff) << 30) }
}
/// Strokes as text, seven signs each, for saves.
pub fn written(b: &[Bite]) -> String {
    let mut s = String::with_capacity(b.len() * 7);
    for b in b { for k in 0..7 { s.push(SIGNS[(b.0 >> (k * 6) & 63) as usize] as char); } }
    s
}
pub fn read(s: &str) -> Vec<Bite> {
    let digit = |c: &u8| SIGNS.iter().position(|x| x == c).map(|n| n as u64);
    s.as_bytes().chunks_exact(7).map_while(|c| c.iter().enumerate().try_fold(0u64, |n, (k, c)| Some(n | digit(c)? << (k * 6)))).map(|n| Bite(n & 0x7f_ffff_ffff)).take(MOST).collect()
}
/// Distance from the edge of a stroke: below zero inside it.
fn away(at: Vec3, kind: u8, p: Vec3) -> f32 {
    let (r, tall, k) = CUTS[kind as usize];
    if tall == 0.0 { return p.distance(at) - r; }
    let d = p - at;
    let q = vec2(d.xz().length() - (r - k), d.y - (tall - k));
    (q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - k).max(-d.y)
}
/// Where an upright line through `p` enters and leaves a stroke.
fn chord(at: Vec3, kind: u8, p: Vec2) -> Option<(f32, f32)> {
    let (r, tall, k) = CUTS[kind as usize];
    let d = p.distance(at.xz());
    if d >= r { return None; }
    if tall == 0.0 { let s = (r * r - d * d).sqrt(); return Some((at.y - s, at.y + s)); }
    let e = (d - (r - k)).max(0.0);
    Some((at.y, at.y + tall - k + (k * k - e * e).max(0.0).sqrt()))
}
fn hash3(x: i32, y: i32, z: i32) -> f32 { hash(x, y, (z as u32).wrapping_mul(0x9E37_79B1) ^ 0x5bd1) }
fn noise3(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (3.0 - 2.0 * f);
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let at = |a, b, c| hash3(x + a, y + b, z + c);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(l(at(0, 0, 0), at(1, 0, 0), f.x), l(at(0, 1, 0), at(1, 1, 0), f.x), f.y), l(l(at(0, 0, 1), at(1, 0, 1), f.x), l(at(0, 1, 1), at(1, 1, 1), f.x), f.y), f.z)
}

/// What a lump in the rock is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ore { Copper, Iron, Coal, Moon, Gem, Ember, Glass }
pub const ORES: [Ore; 7] = [Ore::Copper, Ore::Iron, Ore::Coal, Ore::Moon, Ore::Gem, Ore::Ember, Ore::Glass];
impl Ore {
    pub fn thing(self) -> Thing { match self { Ore::Copper => Thing::Copper, Ore::Iron => Thing::IronOre, Ore::Coal => Thing::Coal, Ore::Moon => Thing::MoonOre, Ore::Gem => Thing::Gem, Ore::Ember => Thing::Ember, Ore::Glass => Thing::Glass } }
    /// How far under the ground it starts.
    fn depth(self) -> f32 { match self { Ore::Copper | Ore::Coal => 1.1, Ore::Iron | Ore::Glass => 1.8, Ore::Ember => 3.0, Ore::Moon => 5.0, Ore::Gem => 7.5 } }
}
#[derive(Clone, Copy, Debug)]
pub struct Lump { pub at: Vec3, pub ore: Ore, pub size: f32, pub live: bool, /// It shows in a wall.
    pub seen: bool }

#[derive(Default, Clone)]
pub struct Dug {
    /// Oldest first. The first `old` came with the island and are not saved.
    pub bites: Vec<Bite>,
    pub old: usize,
    near: HashMap<(i16, i16), Vec<(Vec3, u8)>>,
    /// How often each block has changed, for whoever draws it.
    pub blocks: BTreeMap<(i16, i16), u32>,
    /// Cells of the height field with a hole in them.
    pub open: HashSet<u32>,
}
impl Dug {
    fn square(p: Vec2) -> (i16, i16) { let g = (p / NEAR).floor(); (g.x as i16, g.y as i16) }
    fn around(&self, p: Vec2) -> &[(Vec3, u8)] { self.near.get(&Self::square(p)).map_or(&[], |v| v) }
    fn keep(&mut self, b: Bite) {
        self.bites.push(b);
        let (c, r) = (b.at(), b.radius() + 1.2);
        let (a, z) = (Self::square(c.xz() - r), Self::square(c.xz() + r));
        for y in a.1..=z.1 { for x in a.0..=z.0 { self.near.entry((x, y)).or_default().push((c, b.kind())); } }
    }
    /// Below zero where the rock is gone.
    pub fn edge(&self, p: Vec3) -> f32 { self.around(p.xz()).iter().fold(FAR, |d, (c, k)| d.min(away(*c, *k, p))) }
    /// The hollows an upright line goes through, lowest first.
    fn hollows(&self, p: Vec2) -> Vec<(f32, f32)> {
        let mut v: Vec<(f32, f32)> = self.around(p).iter().filter_map(|(c, k)| chord(*c, *k, p)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut o: Vec<(f32, f32)> = vec![];
        for (lo, hi) in v { match o.last_mut() { Some(l) if lo <= l.1 + 0.02 => l.1 = l.1.max(hi), _ => o.push((lo, hi)) } }
        o
    }
}

/// Size in metres of the box that daylight is worked out in.
pub const LIT: [usize; 3] = [40, 24, 40];
/// A piece of ground ready to draw: place, normal, how much it is cut rock, and how deep under the old ground.
#[derive(Default)]
pub struct Shell { pub v: Vec<f32>, pub i: Vec<u32> }
pub const SHELL: usize = 8;

impl Island {
    // ---- asking about the ground ------------------------------------------------------------
    /// The ground as it lies without anybody's digging.
    pub fn land(&self, p: Vec2) -> f32 { if self.whole.is_empty() { self.local(p) } else { self.sample(&self.whole, p) } }
    /// Which way that ground faces.
    pub fn lie(&self, p: Vec2) -> Vec3 {
        let e = CELL;
        vec3(self.land(p - Vec2::X * e) - self.land(p + Vec2::X * e), 2.0 * e, self.land(p - Vec2::Y * e) - self.land(p + Vec2::Y * e)).normalize()
    }
    /// The whole height field of it.
    pub fn old_ground(&self) -> &[f32] { if self.whole.is_empty() { &self.h } else { &self.whole } }
    /// Whether anything has been dug close by.
    pub fn worked(&self, p: Vec2) -> bool { !self.dug.bites.is_empty() && self.dug.around(p).iter().any(|(c, k)| c.xz().distance(p) < CUTS[*k as usize].0 + 1.0) }
    pub fn solid(&self, p: Vec3) -> bool { p.y < self.land(p.xz()) && (self.dug.bites.is_empty() || self.dug.edge(p) > 0.0) }
    /// The first solid ground at or under a height.
    pub fn floor_under(&self, p: Vec2, y: f32) -> f32 {
        let mut f = self.land(p).min(y);
        for (lo, hi) in self.dug.hollows(p).into_iter().rev() { if lo < f && f <= hi + 1e-3 { f = lo; } }
        f
    }
    /// The rock over a height, if it is under any.
    pub fn roof_over(&self, p: Vec2, y: f32) -> Option<f32> {
        let top = self.land(p);
        if y >= top { return None; }
        self.dug.hollows(p).into_iter().find(|(lo, hi)| *lo <= y + 0.02 && y < *hi).map_or(Some(y), |h| (h.1 < top).then_some(h.1))
    }
    /// Dug out of dry land, so that no sea gets in however deep it goes.
    pub fn dry(&self, p: Vec2) -> bool { !self.whole.is_empty() && self.land(p) > 0.25 && self.worked(p) }

    /// How much daylight gets to every cubic metre of a box with this corner, and where no sea can be, a byte each.
    /// x runs first, then z, then y. `None` where nobody has dug.
    pub fn daylight(&self, corner: IVec3) -> Option<Vec<u8>> {
        let [nx, ny, nz] = LIT;
        let span = |c: i32, n: usize| { let e = |v: f32| ((v + self.half) / BLOCK).floor() as i16; (e(c as f32), e((c + n as i32) as f32)) };
        let (a, b) = (span(corner.x, nx), span(corner.z, nz));
        if !self.dug.blocks.keys().any(|k| k.0 >= a.0 && k.0 <= a.1 && k.1 >= b.0 && k.1 <= b.1) { return None; }
        const AIR: u8 = 200;
        const ROCK: u8 = 255;
        const FAINT: usize = 60;
        // Steps from the open sky: straight down is easiest.
        let mut far = vec![0u8; nx * ny * nz];
        let mut dry = vec![0u8; nx * nz];
        let mut next: Vec<Vec<u32>> = vec![vec![]; FAINT + 8];
        for z in 0..nz { for x in 0..nx {
            let p = vec2((corner.x + x as i32) as f32 + 0.5, (corner.z + z as i32) as f32 + 0.5);
            let (land, top) = (self.land(p), self.local(p));
            dry[z * nx + x] = if land > 0.25 { 255 } else { 0 };
            let worked = self.worked(p);
            for y in 0..ny {
                let h = (corner.y + y as i32) as f32 + 0.5;
                if h > land { break; }
                let i = (y * nz + z) * nx + x;
                if h > top { let d = ((land - h).ceil() as usize).clamp(1, FAINT); far[i] = d as u8; next[d].push(i as u32); }
                else { far[i] = if worked && self.dug.edge(vec3(p.x, h, p.y)) < 0.32 { AIR } else { ROCK }; }
            }
        }}
        // Light comes in sideways from the sky too, where a tunnel opens in a slope.
        const SIDES: [(i32, i32, usize); 8] = [(1, 0, 3), (-1, 0, 3), (0, 1, 3), (0, -1, 3), (1, 1, 4), (1, -1, 4), (-1, 1, 4), (-1, -1, 4)];
        let step = |i: usize, dx: i32, dy: i32, dz: i32| -> Option<usize> {
            let (x, z, y) = ((i % nx) as i32 + dx, (i / nx % nz) as i32 + dz, (i / (nx * nz)) as i32 + dy);
            (x >= 0 && z >= 0 && y >= 0 && x < nx as i32 && z < nz as i32 && y < ny as i32).then(|| (y as usize * nz + z as usize) * nx + x as usize)
        };
        for i in 0..far.len() {
            if far[i] != AIR { continue; }
            let mut near = usize::MAX;
            for (x, z, w) in SIDES { if step(i, x, 0, z).is_some_and(|j| far[j] == 0) { near = near.min(w); } }
            if step(i, 0, 1, 0).is_some_and(|j| far[j] == 0) { near = 1; }
            if near < 9 { next[near].push(i as u32); }
        }
        for d in 1..FAINT { for i in std::mem::take(&mut next[d]) {
            let i = i as usize;
            if far[i] as usize != d { if far[i] == AIR || (far[i] < AIR && far[i] as usize > d) { far[i] = d as u8; } else { continue; } }
            for (x, y, z, w) in SIDES.iter().map(|s| (s.0, 0, s.1, s.2)).chain([(0, -1, 0, 1), (0, 1, 0, 3)]) {
                let Some(j) = step(i, x, y, z) else { continue };
                if far[j] != ROCK && (far[j] == AIR || far[j] as usize > d + w) { far[j] = (d + w) as u8; next[d + w].push(j as u32); }
            }
        }}
        let mut light: Vec<u8> = far.iter().map(|f| if *f >= AIR { 0 } else { (255.0 * 0.90f32.powi(*f as i32)) as u8 }).collect();
        // Walls take the light of the air before them.
        let mut done: Vec<bool> = far.iter().map(|f| *f != ROCK).collect();
        for _ in 0..2 {
            let mut lit = vec![];
            for i in 0..far.len() {
                if done[i] { continue; }
                let (mut sum, mut n) = (0, 0);
                for (x, y, z) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] { if let Some(j) = step(i, x, y, z) { if done[j] { sum += light[j] as u32; n += 1; } } }
                if n > 0 { lit.push((i, (sum / n) as u8)); }
            }
            for (i, v) in lit { light[i] = v; done[i] = true; }
        }
        Some(light.iter().enumerate().flat_map(|(i, l)| [*l, dry[i % (nx * nz)]]).collect())
    }

    // ---- digging ----------------------------------------------------------------------------
    /// Why a stroke cannot be made there.
    pub fn refuses(&self, b: Bite) -> Option<&'static str> {
        let (c, r, (lo, hi)) = (b.at(), b.radius(), b.span());
        if c.xz().abs().max_element() + r > self.half - 6.0 { return Some("Too far out"); }
        if lo < -24.0 { return Some("The rock is too hard down here"); }
        if self.dug.bites.len() - self.dug.old >= MOST { return Some("This island has been dug enough"); }
        if lo < 0.2 && (0..16).map(|k| c.xz() + Vec2::from_angle(k as f32 * 0.3927) * (r + if k % 2 == 0 { 0.9 } else { 0.3 })).any(|q| self.land(q) < 0.30) { return Some("The sea would come in here"); }
        if self.keep.iter().any(|(m, w)| m.distance(c.xz()) < w + r && hi > self.land(*m) - 1.5 && lo < self.land(*m) + 8.0) { return Some("Old stones stand here. Dig somewhere else"); }
        None
    }
    /// How much of a stroke would go through rock, 0 to 1.
    pub fn bulk_of(&self, b: Bite) -> f32 {
        let (c, r, (lo, hi)) = (b.at(), b.radius(), b.span());
        let (mut all, mut rock) = (0, 0);
        for y in 0..5 { for n in 0..9 {
            let q = if n == 0 { Vec2::ZERO } else { Vec2::from_angle(n as f32 * 0.7854) * r * 0.72 };
            let p = vec3(c.x + q.x, lo + (hi - lo) * (0.1 + 0.2 * y as f32), c.z + q.y);
            if away(c, b.kind(), p) < 0.0 { all += 1; rock += self.solid(p) as i32; }
        }}
        rock as f32 / all.max(1) as f32
    }
    /// Takes a stroke out of the ground. Gives the lumps that came loose.
    pub fn dig(&mut self, b: Bite) -> Vec<Lump> {
        if self.whole.is_empty() { self.whole = self.h.clone(); }
        self.dug.keep(b);
        self.sink(b);
        self.cut += 1;
        let (c, r, (lo, hi)) = (b.at(), b.radius(), b.span());
        let mut loose = vec![];
        for l in &mut self.lumps {
            if !l.live || l.at.xz().distance(c.xz()) > r + 1.0 || l.at.y < lo - 1.0 || l.at.y > hi + 1.0 { continue; }
            let d = away(c, b.kind(), l.at);
            if d < 0.05 { l.live = false; loose.push(*l); } else if d < l.size * 0.85 { l.seen = true; }
        }
        // What stood there comes down with it.
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if p.pos.xz().distance(c.xz()) > r + 0.3 || p.pos.y > hi + 6.0 { continue; }
            let f = self.floor_under(p.pos.xz(), p.pos.y + 0.4);
            if f < p.pos.y - 0.25 { self.props[k].pos.y = f; }
        }
        loose
    }
    pub fn dig_all(&mut self, all: &[Bite]) { for b in all { self.dig(*b); } }
    /// What a visitor's digging has come to, for saves.
    pub fn strokes(&self) -> &[Bite] { &self.dug.bites[self.dug.old.min(self.dug.bites.len())..] }
    /// Lowers the height field under a stroke, and marks what has to be drawn again.
    fn sink(&mut self, b: Bite) {
        let (c, r) = (b.at(), b.radius());
        let g = |v: f32| ((v + self.half) / CELL).max(0.0) as usize;
        let (x0, x1, y0, y1) = (g(c.x - r - 1.2), g(c.x + r + 1.2) + 1, g(c.z - r - 1.2), g(c.z + r + 1.2) + 1);
        let (n, half) = (self.n, self.half);
        for y in y0..=y1.min(n - 1) { for x in x0..=x1.min(n - 1) {
            let p = vec2(x as f32, y as f32) * CELL - half;
            if p.distance(c.xz()) < r { self.h[y * n + x] = self.floor_under(p, 1e3); }
            // A hole in this cell if the stroke comes near the ground anywhere in it.
            if x + 1 < n && y + 1 < n && !self.dug.open.contains(&((y * n + x) as u32)) {
                let hole = (0..9).any(|k| { let q = p + vec2((k % 3) as f32, (k / 3) as f32) * FINE; away(c, b.kind(), vec3(q.x, self.land(q), q.y)) < 0.9 });
                if hole { self.dug.open.insert((y * n + x) as u32); }
            }
        }}
        let e = |v: f32| ((v + half) / BLOCK).floor() as i16;
        for y in e(c.z - r - 1.3)..=e(c.z + r + 1.3) { for x in e(c.x - r - 1.3)..=e(c.x + r + 1.3) { *self.dug.blocks.entry((x, y)).or_insert(0) += 1; } }
    }
    /// After the ground itself has changed under decks: every stroke is made again.
    pub(super) fn sink_all(&mut self) {
        self.dug.open.clear();
        for b in self.dug.bites.clone() { self.sink(b); }
    }
    pub fn holed(&self, x: usize, y: usize) -> bool { self.dug.open.contains(&((y * self.n + x) as u32)) }

    // ---- drawing ----------------------------------------------------------------------------
    /// The dug surface inside one block, and the old ground in cells with a hole. It meets the height field exactly.
    pub fn shell(&self, block: (i16, i16)) -> Shell {
        const N: usize = ACROSS * 2;
        const M: usize = N + 3;
        let base = vec2(block.0 as f32, block.1 as f32) * BLOCK - self.half;
        let mid = base + BLOCK * 0.5;
        let list: Vec<(Vec3, u8)> = self.dug.bites.iter().map(|b| (b.at(), b.kind())).filter(|(c, k)| (c.xz() - mid).abs().max_element() < BLOCK * 0.5 + CUTS[*k as usize].0 + FAR + FINE).collect();
        let node = |x: usize, z: usize| base + (vec2(x as f32, z as f32) - 1.0) * FINE;
        let land: Vec<f32> = (0..M * M).map(|i| self.land(node(i % M, i / M))).collect();
        let cell = |x: usize, z: usize| { let (a, b) = (block.0 as i32 * ACROSS as i32 + (x / 2) as i32, block.1 as i32 * ACROSS as i32 + (z / 2) as i32); a >= 0 && b >= 0 && (a as usize) + 1 < self.n && (b as usize) + 1 < self.n && self.holed(a as usize, b as usize) };
        let open: Vec<bool> = (0..N * N).map(|i| cell(i % N, i / N)).collect();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for (c, k) in &list { let (r, tall, _) = CUTS[*k as usize]; lo = lo.min(if tall == 0.0 { c.y - r } else { c.y }); hi = hi.max(if tall == 0.0 { c.y + r } else { c.y + tall }); }
        let top = land.iter().fold(f32::MIN, |a, b| a.max(*b));
        hi = hi.min(top);
        for i in 0..N * N { if open[i] { for (a, b) in [(1, 1), (2, 1), (1, 2), (2, 2)] { let g = land[(i / N + b) * M + i % N + a]; lo = lo.min(g); hi = hi.max(g); } } }
        let mut out = Shell::default();
        if lo > hi { return out; }
        let y0 = (lo / FINE).floor() as i32 - 2;
        let ny = ((hi / FINE).ceil() as i32 + 3 - y0) as usize;
        let high = |j: usize| (y0 + j as i32) as f32 * FINE;
        // How far every point is from the nearest stroke. Walls and vaults are rough, floors are not.
        let mut dug = vec![FAR; M * M * ny];
        for z in 0..M { for x in 0..M {
            let p = node(x, z);
            let near: Vec<(Vec3, u8)> = list.iter().filter(|(c, k)| c.xz().distance_squared(p) < (CUTS[*k as usize].0 + FAR).powi(2)).copied().collect();
            if near.is_empty() { continue; }
            for j in 0..ny {
                let q = vec3(p.x, high(j), p.y);
                let mut bump = f32::NAN;
                let mut d = FAR;
                for (c, k) in &near {
                    let mut a = away(*c, *k, q);
                    if a > d + 0.2 { continue; }
                    let rise = if CUTS[*k as usize].1 == 0.0 { 1.0 } else { ((q.y - c.y - 0.1) / 0.5).clamp(0.0, 1.0) };
                    if rise > 0.0 { if bump.is_nan() { bump = (noise3(q * 1.15) - 0.5) * 0.26 + (noise3(q * 2.9) - 0.5) * 0.10; } a += bump * rise; }
                    d = d.min(a);
                }
                dug[(j * M + z) * M + x] = d;
            }
        }}
        let at = |j: usize, z: usize, x: usize| (j * M + z) * M + x;
        let grad = |i: usize| vec3(dug[i + 1] - dug[i - 1], dug[i + M * M] - dug[i - M * M], dug[i + M] - dug[i - M]);
        let place = |i: usize| { let (x, z, j) = (i % M, i / M % M, i / (M * M)); let p = node(x, z); vec3(p.x, high(j), p.y) };
        let mut made: HashMap<(usize, usize), u32> = HashMap::new();
        let mut tris: Vec<(Vec<u32>, Vec3)> = vec![];
        let mut raw: Vec<Vec3> = vec![];
        const WAYS: [(usize, usize); 6] = [(1, 2), (1, 4), (2, 1), (2, 4), (4, 1), (4, 2)];
        for j in 1..ny - 2 { for z in 1..=N { for x in 1..=N {
            let holed = open[(z - 1) * N + x - 1];
            let ids: [usize; 8] = std::array::from_fn(|c| at(j + (c >> 1 & 1), z + (c >> 2 & 1), x + (c & 1)));
            let rise = |i: usize| land[i % (M * M)] - high(i / (M * M));
            let rock = |i: usize| dug[i] > 0.0 && (!holed || rise(i) > 0.0);
            let full = ids.map(rock);
            if full == [true; 8] || full == [false; 8] { continue; }
            let mut corner = |s: usize, e: usize| -> u32 {
                // From rock to air.
                *made.entry((s, e)).or_insert_with(|| {
                    let mut t = if dug[e] <= 0.0 { dug[s] / (dug[s] - dug[e]) } else { 1.0 };
                    let mut cut = 1.0;
                    if holed && rise(e) <= 0.0 { let g = rise(s) / (rise(s) - rise(e)); if g <= t { t = g; cut = 0.0; } }
                    let mut p = place(s).lerp(place(e), t);
                    raw.push(p);
                    // Ground close to a hole reaches out to its very edge, or the rim would follow the points of the grid.
                    if cut == 0.0 {
                        let d = dug[s] + (dug[e] - dug[s]) * t;
                        let g = grad(s).lerp(grad(e), t).xz();
                        let steep = g.length() / (2.0 * FINE);
                        if (0.0..RIM).contains(&d) && steep > 0.5 { let q = p.xz() - g.normalize() * (d / steep).min(0.34); p = vec3(q.x, self.land(q), q.y); }
                    }
                    let n = if cut == 0.0 { self.lie(p.xz()) } else { -grad(s).lerp(grad(e), t).normalize_or(Vec3::NEG_Y) };
                    let deep = land[s % (M * M)] + (land[e % (M * M)] - land[s % (M * M)]) * t - p.y;
                    out.v.extend([p.x, p.y, p.z, n.x, n.y, n.z, cut, deep]);
                    (out.v.len() / SHELL - 1) as u32
                })
            };
            for (a, b) in WAYS {
                let t = [0, a, a | b, 7];
                let (s, e): (Vec<usize>, Vec<usize>) = t.iter().partition(|c| full[**c]);
                let q: Vec<u32> = match (s.len(), e.len()) {
                    (1, 3) => e.iter().map(|v| corner(ids[s[0]], ids[*v])).collect(),
                    (3, 1) => s.iter().map(|v| corner(ids[*v], ids[e[0]])).collect(),
                    (2, 2) => vec![corner(ids[s[0]], ids[e[0]]), corner(ids[s[0]], ids[e[1]]), corner(ids[s[1]], ids[e[1]]), corner(ids[s[1]], ids[e[0]])],
                    _ => continue,
                };
                let sum = |l: &[usize]| l.iter().map(|c| vec3((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2 & 1) as f32)).sum::<Vec3>() / l.len() as f32;
                let out_way = sum(&e) - sum(&s);
                tris.push((q, out_way));
            }
            for (q, o) in tris.drain(..) {
                // Which way a face looks is told before its corners are moved.
                let p = |i: u32| raw[i as usize];
                for n in 1..q.len() - 1 {
                    let (a, b, c) = (q[0], q[n], q[n + 1]);
                    let f = (p(b) - p(a)).cross(p(c) - p(a));
                    if f.length_squared() < 1e-12 { continue; }
                    if f.dot(o) > 0.0 { out.i.extend([a, b, c]); } else { out.i.extend([a, c, b]); }
                }
            }
        }}}
        out
    }
}

// ---- what lies in the rock ----------------------------------------------------------------------
impl Island {
    /// Ground that no sea comes near, however low the floor.
    fn safe(&self, q: Vec2, floor: f32) -> bool { self.land(q) > 0.6 && (floor > 0.6 || (0..8).all(|k| self.land(q + Vec2::from_angle(k as f32 * 0.785) * 2.5) > 0.6)) }
    /// Ore in veins, more of what suits the island.
    pub(super) fn lay_ore(&mut self, rng: &mut Rng) {
        let share: [f32; 7] = match self.biome {
            Biome::Emberfell | Biome::Howl => [18.0, 18.0, 20.0, 8.0, 6.0, 26.0, 4.0],
            Biome::Frostmere | Biome::Shelf => [14.0, 22.0, 14.0, 26.0, 8.0, 2.0, 14.0],
            Biome::Redmesa | Biome::Sunlands => [28.0, 34.0, 20.0, 6.0, 4.0, 6.0, 2.0],
            Biome::Glasswaste => [16.0, 22.0, 16.0, 10.0, 8.0, 6.0, 22.0],
            Biome::Observatory | Biome::Stair => [18.0, 22.0, 16.0, 16.0, 16.0, 4.0, 8.0],
            _ => [24.0, 28.0, 24.0, 9.0, 6.0, 5.0, 4.0],
        };
        let (count, wide) = if self.biome.vast() { (640, 172.0) } else if self.biome.big() { (190, 92.0) } else { (46, 40.0) };
        for _ in 0..count {
            let Some(p) = (0..14).map(|_| vec2(rng.range(-wide, wide), rng.range(-wide, wide))).find(|p| self.land(*p) > 0.9) else { continue };
            let mut roll = rng.f() * share.iter().sum::<f32>();
            let ore = ORES[share.iter().position(|s| { roll -= s; roll <= 0.0 }).unwrap_or(0)];
            let mut at = vec3(p.x, self.land(p) - ore.depth() - rng.f().powf(1.6) * 8.0, p.y);
            let way = Vec2::from_angle(rng.range(0.0, 6.28));
            for _ in 0..3 + rng.idx(4) {
                let size = rng.range(0.26, 0.46);
                if self.land(at.xz()) - at.y > ore.depth() * 0.7 && at.y > -22.0 && (at.y > 1.0 || self.safe(at.xz(), at.y)) { self.lumps.push(Lump { at, ore, size, live: true, seen: false }); }
                at += vec3(way.x * 0.75 + rng.range(-0.3, 0.3), rng.range(-0.42, 0.36), way.y * 0.75 + rng.range(-0.3, 0.3));
            }
        }
    }
    /// How far a stair cut into the ground runs before it is under a roof, if it can be cut there at all.
    fn stair(&self, p: Vec2, d: Vec2, y: f32, steps: usize) -> Option<f32> {
        let mut under = None;
        for s in 0..steps {
            let (q, floor) = (p + d * s as f32 * 0.5, y - 0.2 * s.saturating_sub(3) as f32);
            let roof = self.land(q) - floor;
            match under { None if roof > 3.4 => under = Some(s as f32 * 0.5), None if s > 18 => return None, Some(_) if roof < 3.4 => return None, _ => {} }
            if !self.safe(q, floor) || self.worked(q) { return None; }
        }
        under
    }
    /// Old mines and caves, and what was left in them. `ids` is where the ids of new things start.
    pub(super) fn workings(&mut self, rng: &mut Rng, mut ids: u16) {
        let cave = matches!(self.biome, Biome::Sporefen | Biome::Ring | Biome::Crescent | Biome::Frostmere);
        let ok = self.reachable();
        let n = self.n;
        for turn in 0..if self.biome.vast() { 5 } else if self.biome.big() { 3 } else { 1 } {
            let cave = if self.biome == Biome::Crescent { turn != 1 } else if self.biome.vast() { turn % 2 == 1 } else { cave };
            let mut best: (f32, Option<(Vec2, f32, f32)>) = (f32::MAX, None);
            let hop = if self.biome.vast() { 7 } else { 3 };
            for y in (8..n - 8).step_by(hop) { for x in (8..n - 8).step_by(hop) {
                let h = self.h[y * n + x];
                if !ok[y * n + x] || !(0.9..9.0).contains(&h) { continue; }
                let p = vec2(x as f32, y as f32) * CELL - self.half;
                if self.keep.iter().any(|(m, w)| m.distance(p) < w + 7.0) || self.mouths.iter().any(|m| m.0.distance(p) < 50.0) || self.lie(p).y < 0.88 { continue; }
                for k in 0..12 {
                    let a = k as f32 * 0.5236;
                    let d = Vec2::from_angle(a);
                    if self.land(p + d * 5.0) < h + 0.3 || self.keep.iter().any(|(m, w)| m.distance(p + d * 6.0) < w + 3.0) { continue; }
                    let Some(open) = self.stair(p, d, h, 25) else { continue };
                    let score = open + rng.f() * 2.0;
                    if score < best.0 { best = (score, Some((p, a, (h * 10.0).round() * 0.1))); }
                }
            }}
            let Some((p, a, y)) = best.1 else { return };
            self.mouths.push((p, a));
            let mut all: Vec<Bite> = vec![];
            let mut put: Vec<(PropKind, Vec3, f32, f32)> = vec![];
            let cut = |all: &mut Vec<Bite>, q: Vec2, y: f32, kind: u8| all.push(Bite::new(vec3(q.x, y, q.y), kind));
            let mut d = Vec2::from_angle(a);
            let (mut q, mut floor) = (p - d * 0.5, y);
            for s in 0..25 {
                floor = y - 0.2 * (s as f32 - 3.0).max(0.0);
                q = p + d * s as f32 * 0.5;
                if cave { cut(&mut all, q + vec2(rng.range(-0.25, 0.25), rng.range(-0.25, 0.25)), floor + 1.05 + rng.range(0.0, 0.15), CAVE); } else { cut(&mut all, q, floor, GALLERY); }
                if !cave && s % 5 == 4 { put.push((PropKind::PitProp, vec3(q.x, floor, q.y), -a, 1.0)); }
            }
            // No gallery may break into another that runs over or under it.
            let clear = |all: &[Bite], dug: &Dug, q: Vec2, y: f32, skip: &std::ops::Range<usize>| all.iter().chain(&dug.bites).enumerate().all(|(n, b)| {
                let (c, f) = (b.at().xz(), b.span().0 + match b.kind() { CAVE => 0.4, CAVERN => 0.95, _ => 0.0 });
                skip.contains(&n) || c.distance(q) > b.radius() + 1.8 || (f - y).abs() < 0.3 || f > y + 3.6 || f < y - 4.4
            });
            let mut heads = vec![(q + d * 2.0, a, floor, 0..all.len())];
            let mut halls = 0;
            while let Some((c, a, y, came)) = heads.pop() {
                halls += 1;
                if !self.roomy(c, y) || !clear(&all, &self.dug, c, y, &came) { continue; }
                let c3 = vec3(c.x, y, c.y);
                if cave { cut(&mut all, c, y + 2.2, CAVERN); for k in 0..5 { let e = Vec2::from_angle(k as f32 * 1.257 + a); put.push(([PropKind::GlassNode, PropKind::Lampweed, PropKind::Puffcap, PropKind::GlassNode, PropKind::Lampweed][k], vec3(c.x + e.x * 1.7, y, c.y + e.y * 1.7), k as f32, [0.9, 0.8, 0.42, 1.2, 1.0][k])); } }
                else { cut(&mut all, c, y, HALL); put.push((PropKind::MineLamp, c3 + vec3(1.6, 0.0, 1.1), a, 1.0)); put.push((PropKind::Boulder, c3 + vec3(-1.7, 0.0, 1.2), a, 0.42)); }
                for (n, turn) in [0.1f32, -1.35, 1.4].into_iter().enumerate() {
                    let mut e = a + turn + rng.range(-0.25, 0.25);
                    let len = 12 + rng.idx(16);
                    let mut way = vec![];
                    let start = all.len();
                    let mut r = c + Vec2::from_angle(e) * 2.0;
                    for _ in 0..len {
                        if !self.roomy(r, y) || !clear(&all, &self.dug, r, y, &came) || heads.iter().any(|h| h.0.distance(r) < 4.5) || self.mouths.iter().any(|m| m.0.distance(r) < 3.5) { break; }
                        way.push((r, e));
                        e += rng.range(-0.09, 0.09);
                        r += Vec2::from_angle(e) * 0.6;
                    }
                    if way.len() < 6 { continue; }
                    for (k, (r, e)) in way.iter().enumerate() {
                        if cave { cut(&mut all, *r + vec2(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3)), y + 1.05 + rng.range(0.0, 0.25), CAVE); continue; }
                        cut(&mut all, *r, y, GALLERY);
                        let at = vec3(r.x, y, r.y);
                        if k % 4 == 2 { put.push((PropKind::PitProp, at, -e, 1.0)); }
                        if n == 0 && k % 2 == 0 { put.push((PropKind::Track, at, -e, 1.0)); }
                        if k % 11 == 6 { let s = vec2(-e.sin(), e.cos()) * 0.82; put.push((PropKind::MineLamp, at + vec3(s.x, 0.0, s.y), -e, 1.0)); }
                    }
                    let (r, e) = *way.last().unwrap();
                    if n == 0 && !cave { put.push((PropKind::Cart, vec3(r.x, y, r.y), -e, 1.0)); }
                    let r = r + Vec2::from_angle(e) * 1.4;
                    if !self.roomy(r, y) || !clear(&all, &self.dug, r, y, &came) { continue; }
                    if cave { cut(&mut all, r, y + 1.9, CAVERN); } else { cut(&mut all, r, y, CHAMBER); }
                    let side = Vec2::from_angle(e + 0.7) * 0.9;
                    if n == 0 || rng.f() < 0.4 { put.push((PropKind::Chest, vec3(r.x + side.x, y, r.y + side.y), e, 1.0)); }
                    // Good ore in the far wall: why they dug here.
                    let ore = [Ore::Iron, Ore::Coal, Ore::Moon, Ore::Copper, Ore::Gem][rng.idx(5)];
                    for k in 0..6 {
                        let up = rng.range(0.5, 1.9);
                        let wall = 0.17 + if cave { (9.0 - (1.9 - up) * (1.9 - up)).sqrt() } else { CUTS[CHAMBER as usize].0 };
                        let v = Vec2::from_angle(e + (k as f32 - 2.5) * 0.30) * wall;
                        self.lumps.push(Lump { at: vec3(r.x + v.x, y + up, r.y + v.y), ore, size: rng.range(0.30, 0.44), live: true, seen: false });
                    }
                    // On from here, further down.
                    if halls < if self.biome.big() { 4 } else { 2 } && n == 0 {
                        let (mut s, mut f) = (r + Vec2::from_angle(e) * 1.4, y);
                        let mut stair = vec![];
                        for k in 0..16 { f = y - 0.2 * k as f32; if !self.roomy(s, f) || !clear(&all, &self.dug, s, f, &(start..all.len())) { break; } stair.push((s, f)); s += Vec2::from_angle(e) * 0.5; }
                        if stair.len() == 16 { let start = all.len(); for (s, f) in stair { cut(&mut all, s, if cave { f + 1.05 } else { f }, if cave { CAVE } else { GALLERY }); } heads.insert(0, (s + Vec2::from_angle(e) * 1.6, e, f, start..all.len())); }
                    }
                }
                d = Vec2::from_angle(a);
            }
            let _ = d;
            if !put.iter().any(|p| p.0 == PropKind::Chest) { self.mouths.pop(); continue; }
            // Nothing may stand where the way in is open to the sky.
            for b in &all { let (c, r, hi) = (b.at(), b.radius(), b.span().1); if hi > self.land(c.xz()) - 0.4 { self.props.retain(|p| p.id == 0 || p.pos.xz().distance(c.xz()) > r + 0.5 + p.kind.radius() * p.scale); } }
            let first = self.dug.bites.len();
            self.dig_all(&all);
            debug_assert!(self.dug.bites.len() > first);
            for (kind, at, rot, scale) in put {
                let y = self.floor_under(at.xz(), at.y + 0.9);
                self.props.push(Prop { id: ids, kind, pos: vec3(at.x, y, at.z), rot, scale, hp: match kind { PropKind::Chest => 1, _ => 3 }, shake: 0.0 });
                ids += 1;
            }
        }
        self.dug.old = self.dug.bites.len();
    }
    /// Rock enough on every side for a hall.
    fn roomy(&self, q: Vec2, floor: f32) -> bool { q.length() < self.half - 12.0 && floor > -20.0 && self.safe(q, floor) && self.land(q) - floor > 4.6 && (0..6).all(|k| self.land(q + Vec2::from_angle(k as f32 * 1.047) * 2.2) - floor > 4.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strokes_are_written_and_read() {
        let b: Vec<Bite> = (0..200).map(|k| Bite::new(vec3(k as f32 * 0.7 - 70.0, k as f32 * 0.1 - 10.0, 50.0 - k as f32 * 0.31), (k % 10) as u8)).collect();
        assert_eq!(read(&written(&b)), b);
        for x in &b { let (p, q) = x.halves(); assert_eq!(Bite::whole(p, q), *x); assert!(x.at().distance(Bite::new(x.at(), x.kind()).at()) < 1e-4); }
        assert_eq!(read("nonsense!").len(), 1);
        assert!(read("\u{e9}\u{e9}\u{e9}\u{e9}").is_empty());
    }
    /// Level ground 4 m up, with nothing on it.
    fn flat() -> Island {
        let mut i = Island::new(1, 5, Biome::Bellgrove, Vec2::ZERO);
        i.dug = Default::default();
        i.lumps.clear();
        i.props.truncate(1);
        i.keep.clear();
        i.whole.clear();
        for h in &mut i.h { *h = 4.0; }
        i
    }
    /// No flap of old ground is left over a hole, wherever it falls between the points of the ground.
    #[test]
    fn a_hole_has_a_clean_rim() {
        for n in 0..24 {
            let mut i = flat();
            for (k, h) in i.h.iter_mut().enumerate() { *h += (k % 7) as f32 * 0.03 * (n % 3) as f32; }
            let c = vec2(-22.5 + n as f32 * 0.31, -40.9 + n as f32 * 0.17);
            let (kind, r) = [(SHAFT, 1.30), (ON, 0.82), (UP, 0.95)][n % 3];
            i.dig(Bite::new(vec3(c.x, [1.7, 2.7, 4.2][n % 3], c.y), kind));
            // Cells of the height field that still show must lie outside.
            for y in 0..i.n - 1 { for x in 0..i.n - 1 {
                let p = vec2(x as f32, y as f32) * CELL - i.half;
                if !i.holed(x, y) { assert!(c.clamp(p, p + CELL).distance(c) > r, "{n}: cell {p} by {c}"); }
            }}
            let mut flaps = 0;
            for b in i.dug.blocks.keys() {
                let s = i.shell(*b);
                for t in s.i.chunks(3) {
                    let v = [0, 1, 2].map(|k| &s.v[t[k] as usize * SHELL..][..SHELL]);
                    let m = v.iter().map(|v| vec3(v[0], v[1], v[2])).sum::<Vec3>() / 3.0;
                    if m.y > 3.9 && m.xz().distance(c) < r - 0.3 { flaps += 1; if flaps < 5 { println!("{n}: {m} cut {:?} at {:.2} from {c}", v.map(|v| v[6]), m.xz().distance(c)); } }
                }
            }
            assert_eq!(flaps, 0, "{n}");
        }
    }
    #[test]
    fn a_tunnel_has_a_floor_and_a_roof() {
        let mut i = flat();
        for k in 0..20 { assert_eq!(i.refuses(Bite::new(vec3(k as f32 * 0.6, 1.0, 0.0), ON)), None); i.dig(Bite::new(vec3(k as f32 * 0.6, 1.0, 0.0), ON)); }
        let p = vec2(5.0, 0.0);
        assert!((i.floor_under(p, 2.0) - 1.0).abs() < 1e-3 && (i.roof_over(p, 1.5).unwrap() - 3.2).abs() < 0.05);
        assert_eq!((i.local(p), i.floor_under(p, 9.0), i.roof_over(p, 5.0)), (4.0, 4.0, None));
        assert!(!i.solid(vec3(5.0, 2.0, 0.0)) && i.solid(vec3(5.0, 2.0, 1.0)) && i.solid(vec3(5.0, 0.9, 0.0)));
        // Down through the top: the height field follows.
        i.dig(Bite::new(vec3(6.0, 2.4, 0.0), ON));
        assert!((i.local(vec2(6.0, 0.0)) - 1.0).abs() < 1e-3 && i.dry(vec2(6.0, 0.0)));
        assert!(i.bulk_of(Bite::new(vec3(5.0, 1.0, 0.0), ON)) < 0.05 && i.bulk_of(Bite::new(vec3(-20.0, 1.0, 0.0), ON)) > 0.95);
        assert_eq!(i.refuses(Bite::new(vec3(0.0, -30.0, 0.0), ON)), Some("The rock is too hard down here"));
    }
    /// Every edge of the dug surface joins two triangles, but where it meets the height field.
    fn closed(i: &Island) -> usize {
        let key = |p: &[f32]| [(p[0] * 2000.0).round() as i64, (p[1] * 2000.0).round() as i64, (p[2] * 2000.0).round() as i64];
        let mut edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
        let mut count = 0;
        for b in i.dug.blocks.keys() {
            let s = i.shell(*b);
            for t in s.i.chunks(3) {
                count += 1;
                let k = [0, 1, 2].map(|n| key(&s.v[t[n] as usize * SHELL..]));
                for (a, b) in [(k[0], k[1]), (k[1], k[2]), (k[2], k[0])] { if a != b { *edges.entry((a, b)).or_default() += 1; } }
            }
        }
        let mut loose = 0;
        for ((a, b), n) in &edges {
            let back = edges.get(&(*b, *a)).copied().unwrap_or(0);
            // Slivers thinner than a hair are left out of the mesh.
            if back == *n || (0..3).all(|k| (a[k] - b[k]).abs() < 12) { continue; }
            // Not matched: it must lie on the old ground, along a line of the height field.
            for p in [a, b] {
                let q = vec3(p[0] as f32, p[1] as f32, p[2] as f32) / 2000.0;
                let on = |v: f32| { let g = (v + i.half) / CELL; (g - g.round()).abs() < 0.01 };
                if !((i.land(q.xz()) - q.y).abs() < 0.01 && (on(q.x) || on(q.z))) { loose += 1; }
            }
        }
        assert_eq!(loose, 0, "open edges in {count} triangles");
        count
    }
    #[test]
    fn dug_ground_has_no_gaps() {
        let mut i = flat();
        for k in 0..16 { i.dig(Bite::new(vec3(k as f32 * 0.6, 3.4 - 0.2 * k as f32, 0.37 * k as f32), ON)); }
        i.dig(Bite::new(vec3(9.0, 1.2, 5.0), BLAST));
        i.dig(Bite::new(vec3(-4.0, 3.2, 3.0), UP));
        assert!(closed(&i) > 2000);
        let s = i.shell(*i.dug.blocks.keys().next().unwrap());
        assert_eq!(s.v.len() % SHELL, 0);
    }
    #[test]
    fn old_mines_can_be_walked() {
        let (mut mines, mut all) = (0, 0);
        for seed in 1..7u32 { for b in BIOMES.into_iter().chain(BIG).chain([Biome::Howl, Biome::Ring]) {
            let i = Island::new(seed, seed * 991 + 7, b, Vec2::ZERO);
            all += 1;
            assert!(i.lumps.len() > 60, "{b:?} {seed}: {} lumps", i.lumps.len());
            if i.mouths.is_empty() { assert!(i.dug.bites.is_empty()); continue; }
            mines += 1;
            // From the way in, on foot, to every chest below: steps of at most half a metre.
            let chests: Vec<Vec3> = i.props.iter().filter(|p| p.kind == PropKind::Chest && p.pos.y > -21.0 && i.land(p.pos.xz()) - p.pos.y > 3.0).map(|p| p.pos).collect();
            let mut seen: HashMap<(i32, i32, i32), ()> = HashMap::new();
            let mut q: Vec<(Vec2, f32)> = i.mouths.iter().map(|m| (m.0 / 0.4).round() * 0.4).map(|m| (m, i.floor_under(m, 1e3))).collect();
            while let Some((p, y)) = q.pop() {
                for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let t = p + d * 0.4;
                    let f = i.floor_under(t, y + 0.5);
                    if i.land(t) - f < 1.0 && i.mouths.iter().all(|m| m.0.distance(t) > 7.0) || f > y + 0.45 || f < y - 1.0 || i.roof_over(t, f + 0.05).is_some_and(|r| r - f < 1.75) { continue; }
                    let k = ((t.x / 0.4).round() as i32, (t.y / 0.4).round() as i32, (f / 1.2).round() as i32);
                    if seen.insert(k, ()).is_none() { q.push((t, f)); }
                }
            }
            for c in &chests { assert!(seen.keys().any(|k| (k.0 as f32 * 0.4 - c.x).abs() < 1.3 && (k.1 as f32 * 0.4 - c.z).abs() < 1.3 && (k.2 as f32 * 1.2 - c.y).abs() < 1.5), "{b:?} {seed}: no way to {c} from {:?}", i.mouths); }
            assert!(i.lumps.iter().filter(|l| l.seen && l.live).count() > 3, "{b:?} {seed}: no ore to be seen");
            if seed == 1 { let n = closed(&i); println!("{b:?}: {} strokes {} blocks {n} triangles, {} chests below, {} lumps", i.dug.bites.len(), i.dug.blocks.len(), chests.len(), i.lumps.len()); }
        }}
        assert!(mines * 10 >= all * 7, "{mines} of {all} islands have a mine");
    }
}
