//! Where everything lies. The sea is endless: each cell of a wide grid holds at most one place, worked out from the world's seed.
use crate::island::{Biome, BIG, BIOMES, RELICS, VAST};
use glam::*;

/// Metres between neighbouring cells of the chart.
pub const CELL: f32 = 440.0;
pub type Cell = (i32, i32);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Isle(Biome), Gyre }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Site { pub cell: Cell, pub at: Vec2, pub what: Place, pub seed: u32 }
impl Site {
    pub fn relic(&self) -> bool { matches!(self.what, Place::Isle(b) if RELICS.contains(&b)) }
    /// Half its width beyond that of a plain island: great islands are seen from further off.
    pub fn wide(&self) -> f32 { match self.what { Place::Isle(b) => b.half() - 60.0, Place::Gyre => 0.0 } }
    pub fn big(&self) -> bool { self.wide() > 0.0 }
    /// An old gate of the toll road was raised here.
    pub fn gated(&self) -> bool { let Place::Isle(b) = self.what else { return false }; self.cell == (0, 0) || b.big() || b == Biome::Moorage || BIOMES.contains(&b) && unit(self.seed, self.cell, 11) < 0.34 }
    pub fn kind(&self) -> String { match self.what { Place::Isle(b) => format!("{b:?}"), Place::Gyre => "Gyre".into() } }
}
fn mix(seed: u32, c: Cell, n: u32) -> u32 {
    let mut h = seed ^ (c.0 as u32).wrapping_mul(0x9E37_79B1) ^ (c.1 as u32).wrapping_mul(0x85EB_CA77) ^ n.wrapping_mul(0xC2B2_AE3D);
    for _ in 0..2 { h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D); h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39); }
    h ^ (h >> 15)
}
fn unit(seed: u32, c: Cell, n: u32) -> f32 { (mix(seed, c, n) >> 8) as f32 / 16_777_216.0 }
/// The old places lie round the start at growing distances, the Howl beyond them, the Moorage close by.
pub fn landmarks(seed: u32) -> Vec<(Cell, Biome)> {
    let base = unit(seed, (0, 0), 90) * std::f32::consts::TAU;
    let ring = |turn: f32, d: f32| { let v = Vec2::from_angle(base + turn) * d; (v.x.round() as i32, v.y.round() as i32) };
    let mut out: Vec<(Cell, Biome)> = RELICS.iter().enumerate().map(|(k, _)| {
        let which = RELICS[(k + mix(seed, (0, 0), 91) as usize % 5) % 5];
        (ring(k as f32 * 1.2566, [2.0, 3.0, 2.6, 4.0, 3.4][k]), which)
    }).collect();
    out.push((ring(0.63, 6.2), Biome::Howl));
    out.push((ring(2.0, 1.0), Biome::Moorage));
    out.push((ring(4.2, 1.0), Biome::Highmeadow));
    out
}
/// Whether a mainland fills this cell. Of two that would lie side by side only one is there.
fn broad(seed: u32, c: Cell) -> bool {
    let want = |c: Cell| c.0.abs().max(c.1.abs()) > 1 && { let r = unit(seed, c, 3); (0.66..0.71).contains(&r) || r >= 0.95 };
    want(c) && (-1..=1).all(|x| (-1..=1).all(|y| { let o = (c.0 + x, c.1 + y); (x, y) == (0, 0) || !want(o) || (mix(seed, c, 8), c) < (mix(seed, o, 8), o) }))
}
pub fn site(seed: u32, c: Cell) -> Option<Site> {
    let u = |n| unit(seed, c, n);
    let put = |what, at| Some(Site { cell: c, at, what, seed: mix(seed, c, 7) });
    // The first island lies just off the raft's drift.
    if c == (0, 0) { return put(Place::Isle(Biome::Bellgrove), vec2(50.0, -125.0)); }
    let at = vec2(c.0 as f32, c.1 as f32) * CELL + vec2(u(1) - 0.5, u(2) - 0.5) * 90.0;
    if let Some((_, b)) = landmarks(seed).into_iter().find(|l| l.0 == c) { return put(Place::Isle(b), at); }
    let near = c.0.abs().max(c.1.abs()) <= 1;
    let roll = u(3);
    let plain = Place::Isle(BIOMES[(mix(seed, c, 4) % 7) as usize]);
    match roll {
        r if !near && r < 0.24 => put(Place::Isle(BIG[(mix(seed, c, 5) % 3) as usize]), at),
        r if near || r < 0.66 => put(plain, at),
        // Mainlands rose where there was open sea or a whirlpool, so nothing anybody built has moved.
        _ if broad(seed, c) => put(Place::Isle(VAST[(mix(seed, c, 6) % 2) as usize]), at),
        r if r < 0.76 => put(Place::Gyre, at),
        r if r < 0.83 => put(Place::Isle(Biome::Moorage), at),
        r if r < 0.95 => put(Place::Isle(Biome::Bluehole), at),
        _ => None,
    }
}
/// The mainland nearest to where the raft first drifted.
pub fn mainland(seed: u32) -> Option<Cell> { around(seed, Vec2::ZERO, 5).into_iter().find(|s| matches!(s.what, Place::Isle(b) if b.vast())).map(|s| s.cell) }
pub fn cell_of(p: Vec2) -> Cell { let q = (p / CELL).round(); (q.x as i32, q.y as i32) }
/// Every place within `far` cells, nearest first.
pub fn around(seed: u32, p: Vec2, far: i32) -> Vec<Site> {
    let c = cell_of(p);
    let mut v: Vec<Site> = (-far..=far).flat_map(|y| (-far..=far).map(move |x| (c.0 + x, c.1 + y))).filter_map(|c| site(seed, c)).collect();
    v.sort_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mainlands_keep_apart() {
        let (mut n, mut far) = (0, 0.0f32);
        for seed in 1..300u32 {
            let c = mainland(seed).expect("every world has one");
            far = far.max(site(seed, c).unwrap().at.length());
            for s in around(seed, Vec2::ZERO, 6).into_iter().filter(|s| matches!(s.what, Place::Isle(b) if b.vast())) {
                n += 1;
                for o in around(seed, s.at, 1).iter().filter(|o| o.cell != s.cell) { assert!(o.at.distance(s.at) - 178.0 - if o.big() { 105.0 } else { 40.0 } > 40.0, "seed {seed}: {s:?} {o:?}"); }
            }
        }
        println!("ok: {:.1} mainlands within six cells, the nearest never beyond {far:.0} m", n as f32 / 299.0);
    }
    #[test]
    fn every_world_has_all_places_well_apart() {
        for seed in 1..400u32 {
            let l = landmarks(seed);
            for (n, a) in l.iter().enumerate() {
                assert!(a.0 != (0, 0));
                assert!(l[n + 1..].iter().all(|b| b.0 != a.0), "seed {seed}: two places in {:?}", a.0);
                assert!(matches!(site(seed, a.0).unwrap().what, Place::Isle(b) if b == a.1));
            }
            for s in around(seed, Vec2::ZERO, 3) {
                assert!(around(seed, s.at, 1).iter().all(|o| o.cell == s.cell || o.at.distance(s.at) > 240.0), "seed {seed}: crowded");
            }
        }
    }
}
