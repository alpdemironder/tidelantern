//! Models for work under the ground: props, rails, carts, lamps, machines, ore, picks.
use crate::mesh::*;
use crate::util::Rng;
use glam::*;
use std::f32::consts::{PI, TAU};

const W: Vec3 = Vec3::ONE;
const WOOD: Vec3 = Vec3::new(1.05, 0.78, 0.55);
const DARK: Vec3 = Vec3::new(0.62, 0.45, 0.34);
const STONE: Vec3 = Vec3::new(1.0, 1.03, 1.06);
const STEEL: Vec3 = Vec3::new(1.05, 1.08, 1.12);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }
/// A squared beam from one point to another.
fn beam(m: &mut Mb, a: Vec3, b: Vec3, wide: f32) {
    let d = b - a;
    let up = d.normalize();
    let q = Quat::from_rotation_arc(Vec3::Y, up);
    m.at(Mat4::from_rotation_translation(q, (a + b) * 0.5), |m| m.cube(Vec3::ZERO, vec3(wide, d.length() * 0.5, wide), wide * 0.18));
}
fn wheel(m: &mut Mb, c: Vec3, r: f32, thick: f32) {
    m.at(Mat4::from_translation(c) * rz(PI / 2.0), |m| {
        m.lathe(&[(0.0, -thick), (r * 0.30, -thick), (r * 0.34, -thick * 0.4), (r * 0.78, -thick * 0.4), (r * 0.82, -thick), (r, -thick), (r, thick * 0.6), (r * 1.18, thick * 0.7), (r * 1.18, thick), (r * 0.82, thick), (r * 0.78, thick * 0.4), (r * 0.34, thick * 0.4), (r * 0.30, thick * 1.2), (0.0, thick * 1.2)], 18, false, 0.0);
    });
}
fn bolts(m: &mut Mb, at: &[Vec3], r: f32) { for p in at { m.ball(*p, Vec3::splat(r), 6); } }

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 6271 + 17);
    m.scale = 0.9;
    match id {
        // Two posts and a cap across a gallery: x is along it, the posts stand to either side on z.
        Id::PitProp => {
            m.set(BARK, WOOD * 0.95);
            for s in [-1.0f32, 1.0] {
                m.tube(&[vec3(0.03, -0.10, s * 0.92), vec3(-0.02, 1.0, s * 0.88), vec3(0.01, 2.12, s * 0.80)], &[0.105, 0.092, 0.086], 9);
                m.set(ROCK, STONE * 0.8);
                m.at(mv(0.0, 0.0, s * 0.92), |m| m.lathe(&[(0.20, -0.06), (0.19, 0.04), (0.10, 0.07)], 7, true, 0.4));
                m.set(BARK, WOOD * 0.95);
            }
            m.tube(&[vec3(0.02, 2.16, -1.02), vec3(-0.02, 2.22, 0.0), vec3(0.0, 2.16, 1.02)], &[0.095, 0.105, 0.095], 9);
            m.set(TIMBER, WOOD * 0.8);
            for s in [-1.0f32, 1.0] { beam(m, vec3(0.0, 1.62, s * 0.84), vec3(0.0, 2.10, s * 0.42), 0.040); m.cube(vec3(0.0, 2.315, s * 0.50), vec3(0.42, 0.022, 0.14), 0.006); m.cube(vec3(0.0, 2.340, s * 0.16), vec3(0.42, 0.022, 0.14), 0.006); }
            m.set(IRON, W * 0.9);
            for s in [-1.0f32, 1.0] { m.ring(vec3(0.0, 2.02, s * 0.805), 0.092, 0.012, 14, Vec3::Y); }
        }
        // One length of track, 1.25 m along x.
        Id::Track => {
            m.set(TIMBER, DARK);
            for k in 0..3 { let x = -0.417 + 0.417 * k as f32; m.cube(vec3(x + 0.02 * (rng.f() - 0.5), 0.030, 0.0), vec3(0.075, 0.032, 0.46), 0.010); }
            for s in [-1.0f32, 1.0] {
                m.set(IRON, STEEL);
                m.cube(vec3(0.0, 0.070, s * 0.30), vec3(0.625, 0.008, 0.045), 0.0);
                m.cube(vec3(0.0, 0.090, s * 0.30), vec3(0.625, 0.016, 0.010), 0.0);
                m.cube(vec3(0.0, 0.115, s * 0.30), vec3(0.625, 0.012, 0.024), 0.004);
                m.set(COPPER, W * 0.8);
                for k in 0..3 { let x = -0.417 + 0.417 * k as f32; bolts(m, &[vec3(x, 0.082, s * 0.335), vec3(x, 0.082, s * 0.265)], 0.013); }
            }
        }
        // Runs along x on the track.
        Id::Cart => {
            m.set(IRON, STEEL * 0.8);
            for x in [-0.30f32, 0.30] {
                m.at(ry(PI / 2.0), |m| { for s in [-1.0f32, 1.0] { m.at(mv(s * 0.30, 0.252, x) * Mat4::from_scale(vec3(s, 1.0, 1.0)), |m| wheel(m, Vec3::ZERO, 0.125, 0.028)); } });
                m.rod(vec3(x, 0.252, -0.34), vec3(x, 0.252, 0.34), 0.020);
            }
            m.set(TIMBER, DARK * 1.1);
            for s in [-1.0f32, 1.0] { m.cube(vec3(0.0, 0.35, s * 0.20), vec3(0.56, 0.045, 0.040), 0.010); }
            // A tub that widens to the top.
            let ring = |y: f32, t: f32| [vec3(-0.42 - t, y, -0.28 - t), vec3(0.42 + t, y, -0.28 - t), vec3(0.42 + t, y, 0.28 + t), vec3(-0.42 - t, y, 0.28 + t)];
            let (lo, hi) = (ring(0.40, 0.0), ring(0.88, 0.12));
            m.set(COPPER, vec3(0.95, 0.90, 0.85));
            for k in 0..4 { let n = (k + 1) % 4; m.poly(&[lo[k], hi[k], hi[n], lo[n]]); m.poly(&[lo[n] * vec3(0.96, 1.0, 0.94) + Vec3::Y * 0.02, hi[n] * vec3(0.96, 1.0, 0.94), hi[k] * vec3(0.96, 1.0, 0.94), lo[k] * vec3(0.96, 1.0, 0.94) + Vec3::Y * 0.02]); }
            m.poly(&[lo[0], lo[1], lo[2], lo[3]]);
            m.poly(&[lo[3] + Vec3::Y * 0.02, lo[2] + Vec3::Y * 0.02, lo[1] + Vec3::Y * 0.02, lo[0] + Vec3::Y * 0.02]);
            m.set(IRON, STEEL);
            for k in 0..4 { let n = (k + 1) % 4; m.rod(hi[k], hi[n], 0.020); m.rod(lo[k], hi[k], 0.016); bolts(m, &[lo[k].lerp(hi[k], 0.25) + (lo[n] - lo[k]).normalize() * 0.05, lo[k].lerp(hi[k], 0.75) + (lo[n] - lo[k]).normalize() * 0.05], 0.014); }
            for s in [-1.0f32, 1.0] { m.set(IRON, STEEL * 0.8); m.cube(vec3(s * 0.62, 0.35, 0.0), vec3(0.06, 0.030, 0.050), 0.008); m.ring(vec3(s * 0.70, 0.35, 0.0), 0.040, 0.010, 12, Vec3::Y); }
        }
        // What lies in a full cart.
        Id::CartLoad => {
            for k in 0..26 {
                let (x, z) = ((rng.f() - 0.5) * 0.82, (rng.f() - 0.5) * 0.56);
                let r = 0.07 + 0.06 * rng.f();
                m.set(ROCK, STONE * (0.45 + 0.35 * rng.f()));
                m.at(mv(x, 0.76 + 0.13 * (1.0 - (x / 0.45).powi(2)) * (1.0 - (z / 0.3).powi(2)).max(0.0) + 0.03 * rng.f(), z) * ry(k as f32) * rx(k as f32 * 1.7), |m| m.lathe(&[(0.0, -r), (r * 0.8, -r * 0.5), (r, r * 0.2), (r * 0.5, r * 0.8), (0.0, r)], 6, true, 0.0));
            }
        }
        // A lamp on an iron hook, stuck in the ground by the wall.
        Id::MineLamp => {
            m.set(IRON, STEEL * 0.8);
            m.tube(&[vec3(0.0, -0.05, 0.0), vec3(0.0, 1.62, 0.0), vec3(0.0, 1.78, 0.05), vec3(0.0, 1.80, 0.14), vec3(0.0, 1.72, 0.20)], &[0.020, 0.018, 0.016, 0.013, 0.010], 8);
            m.set(ROCK, STONE * 0.8);
            m.lathe(&[(0.15, -0.02), (0.13, 0.05), (0.03, 0.08)], 7, true, 0.3);
            m.at(mv(0.0, 1.38, 0.20), |m| {
                m.set(COPPER, W);
                m.ring(vec3(0.0, 0.33, 0.0), 0.030, 0.006, 12, Vec3::X);
                m.lathe(&[(0.0, 0.30), (0.02, 0.30), (0.075, 0.25), (0.080, 0.235), (0.0, 0.235)], 12, false, 0.0);
                m.lathe(&[(0.0, 0.0), (0.085, 0.0), (0.085, 0.045), (0.060, 0.055), (0.0, 0.055)], 12, false, 0.0);
                for k in 0..4 { let a = TAU * k as f32 / 4.0; m.rod(vec3(a.cos() * 0.072, 0.04, a.sin() * 0.072), vec3(a.cos() * 0.072, 0.24, a.sin() * 0.072), 0.005); }
                m.glow(vec3(1.0, 0.74, 0.40), 2.6);
                m.lathe(&[(0.042, 0.056), (0.056, 0.10), (0.052, 0.19), (0.036, 0.234)], 12, false, 0.0);
            });
        }
        // The frame over a shaft: four legs, a drum with its crank, a wheel at the top.
        Id::Winch => {
            m.set(TIMBER, WOOD);
            for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { beam(m, vec3(x * 1.42, 0.0, z * 1.42), vec3(x * 0.34, 3.30, z * 0.34), 0.075); } }
            for (y, r) in [(1.55f32, 0.925f32), (2.70, 0.555)] { for (a, b) in [((-1.0, -1.0), (1.0, -1.0)), ((1.0, 1.0), (-1.0, 1.0))] { beam(m, vec3(a.0 * r, y, a.1 * r), vec3(b.0 * r, y, b.1 * r), 0.045); } for s in [-1.0f32, 1.0] { if y > 2.0 || s < 0.0 { beam(m, vec3(s * r, y, -r), vec3(s * r, y, r), 0.045); } } }
            m.cube(vec3(0.0, 3.34, 0.0), vec3(0.48, 0.06, 0.48), 0.02);
            m.set(TIMBER, DARK * 1.15);
            for s in [-1.0f32, 1.0] { m.at(mv(s * 0.36, 3.86, 0.0) * rz(-s * 0.74), |m| { for k in 0..4 { m.cube(vec3(0.0, 0.0, -0.42 + 0.28 * k as f32), vec3(0.50, 0.018, 0.135), 0.006); } }); }
            for z in [-0.40f32, 0.40] { beam(m, vec3(0.0, 3.36, z), vec3(0.0, 4.16, z), 0.035); }
            // Planks round the hole.
            for k in 0..4 { m.at(ry(k as f32 * PI / 2.0), |m| for j in 0..2 { m.set(TIMBER, WOOD * (0.78 + 0.1 * rng.f())); m.cube(vec3(0.0, 0.035, 1.42 + 0.21 * j as f32), vec3(1.30 + 0.20 * j as f32, 0.030, 0.10), 0.010); }); }
            m.set(IRON, STEEL);
            m.at(mv(0.0, 3.05, 0.0), |m| wheel(m, Vec3::ZERO, 0.24, 0.05));
            m.rod(vec3(-0.40, 3.05, 0.0), vec3(0.40, 3.05, 0.0), 0.025);
            // The drum stands to one side.
            m.set(TIMBER, WOOD * 0.9);
            for z in [-0.45f32, 0.45] { beam(m, vec3(-1.62, 0.0, z), vec3(-1.62, 0.92, z), 0.060); }
            m.set(ROPE, W);
            m.rod(vec3(-1.62, 0.80, -0.36), vec3(-1.62, 0.80, 0.36), 0.115);
            for k in 0..9 { m.ring(vec3(-1.62, 0.80, -0.32 + 0.08 * k as f32), 0.125, 0.020, 18, Vec3::Z); }
            m.rod(vec3(-1.54, 0.90, 0.0), vec3(-0.18, 3.18, 0.0), 0.016);
            m.set(IRON, STEEL);
            m.rod(vec3(-1.62, 0.80, 0.36), vec3(-1.62, 0.80, 0.66), 0.022);
            m.rod(vec3(-1.62, 0.80, 0.64), vec3(-1.62, 0.52, 0.64), 0.018);
            m.rod(vec3(-1.62, 0.52, 0.62), vec3(-1.62, 0.52, 0.80), 0.022);
        }
        // The floor that goes down the shaft; its rope is drawn apart.
        Id::Platform => {
            for k in 0..7 { let z = -0.81 + 0.27 * k as f32; let w = (1.02f32 * 1.02 - z * z * 0.86).max(0.1).sqrt().min(0.98); m.set(TIMBER, WOOD * (0.80 + 0.18 * rng.f())); m.cube(vec3(0.0, -0.030, z), vec3(w, 0.030, 0.128), 0.010); }
            m.set(IRON, STEEL * 0.8);
            for s in [-1.0f32, 1.0] { m.cube(vec3(s * 0.55, -0.085, 0.0), vec3(0.04, 0.028, 0.90), 0.006); m.tube(&[vec3(s * 0.86, 0.0, 0.0), vec3(s * 0.84, 1.90, 0.0), vec3(s * 0.40, 2.25, 0.0), vec3(0.0, 2.36, 0.0)], &[0.022], 8); }
            m.ring(vec3(0.0, 2.42, 0.0), 0.060, 0.016, 14, Vec3::X);
        }
        Id::Rope => { m.set(ROPE, W); m.rod(Vec3::ZERO, Vec3::Y, 0.018); }
        // A frame with a boiler; the bit below it turns and goes up and down.
        Id::DrillRig => {
            m.set(IRON, STEEL * 0.85);
            for k in 0..3 { let a = TAU * k as f32 / 3.0 + 0.5; let d = vec3(a.cos(), 0.0, a.sin()); beam(m, d * 0.92, d * 0.20 + Vec3::Y * 2.30, 0.045); m.at(Mat4::from_translation(d * 0.92), |m| m.lathe(&[(0.17, 0.0), (0.16, 0.05), (0.07, 0.09)], 8, true, 0.0)); }
            m.ring(vec3(0.0, 1.20, 0.0), 0.545, 0.030, 24, Vec3::Y);
            m.set(COPPER, W);
            m.lathe(&[(0.0, 2.18), (0.16, 2.18), (0.30, 2.30), (0.31, 2.66), (0.22, 2.80), (0.08, 2.84), (0.08, 3.02), (0.12, 3.04), (0.0, 3.04)], 18, false, 0.0);
            m.ring(vec3(0.0, 2.42, 0.0), 0.312, 0.016, 24, Vec3::Y);
            m.ring(vec3(0.0, 2.60, 0.0), 0.312, 0.016, 24, Vec3::Y);
            bolts(m, &(0..10).map(|k| { let a = TAU * k as f32 / 10.0; vec3(a.cos() * 0.315, 2.51, a.sin() * 0.315) }).collect::<Vec<_>>(), 0.018);
            m.glow(vec3(1.0, 0.46, 0.14), 1.6);
            m.at(mv(0.0, 2.50, 0.302), |m| m.at(rx(PI / 2.0), |m| m.lathe(&[(0.085, 0.0), (0.0, 0.02)], 12, false, 0.0)));
            // A chute and a box for what comes up.
            m.set(TIMBER, WOOD * 0.9);
            m.cube(vec3(1.02, 0.26, 0.0), vec3(0.34, 0.24, 0.30), 0.02);
            m.cube(vec3(1.02, 0.52, 0.0), vec3(0.37, 0.025, 0.33), 0.01);
            m.set(IRON, STEEL);
            for z in [-0.18f32, 0.18] { m.cube(vec3(1.02, 0.28, z), vec3(0.352, 0.262, 0.022), 0.004); }
            m.set(COPPER, W * 0.9);
            m.at(mv(0.60, 0.70, 0.0) * rz(-0.62), |m| { m.cube(vec3(0.0, 0.0, 0.0), vec3(0.34, 0.012, 0.12), 0.0); for s in [-1.0f32, 1.0] { m.cube(vec3(0.0, 0.05, s * 0.12), vec3(0.34, 0.05, 0.010), 0.0); } });
        }
        Id::DrillBit => {
            m.set(IRON, STEEL);
            m.rod(vec3(0.0, 0.10, 0.0), vec3(0.0, 2.25, 0.0), 0.045);
            let mut p = vec![];
            for k in 0..=36 { let a = k as f32 * 0.52; let t = k as f32 / 36.0; let r = 0.05 + 0.13 * (t * 4.0).min(1.0); p.push(vec3(a.cos() * r, -0.35 + 1.15 * t, a.sin() * r)); }
            m.tube(&p, &[0.026], 6);
            m.lathe(&[(0.0, -0.45), (0.05, -0.36), (0.055, 0.12), (0.0, 0.12)], 8, false, 0.0);
        }
        // Brick furnace with a crucible and a mould; it feeds itself from the crates.
        Id::Smelter => {
            m.set(ROCK, STONE * 0.75);
            m.lathe(&[(0.74, 0.0), (0.72, 0.14), (0.62, 0.16)], 12, true, 0.0);
            for row in 0..6 { for k in 0..12 {
                let (a, y) = (TAU * (k as f32 + 0.5 * (row % 2) as f32) / 12.0, 0.25 + row as f32 * 0.17);
                if row < 3 && (a - PI / 2.0).abs() < 0.34 { continue; }
                let r = 0.56 - 0.045 * row as f32;
                m.set(CERAMIC, vec3(0.95, 0.56, 0.42) * (0.75 + 0.3 * rng.f()));
                m.at(ry(-a) * mv(r, y, 0.0), |m| m.cube(Vec3::ZERO, vec3(0.10, 0.080, 0.138 - 0.011 * row as f32), 0.014));
            } }
            m.set(COPPER, W);
            m.lathe(&[(0.38, 1.22), (0.34, 1.28), (0.17, 1.46), (0.13, 1.60), (0.13, 2.30), (0.17, 2.32), (0.17, 2.38), (0.11, 2.38), (0.11, 1.60)], 16, false, 0.0);
            m.set(IRON, STEEL * 0.8);
            for y in [0.55f32, 1.06] { m.ring(vec3(0.0, y, 0.0), 0.62 - 0.27 * (y - 0.25), 0.018, 26, Vec3::Y); }
            m.glow(vec3(1.0, 0.42, 0.12), 2.2);
            m.lathe(&[(0.40, 0.17), (0.0, 0.18)], 12, false, 0.0);
            m.at(mv(0.0, 0.36, 0.45), |m| m.cube(Vec3::ZERO, vec3(0.12, 0.12, 0.02), 0.0));
            // Moulds on a stone sill, with a bar cooling.
            m.set(ROCK, STONE * 0.85);
            m.cube(vec3(0.0, 0.10, 0.86), vec3(0.36, 0.10, 0.18), 0.02);
            for x in [-0.20f32, 0.0, 0.20] { m.set(IRON, STEEL * if x == 0.0 { 1.3 } else { 0.7 }); m.cube(vec3(x, 0.215, 0.86), vec3(0.060, 0.022, 0.13), 0.010); }
        }
        // A knot of broken lumps, in a grey that takes the colour of any ore.
        Id::Nugget => {
            m.scale = 2.2;
            for k in 0..15 {
                let d = vec3(rng.f() - 0.5, (rng.f() - 0.5) * 0.8, rng.f() - 0.5).normalize_or(Vec3::X);
                let r = if k == 0 { 0.62 } else { 0.24 + 0.24 * rng.f() };
                let c = if k == 0 { Vec3::ZERO } else { d * (0.42 + 0.34 * rng.f()) };
                let squash = vec3(0.75 + 0.5 * rng.f(), 0.6 + 0.4 * rng.f(), 0.75 + 0.5 * rng.f());
                m.set(IRON, STEEL * (0.65 + 0.5 * rng.f()));
                m.at(Mat4::from_translation(c) * ry(rng.f() * TAU) * rx(rng.f() * TAU) * Mat4::from_scale(squash), |m| {
                    let mut ring = |y: f32, s: f32| -> Vec<Vec3> { (0..6).map(|j| { let a = TAU * (j as f32 + 0.35 * rng.f()) / 6.0; vec3(a.cos() * s, y + 0.16 * r * (rng.f() - 0.5), a.sin() * s) * vec3(r, 1.0, r) }).collect() };
                    let (lo, mid, hi) = (ring(-r * 0.72, 0.50), ring(-r * 0.05, 1.0), ring(r * 0.62, 0.62));
                    for j in 0..6 { let n = (j + 1) % 6; m.poly(&[lo[j], mid[j], mid[n], lo[n]]); m.poly(&[mid[j], hi[j], hi[n], mid[n]]); m.poly(&[hi[j], Vec3::Y * r * 0.88, hi[n]]); m.poly(&[lo[n], Vec3::Y * -r * 0.92, lo[j]]); }
                });
            }
        }
        Id::Shard => {
            for k in 0..11 {
                let d = vec3(rng.f() - 0.5, rng.f() - 0.4, rng.f() - 0.5).normalize_or(Vec3::Y);
                let (l, r) = (0.75 + 0.55 * rng.f(), 0.13 + 0.10 * rng.f());
                m.set(GLASS, W); m.emi = 0.35;
                m.at(Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, d)), |m| m.lathe(&[(r * 0.7, -0.1), (r, l * 0.55), (0.0, l)], 6, true, k as f32));
            }
            m.set(ROCK, STONE * 0.6);
            m.ball(Vec3::ZERO, Vec3::splat(0.36), 8);
        }
        // Held along -z like the cutter: head up, handle down.
        Id::Pick => {
            m.set(TIMBER, WOOD);
            m.tube(&[vec3(0.0, -0.36, 0.0), vec3(0.0, 0.0, 0.012), vec3(0.0, 0.42, 0.0)], &[0.021, 0.018, 0.023], 9);
            m.set(ROPE, W);
            for k in 0..6 { m.ring(vec3(0.0, -0.30 + 0.030 * k as f32, 0.0), 0.021, 0.008, 10, Vec3::Y); }
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.40, 0.0), vec3(0.030, 0.045, 0.045), 0.008);
            m.set(IRON, STEEL * 1.15);
            m.tube(&[vec3(0.0, 0.40, 0.02), vec3(0.0, 0.405, -0.14), vec3(0.0, 0.365, -0.27), vec3(0.0, 0.29, -0.37)], &[0.030, 0.027, 0.018, 0.003], 7);
            m.tube(&[vec3(0.0, 0.40, -0.02), vec3(0.0, 0.40, 0.12), vec3(0.0, 0.385, 0.17)], &[0.030, 0.026, 0.020], 7);
            // The broad blade behind, spreading to its edge.
            let e = |x: f32, y: f32, z: f32| vec3(x, y, z);
            let (a, b, c) = ([e(-0.020, 0.405, 0.14), e(0.020, 0.405, 0.14), e(0.020, 0.372, 0.14), e(-0.020, 0.372, 0.14)], [e(-0.026, 0.386, 0.21), e(0.026, 0.386, 0.21), e(0.026, 0.368, 0.21), e(-0.026, 0.368, 0.21)], [e(-0.034, 0.348, 0.275), e(0.034, 0.348, 0.275), e(0.034, 0.344, 0.275), e(-0.034, 0.344, 0.275)]);
            for (a, b) in [(a, b), (b, c)] { for k in 0..4 { let n = (k + 1) % 4; m.poly(&[a[n], b[n], b[k], a[k]]); } }
            m.poly(&[c[3], c[2], c[1], c[0]]);
        }
        Id::DrillGun => {
            m.set(COPPER, W);
            m.at(rx(-PI / 2.0), |m| m.lathe(&[(0.0, -0.20), (0.055, -0.19), (0.075, -0.14), (0.075, 0.10), (0.055, 0.14), (0.055, 0.20), (0.0, 0.20)], 16, false, 0.0));
            m.set(IRON, STEEL);
            for z in [-0.09f32, 0.05] { m.ring(vec3(0.0, 0.0, z), 0.077, 0.008, 18, Vec3::Z); }
            m.at(rx(-PI / 2.0), |m| { m.lathe(&[(0.050, 0.20), (0.060, 0.23), (0.040, 0.40), (0.0, 0.62)], 12, false, 0.0); });
            let mut p = vec![];
            for k in 0..=30 { let (a, t) = (k as f32 * 0.6, k as f32 / 30.0); let r = 0.066 * (1.0 - t * 0.85); p.push(vec3(a.cos() * r, a.sin() * r, -0.22 - 0.38 * t)); }
            m.tube(&p, &[0.010], 5);
            m.set(TIMBER, WOOD);
            m.tube(&[vec3(0.0, -0.05, 0.12), vec3(0.0, -0.20, 0.17)], &[0.022, 0.026], 8);
            m.tube(&[vec3(0.0, -0.06, -0.10), vec3(0.0, -0.18, -0.12)], &[0.020, 0.022], 8);
            m.glow(vec3(1.0, 0.50, 0.16), 1.8);
            m.at(mv(0.0, 0.078, -0.02), |m| m.lathe(&[(0.0, 0.0), (0.026, 0.0), (0.030, 0.03), (0.020, 0.055), (0.0, 0.06)], 10, false, 0.0));
        }
        Id::Keg => {
            m.set(TIMBER, WOOD * 0.8);
            m.lathe(&[(0.0, 0.0), (0.11, 0.0), (0.145, 0.10), (0.15, 0.17), (0.145, 0.24), (0.11, 0.34), (0.0, 0.34)], 12, true, 0.0);
            m.set(IRON, STEEL * 0.8);
            for y in [0.06f32, 0.28] { m.ring(vec3(0.0, y, 0.0), 0.130, 0.010, 18, Vec3::Y); }
            m.set(LINEN, vec3(0.9, 0.22, 0.14));
            m.lathe(&[(0.152, 0.13), (0.155, 0.17), (0.152, 0.21)], 12, false, 0.0);
            m.set(ROPE, W);
            m.tube(&[vec3(0.0, 0.33, 0.0), vec3(0.02, 0.42, 0.01), vec3(0.06, 0.47, 0.0)], &[0.010, 0.008], 6);
        }
        Id::Chip => { m.set(ROCK, STONE); m.lathe(&[(0.0, -1.0), (0.8, -0.4), (1.0, 0.3), (0.4, 0.9), (0.0, 1.0)], 5, true, 0.3); }
        _ => return false,
    }
    true
}
