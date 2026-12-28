//! Models for the old buildings on the islands. Each is a part, such as a length of wall or a slope of slates;
//! `plans` puts them together into houses and towers.
use crate::mesh::*;
use crate::util::Rng;
use glam::*;
use std::f32::consts::{PI, TAU};

/// Width of a length of wall, its height, and half its thickness.
pub const WIDE: f32 = 1.2;
pub const TALL: f32 = 2.7;
pub const THICK: f32 = 0.17;
/// Sides of a round tower, and the distance from its middle to its walls.
pub const SIDES: usize = 14;
pub const ROUND: f32 = 2.62;
/// Width and rise of the gable model.
pub const GABLE: (f32, f32) = (3.6, 1.55);

const W: Vec3 = Vec3::ONE;
const STONE: Vec3 = Vec3::new(1.02, 1.0, 0.95);
const WOOD: Vec3 = Vec3::new(0.62, 0.46, 0.33);
const PALE: Vec3 = Vec3::new(1.05, 0.88, 0.68);
const STRAW: Vec3 = Vec3::new(1.30, 1.06, 0.66);
const PAPER: Vec3 = Vec3::new(1.22, 1.12, 0.90);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }

/// Stones in courses between two sides, from `y0` up to `y1`, or to `top` where that is lower. Joints do not line up.
fn courses(m: &mut Mb, rng: &mut Rng, (x0, x1): (f32, f32), (y0, y1): (f32, f32), step: f32, half: f32, top: &dyn Fn(f32) -> f32) {
    let rows = ((y1 - y0) / step).round().max(1.0);
    let step = (y1 - y0) / rows;
    for r in 0..rows as usize {
        let y = y0 + (r as f32 + 0.5) * step;
        let mut x = x0;
        while x < x1 - 0.02 {
            let mut l = step * (0.95 + 1.15 * rng.f());
            if x1 - x - l < step * 0.55 { l = x1 - x; }
            let c = x + l * 0.5;
            if y - step * 0.3 < top(c) {
                let g = 0.70 + 0.44 * rng.f();
                m.set(ROCK, STONE * vec3(g, g * (0.96 + 0.07 * rng.f()), g * (0.94 + 0.09 * rng.f())));
                let d = half * (0.93 + 0.17 * rng.f());
                // The last stone under a broken edge sits askew.
                let loose = y + step * 0.8 > top(c);
                m.at(mv(c, y, 0.0) * if loose { ry((rng.f() - 0.5) * 0.35) * rz((rng.f() - 0.5) * 0.16) } else { Mat4::IDENTITY }, |m| m.cube(Vec3::ZERO, vec3(l * 0.5 - 0.005, step * 0.5 - 0.005, d), 0.020));
            }
            x += l;
        }
    }
}
/// What shows between the stones.
fn mortar(m: &mut Mb, (x0, x1): (f32, f32), (y0, y1): (f32, f32), half: f32) {
    m.set(ROCK, vec3(0.60, 0.57, 0.52));
    m.cube(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), vec3((x1 - x0) * 0.5 - 0.004, (y1 - y0) * 0.5 - 0.006, half * 0.86), 0.0);
}
fn board(m: &mut Mb, c: Vec3, h: Vec3, g: f32) { m.set(TIMBER, WOOD * g); m.cube(c, h, h.min_element().min(0.02) * 0.4); }
fn beam(m: &mut Mb, a: Vec3, b: Vec3, r: f32, g: f32) {
    let d = b - a;
    m.set(TIMBER, WOOD * g);
    m.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::X, d.normalize_or(Vec3::X)), (a + b) * 0.5), |m| m.cube(Vec3::ZERO, vec3(d.length() * 0.5, r, r * 0.86), 0.012));
}

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 6151 + 29);
    let w = WIDE * 0.5;
    m.scale = 0.75;
    match id {
        Id::RWall => {
            mortar(m, (-w, w), (0.0, TALL), THICK);
            courses(m, &mut rng, (-w, w), (0.0, TALL), 0.30, THICK, &|_| 9.0);
        }
        Id::RBroken => {
            // Fallen away towards +x.
            let top = |x: f32| 2.45 - (x + w) * 1.15 + (x * 9.0).sin() * 0.16;
            mortar(m, (-w, 0.0), (0.0, 1.55), THICK);
            mortar(m, (0.0, w), (0.0, 0.95), THICK);
            courses(m, &mut rng, (-w, w), (0.0, TALL), 0.30, THICK, &top);
            m.set(MOSS, vec3(0.8, 1.0, 0.7));
            for k in 0..7 { let x = -w + 0.12 + 0.16 * k as f32; m.ball(vec3(x, top(x) - 0.03 - 0.14 * rng.f(), 0.06 * (rng.f() - 0.5)), vec3(0.11, 0.05, 0.12), 8); }
        }
        Id::RLow => {
            let top = |x: f32| 0.72 + (x * 7.0).sin() * 0.20;
            mortar(m, (-w, w), (0.0, 0.52), THICK);
            courses(m, &mut rng, (-w, w), (0.0, 1.2), 0.30, THICK, &top);
        }
        Id::RWindow => {
            let (o, lo, hi) = (0.33, 1.0, 1.95);
            mortar(m, (-w, w), (0.0, lo), THICK);
            mortar(m, (-w, w), (hi + 0.10, TALL), THICK);
            for s in [-1.0f32, 1.0] { let (a, b) = if s < 0.0 { (-w, -o) } else { (o, w) }; mortar(m, (a, b), (lo, hi + 0.1), THICK); courses(m, &mut rng, (a, b), (lo, hi), 0.24, THICK, &|_| 9.0); }
            courses(m, &mut rng, (-w, w), (0.0, lo), 0.30, THICK, &|_| 9.0);
            courses(m, &mut rng, (-w, w), (hi + 0.18, TALL), 0.30, THICK, &|_| 9.0);
            m.set(ROCK, STONE * 1.18);
            m.cube(vec3(0.0, lo + 0.015, 0.0), vec3(o + 0.12, 0.05, THICK + 0.07), 0.02);
            m.cube(vec3(0.0, hi + 0.09, 0.0), vec3(o + 0.14, 0.09, THICK + 0.03), 0.025);
            for s in [-1.0f32, 1.0] { for k in 0..4 { let long = 0.028 * (k % 2) as f32; m.set(ROCK, STONE * (0.95 + 0.25 * rng.f())); m.cube(vec3(s * (o + 0.045 + long), lo + 0.065 + 0.118 + 0.235 * k as f32 * 0.96, 0.0), vec3(0.055 + long, 0.110, THICK + 0.020), 0.016); } }
            // A leaded frame with a few panes left in it.
            m.set(IRON, vec3(0.55, 0.50, 0.46));
            for x in [-0.32f32, -0.107, 0.107, 0.32] { m.rod(vec3(x, lo + 0.05, 0.0), vec3(x, hi, 0.0), 0.010); }
            for y in [0.08f32, 0.31, 0.54, 0.77] { m.rod(vec3(-o, lo + y, 0.0), vec3(o, lo + y, 0.0), 0.010); }
            for (x, y) in [(-0.213f32, 0.195f32), (0.0, 0.425), (0.213, 0.195), (-0.213, 0.655)] { m.set(GLASS, vec3(0.62, 0.95, 0.90)); m.emi = 0.05; m.cube(vec3(x, lo + y, 0.0), vec3(0.098, 0.105, 0.004), 0.0); }
        }
        Id::RDoorway => {
            let o = 0.49;
            for s in [-1.0f32, 1.0] {
                let mut y = 0.0;
                for k in 0..8 { let h = 0.20 + 0.05 * (k % 2) as f32; m.set(ROCK, STONE * (0.95 + 0.25 * rng.f())); m.cube(vec3(s * (o + 0.055 - 0.02 * (k % 2) as f32), y + h * 0.5, 0.0), vec3(0.085 + 0.02 * (k % 2) as f32, h * 0.5 - 0.005, THICK + 0.035), 0.018); y += h; }
            }
            // An arch of wedges over it.
            for k in 0..9 {
                let a = PI * (k as f32 + 0.5) / 9.0;
                let g = if k == 4 { 1.30 } else { 0.95 + 0.25 * rng.f() };
                m.set(ROCK, STONE * g);
                m.at(mv(a.cos() * (o + 0.10), 1.78 + a.sin() * 0.46, 0.0) * rz(a - PI * 0.5), |m| m.cube(Vec3::ZERO, vec3(0.098, if k == 4 { 0.16 } else { 0.125 }, THICK + 0.04), 0.018));
            }
            mortar(m, (-w, w), (2.36, TALL), THICK);
            courses(m, &mut rng, (-w, w), (2.36, TALL), 0.17, THICK, &|_| 9.0);
            for s in [-1.0f32, 1.0] { m.set(ROCK, STONE * 0.9); m.cube(vec3(s * 0.52, 2.16, 0.0), vec3(0.09, 0.19, THICK), 0.02); }
        }
        Id::RQuoin => for r in 0..9 {
            let (y, long) = (0.15 + 0.30 * r as f32, r % 2 == 0);
            m.set(ROCK, STONE * (0.95 + 0.28 * rng.f()));
            m.cube(vec3(0.0, y, 0.0), vec3(if long { 0.25 } else { 0.20 }, 0.145, if long { 0.20 } else { 0.25 }), 0.024);
        },
        Id::RPlinth => {
            mortar(m, (-w, w), (-1.70, 0.0), 0.22);
            courses(m, &mut rng, (-w, w), (-1.70, -0.10), 0.40, 0.24, &|_| 9.0);
            m.set(ROCK, STONE * 1.05);
            m.cube(vec3(0.0, -0.05, 0.0), vec3(w, 0.05, 0.28), 0.018);
        }
        Id::RFlag => {
            m.set(SAND, vec3(0.55, 0.50, 0.44));
            m.cube(vec3(0.0, -0.085, 0.0), vec3(w, 0.065, w), 0.0);
            for (x0, z0, x1, z1) in [(-0.6f32, -0.6f32, 0.02f32, -0.12f32), (0.02, -0.6, 0.6, -0.25), (-0.6, -0.12, -0.22, 0.6), (-0.22, -0.12, 0.24, 0.22), (0.24, -0.25, 0.6, 0.22), (-0.22, 0.22, 0.6, 0.6)] {
                m.set(ROCK, STONE * (0.82 + 0.36 * rng.f()));
                m.at(mv((x0 + x1) * 0.5, -0.035 + 0.012 * (rng.f() - 0.5), (z0 + z1) * 0.5) * rx((rng.f() - 0.5) * 0.02), |m| m.cube(Vec3::ZERO, vec3((x1 - x0) * 0.5 - 0.012, 0.035, (z1 - z0) * 0.5 - 0.012), 0.014));
            }
        }
        Id::RDisc => {
            // The floor of a round room: rings of flags cut to the curve.
            m.set(SAND, vec3(0.55, 0.50, 0.44));
            m.lathe(&[(0.0, -0.15), (ROUND, -0.15), (ROUND, -0.045), (0.0, -0.045)], SIDES * 2, false, 0.0);
            let rings = [(0.0f32, 0.48f32, 1usize), (0.48, 1.10, 7), (1.10, 1.78, 12), (1.78, ROUND + 0.02, 18)];
            for (r0, r1, n) in rings {
                if n == 1 { m.set(ROCK, STONE * 1.12); m.lathe(&[(0.0, 0.0), (r1 - 0.02, 0.0), (r1 - 0.008, -0.012), (r1 - 0.008, -0.07), (0.0, -0.07)], 18, false, 0.0); continue; }
                let turn = rng.f() * TAU;
                for k in 0..n {
                    m.set(ROCK, STONE * (0.82 + 0.36 * rng.f()));
                    let y = 0.010 * (rng.f() - 0.5) - 0.004;
                    let gap = 0.012 / r0;
                    let (a0, a1) = (turn + TAU * k as f32 / n as f32 + gap, turn + TAU * (k + 1) as f32 / n as f32 - gap);
                    let p = |a: f32, r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
                    for j in 0..3 {
                        let (b0, b1) = (a0 + (a1 - a0) * j as f32 / 3.0, a0 + (a1 - a0) * (j + 1) as f32 / 3.0);
                        let (i, o) = (r0 + 0.012, r1 - 0.012);
                        m.poly(&[p(b0, i, y), p(b1, i, y), p(b1, o, y), p(b0, o, y)]);
                        m.poly(&[p(b0, o, y), p(b1, o, y), p(b1, o, -0.07), p(b0, o, -0.07)]);
                        m.poly(&[p(b1, i, y), p(b0, i, y), p(b0, i, -0.07), p(b1, i, -0.07)]);
                    }
                    for (a, turned) in [(a0, true), (a1, false)] { let q = [p(a, r0 + 0.012, y), p(a, r1 - 0.012, y), p(a, r1 - 0.012, -0.07), p(a, r0 + 0.012, -0.07)]; m.poly(&if turned { q } else { [q[3], q[2], q[1], q[0]] }); }
                }
            }
            // The foot it stands on, down into the ground.
            for k in 0..SIDES {
                let a = TAU * k as f32 / SIDES as f32;
                let hl = (ROUND + 0.06) * (PI / SIDES as f32).tan();
                m.at(ry(a) * mv(0.0, 0.0, ROUND + 0.06), |m| courses(m, &mut rng, (-hl, hl), (-1.70, -0.02), 0.40, 0.22, &|_| 9.0));
            }
        }
        Id::RStoop => {
            // Worn steps down from a door: along +z, 1.9 long and 1.5 down.
            for k in 0..6 {
                let (y, z) = (-0.02 - 0.25 * k as f32, 0.16 + 0.32 * k as f32);
                m.set(ROCK, STONE * (0.92 + 0.26 * rng.f()));
                m.at(mv(0.03 * (rng.f() - 0.5), y - 0.13, z) * ry((rng.f() - 0.5) * 0.03), |m| m.cube(Vec3::ZERO, vec3(0.64, 0.13, 0.19), 0.028));
                m.set(ROCK, STONE * 0.72);
                m.cube(vec3(0.0, y - 0.60, z + 0.02), vec3(0.58, 0.36, 0.17), 0.0);
            }
            for s in [-1.0f32, 1.0] { for k in 0..4 { let (y, z) = (-0.06 - 0.37 * k as f32, 0.24 + 0.47 * k as f32); m.set(ROCK, STONE * (0.80 + 0.3 * rng.f())); m.at(mv(s * 0.76, y - 0.20, z) * ry((rng.f() - 0.5) * 0.12), |m| m.cube(Vec3::ZERO, vec3(0.11, 0.30, 0.22), 0.03)); } }
        }
        // What a panel of the roof is from far off.
        Id::FarSlates => for r in 0..2 { let g = 0.50 + 0.10 * r as f32; m.set(ROCK, vec3(g * 0.92, g, g * 1.10)); m.at(mv(0.0, 0.0, 0.24 - 0.5 * r as f32) * rx(0.05), |m| m.cube(Vec3::ZERO, vec3(w, 0.03, 0.27), 0.0)); },
        Id::FarThatch => { m.set(ROPE, STRAW * 0.85); m.cube(vec3(0.0, 0.03, 0.0), vec3(w, 0.10, 0.52), 0.0); }
        Id::Coffer => {
            // An oak chest bound with iron; its lid is a model of its own.
            let (x, z, h) = (0.40f32, 0.24f32, 0.34f32);
            for s in [-1.0f32, 1.0] {
                for k in 0..3 { board(m, vec3(0.0, 0.06 + 0.095 * k as f32 + 0.045, s * z), vec3(x, 0.045, 0.016), 0.85 + 0.12 * ((k * 2 + (s > 0.0) as usize) % 3) as f32); }
                board(m, vec3(s * x, 0.05 + h * 0.5 - 0.02, 0.0), vec3(0.016, h * 0.5 - 0.02, z), 0.85);
            }
            board(m, vec3(0.0, 0.055, 0.0), vec3(x, 0.014, z), 0.55);
            m.set(IRON, vec3(0.62, 0.56, 0.50));
            for sx in [-0.30f32, 0.30] { for s in [-1.0f32, 1.0] { m.cube(vec3(sx, 0.19, s * (z + 0.018)), vec3(0.028, 0.155, 0.006), 0.003); for y in [0.08f32, 0.30] { m.ball(vec3(sx, y, s * (z + 0.026)), Vec3::splat(0.012), 6); } } }
            for sx in [-1.0f32, 1.0] { for s in [-1.0f32, 1.0] { m.cube(vec3(sx * x, 0.19, s * z), vec3(0.028, 0.165, 0.028), 0.006); m.ball(vec3(sx * 0.36, 0.02, s * 0.20), vec3(0.034, 0.024, 0.034), 8); } m.ring(vec3(sx * (x + 0.026), 0.22, 0.0), 0.050, 0.009, 14, Vec3::X); }
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.255, z + 0.024), vec3(0.055, 0.065, 0.010), 0.006);
            // Cloth lining, for when it stands open.
            m.set(LINEN, vec3(0.42, 0.16, 0.14));
            m.cube(vec3(0.0, 0.085, 0.0), vec3(x - 0.03, 0.018, z - 0.03), 0.008);
        }
        Id::CofferLid => {
            // Hinge along x at the back, lid reaching towards +z.
            let (x, z) = (0.415f32, 0.255f32);
            for k in 0..6 {
                let a = PI * (k as f32 + 0.5) / 6.0;
                m.set(TIMBER, WOOD * (0.88 + 0.14 * (k * 2 % 3) as f32));
                m.at(mv(0.0, a.sin() * 0.135, z - a.cos() * z) * rx((0.135 * a.cos()).atan2(z * a.sin()) * -1.0), |m| m.cube(Vec3::ZERO, vec3(x, 0.013, 0.068), 0.005));
            }
            for s in [-1.0f32, 1.0] { board(m, vec3(s * (x - 0.012), 0.045, z), vec3(0.012, 0.045, z * 0.88), 0.8); }
            m.set(IRON, vec3(0.62, 0.56, 0.50));
            for sx in [-0.30f32, 0.0, 0.30] { let line: Vec<Vec3> = (0..=10).map(|k| { let a = PI * k as f32 / 10.0; vec3(sx, a.sin() * 0.152, z - a.cos() * (z + 0.010)) }).collect(); m.tube(&line, &[0.017], 6); }
            m.set(COPPER, W);
            m.cube(vec3(0.0, -0.005, z * 2.0 + 0.012), vec3(0.030, 0.050, 0.010), 0.005);
        }
        Id::Brick => { m.set(ROCK, STONE * 0.92); m.cube(Vec3::ZERO, Vec3::ONE, 0.0); }
        Id::RGable => {
            let (half, rise) = (GABLE.0 * 0.5, GABLE.1);
            let line = move |x: f32| rise * (1.0 - x.abs() / half);
            m.set(ROCK, vec3(0.60, 0.57, 0.52));
            for z in [-THICK * 0.86, THICK * 0.86] { let p = [vec3(-half + 0.1, 0.0, z), vec3(half - 0.1, 0.0, z), vec3(0.0, rise - 0.1, z)]; m.poly(&if z > 0.0 { p } else { [p[1], p[0], p[2]] }); }
            let rows = 6;
            for r in 0..rows {
                let y = (r as f32 + 0.5) * rise / rows as f32;
                let reach = half * (1.0 - y / rise) + 0.04;
                let mut x = -reach;
                while x < reach - 0.02 {
                    let mut l = 0.27 + 0.33 * rng.f();
                    if reach - x - l < 0.16 { l = reach - x; }
                    let c = x + l * 0.5;
                    // Round light in the middle.
                    if vec2(c, y - 0.55).length() > 0.30 { let g = 0.72 + 0.42 * rng.f(); m.set(ROCK, STONE * g); m.cube(vec3(c, y, 0.0), vec3(l * 0.5 - 0.005, rise / rows as f32 * 0.5 - 0.005, THICK * (0.95 + 0.12 * rng.f())), 0.02); }
                    x += l;
                }
            }
            m.set(ROCK, STONE * 1.15);
            for k in 0..12 { let a = TAU * k as f32 / 12.0; m.at(mv(a.cos() * 0.27, 0.55 + a.sin() * 0.27, 0.0) * rz(a), |m| m.cube(Vec3::ZERO, vec3(0.06, 0.066, THICK + 0.03), 0.014)); }
            m.set(GLASS, vec3(0.62, 0.95, 0.90));
            m.emi = 0.10;
            for z in [-THICK * 0.90, THICK * 0.90] { let mut p: Vec<Vec3> = (0..12).map(|k| { let a = TAU * k as f32 / 12.0; vec3(a.cos() * 0.255, 0.55 + a.sin() * 0.255, z) }).collect(); if z < 0.0 { p.reverse(); } m.poly(&p); }
            m.set(IRON, vec3(0.55, 0.50, 0.46));
            for a in [0.0f32, PI * 0.5] { let d = vec3(a.cos(), a.sin(), 0.0) * 0.25; for z in [-THICK, THICK] { m.rod(vec3(0.0, 0.55, z * 0.92) - d, vec3(0.0, 0.55, z * 0.92) + d, 0.010); } }
            // Coping up both sides.
            for s in [-1.0f32, 1.0] { for k in 0..7 { let t = (k as f32 + 0.5) / 7.0; let x = s * half * (1.0 - t); m.set(ROCK, STONE * (1.0 + 0.2 * rng.f())); m.at(mv(x, line(x) + 0.05, 0.0) * rz(-s * (rise / half).atan()), |m| m.cube(Vec3::ZERO, vec3(0.165, 0.045, THICK + 0.07), 0.016)); } }
        }
        Id::RSlates => {
            // One panel: 1.2 wide, 1.0 up the slope along -z, lying level.
            for z in [-0.36f32, 0.0, 0.36] { board(m, vec3(0.0, -0.045, z), vec3(w, 0.016, 0.05), 0.85); }
            for r in 0..4 { for k in 0..5 {
                if rng.f() < 0.07 { continue; }
                let g = 0.42 + 0.26 * rng.f();
                m.set(ROCK, vec3(g * 0.92, g, g * 1.10));
                let x = -w + 0.12 + 0.24 * k as f32 + if r % 2 == 1 { 0.05 } else { -0.05 };
                let slip = if rng.f() < 0.10 { 0.09 } else { 0.0 };
                m.at(mv(x.clamp(-w + 0.115, w - 0.115), 0.012, 0.40 - 0.25 * r as f32 + slip) * rx(0.055) * ry((rng.f() - 0.5) * 0.06), |m| m.cube(Vec3::ZERO, vec3(0.115, 0.011, 0.175), 0.005));
            }}
        }
        Id::RThatch => {
            m.set(ROPE, STRAW * 0.72);
            m.cube(vec3(0.0, 0.02, 0.0), vec3(w, 0.075, 0.52), 0.02);
            for r in 0..3 { for k in 0..9 {
                let x = -w + 0.067 + 0.133 * k as f32;
                m.set(ROPE, STRAW * (0.78 + 0.42 * rng.f()));
                let z = 0.52 - 0.34 * r as f32 + 0.07 * (rng.f() - 0.5);
                m.tube(&[vec3(x, 0.10, z - 0.40), vec3(x + 0.02 * (rng.f() - 0.5), 0.125, z - 0.10), vec3(x + 0.04 * (rng.f() - 0.5), 0.055, z + 0.05)], &[0.075, 0.080, 0.035], 6);
            }}
        }
        Id::RBeam => { m.set(TIMBER, WOOD); m.cube(Vec3::ZERO, vec3(0.5, 0.065, 0.05), 0.010); }
        Id::RTread => {
            // A step let into the wall: long side along x, wall at +z.
            m.set(ROCK, STONE * 1.08);
            m.cube(vec3(0.0, -0.06, 0.0), vec3(0.33, 0.06, 0.54), 0.018);
            m.set(ROCK, STONE * 0.85);
            m.cube(vec3(0.0, -0.19, 0.30), vec3(0.16, 0.08, 0.24), 0.02);
        }
        Id::RWedge => {
            // One side of a round floor, from near the middle (z 0.35) out to the wall.
            let (a, b) = (0.35f32, ROUND - 0.12);
            let half = |z: f32| z * (PI / SIDES as f32).tan() + 0.004;
            for (k, y) in [(0, 0.0f32), (1, -0.10)] {
                let n = if k == 0 { 5 } else { 1 };
                for j in 0..n {
                    let (z0, z1) = (a + (b - a) * j as f32 / n as f32, a + (b - a) * (j + 1) as f32 / n as f32 - if n > 1 { 0.012 } else { 0.0 });
                    m.set(TIMBER, WOOD * if k == 0 { 0.95 + 0.35 * rng.f() } else { 0.6 });
                    let q = [vec3(-half(z0), y, z0), vec3(-half(z1), y, z1), vec3(half(z1), y, z1), vec3(half(z0), y, z0)];
                    if k == 0 { m.poly(&q); let d = Vec3::Y * -0.10; m.poly(&[q[1], q[1] + d, q[2] + d, q[2]]); m.poly(&[q[3], q[3] + d, q[0] + d, q[0]]); m.poly(&[q[0], q[0] + d, q[1] + d, q[1]]); m.poly(&[q[2], q[2] + d, q[3] + d, q[3]]); } else { m.poly(&[q[3], q[2], q[1], q[0]]); }
                }
            }
            board(m, vec3(0.0, -0.16, (a + b) * 0.5), vec3(0.05, 0.07, (b - a) * 0.5), 0.8);
        }
        Id::RPew => {
            board(m, vec3(0.0, 0.42, 0.0), vec3(0.62, 0.022, 0.16), 1.0);
            board(m, vec3(0.0, 0.72, 0.17), vec3(0.62, 0.13, 0.016), 0.95);
            for x in [-0.56f32, 0.56] { board(m, vec3(x, 0.21, 0.02), vec3(0.028, 0.21, 0.15), 0.85); board(m, vec3(x, 0.63, 0.165), vec3(0.028, 0.24, 0.022), 0.85); }
        }
        Id::RSails => {
            m.set(TIMBER, WOOD * 0.9);
            m.cube(Vec3::ZERO, vec3(0.17, 0.17, 0.22), 0.03);
            for k in 0..4 { m.at(rz(TAU * k as f32 / 4.0 + 0.3), |m| {
                beam(m, vec3(0.1, 0.0, 0.0), vec3(3.3, 0.0, 0.0), 0.055, 0.9);
                let len = [3.2f32, 2.3, 3.2, 1.5][k];
                for j in 0..8 { let x = 0.75 + 0.33 * j as f32; if x > len { break; } beam(m, vec3(x, 0.05, 0.02), vec3(x, 0.62, 0.02), 0.018, 0.8); }
                for y in [0.32f32, 0.62] { beam(m, vec3(0.70, y, 0.02), vec3(len, y, 0.02), 0.018, 0.8); }
                // What is left of the cloth.
                m.set(LINEN, vec3(0.86, 0.80, 0.68));
                m.sway = 0.35;
                let to = 0.75 + (len - 0.9) * [0.9f32, 0.35, 0.65, 0.5][k];
                m.poly(&[vec3(0.75, 0.06, 0.05), vec3(to, 0.06, 0.05), vec3(to - 0.28, 0.60, 0.05), vec3(0.75, 0.60, 0.05)]);
                m.poly(&[vec3(0.75, 0.60, 0.046), vec3(to - 0.28, 0.60, 0.046), vec3(to, 0.06, 0.046), vec3(0.75, 0.06, 0.046)]);
            }); }
        }
        Id::RMillstone => {
            m.set(ROCK, STONE * 0.92);
            m.at(mv(0.0, 0.0, 0.0), |m| m.lathe(&[(0.0, 0.0), (0.78, 0.0), (0.80, 0.04), (0.80, 0.30), (0.76, 0.34), (0.0, 0.34)], 26, false, 0.0));
            m.set(ROCK, STONE * 1.10);
            m.at(mv(0.03, 0.37, 0.02) * rz(0.02), |m| m.lathe(&[(0.12, 0.0), (0.68, 0.0), (0.71, 0.04), (0.71, 0.24), (0.66, 0.29), (0.14, 0.29), (0.12, 0.0)], 26, false, 0.0));
            beam(m, vec3(0.0, 0.3, 0.0), vec3(0.0, 2.6, 0.0), 0.075, 0.9);
            m.set(TIMBER, WOOD * 0.95);
            m.at(mv(0.0, 1.95, 0.0), |m| m.lathe(&[(0.10, -0.06), (0.62, -0.06), (0.62, 0.06), (0.10, 0.06)], 20, true, 0.0));
            for k in 0..20 { let a = TAU * (k as f32 + 0.5) / 20.0; m.set(TIMBER, PALE * 0.8); m.rod(vec3(a.cos() * 0.55, 1.86, a.sin() * 0.55), vec3(a.cos() * 0.55, 1.72, a.sin() * 0.55), 0.026); }
        }
        Id::RHull => {
            // A rowing boat, bottom up on two trestles. Keel along x, bow at +x, square stern at -x; planks lap like slates.
            let (n, len) = (12, 1.75f32);
            let rib = |t: f32| { let k = if t > 0.0 { (1.0 - t.powf(2.3)).max(0.0) } else { 1.0 - 0.34 * t * t }; ((0.60 * k.powf(0.85)).max(0.02), 0.44 + 0.10 * t.max(0.0).powi(2)) };
            let p = |t: f32, u: f32, off: f32| { let (b, d) = rib(t); let a = u * PI * 0.5; vec3(t * len, 0.62 + d * a.cos().max(0.0).powf(0.62) - 0.02 * t * t + off * a.cos(), (b + off * b.min(0.2) * 5.0) * a.sin().max(0.0).powf(0.85)) };
            for s in [-1.0f32, 1.0] { for r in 0..6 {
                let g = 0.80 + 0.12 * rng.f();
                let paint = if r == 5 { vec3(0.42, 0.78, 0.74) } else { vec3(0.92, 0.86, 0.74) } * g;
                for j in 0..n {
                    if s > 0.0 && r == 3 && (j == 5 || j == 6) { continue; }
                    let (t0, t1) = (-1.0 + 2.0 * j as f32 / n as f32, -1.0 + 2.0 * (j + 1) as f32 / n as f32);
                    let (u0, u1) = (r as f32 / 6.0, (r + 1) as f32 / 6.0);
                    let side = |v: Vec3| vec3(v.x, v.y, v.z * s);
                    let q = [side(p(t0, u0, 0.0)), side(p(t1, u0, 0.0)), side(p(t1, u1, 0.022)), side(p(t0, u1, 0.022))];
                    let lip = [q[3], q[2], side(p(t1, u1, 0.0)), side(p(t0, u1, 0.0))];
                    for (q, tone) in [(q, 1.0f32), (lip, 0.7)] {
                        m.set(TIMBER, paint * tone);
                        m.poly(&if s > 0.0 { [q[3], q[2], q[1], q[0]] } else { q });
                    }
                    // Bare wood within.
                    let q = [side(p(t0, u0, -0.03)), side(p(t1, u0, -0.03)), side(p(t1, u1, -0.03)), side(p(t0, u1, -0.03))];
                    m.set(TIMBER, WOOD * 0.8);
                    m.poly(&if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] });
                }
            } }
            // The stern board.
            m.set(TIMBER, vec3(0.42, 0.78, 0.74) * 0.85);
            let stern: Vec<Vec3> = (0..=12).map(|k| { let u = k as f32 / 6.0 - 1.0; let v = p(-0.985, u.abs(), 0.0); vec3(v.x, v.y, v.z * u.signum()) }).collect();
            m.poly(&stern);
            let back: Vec<Vec3> = stern.iter().rev().map(|v| *v + Vec3::X * 0.02).collect();
            m.poly(&back);
            beam(m, vec3(-len * 0.98, 1.075, 0.0), vec3(len * 0.90, 1.12, 0.0), 0.030, 0.75);
            beam(m, vec3(len * 0.88, 1.13, 0.0), vec3(len * 1.02, 0.62, 0.0), 0.030, 0.75);
            for s in [-1.0f32, 1.0] { let line: Vec<Vec3> = (0..=14).map(|k| { let t = -1.0 + 2.0 * k as f32 / 14.0; let v = p(t, 1.0, 0.02); vec3(v.x, 0.625, v.z * s) }).collect(); m.set(TIMBER, WOOD * 1.1); m.tube(&line, &[0.024], 6); }
            for x in [-0.9f32, 0.9] { beam(m, vec3(x, 0.60, -0.70), vec3(x, 0.60, 0.70), 0.045, 0.9); for s in [-1.0f32, 1.0] { beam(m, vec3(x - 0.2, 0.0, s * 0.55), vec3(x, 0.60, s * 0.5), 0.03, 0.8); beam(m, vec3(x + 0.2, 0.0, s * 0.55), vec3(x, 0.60, s * 0.5), 0.03, 0.8); } }
        }
        Id::RTimber => {
            for k in 0..6 {
                let (x, g) = (-w + 0.1 + 0.2 * k as f32, 0.80 + 0.45 * rng.f());
                let cut = if k == 3 { 0.55 } else { 0.05 * rng.f() };
                m.set(TIMBER, WOOD * g);
                m.at(mv(x, (TALL - cut) * 0.5, 0.0) * rz((rng.f() - 0.5) * 0.02), |m| m.cube(Vec3::ZERO, vec3(0.092, (TALL - cut) * 0.5, 0.018), 0.006));
            }
            for y in [0.42f32, 1.9] { board(m, vec3(0.0, y, -0.045), vec3(w, 0.055, 0.028), 0.8); }
            for x in [-w, w] { board(m, vec3(x, TALL * 0.5, -0.02), vec3(0.055, TALL * 0.5, 0.055), 0.75); }
        }
        Id::RPane => {
            // Copper frame, 1.2 by 2.2, with what glass it has kept.
            let h = 2.2;
            m.set(COPPER, W);
            for x in [-w + 0.03, 0.0, w - 0.03] { m.cube(vec3(x, h * 0.5, 0.0), vec3(if x == 0.0 { 0.014 } else { 0.03 }, h * 0.5, 0.03), 0.006); }
            for y in [0.03f32, 0.74, 1.46, h - 0.03] { m.cube(vec3(0.0, y, 0.0), vec3(w, if y > 0.5 && y < 1.6 { 0.014 } else { 0.03 }, 0.026), 0.006); }
            for (k, (x, y)) in [(-0.29f32, 0.385f32), (0.29, 0.385), (-0.29, 1.10), (0.29, 1.10), (-0.29, 1.815), (0.29, 1.815)].into_iter().enumerate() {
                m.set(GLASS, vec3(0.55, 0.95, 0.86));
                m.emi = 0.04;
                let (a, b) = (0.265, 0.335);
                if k == 3 { continue; }
                // Two are cracked across.
                if k == 0 || k == 4 { for z in [0.004f32, -0.004] { let p = [vec3(x - a, y - b, z), vec3(x + a, y - b, z), vec3(x + a, y - 0.05, z), vec3(x + 0.05, y - 0.12, z), vec3(x - a, y + 0.20, z)]; let mut q = p.to_vec(); if z < 0.0 { q.reverse(); } m.poly(&q); } } else { m.cube(vec3(x, y, 0.0), vec3(a, b, 0.004), 0.0); }
            }
        }
        Id::RLens => {
            // A great lens on a fork: rings of prisms round a bull's eye, looking along z.
            m.set(COPPER, W);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(0.0, 0.12, 0.0), vec3(s * 0.70, 0.30, 0.0), vec3(s * 1.02, 0.85, 0.0), vec3(s * 1.04, 1.45, 0.0)], &[0.07, 0.065, 0.055, 0.05], 10); }
            m.at(Mat4::IDENTITY, |m| m.lathe(&[(0.0, 0.0), (0.46, 0.0), (0.48, 0.05), (0.30, 0.10), (0.12, 0.20), (0.0, 0.20)], 24, false, 0.0));
            m.at(mv(0.0, 1.45, 0.0) * rx(-0.32), |m| {
                m.set(COPPER, W);
                m.ring(Vec3::ZERO, 0.97, 0.055, 40, Vec3::Z);
                for k in 0..8 { let a = TAU * k as f32 / 8.0; m.rod(vec3(a.cos() * 0.24, a.sin() * 0.24, 0.0), vec3(a.cos() * 0.95, a.sin() * 0.95, 0.0), 0.012); }
                m.at(rx(PI * 0.5), |m| {
                    m.set(GLASS, vec3(0.75, 1.0, 0.92));
                    m.emi = 0.25;
                    m.lathe(&[(0.0, -0.10), (0.16, -0.07), (0.235, 0.0), (0.16, 0.07), (0.0, 0.10)], 28, false, 0.0);
                    for k in 0..4 { let r = 0.27 + 0.165 * k as f32; m.lathe(&[(r, -0.02), (r + 0.07, -0.065), (r + 0.150, -0.02), (r + 0.150, 0.02), (r + 0.07, 0.065), (r, 0.02), (r, -0.02)], 36, false, 0.0); }
                });
            });
        }
        Id::RDome => {
            // Ribs of a dome over a round room, most of its plates gone.
            let r = ROUND + 0.05;
            let p = |a: f32, u: f32| { let e = u * PI * 0.5; vec3(a.cos() * r * e.cos(), 0.86 * r * e.sin(), a.sin() * r * e.cos()) };
            for k in 0..SIDES {
                let a = TAU * (k as f32 + 0.5) / SIDES as f32;
                let to = if k % 5 == 3 { 0.55 } else { 0.95 };
                m.set(COPPER, W * 0.95);
                let line: Vec<Vec3> = (0..=8).map(|j| p(a, to * j as f32 / 8.0)).collect();
                m.tube(&line, &[0.042], 7);
                // Plates still in their places.
                for j in 0..5 {
                    if (k * 7 + j * 3) % 5 > 2 - (j < 2) as usize || k % 5 == 3 && j > 2 { continue; }
                    let b = TAU * (k as f32 + 1.5) / SIDES as f32;
                    let (u0, u1) = (j as f32 * 0.19, (j + 1) as f32 * 0.19);
                    let q = [p(a, u0), p(a, u1), p(b, u1), p(b, u0)];
                    m.set(COPPER, vec3(0.80, 1.0, 0.98));
                    m.poly(&q);
                    m.set(COPPER, W * 0.55);
                    m.poly(&[q[3], q[2], q[1], q[0]]);
                }
            }
            m.set(COPPER, W);
            for u in [0.0f32, 0.38, 0.95] { let e = u * PI * 0.5; m.ring(vec3(0.0, 0.86 * r * e.sin(), 0.0), r * e.cos(), 0.045, 42, Vec3::Y); }
        }
        Id::RHearth => {
            // Fireplace and chimney against a wall at -z: 1.5 wide, open towards +z.
            for s in [-1.0f32, 1.0] { for r in 0..5 { let y = 0.12 + 0.24 * r as f32; let mut z = -0.36; while z < 0.36 { let mut l = 0.22 + 0.22 * rng.f(); if 0.36 - z - l < 0.16 { l = 0.36 - z; } m.set(ROCK, STONE * (0.72 + 0.42 * rng.f())); m.cube(vec3(s * 0.60, y, z + l * 0.5), vec3(0.15 + 0.012 * rng.f(), 0.115, l * 0.5 - 0.005), 0.022); z += l; } } }
            m.set(ROCK, STONE * 1.12);
            m.cube(vec3(0.0, 1.29, 0.03), vec3(0.82, 0.09, 0.42), 0.025);
            m.set(BASALT, W * 0.45);
            m.cube(vec3(0.0, 0.62, -0.26), vec3(0.46, 0.60, 0.08), 0.0);
            m.set(ROCK, STONE * 0.7);
            m.cube(vec3(0.0, 0.045, 0.06), vec3(0.48, 0.045, 0.42), 0.02);
            m.at(mv(0.0, 0.0, -0.06), |m| {
                for r in 0..15 {
                    let (y, k) = (1.38 + 0.27 * r as f32 + 0.135, (1.0 - r as f32 * 0.13).max(0.56));
                    let mut x = -0.62 * k;
                    while x < 0.62 * k - 0.02 { let mut l = 0.22 + 0.2 * rng.f(); if 0.62 * k - x - l < 0.12 { l = 0.62 * k - x; } m.set(ROCK, STONE * (0.72 + 0.4 * rng.f())); m.cube(vec3(x + l * 0.5, y, 0.0), vec3(l * 0.5 - 0.005, 0.13, 0.28), 0.02); x += l; }
                }
                m.set(ROCK, STONE * 1.1);
                m.cube(vec3(0.0, 5.48, 0.0), vec3(0.42, 0.05, 0.34), 0.02);
            });
            // Cold ash and two logs.
            m.set(SAND, vec3(0.32, 0.31, 0.30));
            m.ball(vec3(0.0, 0.09, 0.05), vec3(0.34, 0.05, 0.22), 12);
            m.set(BARK, vec3(0.45, 0.36, 0.30));
            m.rod(vec3(-0.26, 0.15, 0.10), vec3(0.24, 0.17, 0.02), 0.045);
            m.rod(vec3(-0.16, 0.19, -0.06), vec3(0.25, 0.13, 0.16), 0.040);
        }
        Id::RRubble => for k in 0..22 {
            let (a, r) = (TAU * rng.f(), 0.85 * rng.f().sqrt());
            let s = 0.09 + 0.13 * rng.f();
            m.set(ROCK, STONE * (0.70 + 0.42 * rng.f()));
            m.at(mv(a.cos() * r, (0.42 - r * 0.45).max(0.02) * (k % 3) as f32 * 0.5 + s * 0.4, a.sin() * r) * ry(rng.f() * TAU) * rx(rng.f() * 0.9), |m| m.cube(Vec3::ZERO, vec3(s * 1.4, s * 0.8, s), 0.022));
        },
        Id::RIvy => {
            // Climbs the face of a wall at +z.
            for s in 0..5 {
                let mut p = vec3(-0.48 + 0.24 * s as f32, 0.0, 0.215);
                let (mut line, n) = (vec![p], 9 + rng.idx(5));
                for _ in 0..n { p += vec3((rng.f() - 0.5) * 0.20, 0.13 + 0.09 * rng.f(), (rng.f() - 0.5) * 0.02); p.x = p.x.clamp(-0.56, 0.56); line.push(p); }
                m.set(BARK, vec3(0.55, 0.45, 0.35));
                m.tube(&line, &[0.011], 4);
                for q in line.iter().skip(1) { for _ in 0..4 {
                    let (a, l) = (TAU * rng.f(), 0.07 + 0.05 * rng.f());
                    let c = *q + vec3((rng.f() - 0.5) * 0.22, (rng.f() - 0.5) * 0.16, 0.012 + 0.03 * rng.f());
                    let (u, v) = (vec3(a.cos(), a.sin(), 0.25) * l, vec3(-a.sin(), a.cos(), 0.1) * l * 0.62);
                    let g = 0.65 + 0.6 * rng.f();
                    m.set(LEAF, vec3(0.42 * g, 0.62 * g, 0.30 * g));
                    m.sway = 0.12;
                    m.poly(&[c - u * 0.5, c - v * 0.7, c + u, c + v * 0.7]);
                } }
            }
        }
        Id::RBellcote => {
            // A stone arch for a gable end, with its bell.
            for s in [-1.0f32, 1.0] { m.at(mv(s * 0.44, 0.0, 0.0), |m| courses(m, &mut rng, (-0.13, 0.13), (-0.35, 0.95), 0.22, 0.19, &|_| 9.0)); }
            for k in 0..7 { let a = PI * (k as f32 + 0.5) / 7.0; m.set(ROCK, STONE * (0.95 + 0.25 * rng.f())); m.at(mv(a.cos() * 0.42, 0.95 + a.sin() * 0.38, 0.0) * rz(a - PI * 0.5), |m| m.cube(Vec3::ZERO, vec3(0.10, 0.11, 0.20), 0.018)); }
            m.set(ROCK, STONE * 1.2);
            m.cube(vec3(0.0, 1.50, 0.0), vec3(0.09, 0.13, 0.09), 0.02);
            beam(m, vec3(-0.40, 0.95, 0.0), vec3(0.40, 0.95, 0.0), 0.040, 0.8);
            m.set(COPPER, W);
            m.at(mv(0.0, 0.42, 0.0), |m| m.lathe(&[(0.0, 0.50), (0.07, 0.49), (0.13, 0.42), (0.16, 0.22), (0.20, 0.08), (0.265, 0.0), (0.235, 0.0), (0.16, 0.10), (0.12, 0.38), (0.0, 0.42)], 22, false, 0.0));
            m.rod(vec3(0.0, 0.80, 0.0), vec3(0.04, 0.36, 0.02), 0.013);
            m.ball(vec3(0.04, 0.35, 0.02), Vec3::splat(0.040), 10);
        }
        Id::RPapers => for k in 0..9 {
            let (a, r) = (TAU * rng.f(), 0.10 + 0.55 * rng.f());
            m.set(LINEN, PAPER * (0.80 + 0.22 * rng.f()));
            m.at(mv(a.cos() * r, 0.008 + 0.004 * k as f32, a.sin() * r) * ry(rng.f() * TAU) * rx((rng.f() - 0.5) * 0.10), |m| m.cube(Vec3::ZERO, vec3(0.075, 0.0015, 0.105), 0.0));
        },
        Id::Lectern => {
            m.set(TIMBER, WOOD);
            for a in [0.0f32, PI * 0.5] { m.at(ry(a), |m| m.cube(vec3(0.0, 0.035, 0.0), vec3(0.26, 0.035, 0.05), 0.012)); }
            m.at(mv(0.0, 0.0, 0.0), |m| { m.set(TIMBER, WOOD * 1.1); m.lathe(&[(0.055, 0.05), (0.075, 0.12), (0.040, 0.20), (0.034, 0.55), (0.050, 0.62), (0.034, 0.68), (0.040, 0.96)], 12, false, 0.0); });
            m.at(mv(0.0, 1.04, 0.0) * rx(0.46), |m| {
                board(m, Vec3::ZERO, vec3(0.31, 0.018, 0.23), 1.15);
                board(m, vec3(0.0, 0.028, 0.225), vec3(0.31, 0.022, 0.014), 0.9);
                // An open book: leaves rise from the fold.
                m.set(HIDE, vec3(0.42, 0.20, 0.13));
                m.cube(vec3(0.0, 0.026, -0.01), vec3(0.255, 0.008, 0.185), 0.003);
                m.set(LINEN, PAPER);
                for s in [-1.0f32, 1.0] {
                    let top: Vec<Vec3> = (0..=6).map(|k| { let t = k as f32 / 6.0; vec3(s * 0.240 * t, 0.038 + 0.028 * (t * PI).sin().max(0.0).powf(0.7) * (1.0 - 0.45 * t), 0.0) }).collect();
                    for q in top.windows(2) { let p = [vec3(q[0].x, q[0].y, 0.165), vec3(q[1].x, q[1].y, 0.165), vec3(q[1].x, q[1].y, -0.185), vec3(q[0].x, q[0].y, -0.185)]; m.poly(&if s > 0.0 { p } else { [p[3], p[2], p[1], p[0]] }); }
                    m.set(LINEN, vec3(0.30, 0.25, 0.21));
                    for l in 0..12 { let z = -0.150 + 0.025 * l as f32; let len = if l == 11 { 0.08 } else { 0.172 - 0.014 * ((l * 5 % 3) as f32) }; let at = if s > 0.0 { 0.035 } else { -0.207 }; m.cube(vec3(at + len * 0.5, 0.0695, z), vec3(len * 0.5, 0.0008, 0.0024), 0.0); }
                    m.set(LINEN, PAPER);
                }
                m.set(SAIL, vec3(0.9, 0.35, 0.25));
                m.cube(vec3(0.02, 0.055, 0.19), vec3(0.010, 0.002, 0.075), 0.0);
            });
            // A stub of candle, still warm.
            m.set(CERAMIC, PAPER);
            m.rod(vec3(-0.27, 1.13, -0.13), vec3(-0.27, 1.22, -0.13), 0.022);
            m.glow(vec3(1.0, 0.62, 0.24), 2.6);
            m.ball(vec3(-0.27, 1.255, -0.13), vec3(0.013, 0.030, 0.013), 8);
        }
        _ => return false,
    }
    true
}
