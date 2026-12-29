//! Old buildings: how they are put together from the parts in `ruins`, where their walls and floors are, and where
//! on an island they stand. A house has its own frame: y = 0 is its floor, and its door looks along +z.
use super::*;
use crate::mesh::Id;
use crate::ruins::{GABLE, ROUND, SIDES, TALL, THICK, WIDE};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Cottage, BellHouse, Watchtower, Mill, Archive, SmeltHouse, BoatShed, TollHouse, Glasshouse, LensHouse }
pub const KINDS: [Kind; 10] = [Kind::Cottage, Kind::BellHouse, Kind::Watchtower, Kind::Mill, Kind::Archive, Kind::SmeltHouse, Kind::BoatShed, Kind::TollHouse, Kind::Glasshouse, Kind::LensHouse];
impl Kind {
    pub fn name(self) -> &'static str { match self { Kind::Cottage => "An old cottage", Kind::BellHouse => "A bell house", Kind::Watchtower => "A watchtower", Kind::Mill => "A broken mill", Kind::Archive => "An archive", Kind::SmeltHouse => "A smelting house", Kind::BoatShed => "A boat shed", Kind::TollHouse => "A toll house", Kind::Glasshouse => "A glasshouse", Kind::LensHouse => "A lens house" } }
    /// The chapter whose pages lie here.
    pub fn chapter(self) -> usize { match self { Kind::Cottage | Kind::Mill | Kind::Glasshouse => 0, Kind::BellHouse | Kind::Watchtower => 1, Kind::TollHouse => 2, Kind::SmeltHouse => 3, Kind::BoatShed => 4, Kind::Archive | Kind::LensHouse => 5 } }
    /// Half its width and half its depth.
    pub fn half(self) -> Vec2 { match self { Kind::Cottage | Kind::SmeltHouse => vec2(2.4, 2.4), Kind::BellHouse | Kind::BoatShed | Kind::Glasshouse => vec2(1.8, 3.0), Kind::Archive => vec2(3.0, 3.6), Kind::TollHouse => vec2(1.8, 1.8), _ => Vec2::splat(ROUND) } }
    fn round(self) -> bool { matches!(self, Kind::Watchtower | Kind::Mill | Kind::LensHouse) }
    /// Ground it takes up.
    pub fn reach(self) -> f32 { if self.round() { ROUND + 0.4 } else { self.half().length() + 0.25 } }
}

