//! Procedural islands: a height field, the things that grow on it, and what lives there.
use crate::util::*;
use crate::items::Thing;
use glam::*;

#[path = "beasts.rs"]
mod beasts;
pub use beasts::*;
#[path = "dig.rs"]
pub mod dig;
pub use dig::{Bite, Lump, Ore};
#[path = "plans.rs"]
pub mod plans;
pub use plans::House;

/// Metres between points of the height field.
pub const CELL: f32 = 0.75;
pub const DEEP: f32 = -16.0;
/// The floor of the Blue Hole, and how far down a diver can go before the weight of the water tells.
pub const PIT: f32 = -31.0;
pub const CRUSH: f32 = -18.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome { Bellgrove, Glasswaste, Observatory, Sporefen, Emberfell, Frostmere, Saltcrown, Stair, Shelf, Ribs, Ring, Shoals, Moorage, Howl, Bluehole, Highmeadow, Redmesa, Crescent, Heartland, Sunlands }
/// The old places: each keeps a beacon.
pub const RELICS: [Biome; 5] = [Biome::Stair, Biome::Shelf, Biome::Ribs, Biome::Ring, Biome::Shoals];
/// Biomes from here on have their own shape and a name of their own.
impl Biome {
    /// Half the width of its height field. The great islands have room for whole villages.
    pub fn half(self) -> f32 { if self.vast() { 210.0 } else if self.big() { 120.0 } else { 60.0 } }
    pub fn big(self) -> bool { BIG.contains(&self) || self.vast() }
    /// The mainlands. No height field can be wider: a stroke of the pick knows places up to 204 m from the middle.
    pub fn vast(self) -> bool { VAST.contains(&self) }
    pub fn title(self) -> Option<&'static str> {
        Some(match self { Biome::Stair => "The Drowned Stair", Biome::Shelf => "The Shattered Shelf", Biome::Ribs => "The Old Ribs", Biome::Ring => "The Quiet Ring", Biome::Shoals => "The Barge Shoals", Biome::Moorage => "Tollkeeper's Moorage", Biome::Howl => "The Howl", Biome::Bluehole => "The Blue Hole", _ => return None })
    }
}
/// The great islands.
pub const BIG: [Biome; 3] = [Biome::Highmeadow, Biome::Redmesa, Biome::Crescent];
/// The mainlands.
pub const VAST: [Biome; 2] = [Biome::Heartland, Biome::Sunlands];
/// The order islands come up in.
pub const BIOMES: [Biome; 7] = [Biome::Bellgrove, Biome::Sporefen, Biome::Frostmere, Biome::Observatory, Biome::Emberfell, Biome::Glasswaste, Biome::Saltcrown];
/// What lies on the sea bed round an island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deep { Kelpwood, Shipgrave, Sunkencourt, Glowgarden, Smokers }
impl Deep { pub fn name(self) -> &'static str { match self { Deep::Kelpwood => "The Kelpwood", Deep::Shipgrave => "The Barge Graves", Deep::Sunkencourt => "The Sunken Court", Deep::Glowgarden => "The Glow Garden", Deep::Smokers => "The Black Chimneys" } } }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind { BellTree, Spire, Column, Arch, RingRuin, Boulder, Vein, Reeds, Tiles, Bloom, GlassNode, Chest, Stone, Coral, Puffcap, FanTree, RimeTree, FireVent, SaltSpire, Lampweed, AirVent, Clam, Kelp, Wreck, Beacon, Tower, Rib, Skull, Berg, Trader, Jetty, Needle, Smoker, Sponge, SeaFan, Anemone, Vault, Bell, PitProp, Track, Cart, MineLamp, Lectern, Coffer, TideGate }
impl PropKind {
    /// Collision radius at scale 1.
    pub fn radius(self) -> f32 {
        match self { PropKind::BellTree => 0.32, PropKind::Spire => 0.55, PropKind::Column => 0.50, PropKind::Boulder => 0.95, PropKind::Cart => 0.55, PropKind::Vein => 0.6, PropKind::Tiles => 0.5, PropKind::Stone => 0.55, PropKind::Puffcap => 0.36, PropKind::FanTree => 0.24, PropKind::RimeTree => 0.30, PropKind::FireVent => 0.85, PropKind::SaltSpire => 0.75, PropKind::Beacon => 0.95, PropKind::Tower => 2.0, PropKind::Skull => 2.7, PropKind::Berg => 2.3, PropKind::Trader => 1.9, PropKind::Needle => 2.3, PropKind::Smoker => 0.6, PropKind::Vault => 1.2, PropKind::Coffer => 0.36, _ => 0.0 }
    }
    /// How far it stands up from its foot, for hulls that might hit it. 0 for what a raft rides over.
    pub fn rise(self) -> f32 {
        match self { PropKind::Tower | PropKind::Needle | PropKind::Rib => 9.0, PropKind::Berg => 6.0, PropKind::Skull => 4.5, PropKind::Wreck => 2.6, PropKind::Column | PropKind::Arch | PropKind::Spire | PropKind::SaltSpire | PropKind::BellTree => 3.4, _ => 0.0 }
    }
    /// What the cutter says over it, for everything it can cut.
    pub fn cut(self) -> Option<&'static str> {
        Some(match self {
            PropKind::BellTree | PropKind::FanTree | PropKind::RimeTree => "Cut bellwood", PropKind::Puffcap => "Cut the cap", PropKind::Smoker => "Split the chimney", PropKind::Vault => "Cut the vault open", PropKind::Boulder | PropKind::Spire | PropKind::SaltSpire | PropKind::Column => "Split slate",
            PropKind::Vein | PropKind::Reeds | PropKind::Tiles | PropKind::GlassNode | PropKind::Kelp => self.label()?, _ => return None,
        })
    }
    pub fn label(self) -> Option<&'static str> {
        Some(match self {
            PropKind::Vein => "Chip copper", PropKind::Reeds => "Cut reeds", PropKind::Tiles => "Pry up shell", PropKind::Bloom => "Pick ember bloom",
            PropKind::GlassNode => "Break off glass", PropKind::Chest => "Open capsule", PropKind::Stone => "Read the pattern stone", PropKind::Lampweed => "Pick berries", PropKind::Clam => "Take the pearl", PropKind::Kelp => "Cut giant kelp", PropKind::Beacon => "Light the beacon", PropKind::Trader => "Trade", PropKind::Needle => "Kindle the Mother Lens", PropKind::Lectern => "Read the book", PropKind::Coffer => "Open the chest", PropKind::TideGate => "Old gate", _ => return None,
        })
    }
}
#[derive(Clone)]
pub struct Prop { pub id: u16, pub kind: PropKind, pub pos: Vec3, pub rot: f32, pub scale: f32, pub hp: i32, pub shake: f32 }
pub struct Island {
    pub id: u32,
    pub biome: Biome,
    pub name: String,
    /// Place in the raft's own frame, and how far that frame is turned.
    pub pos: Vec2,
    pub rot: f32,
    /// Place in the world, and its cell on the chart.
    pub at: Vec2,
    pub cell: (i32, i32),
    /// Points along a side of the height field, and half its width.
    pub n: usize,
    pub half: f32,
    pub h: Vec<f32>,
    /// The ground as it was before anything was dug, once something has been.
    pub(crate) raw: Vec<f32>,
    /// The ground without anybody's digging, once there has been some.
    pub(crate) whole: Vec<f32>,
    pub dug: dig::Dug,
    pub lumps: Vec<Lump>,
    /// Places nobody may dig away, and how wide; ways into old mines and which way they lead.
    pub keep: Vec<(Vec2, f32)>,
    pub mouths: Vec<(Vec2, f32)>,
    /// What people built here before.
    pub houses: Vec<House>,
    /// Decks on the ground: middle, floor height. Under them no grass grows.
    pub decks: Vec<(Vec2, f32)>,
    /// Hexes with a deck, and the decks that stand in the water.
    built: std::collections::BTreeSet<(i32, i32)>,
    pub piers: Vec<Vec2>,
    /// Goes up when the ground changes.
    pub cut: u32,
    pub props: Vec<Prop>,
    pub beasts: Vec<Beast>,
    /// Animals that have just died, and for how long.
    pub fallen: Vec<(Beast, f32)>,
    pub found: bool,
    pub deep: Deep,
    pub dived: bool,
}

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ s.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
fn noise(p: Vec2, s: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (3.0 - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let a = hash(x, y, s) + (hash(x + 1, y, s) - hash(x, y, s)) * f.x;
    let b = hash(x, y + 1, s) + (hash(x + 1, y + 1, s) - hash(x, y + 1, s)) * f.x;
    a + (b - a) * f.y
}
fn fbm(p: Vec2, s: u32) -> f32 { (0..4).map(|k| noise(p * (1 << k) as f32, s + k) * 0.5f32.powi(k as i32 + 1)).sum::<f32>() / 0.9375 }

/// Shapes of the places that are not plain islands.
fn shape(b: Biome, p: Vec2, s: u32) -> Option<f32> {
    let r = p.length();
    let bed = |d: f32, slope: f32| (-1.2 - d * slope + (fbm(p * 0.16, s + 5) - 0.5) * 1.6).max(DEEP);
    Some(match b {
        // A stepped city: a pyramid with four stairs, a canal, and sinking blocks round it.
        Biome::Stair => {
            let (x, z) = (p.x.abs(), p.y.abs());
            let c = x.max(z);
            let (road, end) = (x.min(z), 45.0);
            if c < 22.0 {
                let (t, top) = ((22.0 - c) / 3.6, 7.2);
                if road < 1.9 && c > 4.0 { (1.0 + t * 1.25).min(top) } else { (1.0 + (t + 0.05).floor() * 1.25).min(top) }
            } else if road < 2.6 && c < end - 3.0 { 0.95 }
            else if c < 29.0 { (0.95 - (c - 22.0).min(29.0 - c).min((road - 2.6).max(0.0)) * 1.3).max(-3.6) }
            else if c < end {
                let cell = 10.6;
                let q = p / cell;
                let i = q.round();
                let f = ((q - i).abs() * cell).max_element();
                let sunk = hash(i.x as i32, i.y as i32, s + 71) < 0.26;
                let top = if sunk { -2.2 } else { 0.95 + (hash(i.x as i32, i.y as i32, s + 3) * 3.0).floor() * 0.12 };
                (top - (f - 3.1).max(0.0) * 0.85).max(-3.6)
            } else { bed(c - end + 2.0, 0.9) }
        }
        // Broken plates of ice with leads between them and one tall berg.
        Biome::Shelf => {
            let cell = 14.0;
            let q = p / cell;
            let i = q.floor();
            let (mut a, mut b2, mut id) = (9.0f32, 9.0f32, Vec2::ZERO);
            for y in -1..=1 { for x in -1..=1 {
                let g = i + vec2(x as f32, y as f32);
                let o = g + vec2(0.2 + 0.6 * hash(g.x as i32, g.y as i32, s), 0.2 + 0.6 * hash(g.x as i32, g.y as i32, s + 1));
                let d = o.distance(q);
                if d < a { b2 = a; a = d; id = g; } else if d < b2 { b2 = d; }
            }}
            let edge = (b2 - a) * cell * 0.5;
            let out = smooth(48.0, 40.0, r + (fbm(p * 0.09, s + 8) - 0.5) * 12.0);
            let top = 0.95 + hash(id.x as i32, id.y as i32, s + 2) * 0.9 + (fbm(p * 0.2, s) - 0.5) * 0.4;
            let hill = smooth(19.0, 3.0, r) * 6.5 * (0.6 + 0.7 * fbm(p * 0.10, s + 4));
            let lead = if r < 15.0 { edge.max(2.4) } else { edge };
            let v = (-6.5 + (lead - 0.5).max(0.0) * 4.2).min(top + hill);
            -9.0 + (v + 9.0) * out - smooth(48.0, 58.0, r) * 7.0
        }
        // One long bank of pale sand, bent like a spine.
        Biome::Ribs => {
            let mid = (p.x * 0.055).sin() * 7.0;
            let w = 11.5 * (1.0 - (p.x / 49.0).powi(2)).max(0.0).sqrt();
            let d = (p.y - mid).abs();
            if d < w { ((w - d) * 0.42).min(1.5 + (w - d) * 0.10) + (fbm(p * 0.12, s) - 0.45) * 1.1 * smooth(0.0, 5.0, w - d) } else { bed((d - w).min(r - 40.0).max((d - w) * 0.7) - 1.2, 0.55) }
        }
        // A ring with one gap, a still lagoon and a small island in its middle.
        Biome::Ring => {
            let a = p.y.atan2(p.x);
            let gap = smooth(0.24, 0.42, (a - std::f32::consts::FRAC_PI_2).abs());
            let mid = 36.0 + 2.5 * (a * 3.0 + s as f32).sin();
            let ring = (1.0 - ((r - mid) / 7.4).powi(2)) * (2.6 + 1.6 * fbm(p * 0.08, s)) * gap - (1.0 - gap) * 5.5;
            let hub = 5.2 - r * 0.62 + (fbm(p * 0.2, s + 2) - 0.5) * 0.8;
            let floor = if r < mid { -5.0 + (fbm(p * 0.13, s + 9) - 0.5) * 2.4 } else { bed(r - mid - 6.0, 0.8) };
            ring.max(hub.min(4.2)).max(floor)
        }
        // Mud banks where barges ran aground.
        Biome::Shoals => {
            let mut v = -30.0f32;
            for k in 0..9 {
                let (a, b) = (hash(k, 1, s), hash(k, 2, s));
                let c = if k == 0 { Vec2::ZERO } else { Vec2::from_angle(k as f32 * 0.785 + a * 0.5) * (19.0 + b * 17.0) };
                let q = (p - c).rotate(Vec2::from_angle(a * 6.28)) * vec2(1.0, 1.7);
                let rad = 10.0 + 5.0 * hash(k, 3, s) + if k == 0 { 4.0 } else { 0.0 };
                v = v.max((rad - q.length()) * 0.34);
            }
            let v = if v > 0.0 { v.min(1.2 + v * 0.22) + if r < 13.0 { smooth(13.0, 2.0, r) * 1.6 } else { 0.0 } } else { v * 1.5 };
            (v + (fbm(p * 0.15, s + 6) - 0.5) * 0.9).max(-7.5 - smooth(40.0, 58.0, r) * 8.0)
        }
        // A drowned reef with a shaft going down through its middle, and one bar of sand to stand on.
        Biome::Bluehole => {
            let a = p.y.atan2(p.x);
            let lip = 15.5 + 1.8 * (a * 3.0 + s as f32).sin() + 0.8 * (a * 7.0).sin();
            let flat = -2.3 + (fbm(p * 0.13, s + 5) - 0.5) * 2.6;
            let bar = 2.4 - ((p - vec2(0.0, 28.0)) * vec2(0.42, 0.95)).length() * 0.62;
            let reef = if r > 42.0 { flat - (r - 42.0) * 1.1 } else { flat }.max(DEEP);
            // Ledges ring the shaft on the way down.
            let fall = (lip - r).max(0.0);
            let ledge = (fall * 5.2 / 6.0).floor() * 6.0 + smooth(0.35, 1.0, (fall * 5.2 / 6.0).fract()) * 6.0;
            if fall > 0.0 { (flat - ledge).max(PIT + 0.8 * fbm(p * 0.3, s)) } else { reef.max(bar) }
        }
        // Wide green steps, each as high as a storey, with a pond or two.
        Biome::Highmeadow => {
            let e = 1.0 - r / (92.0 * (0.76 + 0.44 * fbm(p * 0.017 + 9.0, s)));
            if e < 0.0 { return Some((e * 44.0 + (fbm(p * 0.16, s + 5) - 0.5) * 1.8 * smooth(0.0, -0.10, e)).max(DEEP)); }
            let t = smooth(0.14, 0.75, e) * 4.6 * (0.10 + 1.1 * fbm(p * 0.017, s + 11));
            let v = (e * 17.0).min(1.7) + STOREY * (t.floor() + smooth(0.62, 0.98, t.fract())) + (fbm(p * 0.10, s + 6) - 0.5) * 0.25;
            let pool = smooth(0.60, 0.66, fbm(p * 0.030, s + 23)) * smooth(0.14, 0.24, e) * smooth(1.2, 0.8, t);
            v + (-1.3 - v) * pool
        }
        // Flat-topped red rocks with a way up each, and canyons between them.
        Biome::Redmesa => {
            let e = 1.0 - r / (90.0 * (0.76 + 0.44 * fbm(p * 0.017 + 9.0, s)));
            if e < 0.0 { return Some((e * 44.0 + (fbm(p * 0.16, s + 5) - 0.5) * 1.8 * smooth(0.0, -0.10, e)).max(DEEP)); }
            let cell = 33.0;
            let q = p / cell;
            let i = q.floor();
            let (mut a, mut b2, mut id, mut mid) = (9.0f32, 9.0f32, Vec2::ZERO, Vec2::ZERO);
            for y in -1..=1 { for x in -1..=1 {
                let g = i + vec2(x as f32, y as f32);
                let o = g + vec2(0.2 + 0.6 * hash(g.x as i32, g.y as i32, s), 0.2 + 0.6 * hash(g.x as i32, g.y as i32, s + 1));
                let d = o.distance(q);
                if d < a { b2 = a; a = d; id = g; mid = o; } else if d < b2 { b2 = d; }
            }}
            let (gx, gy) = (id.x as i32, id.y as i32);
            let edge = ((b2 - a) * cell * 0.5 - 2.6 + (fbm(p * 0.16, s + 7) - 0.5) * 2.0).min((e - 0.13) * 60.0).max(0.0);
            let top = (hash(gx, gy, s + 2) * 3.6).floor() * STOREY;
            // One side of each is a long slope.
            let way = Vec2::from_angle(hash(gx, gy, s + 3) * 6.28);
            let along = (q - mid).normalize_or_zero().dot(way);
            let steep = 3.4 + (0.55 - 3.4) * smooth(0.55, 0.80, along);
            (e * 17.0).min(1.7) + (edge * steep).min(top) + (fbm(p * 0.10, s + 6) - 0.5) * 0.25
        }
        // A long arm of land bent round a lagoon that is deep enough to anchor in.
        Biome::Crescent => {
            let a = p.y.atan2(p.x) + (fbm(p * 0.02, s + 4) - 0.5) * 0.5;
            let bend = smooth(0.55, 1.35, (a - std::f32::consts::FRAC_PI_2).abs().min(std::f32::consts::TAU - (a - std::f32::consts::FRAC_PI_2).abs()));
            let mid = 60.0;
            let w = (29.0 + 9.0 * (fbm(p * 0.03, s) - 0.5)) * bend;
            let e = w - (r - mid).abs();
            let hub = 14.0 - p.distance(vec2(0.0, -4.0)) + (fbm(p * 0.12, s + 2) - 0.5) * 4.0;
            let e = e.max(hub);
            if e < 0.0 { return Some(if r < mid { (e * 0.55).max(-6.0) + (fbm(p * 0.13, s + 9) - 0.5) * 1.2 * smooth(0.0, -3.0, e) } else { (e * 0.5 + (fbm(p * 0.16, s + 5) - 0.5) * 1.6 * smooth(0.0, -3.0, e)).max(DEEP) }); }
            let t = smooth(7.0, 26.0, e) * 3.3 * (0.25 + 1.1 * fbm(p * 0.022, s + 11));
            (e * 0.20).min(1.7) + STOREY * (t.floor() + smooth(0.55, 0.98, t.fract())) + (fbm(p * 0.10, s + 6) - 0.5) * 0.25
        }
        // A green mainland: steps of level ground, snowy mountains on one side, and an inlet on the other that leads a raft to a lake.
        Biome::Heartland => {
            let (e, u, along, across) = vast_shape(p, s);
            let wind = (along * 0.030 + hash(3, 5, s) * 6.0).sin() * 15.0 * smooth(20.0, 70.0, along);
            let inlet = if along > 0.0 { (across - wind).abs() - 15.0 - along * 0.05 } else { 99.0 };
            if e < 0.0 { return Some(shelf(p, s, e).min(if inlet < 0.0 { (inlet * 0.62).max(-7.5) } else { 0.0 })); }
            let t = smooth(0.10, 0.52, e) * 4.0 * (0.06 + 1.15 * fbm(p * 0.0125, s + 11));
            let plain = (e * 30.0).min(1.7) + STOREY * (t.floor() + smooth(0.62, 0.98, t.fract())) + (fbm(p * 0.10, s + 6) - 0.5) * 0.25;
            let ridge = 1.0 - (2.0 * fbm(p * 0.0165 + 3.0, s + 17) - 1.0).abs();
            let high = smooth(-22.0, -92.0, along + 26.0 * (fbm(p * 0.02, s + 19) - 0.5)) * smooth(0.05, 0.30, e);
            let v = plain + high * (6.0 + 30.0 * ridge * ridge + 5.0 * (fbm(p * 0.07, s + 21) - 0.5));
            let lake = p.distance(u * 14.0) - 33.0 - 9.0 * (fbm(p * 0.045, s + 27) - 0.5);
            let d = inlet.min(lake);
            v.min(if d < 0.0 { (d * 0.62).max(-7.5) } else { (d * 0.30).min(1.5) + (d - 7.0).max(0.0) * 0.55 })
        }
        // A desert mainland: dunes, red table rocks and a green spring, cut in two by a gorge one can sail through.
        Biome::Sunlands => {
            let (e, u, along, across) = vast_shape(p, s);
            let wind = (along * 0.021 + hash(3, 5, s) * 6.0).sin() * 20.0;
            let gorge = (across - wind).abs() - 17.0 - 3.0 * (fbm(p * 0.05, s + 35) - 0.5);
            if e < 0.0 { return Some(shelf(p, s, e).min(if gorge < 0.0 { (gorge * 0.9).max(-7.5) } else { 0.0 })); }
            let hills = fbm(p * 0.03, s + 11);
            let dune = ((p.x * 0.14 + p.y * 0.09 + hills * 9.0).sin() * 0.5 + 0.5) * 3.0 * hills * smooth(0.06, 0.18, e);
            let rocky = smooth(0.50, 0.58, fbm(p * 0.0115 + 5.0, s + 29) + 0.10 * smooth(46.0, 10.0, across.abs()));
            let steps = (8.5 * fbm(p * 0.018 + 1.0, s + 31) - 1.0).floor().clamp(1.0, 6.0) * STOREY;
            let q = fbm(p * 0.045, s + 7);
            let way = smooth(0.42, 0.60, q);
            let table = steps * smooth(0.0, 0.10 + 0.9 * (1.0 - way), rocky) * smooth(0.05, 0.12, e);
            let v = (e * 30.0).min(1.7) + dune * (1.0 - rocky) + table + (fbm(p * 0.10, s + 6) - 0.5) * 0.3;
            let spring = p.distance(vec2(-u.y, u.x) * 78.0 * if hash(7, 1, s) < 0.5 { 1.0 } else { -1.0 }) - 13.0 - 8.0 * (fbm(p * 0.06, s + 33) - 0.5);
            let v = v.min(if spring < 0.0 { (spring * 0.25).max(-2.0) } else { 0.6 + spring * 0.16 });
            v.min(if gorge < 0.0 { (gorge * 0.9).max(-7.5) } else { gorge * 1.6 })
        }
        _ => return None,
    })
}
/// The sea bed off a mainland's coast.
fn shelf(p: Vec2, s: u32, e: f32) -> f32 { (e * 82.0 + (fbm(p * 0.16, s + 5) - 0.5) * 1.8 * smooth(0.0, -0.06, e)).max(DEEP) }
/// The outline every mainland shares: how far inside the coast a place lies, the way its water runs, and where the place is along that way and beside it.
fn vast_shape(p: Vec2, s: u32) -> (f32, Vec2, f32, f32) {
    let u = Vec2::from_angle(hash(11, 4, s) * 6.283);
    let r = p.length();
    let e = 1.0 - r / (170.0 * (0.76 + 0.44 * fbm(p * 0.011 + 9.0, s)));
    (e.min((178.0 - r) / 170.0), u, p.dot(u), p.dot(vec2(-u.y, u.x)))
}
/// Great islands rise in steps of one storey, so houses on two steps can meet.
const STOREY: f32 = 2.6;

impl Island {
    fn christen(rng: &mut Rng, biome: Biome) -> String {
        const A: [&str; 10] = ["Ash", "Bell", "Cinder", "Hollow", "Lull", "Marrow", "Pale", "Salt", "Thorn", "Wick"];
        const B: [&str; 7] = ["holm", "skerry", "reach", "crown", "mere", "rest", "fold"];
        let name = format!("{}{}", A[rng.idx(A.len())], B[rng.idx(B.len())]);
        biome.title().map_or(name, str::to_string)
    }
    /// What an island will be called, without making it.
    pub fn name_of(seed: u32, biome: Biome) -> String { let mut rng = Rng(seed | 1); for _ in 0..6 { rng.next(); } Self::christen(&mut rng, biome) }
    pub fn new(id: u32, seed: u32, biome: Biome, pos: Vec2) -> Self {
        let mut rng = Rng(seed | 1);
        for _ in 0..4 { rng.next(); }
        let s = rng.next() & 0xffff;
        let rad = rng.range(27.0, 32.0);
        let (tall, step) = match biome { Biome::Bellgrove => (9.0, 0.35), Biome::Glasswaste => (6.0, 0.0), Biome::Observatory => (10.0, 0.75), Biome::Sporefen => (3.6, 0.2), Biome::Emberfell => (13.0, 0.15), Biome::Frostmere => (10.5, 0.5), Biome::Saltcrown => (8.5, 0.8), Biome::Moorage => (3.0, 0.2), Biome::Howl => (15.0, 0.55), _ => (0.0, 0.0) };
        let half = biome.half();
        let n = (half * 2.0 / CELL) as usize + 1;
        let mut h = vec![DEEP; n * n];
        for y in 0..n { for x in 0..n {
            let p = vec2(x as f32, y as f32) * CELL - half;
            if let Some(v) = shape(biome, p, s) { h[y * n + x] = v; continue; }
            let wob = 0.72 + 0.5 * fbm(p * 0.045 + 9.0, s);
            let e = 1.0 - p.length() / (rad * wob);
            let hills = fbm(p * 0.07, s + 11);
            
            let v = if e > 0.0 {
                let beach = e * 7.0;
                let hill = smooth(0.18, 0.75, e) * tall * (0.45 + 0.85 * hills);
                let v = beach.min(1.5 + e * 1.2) + hill;
                // Terraces, as if the rock had cooled in steps.
                let t = 1.9;
                let f = (v / t).fract();
                let q = (v / t).floor() * t + t * smooth(0.38, 1.0, f);
                let dune = if biome == Biome::Glasswaste { ((p.x * 0.35 + p.y * 0.2 + hills * 6.0).sin() * 0.45) * smooth(0.1, 0.4, e) } else { 0.0 };
                let v = v + (q - v) * step * smooth(0.15, 0.35, e) + dune;
                match biome {
                    // Pools at sea level all through the fen.
                    Biome::Sporefen => { let pool = smooth(0.52, 0.66, fbm(p * 0.11, s + 23)) * smooth(0.10, 0.22, e); v + (-0.45 - v) * pool }
                    // A bowl in the top of the cone.
                    Biome::Emberfell => v - smooth(0.70, 0.95, e) * 4.0,
                    _ => v,
                }
            } else {
                (e * 19.0 + (fbm(p * 0.16, s + 5) - 0.5) * 1.8 * smooth(0.0, -0.15, e)).max(DEEP)
            };
            h[y * n + x] = v;
        }}
        // Soften steps the grid is too coarse to carry.
        for _ in 0..if biome == Biome::Stair { 0 } else { 2 } {
            let g = h.clone();
            for y in 1..n - 1 { for x in 1..n - 1 {
                let i = y * n + x;
                h[i] = g[i] * 0.4 + (g[i - 1] + g[i + 1] + g[i - n] + g[i + n]) * 0.1 + (g[i - n - 1] + g[i - n + 1] + g[i + n - 1] + g[i + n + 1]) * 0.05;
            }}
        }
        let name = Self::christen(&mut rng, biome);
        let mut isle = Island { id, biome, name, pos, rot: 0.0, at: pos, cell: (0, 0), n, half, h, raw: vec![], whole: vec![], dug: Default::default(), lumps: vec![], keep: vec![], mouths: vec![], houses: vec![], decks: vec![], built: Default::default(), piers: vec![], cut: 0, props: vec![], beasts: vec![], fallen: vec![], found: false, dived: false, deep: [Deep::Kelpwood, Deep::Glowgarden, Deep::Shipgrave, Deep::Smokers, Deep::Sunkencourt][id as usize % 5] };
        if biome == Biome::Bluehole { isle.deep = Deep::Glowgarden; }
        if biome == Biome::Shoals { isle.deep = Deep::Shipgrave; }
        if biome == Biome::Stair { isle.deep = Deep::Sunkencourt; }
        isle.populate(&mut rng);
        isle.stock_sea(&mut rng);
        for (n, p) in isle.props.iter_mut().enumerate() { p.id = n as u16; }
        // What came later has its own dice, so that older saves find everything where it was.
        isle.keep.push((isle.props[0].pos.xz(), 2.4));
        let mut rng = Rng(seed ^ 0x6d1e_55a1 | 1);
        for _ in 0..4 { rng.next(); }
        isle.lay_ore(&mut rng);
        let ids = isle.props.len() as u16;
        isle.workings(&mut rng, ids);
        isle.settle(seed);
        isle
    }
    fn at(&self, x: usize, y: usize) -> f32 { self.h[y.min(self.n - 1) * self.n + x.min(self.n - 1)] }
    /// Eases how everything holds itself, and lets the dead lie a while.
    pub fn step_poses(&mut self, dt: f32) {
        for b in &mut self.beasts { b.pose(dt); }
        for f in &mut self.fallen { f.1 += dt; f.0.pose(dt); f.0.flash = (f.0.flash - dt * 3.0).max(0.0); }
        self.fallen.retain(|f| f.1 < 3.6);
    }
    /// Height at a point in island space.
    pub fn local(&self, p: Vec2) -> f32 { self.sample(&self.h, p) }
    fn sample(&self, h: &[f32], p: Vec2) -> f32 {
        let g = (p + self.half) / CELL;
        if g.x < 0.0 || g.y < 0.0 || g.x >= (self.n - 1) as f32 || g.y >= (self.n - 1) as f32 { return DEEP - 6.0; }
        let i = g.y as usize * self.n + g.x as usize;
        let f = g - g.floor();
        let a = h[i] + (h[i + 1] - h[i]) * f.x;
        let b = h[i + self.n] + (h[i + self.n + 1] - h[i + self.n]) * f.x;
        a + (b - a) * f.y
    }
    pub fn height(&self, world: Vec2) -> f32 { self.local(self.to(world)) }
    /// From the raft's frame into the island's own, and back.
    pub fn to(&self, p: Vec2) -> Vec2 { spin(p - self.pos, self.rot) }
    pub fn out(&self, l: Vec2) -> Vec2 { self.pos + spin(l, -self.rot) }
    pub fn normal(&self, p: Vec2) -> Vec3 {
        let e = CELL;
        vec3(self.local(p - Vec2::X * e) - self.local(p + Vec2::X * e), 2.0 * e, self.local(p - Vec2::Y * e) - self.local(p + Vec2::Y * e)).normalize()
    }
    /// The land for the small map: half its width, points a side, and a digit for each. 0 is deep water, 1 shallows, 2 beach, 3 to 6 rising ground, 7 cliffs.
    pub fn relief(&self) -> (f32, usize, String) {
        let n = self.n / 2;
        let mut s = String::with_capacity(n * n);
        for y in 0..n { for x in 0..n {
            let (a, b) = (x * 2, y * 2);
            let h = self.at(a, b);
            let steep = (self.at(a + 1, b) - h).abs().max((self.at(a, b + 1) - h).abs()) > CELL * 0.95;
            s.push(if h < -3.0 { '0' } else if h < -0.05 { '1' } else if steep { '7' } else if h < 0.8 { '2' } else if h < 2.5 { '3' } else if h < 5.0 { '4' } else if h < 9.0 { '5' } else { '6' });
        }}
        (self.half, n, s)
    }
    /// Cells a walker can reach from the beach.
    pub fn reachable(&self) -> Vec<bool> {
        let n = self.n;
        let mut ok = vec![false; n * n];
        let mut q: Vec<(usize, usize)> = vec![];
        for y in 1..n - 1 { for x in 1..n - 1 { if (-0.6..0.3).contains(&self.at(x, y)) { ok[y * n + x] = true; q.push((x, y)); } } }
        while let Some((x, y)) = q.pop() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                if a == 0 || b == 0 || a >= n - 1 || b >= n - 1 || ok[b * n + a] { continue; }
                let d = self.at(a, b) - self.at(x, y);
                if self.at(a, b) > -0.6 && d < CELL * 0.95 && d > -CELL * 1.6 { ok[b * n + a] = true; q.push((a, b)); }
            }
        }
        ok
    }
    fn populate(&mut self, rng: &mut Rng) {
        let ok = self.reachable();
        // The pattern stone stands on the highest ground you can walk to.
        let mut top = (0.0, Vec2::ZERO);
        let n = self.n;
        let (half, much) = (self.half, if self.biome.vast() { 6 } else if self.biome.big() { 3 } else { 1 });
        for y in 0..n { for x in 0..n { if ok[y * n + x] && self.at(x, y) > top.0 { top = (self.at(x, y), vec2(x as f32, y as f32) * CELL - half); } } }
        let top = if self.biome == Biome::Stair { Vec2::ZERO } else { top.1 };
        let put = |s: &mut Self, kind, p: Vec2, rot, scale, hp| { let y = s.local(p); s.props.push(Prop { id: 0, kind, pos: vec3(p.x, y, p.y), rot, scale, hp, shake: 0.0 }); };
        put(self, PropKind::Stone, top, rng.range(0.0, 6.28), 1.0, 1);
        use PropKind::*;
        let plan: Vec<(PropKind, usize, f32, f32, bool)> = match self.biome {
            // kind, count, min scale, max scale, needs to be reachable
            Biome::Bellgrove => vec![(BellTree, 26, 0.75, 1.5, false), (Boulder, 7, 0.6, 1.2, false), (Reeds, 11, 0.9, 1.3, true), (Vein, 4, 0.9, 1.1, true), (Bloom, 3, 1.0, 1.4, true), (Chest, 1, 1.0, 1.0, true), (Tiles, 2, 1.0, 1.0, true)],
            Biome::Glasswaste => vec![(Spire, 17, 0.6, 1.7, false), (GlassNode, 9, 0.9, 1.3, true), (Boulder, 8, 0.6, 1.4, false), (Vein, 5, 0.9, 1.2, true), (Bloom, 4, 1.0, 1.4, true), (Chest, 2, 1.0, 1.0, true), (BellTree, 3, 0.6, 0.8, false)],
            Biome::Observatory => vec![(Column, 14, 0.8, 1.2, false), (Arch, 5, 0.9, 1.15, true), (Tiles, 9, 0.9, 1.3, true), (BellTree, 9, 0.7, 1.1, false), (Vein, 3, 0.9, 1.1, true), (Reeds, 4, 0.9, 1.2, true), (Bloom, 3, 1.0, 1.4, true), (Chest, 2, 1.0, 1.0, true)],
            Biome::Sporefen => vec![(Puffcap, 24, 0.6, 1.6, false), (Lampweed, 9, 0.9, 1.3, true), (Reeds, 16, 1.0, 1.5, true), (Vein, 3, 0.8, 1.0, true), (Tiles, 4, 0.9, 1.2, true), (Bloom, 2, 1.0, 1.3, true), (Chest, 2, 1.0, 1.0, true)],
            Biome::Emberfell => vec![(FireVent, 9, 0.7, 1.4, false), (Bloom, 10, 1.0, 1.6, true), (Vein, 9, 0.9, 1.3, true), (Boulder, 14, 0.6, 1.6, false), (GlassNode, 4, 0.8, 1.1, true), (Chest, 2, 1.0, 1.0, true)],
            Biome::Frostmere => vec![(RimeTree, 24, 0.7, 1.4, false), (GlassNode, 12, 0.9, 1.5, true), (Boulder, 8, 0.6, 1.3, false), (Vein, 4, 0.9, 1.1, true), (Lampweed, 4, 0.9, 1.1, true), (Bloom, 2, 1.0, 1.2, true), (Chest, 2, 1.0, 1.0, true)],
            Biome::Saltcrown => vec![(SaltSpire, 12, 0.6, 1.4, false), (FanTree, 15, 0.7, 1.3, false), (Tiles, 8, 0.9, 1.3, true), (Vein, 3, 0.9, 1.1, true), (Lampweed, 5, 0.9, 1.2, true), (Bloom, 3, 1.0, 1.3, true), (Chest, 2, 1.0, 1.0, true)],
            Biome::Stair => vec![(Tower, 9, 0.75, 1.25, false), (Column, 26, 0.9, 1.4, false), (Arch, 8, 1.0, 1.35, false), (Tiles, 12, 0.9, 1.3, true), (GlassNode, 5, 0.8, 1.1, true), (Vein, 5, 0.9, 1.1, true), (Chest, 5, 1.0, 1.0, true), (Reeds, 6, 0.8, 1.1, true)],
            Biome::Shelf => vec![(Berg, 9, 0.7, 1.5, false), (GlassNode, 14, 0.9, 1.6, false), (Vein, 5, 0.9, 1.1, false), (Chest, 4, 1.0, 1.0, false), (Lampweed, 4, 0.8, 1.0, false), (Bloom, 4, 1.0, 1.2, false)],
            Biome::Ribs => vec![(Vein, 7, 0.9, 1.2, true), (Bloom, 8, 1.0, 1.5, true), (Reeds, 9, 0.9, 1.2, true), (Tiles, 8, 0.9, 1.3, true), (Boulder, 5, 0.6, 1.1, false), (Chest, 4, 1.0, 1.0, true), (Lampweed, 4, 0.9, 1.1, true)],
            Biome::Ring => vec![(FanTree, 26, 0.7, 1.3, false), (Lampweed, 9, 0.9, 1.3, true), (Tiles, 8, 0.9, 1.3, true), (Reeds, 8, 0.9, 1.2, true), (Vein, 4, 0.9, 1.1, true), (Bloom, 4, 1.0, 1.3, true), (Chest, 4, 1.0, 1.0, true)],
            Biome::Shoals => vec![(Vein, 9, 0.9, 1.3, false), (Chest, 6, 1.0, 1.0, false), (Tiles, 8, 0.9, 1.3, false), (Reeds, 10, 0.9, 1.3, false), (GlassNode, 4, 0.8, 1.0, false), (Bloom, 3, 1.0, 1.2, false)],
            Biome::Moorage => vec![(BellTree, 9, 0.7, 1.2, false), (Reeds, 8, 0.9, 1.2, true), (Lampweed, 6, 0.9, 1.2, true), (Vein, 2, 0.9, 1.0, true), (Bloom, 2, 1.0, 1.2, true)],
            Biome::Bluehole => vec![(Tiles, 2, 0.9, 1.2, false), (Reeds, 3, 0.9, 1.2, false), (Chest, 1, 1.0, 1.0, false)],
            Biome::Howl => vec![(Spire, 12, 0.8, 1.8, false), (FireVent, 5, 0.7, 1.1, false), (Bloom, 9, 1.0, 1.5, true), (GlassNode, 6, 0.9, 1.3, true), (Vein, 6, 0.9, 1.2, true), (Column, 8, 0.9, 1.3, false), (Chest, 5, 1.0, 1.0, true)],
            Biome::Highmeadow => vec![(BellTree, 58, 0.8, 1.7, false), (Boulder, 16, 0.6, 1.4, false), (Reeds, 24, 0.9, 1.4, true), (Vein, 9, 0.9, 1.2, true), (Bloom, 7, 1.0, 1.4, true), (Lampweed, 9, 0.9, 1.3, true), (Tiles, 7, 1.0, 1.2, true), (Chest, 4, 1.0, 1.0, true), (Arch, 3, 1.0, 1.3, true)],
            Biome::Redmesa => vec![(FanTree, 26, 0.7, 1.3, false), (Boulder, 30, 0.6, 1.7, false), (Spire, 14, 0.7, 1.6, false), (Vein, 16, 0.9, 1.3, true), (GlassNode, 9, 0.9, 1.3, true), (Bloom, 10, 1.0, 1.5, true), (Tiles, 10, 0.9, 1.3, true), (Column, 8, 0.9, 1.4, false), (Chest, 5, 1.0, 1.0, true)],
            Biome::Crescent => vec![(FanTree, 34, 0.7, 1.4, false), (BellTree, 18, 0.7, 1.3, false), (Puffcap, 10, 0.6, 1.3, false), (Reeds, 26, 0.9, 1.3, true), (Lampweed, 12, 0.9, 1.3, true), (Boulder, 14, 0.6, 1.3, false), (Vein, 9, 0.9, 1.2, true), (Tiles, 10, 0.9, 1.3, true), (Bloom, 6, 1.0, 1.3, true), (Chest, 5, 1.0, 1.0, true)],
            Biome::Heartland => vec![(BellTree, 150, 0.8, 1.8, false), (RimeTree, 60, 0.7, 1.5, false), (FanTree, 24, 0.7, 1.3, false), (Boulder, 50, 0.6, 1.7, false), (Reeds, 54, 0.9, 1.4, true), (Vein, 24, 0.9, 1.3, true), (Bloom, 14, 1.0, 1.4, true), (Lampweed, 24, 0.9, 1.3, true), (GlassNode, 12, 0.9, 1.4, true), (Tiles, 16, 1.0, 1.2, true), (Column, 8, 0.9, 1.3, false), (Arch, 3, 0.9, 1.2, true), (Chest, 9, 1.0, 1.0, true)],
            Biome::Sunlands => vec![(FanTree, 70, 0.7, 1.4, false), (Boulder, 70, 0.6, 1.8, false), (Spire, 34, 0.7, 1.7, false), (SaltSpire, 22, 0.7, 1.5, false), (Reeds, 30, 0.9, 1.3, true), (Vein, 34, 0.9, 1.3, true), (GlassNode, 24, 0.9, 1.3, true), (Bloom, 20, 1.0, 1.5, true), (Tiles, 20, 0.9, 1.3, true), (Column, 14, 0.8, 1.3, false), (Arch, 5, 0.9, 1.25, true), (Chest, 10, 1.0, 1.0, true)],
        };
        // Great bones, hulks and jetties go down first, where they belong.
        match self.biome {
            Biome::Ribs => {
                for k in 0..9 { let x = -36.0 + 8.2 * k as f32; let z = (x * 0.055).sin() * 7.0; let a = (0.385 * (x * 0.055).cos()).atan(); let sc = 1.12 - (x / 60.0).powi(2); if vec2(x, z).distance(top) > 3.0 { put(self, Rib, vec2(x, z), -a - std::f32::consts::FRAC_PI_2, sc, 3); } }
                put(self, Skull, vec2(41.5, (41.5f32 * 0.055).sin() * 7.0), 0.0, 1.0, 3);
            }
            Biome::Shoals => for k in 0..60 {
                if self.props.iter().filter(|p| p.kind == Wreck).count() >= 9 { break; }
                let p = Vec2::from_angle(k as f32 * 2.4) * (12.0 + 0.55 * k as f32);
                if (-1.4..1.5).contains(&self.local(p)) && self.props.iter().all(|q| q.pos.xz().distance(p) > 9.0) { let a = rng.range(0.0, 6.28); put(self, Wreck, p, a, 1.0, 3); let c = p + Vec2::from_angle(-a) * 1.2; put(self, Chest, c, a, 1.0, 1); }
            },
            Biome::Moorage => {
                // Three jetties out from the beach.
                for k in 0..3 { let d = Vec2::from_angle(k as f32 * 2.094 + 0.6); let e = (0..100).map(|n| n as f32 * 0.5).find(|r| self.local(d * *r) < 0.25).unwrap_or(20.0); put(self, Jetty, d * (e + 3.2), -d.y.atan2(d.x), 1.0, 3); let q = self.props.last_mut().unwrap(); q.pos.y = 0.0; }
            }
            _ => {}
        }
        // What stands on the highest ground.
        match self.biome { Biome::Moorage => self.props[0].kind = Trader, Biome::Howl => self.props[0].kind = Needle, _ => {} }
        if self.biome == Biome::Observatory { put(self, RingRuin, top, rng.range(0.0, 6.28), 1.0, 1); }
        for (kind, n, a, b, need) in plan {
            let (mut left, mut tries) = (n, 0);
            while left > 0 && tries < 900 * much {
                tries += 1;
                let wide = if self.biome.vast() { 172.0 } else if self.biome.big() { 92.0 } else if self.biome as i32 >= Biome::Stair as i32 { 45.0 } else { 34.0 };
                let p = vec2(rng.range(-wide, wide), rng.range(-wide, wide));
                let h = self.local(p);
                let g = ((p + half) / CELL).round();
                let gap = if matches!(kind, BellTree | Spire | Column | Arch | Puffcap | FanTree | RimeTree | SaltSpire | FireVent) { 3.0 } else if matches!(kind, Tower | Berg) { 6.5 } else { 1.9 };
                // On a mainland each thing keeps to its own ground: snow trees up high, reeds and fans by the water.
                if self.biome.vast() && !match kind { RimeTree => h > 14.0, GlassNode if self.biome == Biome::Heartland => h > 10.0, BellTree => h < 13.0, Reeds => h < 2.6, FanTree => h < 3.4, Lampweed => h < 9.0, _ => true } { continue; }
                if h < 0.75 || self.normal(p).y < 0.80 || (need && !ok[g.y as usize * self.n + g.x as usize]) || p.distance(top) < 3.4 { continue; }
                if self.props.iter().any(|q| q.pos.xz().distance(p) < gap) { continue; }
                put(self, kind, p, rng.range(0.0, 6.28), rng.range(a, b), if kind == Chest { 1 } else { 3 });
                left -= 1;
            }
        }
        // Reef round the edge, with sunken capsules worth a dive.
        let mut reef = 0;
        let sea: Vec<(PropKind, usize)> = match self.deep {
            Deep::Kelpwood => vec![(Kelp, 60), (AirVent, 4), (Clam, 6), (Chest, 2), (Sponge, 14), (SeaFan, 14), (Bell, 1)],
            Deep::Glowgarden => vec![(Bell, 2), (Anemone, 46), (Sponge, 30), (SeaFan, 30), (AirVent, 4), (Clam, 7), (Chest, 2), (Vault, 1)],
            Deep::Smokers => vec![(Smoker, 16), (AirVent, 3), (Clam, 3), (Sponge, 18), (Vein, 6), (Chest, 2), (Bell, 1)],
            Deep::Shipgrave => vec![(Wreck, 4), (AirVent, 4), (Clam, 4), (Kelp, 10), (Vault, 1), (Bell, 1), (SeaFan, 10)],
            Deep::Sunkencourt => vec![(RingRuin, 1), (Arch, 6), (Column, 16), (AirVent, 4), (Clam, 5), (Tiles, 5), (Chest, 3), (Vault, 2), (Bell, 1), (Anemone, 12)],
        };
        let hole = self.biome == Biome::Bluehole;
        if hole { for k in 0..5 { let a = k as f32 * 1.2566; put(self, if k == 0 { Vault } else { Clam }, Vec2::from_angle(a) * if k == 0 { 0.0 } else { 6.5 }, a, 1.0, if k == 0 { 5 } else { 1 }); put(self, Anemone, Vec2::from_angle(a + 0.6) * 7.5, a, 1.3, 2); put(self, Smoker, Vec2::from_angle(a + 0.3) * 9.0, a, 1.0, 3); } put(self, Bell, vec2(0.0, 5.0), 0.0, 1.0, 1); put(self, AirVent, vec2(3.0, -5.0), 0.0, 1.0, 1); for x in [-2.6f32, 2.6] { put(self, Chest, vec2(x, 1.0), x, 1.0, 1); } }
        let far = half - 5.0;
        for (kind, n) in sea {
            let (mut left, mut tries) = (n * much.min(4), 0);
            while left > 0 && tries < 1500 * much {
                tries += 1;
                let p = vec2(rng.range(-far, far), rng.range(-far, far));
                let h = self.local(p);
                let (hi, gap): (f32, f32) = match kind { Wreck => (-8.0, 9.0), RingRuin => (-9.0, 6.0), Arch | Column => (-6.0, 3.2), Kelp => (-3.5, 1.3), Vault => (-8.0, 5.0), Bell => (-5.0, 5.0), Smoker => (-6.0, 2.6), Sponge | SeaFan | Anemone => (-2.6, 1.2), _ => (-4.0, 1.6) };
                if h > hi || p.length() > far - 1.0 || self.props.iter().any(|q| q.pos.xz().distance(p) < if q.kind == Wreck && kind != Kelp { gap.max(4.5) } else { gap }) { continue; }
                let scale = match kind { Kelp => ((-h - 0.8) / 6.5).min(1.7) * rng.range(0.75, 1.0), Wreck | Chest => 1.0, _ => rng.range(0.8, 1.15) };
                let rot = rng.range(0.0, 6.28);
                put(self, kind, p, rot, scale, match kind { Chest => 1, Vault => 5, Smoker => 3, _ => 2 });
                // Every barge went down with cargo.
                if kind == Wreck { for s in [-1.2f32, 1.4] { put(self, Chest, p + Vec2::from_angle(-rot) * s, rng.range(0.0, 6.28), 1.0, 1); } }
                left -= 1;
            }
        }
        for _ in 0..330 * much.min(4) {
            let p = vec2(rng.range(-far, far), rng.range(-far, far));
            let h = self.local(p);
            if h > -1.6 || h < -14.0 || self.props.iter().any(|q| q.kind == Wreck && q.pos.xz().distance(p) < 4.0) { continue; }
            let chest = reef % 23 == 0;
            reef += 1;
            put(self, if chest { Chest } else { Coral }, p, rng.range(0.0, 6.28), if chest { 1.0 } else { rng.range(0.7, 1.7) }, 1);
        }
        use Species::*;
        let herd: &[Species] = match self.biome {
            Biome::Bellgrove => &[Species::Mirehorn, Species::Glowslug, Species::Crab, Species::Crab, Species::Hopper, Species::Hopper, Species::Hopper, Species::Stiltback, Species::Stiltback],
            Biome::Glasswaste => &[Species::Sandmaw, Species::Sandmaw, Species::Sailback, Species::Sailback, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Hopper],
            Biome::Observatory => &[Species::Sailback, Species::Sailback, Species::Glowslug, Species::Crab, Species::Crab, Species::Crab, Species::Hopper, Species::Hopper, Species::Stiltback],
            Biome::Sporefen => &[Species::Mirehorn, Species::Mirehorn, Species::Glowslug, Species::Glowslug, Species::Glowslug, Species::Stiltback, Species::Stiltback, Species::Stiltback, Species::Hopper, Species::Hopper, Species::Hopper, Species::Crab, Species::Crab],
            Biome::Emberfell => &[Species::Sailback, Species::Sailback, Species::Sailback, Species::Cinderback, Species::Cinderback, Species::Cinderback, Species::Cinderback, Species::Crab],
            Biome::Frostmere => &[Species::Mirehorn, Species::Mirehorn, Species::Hopper, Species::Hopper, Species::Hopper, Species::Hopper, Species::Stiltback, Species::Crab, Species::Crab],
            Biome::Saltcrown => &[Species::Sandmaw, Species::Sailback, Species::Sailback, Species::Stiltback, Species::Stiltback, Species::Crab, Species::Crab, Species::Hopper, Species::Cinderback],
            Biome::Stair => &[Species::Sailback, Species::Sailback, Species::Glowslug, Species::Glowslug, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Hopper, Species::Hopper],
            Biome::Shelf => &[Species::Hopper, Species::Hopper, Species::Hopper, Species::Crab, Species::Stiltback],
            Biome::Ribs => &[Species::Sandmaw, Species::Sandmaw, Species::Sandmaw, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Cinderback, Species::Cinderback],
            Biome::Ring => &[Species::Glowslug, Species::Glowslug, Species::Glowslug, Species::Mirehorn, Species::Stiltback, Species::Stiltback, Species::Hopper, Species::Hopper, Species::Hopper, Species::Hopper, Species::Crab],
            Biome::Shoals => &[Species::Sandmaw, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Crab, Species::Cinderback],
            Biome::Moorage => &[Species::Hopper, Species::Hopper, Species::Stiltback, Species::Hopper],
            Biome::Howl => &[Species::Cinderback, Species::Cinderback, Species::Cinderback, Species::Sailback, Species::Sailback, Species::Sailback, Species::Cinderback, Species::Sandmaw],
            Biome::Bluehole => &[Species::Crab, Species::Crab],
            Biome::Highmeadow => &[Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Mirehorn, Mirehorn, Mirehorn, Stiltback, Stiltback, Stiltback, Stiltback, Glowslug, Glowslug, Crab, Crab, Crab, Crab, Sailback, Sailback],
            Biome::Redmesa => &[Sailback, Sailback, Sailback, Sailback, Sandmaw, Sandmaw, Sandmaw, Cinderback, Cinderback, Cinderback, Stiltback, Stiltback, Stiltback, Hopper, Hopper, Hopper, Crab, Crab, Crab],
            Biome::Crescent => &[Crab, Crab, Crab, Crab, Crab, Crab, Hopper, Hopper, Hopper, Hopper, Stiltback, Stiltback, Mirehorn, Mirehorn, Glowslug, Glowslug, Glowslug, Sailback, Sailback],
            Biome::Heartland => &[Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Hopper, Mirehorn, Mirehorn, Mirehorn, Mirehorn, Mirehorn, Stiltback, Stiltback, Stiltback, Stiltback, Stiltback, Stiltback, Glowslug, Glowslug, Glowslug, Crab, Crab, Crab, Crab, Crab, Sailback, Sailback, Sailback, Cinderback, Cinderback],
            Biome::Sunlands => &[Sandmaw, Sandmaw, Sandmaw, Sandmaw, Sailback, Sailback, Sailback, Sailback, Sailback, Cinderback, Cinderback, Cinderback, Hopper, Hopper, Hopper, Hopper, Hopper, Stiltback, Stiltback, Stiltback, Stiltback, Stiltback, Crab, Crab, Crab, Crab, Crab, Crab],
        };
        for _ in 0..400 * much {
            let Some(&kind) = herd.get(self.beasts.len()) else { break };
            let wide = if self.biome.vast() { 165.0 } else if self.biome.big() { 88.0 } else if matches!(self.biome, Biome::Ring | Biome::Ribs | Biome::Shoals | Biome::Bluehole) { 42.0 } else { 26.0 };
            let p = vec2(rng.range(-wide, wide), rng.range(-wide, wide));
            if self.local(p) > 0.8 && self.normal(p).y > 0.85 && p.distance(top) > 5.0 {
                self.beasts.push(Beast::new(kind, p, 0.0));
            }
        }
    }
    /// Hunters in the water round the island.
    fn stock_sea(&mut self, rng: &mut Rng) {
        let n = match self.biome { Biome::Bellgrove | Biome::Moorage => 1, Biome::Bluehole => 4, Biome::Howl => 3, b if b.vast() => 7, b if b.big() => 5, _ => 2 };
        for _ in 0..n * 60 {
            if self.beasts.iter().filter(|b| b.kind == Species::Needlejaw).count() >= n { break; }
            let p = Vec2::from_angle(rng.range(0.0, 6.28)) * rng.range(8.0, self.half - 8.0);
            if self.local(p) < -6.0 { self.beasts.push(Beast::new(Species::Needlejaw, p, -4.0)); }
        }
    }
    /// Lowest and highest ground under a hex, as it was before anyone dug.
    pub fn bed(&self, c: Vec2) -> (f32, f32) {
        let pick = |p: Vec2| { let g = ((p + self.half) / CELL).round().max(Vec2::ZERO); let i = (g.y as usize).min(self.n - 1) * self.n + (g.x as usize).min(self.n - 1); if self.raw.is_empty() { self.h[i] } else { self.raw[i] } };
        (0..12).map(|k| { let a = k as f32 * 0.5236; pick(c + Vec2::from_angle(a) * if k % 2 == 0 { 1.15 } else { 0.6 }) }).chain([pick(c)]).fold((f32::MAX, f32::MIN), |b, h| (b.0.min(h), b.1.max(h)))
    }
    /// Something on this hex that has to be cleared away before anyone can build.
    pub fn cluttered(&self, c: Vec2) -> bool { self.houses.iter().any(|h| h.at.xz().distance(c) < h.reach + 1.2) || self.props.iter().any(|p| p.hp > 0 && (p.kind.radius() > 0.0 || p.kind.label().is_some() || p.kind.rise() > 0.0) && p.pos.xz().distance(c) < 1.05 + if p.kind == PropKind::TideGate { 2.6 } else { p.kind.radius() * p.scale }) }
    /// Digs the ground away where decks lie in it. Give every deck that has no other below.
    pub fn carve(&mut self, decks: Vec<(Vec2, f32)>) {
        if decks == self.decks { return; }
        if self.raw.is_empty() { self.raw = if self.whole.is_empty() { self.h.clone() } else { self.whole.clone() }; }
        let was = std::mem::replace(&mut self.h, self.raw.clone());
        for (c, floor) in &decks {
            let g = (*c + self.half) / CELL;
            let (x0, y0) = ((g.x as i32 - 5).max(0) as usize, (g.y as i32 - 5).max(0) as usize);
            for y in y0..(y0 + 11).min(self.n) { for x in x0..(x0 + 11).min(self.n) {
                let away = crate::world::hex_sdf(vec2(x as f32, y as f32) * CELL - self.half, *c);
                let h = &mut self.h[y * self.n + x];
                *h = h.min(floor - 0.13 + (away - 0.15).max(0.0));
            }}
        }
        self.built = decks.iter().map(|d| crate::world::hex_at(d.0)).collect();
        self.piers = decks.iter().filter(|d| self.local(d.0) < -0.2).map(|d| d.0).collect();
        self.decks = decks;
        self.cut += 1;
        if !self.whole.is_empty() { self.whole = self.h.clone(); self.sink_all(); }
        // What stands beside a cut settles into it.
        let old = std::mem::replace(&mut self.h, was);
        let before: Vec<f32> = self.props.iter().map(|p| self.local(p.pos.xz())).collect();
        self.h = old;
        for (k, b) in before.into_iter().enumerate() { let now = self.local(self.props[k].pos.xz()); if now != b && (self.props[k].pos.y - b).abs() < 1.5 { self.props[k].pos.y += now - b; } }
    }
    /// Clears what would stand or graze inside a building.
    pub fn clear_built(&mut self) {
        let built = std::mem::take(&mut self.built);
        let inside = |p: Vec2| built.contains(&crate::world::hex_at(p));
        self.props.retain(|p| p.id == 0 || !inside(p.pos.xz()));
        self.beasts.retain(|b| b.kind == Species::Needlejaw || !inside(b.pos));
        self.built = built;
    }
    pub fn has_deck(&self, p: Vec2) -> bool { !self.built.is_empty() && self.built.contains(&crate::world::hex_at(p)) }
    /// Solid circles to push the player out of (island space).
    pub fn solids(&self) -> impl Iterator<Item = (Vec2, f32, f32)> + '_ {
        self.props.iter().flat_map(|p| {
            let c = p.pos.xz();
            let r = p.kind.radius() * p.scale;
            let leg = Vec2::from_angle(-p.rot) * 1.35 * p.scale;
            let ends = Vec2::from_angle(-p.rot) * 3.5;
            let pair = if p.kind == PropKind::Wreck { [Some((c + ends, 0.9, p.pos.y)), Some((c - ends, 0.9, p.pos.y))] } else if p.kind == PropKind::Arch { [Some((c + leg, 0.45 * p.scale, p.pos.y)), Some((c - leg, 0.45 * p.scale, p.pos.y))] } else if p.kind == PropKind::TideGate { let e = Vec2::from_angle(-p.rot) * crate::world::SPAN; [Some((c + e, 0.40, p.pos.y)), Some((c - e, 0.40, p.pos.y))] } else if p.kind == PropKind::Rib { let e = Vec2::from_angle(-p.rot) * 6.6 * p.scale; [Some((c + e, 0.8, p.pos.y)), Some((c - e, 0.8, p.pos.y))] } else if r > 0.0 { [Some((c, r, p.pos.y)), None] } else { [None, None] };
            pair.into_iter().flatten()
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_island_can_be_explored() {
        for seed in 1..30u32 {
            for b in BIOMES.into_iter().chain(RELICS).chain([Biome::Moorage, Biome::Howl]).chain(BIG) {
                let i = Island::new(seed, seed * 7717, b, Vec2::ZERO);
                let ok = i.reachable();
                let land = i.h.iter().filter(|h| **h > 0.5).count();
                let walk = ok.iter().zip(&i.h).filter(|(o, h)| **o && **h > 0.5).count();
                assert!(land > 1000, "{b:?} {seed}: tiny island {land}");
                assert!(walk * 100 > land * 45, "{b:?} {seed}: only {walk} of {land} reachable");
                let stone = &i.props[0];
                assert!(matches!(stone.kind, PropKind::Stone | PropKind::Trader | PropKind::Needle) && stone.pos.y > 1.5, "{b:?} {seed}: stone at {}", stone.pos.y);
                assert!(i.props.iter().filter(|p| p.kind.label().is_some()).count() > 12);
                for k in [PropKind::AirVent, PropKind::Clam] { assert!(i.props.iter().any(|p| p.kind == k && p.pos.y < -3.0), "{b:?} {seed}: no {k:?}"); }
                assert!(i.beasts.len() >= 4, "{b:?} {seed}: {} animals", i.beasts.len());
                assert!(i.props.iter().any(|p| p.kind == PropKind::Chest && p.pos.y < -1.0), "no sunken capsule");
            }
        }
    }
}

#[cfg(test)]
mod vast_tests {
    use super::*;
    /// Where water at least 1.3 m deep and 9 m wide joins the open sea.
    fn sailable(i: &Island) -> Vec<bool> {
        let n = i.n;
        let deep: Vec<bool> = (0..n * n).map(|k| { let (x, y) = ((k % n) as i32, (k / n) as i32); (0..12).all(|a| { let v = Vec2::from_angle(a as f32 * 0.5236) * 4.5 / CELL; let (x, y) = (x + v.x.round() as i32, y + v.y.round() as i32); x < 0 || y < 0 || x >= n as i32 || y >= n as i32 || i.h[y as usize * n + x as usize] < -1.3 }) && i.h[k] < -1.3 }).collect();
        let mut ok = vec![false; n * n];
        let mut q = vec![0usize];
        ok[0] = true;
        while let Some(k) = q.pop() { for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] { let (x, y) = ((k % n) as i32 + dx, (k / n) as i32 + dy); if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { continue; } let j = y as usize * n + x as usize; if deep[j] && !ok[j] { ok[j] = true; q.push(j); } } }
        ok
    }
    #[test]
    fn mainlands_are_wide_and_open_to_ships() {
        let mut bad = 0;
        for b in VAST { for seed in [3u32, 71, 9001, 123457, 88, 4242] {
            let t = std::time::Instant::now();
            let i = Island::new(1, seed, b, Vec2::ZERO);
            let took = t.elapsed();
            let land = i.h.iter().filter(|h| **h > 0.3).count() as f32 * CELL * CELL;
            let ok = i.reachable();
            let walk = (0..i.n * i.n).filter(|k| ok[*k] && i.h[*k] > 0.3).count() as f32 * CELL * CELL;
            let top = i.h.iter().fold(0.0f32, |a, b| a.max(*b));
            let rim = (0..i.n).flat_map(|k| [k, k * i.n, k + i.n * (i.n - 1), k * i.n + i.n - 1]).map(|k| i.h[k]).fold(f32::MIN, f32::max);
            let level = (0..60 * 60).filter(|k| { let p = vec2((k % 60) as f32 - 30.0, (k / 60) as f32 - 30.0) * 5.6; let (lo, hi) = i.bed(p); lo > 0.6 && hi - lo < 0.5 }).count();
            let sea = sailable(&i);
            let inner = (0..i.n * i.n).filter(|k| sea[*k] && (vec2((k % i.n) as f32, (k / i.n) as f32) * CELL - i.half).length() < 45.0).count() as f32 * CELL * CELL;
            println!("ok: {b:?} {seed}: land {land:.0} m2, walk {:.0}%, top {top:.0} m, stone {:.0} m, rim {rim:.1}, level {:.0}%, inner water {inner:.0} m2, houses {}, mines {}, props {}, beasts {}, {took:?}", 100.0 * walk / land, i.props[0].pos.y, level as f32 * 5.6 * 5.6 / land * 100.0, i.houses.len(), i.mouths.len(), i.props.len(), i.beasts.len());
            if !(land > 62_000.0 && walk > land * 0.72 && rim < -9.0 && inner > 600.0 && i.houses.len() >= 7 && level > 300) { bad += 1; }
        }}
        let g = Island::new(1, 3, Biome::Highmeadow, Vec2::ZERO);
        println!("ok: a great island has {:.0} m2", g.h.iter().filter(|h| **h > 0.3).count() as f32 * CELL * CELL);
        assert_eq!(bad, 0);
    }
}
