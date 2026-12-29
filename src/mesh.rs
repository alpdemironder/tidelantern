//! Every model in the game is built here in code.
use crate::util::Rng;
use crate::world::{APO, LEVEL_H, R};
use glam::*;
use std::f32::consts::{PI, TAU};

// Texture layers, same order as texgen.frag.
pub const COPPER: f32 = 0.0;
pub const CERAMIC: f32 = 1.0;
pub const WEAVE: f32 = 2.0;
pub const BASALT: f32 = 3.0;
pub const IRON: f32 = 4.0;
pub const GLASS: f32 = 5.0;
pub const HIDE: f32 = 6.0;
pub const LEAF: f32 = 7.0;
pub const SAIL: f32 = 8.0;
pub const MOSS: f32 = 9.0;
pub const GLOVE: f32 = 10.0;
pub const ROPE: f32 = 11.0;
pub const SAND: f32 = 13.0;
pub const SCALE: f32 = 14.0;
pub const BARK: f32 = 15.0;
pub const ROCK: f32 = 16.0;
/// Fur is last: shells use 17.0 to 17.9 to say how far out they are.
pub const FUR: f32 = 17.0;
/// Woven cloth, planed timber and limewash. They are near white, so any colour works on them.
pub const LINEN: f32 = 18.0;
pub const TIMBER: f32 = 19.0;
pub const PLASTER: f32 = 20.0;
pub const LAYERS: i32 = 21;
pub const STRIDE: usize = 14;

pub struct Mb {
    pub v: Vec<f32>,
    pub i: Vec<u32>,
    /// Fine detail, drawn only close to the player.
    pub extra: Vec<u32>,
    pub m: Mat4,
    pub mat: f32,
    pub emi: f32,
    pub sway: f32,
    pub col: Vec3,
    pub scale: f32,
    /// Axis along which timber grain runs, and where on the plank it was cut.
    pub(crate) grain: (usize, Vec2),
}
pub(crate) type P2 = (f32, f32);
impl Mb {
    pub fn new() -> Self {
        Mb { v: vec![], i: vec![], extra: vec![], m: Mat4::IDENTITY, mat: 0.0, emi: 0.0, sway: 0.0, col: Vec3::ONE, scale: 0.6, grain: (1, Vec2::ZERO) }
    }
    pub(crate) fn set(&mut self, mat: f32, col: Vec3) -> &mut Self {
        self.mat = mat;
        self.col = col;
        self.emi = 0.0;
        self.sway = 0.0;
        self
    }
    pub(crate) fn glow(&mut self, col: Vec3, e: f32) -> &mut Self {
        self.set(GLASS, col);
        self.emi = e;
        self
    }
    pub(crate) fn at(&mut self, m: Mat4, f: impl FnOnce(&mut Self)) {
        let old = self.m;
        self.m = old * m;
        f(self);
        self.m = old;
    }
    pub(crate) fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        let id = (self.v.len() / STRIDE) as u32;
        let q = self.m.transform_point3(p);
        let n = self.m.transform_vector3(n).normalize_or_zero();
        self.v.extend([q.x, q.y, q.z, n.x, n.y, n.z, uv.x, uv.y, self.mat, self.emi, self.sway, self.col.x, self.col.y, self.col.z]);
        id
    }
    pub(crate) fn uv(&self, p: Vec3, n: Vec3) -> Vec2 {
        let a = n.abs();
        if self.mat == TIMBER {
            // Along the plank wherever that shows; its ends show across it.
            let k = if a.y > a.x && a.y > a.z { 1 } else if a.x > a.z { 0 } else { 2 };
            let g = if self.grain.0 == k { (k + 1) % 3 } else { self.grain.0 };
            return vec2(p[3 - k - g], p[g]) * self.scale + self.grain.1;
        }
        self.scale * if a.y > a.x && a.y > a.z { p.xz() } else if a.x > a.z { vec2(p.z, p.y) } else { p.xy() }
    }
    /// Flat convex polygon.
    pub(crate) fn poly(&mut self, p: &[Vec3]) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let ids: Vec<u32> = p.iter().map(|q| { let uv = self.uv(*q, n); self.vert(*q, n, uv) }).collect();
        for k in 1..p.len() - 1 { self.i.extend([ids[0], ids[k], ids[k + 1]]); }
    }
    /// Box with chamfered edges.
    pub(crate) fn cube(&mut self, c: Vec3, h: Vec3, b: f32) {
        let cut = |k: Vec3| ((c + h * 1.7).dot(k).sin() * 437.58).fract().abs();
        self.grain = (if h.x > h.y && h.x > h.z { 0 } else if h.z > h.y { 2 } else { 1 }, vec2(cut(vec3(12.9, 78.2, 37.7)), cut(vec3(39.3, 11.1, 83.1))));
        let s = [1.0f32, -1.0];
        let pt = |sg: Vec3, ax: usize| {
            let mut v = sg * (h - Vec3::splat(b));
            v[ax] = sg[ax] * h[ax];
            c + v
        };
        let mid = c;
        let out = |m: &mut Self, mut p: Vec<Vec3>| {
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let ctr = p.iter().sum::<Vec3>() / p.len() as f32;
            if n.dot(ctr - mid) < 0.0 { p.reverse(); }
            m.poly(&p);
        };
        for ax in 0..3 {
            let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
            let mk = |a: f32, b: f32, c: f32| { let mut x = Vec3::ZERO; x[ax] = a; x[u] = b; x[v] = c; x };
            for d in s {
                out(self, vec![pt(mk(d, 1.0, 1.0), ax), pt(mk(d, -1.0, 1.0), ax), pt(mk(d, -1.0, -1.0), ax), pt(mk(d, 1.0, -1.0), ax)]);
                for e in s {
                    // Chamfer between faces u and v, running along ax.
                    let (a, b2) = (mk(1.0, d, e), mk(-1.0, d, e));
                    if b > 0.0 { out(self, vec![pt(a, u), pt(b2, u), pt(b2, v), pt(a, v)]); }
                }
            }
        }
        if b > 0.0 {
            for x in s { for y in s { for z in s {
                let g = vec3(x, y, z);
                out(self, vec![pt(g, 0), pt(g, 1), pt(g, 2)]);
            }}}
        }
        self.grain = (1, Vec2::ZERO);
    }
    /// Surface of revolution around y. Profile runs (radius, y) from bottom to top.
    pub(crate) fn lathe(&mut self, prof: &[P2], n: usize, flat: bool, rot: f32) {
        for w in prof.windows(2) {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            let sl = vec2(y1 - y0, r0 - r1).normalize_or_zero();
            for k in 0..n {
                let (a0, a1) = (rot + TAU * k as f32 / n as f32, rot + TAU * (k + 1) as f32 / n as f32);
                let p = |r: f32, y: f32, a: f32| vec3(r * a.cos(), y, r * a.sin());
                let q = [p(r0, y0, a0), p(r1, y1, a0), p(r1, y1, a1), p(r0, y0, a1)];
                let am = (a0 + a1) * 0.5;
                let nr = |a: f32| { let a = if flat { am } else { a }; vec3(sl.x * a.cos(), sl.y, sl.x * a.sin()) };
                let ns = [nr(a0), nr(a0), nr(a1), nr(a1)];
                let mut id = [0; 4];
                for j in 0..4 {
                    let uv = if flat || sl.x.abs() < 0.3 { self.uv(q[j], ns[j]) } else {
                        let rm = r0.max(r1);
                        let turns = (TAU * rm * self.scale).round().max(1.0);
                        vec2(if j < 2 { k } else { k + 1 } as f32 / n as f32 * turns, q[j].y * self.scale)
                    };
                    id[j] = self.vert(q[j], ns[j], uv);
                }
                self.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
            }
        }
    }
    pub(crate) fn ball(&mut self, c: Vec3, r: Vec3, n: usize) {
        let prof: Vec<P2> = (0..=n / 2).map(|k| { let a = -PI / 2.0 + PI * k as f32 / (n / 2) as f32; (a.cos(), a.sin()) }).collect();
        let s = self.scale;
        self.scale = s * r.max_element();
        self.at(Mat4::from_scale_rotation_translation(r, Quat::IDENTITY, c), |m| {
            for w in prof.windows(2) {
                for k in 0..n {
                    let (a0, a1) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
                    let id: Vec<u32> = [(w[0], a0), (w[1], a0), (w[1], a1), (w[0], a1)].iter().map(|((r, y), a)| {
                        let p = vec3(r * a.cos(), *y, r * a.sin());
                        m.vert(p, p, vec2(a / TAU * 4.0, y * 1.3) * m.scale.max(0.2))
                    }).collect();
                    m.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
                }
            }
        });
        self.scale = s;
    }
    /// Round tube through points with a radius at each.
    pub(crate) fn tube(&mut self, p: &[Vec3], r: &[f32], n: usize) {
        let mut rings: Vec<Vec<u32>> = vec![];
        let mut side = Vec3::X;
        let mut len = 0.0;
        for k in 0..p.len() {
            let t = (p[(k + 1).min(p.len() - 1)] - p[k.max(1) - 1]).normalize_or(Vec3::Y);
            side = if k == 0 { t.any_orthonormal_vector() } else { (side - t * side.dot(t)).normalize_or(t.any_orthonormal_vector()) };
            let up = t.cross(side);
            if k > 0 { len += p[k].distance(p[k - 1]); }
            let rad = r[k.min(r.len() - 1)];
            rings.push((0..=n).map(|j| {
                let a = TAU * j as f32 / n as f32;
                let d = side * a.cos() + up * a.sin();
                self.vert(p[k] + d * rad, d, vec2(j as f32 / n as f32 * (TAU * rad * self.scale).max(0.25), len * self.scale))
            }).collect());
        }
        for w in rings.windows(2) { for j in 0..n { self.i.extend([w[0][j], w[1][j], w[1][j + 1], w[0][j], w[1][j + 1], w[0][j + 1]]); } }
        for (k, up) in [(0, false), (p.len() - 1, true)] {
            let d = if up { p[k] - p[k - 1] } else { p[0] - p[1] }.normalize_or_zero();
            let rad = r[k.min(r.len() - 1)];
            if rad < 0.004 { continue; }
            let c = self.vert(p[k] + d * rad * 0.35, d, Vec2::ZERO);
            for j in 0..n { self.i.extend([c, rings[k][j], rings[k][j + 1]]); }
        }
    }
    pub(crate) fn rod(&mut self, a: Vec3, b: Vec3, r: f32) { self.tube(&[a, b], &[r], 8); }
    pub(crate) fn ring(&mut self, c: Vec3, big: f32, r: f32, n: usize, axis: Vec3) {
        let q = Quat::from_rotation_arc(Vec3::Y, axis);
        let p: Vec<Vec3> = (0..=n).map(|k| { let a = TAU * k as f32 / n as f32; c + q * vec3(a.cos(), 0.0, a.sin()) * big }).collect();
        self.tube(&p, &[r], 7);
    }
    /// Extruded polygon in xz with a bevelled top.
    pub(crate) fn slab(&mut self, p: &[Vec2], y0: f32, y1: f32, b: f32) {
        let c = p.iter().sum::<Vec2>() / p.len() as f32;
        let ins: Vec<Vec2> = p.iter().map(|q| *q + (c - *q).normalize() * b * 1.6).collect();
        let f = |q: Vec2, y: f32| vec3(q.x, y, q.y);
        let top: Vec<Vec3> = ins.iter().rev().map(|q| f(*q, y1)).collect();
        self.poly(&top);
        for k in 0..p.len() {
            let j = (k + 1) % p.len();
            self.poly(&[f(p[k], y1 - b), f(ins[k], y1), f(ins[j], y1), f(p[j], y1 - b)]);
            self.poly(&[f(p[k], y0), f(p[k], y1 - b), f(p[j], y1 - b), f(p[j], y0)]);
        }
    }
    /// A leaf blade that arches from its base.
    pub(crate) fn blade(&mut self, a: f32, len: f32, wide: f32, rise: f32, droop: f32) {
        let d = vec3(a.cos(), 0.0, a.sin());
        let s = vec3(-a.sin(), 0.0, a.cos());
        const N: usize = 7;
        let mut last: Option<[u32; 3]> = None;
        for k in 0..=N {
            let t = k as f32 / N as f32;
            let c = d * len * t + Vec3::Y * (rise * t - droop * t * t);
            let w = wide * (t * PI * 0.92 + 0.12).sin().max(0.02);
            let tan = (d * len + Vec3::Y * (rise - 2.0 * droop * t)).normalize();
            let n = s.cross(tan).normalize() * if s.cross(tan).y < 0.0 { -1.0 } else { 1.0 };
            self.sway = t * t;
            let fold = Vec3::Y * w * 0.35;
            let id = [self.vert(c - s * w + fold, (n + s * 0.4).normalize(), vec2(0.0, t)), self.vert(c, n, vec2(0.25, t)), self.vert(c + s * w + fold, (n - s * 0.4).normalize(), vec2(0.5, t))];
            if let Some(l) = last {
                for j in 0..2 { self.i.extend([l[j], id[j], id[j + 1], l[j], id[j + 1], l[j + 1]]); }
            }
            last = Some(id);
        }
        self.sway = 0.0;
    }
}
fn rot_y(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn corner(k: usize, r: f32) -> Vec2 { let a = TAU * k as f32 / 6.0; vec2(a.cos(), a.sin()) * r }

macro_rules! ids { ($($n:ident),*) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Id { $($n),* , Count }
    pub const ALL: &[Id] = &[$(Id::$n),*];
} }
ids!(Deck, Float, Struts, Ramp, Rail, Wall, Porthole, Canopy, Still, StillWater, Planter, Plant, Fruit, Lantern, HeartBase, HeartFrame, HeartTower, HeartLens,
    Copper, Shell, Kelp, Glass, Capsule, Ember, StackA, StackB, Ray, Launcher, Magnet, Lance, Mallet, Glove, RopeSeg, Pad,
    HalfWall, Arch, DoorFrame, DoorLeaf, Lattice, Ladder, Net, Dome, Roof, Plating, Hammock, Flare, Banner, SpinPost, SpinRotor, Nook, Locker,
    Puffcap, FanTree, RimeTree, FireVent, SaltSpire, Lampweed, AirVent, Clam, KelpTree, Wreck, Bubble,
    Cinderback, Hopper, Stiltback, Moth, Jelly, Eel, Plateback,
    BellTree, Spire, Column, RuinArch, RingRuin, Boulder, Vein, Reeds, GlassNode, Stone, CoralA, CoralB, Crab, Fish, Skimmer,
    Helm, Wheel, Mast, Yard, Cloth, Engine, Flywheel, Beacon, Tower, Rib, Skull, Berg, Trader, Jetty, Needle, Buoy, Giant, Hulk,
    Bench, Kiln, Galley, Crate, Hold, Mill, MillRotor, Condenser, Hothouse, Dredge, ArcLamp, Table, Fern, Bulwark, Window, Armour, Cutter, Glaive, Caster, Dart, Sled, Mirehorn, Sailback, Glowslug, Sandmaw, Needlejaw, Squid, Kitewing, Smoker, Sponge, SeaFan, Anemone, Vault, DiveBell,
    Steps, StoneWall, Picket, GateFrame, GateLeaf, Thatch, Steeple, Campfire, Bed, Garden, Chair, Shelf, LampPost, FlowerBed, Fountain, Statue, Post, Footing, Flame,
    Stool, Sofa, Desk, Bookcase, Wardrobe, Screen, Rug, Runner, Fireplace, Telescope, Vase, Candles, TeaSet, Globe, MusicBox, FishTank, WindChime, Painting, Clock, WallLamp, Trophy, WallShelf, Mirror, Ivy, PottedTree, Hedge, StoneLamp, Well, Sundial, Barrel, Signpost, Parasol, FlagPole, StringLights, Brazier, Bell, Woodpile,
    GlobeBall, MusicTop, ChimeTubes, ClockHand, BellBody, Flag,
    PitProp, Track, Cart, MineLamp, Winch, DrillRig, Smelter, CartLoad, Platform, Rope, DrillBit, Nugget, Shard, Pick, DrillGun, Keg, Chip,
    RWall, RBroken, RLow, RWindow, RDoorway, RQuoin, RPlinth, RFlag, RDisc, RStoop, RGable, RSlates, RThatch, RBeam, RTread, RWedge, RPew, RSails, RMillstone, RHull, RTimber, RPane, RLens, RDome, RHearth, RRubble, RIvy, RBellcote, RPapers, Lectern, Brick, FarSlates, FarThatch, Coffer, CofferLid,
    GateOld, GateNew, GateArcs, GateFilm, GatePearl, BaseStone, BaseBand,
    Slipway, Prow, SternLamp, BoatSkiff, BoatOar, BoatCutter, BoatSail, BoatLaunch, BoatPod, BoatScrew, BoatGlass, ShipDrifter, ShipBarge, ShipSingers, ShipRaider, ShipLure);