/// A stretch of wall nobody walks through, from one height to another, half its thickness, and whether it takes a nail.
pub struct Wall { pub a: Vec2, pub b: Vec2, pub lo: f32, pub hi: f32, pub r: f32, pub nail: bool }
/// Something to walk on: level, or rising along its own z from `y`.
pub struct Slab { pub c: Vec2, pub half: Vec2, pub rot: f32, pub y: f32, pub rise: f32, pub thick: f32, pub round: bool }
/// One model of the building. Small things are drawn only close by; `plain` stone can be a box from afar.
pub struct Bit { pub id: Id, pub m: Mat4, pub tint: Vec3, pub fine: bool, pub plain: Option<Vec3>, pub spin: f32, pub emi: f32 }
pub struct House {
    /// Number of its reading stand among the props of the island; its chest has the next one.
    pub id: u16,
    pub kind: Kind,
    /// Middle of its floor, in the island's frame and above the sea, and how it is turned.
    pub at: Vec3,
    pub rot: f32,
    pub reach: f32,
    pub bits: Vec<Bit>,
    pub walls: Vec<Wall>,
    pub slabs: Vec<Slab>,
    /// Things in the way: middle, radius, foot and top.
    pub posts: Vec<(Vec2, f32, f32, f32)>,
    /// Where the reading stand is, and the chest.
    pub desk: (Vec3, f32),
    pub chest: Option<(Vec3, f32)>,
    pub lamps: Vec<(Vec3, f32, Vec3)>,
    /// Ways in: the door first, then where a wall is missing.
    pub ways: Vec<Vec2>,
}
impl Slab {
    /// Its top under a place, if it reaches there.
    pub fn top(&self, p: Vec2) -> Option<f32> {
        let q = spin(p - self.c, -self.rot);
        if self.round { return (q.length() < self.half.x).then_some(self.y); }
        (q.x.abs() <= self.half.x && q.y.abs() <= self.half.y).then(|| self.y + self.rise * (q.y / self.half.y + 1.0) * 0.5)
    }
}
impl House {
    pub fn into(&self, p: Vec2) -> Vec2 { spin(p - self.at.xz(), -self.rot) }
    pub fn from(&self, l: Vec2) -> Vec2 { self.at.xz() + spin(l, self.rot) }
    pub fn near(&self, p: Vec2) -> bool { p.distance_squared(self.at.xz()) < (self.reach + 2.6).powi(2) }
    /// The highest floor under a place that is not above `y`; and the lowest one above it. Heights above the sea.
    pub fn floor(&self, p: Vec2, y: f32) -> Option<f32> { let q = self.into(p); self.slabs.iter().filter_map(|s| s.top(q)).map(|t| t + self.at.y).filter(|t| *t <= y).reduce(f32::max) }
    pub fn ceiling(&self, p: Vec2, y: f32) -> Option<f32> { let q = self.into(p); self.slabs.iter().filter_map(|s| Some(s.top(q)? - s.thick)).map(|t| t + self.at.y).filter(|t| *t > y).reduce(f32::min) }
    /// Moves someone `r` wide with their feet at `y` out of its walls.
    pub fn push(&self, p: Vec2, y: f32, r: f32) -> Vec2 {
        let (mut q, y) = (self.into(p), y - self.at.y);
        let old = q;
        // Twice, for corners.
        for _ in 0..2 {
            for w in &self.walls {
                if y + 0.45 > w.hi || y + 1.6 < w.lo { continue; }
                let d = w.b - w.a;
                let c = w.a + d * ((q - w.a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                let v = q - c;
                let l = v.length();
                if l < r + w.r { q = c + if l > 1e-4 { v / l } else { d.perp().normalize() } * (r + w.r); }
            }
            for (c, w, lo, hi) in &self.posts {
                if y + 0.45 > *hi || y + 1.6 < *lo { continue; }
                let v = q - *c;
                let l = v.length();
                if l < r + w { q = *c + if l > 1e-4 { v / l } else { Vec2::X } * (r + w); }
            }
        }
        if q == old { p } else { self.from(q) }
    }
    /// A point inside its stones.
    pub fn solid(&self, p: Vec3) -> bool {
        let (q, y) = (self.into(p.xz()), p.y - self.at.y);
        self.walls.iter().any(|w| { if y < w.lo || y > w.hi { return false; } let d = w.b - w.a; let c = w.a + d * ((q - w.a).dot(d) / d.length_squared()).clamp(0.0, 1.0); q.distance_squared(c) < w.r * w.r })
            || self.slabs.iter().any(|s| s.top(q).is_some_and(|t| y < t && y > t - s.thick))
    }
    /// In the slates or thatch of its roof.
    pub fn roofed(&self, p: Vec3) -> bool {
        if self.kind.round() || self.kind == Kind::Glasshouse { return false; }
        let (q, h) = (self.into(p.xz()), self.kind.half());
        if q.x.abs() > h.x + 0.3 || q.y.abs() > h.y + 0.2 { return false; }
        let top = TALL + (h.x - q.x.abs()) * GABLE.1 / (GABLE.0 * 0.5);
        (p.y - self.at.y - top).abs() < 0.28
    }
    pub fn door(&self) -> Vec2 { self.ways[0] }
    /// The way up a tower, from inside its door to the platform on top.
    pub fn climb(&self) -> Vec<Vec2> { (0..=46).map(|k| side(k as f32 * 0.5) * 1.88).collect() }
    /// Within its walls, whatever is left of the roof.
    pub fn holds(&self, p: Vec2) -> bool { let (q, h) = (self.into(p), self.kind.half()); if self.kind.round() { q.length() < h.x } else { q.x.abs() < h.x && q.y.abs() < h.y } }
}

/// Puts a house together.
struct Mason { h: House, rng: Rng, stone: Vec3, ivy: Option<Vec3>, thatch: bool, grow: f32 }
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
/// Outward direction of a side of a round tower. Side 0 looks along +z.
fn side(k: f32) -> Vec2 { Vec2::from_angle(PI * 0.5 + TAU * k / SIDES as f32) }
impl Mason {
    fn bit(&mut self, id: Id, m: Mat4) -> &mut Bit {
        let stone = matches!(id, Id::RWall | Id::RBroken | Id::RLow | Id::RWindow | Id::RDoorway | Id::RQuoin | Id::RPlinth | Id::RFlag | Id::RDisc | Id::RStoop | Id::RGable | Id::RTread | Id::RHearth | Id::RRubble | Id::RBellcote | Id::RMillstone | Id::Column);
        let g = 0.94 + 0.12 * self.rng.f();
        let tint = if stone { self.stone * g } else if matches!(id, Id::RIvy) { self.ivy.unwrap_or(Vec3::ONE) } else { Vec3::splat(g) };
        self.h.bits.push(Bit { id, m, tint, fine: false, plain: None, spin: 0.0, emi: 0.0 });
        self.h.bits.last_mut().unwrap()
    }
    fn fine(&mut self, id: Id, m: Mat4) { self.bit(id, m).fine = true; }
    /// A thing that is also in the way.
    fn thing(&mut self, id: Id, x: f32, y: f32, z: f32, rot: f32, r: f32, tall: f32) { self.fine(id, mv(x, y, z) * ry(rot)); if r > 0.0 { self.h.posts.push((vec2(x, z), r, y, y + tall)); } }
    /// A wall from `a` to `b`, one letter a length: # whole, w window, D doorway, b and B broken away, l low, t planks, p glass.
    /// Its outer face is on the left hand, going that way round.
    fn run(&mut self, a: Vec2, b: Vec2, y: f32, what: &str) {
        let n = what.len() as f32;
        let d = (b - a) / n;
        let (long, u) = (d.length(), d.normalize());
        let turn = f32::atan2(-u.y, u.x);
        for (k, c) in what.chars().enumerate() {
            let from = a + d * k as f32;
            let mid = from + d * 0.5;
            let m = mv(mid.x, y, mid.y) * ry(turn) * Mat4::from_scale(vec3(long / WIDE * self.grow, 1.0, 1.0));
            if y == 0.0 { self.bit(Id::RPlinth, m).plain = Some(vec3(0.0, -0.85, 0.22)); }
            let (id, hi) = match c { '#' => (Id::RWall, TALL), 'w' => (Id::RWindow, TALL), 'D' => (Id::RDoorway, 0.0), 'b' | 'B' => (Id::RBroken, 1.35), 'l' => (Id::RLow, 0.72), 't' => (Id::RTimber, TALL), 'p' => (Id::RPane, 2.2), _ => { if y == 0.0 { self.h.ways.push(mid); } continue } };
            self.bit(id, if c == 'B' { m * ry(PI) } else { m }).plain = match c { '#' | 'w' => Some(vec3(0.0, TALL * 0.5, THICK)), 'b' | 'B' => Some(vec3(0.0, 0.7, THICK)), _ => None };
            if c == 'D' { self.h.ways.insert(0, mid); }
            if c == 'D' { for (p, q) in [(from, from + d * 0.05), (from + d * 0.95, from + d)] { self.h.walls.push(Wall { a: p, b: q, lo: y - 1.7, hi: y + TALL, r: 0.05, nail: false }); } }
            else { self.h.walls.push(Wall { a: from, b: from + d, lo: if y == 0.0 { -1.7 } else { y - 0.3 }, hi: y + hi, r: if c == 'p' { 0.05 } else { THICK }, nail: matches!(c, '#' | 't') }); }
            if self.ivy.is_some() && c == '#' && self.rng.f() < 0.45 { self.fine(Id::RIvy, m); }
        }
    }
    /// Four walls, clockwise from the front left: front, right, back, left.
    fn room(&mut self, half: Vec2, what: [&str; 4]) {
        let c = [vec2(-half.x, half.y), half, vec2(half.x, -half.y), -half];
        for k in 0..4 { self.run(c[k], c[(k + 1) % 4], 0.0, what[k]); }
        // Corner stones where whole walls meet.
        for k in 0..4 {
            let (before, after) = (what[(k + 3) % 4].chars().last().unwrap(), what[k].chars().next().unwrap());
            if "#wD".contains(before) && "#wD".contains(after) { self.bit(Id::RQuoin, mv(c[k].x, 0.0, c[k].y)).plain = Some(vec3(-0.21, TALL * 0.5, 0.21)); }
        }
        let (nx, nz) = ((half.x * 2.0 / WIDE).round() as usize, (half.y * 2.0 / WIDE).round() as usize);
        for x in 0..nx { for z in 0..nz { let t = self.rng.idx(4) as f32 * PI * 0.5; self.bit(Id::RFlag, mv(-half.x + (x as f32 + 0.5) * WIDE, 0.0, -half.y + (z as f32 + 0.5) * WIDE) * ry(t)).plain = Some(vec3(0.0, -0.05, WIDE * 0.5)); } }
        self.h.slabs.push(Slab { c: Vec2::ZERO, half: half + 0.17, rot: 0.0, y: 0.0, rise: 0.0, thick: 0.2, round: false });
    }
    /// Steps down from a doorway in the front wall.
    fn stoop(&mut self, x: f32, z: f32) {
        self.bit(Id::RStoop, mv(x, 0.0, z + 0.15));
        self.h.slabs.push(Slab { c: vec2(x, z + 0.15 + 0.95), half: vec2(0.62, 0.95), rot: 0.0, y: 0.0, rise: -1.55, thick: 0.4, round: false });
    }
    fn gable(&mut self, half: Vec2, back: bool) {
        let k = half.x * 2.0 / GABLE.0;
        self.bit(Id::RGable, mv(0.0, TALL, if back { -half.y } else { half.y }) * Mat4::from_scale(vec3(k, k, 1.0)));
    }
    /// A pitched roof with its ridge along z. `keep` says which panels are left, by side, row from the ridge and place along it.
    fn roof(&mut self, half: Vec2, base: f32, id: Id, keep: &dyn Fn(f32, usize, usize) -> bool) {
        let pitch = f32::atan2(GABLE.1, GABLE.0 * 0.5);
        let top = base + half.x * pitch.tan();
        let len = half.x / pitch.cos() + 0.32;
        let rows = (len / 0.92).ceil() as usize;
        let cols = (half.y * 2.0 / WIDE).round() as usize;
        let wide = half.y * 2.0 + 0.36;
        for s in [-1.0f32, 1.0] {
            let (up, down) = (vec3(s * pitch.sin(), pitch.cos(), 0.0), vec3(s * pitch.cos(), -pitch.sin(), 0.0));
            let axes = Mat4::from_cols(vec3(0.0, 0.0, -s).extend(0.0), up.extend(0.0), down.extend(0.0), Vec4::W);
            for c in 0..cols {
                let z = -wide * 0.5 + (c as f32 + 0.5) * wide / cols as f32;
                for r in 0..rows {
                    if !keep(s, r, c) { continue; }
                    let p = vec3(0.0, top + 0.10, z) + down * (r as f32 + 0.5) * len / rows as f32;
                    self.bit(id, Mat4::from_translation(p) * axes * Mat4::from_scale(vec3(wide / cols as f32 / WIDE, 1.0, len / rows as f32 / if id == Id::RPane { 1.0 } else { 0.93 }))).plain = None;
                }
            }
            if id == Id::RPane { continue; }
            for c in 0..=cols {
                let z = -half.y + 0.05 + c as f32 * (half.y * 2.0 - 0.1) / cols as f32;
                // A few have come down.
                if c > 0 && c < cols && !keep(s, 0, c.min(cols - 1)) && !keep(s, 0, c - 1) && (c + (s > 0.0) as usize) % 3 == 0 { continue; }
                let p = vec3(0.0, top - 0.02, z) + down * len * 0.5;
                self.bit(Id::RBeam, Mat4::from_translation(p) * axes * ry(PI * 0.5) * Mat4::from_scale(vec3(len, 1.0, 1.0)));
            }
            let p = down * len * 0.55;
            self.bit(Id::RBeam, mv(p.x, top + p.y - 0.10, 0.0) * ry(PI * 0.5) * Mat4::from_scale(vec3(wide - 0.3, 1.0, 1.0)));
        }
        self.bit(Id::RBeam, mv(0.0, top - 0.02, 0.0) * ry(PI * 0.5) * Mat4::from_scale(vec3(wide, 1.35, 1.5)));
    }
    /// A ring of walls, one letter a side beginning with the one that looks along +z.
    fn ring(&mut self, y: f32, what: &str) {
        let hl = ROUND * (PI / SIDES as f32).tan();
        // Wide enough to meet on the outside of the curve.
        self.grow = 1.0 + THICK / ROUND;
        for (k, c) in what.char_indices() { let u = side(k as f32); let d = vec2(u.y, -u.x); self.run(u * ROUND - d * hl, u * ROUND + d * hl, y, &c.to_string()); }
        self.grow = 1.0;
    }
    /// Boards of a round floor, for the sides given.
    fn boards(&mut self, y: f32, sides: std::ops::Range<usize>) {
        for k in sides {
            let u = side(k as f32);
            let turn = f32::atan2(u.x, u.y);
            self.bit(Id::RWedge, mv(0.0, y, 0.0) * ry(turn));
            for (r0, r1, w) in [(0.40f32, 1.35f32, 0.33f32), (1.35, ROUND, 0.60)] { self.h.slabs.push(Slab { c: u * (r0 + r1) * 0.5, half: vec2(w, (r1 - r0) * 0.5), rot: turn, y, rise: 0.0, thick: 0.22, round: false }); }
        }
    }
    /// Steps up the inside of a round wall: eight to a floor, over sides 1 to 8.
    fn stair(&mut self, y: f32) {
        for k in 0..8 {
            let u = side(k as f32 + 1.0);
            let (turn, at, r) = (f32::atan2(u.x, u.y), y + TALL * (k + 1) as f32 / 8.0, ROUND - THICK - 0.53);
            self.bit(Id::RTread, mv(u.x * r, at, u.y * r) * ry(turn) * Mat4::from_scale(vec3(1.34, 1.0, 1.0)));
            self.h.slabs.push(Slab { c: u * r, half: vec2(0.45, 0.56), rot: turn, y: at, rise: 0.0, thick: 0.12, round: false });
        }
    }
    fn disc(&mut self) {
        self.bit(Id::RDisc, Mat4::IDENTITY);
        self.h.slabs.push(Slab { c: Vec2::ZERO, half: vec2(ROUND + 0.1, 0.0), rot: 0.0, y: 0.0, rise: 0.0, thick: 0.2, round: true });
    }
    fn desk(&mut self, x: f32, y: f32, z: f32, rot: f32) {
        self.h.desk = (vec3(x, y, z), rot);
        self.h.posts.push((vec2(x, z), 0.20, y, y + 1.1));
        let q = spin(vec2(-0.27, -0.13), rot);
        self.h.lamps.push((vec3(x + q.x, y + 1.34, z + q.y), 4.6, vec3(1.0, 0.60, 0.26) * 2.6));
    }
    fn chest(&mut self, x: f32, y: f32, z: f32, rot: f32) { self.h.chest = Some((vec3(x, y, z), rot)); }
    fn flat(&mut self, id: Id, x: f32, y: f32, z: f32, rot: f32) { self.fine(id, mv(x, y, z) * ry(rot)); }

    fn build(mut self, kind: Kind) -> House {
        let half = kind.half();
        let tiles = if self.thatch { Id::RThatch } else { Id::RSlates };
        let luck = self.rng.next();
        let whole = move |s: f32, r: usize, c: usize, much: u32| { let k = (r * 7 + c * 13 + (s > 0.0) as usize * 5) as u32; (k.wrapping_mul(2654435761).wrapping_add(luck) >> 7) % 100 >= much };
        match kind {
            Kind::Cottage => {
                self.room(half, ["#Dw#", "#wbB", "#w##", "#w##"]);
                self.stoop(-0.6, half.y);
                self.gable(half, false);
                self.gable(half, true);
                self.roof(half, TALL, tiles, &|s, r, c| whole(s, r, c, 10) && !(s > 0.0 && (c < 2 && r > 0 || c == 2 && r == 2)));
                self.bit(Id::RHearth, mv(-half.x + 0.56, 0.0, -0.6) * ry(PI * 0.5));
                for z in [-1.2f32, 0.0] { self.h.posts.push((vec2(-half.x + 0.52, z), 0.36, 0.0, 3.0)); }
                self.h.posts.push((vec2(-half.x + 0.35, -0.6), 0.30, 0.0, 3.0));
                self.thing(Id::Bed, -0.9, 0.0, -1.62, PI * 0.5, 0.0, 0.0);
                self.h.posts.extend([(vec2(-1.4, -1.62), 0.42, 0.0, 0.6), (vec2(-0.7, -1.62), 0.42, 0.0, 0.6)]);
                self.thing(Id::Table, 1.25, 0.0, 1.35, 0.4, 0.42, 0.8);
                self.thing(Id::Stool, 0.55, 0.0, 1.70, 0.2, 0.0, 0.0);
                self.flat(Id::RRubble, 1.75, 0.0, -1.55, 0.7);
                self.flat(Id::RRubble, 3.05, -0.9, -1.0, 2.7);
                self.flat(Id::RPapers, 0.35, 0.0, -0.75, 0.3);
                self.flat(Id::Vase, 1.3, 0.80, 1.35, 0.0);
                self.thing(Id::Barrel, -1.75, 0.0, 1.70, 0.0, 0.34, 0.9);
                self.desk(0.70, 0.0, -0.95, 0.45);
                self.chest(1.85, 0.0, 0.35, -PI * 0.5);
            }
            Kind::BellHouse => {
                self.room(half, ["#D#", "#w#w#", "#w#", "#w#wb"]);
                self.stoop(0.0, half.y);
                self.gable(half, false);
                self.gable(half, true);
                self.bit(Id::RBellcote, mv(0.0, TALL + GABLE.1 + 0.02, half.y));
                self.roof(half, TALL, Id::RSlates, &|s, r, c| whole(s, r, c, 16) && !(s < 0.0 && c > 2));
                for z in [1.3f32, 0.2, -0.9] { for s in [-1.0f32, 1.0] { if s < 0.0 && z > 1.0 { continue; } let t = if z > 1.0 { 0.25 } else { 0.0 }; self.thing(Id::RPew, s * 0.98, 0.0, z, t, 0.0, 0.0); self.h.posts.extend([(vec2(s * 0.70, z), 0.20, 0.0, 0.7), (vec2(s * 1.28, z), 0.20, 0.0, 0.7)]); } }
                self.flat(Id::RRubble, -1.1, 0.0, 2.0, 0.4);
                for s in [-1.0f32, 1.0] { self.thing(Id::Candles, s * 1.25, 0.0, -2.35, 0.0, 0.0, 0.0); }
                self.h.lamps.push((vec3(1.25, 1.1, -2.3), 4.0, vec3(1.0, 0.62, 0.28) * 1.6));
                self.desk(0.0, 0.0, -2.05, 0.0);
                self.chest(1.35, 0.0, 2.35, -PI * 0.5);
            }
            Kind::Watchtower => {
                self.disc();
                self.ring(0.0, "D###w###w###w#");
                self.ring(TALL, "w##w##w##w##w#");
                self.ring(TALL * 2.0, "lll  blll #bll");
                self.stoop(0.0, ROUND);
                self.stair(0.0);
                self.stair(TALL);
                self.boards(TALL, 8..15);
                self.boards(TALL * 2.0, 8..15);
                self.thing(Id::Barrel, -1.0, 0.0, -0.4, 0.0, 0.34, 0.9);
                self.thing(Id::Crate, 0.5, 0.0, -0.7, 0.5, 0.45, 0.8);
                self.flat(Id::RRubble, 2.6, -1.0, 3.2, 0.3);
                let u = side(11.0) * 1.75;
                self.desk(u.x, TALL, u.y, f32::atan2(-u.x, -u.y));
                let v = side(12.6) * 1.7;
                self.thing(Id::Brazier, v.x, TALL * 2.0, v.y, 0.0, 0.34, 1.0);
                self.h.lamps.push((vec3(v.x, TALL * 2.0 + 1.3, v.y), 13.0, vec3(1.0, 0.50, 0.18) * 6.0));
                let c = side(9.6) * 1.8;
                self.chest(c.x, TALL * 2.0, c.y, f32::atan2(-c.x, -c.y));
            }
            Kind::Mill => {
                self.disc();
                self.ring(0.0, "D##w###w###w##");
                self.ring(TALL, "###b  B#w###w#");
                self.stoop(0.0, ROUND);
                self.bit(Id::RMillstone, Mat4::IDENTITY);
                self.h.posts.push((Vec2::ZERO, 0.80, 0.0, 0.7));
                self.h.posts.push((Vec2::ZERO, 0.10, 0.0, 2.6));
                self.bit(Id::RSails, mv(0.0, TALL * 2.0 - 0.55, ROUND + 0.48)).spin = 0.16;
                self.bit(Id::RBeam, mv(0.0, TALL * 2.0 - 0.55, ROUND - 0.9) * ry(PI * 0.5) * Mat4::from_scale(vec3(3.2, 1.9, 2.2)));
                for (x, z, r) in [(1.6f32, -1.2f32, 0.3f32), (1.05, -1.75, 1.4)] { self.thing(Id::Barrel, x, 0.0, z, r, 0.34, 0.9); }
                self.flat(Id::RRubble, -1.7, 0.0, -0.9, 0.2);
                self.flat(Id::RRubble, -3.4, -1.0, -1.3, 1.2);
                self.desk(-1.55, 0.0, 1.0, 2.2);
                self.chest(0.0, 0.0, -2.0, 0.0);
            }
            Kind::Archive => {
                self.room(half, ["#wDw#", "#w##bB", "#w#w#", "#w##w#"]);
                self.stoop(0.0, half.y);
                self.gable(half, false);
                self.gable(half, true);
                self.roof(half, TALL, Id::RSlates, &|s, r, c| whole(s, r, c, 30) && !(s > 0.0 && c < 4 && r < 3) && !(s < 0.0 && c == 2));
                for z in [-2.35f32, -1.15, 1.25, 2.45] { self.thing(Id::Bookcase, -half.x + 0.38, 0.0, z, PI * 0.5, 0.0, 0.0); self.h.posts.extend([(vec2(-half.x + 0.30, z - 0.3), 0.22, 0.0, 2.0), (vec2(-half.x + 0.30, z + 0.3), 0.22, 0.0, 2.0)]); }
                for z in [0.2f32, 1.4, 2.6] { self.thing(Id::Bookcase, half.x - 0.38, 0.0, z, -PI * 0.5, 0.0, 0.0); self.h.posts.extend([(vec2(half.x - 0.30, z - 0.3), 0.22, 0.0, 2.0), (vec2(half.x - 0.30, z + 0.3), 0.22, 0.0, 2.0)]); }
                self.thing(Id::Bookcase, 0.55, 0.0, 0.35, 0.35, 0.0, 0.0);
                self.h.posts.extend([(vec2(0.30, 0.45), 0.22, 0.0, 2.0), (vec2(0.82, 0.25), 0.22, 0.0, 2.0)]);
                self.thing(Id::Desk, -0.4, 0.0, -1.9, PI, 0.42, 0.8);
                self.thing(Id::Stool, -0.4, 0.0, -2.65, 0.0, 0.0, 0.0);
                self.thing(Id::Globe, 1.0, 0.0, -2.9, 0.4, 0.30, 1.0);
                for (x, z) in [(-0.9f32, 1.4f32), (0.3, -0.7), (1.2, 1.9)] { self.flat(Id::RPapers, x, 0.0, z, x * 3.0); }
                self.flat(Id::RRubble, 2.3, 0.0, -2.5, 1.0);
                self.desk(-0.75, 0.0, -0.55, 0.5);
                self.chest(-2.1, 0.0, 0.05, PI * 0.5);
            }
            Kind::SmeltHouse => {
                self.room(half, ["#wD#", "##bB", "####", "#w##"]);
                self.stoop(0.6, half.y);
                self.gable(half, false);
                self.roof(half, TALL, Id::RSlates, &|s, r, c| whole(s, r, c, 14) && !(c < 2 && (s > 0.0 || r < 2)));
                self.thing(Id::Smelter, -1.05, 0.0, -1.05, 0.6, 0.78, 2.6);
                self.thing(Id::Kiln, 1.35, 0.0, 0.55, -PI * 0.5, 0.62, 1.4);
                self.thing(Id::Cart, 3.7, -0.75, 1.0, 0.7, 0.6, 1.0);
                self.thing(Id::Barrel, -1.8, 0.0, 1.0, 0.0, 0.34, 0.9);
                self.flat(Id::RRubble, 1.65, 0.0, -1.7, 0.0);
                for (x, z, s) in [(0.2f32, -1.9f32, 0.24f32), (0.45, -1.65, 0.18), (0.05, -1.55, 0.15)] { self.fine(Id::Nugget, mv(x, 0.12, z) * ry(x * 9.0) * Mat4::from_scale(Vec3::splat(s))); }
                self.flat(Id::Pick, 1.98, 0.62, -0.35, 1.2);
                self.desk(0.35, 0.0, -0.45, 0.2);
                self.chest(-1.85, 0.0, 0.25, PI * 0.5);
            }
            Kind::BoatShed => {
                self.room(half, [" D ", "ttttt", "ttt", "ttttt"]);
                self.h.walls.retain(|w| w.a.y.min(w.b.y) < half.y - 0.1);
                self.h.bits.retain(|b| b.id != Id::RDoorway);
                self.bit(Id::RStoop, mv(-1.1, 0.0, half.y + 0.15));
                self.bit(Id::RStoop, mv(1.1, 0.0, half.y + 0.15));
                self.stoop(0.0, half.y);
                for s in &mut self.h.slabs { if s.rise < 0.0 { s.half.x = 1.75; } }
                for s in [-1.0f32, 1.0] { self.bit(Id::RBeam, mv(s * half.x, TALL * 0.5, half.y) * Mat4::from_rotation_z(PI * 0.5) * Mat4::from_scale(vec3(TALL, 1.4, 1.4))); }
                self.roof(half, TALL, Id::RThatch, &|s, r, c| whole(s, r, c, 10) && !(s < 0.0 && c == 1 && r < 2));
                self.thing(Id::RHull, 0.35, 0.0, 0.55, PI * 0.5 + 0.08, 0.0, 0.0);
                self.h.posts.extend((-3..=3).map(|k| (vec2(0.35, 0.55 + k as f32 * 0.45), if k * k > 7 { 0.36 } else { 0.55 }, 0.0, 1.2)));
                self.thing(Id::Barrel, 1.35, 0.0, -2.4, 0.0, 0.34, 0.9);
                self.thing(Id::Buoy, -1.35, 0.35, -2.45, 0.5, 0.0, 0.0);
                self.flat(Id::Shelf, -1.55, 0.0, 0.8, PI * 0.5);
                self.desk(-0.25, 0.0, -2.25, 0.25);
                self.chest(-1.35, 0.0, -1.2, PI * 0.5);
            }
            Kind::TollHouse => {
                self.room(half, ["#D#", "#w#", "###", "#w#"]);
                self.stoop(0.0, half.y);
                self.gable(half, false);
                self.gable(half, true);
                self.roof(half, TALL, Id::RSlates, &|s, r, c| whole(s, r, c, 12));
                self.thing(Id::Desk, 0.9, 0.0, -1.0, 0.0, 0.42, 0.8);
                self.thing(Id::Stool, 0.9, 0.0, -0.35, 0.0, 0.0, 0.0);
                self.thing(Id::Signpost, 2.6, -0.8, half.y + 1.5, 0.3, 0.14, 2.2);
                self.flat(Id::RPapers, 0.0, 0.0, 0.2, 0.6);
                self.flat(Id::WallLamp, 0.75, 1.95, half.y + THICK, 0.0);
                self.h.lamps.push((vec3(0.75, 1.95, half.y + 0.5), 6.0, vec3(1.0, 0.62, 0.28) * 2.6));
                self.desk(-0.85, 0.0, -0.95, 0.5);
                self.chest(-1.25, 0.0, 0.85, PI * 0.5);
            }
            Kind::Glasshouse => {
                self.room(half, ["pDp", "ppppp", "p p", "ppppp"]);
                self.h.bits.retain(|b| b.id != Id::RDoorway);
                self.stoop(0.0, half.y);
                for (x, z) in [(-half.x, half.y), (half.x, half.y), (-half.x, -half.y), (half.x, -half.y)] { self.bit(Id::RBeam, mv(x, 1.1, z) * Mat4::from_rotation_z(PI * 0.5) * Mat4::from_scale(vec3(2.2, 0.9, 1.0))); }
                // Panes for a roof: one row a side, each the whole slope long.
                let pitch = f32::atan2(GABLE.1, GABLE.0 * 0.5);
                let len = half.x / pitch.cos();
                for s in [-1.0f32, 1.0] { for c in 0..5 {
                    if (c + (s > 0.0) as usize * 2) % 5 == 3 { continue; }
                    let (up, down) = (vec3(s * pitch.sin(), pitch.cos(), 0.0), vec3(s * pitch.cos(), -pitch.sin(), 0.0));
                    let axes = Mat4::from_cols(vec3(0.0, 0.0, -s).extend(0.0), (-down).extend(0.0), up.extend(0.0), Vec4::W);
                    let foot = vec3(0.0, 2.2 + half.x * pitch.tan(), -half.y + (c as f32 + 0.5) * WIDE) + down * len;
                    self.bit(Id::RPane, Mat4::from_translation(foot) * axes * Mat4::from_scale(vec3(1.0, len / 2.2, 1.0)));
                } }
                self.bit(Id::RBeam, mv(0.0, 2.2 + half.x * pitch.tan(), 0.0) * ry(PI * 0.5) * Mat4::from_scale(vec3(half.y * 2.0, 0.7, 0.8)));
                for (x, z) in [(-1.15f32, 1.7f32), (-1.15, -0.1), (1.15, 0.9), (1.15, -0.9)] { self.thing(Id::FlowerBed, x, 0.0, z, PI * 0.5, 0.40, 0.5); }
                for (id, x, z) in [(Id::PottedTree, 1.25f32, 2.3f32), (Id::Fern, -1.2, -1.5), (Id::PottedTree, -1.25, -2.45), (Id::Fern, 1.2, -2.0), (Id::Fern, -0.1, 0.9)] { self.thing(id, x, 0.0, z, x * 2.0, 0.24, 1.0); }
                self.desk(0.15, 0.0, -2.0, 0.0);
                self.chest(1.3, 0.0, 0.0, -PI * 0.5);
            }
            Kind::LensHouse => {
                self.disc();
                self.ring(0.0, "D#w##w##b B#w#");
                self.stoop(0.0, ROUND);
                self.bit(Id::RDome, mv(0.0, TALL, 0.0));
                self.bit(Id::RLens, mv(0.0, 0.0, -0.25)).emi = 1.0;
                self.h.posts.push((vec2(0.0, -0.25), 0.62, 0.0, 2.4));
                self.h.lamps.push((vec3(0.0, 1.5, 0.35), 8.0, vec3(0.42, 1.0, 0.85) * 2.4));
                self.thing(Id::Telescope, 1.55, 0.0, 0.9, -0.8, 0.30, 1.4);
                self.thing(Id::Desk, -1.55, 0.0, -1.0, 0.9, 0.42, 0.8);
                self.flat(Id::RPapers, -0.9, 0.0, -1.35, 0.2);
                self.flat(Id::RRubble, 0.4, 0.0, -2.1, 0.0);
                self.flat(Id::RRubble, 0.6, -1.0, -3.3, 1.0);
                self.desk(-1.35, 0.0, 0.95, 2.2);
                self.chest(1.75, 0.0, -0.9, -PI * 0.4);
            }
        }
        self.h
    }
}
/// A house of a kind, standing at a place. The same dice always give the same house.
pub fn raise(kind: Kind, biome: Biome, at: Vec3, rot: f32, seed: u32) -> House {
    let stone = match biome {
        Biome::Redmesa => vec3(1.42, 0.86, 0.62), Biome::Emberfell | Biome::Howl => vec3(0.46, 0.45, 0.49), Biome::Frostmere | Biome::Shelf => vec3(0.92, 1.0, 1.12),
        Biome::Glasswaste | Biome::Shoals | Biome::Crescent => vec3(1.26, 1.08, 0.86), Biome::Saltcrown | Biome::Ribs => vec3(1.20, 1.16, 1.12), Biome::Sporefen => vec3(0.70, 0.78, 0.70),
        Biome::Observatory | Biome::Stair => vec3(1.12, 1.10, 1.02), _ => vec3(0.95, 0.95, 0.92),
    };
    let ivy = match biome { Biome::Bellgrove | Biome::Highmeadow | Biome::Moorage | Biome::Heartland => Some(Vec3::ONE), Biome::Sporefen => Some(vec3(0.7, 0.95, 1.1)), Biome::Observatory | Biome::Ring | Biome::Stair | Biome::Crescent => Some(vec3(1.15, 1.05, 0.75)), _ => None };
    let mut rng = Rng(seed | 1);
    for _ in 0..3 { rng.next(); }
    let h = House { id: 0, kind, at, rot, reach: kind.reach(), bits: vec![], walls: vec![], slabs: vec![], posts: vec![], desk: (Vec3::ZERO, 0.0), chest: None, lamps: vec![], ways: vec![] };
    Mason { h, rng, stone, ivy, thatch: matches!(biome, Biome::Bellgrove | Biome::Sporefen | Biome::Highmeadow | Biome::Crescent | Biome::Heartland), grow: 1.0 }.build(kind)
}

impl Island {
    /// What people built here once, the commonest first.
    pub fn homes_of(biome: Biome) -> &'static [Kind] {
        use Kind::*;
        match biome {
            Biome::Bellgrove => &[Cottage, BellHouse, Watchtower, BoatShed, Mill], Biome::Glasswaste => &[LensHouse, TollHouse, Archive], Biome::Observatory => &[Archive, LensHouse, Watchtower, Glasshouse],
            Biome::Sporefen => &[BoatShed, Cottage, BellHouse], Biome::Emberfell => &[SmeltHouse, Watchtower], Biome::Frostmere => &[Cottage, BellHouse, Watchtower], Biome::Saltcrown => &[TollHouse, SmeltHouse, BoatShed],
            Biome::Stair => &[Archive, LensHouse], Biome::Shelf => &[LensHouse, Watchtower], Biome::Ribs => &[SmeltHouse, Watchtower], Biome::Ring => &[BellHouse, TollHouse], Biome::Shoals => &[BoatShed], Biome::Moorage => &[TollHouse],
            Biome::Howl => &[], Biome::Bluehole => &[BoatShed],
            Biome::Highmeadow => &[Cottage, Mill, BellHouse, Watchtower, Cottage, TollHouse], Biome::Redmesa => &[SmeltHouse, TollHouse, LensHouse, Cottage, Watchtower, BellHouse], Biome::Crescent => &[BoatShed, Cottage, Glasshouse, TollHouse, Archive, Mill],
            Biome::Heartland => &[Cottage, Mill, BellHouse, Watchtower, Cottage, TollHouse, Archive, Glasshouse, BoatShed, Cottage, SmeltHouse, LensHouse], Biome::Sunlands => &[SmeltHouse, TollHouse, LensHouse, Cottage, Archive, Watchtower, BellHouse, Glasshouse, Cottage, SmeltHouse, BoatShed, Mill],
        }
    }
    /// Raises the old buildings of this island. The same seed always gives the same ones.
    pub fn settle(&mut self, seed: u32) {
        let mut rng = Rng(seed ^ 0x5e77_1e00 | 1);
        for _ in 0..4 { rng.next(); }
        let list = Self::homes_of(self.biome);
        if list.is_empty() { return; }
        let many = if self.biome.vast() { 11 } else if self.biome.big() { 6 } else if RELICS.contains(&self.biome) || matches!(self.biome, Biome::Moorage | Biome::Bluehole | Biome::Shoals) { 1 } else { 1 + (rng.f() < 0.7) as usize };
        let first = if self.biome.big() { 0 } else { rng.idx(list.len()) };
        let wide = self.half - 8.0;
        for n in 0..list.len() {
            if self.houses.len() == many { break; }
            let kind = list[(first + n) % list.len()];
            let (r, h) = (kind.reach(), kind.half());
            let mut best: Option<(f32, Vec3, f32)> = None;
            for _ in 0..420 {
                let p = vec2(rng.range(-wide, wide), rng.range(-wide, wide));
                let rot = rng.range(0.0, TAU);
                if self.land(p) < 1.1 || self.keep.iter().any(|(m, w)| m.distance(p) < w + r + 1.0) || self.mouths.iter().any(|m| m.0.distance(p) < r + 7.0) { continue; }
                // The whole floor over dry ground, none of it far down.
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for k in 0..25 { let l = vec2((k % 5) as f32 - 2.0, (k / 5) as f32 - 2.0) * 0.5 * (h + 0.25); let g = self.land(p + spin(l, rot)); lo = lo.min(g); hi = hi.max(g); }
                if lo < 0.8 || hi - lo > 1.55 { continue; }
                // Steps from the door meet the ground.
                let door = |z: f32| self.land(p + spin(vec2(if matches!(kind, Kind::Cottage) { -0.6 } else if kind == Kind::SmeltHouse { 0.6 } else { 0.0 }, h.y + z), rot));
                let (near, away) = (hi + 0.06 - door(1.7), door(3.2) - hi);
                if !(-0.35..1.45).contains(&near) || away > 1.2 || door(2.5) < 0.5 { continue; }
                if self.dug.bites.iter().any(|b| b.span().1 > self.land(b.at().xz()) - 1.6 && b.at().xz().distance(p) < r + b.radius() + 0.5) { continue; }
                let crowd: f32 = self.props.iter().filter(|q| q.pos.xz().distance(p) < r + 0.6).map(|q| if matches!(q.kind, PropKind::Arch | PropKind::Column | PropKind::Vein | PropKind::Chest) { 9.0 } else { q.kind.rise() * 0.12 + 0.2 }).sum();
                let score = (hi - lo) * 1.4 + near.abs() * 0.8 + crowd * 0.5 + if self.biome.vast() { self.houses.iter().map(|b| 1.0 - b.at.xz().distance(p) / 85.0).fold(0.0, f32::max) * 3.0 } else { p.length() / self.half * 0.6 };
                if best.is_none_or(|b| score < b.0) { best = Some((score, p.extend(hi + 0.06).xzy(), rot)); }
            }
            let Some((_, at, rot)) = best else { continue };
            let mut house = raise(kind, self.biome, at, rot, seed.wrapping_add(n as u32 * 7793));
            // Room for it, and a way to its door.
            let (d0, d1) = (house.from(house.door()), house.from(house.door() + vec2(0.0, 3.0)));
            let path = |q: Vec2| { let d = d1 - d0; q.distance(d0 + d * ((q - d0).dot(d) / d.length_squared()).clamp(0.0, 1.0)) };
            self.props.retain(|q| { let (p, w) = (q.pos.xz(), q.kind.radius() * q.scale); q.id == 0 || p.distance(at.xz()) > r + 0.45 + w && path(p) > 0.8 + w });
            let id = 60_000 + n as u16 * 4;
            house.id = id;
            self.beasts.retain(|b| b.pos.distance(at.xz()) > r + 0.5);
            self.lumps.retain(|l| l.at.xz().distance(at.xz()) > r || l.at.y < at.y - 2.2);
            let place = |l: Vec3| { let q = house.from(l.xz()); vec3(q.x, at.y + l.y, q.y) };
            self.props.push(Prop { id, kind: PropKind::Lectern, pos: place(house.desk.0), rot: house.desk.1 + rot, scale: 1.0, hp: 1, shake: 0.0 });
            if let Some((c, t)) = house.chest { self.props.push(Prop { id: id + 1, kind: PropKind::Coffer, pos: place(c), rot: t + rot, scale: 1.0, hp: 1, shake: 0.0 }); }
            self.keep.push((at.xz(), r + 0.6));
            self.houses.push(house);
        }
        // The foreman's book is still down the mine.
        let halls: Vec<Vec3> = self.dug.bites.iter().filter(|b| b.kind() == dig::HALL).map(|b| b.at()).collect();
        for (n, c) in halls.into_iter().take(2).enumerate() {
            let q = c.xz() + Vec2::from_angle(rng.range(0.0, TAU)) * 1.35;
            self.props.push(Prop { id: 60_100 + n as u16, kind: PropKind::Lectern, pos: q.extend(c.y).xzy(), rot: rng.range(0.0, TAU), scale: 1.0, hp: 1, shake: 0.0 });
        }
    }
    /// Takes away houses that stand where somebody has built since. `taken` is asked for a place and how wide it is.
    pub fn make_way(&mut self, taken: &dyn Fn(Vec2, f32) -> bool) {
        let gone: Vec<(u16, Vec2)> = self.houses.iter().filter(|h| taken(h.at.xz(), h.reach)).map(|h| (h.id, h.at.xz())).collect();
        for (id, at) in gone {
            self.houses.retain(|h| h.id != id);
            self.props.retain(|p| p.id != id && p.id != id + 1);
            self.keep.retain(|k| k.0 != at);
        }
    }
    /// The house a place belongs to.
    pub fn house_at(&self, p: Vec2) -> Option<&House> { self.houses.iter().find(|h| h.near(p)) }
    /// Nothing grows and nobody builds here.
    pub fn housed(&self, p: Vec2) -> bool { self.houses.iter().any(|h| { if !h.near(p) { return false; } let (q, w) = (h.into(p), h.kind.half() + 0.45); if h.kind.round() { q.length() < w.x } else { q.x.abs() < w.x && q.y.abs() < w.y } }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_house_can_be_walked_into() {
        for kind in KINDS {
            let h = raise(kind, Biome::Bellgrove, vec3(3.0, 2.0, -4.0), 0.7, 99);
            assert!(h.bits.len() > 25 && h.desk.0 != Vec3::ZERO && h.chest.is_some(), "{kind:?}");
            // From the foot of the steps to the reading stand: a flood of small steps over what can be stood on.
            let start = vec2(match kind { Kind::Cottage => -0.6, Kind::SmeltHouse => 0.6, _ => 0.0 }, kind.half().y + 2.2);
            let key = |p: Vec2, y: f32| ((p.x * 5.0).round() as i32, (p.y * 5.0).round() as i32, (y * 3.0).round() as i32);
            let ground = h.at.y - 1.0;
            let stand = |p: Vec2, y: f32| h.floor(p, y + 0.62).map_or(ground, |f| f.max(ground));
            let (mut seen, mut todo) = (std::collections::HashSet::new(), vec![(start, ground)]);
            let mut best = (f32::MAX, f32::MAX);
            while let Some((l, y)) = todo.pop() {
                if !seen.insert(key(l, y)) || l.length() > 9.0 { continue; }
                let desk = vec2(l.distance(h.desk.0.xz()), (y - h.at.y - h.desk.0.y).abs());
                if desk.y < 0.5 { best.0 = best.0.min(desk.x); }
                if let Some((c, _)) = h.chest { if (y - h.at.y - c.y).abs() < 0.5 { best.1 = best.1.min(l.distance(c.xz())); } }
                for k in 0..8 {
                    let to = l + Vec2::from_angle(k as f32 * PI / 4.0) * 0.2;
                    let w = h.from(to);
                    let out = h.push(w, y, 0.30);
                    if out.distance(w) > 0.03 { continue; }
                    let f = stand(w, y);
                    if f < y - 1.2 || h.ceiling(w, f + 0.7).is_some_and(|c| c < f + 1.6) { continue; }
                    todo.push((to, f));
                }
            }
            println!("{kind:?}: {} bits, desk within {:.2}, chest within {:.2}, {} places", h.bits.len(), best.0, best.1, seen.len());
            assert!(best.0 < 0.9 && best.1 < 1.1, "{kind:?}: the way to the desk or the chest is shut: {best:?}");
        }
    }
    #[test]
    fn houses_find_room() {
        for b in BIOMES.into_iter().chain(RELICS).chain([Biome::Moorage, Biome::Bluehole]).chain(BIG) {
            let (mut n, mut least) = (0, 99);
            let tries = if b.big() { 2 } else { 8 };
            for s in 0..tries {
                let i = Island::new(1, 77 + s * 131, b, Vec2::ZERO);
                n += i.houses.len();
                least = least.min(i.houses.len());
                for h in &i.houses {
                    assert!(h.at.y > 0.8 && i.housed(h.at.xz()));
                    for q in &i.props { assert!(q.id == 0 || q.id >= 60_000 || q.pos.xz().distance(h.at.xz()) > h.reach, "{b:?}: {:?} in a {:?}", q.kind, h.kind); }
                }
            }
            println!("{b:?}: {:.1} houses, at least {least}", n as f32 / tries as f32);
        }
    }
}
