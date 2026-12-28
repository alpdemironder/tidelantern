//! Models for settled life: what is built once there is ground to build on.
use crate::mesh::*;
use crate::util::Rng;
use crate::world::{APO, R, STEEP, STEPS};
use glam::*;
use std::f32::consts::{PI, TAU};

const W: Vec3 = Vec3::ONE;
const WOOD: Vec3 = Vec3::new(1.25, 0.92, 0.66);
const WARM: Vec3 = Vec3::new(1.0, 0.56, 0.20);
const STONE: Vec3 = Vec3::new(1.05, 1.08, 1.12);
const STRAW: Vec3 = Vec3::new(1.42, 1.16, 0.74);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn corner(k: usize, r: f32) -> Vec2 { let a = TAU * k as f32 / 6.0; vec2(a.cos(), a.sin()) * r }
fn turned(m: &mut Mb, x: f32, y: f32, z: f32, prof: &[P2], n: usize) { m.at(mv(x, y, z), |m| m.lathe(prof, n, false, 0.0)); }
/// Posts that carry a roof, on every other corner.
fn props(m: &mut Mb, mat: f32, col: Vec3, h: f32) { m.set(mat, col); for k in [1, 3, 5] { let c = corner(k, R - 0.11); turned(m, c.x, 0.0, c.y, &[(0.075, 0.0), (0.075, 0.05), (0.045, 0.1), (0.045, h)], 8); } }
fn flower(m: &mut Mb, at: Vec3, h: f32, col: Vec3, k: usize) {
    m.set(LEAF, vec3(0.75, 1.0, 0.6));
    m.sway = 0.5;
    m.tube(&[at, at + vec3(0.01, h * 0.6, 0.02), at + vec3(0.03, h, 0.0)], &[0.010, 0.008, 0.007], 5);
    m.set(SAIL, col);
    m.sway = 0.6;
    let top = at + vec3(0.03, h, 0.0);
    for j in 0..5 { let a = TAU * j as f32 / 5.0 + k as f32; m.ball(top + vec3(a.cos() * 0.036, 0.004, a.sin() * 0.036), vec3(0.030, 0.013, 0.030), 6); }
    m.glow(vec3(1.0, 0.85, 0.4), 0.5);
    m.sway = 0.6;
    m.ball(top + Vec3::Y * 0.012, Vec3::splat(0.018), 6);
}

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 7919 + 17);
    let w = R * 0.5 - 0.04;
    match id {
        Id::Steps => {
            // Down and away along +z.
            let n = 9;
            for k in 0..n {
                let z = STEPS * (k as f32 + 0.5) / n as f32;
                m.set(BARK, WOOD * (0.86 + 0.24 * rng.f()));
                m.cube(vec3(0.0, -z * STEEP - 0.035, z), vec3(0.52, 0.035, STEPS / n as f32 * 0.5 + 0.02), 0.012);
            }
            m.set(COPPER, W);
            for s in [-1.0f32, 1.0] {
                m.tube(&[vec3(s * 0.50, -0.14, 0.0), vec3(s * 0.50, -STEPS * STEEP - 0.14, STEPS)], &[0.055], 8);
                for z in [0.10f32, 1.15, 2.2] { m.rod(vec3(s * 0.52, -z * STEEP - 0.10, z), vec3(s * 0.52, -z * STEEP + 0.88, z), 0.022); }
                m.tube(&[vec3(s * 0.52, 0.78, 0.10), vec3(s * 0.52, -1.15 * STEEP + 0.88, 1.15), vec3(s * 0.52, -2.2 * STEEP + 0.88, 2.2)], &[0.026], 7);
            }
        }
        Id::StoneWall => {
            // Rough courses of split slate under a flat coping.
            m.scale = 0.9;
            let (rows, tall) = (8, 2.26);
            for y in 0..rows {
                let mut x = -w;
                let step = tall / rows as f32;
                while x < w - 0.02 {
                    let mut l = 0.20 + 0.24 * rng.f();
                    if w - x - l < 0.14 { l = w - x; }
                    let g = 0.72 + 0.42 * rng.f();
                    m.set(ROCK, STONE * vec3(g, g * (0.97 + 0.06 * rng.f()), g * 1.02));
                    let d = 0.105 + 0.03 * rng.f();
                    m.cube(vec3(x + l * 0.5, (y as f32 + 0.5) * step, 0.0), vec3(l * 0.5 - 0.006, step * 0.5 - 0.006, d), 0.022);
                    x += l;
                }
            }
            m.set(BASALT, W * 1.2);
            m.cube(vec3(0.0, tall * 0.5, 0.0), vec3(w - 0.02, tall * 0.5 - 0.01, 0.085), 0.0);
            m.set(ROCK, STONE * 0.85);
            m.cube(vec3(0.0, tall + 0.055, 0.0), vec3(w + 0.03, 0.055, 0.17), 0.02);
        }
        Id::Picket => {
            m.set(BARK, WOOD * 0.85);
            for y in [0.28, 0.72] { m.cube(vec3(0.0, y, -0.03), vec3(w + 0.03, 0.040, 0.018), 0.008); }
            for k in 0..6 {
                let x = -w + (k as f32 + 0.5) * w / 3.0;
                let h = 0.92 + 0.06 * rng.f();
                m.set(BARK, WOOD * (0.90 + 0.25 * rng.f()));
                m.at(mv(x, 0.0, 0.0) * Mat4::from_rotation_z((rng.f() - 0.5) * 0.05), |m| {
                    m.cube(vec3(0.0, h * 0.5 + 0.02, 0.0), vec3(0.062, h * 0.5 - 0.04, 0.016), 0.006);
                    for z in [-0.016f32, 0.016] { let mut p = vec![vec3(-0.062, h - 0.03, z), vec3(0.062, h - 0.03, z), vec3(0.0, h + 0.07, z)]; if z < 0.0 { p.reverse(); } m.poly(&p); }
                });
            }
        }
        Id::GateFrame => {
            for s in [-1.0f32, 1.0] {
                m.set(ROCK, STONE * 0.95);
                m.cube(vec3(s * w, 0.62, 0.0), vec3(0.085, 0.62, 0.085), 0.025);
                m.set(COPPER, W);
                turned(m, s * w, 1.24, 0.0, &[(0.105, 0.0), (0.09, 0.05), (0.03, 0.08), (0.0, 0.16)], 8);
            }
        }
        Id::GateLeaf => {
            // Hangs from x = 0.
            m.set(BARK, WOOD);
            for y in [0.24, 0.92] { m.cube(vec3(0.51, y, 0.0), vec3(0.42, 0.045, 0.022), 0.01); }
            for k in 0..5 { let x = 0.13 + 0.19 * k as f32; let h = 1.02 + 0.10 * (k as f32 / 4.0 * PI).sin(); m.set(BARK, WOOD * (0.86 + 0.22 * rng.f())); m.cube(vec3(x, 0.08 + (h - 0.08) * 0.5, 0.0), vec3(0.050, (h - 0.08) * 0.5, 0.030), 0.012); }
            m.set(BARK, WOOD * 0.8);
            m.tube(&[vec3(0.12, 0.26, 0.035), vec3(0.90, 0.90, 0.035)], &[0.026], 6);
            m.set(COPPER, W);
            for y in [0.24, 0.92] { m.cube(vec3(0.10, y, 0.0), vec3(0.09, 0.022, 0.036), 0.005); }
            m.ring(vec3(0.86, 0.66, 0.05), 0.045, 0.011, 12, Vec3::Z);
        }
        Id::Thatch => {
            // Bundles of dried reed laid in rounds from the eaves up.
            let at = |t: f32| (0.03 + t * (R + 0.16), 3.62 - 1.30 * t);
            m.set(ROPE, STRAW * 0.62);
            m.scale = 1.6;
            m.lathe(&[(R + 0.10, 2.30), (R + 0.06, 2.40), (0.04, 3.58), (0.0, 3.62)], 18, false, 0.0);
            m.lathe(&[(0.0, 3.40), (R + 0.08, 2.28)], 6, true, 0.0);
            for row in 0..7 {
                let t = 1.0 - row as f32 / 7.4;
                let (r, y) = at(t);
                let n = (14.0 + 34.0 * t) as usize;
                for k in 0..n {
                    let a = TAU * (k as f32 + 0.5 * (row % 2) as f32 + rng.f() * 0.5) / n as f32;
                    let l = 0.36 + 0.10 * rng.f();
                    m.set(ROPE, STRAW * (0.78 + 0.42 * rng.f()));
                    let (c, s) = (a.cos(), a.sin());
                    let (ri, yi) = ((r - l).max(0.02), y + (l * 0.92).min(3.66 - y));
                    let side = vec3(-s, 0.0, c) * (TAU * r / n as f32 * 0.72).max(0.03);
                    let (i, o) = (vec3(c * ri, yi + 0.035, s * ri), vec3(c * (r + 0.02), y + 0.05, s * (r + 0.02)));
                    let mid = (i + o) * 0.5 + Vec3::Y * 0.05;
                    m.poly(&[mid + side, o + side * 0.8, o - side * 0.8, mid - side]);
                    m.poly(&[i + side * 0.6, mid + side, mid - side, i - side * 0.6]);
                }
            }
            m.set(ROPE, W);
            m.ring(vec3(0.0, 3.50, 0.0), 0.16, 0.030, 16, Vec3::Y);
            m.set(ROPE, STRAW);
            turned(m, 0.0, 3.46, 0.0, &[(0.15, 0.0), (0.10, 0.12), (0.13, 0.26), (0.0, 0.30)], 10);
            props(m, BARK, WOOD * 0.8, 2.42);
        }
        Id::Steeple => {
            // A tall slate spire with a copper vane.
            let f = |a: Vec2, t: f32, lift: f32| { let d = a * (0.03 + t * (R + 0.14)); vec3(d.x, 5.15 - 2.78 * t + 0.34 * (t * PI).sin() * -1.0 + lift, d.y) };
            for k in 0..6 {
                let (a, c) = (corner(k, 1.0), corner(k + 1, 1.0));
                for row in 0..9 {
                    let (t0, t1) = (row as f32 / 9.0, (row + 1) as f32 / 9.0 + 0.03);
                    let n = row / 2 + 1;
                    for j in 0..n {
                        let (u0, u1) = (j as f32 / n as f32 + 0.004, (j + 1) as f32 / n as f32 - 0.004);
                        let g = 0.62 + 0.30 * rng.f();
                        m.set(ROCK, vec3(0.74, 0.90, 1.12) * g);
                        m.poly(&[f(a.lerp(c, u0), t0, 0.0), f(a.lerp(c, u1), t0, 0.0), f(a.lerp(c, u1), t1, 0.05), f(a.lerp(c, u0), t1, 0.05)]);
                    }
                }
                m.set(COPPER, W);
                let p: Vec<Vec3> = (0..=6).map(|j| f(a * 1.01, j as f32 / 6.0, 0.03)).collect();
                m.tube(&p, &[0.032], 6);
            }
            m.set(IRON, vec3(0.5, 0.55, 0.6));
            m.lathe(&[(R + 0.05, 2.34), (0.0, 4.6)], 6, true, 0.0);
            m.set(COPPER, W);
            turned(m, 0.0, 5.12, 0.0, &[(0.09, 0.0), (0.05, 0.08), (0.016, 0.14), (0.016, 0.62), (0.0, 0.66)], 8);
            m.ring(vec3(0.0, 5.52, 0.0), 0.11, 0.013, 16, Vec3::Z);
            m.rod(vec3(-0.26, 5.52, 0.0), vec3(0.26, 5.52, 0.0), 0.011);
            m.poly(&[vec3(0.20, 5.46, 0.0), vec3(0.34, 5.52, 0.0), vec3(0.20, 5.58, 0.0)]);
            m.poly(&[vec3(0.20, 5.58, 0.0), vec3(0.34, 5.52, 0.0), vec3(0.20, 5.46, 0.0)]);
            props(m, COPPER, W, 2.42);
        }
        Id::Campfire => {
            for k in 0..9 { let a = TAU * k as f32 / 9.0; m.set(ROCK, STONE * (0.6 + 0.4 * rng.f())); m.ball(vec3(a.cos() * 0.40, 0.05, a.sin() * 0.40), vec3(0.11 + 0.03 * rng.f(), 0.09, 0.10), 8); }
            m.set(BASALT, W * 0.5);
            m.lathe(&[(0.36, 0.01), (0.2, 0.05), (0.0, 0.07)], 14, false, 0.0);
            m.set(BARK, WOOD * 0.6);
            for k in 0..5 { let a = TAU * k as f32 / 5.0 + 0.3; m.rod(vec3(a.cos() * 0.30, 0.06, a.sin() * 0.30), vec3(-a.cos() * 0.04, 0.30, -a.sin() * 0.04), 0.042); }
            m.glow(vec3(1.0, 0.30, 0.06), 2.6);
            for k in 0..6 { let a = k as f32 * 2.4; m.ball(vec3(a.cos() * 0.13, 0.09, a.sin() * 0.13), vec3(0.06, 0.04, 0.05), 7); }
            // Pot on a crossbar.
            m.set(IRON, W);
            for s in [-1.0f32, 1.0] { m.rod(vec3(s * 0.46, 0.0, -0.10), vec3(s * 0.44, 0.98, 0.0), 0.016); m.rod(vec3(s * 0.46, 0.0, 0.10), vec3(s * 0.44, 0.98, 0.0), 0.016); }
            m.rod(vec3(-0.50, 0.96, 0.0), vec3(0.50, 0.96, 0.0), 0.014);
            m.rod(vec3(0.0, 0.96, 0.0), vec3(0.0, 0.78, 0.0), 0.008);
            m.set(COPPER, W);
            turned(m, 0.0, 0.50, 0.0, &[(0.0, 0.0), (0.10, 0.01), (0.155, 0.08), (0.15, 0.18), (0.165, 0.20), (0.14, 0.20), (0.13, 0.10)], 14);
            m.set(CERAMIC, vec3(1.0, 0.62, 0.35));
            turned(m, 0.0, 0.67, 0.0, &[(0.14, 0.0), (0.0, 0.008)], 12);
        }
        Id::Bed => {
            m.set(BARK, WOOD);
            for s in [-1.0f32, 1.0] { m.cube(vec3(0.0, 0.26, s * 0.47), vec3(0.86, 0.07, 0.030), 0.012); }
            for (x, h) in [(0.88f32, 0.52), (-0.88, 0.32)] { for s in [-1.0f32, 1.0] { m.cube(vec3(x, h, s * 0.46), vec3(0.045, h, 0.045), 0.014); } }
            for k in 0..3 { m.cube(vec3(0.88, 0.48 + 0.19 * k as f32, 0.0), vec3(0.020, 0.080, 0.43), 0.01); }
            m.cube(vec3(-0.88, 0.40, 0.0), vec3(0.020, 0.16, 0.43), 0.01);
            m.set(SAIL, vec3(1.0, 0.97, 0.90));
            m.cube(vec3(0.0, 0.36, 0.0), vec3(0.84, 0.085, 0.43), 0.045);
            m.cube(vec3(0.60, 0.49, 0.0), vec3(0.16, 0.060, 0.29), 0.045);
            m.set(WEAVE, vec3(1.25, 0.60, 0.48));
            m.cube(vec3(-0.22, 0.44, 0.0), vec3(0.62, 0.045, 0.475), 0.030);
            m.set(SAIL, vec3(0.62, 0.95, 0.95));
            m.cube(vec3(0.36, 0.462, 0.0), vec3(0.10, 0.040, 0.480), 0.025);
        }
        Id::Garden => {
            // Six boards round a bed of dark earth.
            for k in 0..6 {
                let (a, c) = (corner(k, 0.86), corner(k + 1, 0.86));
                let mid = (a + c) * 0.5;
                m.set(BARK, WOOD * (0.80 + 0.25 * rng.f()));
                m.at(mv(mid.x, 0.0, mid.y) * ry(-(c - a).to_angle()), |m| m.cube(vec3(0.0, 0.17, 0.0), vec3(0.44, 0.15, 0.030), 0.012));
                m.set(COPPER, W);
                turned(m, a.x, 0.0, a.y, &[(0.045, 0.0), (0.045, 0.36), (0.0, 0.40)], 8);
            }
            m.set(MOSS, vec3(0.46, 0.33, 0.24));
            m.scale = 1.2;
            m.lathe(&[(0.82, 0.22), (0.6, 0.27), (0.0, 0.28)], 12, false, 0.26);
            for k in 0..3 { let z = -0.42 + 0.42 * k as f32; m.set(MOSS, vec3(0.40, 0.28, 0.20)); m.ball(vec3(0.0, 0.25, z), vec3(0.62 - 0.12 * (k as f32 - 1.0).abs(), 0.075, 0.13), 12); }
        }
        Id::Chair => {
            // The seat faces +x.
            m.set(BARK, WOOD);
            for (x, z) in [(0.19f32, -0.19f32), (0.19, 0.19)] { m.tube(&[vec3(x * 1.15, 0.0, z * 1.15), vec3(x, 0.44, z)], &[0.024], 7); }
            for z in [-0.19f32, 0.19] { m.tube(&[vec3(-0.25, 0.0, z * 1.1), vec3(-0.19, 0.44, z), vec3(-0.27, 1.02, z * 0.95)], &[0.026, 0.026, 0.020], 7); }
            for y in [0.62f32, 0.78, 0.94] { m.cube(vec3(-0.20 - (y - 0.44) * 0.13, y, 0.0), vec3(0.013, 0.045, 0.19), 0.006); }
            m.set(WEAVE, STRAW * 0.8);
            m.scale = 2.0;
            m.cube(vec3(0.0, 0.455, 0.0), vec3(0.225, 0.025, 0.225), 0.018);
        }
        Id::Shelf => {
            m.set(BARK, WOOD);
            for x in [-0.44f32, 0.44] { m.cube(vec3(x, 0.72, 0.0), vec3(0.025, 0.72, 0.17), 0.01); }
            for y in [0.10f32, 0.54, 0.98, 1.40] { m.cube(vec3(0.0, y, 0.0), vec3(0.43, 0.022, 0.17), 0.008); }
            m.set(BARK, WOOD * 0.7);
            m.cube(vec3(0.0, 0.74, -0.165), vec3(0.42, 0.66, 0.010), 0.0);
            for (k, y) in [0.122f32, 0.562, 1.002].into_iter().enumerate() { for j in 0..4 {
                let x = -0.31 + 0.205 * j as f32;
                match (k + j) % 4 {
                    0 => { m.set(CERAMIC, [vec3(0.6, 0.86, 0.86), vec3(1.0, 0.62, 0.44)][k % 2]); turned(m, x, y, 0.0, &[(0.0, 0.0), (0.05, 0.0), (0.075, 0.07), (0.06, 0.16), (0.035, 0.20), (0.045, 0.23), (0.03, 0.23)], 12); }
                    1 => { m.set(WEAVE, STRAW * 0.7); m.scale = 2.0; m.cube(vec3(x, y + 0.085, 0.0), vec3(0.085, 0.085, 0.11), 0.02); m.scale = 0.6; }
                    2 => { m.glow(vec3(0.35, 0.85, 0.80) * 0.8, 0.5); m.ball(vec3(x, y + 0.075, 0.0), Vec3::splat(0.070), 12); }
                    _ => for n in 0..3 { m.set(HIDE, [vec3(1.3, 0.55, 0.42), vec3(0.45, 0.72, 0.80), vec3(1.1, 0.95, 0.62)][n]); m.cube(vec3(x - 0.05 + 0.05 * n as f32, y + 0.12, 0.0), vec3(0.020, 0.12 - 0.012 * n as f32, 0.085), 0.005); },
                }
            } }
        }
        Id::LampPost => {
            m.set(ROCK, STONE * 0.85);
            m.lathe(&[(0.20, 0.0), (0.20, 0.10), (0.15, 0.14), (0.13, 0.26), (0.0, 0.26)], 6, true, 0.0);
            m.set(IRON, W);
            turned(m, 0.0, 0.24, 0.0, &[(0.07, 0.0), (0.045, 0.08), (0.032, 0.9), (0.028, 1.95), (0.05, 1.98), (0.05, 2.02)], 10);
            m.set(COPPER, W);
            turned(m, 0.0, 2.24, 0.0, &[(0.0, 0.0), (0.09, 0.02), (0.13, 0.05), (0.12, 0.07)], 6);
            for k in 0..6 { let c = corner(k, 0.115); m.rod(vec3(c.x, 2.30, c.y), vec3(c.x * 1.35, 2.66, c.y * 1.35), 0.011); }
            m.lathe(&[(0.20, 2.66), (0.21, 2.70), (0.08, 2.84), (0.03, 2.87), (0.04, 2.93), (0.0, 2.99)], 6, true, 0.0);
            m.set(GLASS, vec3(1.0, 0.92, 0.75));
            m.lathe(&[(0.100, 2.31), (0.140, 2.65)], 6, true, 0.0);
            m.glow(WARM, 6.0);
            m.ball(vec3(0.0, 2.46, 0.0), vec3(0.075, 0.105, 0.075), 12);
        }
        Id::FlowerBed => {
            for k in 0..14 { let a = TAU * k as f32 / 14.0; m.set(ROCK, STONE * (0.65 + 0.45 * rng.f())); m.ball(vec3(a.cos() * 0.56, 0.05, a.sin() * 0.56), vec3(0.13, 0.09 + 0.03 * rng.f(), 0.10), 8); }
            m.set(MOSS, vec3(0.50, 0.40, 0.28));
            m.lathe(&[(0.55, 0.03), (0.4, 0.11), (0.0, 0.15)], 14, false, 0.0);
            m.set(LEAF, vec3(0.72, 1.05, 0.62));
            for k in 0..26 { let r = k as f32; let q = 0.48 * ((r + 0.5) / 26.0).sqrt(); m.at(mv((r * 2.4).cos() * q, 0.10, (r * 2.4).sin() * q), |m| m.blade(r * 1.7, 0.13, 0.026, 0.20, 0.10)); }
            let cols = [vec3(1.9, 0.62, 0.52), vec3(1.7, 1.35, 0.55), vec3(1.1, 0.75, 1.9), vec3(1.6, 1.55, 1.5)];
            for k in 0..22 { let r = k as f32; let q = 0.46 * ((r + 0.5) / 22.0).sqrt(); let a = r * 2.4 + 0.8; let h = 0.22 + 0.16 * rng.f(); flower(m, vec3(a.cos() * q, 0.10, a.sin() * q), h, cols[(k * 7 / 3) % 4], k); }
        }
        Id::Fountain => {
            m.scale = 0.9;
            m.set(ROCK, STONE * 1.05);
            m.lathe(&[(0.80, 0.0), (0.80, 0.08), (0.74, 0.12), (0.72, 0.34), (0.80, 0.38), (0.80, 0.46), (0.66, 0.46), (0.64, 0.30), (0.0, 0.28)], 12, true, 0.0);
            turned(m, 0.0, 0.28, 0.0, &[(0.20, 0.0), (0.15, 0.08), (0.10, 0.30), (0.12, 0.52), (0.30, 0.64), (0.42, 0.74), (0.43, 0.80), (0.36, 0.80), (0.24, 0.72), (0.0, 0.70)], 14);
            turned(m, 0.0, 0.98, 0.0, &[(0.08, 0.0), (0.05, 0.14), (0.10, 0.22), (0.05, 0.30), (0.0, 0.34)], 10);
            m.set(COPPER, vec3(0.8, 1.05, 1.0));
            for k in 0..6 { let c = corner(k, 0.80); m.ball(vec3(c.x, 0.42, c.y), Vec3::splat(0.045), 8); }
            m.glow(vec3(0.20, 0.70, 0.78), 0.18);
            turned(m, 0.0, 0.40, 0.0, &[(0.66, 0.0), (0.0, 0.005)], 18);
            turned(m, 0.0, 1.03, 0.0, &[(0.37, 0.0), (0.0, 0.005)], 14);
            m.glow(vec3(0.75, 1.0, 1.0), 0.22);
            for k in 0..8 { let a = TAU * k as f32 / 8.0; let p: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0; vec3(a.cos() * (0.42 + 0.14 * t), 1.07 - 0.66 * t * t, a.sin() * (0.42 + 0.14 * t)) }).collect(); m.tube(&p, &[0.012, 0.014, 0.016, 0.018, 0.020, 0.022, 0.026], 5); }
            for k in 0..5 { let a = TAU * k as f32 / 5.0; let p: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0; vec3(a.cos() * 0.26 * t, 1.30 + 0.62 * t - 0.88 * t * t, a.sin() * 0.26 * t) }).collect(); m.tube(&p, &[0.011], 5); }
        }
        Id::Statue => {
            // An old keeper in stone, lantern held up. Faces +x.
            m.scale = 0.8;
            m.set(ROCK, STONE * 0.80);
            m.lathe(&[(0.52, 0.0), (0.52, 0.12), (0.45, 0.16), (0.42, 0.52), (0.48, 0.56), (0.48, 0.64), (0.0, 0.64)], 6, true, 0.0);
            m.set(ROCK, STONE * 1.12);
            m.at(mv(0.0, 0.64, 0.0), |m| {
                m.lathe(&[(0.34, 0.0), (0.33, 0.06), (0.25, 0.40), (0.20, 0.78), (0.22, 1.00), (0.26, 1.16), (0.24, 1.26), (0.13, 1.34), (0.10, 1.37)], 16, false, 0.0);
                // Folds of the cloak.
                for k in 0..11 { let a = TAU * (k as f32 + 0.5) / 11.0; m.tube(&[vec3(a.cos() * 0.33, 0.02, a.sin() * 0.33), vec3(a.cos() * 0.25, 0.42, a.sin() * 0.25), vec3(a.cos() * 0.205, 0.86, a.sin() * 0.205)], &[0.045, 0.030, 0.012], 6); }
                m.ball(vec3(0.02, 1.52, 0.0), vec3(0.185, 0.20, 0.18), 18);
                m.ring(vec3(0.0, 1.37, 0.0), 0.155, 0.035, 18, Vec3::Y);
                m.ring(vec3(0.165, 1.53, 0.0), 0.105, 0.024, 18, Vec3::X);
                m.tube(&[vec3(0.02, 1.20, 0.22), vec3(0.16, 1.12, 0.36), vec3(0.34, 1.42, 0.34), vec3(0.42, 1.72, 0.30)], &[0.085, 0.075, 0.055, 0.045], 9);
                m.ball(vec3(0.42, 1.74, 0.30), Vec3::splat(0.060), 9);
                m.tube(&[vec3(0.02, 1.20, -0.22), vec3(0.12, 0.94, -0.30), vec3(0.24, 0.80, -0.12)], &[0.085, 0.072, 0.050], 9);
            });
            m.set(BASALT, W * 0.6);
            m.ball(vec3(0.185, 2.17, 0.0), vec3(0.045, 0.085, 0.085), 12);
            m.set(COPPER, vec3(0.75, 1.05, 1.0));
            turned(m, 0.42, 2.66, 0.30, &[(0.09, 0.0), (0.06, 0.05), (0.0, 0.10)], 6);
            turned(m, 0.42, 2.42, 0.30, &[(0.0, 0.0), (0.07, 0.01), (0.08, 0.04)], 6);
            m.glow(WARM, 2.2);
            m.ball(vec3(0.42, 2.55, 0.30), vec3(0.060, 0.090, 0.060), 10);
        }
        Id::Post => {
            // One metre down from the deck; stretched to reach the ground.
            m.set(BARK, WOOD * 0.7);
            m.lathe(&[(0.10, -1.0), (0.085, -0.10), (0.0, -0.10)], 9, false, 0.0);
        }
        Id::Footing => {
            m.set(ROCK, STONE * 0.85);
            for k in 0..6 {
                let (a, c) = (corner(k, R - 0.10), corner(k + 1, R - 0.10));
                for j in 0..3 {
                    let p = a.lerp(c, (j as f32 + 0.5) / 3.0);
                    m.set(ROCK, STONE * (0.68 + 0.36 * rng.f()));
                    m.at(mv(p.x, 0.0, p.y) * ry(-(c - a).to_angle()), |m| m.cube(vec3(0.0, -0.44, 0.0), vec3(0.185, 0.36, 0.10), 0.03));
                }
            }
        }
        Id::Flame => {
            m.glow(vec3(1.0, 0.34, 0.06), 2.2);
            turned(m, 0.0, 0.0, 0.0, &[(0.0, 0.0), (0.085, 0.07), (0.095, 0.13), (0.055, 0.25), (0.0, 0.38)], 7);
        }
        _ => return false,
    }
    let _ = APO;
    true
}
