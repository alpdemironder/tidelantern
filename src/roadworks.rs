//! Models for the toll road: the old rings, the rings players build, and base stones.
use crate::mesh::*;
use crate::util::Rng;
use glam::*;
use std::f32::consts::TAU;

const SLATE: Vec3 = Vec3::new(0.80, 0.90, 0.98);
const PALE: Vec3 = Vec3::new(1.12, 1.08, 1.0);
const VERDI: Vec3 = Vec3::new(0.85, 1.0, 1.0);
pub const LIGHT: Vec3 = Vec3::new(0.30, 1.0, 0.86);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }

/// A ring of cut stones standing in the xy plane, bound in copper, with a mark cut into every other stone.
fn ring(m: &mut Mb, rng: &mut Rng, mid: f32, half: Vec3, n: usize, worn: f32) {
    for k in 0..n {
        let a = TAU * (k as f32 + 0.5) / n as f32;
        let j = |r: &mut Rng, v: f32| (r.f() - 0.5) * 2.0 * v * worn;
        let tone = 0.80 + 0.26 * rng.f();
        let place = rz(a) * mv(mid + j(rng, 0.035), 0.0, j(rng, 0.03)) * rz(j(rng, 0.03));
        m.set(ROCK, if k % 2 == 0 { SLATE } else { PALE } * tone);
        m.at(place, |m| m.cube(Vec3::ZERO, vec3(half.x, half.y, half.z * if k % 2 == 0 { 1.06 } else { 0.96 }), half.x * 0.14));
        if k % 2 == 0 {
            m.glow(LIGHT, 1.5);
            for s in [-1.0f32, 1.0] { m.at(place, |m| {
                let z = s * half.z * 1.07;
                m.cube(vec3(0.0, 0.0, z), vec3(half.x * 0.42, half.y * 0.07, 0.008), 0.002);
                m.cube(vec3(half.x * [0.42, -0.36, 0.1][k / 2 % 3], 0.0, z), vec3(half.x * 0.07, half.y * [0.42, 0.55, 0.34][k / 2 % 3], 0.008), 0.002);
            }); }
        }
    }
    m.set(COPPER, VERDI);
    for s in [-1.0f32, 1.0] { m.ring(vec3(0.0, 0.0, s * half.z * 0.80), mid - half.x, half.x * 0.13, 40, Vec3::Z); }
    m.ring(Vec3::ZERO, mid - half.x * 1.02, half.x * 0.09, 40, Vec3::Z);
}
/// The claw that holds a pearl, standing on its origin.
fn crown(m: &mut Mb, k: f32) {
    m.set(COPPER, VERDI);
    m.lathe(&[(0.26 * k, -0.04 * k), (0.24 * k, 0.05 * k), (0.12 * k, 0.09 * k), (0.10 * k, 0.16 * k), (0.15 * k, 0.20 * k), (0.0, 0.21 * k)], 14, false, 0.0);
    for n in 0..4 {
        let a = TAU * n as f32 / 4.0 + 0.4;
        let p = |r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r) * k;
        m.tube(&[p(0.12, 0.18), p(0.20, 0.27), p(0.19, 0.40), p(0.10, 0.49)], &[0.026 * k, 0.022 * k, 0.017 * k, 0.008 * k], 6);
    }
}

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 7919 + 5);
    m.scale = 0.9;
    match id {
        // An old ring of the toll road: x across it, z through it, its middle at OLD_MID.
        Id::GateOld => {
            m.at(mv(0.0, OLD_MID, 0.0), |m| ring(m, &mut rng, 2.28, vec3(0.28, 0.33, 0.25), 22, 1.0));
            // Two stepped feet hold it.
            for s in [-1.0f32, 1.0] {
                for (y, x, hx, hy, hz) in [(0.0, 2.34, 0.60, 0.42, 0.56), (0.62, 2.42, 0.44, 0.30, 0.44), (1.12, 2.50, 0.32, 0.26, 0.36)] {
                    m.set(ROCK, SLATE * (0.72 + 0.16 * rng.f()));
                    m.at(mv(s * x, y, 0.0) * Mat4::from_rotation_y((rng.f() - 0.5) * 0.08), |m| m.cube(Vec3::ZERO, vec3(hx, hy, hz), 0.05));
                }
                m.set(COPPER, VERDI);
                for z in [-1.0f32, 1.0] { m.tube(&[vec3(s * 2.86, 0.38, z * 0.30), vec3(s * 2.72, 1.05, z * 0.34), vec3(s * 2.50, 1.62, z * 0.27)], &[0.045, 0.04, 0.03], 7); }
                m.set(MOSS, vec3(0.9, 1.25, 0.9));
                for k in 0..4 { m.ball(vec3(s * (2.0 + 0.22 * k as f32), 0.40 - 0.03 * k as f32, if k % 2 == 0 { 0.42 } else { -0.40 }), vec3(0.20, 0.07, 0.15), 8); }
            }
            // A worn step to stand on, on either side.
            m.set(ROCK, PALE * 0.80);
            m.cube(vec3(0.0, -0.06, 0.0), vec3(1.55, 0.13, 0.95), 0.04);
            m.set(ROCK, SLATE * 0.85);
            m.cube(vec3(0.0, -0.13, 0.0), vec3(1.85, 0.12, 1.35), 0.04);
            m.at(mv(0.0, OLD_MID + 2.56, 0.0), |m| crown(m, 1.0));
        }
        // A ring from the build menu: slim, on two copper shoes, its middle at NEW_MID.
        Id::GateNew => {
            m.at(mv(0.0, NEW_MID, 0.0), |m| ring(m, &mut rng, 0.98, vec3(0.115, 0.165, 0.10), 18, 0.15));
            for s in [-1.0f32, 1.0] {
                m.set(COPPER, VERDI);
                m.at(mv(s * 0.72, 0.0, 0.0), |m| m.lathe(&[(0.24, 0.0), (0.24, 0.05), (0.13, 0.11), (0.09, 0.26), (0.10, 0.40), (0.0, 0.44)], 12, false, 0.0));
                m.tube(&[vec3(s * 0.72, 0.30, 0.0), vec3(s * 0.98, 0.62, 0.0), vec3(s * 1.09, 1.02, 0.0)], &[0.055, 0.045, 0.03], 8);
                m.set(ROCK, SLATE * 0.8);
                m.cube(vec3(s * 0.40, 0.05, 0.0), vec3(0.42, 0.05, 0.17), 0.02);
            }
            m.at(mv(0.0, NEW_MID + 1.08, 0.0), |m| crown(m, 0.44));
        }
        // Bright arcs that wheel inside a ring of radius one.
        Id::GateArcs => {
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0;
                let l = [1.25, 0.8, 1.0][k];
                m.glow(LIGHT, 2.6);
                m.tube(&(0..=12).map(|n| { let b = a + l * n as f32 / 12.0; vec3(b.cos(), b.sin(), 0.0) }).collect::<Vec<_>>(), &(0..=12).map(|n| 0.004 + 0.017 * (n as f32 / 12.0 * std::f32::consts::PI).sin().max(0.0)).collect::<Vec<_>>(), 6);
            }
        }
        // The sheet of light that hangs in a ring that is awake: a disc of radius one.
        Id::GateFilm => {
            m.glow(LIGHT, 1.0);
            let p = |k: usize| { let a = TAU * k as f32 / 40.0; vec3(a.cos(), a.sin(), 0.0) };
            for k in 0..40 { m.poly(&[Vec3::ZERO, p(k), p(k + 1)]); }
        }
        Id::GatePearl => { m.glow(vec3(0.85, 1.0, 0.94), 1.6); m.ball(Vec3::ZERO, Vec3::splat(0.15), 14); }
        // The stone of a base: six-sided, five grooves for five levels, a lantern in its head.
        Id::BaseStone => {
            m.set(ROCK, SLATE * 0.72);
            m.lathe(&[(0.46, 0.0), (0.46, 0.09), (0.40, 0.13)], 6, true, 0.0);
            m.set(ROCK, SLATE);
            let mut side = vec![(0.36, 0.12)];
            for n in 0..5 { let y = band(n); let r = 0.36 - 0.10 * y; side.extend([(r, y - 0.034), (r - 0.035, y - 0.022), (r - 0.035, y + 0.022), (r, y + 0.034)]); }
            side.extend([(0.262, 1.02), (0.30, 1.06), (0.30, 1.11), (0.0, 1.12)]);
            m.lathe(&side, 6, true, 0.0);
            m.set(COPPER, VERDI);
            for k in 0..6 { let a = TAU * k as f32 / 6.0; let (c, s) = (a.cos() * 0.23, a.sin() * 0.23); m.rod(vec3(c, 1.10, s), vec3(c, 1.40, s), 0.022); }
            m.ring(vec3(0.0, 1.13, 0.0), 0.25, 0.022, 18, Vec3::Y);
            m.lathe(&[(0.31, 1.38), (0.32, 1.41), (0.18, 1.50), (0.06, 1.54), (0.05, 1.58), (0.0, 1.62)], 6, true, 0.0);
            m.glow(vec3(1.0, 0.62, 0.26), 2.4);
            m.ball(vec3(0.0, 1.25, 0.0), vec3(0.09, 0.115, 0.09), 12);
        }
        // One groove filled with light; its middle is the origin, made for the lowest groove.
        Id::BaseBand => { m.glow(LIGHT, 1.7); m.lathe(&[(0.0, -0.021), (0.338, -0.021), (0.338, 0.021), (0.0, 0.021)], 6, true, 0.0); }
        _ => return false,
    }
    true
}
pub const OLD_MID: f32 = 1.95;
pub const NEW_MID: f32 = 1.16;
/// Height of a groove on the base stone.
pub fn band(n: usize) -> f32 { 0.28 + 0.155 * n as f32 }