const WHITE: Vec3 = Vec3::ONE;
const PATINA: Vec3 = Vec3::new(0.85, 1.0, 1.0);
const AMBER: Vec3 = Vec3::new(1.0, 0.56, 0.20);

fn edge_frame(m: &mut Mb, h: f32) {
    m.set(COPPER, WHITE);
    let w = R * 0.5 - 0.05;
    for s in [-1.0, 1.0] {
        m.lathe_at(vec3(s * w, 0.0, 0.0), &[(0.075, 0.0), (0.075, 0.10), (0.045, 0.14), (0.045, h - 0.08), (0.07, h - 0.05), (0.07, h), (0.0, h + 0.05)], 8);
    }
}
impl Mb {
    fn lathe_at(&mut self, c: Vec3, prof: &[P2], n: usize) { self.at(Mat4::from_translation(c), |m| m.lathe(prof, n, false, 0.0)); }
}

/// Every model in `ALL` order, near-only detail last in the index list. Where threads exist they share the work.
pub fn models() -> Vec<Mb> {
    let one = |id: &Id| { let mut m = build(*id); m.i.extend_from_slice(&m.extra); m };
    #[cfg(target_arch = "wasm32")]
    return ALL.iter().map(one).collect();
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
        let next = AtomicUsize::new(0);
        let out: Mutex<Vec<(usize, Mb)>> = Mutex::new(vec![]);
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        std::thread::scope(|s| for _ in 0..cores {
            s.spawn(|| while let Some(id) = ALL.get(next.fetch_add(1, Ordering::Relaxed)).copied() {
                let m = one(&id);
                out.lock().unwrap().push((id as usize, m));
            });
        });
        let mut v = out.into_inner().unwrap();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|x| x.1).collect()
    }
}
pub fn build(id: Id) -> Mb {
    let mut b = Mb::new();
    let m = &mut b;
    let mut rng = Rng(id as u32 * 7919 + 17);
    match id {
        Id::Deck => {
            // Six glazed wedges set in a copper hexagon, with a round boss in the middle.
            m.set(COPPER, WHITE);
            m.lathe(&[(R - 0.10, -0.20), (R - 0.005, -0.16), (R - 0.005, -0.03), (R - 0.04, 0.0), (R - 0.12, 0.0), (R - 0.14, -0.04)], 6, true, 0.0);
            m.set(IRON, vec3(0.6, 0.7, 0.75));
            m.lathe(&[(0.0, -0.07), (R - 0.08, -0.07)], 6, true, 0.0);
            for k in 0..6 {
                let t = 0.86 + rng.f() * 0.2;
                m.set(CERAMIC, if k % 2 == 0 { vec3(1.0, 0.98, 0.92) } else { vec3(0.66, 0.90, 0.86) } * t);
                let (a, c) = (corner(k, 1.0), corner(k + 1, 1.0));
                let n = (a + c).normalize();
                let side = vec2(-n.y, n.x) * 0.018;
                let (i, o) = (0.27, R - 0.165);
                m.slab(&[a * i - -side + n * 0.01, a * o + side, c * o - side, c * i - side + n * 0.01], -0.10, -0.004, 0.014);
            }
            m.set(COPPER, WHITE);
            m.lathe(&[(0.235, -0.1), (0.235, -0.01), (0.215, 0.006), (0.13, 0.006), (0.11, -0.012), (0.0, -0.012)], 6, true, 0.0);
            for k in 0..6 { let c = corner(k, R - 0.075); m.ball(vec3(c.x, 0.002, c.y), vec3(0.028, 0.016, 0.028), 8); }
        }
        Id::Float => {
            m.set(IRON, vec3(0.8, 0.95, 1.0));
            m.lathe(&[(0.0, -0.95), (0.55, -0.90), (0.86, -0.68), (0.92, -0.45), (0.80, -0.25), (0.6, -0.16)], 18, false, 0.0);
            m.set(COPPER, PATINA);
            m.ring(vec3(0.0, -0.45, 0.0), 0.93, 0.05, 18, Vec3::Y);
        }
        Id::Struts => {
            // Holds a loft up on three curved arms.
            m.set(COPPER, WHITE);
            for k in [0, 2, 4] {
                let c = corner(k, R - 0.11);
                m.lathe_at(vec3(c.x, -LEVEL_H, c.y), &[(0.10, 0.0), (0.10, 0.06), (0.05, 0.14), (0.045, LEVEL_H - 0.25), (0.09, LEVEL_H - 0.18)], 8);
                let i = c * 0.45;
                m.tube(&[vec3(c.x, -0.95, c.y), vec3(c.x * 0.93, -0.55, c.y * 0.93), vec3(c.x * 0.75, -0.30, c.y * 0.75), vec3(i.x, -0.18, i.y)], &[0.035], 7);
            }
        }
        Id::Ramp => {
            // Runs along +x across the flats of one hexagon.
            const N: usize = 9;
            for k in 0..N {
                let f = (k as f32 + 0.5) / N as f32;
                m.set(CERAMIC, if k % 2 == 0 { vec3(1.0, 0.97, 0.9) } else { vec3(0.68, 0.9, 0.86) });
                m.cube(vec3((f * 2.0 - 1.0) * APO, f * LEVEL_H + 0.08, 0.0), vec3(APO / N as f32 + 0.03, 0.035, 0.50), 0.012);
                m.set(COPPER, WHITE);
                m.cube(vec3((f * 2.0 - 1.0) * APO - APO / N as f32, f * LEVEL_H + 0.075, 0.0), vec3(0.018, 0.045, 0.52), 0.006);
            }
            for s in [-1.0, 1.0] {
                m.set(COPPER, WHITE);
                m.tube(&[vec3(-APO, 0.05, s * 0.54), vec3(APO, LEVEL_H - 0.03, s * 0.54)], &[0.06], 8);
                m.tube(&[vec3(-APO, 0.92, s * 0.58), vec3(-APO * 0.5, 1.45, s * 0.60), vec3(APO, LEVEL_H + 0.92, s * 0.58)], &[0.028], 8);
                for f in [0.02, 0.35, 0.68, 0.98] {
                    let x = (f * 2.0 - 1.0) * APO;
                    m.rod(vec3(x, f * LEVEL_H, s * 0.55), vec3(x, f * LEVEL_H + 0.94, s * 0.58), 0.022);
                }
            }
        }
        // Edge pieces run along x and face z.
        Id::Rail => {
            edge_frame(m, 0.98);
            m.set(ROPE, WHITE);
            m.scale = 2.0;
            for y in [0.42, 0.82] {
                let p: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 8.0; vec3((t * 2.0 - 1.0) * 0.56, y - (t * PI).sin() * 0.09, 0.0) }).collect();
                m.tube(&p, &[0.022], 7);
            }
            m.glow(vec3(0.35, 1.0, 0.85), 1.2);
            m.ball(vec3(0.0, 0.70, 0.0), Vec3::splat(0.045), 10);
        }
        Id::Wall => {
            edge_frame(m, 2.35);
            m.set(WEAVE, WHITE);
            m.cube(vec3(0.0, 1.17, 0.0), vec3(0.53, 1.02, 0.025), 0.01);
            m.set(COPPER, WHITE);
            for y in [0.12, 1.55, 2.22] { m.cube(vec3(0.0, y, 0.0), vec3(0.55, 0.04, 0.05), 0.012); }
            // Crossed battens like a stretched hide.
            m.set(ROPE, WHITE);
            m.scale = 2.0;
            for s in [-1.0, 1.0] { m.tube(&[vec3(-0.5 * s, 0.2, 0.035), vec3(0.5 * s, 1.48, 0.035)], &[0.016], 6); m.tube(&[vec3(-0.5 * s, 0.2, -0.035), vec3(0.5 * s, 1.48, -0.035)], &[0.016], 6); }
        }
        Id::Porthole => {
            edge_frame(m, 2.35);
            let c = vec3(0.0, 1.42, 0.0);
            // Panel with a round hole.
            for side in [1.0f32, -1.0] {
                m.set(CERAMIC, vec3(0.62, 0.86, 0.84));
                let rim = |a: f32| { let d = vec2(a.cos(), a.sin()); let k = (0.54 / d.x.abs().max(1e-3)).min(if d.y > 0.0 { 0.85 } else { 1.34 } / d.y.abs().max(1e-3)); c.xy() + d * k };
                let n = 32;
                for k in 0..n {
                    let (a0, a1) = (TAU * k as f32 / n as f32 + PI / 4.0, TAU * (k + 1) as f32 / n as f32 + PI / 4.0);
                    let i = |a: f32| c.xy() + vec2(a.cos(), a.sin()) * 0.40;
                    let mut p = vec![i(a0).extend(0.03 * side), rim(a0).extend(0.03 * side), rim(a1).extend(0.03 * side), i(a1).extend(0.03 * side)];
                    if side < 0.0 { p.reverse(); }
                    m.poly(&p);
                }
            }
            m.set(COPPER, WHITE);
            m.ring(c, 0.40, 0.055, 28, Vec3::Z);
            m.rod(c - Vec3::X * 0.4, c + Vec3::X * 0.4, 0.018);
            m.rod(c - Vec3::Y * 0.4, c + Vec3::Y * 0.4, 0.018);
            for y in [0.08, 2.28] { m.cube(vec3(0.0, y, 0.0), vec3(0.55, 0.04, 0.05), 0.012); }
        }
        Id::Canopy => {
            // Six drooping petals of coral sailcloth.
            for k in 0..6 {
                let (a, c) = (corner(k, 1.0), corner(k + 1, 1.0));
                m.set(SAIL, if k % 2 == 0 { WHITE } else { vec3(0.80, 0.95, 1.05) });
                let at = |u: f32, t: f32| { let d = a.lerp(c, u) * (0.10 + t * (R + 0.10)); vec3(d.x, 2.95 - 0.62 * t - 0.22 * (t * PI).sin() - 0.10 * (u * PI).sin() * t, d.y) };
                const N: usize = 6;
                for i in 0..N { for j in 0..N {
                    let (u0, u1, t0, t1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32, j as f32 / N as f32, (j + 1) as f32 / N as f32);
                    let q = [at(u0, t0), at(u0, t1), at(u1, t1), at(u1, t0)];
                    let mut id = [0; 4];
                    for (z, (u, t)) in [(u0, t0), (u0, t1), (u1, t1), (u1, t0)].iter().enumerate() {
                        let n = (at(*u, t + 0.02) - at(*u, *t)).cross(at(u + 0.02, *t) - at(*u, *t));
                        id[z] = m.vert(q[z], if n.y < 0.0 { -n } else { n }, vec2(*u, t * 1.2));
                    }
                    m.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
                }}
                m.set(COPPER, WHITE);
                m.tube(&[at(0.0, 0.0), at(0.0, 0.3), at(0.0, 0.6), at(0.0, 1.0)], &[0.022], 6);
                let e = at(0.0, 1.0);
                m.glow(AMBER, 2.0);
                m.ball(e - Vec3::Y * 0.09, Vec3::splat(0.04), 8);
            }
            m.set(COPPER, WHITE);
            for k in [1, 3, 5] { let c = corner(k, R - 0.11); m.lathe_at(vec3(c.x, 0.0, c.y), &[(0.07, 0.0), (0.07, 0.05), (0.032, 0.1), (0.032, 2.42)], 8); }
            m.lathe_at(vec3(0.0, 2.9, 0.0), &[(0.16, 0.0), (0.13, 0.06), (0.03, 0.10), (0.05, 0.2), (0.0, 0.32)], 10);
        }
        Id::Still => {
            m.set(COPPER, WHITE);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; m.tube(&[vec3(a.cos() * 0.40, 0.0, a.sin() * 0.40), vec3(a.cos() * 0.30, 0.28, a.sin() * 0.30), vec3(a.cos() * 0.34, 0.5, a.sin() * 0.34)], &[0.03], 7); }
            m.lathe(&[(0.0, 0.40), (0.20, 0.42), (0.36, 0.55), (0.40, 0.74), (0.43, 0.76), (0.43, 0.80), (0.38, 0.80)], 20, false, 0.0);
            m.lathe(&[(0.10, 1.22), (0.12, 1.28), (0.05, 1.36), (0.04, 1.46)], 14, false, 0.0);
            // Glass ribs over the bowl.
            for k in 0..6 { let a = TAU * k as f32 / 6.0; let p: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0 * 1.35; vec3(a.cos() * 0.40 * t.cos(), 0.80 + 0.46 * t.sin(), a.sin() * 0.40 * t.cos()) }).collect(); m.tube(&p, &[0.012], 5); }
            // Coil down to a ceramic jar.
            let p: Vec<Vec3> = (0..=40).map(|j| { let t = j as f32 / 40.0; let a = t * TAU * 3.0; let e = smooth(0.0, 0.3, t); vec3(0.62 * e + a.cos() * 0.09 * e, 1.46 - t * 1.0, a.sin() * 0.09 * e) }).collect();
            m.tube(&p, &[0.018], 6);
            m.set(CERAMIC, vec3(0.6, 0.86, 0.86));
            m.lathe_at(vec3(0.66, 0.0, 0.0), &[(0.0, 0.0), (0.12, 0.0), (0.17, 0.12), (0.15, 0.28), (0.08, 0.36), (0.10, 0.42), (0.07, 0.42)], 14);
            m.glow(AMBER, 4.0);
            m.ball(vec3(0.0, 0.26, 0.0), vec3(0.10, 0.07, 0.10), 10);
        }
        Id::StillWater => {
            m.glow(vec3(0.25, 0.85, 0.95), 0.35);
            m.lathe(&[(0.40, 0.0), (0.0, 0.0)], 20, false, 0.0);
        }
        Id::Planter => {
            m.set(CERAMIC, vec3(1.0, 0.78, 0.66));
            m.lathe(&[(0.0, 0.0), (0.30, 0.0), (0.34, 0.05), (0.44, 0.34), (0.47, 0.50), (0.44, 0.52), (0.40, 0.44)], 8, true, 0.0);
            m.set(COPPER, WHITE);
            m.ring(vec3(0.0, 0.38, 0.0), 0.44, 0.022, 24, Vec3::Y);
            m.set(MOSS, WHITE);
            m.lathe(&[(0.42, 0.42), (0.2, 0.46), (0.0, 0.48)], 12, false, 0.0);
        }
        Id::Plant => {
            m.set(LEAF, WHITE);
            for k in 0..9 { let a = k as f32 * 2.4; m.blade(a, 0.50 + 0.12 * (k % 3) as f32, 0.10, 0.70 - 0.05 * k as f32, 0.45); }
            m.sway = 0.3;
            m.tube(&[Vec3::ZERO, vec3(0.02, 0.35, 0.0), vec3(-0.02, 0.8, 0.03)], &[0.03, 0.02, 0.012], 6);
        }
        Id::Fruit => {
            m.glow(vec3(1.0, 0.45, 0.42), 1.8);
            for (x, y, z) in [(0.16, 0.42, 0.05), (-0.13, 0.52, 0.12), (0.02, 0.74, -0.08), (-0.08, 0.36, -0.17)] { m.sway = 0.3; m.ball(vec3(x, y, z), vec3(0.07, 0.085, 0.07), 12); }
        }
        Id::Lantern => {
            m.set(IRON, vec3(0.7, 0.8, 0.85));
            m.lathe(&[(0.0, 0.0), (0.16, 0.0), (0.16, 0.04), (0.06, 0.10), (0.035, 0.2), (0.03, 1.7)], 10, false, 0.0);
            let p: Vec<Vec3> = (0..=10).map(|k| { let a = PI * k as f32 / 10.0; vec3(0.18 - a.cos() * 0.18, 1.7 + a.sin() * 0.30, 0.0) }).collect();
            m.tube(&p, &[0.028], 7);
            m.set(COPPER, WHITE);
            m.lathe_at(vec3(0.36, 1.56, 0.0), &[(0.12, 0.0), (0.09, 0.05), (0.03, 0.08), (0.02, 0.15)], 10);
            m.lathe_at(vec3(0.36, 1.20, 0.0), &[(0.0, -0.05), (0.06, 0.0), (0.11, 0.03), (0.09, 0.05)], 10);
            for k in 0..4 { let a = TAU * k as f32 / 4.0 + 0.4; let c = vec3(0.36, 1.40, 0.0); m.tube(&[c + vec3(a.cos() * 0.09, -0.17, a.sin() * 0.09), c + vec3(a.cos() * 0.165, 0.0, a.sin() * 0.165), c + vec3(a.cos() * 0.10, 0.17, a.sin() * 0.10)], &[0.010], 5); }
            m.glow(AMBER, 7.0);
            m.ball(vec3(0.36, 1.40, 0.0), Vec3::splat(0.125), 16);
        }
        Id::HeartBase => {
            m.set(CERAMIC, vec3(0.95, 0.92, 0.86));
            m.lathe(&[(0.56, 0.0), (0.56, 0.10), (0.48, 0.16), (0.42, 0.62), (0.48, 0.70), (0.48, 0.78), (0.0, 0.78)], 12, true, 0.0);
            m.set(COPPER, WHITE);
            m.ring(vec3(0.0, 0.14, 0.0), 0.54, 0.035, 24, Vec3::Y);
            m.ring(vec3(0.0, 0.74, 0.0), 0.50, 0.035, 24, Vec3::Y);
            for k in 0..6 { let c = corner(k, 0.44); m.ball(vec3(c.x, 0.42, c.y), vec3(0.05, 0.05, 0.05), 8); }
        }
        Id::HeartFrame => {
            m.set(COPPER, WHITE);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; m.tube(&[vec3(a.cos() * 0.34, 0.76, a.sin() * 0.34), vec3(a.cos() * 0.30, 1.2, a.sin() * 0.30), vec3(a.cos() * 0.12, 1.55, a.sin() * 0.12)], &[0.035, 0.03, 0.02], 7); }
            m.lathe(&[(0.16, 1.52), (0.12, 1.60), (0.0, 1.70)], 10, false, 0.0);
        }
        Id::HeartTower => {
            // Twisted lattice.
            m.set(COPPER, WHITE);
            for s in [-1.0f32, 1.0] { for k in 0..6 {
                let p: Vec<Vec3> = (0..=14).map(|j| { let t = j as f32 / 14.0; let a = TAU * k as f32 / 6.0 + s * t * 1.7; let r = 0.42 - 0.16 * t + 0.10 * (t * 2.0 - 1.0).powi(4); vec3(a.cos() * r, 0.76 + t * 3.0, a.sin() * r) }).collect();
                m.tube(&p, &[0.022], 6);
            }}
            for y in [1.7, 2.7] { m.ring(vec3(0.0, y, 0.0), 0.33 - (y - 1.7) * 0.04, 0.026, 20, Vec3::Y); }
            m.set(CERAMIC, vec3(0.66, 0.90, 0.86));
            m.lathe(&[(0.20, 3.70), (0.46, 3.80), (0.46, 3.88), (0.0, 3.88)], 12, true, 0.0);
        }
        Id::HeartLens => {
            m.set(COPPER, WHITE);
            for k in 0..6 { let c = corner(k, 0.38); m.rod(vec3(c.x, 3.86, c.y), vec3(c.x, 4.75, c.y), 0.022); }
            m.lathe(&[(0.50, 4.74), (0.46, 4.80), (0.20, 5.05), (0.05, 5.10), (0.07, 5.2), (0.0, 5.45)], 12, false, 0.0);
            m.set(GLASS, vec3(0.7, 0.95, 1.0));
            for k in 0..5 { m.ring(vec3(0.0, 4.02 + k as f32 * 0.14, 0.0), 0.30 + 0.04 * (1.0 - (k as f32 - 2.0).abs() * 0.5), 0.028, 20, Vec3::Y); }
        }
        Id::Copper => {
            m.set(COPPER, WHITE);
            m.at(mv(0.0, 0.02, 0.0) * Mat4::from_rotation_z(0.12), |m| m.cube(Vec3::ZERO, vec3(0.42, 0.025, 0.28), 0.01));
            m.at(mv(0.1, 0.10, 0.05) * rot_y(0.7) * Mat4::from_rotation_x(-0.2), |m| m.cube(Vec3::ZERO, vec3(0.30, 0.02, 0.22), 0.01));
            m.tube(&[vec3(-0.5, 0.10, -0.1), vec3(0.1, 0.20, -0.05), vec3(0.32, 0.22, 0.05), vec3(0.38, 0.46, 0.08)], &[0.06], 10);
            m.set(ROPE, WHITE);
            m.ring(vec3(-0.15, 0.12, -0.05), 0.2, 0.025, 12, vec3(1.0, 0.2, 0.1).normalize());
        }
        Id::Shell => {
            // Stacked glazed roof scales in a rope sling.
            for k in 0..5 {
                m.set(CERAMIC, if k % 2 == 0 { vec3(1.0, 0.96, 0.88) } else { vec3(0.6, 0.88, 0.84) });
                m.at(mv(0.03 * k as f32, 0.02 + 0.07 * k as f32, 0.02 * (k % 2) as f32) * rot_y(0.5 * k as f32) * Mat4::from_rotation_x(0.08), |m| {
                    let p: Vec<Vec2> = (0..5).map(|j| { let a = TAU * j as f32 / 5.0; vec2(a.cos() * 0.40, a.sin() * 0.32) }).collect();
                    m.slab(&p, 0.0, 0.055, 0.015);
                });
            }
            m.set(ROPE, WHITE);
            m.ring(vec3(0.05, 0.18, 0.0), 0.27, 0.022, 14, vec3(0.3, 0.1, 1.0).normalize());
        }
        Id::Kelp => {
            m.set(LEAF, vec3(1.0, 0.85, 0.55));
            for k in 0..10 { m.blade(k as f32 * 2.4, 0.55 + 0.2 * rng.f(), 0.085, 0.24, 0.30); }
            m.glow(vec3(0.55, 1.0, 0.45), 0.9);
            for k in 0..5 { let a = k as f32 * 1.9; m.ball(vec3(a.cos() * 0.2, 0.09, a.sin() * 0.2), Vec3::splat(0.055), 8); }
        }
        Id::Glass => {
            for (x, z, r, c) in [(-0.16, 0.0, 0.20, vec3(0.35, 0.85, 0.80)), (0.18, 0.12, 0.16, vec3(0.55, 0.75, 1.0)), (0.12, -0.2, 0.13, vec3(0.95, 0.70, 0.55))] {
                m.glow(c * 0.8, 0.25);
                m.ball(vec3(x, 0.08, z), Vec3::splat(r), 16);
                m.set(ROPE, WHITE);
                m.ring(vec3(x, 0.08, z), r * 1.02, 0.012, 16, Vec3::Y);
                m.ring(vec3(x, 0.08, z), r * 1.02, 0.012, 16, Vec3::X);
                m.ring(vec3(x, 0.08, z), r * 1.02, 0.012, 16, Vec3::Z);
            }
        }
        Id::Capsule => {
            // An egg of white glaze with a glowing seam.
            m.at(Mat4::from_rotation_z(1.25) * mv(0.1, -0.05, 0.0), |m| {
                m.set(CERAMIC, vec3(1.0, 0.98, 0.94));
                m.lathe(&[(0.0, -0.52), (0.16, -0.48), (0.28, -0.32), (0.32, -0.05)], 18, false, 0.0);
                m.lathe(&[(0.32, 0.05), (0.29, 0.25), (0.20, 0.45), (0.08, 0.56), (0.0, 0.58)], 18, false, 0.0);
                m.glow(vec3(0.35, 1.0, 0.85), 3.0);
                m.lathe(&[(0.30, -0.05), (0.30, 0.05)], 18, false, 0.0);
                m.set(COPPER, WHITE);
                m.ring(vec3(0.0, -0.07, 0.0), 0.325, 0.025, 20, Vec3::Y);
                m.ring(vec3(0.0, 0.07, 0.0), 0.325, 0.025, 20, Vec3::Y);
                m.ring(vec3(0.0, 0.62, 0.0), 0.07, 0.018, 12, Vec3::X);
            });
        }
        Id::Ember => {
            for k in 0..6 {
                let a = k as f32 * 1.1;
                let l = 0.28 + 0.26 * rng.f();
                m.glow(vec3(1.0, 0.42, 0.16), 3.0);
                m.at(rot_y(a) * Mat4::from_rotation_z(0.25 + 0.5 * rng.f()), |m| m.lathe(&[(0.03, 0.0), (0.075, l * 0.6), (0.0, l)], 5, true, a));
            }
        }
        Id::StackA | Id::StackB => {
            // Clustered basalt columns, tallest near the middle.
            let tall = if id == Id::StackA { 11.0 } else { 7.0 };
            for q in -4i32..=4 { for r in -4i32..=4 {
                let c = vec2(1.5 * 0.62 * q as f32, 1.732 * 0.62 * (r as f32 + q as f32 * 0.5));
                let d = c.length();
                if d > 3.9 + rng.f() * 0.5 { continue; }
                let h = (tall * (1.0 - d / 4.6).powf(1.3) * (0.6 + 0.6 * rng.f()) + 0.4).max(0.5);
                let t = 0.75 + 0.4 * rng.f();
                m.scale = 0.35;
                m.set(BASALT, Vec3::splat(t));
                m.at(mv(c.x, 0.0, c.y), |m| {
                    m.lathe(&[(0.63, -2.0), (0.62, h - 0.06), (0.55, h)], 6, true, 0.0);
                    m.set(if h > 1.4 && rng.f() < 0.7 { MOSS } else { BASALT }, WHITE);
                    m.lathe(&[(0.55, h), (0.0, h + 0.03)], 6, true, 0.0);
                    if h > 1.4 {
                        m.set(LEAF, vec3(0.8, 1.0, 0.8));
                        for k in 0..3 { let a = rng.f() * TAU; let l = 0.4 + 0.5 * rng.f(); m.at(mv(a.cos() * 0.3, h, a.sin() * 0.3), |m| m.blade(a + k as f32, l, 0.05, 0.6, 0.55 + 0.6 * l)); }
                    }
                });
            }}
        }
        // Held tools point towards -z.
        Id::Launcher => {
            m.at(Mat4::from_rotation_x(-PI / 2.0), |m| {
                m.set(COPPER, WHITE);
                m.lathe(&[(0.0, -0.22), (0.045, -0.22), (0.055, -0.12), (0.038, -0.08), (0.036, 0.16), (0.05, 0.18), (0.06, 0.26), (0.05, 0.27), (0.044, 0.2)], 16, false, 0.0);
                m.glow(vec3(0.35, 1.0, 0.85), 1.6);
                m.lathe(&[(0.0385, 0.02), (0.041, 0.03), (0.041, 0.07), (0.0385, 0.08)], 16, false, 0.0);
            });
            m.set(IRON, vec3(0.8, 0.9, 0.95));
            m.scale = 2.0;
            m.at(mv(0.0, 0.075, 0.06) * Mat4::from_rotation_z(PI / 2.0), |m| m.lathe(&[(0.0, -0.035), (0.062, -0.035), (0.062, -0.028), (0.03, -0.024), (0.03, 0.024), (0.062, 0.028), (0.062, 0.035), (0.0, 0.035)], 18, false, 0.0));
            m.set(ROPE, WHITE);
            m.scale = 8.0;
            m.at(mv(0.0, 0.075, 0.06) * Mat4::from_rotation_z(PI / 2.0), |m| m.lathe(&[(0.048, -0.024), (0.05, 0.0), (0.048, 0.024)], 18, false, 0.0));
            m.set(CERAMIC, vec3(0.62, 0.86, 0.84));
            m.scale = 2.0;
            m.tube(&[vec3(0.0, -0.03, 0.08), vec3(0.0, -0.10, 0.115), vec3(0.0, -0.17, 0.13)], &[0.026, 0.028, 0.032], 10);
        }
        Id::Magnet => {
            // Three-pronged horseshoe claw, origin at the rope end.
            m.set(IRON, vec3(0.8, 0.9, 0.95));
            m.scale = 2.0;
            m.at(Mat4::from_rotation_x(-PI / 2.0), |m| m.lathe(&[(0.0, -0.03), (0.05, 0.0), (0.07, 0.06), (0.05, 0.10), (0.0, 0.11)], 12, false, 0.0));
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0;
                let d = vec3(a.cos(), a.sin(), 0.0);
                m.set(COPPER, WHITE);
                m.tube(&[d * 0.03 - Vec3::Z * 0.06, d * 0.12 - Vec3::Z * 0.10, d * 0.135 - Vec3::Z * 0.20], &[0.02, 0.024, 0.024], 7);
                m.glow(vec3(0.35, 1.0, 0.85), 2.5);
                m.tube(&[d * 0.135 - Vec3::Z * 0.20, d * 0.125 - Vec3::Z * 0.25], &[0.026, 0.02], 7);
            }
        }
        Id::Lance => {
            m.scale = 2.0;
            m.set(IRON, vec3(0.75, 0.85, 0.9));
            m.rod(vec3(0.0, 0.0, 0.45), vec3(0.0, 0.0, -0.85), 0.017);
            m.set(ROPE, vec3(1.0, 0.75, 0.6));
            m.scale = 8.0;
            m.rod(vec3(0.0, 0.0, 0.16), vec3(0.0, 0.0, -0.16), 0.022);
            m.scale = 2.0;
            m.set(COPPER, WHITE);
            m.at(Mat4::from_rotation_x(-PI / 2.0), |m| m.lathe(&[(0.018, 0.78), (0.045, 0.83), (0.03, 0.88), (0.05, 0.93), (0.02, 0.95)], 10, false, 0.0));
            for k in 0..3 { let a = TAU * k as f32 / 3.0 + 0.5; let d = vec3(a.cos(), a.sin(), 0.0); m.tube(&[d * 0.03 - Vec3::Z * 0.90, d * 0.085 - Vec3::Z * 0.99, d * 0.03 - Vec3::Z * 1.14], &[0.012, 0.012, 0.004], 6); }
            m.glow(AMBER, 3.5);
            m.at(Mat4::from_rotation_x(-PI / 2.0), |m| m.lathe(&[(0.0, 0.93), (0.034, 1.0), (0.022, 1.12), (0.0, 1.32)], 6, true, 0.0));
        }
        Id::Mallet => {
            // Tuning-fork wrench: two humming prongs on a ceramic grip.
            m.scale = 2.0;
            m.set(CERAMIC, vec3(1.0, 0.95, 0.86));
            m.tube(&[vec3(0.0, -0.16, 0.0), vec3(0.0, 0.0, 0.0), vec3(0.0, 0.14, 0.0)], &[0.026, 0.021, 0.024], 10);
            m.set(COPPER, WHITE);
            m.lathe(&[(0.024, 0.13), (0.04, 0.15), (0.04, 0.18), (0.022, 0.20), (0.02, 0.25)], 12, false, 0.0);
            for s in [-1.0, 1.0] { m.tube(&[vec3(0.0, 0.24, 0.0), vec3(s * 0.055, 0.27, 0.0), vec3(s * 0.075, 0.33, 0.0), vec3(s * 0.07, 0.50, 0.0)], &[0.018, 0.02, 0.02, 0.016], 8); }
            m.glow(vec3(0.35, 1.0, 0.85), 2.2);
            m.rod(vec3(-0.066, 0.44, 0.0), vec3(0.066, 0.44, 0.0), 0.007);
            m.ball(vec3(0.0, 0.44, 0.0), Vec3::splat(0.022), 10);
        }
        Id::Glove => {
            // Right glove gripping a bar that runs along z through the origin; forearm heads back and down.
            m.scale = 2.5;
            m.set(GLOVE, WHITE);
            m.ball(vec3(0.045, -0.015, 0.02), vec3(0.035, 0.05, 0.055), 14);
            for k in 0..4 {
                let z = -0.040 + 0.027 * k as f32;
                m.tube(&[vec3(0.055, 0.012, z), vec3(0.036, 0.043, z), vec3(-0.004, 0.046, z), vec3(-0.036, 0.022, z), vec3(-0.034, -0.012, z)], &[0.0165, 0.0165, 0.0155, 0.0145, 0.012], 8);
            }
            m.tube(&[vec3(0.050, -0.03, 0.03), vec3(0.018, -0.045, -0.005), vec3(-0.012, -0.040, -0.035)], &[0.02, 0.018, 0.014], 8);
            m.tube(&[vec3(0.050, -0.03, 0.05), vec3(0.075, -0.09, 0.14), vec3(0.12, -0.2, 0.34), vec3(0.17, -0.32, 0.60)], &[0.040, 0.046, 0.060, 0.070], 12);
            m.set(COPPER, WHITE);
            m.ring(vec3(0.077, -0.095, 0.15), 0.050, 0.009, 18, vec3(0.25, -0.5, 0.83).normalize());
            m.set(SAIL, vec3(0.75, 0.95, 1.1));
            m.tube(&[vec3(0.085, -0.115, 0.18), vec3(0.12, -0.2, 0.34), vec3(0.18, -0.34, 0.64)], &[0.060, 0.074, 0.09], 12);
        }
        Id::RopeSeg => {
            m.set(ROPE, WHITE);
            m.scale = 1.0;
            m.tube(&[Vec3::ZERO, -Vec3::Z], &[1.0], 6);
        }
        Id::Pad => {
            m.set(LEAF, vec3(0.45, 0.95, 0.85));
            const N: u32 = 14;
            let c = m.vert(Vec3::ZERO, Vec3::Y, vec2(0.25, 0.5));
            for ring in 1..=2 { for k in 0..=N {
                let a = 0.22 + (TAU - 0.44) * k as f32 / N as f32;
                m.emi = if ring == 2 { 0.55 } else { 0.0 };
                let r = if ring == 1 { 0.36 } else { 0.42 };
                m.vert(vec3(a.cos() * r, if ring == 1 { 0.005 } else { 0.055 }, a.sin() * r), vec3(-a.cos() * 0.2 * (ring - 1) as f32, 1.0, -a.sin() * 0.2 * (ring - 1) as f32), vec2(0.25 + a.cos() * 0.25, 0.5 + a.sin() * 0.5));
            }}
            for k in 0..N { let (a, b) = (c + 1 + k, c + 2 + N + k); m.i.extend([c, a, a + 1, a, b, b + 1, a, b + 1, a + 1]); }
            m.glow(vec3(0.55, 1.0, 0.85), 1.6);
            m.ball(vec3(0.05, 0.10, 0.0), vec3(0.05, 0.08, 0.05), 6);
        }
        Id::HalfWall => {
            edge_frame(m, 1.18);
            m.set(CERAMIC, vec3(0.92, 0.95, 0.90));
            for x in [-0.27, 0.27] { m.cube(vec3(x, 0.56, 0.0), vec3(0.245, 0.42, 0.04), 0.02); }
            m.set(COPPER, WHITE);
            for y in [0.09, 1.04] { m.cube(vec3(0.0, y, 0.0), vec3(0.56, 0.04, 0.07), 0.012); }
        }
        Id::Arch => {
            edge_frame(m, 2.35);
            m.set(CERAMIC, vec3(0.92, 0.95, 0.90));
            const K: usize = 9;
            for k in 0..K {
                let a = PI * (k as f32 + 0.5) / K as f32;
                m.at(mv(a.cos() * 0.46, 1.62 + a.sin() * 0.52, 0.0) * Mat4::from_rotation_z(a - PI / 2.0), |m| m.cube(Vec3::ZERO, vec3(0.095, 0.10, 0.07), 0.015));
            }
            m.set(COPPER, WHITE);
            m.cube(vec3(0.0, 2.30, 0.0), vec3(0.55, 0.05, 0.05), 0.012);
            m.glow(AMBER, 2.0);
            m.ball(vec3(0.0, 1.98, 0.0), vec3(0.045, 0.06, 0.045), 8);
        }
        Id::DoorFrame => {
            edge_frame(m, 2.35);
            m.set(COPPER, WHITE);
            m.cube(vec3(0.0, 2.22, 0.0), vec3(0.55, 0.09, 0.05), 0.012);
            m.cube(vec3(0.0, 0.02, 0.0), vec3(0.55, 0.02, 0.07), 0.008);
        }
        Id::DoorLeaf => {
            // Hinge on the origin, leaf runs along +x.
            m.set(WEAVE, vec3(0.85, 1.0, 1.05));
            m.cube(vec3(0.52, 1.08, 0.0), vec3(0.47, 0.98, 0.018), 0.008);
            m.set(COPPER, WHITE);
            for y in [0.12, 1.08, 2.04] { m.cube(vec3(0.52, y, 0.0), vec3(0.50, 0.045, 0.032), 0.01); }
            for x in [0.05, 0.99] { m.cube(vec3(x, 1.08, 0.0), vec3(0.035, 1.0, 0.03), 0.01); }
            m.ring(vec3(0.90, 1.0, 0.05), 0.055, 0.012, 14, Vec3::Z);
            m.ring(vec3(0.90, 1.0, -0.05), 0.055, 0.012, 14, Vec3::Z);
        }
        Id::Lattice => {
            edge_frame(m, 2.35);
            m.set(COPPER, WHITE);
            for y in [0.08, 2.28] { m.cube(vec3(0.0, y, 0.0), vec3(0.55, 0.04, 0.05), 0.012); }
            // Leaded hexagons, some panes tinted.
            for r in 0..6 { for q in 0..4 {
                let c = vec3(-0.42 + q as f32 * 0.28 + if r % 2 == 1 { 0.14 } else { 0.0 }, 0.30 + r as f32 * 0.35, 0.0);
                if c.x > 0.5 { continue; }
                m.set(COPPER, WHITE);
                let p: Vec<Vec3> = (0..=6).map(|k| { let a = PI / 2.0 + TAU * k as f32 / 6.0; c + vec3(a.cos() * 0.155, a.sin() * 0.22, 0.0) }).map(|v| vec3(v.x.clamp(-0.55, 0.55), v.y, 0.0)).collect();
                m.tube(&p, &[0.011], 5);
                if rng.f() < 0.42 {
                    m.glow([vec3(0.25, 0.8, 0.75), vec3(0.9, 0.5, 0.3), vec3(0.5, 0.55, 0.95)][rng.idx(3)], 0.35);
                    m.poly(&p[..6]);
                }
            }}
        }
        Id::Ladder => {
            m.set(COPPER, WHITE);
            for s in [-1.0, 1.0] { m.tube(&[vec3(s * 0.24, 0.0, 0.0), vec3(s * 0.24, LEVEL_H + 0.05, 0.0), vec3(s * 0.24, LEVEL_H + 0.75, 0.0), vec3(s * 0.24, LEVEL_H + 0.85, 0.14)], &[0.032], 8); }
            m.set(ROPE, WHITE);
            m.scale = 4.0;
            for k in 0..9 { let y = 0.22 + k as f32 * 0.30; m.rod(vec3(-0.24, y, 0.0), vec3(0.24, y, 0.0), 0.026); }
        }
        Id::Net => {
            // Hangs outward along +z just under the surface.
            m.set(COPPER, WHITE);
            for s in [-1.0, 1.0] { m.tube(&[vec3(s * 0.52, -0.04, 0.0), vec3(s * 0.62, -0.12, 0.6), vec3(s * 0.66, -0.34, 1.25)], &[0.03, 0.026, 0.022], 7); }
            m.rod(vec3(-0.66, -0.34, 1.25), vec3(0.66, -0.34, 1.25), 0.024);
            m.set(ROPE, WHITE);
            m.scale = 3.0;
            let at = |u: f32, v: f32| vec3((u * 2.0 - 1.0) * (0.54 + 0.10 * v), -0.05 - 0.29 * v - (v * PI).sin() * 0.42 * (u * PI).sin(), v * 1.25);
            for k in 0..=7 { let f = k as f32 / 7.0; m.tube(&(0..=8).map(|j| at(f, j as f32 / 8.0)).collect::<Vec<_>>(), &[0.010], 5); m.tube(&(0..=8).map(|j| at(j as f32 / 8.0, f)).collect::<Vec<_>>(), &[0.010], 5); }
            m.glow(vec3(0.35, 1.0, 0.85), 1.4);
            for s in [-1.0, 0.0, 1.0] { m.ball(vec3(s * 0.6, -0.30, 1.27), Vec3::splat(0.07), 10); }
        }
        Id::Dome => {
            // Copper ribs over tinted glass.
            let at = |a: f32, t: f32| { let e = t * 1.45; vec3(a.cos() * (R - 0.02) * e.cos(), 2.36 + 0.95 * e.sin(), a.sin() * (R - 0.02) * e.cos()) };
            m.set(COPPER, WHITE);
            for k in 0..6 { let a = TAU * k as f32 / 6.0; m.tube(&(0..=8).map(|j| at(a, j as f32 / 8.0)).collect::<Vec<_>>(), &[0.03], 6); }
            for t in [0.0, 0.36, 0.70] { m.tube(&(0..=6).map(|k| at(TAU * k as f32 / 6.0, t)).collect::<Vec<_>>(), &[0.026], 6); }
            for k in 0..6 {
                let (a, b) = (TAU * k as f32 / 6.0, TAU * (k + 1) as f32 / 6.0);
                for (j, (t0, t1)) in [(0.0, 0.36), (0.36, 0.70), (0.70, 1.0)].iter().enumerate() {
                    // Leave alternate panes open so light and shafts come through.
                    if (k + j) % 2 == 0 { continue; }
                    m.glow([vec3(0.20, 0.70, 0.66), vec3(0.85, 0.46, 0.30), vec3(0.30, 0.45, 0.80)][j], 0.30);
                    m.poly(&[at(a, *t0), at(a, *t1), at(b, *t1), at(b, *t0)]);
                }
            }
            m.set(COPPER, WHITE);
            for k in [1, 3, 5] { let c = corner(k, R - 0.06); m.lathe_at(vec3(c.x, 0.0, c.y), &[(0.07, 0.0), (0.07, 0.05), (0.034, 0.1), (0.034, 2.38)], 8); }
            m.lathe_at(vec3(0.0, 3.28, 0.0), &[(0.14, 0.0), (0.10, 0.05), (0.03, 0.10), (0.05, 0.22), (0.0, 0.36)], 10);
        }
        Id::Roof => {
            // Overlapping glazed scales on a hexagonal pyramid.
            for k in 0..6 {
                let (a, c) = (corner(k, 1.0), corner(k + 1, 1.0));
                for row in 0..5 {
                    let (t0, t1) = (row as f32 / 5.0, (row + 1) as f32 / 5.0 + 0.05);
                    let n = row + 1;
                    for j in 0..n {
                        let f = |u: f32, t: f32, lift: f32| { let d = a.lerp(c, u) * (0.04 + t * (R + 0.14)); vec3(d.x, 3.45 - 1.08 * t + lift, d.y) };
                        let (u0, u1) = (j as f32 / n as f32 + 0.012, (j + 1) as f32 / n as f32 - 0.012);
                        let g = 0.85 + 0.25 * rng.f();
                        m.set(CERAMIC, if rng.f() < 0.25 { vec3(0.95, 0.62, 0.48) } else { vec3(0.48, 0.74, 0.74) } * g);
                        let um = (u0 + u1) * 0.5;
                        m.poly(&[f(u0, t0, 0.0), f(u1, t0, 0.0), f(u1, t1 - 0.05, 0.055), f(um, t1, 0.06), f(u0, t1 - 0.05, 0.055)]);
                    }
                }
                m.set(COPPER, WHITE);
                let e = a * (R + 0.16);
                m.tube(&[vec3(0.0, 3.49, 0.0), vec3(e.x, 2.40, e.y)], &[0.035], 6);
            }
            m.set(IRON, vec3(0.5, 0.55, 0.6));
            m.lathe(&[(R + 0.06, 2.36), (0.0, 3.38)], 6, true, 0.0);
            m.set(COPPER, WHITE);
            for k in [1, 3, 5] { let c = corner(k, R - 0.11); m.lathe_at(vec3(c.x, 0.0, c.y), &[(0.07, 0.0), (0.07, 0.05), (0.036, 0.1), (0.036, 2.45)], 8); }
            m.lathe_at(vec3(0.0, 3.44, 0.0), &[(0.10, 0.0), (0.06, 0.08), (0.02, 0.12), (0.045, 0.24), (0.0, 0.42)], 10);
        }
        Id::Plating => {
            m.set(IRON, vec3(0.75, 0.85, 0.92));
            m.lathe(&[(R + 0.02, -0.34), (R + 0.055, -0.30), (R + 0.055, 0.02), (R + 0.02, 0.05), (R - 0.13, 0.05), (R - 0.15, 0.0)], 6, true, 0.0);
            m.set(COPPER, WHITE);
            for k in 0..6 { let c = corner(k, R - 0.03); m.ball(vec3(c.x, 0.045, c.y), vec3(0.06, 0.035, 0.06), 8); for j in 1..4 { let e = corner(k, R - 0.055).lerp(corner(k + 1, R - 0.055), j as f32 / 4.0); m.ball(vec3(e.x, 0.05, e.y), vec3(0.028, 0.018, 0.028), 6); } }
        }
        Id::Hammock => {
            m.set(COPPER, WHITE);
            for s in [-1.0, 1.0] { m.tube(&[vec3(s * 0.55, 0.0, 0.0), vec3(s * 0.82, 0.5, 0.0), vec3(s * 0.92, 1.15, 0.0)], &[0.045, 0.035, 0.03], 8); m.rod(vec3(s * 0.62, 0.02, -0.34), vec3(s * 0.62, 0.02, 0.34), 0.032); }
            m.rod(vec3(-0.62, 0.02, 0.0), vec3(0.62, 0.02, 0.0), 0.028);
            const K: usize = 12;
            let at = |u: f32, v: f32| { let x = (u * 2.0 - 1.0) * 0.86; let e = 1.0 - (u * 2.0 - 1.0f32).powi(2); vec3(x, 1.08 - 0.62 * e + (v * 2.0 - 1.0f32).powi(2) * 0.16 * e, (v * 2.0 - 1.0) * (0.03 + 0.36 * e)) };
            for i in 0..K {
                m.set(SAIL, if (i / 2) % 2 == 0 { vec3(0.95, 1.0, 1.0) } else { vec3(0.42, 0.95, 1.15) });
                for j in 0..6 { let (a, b, c, d) = (i as f32 / K as f32, (i + 1) as f32 / K as f32, j as f32 / 6.0, (j + 1) as f32 / 6.0); m.poly(&[at(a, c), at(a, d), at(b, d), at(b, c)]); }
            }
            m.set(WEAVE, vec3(1.1, 0.95, 0.8));
            m.ball(at(0.24, 0.5) + vec3(0.0, 0.07, 0.0), vec3(0.09, 0.06, 0.20), 10);
        }
        Id::Flare => {
            m.set(IRON, vec3(0.75, 0.85, 0.9));
            m.lathe(&[(0.0, 0.0), (0.42, 0.0), (0.42, 0.06), (0.26, 0.16), (0.16, 0.9), (0.20, 1.0), (0.0, 1.02)], 8, true, 0.0);
            m.set(COPPER, WHITE);
            m.lathe(&[(0.10, 1.0), (0.10, 1.2), (0.27, 1.42), (0.30, 1.46), (0.25, 1.46), (0.08, 1.24)], 16, false, 0.0);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; m.tube(&[vec3(a.cos() * 0.27, 1.44, a.sin() * 0.27), vec3(a.cos() * 0.33, 1.72, a.sin() * 0.33), vec3(a.cos() * 0.12, 1.98, a.sin() * 0.12)], &[0.025, 0.02, 0.01], 6); }
            m.glow(vec3(1.0, 0.45, 0.25), 4.0);
            m.ball(vec3(0.0, 1.66, 0.0), Vec3::splat(0.15), 14);
        }
        Id::Banner => {
            m.set(COPPER, WHITE);
            m.lathe(&[(0.14, 0.0), (0.14, 0.04), (0.04, 0.10), (0.028, 2.9), (0.05, 2.95), (0.0, 3.1)], 10, false, 0.0);
            m.rod(vec3(0.0, 2.75, 0.0), vec3(0.62, 2.75, 0.0), 0.018);
            const K: usize = 10;
            for j in 0..K {
                let (a, b) = (j as f32 / K as f32, (j + 1) as f32 / K as f32);
                m.set(SAIL, if j % 5 == 2 { vec3(1.3, 1.6, 1.4) } else { vec3(0.50, 0.95, 1.05) });
                let cut = |t: f32| if t > 0.85 { (t - 0.85) * 1.6 } else { 0.0 };
                let mut id = [0; 4];
                for (n, (x, t)) in [(0.05, a), (0.05, b), (0.58, b), (0.58, a)].iter().enumerate() {
                    m.sway = t * 2.2;
                    let x2 = if n < 2 { x + cut(*t) } else { x - cut(*t) };
                    id[n] = m.vert(vec3(x2, 2.72 - 1.5 * t, 0.0), Vec3::Z, vec2(*x, t * 1.5));
                }
                m.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
            }
        }
        Id::SpinPost => {
            m.set(COPPER, WHITE);
            m.lathe(&[(0.18, 0.0), (0.18, 0.05), (0.06, 0.14), (0.035, 2.6), (0.07, 2.66), (0.0, 2.72)], 10, false, 0.0);
        }
        Id::SpinRotor => {
            // Vertical-axis rotor with six curved sails.
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0;
                m.at(rot_y(a), |m| {
                    m.set(COPPER, WHITE);
                    for y in [0.1, 0.95] { m.tube(&[vec3(0.0, y, 0.0), vec3(0.42, y, 0.0), vec3(0.62, y, 0.12)], &[0.014], 5); }
                    m.set(SAIL, if k % 2 == 0 { vec3(1.0, 1.0, 1.0) } else { vec3(0.55, 1.1, 1.15) });
                    let p = |t: f32, y: f32| vec3(0.36 + 0.28 * t, y, 0.16 * t * t);
                    for j in 0..5 { let (t, u) = (j as f32 / 5.0, (j + 1) as f32 / 5.0); m.poly(&[p(t, 0.12), p(t, 0.93), p(u, 0.93 - 0.08 * u), p(u, 0.12 + 0.08 * u)]); }
                });
            }
        }
        Id::Nook => {
            m.set(CERAMIC, vec3(0.95, 0.92, 0.86));
            m.lathe(&[(0.0, 0.66), (0.40, 0.66), (0.43, 0.69), (0.40, 0.72), (0.0, 0.72)], 6, true, 0.0);
            m.set(COPPER, WHITE);
            m.lathe(&[(0.24, 0.0), (0.22, 0.05), (0.05, 0.12), (0.045, 0.58), (0.16, 0.66)], 12, false, 0.0);
            for k in 0..3 {
                let c = corner(k * 2, 0.78);
                m.set(WEAVE, vec3(1.1, 0.9, 0.8));
                m.lathe_at(vec3(c.x, 0.0, c.y), &[(0.13, 0.0), (0.15, 0.1), (0.12, 0.22), (0.18, 0.38), (0.17, 0.43), (0.0, 0.45)], 12);
            }
            m.set(CERAMIC, vec3(0.5, 0.8, 0.8));
            m.lathe_at(vec3(0.12, 0.72, 0.06), &[(0.0, 0.0), (0.05, 0.0), (0.075, 0.06), (0.05, 0.14), (0.06, 0.16)], 12);
            m.glow(AMBER, 3.0);
            m.ball(vec3(-0.12, 0.78, -0.05), vec3(0.03, 0.05, 0.03), 8);
        }
        // ---- island things
        Id::Column => {
            m.set(CERAMIC, vec3(0.95, 0.90, 0.80));
            m.lathe(&[(0.62, -0.8), (0.62, 0.22), (0.52, 0.30), (0.44, 0.38)], 8, true, 0.0);
            let h = 3.3;
            for k in 0..5 { let y = 0.38 + k as f32 * h / 5.0; let j = (rng.f() - 0.5) * 0.05; m.at(mv(j, 0.0, -j) * rot_y(k as f32 * 0.13), |m| m.lathe(&[(0.36, y), (0.40, y + 0.03), (0.39, y + h / 5.0 - 0.04), (0.35, y + h / 5.0 - 0.01)], 12, true, 0.0)); }
            m.lathe(&[(0.36, 3.65), (0.34, 3.90), (0.22, 4.02), (0.26, 3.86), (0.0, 3.80)], 9, true, 0.3);
            m.set(COPPER, PATINA);
            m.ring(vec3(0.0, 0.44, 0.0), 0.43, 0.04, 20, Vec3::Y);
            m.set(LEAF, vec3(0.8, 1.0, 0.8));
            for k in 0..5 { m.at(mv(0.1, 3.75, 0.0), |m| m.blade(k as f32 * 1.3, 0.8, 0.05, 0.35, 1.3)); }
        }
        Id::RuinArch => {
            // Legs at x = +-1.35.
            for s in [-1.0, 1.0] {
                m.set(CERAMIC, vec3(0.92, 0.90, 0.82));
                m.at(mv(s * 1.35, 0.0, 0.0), |m| { m.lathe(&[(0.52, -0.9), (0.52, 0.2), (0.42, 0.3), (0.38, 2.3), (0.46, 2.4), (0.46, 2.6), (0.0, 2.6)], 8, true, 0.39); });
            }
            for k in 0..11 {
                if k == 7 { continue; }
                let a = PI * (k as f32 + 0.5) / 11.0;
                m.set(CERAMIC, vec3(0.92, 0.90, 0.82) * (0.85 + 0.2 * rng.f()));
                m.at(mv(a.cos() * 1.35, 2.6 + a.sin() * 1.35, 0.0) * Mat4::from_rotation_z(a - PI / 2.0 + (rng.f() - 0.5) * 0.05), |m| m.cube(Vec3::ZERO, vec3(0.20, 0.24, 0.30), 0.04));
            }
            m.set(COPPER, WHITE);
            m.tube(&(1..=6).map(|k| { let a = PI * k as f32 / 11.0; vec3(a.cos() * 1.08, 2.6 + a.sin() * 1.08, 0.0) }).collect::<Vec<_>>(), &[0.04], 7);
        }
        Id::RingRuin => {
            // Broken armillary sphere over the summit.
            m.set(COPPER, WHITE);
            let arc = |m: &mut Mb, r: f32, a0: f32, a1: f32, q: Quat, w: f32| { let p: Vec<Vec3> = (0..=30).map(|k| { let a = a0 + (a1 - a0) * k as f32 / 30.0; q * vec3(a.cos() * r, a.sin() * r, 0.0) + Vec3::Y * 3.1 }).collect(); m.tube(&p, &[w], 8); };
            arc(m, 4.2, -0.75, PI + 0.55, Quat::from_rotation_y(0.2), 0.16);
            arc(m, 3.6, 0.4, PI + 1.0, Quat::from_rotation_y(1.7) * Quat::from_rotation_x(0.4), 0.11);
            arc(m, 3.2, -0.3, 2.0, Quat::from_rotation_y(2.6) * Quat::from_rotation_x(-0.9), 0.09);
            m.glow(vec3(0.35, 1.0, 0.85), 2.5);
            for k in 0..5 { let a = 0.2 + k as f32 * 0.6; m.ball(Quat::from_rotation_y(0.2) * vec3(a.cos() * 4.2, a.sin() * 4.2, 0.0) + Vec3::Y * 3.1, Vec3::splat(0.2), 10); }
        }
        Id::Vein => {
            m.set(BASALT, WHITE);
            m.lathe(&[(0.75, -0.5), (0.68, 0.25), (0.42, 0.55), (0.0, 0.62)], 7, true, 0.4);
            m.set(COPPER, vec3(1.25, 1.05, 0.95));
            for k in 0..9 { let a = k as f32 * 2.4; let y = 0.12 + 0.05 * k as f32; let r = 0.70 - 0.05 * k as f32; m.at(mv(a.cos() * r, y, a.sin() * r) * rot_y(-a) * Mat4::from_rotation_z(-0.7), |m| m.lathe(&[(0.10, -0.06), (0.09, 0.12), (0.0, 0.22 + 0.1 * rng.f())], 4, true, a)); }
        }
        Id::Reeds => {
            m.set(LEAF, vec3(1.2, 1.0, 0.65));
            for k in 0..16 { let a = k as f32 * 2.4; let r = 0.04 + 0.02 * k as f32; m.at(mv(a.cos() * r, 0.0, a.sin() * r), |m| m.blade(a, 0.22 + 0.02 * k as f32, 0.028, 1.35 - 0.04 * k as f32, 0.35)); }
            m.glow(vec3(0.75, 1.0, 0.45), 1.0);
            for k in 0..5 { let a = k as f32 * 1.4; m.sway = 0.9; m.ball(vec3(a.cos() * 0.15, 1.05 + 0.08 * k as f32, a.sin() * 0.15), vec3(0.035, 0.09, 0.035), 7); }
        }
        Id::GlassNode => {
            for k in 0..8 { let a = k as f32 * 2.4; let l = 0.35 + 0.5 * rng.f(); m.glow(vec3(0.45, 0.95, 0.92), 0.35); m.at(rot_y(a) * Mat4::from_rotation_z(0.15 + 0.10 * k as f32), |m| m.lathe(&[(0.07, -0.1), (0.10, l * 0.5), (0.0, l)], 5, true, a)); }
        }
        Id::Stone => {
            m.set(BASALT, vec3(0.8, 0.9, 1.0));
            m.lathe(&[(1.25, -0.8), (1.25, 0.10), (1.15, 0.16), (0.0, 0.17)], 6, true, 0.0);
            m.lathe(&[(0.52, 0.16), (0.44, 1.2), (0.50, 2.0), (0.30, 2.5), (0.0, 2.6)], 6, true, 0.52);
            m.glow(vec3(0.35, 1.0, 0.85), 3.0);
            for k in 0..6 { let a = TAU * k as f32 / 6.0; m.at(rot_y(a) * mv(0.42, 1.25, 0.0), |m| { m.ring(Vec3::ZERO, 0.13, 0.013, 6, Vec3::X); m.rod(vec3(0.0, 0.13, 0.0), vec3(0.0, 0.42, 0.0), 0.012); m.rod(vec3(0.0, -0.13, 0.0), vec3(0.03, -0.55, 0.0), 0.012); }); }
            for k in 0..6 { let c = corner(k, 1.12); m.ball(vec3(c.x, 0.17, c.y), vec3(0.06, 0.03, 0.06), 8); }
        }
        Id::CoralA => {
            for k in 0..9 {
                let a = k as f32 * 2.4; let l = 0.6 + 0.5 * rng.f();
                m.set(MOSS, [vec3(3.0, 1.0, 0.9), vec3(2.8, 1.6, 0.6)][k % 2]);
                let d = vec3(a.cos(), 0.0, a.sin());
                m.tube(&[Vec3::ZERO, d * l * 0.35 + Vec3::Y * l * 0.6, d * l * 0.5 + Vec3::Y * l * 1.2], &[0.08, 0.06, 0.03], 7);
                m.glow(vec3(1.0, 0.55, 0.45), 0.9);
                m.ball(d * l * 0.5 + Vec3::Y * l * 1.22, Vec3::splat(0.05), 6);
            }
        }
        Id::CoralB => {
            for k in 0..4 { let a = k as f32 * 1.7; m.set(MOSS, vec3(1.0, 1.6, 2.6)); m.at(mv(a.cos() * 0.35, 0.0, a.sin() * 0.35), |m| m.lathe(&[(0.05, -0.2), (0.08, 0.2 + 0.12 * k as f32), (0.38, 0.38 + 0.12 * k as f32), (0.42, 0.42 + 0.12 * k as f32), (0.0, 0.36 + 0.12 * k as f32)], 12, false, 0.0)); }
            m.set(LEAF, vec3(1.0, 0.9, 0.6));
            for k in 0..6 { m.blade(k as f32 * 2.4, 0.2, 0.06, 2.0, 0.4); }
        }
        Id::Locker => {
            // Copper cabinet with a glass helmet on top and hoses down the side.
            m.set(COPPER, WHITE);
            m.cube(vec3(0.0, 0.50, 0.0), vec3(0.36, 0.46, 0.24), 0.05);
            m.set(CERAMIC, vec3(0.5, 0.8, 0.85));
            for s in [-1.0, 1.0] { m.cube(vec3(s * 0.16, 0.52, 0.245), vec3(0.14, 0.36, 0.015), 0.01); }
            m.set(IRON, WHITE);
            m.lathe_at(vec3(0.0, 0.96, 0.0), &[(0.24, 0.0), (0.24, 0.07), (0.18, 0.10)], 12);
            m.glow(vec3(0.4, 0.95, 1.0), 0.5);
            m.ball(vec3(0.0, 1.20, 0.0), Vec3::splat(0.19), 14);
            m.set(COPPER, WHITE);
            m.ring(vec3(0.0, 1.20, 0.0), 0.20, 0.018, 18, Vec3::Z);
            m.set(ROPE, vec3(0.6, 0.6, 0.6));
            m.tube(&[vec3(0.2, 1.05, 0.0), vec3(0.45, 1.0, 0.05), vec3(0.48, 0.6, 0.08), vec3(0.40, 0.25, 0.10)], &[0.035], 8);
        }
        Id::AirVent => {
            m.set(BASALT, vec3(0.7, 0.95, 1.0));
            m.lathe(&[(0.75, -0.3), (0.55, 0.12), (0.36, 0.42), (0.26, 0.45), (0.20, 0.25), (0.0, 0.22)], 7, true, 0.0);
            for k in 0..4 { let c = corner(k, 0.62); m.at(mv(c.x, -0.1, c.y), |m| m.lathe(&[(0.18, 0.0), (0.13, 0.28), (0.0, 0.34)], 6, true, 1.0)); }
            m.glow(vec3(0.5, 0.95, 1.0), 1.6);
            m.lathe(&[(0.21, 0.30), (0.0, 0.31)], 7, true, 0.0);
        }
        Id::Clam => {
            for (s, tilt) in [(1.0f32, 0.75f32), (-1.0, 0.0)] {
                m.at(mv(0.0, 0.14, 0.30) * Mat4::from_rotation_x(tilt), |m| {
                    m.set(CERAMIC, vec3(0.75, 0.6, 0.95));
                    for k in 0..8 {
                        let (a, b) = (PI * k as f32 / 8.0, PI * (k + 1) as f32 / 8.0);
                        let e = |a: f32, r: f32, y: f32| vec3(a.cos() * r, y * s, -a.sin() * r);
                        let (p, q) = (0.62 + 0.06 * (k % 2) as f32, 0.62 + 0.06 * ((k + 1) % 2) as f32);
                        let mut out = [e(a, 0.0, 0.10), e(a, p, 0.0), e(b, q, 0.0)];
                        let mid = [e(a, 0.0, 0.02), e(a, p, 0.0), e(b, q, 0.0)];
                        if s < 0.0 { out.reverse(); }
                        m.poly(&out);
                        let mut mid = mid; if s > 0.0 { mid.reverse(); }
                        m.poly(&mid);
                    }
                });
            }
            m.glow(vec3(1.0, 0.85, 0.95), 1.8);
            m.ball(vec3(0.0, 0.26, 0.0), Vec3::splat(0.11), 12);
        }
        Id::KelpTree => {
            // 6.5 m of ribbon; scaled so the tips stop short of the surface.
            for s in 0..3 {
                let a = s as f32 * 2.1;
                let c = vec3(a.cos() * 0.22, 0.0, a.sin() * 0.22);
                let h = 6.5 - s as f32 * 1.1;
                let at = |y: f32| c * (1.0 + y * 0.35) + vec3((y * 0.9 + a).sin() * 0.18, y, (y * 0.7 + a).cos() * 0.18);
                for k in 0..10 {
                    let (y0, y1) = (h * k as f32 / 10.0, h * (k + 1) as f32 / 10.0);
                    m.set(LEAF, vec3(0.95, 0.85, 0.40));
                    m.sway = 0.25 * k as f32;
                    m.tube(&[at(y0) - Vec3::Y * 0.05, at(y1)], &[0.035], 5);
                    m.at(Mat4::from_translation(at(y1)), |m| { m.blade(a + k as f32 * 2.2, 0.75, 0.10, 0.45, 0.30); m.blade(a + k as f32 * 2.2 + 2.6, 0.65, 0.09, 0.35, 0.35); });
                    m.glow(vec3(0.75, 1.0, 0.4), 0.25);
                    m.sway = 0.25 * k as f32;
                    m.ball(at(y1), vec3(0.06, 0.09, 0.06), 6);
                }
            }
        }
        Id::Wreck => {
            // A drowned lantern barge along x: copper ribs, half its shell gone, a dead lamp mast.
            m.at(mv(0.0, 0.55, 0.0) * Mat4::from_rotation_x(0.16) * Mat4::from_rotation_z(-0.06), |m| {
                let half = |x: f32| 1.65 * (1.0 - (x / 4.6).powi(2)).max(0.0).sqrt();
                m.set(COPPER, vec3(0.8, 1.0, 0.95));
                m.tube(&(0..=10).map(|k| { let x = -4.6 + 0.92 * k as f32; vec3(x, -0.75 + 0.05 * x * x, 0.0) }).collect::<Vec<_>>(), &[0.14], 8);
                for s in [-1.0f32, 1.0] { m.tube(&(0..=12).map(|k| { let x = -4.6 + 0.767 * k as f32; vec3(x, 0.95 + 0.025 * x * x, s * half(x)) }).collect::<Vec<_>>(), &[0.075], 7); }
                let skin = |x: f32, a: f32| { let w = half(x); let (lo, hi) = (-0.75 + 0.05 * x * x, 0.95 + 0.025 * x * x); vec3(x, hi + (lo - hi) * a.cos(), w * a.sin()) };
                for k in 0..11 {
                    let x = -4.0 + 0.8 * k as f32;
                    m.set(COPPER, vec3(0.8, 1.0, 0.95));
                    m.tube(&(0..=8).map(|j| skin(x, -PI / 2.0 + PI * j as f32 / 8.0)).collect::<Vec<_>>(), &[0.055], 6);
                    if k == 10 { continue; }
                    for j in 0..8 {
                        // Shell plates missing in a ragged hole amidships.
                        if rng.f() < 0.22 || (j > 4 && (4..8).contains(&k)) { continue; }
                        let (a, b) = (-PI / 2.0 + PI * j as f32 / 8.0 + 0.02, -PI / 2.0 + PI * (j + 1) as f32 / 8.0 - 0.02);
                        m.set(CERAMIC, if rng.f() < 0.2 { vec3(0.95, 0.55, 0.42) } else { vec3(0.45, 0.68, 0.66) } * (0.7 + 0.3 * rng.f()));
                        let q = [skin(x + 0.05, a), skin(x + 0.75, a), skin(x + 0.75, b), skin(x + 0.05, b)];
                        m.poly(&q);
                        m.poly(&[q[3], q[2], q[1], q[0]]);
                    }
                }
                m.set(IRON, WHITE);
                m.tube(&[vec3(-1.9, -0.6, 0.0), vec3(-2.1, 1.6, 0.15), vec3(-2.9, 3.4, 0.5)], &[0.12, 0.10, 0.07], 8);
                m.set(COPPER, WHITE);
                m.at(mv(-2.95, 3.0, 0.55) * Mat4::from_rotation_z(0.4), |m| { m.lathe(&[(0.0, 0.62), (0.30, 0.42), (0.26, 0.38), (0.26, 0.36)], 6, true, 0.0); for k in 0..6 { let c = corner(k, 0.24); m.rod(vec3(c.x, 0.0, c.y), vec3(c.x, 0.40, c.y), 0.018); } m.lathe(&[(0.0, -0.06), (0.28, -0.04), (0.28, 0.02), (0.0, 0.03)], 6, true, 0.0); });
                m.glow(vec3(0.4, 1.0, 0.85), 0.7);
                m.ball(vec3(-2.95, 3.18, 0.55), Vec3::splat(0.10), 9);
                m.set(MOSS, vec3(1.0, 1.5, 1.2));
                for k in 0..9 { let x = -3.6 + 0.9 * k as f32; let s = if k % 2 == 0 { 1.0 } else { -1.0 }; m.ball(vec3(x, 0.95 + 0.025 * x * x, s * half(x)), vec3(0.24, 0.12, 0.16), 8); }
                m.set(ROPE, WHITE);
                m.tube(&[vec3(-2.5, 2.6, 0.3), vec3(-0.6, 1.3, 0.6), vec3(1.6, 1.0, 1.45)], &[0.025], 5);
            });
        }
        Id::Bubble => { m.glow(vec3(0.75, 0.95, 1.0), 0.30); m.ball(Vec3::ZERO, Vec3::ONE, 8); }
        Id::Jelly => {
            m.glow(vec3(0.55, 0.75, 1.0), 0.40);
            m.lathe(&[(0.50, -0.06), (0.54, 0.02), (0.48, 0.24), (0.30, 0.42), (0.0, 0.50)], 16, false, 0.0);
            m.glow(vec3(0.35, 0.5, 0.9), 0.25);
            m.lathe(&[(0.0, 0.16), (0.30, 0.10), (0.50, -0.06)], 16, false, 0.0);
            m.glow(vec3(1.0, 0.75, 0.9), 1.3);
            for k in 0..4 { let a = k as f32 * TAU / 4.0; m.ball(vec3(a.cos() * 0.16, 0.22, a.sin() * 0.16), vec3(0.08, 0.05, 0.08), 8); }
            for k in 0..10 {
                let a = TAU * k as f32 / 10.0; let r = if k % 2 == 0 { 0.44 } else { 0.18 };
                m.glow(vec3(0.6, 0.8, 1.0), 0.6);
                m.sway = 1.0;
                let l = if k % 2 == 0 { 1.5 } else { 0.95 };
                m.tube(&(0..=6).map(|j| { let f = j as f32 / 6.0; vec3(a.cos() * r * (1.0 - f * 0.3), -l * f, a.sin() * r * (1.0 - f * 0.3)) }).collect::<Vec<_>>(), &[0.022, 0.02, 0.018, 0.015, 0.012, 0.008, 0.004], 5);
            }
        }
        Id::Count => {}
        Id::Hulk => return build(Id::Wreck),
        _ => if !crate::more::build(id, m) && !crate::craft::build(id, m) && !crate::homes::build(id, m) && !crate::decor::build(id, m) && !crate::mine::build(id, m) && !crate::ruins::build(id, m) && !crate::roadworks::build(id, m) && !crate::ships::build(id, m) { crate::nature::build(id, m) },
    }
    b
}
use crate::util::smooth;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_of_the_old_houses() {
        let all = models();
        let tris = |id: Id| all[id as usize].i.len() / 3;
        for k in crate::island::plans::KINDS {
            let h = crate::island::plans::raise(k, crate::island::Biome::Bellgrove, Vec3::ZERO, 0.0, 5);
            let (near, far): (usize, usize) = h.bits.iter().fold((0, 0), |a, b| (a.0 + tris(b.id), a.1 + if b.fine { 0 } else if b.plain.is_some() { 12 } else { match b.id { Id::RSlates => 24, Id::RThatch => 12, i => tris(i) } }));
            println!("{k:?}: {near} close by, {far} from far off");
            assert!(near < 330_000 && far < 45_000, "{k:?} is too heavy: {near}, {far}");
        }
        let mut v: Vec<(usize, Id)> = ALL[Id::RWall as usize..].iter().map(|i| (tris(*i), *i)).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        println!("{v:?}");
    }
    #[test]
    fn all_models_are_valid() {
        for &id in ALL {
            let m = build(id);
            assert!(!m.i.is_empty(), "{id:?} is empty");
            let nv = (m.v.len() / STRIDE) as u32;
            assert!(m.i.iter().all(|i| *i < nv), "{id:?} index");
            assert!(m.v.iter().all(|v| v.is_finite()), "{id:?} nan");
        }
    }
}
