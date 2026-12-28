//! Models for the workshop, the machines, the newer tools, and the animals that came later.
use crate::human::{cap, ell, smax, smin};
use crate::mesh::*;
use crate::nature::{blotch, eye, hide, mirror, sculpt, Coat};
use crate::util::*;
use glam::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const W: Vec3 = Vec3::ONE;
const TEAL: Vec3 = Vec3::new(0.45, 0.78, 0.80);
const WOOD: Vec3 = Vec3::new(1.25, 0.92, 0.66);
const WARM: Vec3 = Vec3::new(1.0, 0.56, 0.20);
const MINT: Vec3 = Vec3::new(0.35, 1.0, 0.85);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }
/// A turned shape standing at a place.
fn turned(m: &mut Mb, x: f32, y: f32, z: f32, prof: &[P2], n: usize) { m.at(mv(x, y, z), |m| m.lathe(prof, n, false, 0.0)); }
/// Sway value for a part that swings freely, such as a tail: the shader reads anything over 9 that way.
fn loose(a: f32) -> f32 { if a > 0.01 { 10.0 + a } else { 0.0 } }

pub fn build(id: Id, m: &mut Mb) -> bool {
    match id {
        // ---- workshop ----
        Id::Bench => {
            m.set(BARK, WOOD);
            for x in [-0.33f32, -0.11, 0.11, 0.33] { m.cube(vec3(x, 0.84, 0.0), vec3(0.105, 0.045, 0.40), 0.012); }
            m.set(IRON, W);
            for x in [-0.36, 0.36] { for z in [-0.30, 0.30] { m.cube(vec3(x, 0.40, z), vec3(0.035, 0.40, 0.035), 0.01); } m.rod(vec3(x, 0.20, -0.30), vec3(x, 0.20, 0.30), 0.02); }
            m.set(BARK, WOOD * 0.8);
            m.cube(vec3(0.0, 0.24, 0.0), vec3(0.34, 0.025, 0.28), 0.01);
            // Vice, saw and a rack of tools.
            m.set(COPPER, W);
            m.cube(vec3(-0.34, 0.95, 0.26), vec3(0.055, 0.07, 0.05), 0.012);
            m.cube(vec3(-0.34, 0.95, 0.38), vec3(0.055, 0.07, 0.025), 0.012);
            m.rod(vec3(-0.34, 0.93, 0.28), vec3(-0.34, 0.93, 0.47), 0.014);
            m.rod(vec3(-0.40, 0.93, 0.47), vec3(-0.28, 0.93, 0.47), 0.010);
            m.set(IRON, W);
            for x in [-0.40, 0.40] { m.rod(vec3(x, 0.88, -0.36), vec3(x, 1.50, -0.36), 0.020); }
            m.set(BARK, WOOD);
            m.cube(vec3(0.0, 1.42, -0.36), vec3(0.44, 0.045, 0.018), 0.008);
            for (k, x) in [-0.30f32, -0.12, 0.06, 0.25].into_iter().enumerate() {
                m.set(CERAMIC, [TEAL, vec3(1.0, 0.5, 0.35), W, TEAL][k]);
                m.rod(vec3(x, 1.40, -0.33), vec3(x, 1.24, -0.33), 0.017);
                m.set(IRON, vec3(0.8, 0.9, 0.95));
                m.cube(vec3(x, 1.12, -0.33), [vec3(0.012, 0.12, 0.010), vec3(0.050, 0.035, 0.022), vec3(0.028, 0.10, 0.005), vec3(0.040, 0.02, 0.02)][k], 0.004);
            }
            m.set(CERAMIC, vec3(1.0, 0.95, 0.86));
            m.cube(vec3(0.12, 0.90, 0.08), vec3(0.13, 0.006, 0.09), 0.002);
            m.glow(WARM, 1.0);
            m.ball(vec3(0.36, 1.00, -0.24), Vec3::splat(0.055), 10);
            m.set(COPPER, W);
            turned(m, 0.36, 0.88, -0.24, &[(0.06, 0.0), (0.06, 0.02), (0.02, 0.04), (0.02, 0.07)], 10);
        }
        Id::Kiln => {
            // A brick dome with a glowing mouth, bound in copper.
            m.set(BASALT, vec3(1.5, 1.35, 1.2));
            turned(m, 0.0, 0.0, 0.0, &[(0.50, 0.0), (0.50, 0.12), (0.45, 0.16)], 8);
            m.set(CERAMIC, vec3(1.0, 0.62, 0.44));
            turned(m, 0.0, 0.16, 0.0, &[(0.45, 0.0), (0.46, 0.22), (0.42, 0.46), (0.32, 0.66), (0.18, 0.78), (0.0, 0.82)], 18);
            m.set(COPPER, W);
            for (y, r) in [(0.36, 0.470), (0.62, 0.435)] { m.ring(vec3(0.0, y, 0.0), r, 0.018, 24, Vec3::Y); }
            turned(m, 0.0, 0.92, -0.05, &[(0.13, 0.0), (0.11, 0.10), (0.11, 0.52), (0.15, 0.56), (0.15, 0.62), (0.09, 0.63), (0.09, 0.50)], 12);
            m.set(IRON, W);
            m.at(mv(0.0, 0.44, 0.42), |m| m.ring(Vec3::ZERO, 0.155, 0.032, 20, Vec3::Z));
            m.glow(vec3(1.0, 0.36, 0.08), 2.4);
            m.ball(vec3(0.0, 0.44, 0.41), vec3(0.14, 0.14, 0.03), 14);
            m.set(IRON, W);
            for x in [-0.06, 0.0, 0.06] { m.rod(vec3(x, 0.31, 0.455), vec3(x, 0.57, 0.455), 0.010); }
            m.set(CERAMIC, vec3(1.0, 0.95, 0.86));
            for (x, y) in [(-0.52, 0.0), (-0.52, 0.075), (0.50, 0.0)] { m.cube(vec3(x, 0.04 + y, 0.30), vec3(0.09, 0.035, 0.05), 0.008); }
        }
        Id::Galley => {
            m.set(IRON, W);
            m.cube(vec3(0.0, 0.34, 0.0), vec3(0.42, 0.34, 0.34), 0.04);
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.71, 0.0), vec3(0.46, 0.03, 0.38), 0.015);
            m.glow(vec3(1.0, 0.36, 0.08), 1.8);
            m.cube(vec3(-0.12, 0.30, 0.335), vec3(0.16, 0.09, 0.012), 0.01);
            m.set(COPPER, W);
            m.cube(vec3(0.24, 0.34, 0.345), vec3(0.09, 0.17, 0.012), 0.01);
            // Pot, pan, spit and a rail of ladles.
            m.set(IRON, vec3(0.7, 0.8, 0.85));
            turned(m, -0.18, 0.74, 0.02, &[(0.0, 0.0), (0.15, 0.0), (0.185, 0.05), (0.185, 0.20), (0.20, 0.215), (0.17, 0.215), (0.16, 0.10)], 16);
            m.set(CERAMIC, vec3(1.0, 0.62, 0.35));
            turned(m, -0.18, 0.89, 0.02, &[(0.165, 0.0), (0.0, 0.012)], 14);
            m.set(COPPER, W);
            turned(m, 0.22, 0.74, 0.05, &[(0.0, 0.0), (0.12, 0.0), (0.15, 0.045), (0.14, 0.045), (0.11, 0.012), (0.0, 0.012)], 16);
            m.rod(vec3(0.30, 0.775, 0.17), vec3(0.44, 0.80, 0.36), 0.013);
            turned(m, 0.30, 0.74, -0.27, &[(0.07, 0.0), (0.07, 0.62), (0.11, 0.70), (0.03, 0.78)], 10);
            m.set(IRON, W);
            m.rod(vec3(-0.42, 0.74, -0.32), vec3(-0.42, 1.28, -0.32), 0.016);
            m.rod(vec3(-0.42, 1.26, -0.32), vec3(0.28, 1.26, -0.32), 0.012);
            for x in [-0.32, -0.18, -0.04] { m.rod(vec3(x, 1.26, -0.31), vec3(x, 1.02, -0.31), 0.007); m.ball(vec3(x, 1.01, -0.30), vec3(0.032, 0.022, 0.028), 8); }
        }
        // ---- stores ----
        Id::Crate => {
            m.set(BARK, WOOD);
            for k in 0..3 { let y = 0.12 + 0.17 * k as f32; for s in [-1.0f32, 1.0] { m.cube(vec3(0.0, y, s * 0.29), vec3(0.42, 0.075, 0.022), 0.01); m.cube(vec3(s * 0.42, y, 0.0), vec3(0.022, 0.075, 0.29), 0.01); } }
            m.cube(vec3(0.0, 0.05, 0.0), vec3(0.40, 0.02, 0.28), 0.005);
            m.set(COPPER, W);
            for x in [-0.42, 0.42] { for z in [-0.29, 0.29] { m.cube(vec3(x, 0.30, z), vec3(0.040, 0.30, 0.040), 0.01); } }
            m.set(WEAVE, vec3(1.0, 0.92, 0.75));
            m.cube(vec3(0.0, 0.575, 0.0), vec3(0.43, 0.022, 0.30), 0.012);
            m.set(ROPE, W);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.445, 0.42, -0.10), vec3(s * 0.50, 0.36, -0.05), vec3(s * 0.50, 0.36, 0.05), vec3(s * 0.445, 0.42, 0.10)], &[0.014], 6); }
        }
        Id::Hold => {
            // A great sea chest with a barrel lid.
            m.set(BARK, WOOD * 0.8);
            m.cube(vec3(0.0, 0.34, 0.0), vec3(0.55, 0.28, 0.33), 0.02);
            m.at(mv(0.0, 0.62, 0.0) * rz(FRAC_PI_2), |m| m.lathe(&[(0.0, -0.55), (0.33, -0.55), (0.33, 0.55), (0.0, 0.55)], 20, false, 0.0));
            m.set(COPPER, W);
            for x in [-0.46, 0.0, 0.46] { m.cube(vec3(x, 0.34, 0.0), vec3(0.045, 0.29, 0.345), 0.01); m.at(mv(x, 0.62, 0.0) * rz(FRAC_PI_2), |m| m.lathe(&[(0.0, -0.045), (0.345, -0.045), (0.345, 0.045), (0.0, 0.045)], 20, false, 0.0)); }
            m.set(IRON, W);
            m.cube(vec3(0.0, 0.60, 0.355), vec3(0.075, 0.09, 0.02), 0.01);
            for x in [-0.50, 0.50] { for z in [-0.28, 0.28] { m.ball(vec3(x, 0.05, z), Vec3::splat(0.055), 8); } }
            m.glow(MINT, 1.4);
            m.ball(vec3(0.0, 0.60, 0.378), Vec3::splat(0.026), 8);
        }
        // ---- machines ----
        Id::Mill => {
            m.set(IRON, W);
            turned(m, 0.0, 0.0, 0.0, &[(0.42, 0.0), (0.42, 0.06), (0.26, 0.12), (0.20, 0.34), (0.20, 0.44), (0.12, 0.50), (0.075, 0.62), (0.055, 2.9), (0.09, 2.95), (0.09, 3.05), (0.0, 3.08)], 12);
            m.set(COPPER, W);
            for k in 0..3 { let c = Vec2::from_angle(0.5 + k as f32 * TAU / 3.0) * 0.40; m.rod(vec3(c.x, 0.04, c.y), vec3(0.0, 1.0, 0.0), 0.022); }
            m.cube(vec3(0.0, 0.26, 0.20), vec3(0.11, 0.10, 0.05), 0.02);
            m.glow(MINT, 1.6);
            for x in [-0.05, 0.0, 0.05] { m.ball(vec3(x, 0.28, 0.255), Vec3::splat(0.016), 8); }
        }
        Id::MillRotor => {
            // Three tall cloth blades on a twist.
            m.set(COPPER, W);
            for y in [0.05, 1.75] { m.ring(vec3(0.0, y, 0.0), 0.10, 0.022, 14, Vec3::Y); }
            for k in 0..3 {
                let a0 = k as f32 * TAU / 3.0;
                let at = |v: f32, u: f32| { let a = a0 + v * 1.25; let r = 0.62 + 0.10 * (v * PI).sin(); let c = vec2(a.cos(), a.sin()) * r; let t = vec2(-a.sin(), a.cos()) * (u - 0.5) * 0.42; vec3(c.x + t.x, 0.05 + v * 1.7, c.y + t.y) };
                m.set(COPPER, W);
                for v in [0.03f32, 0.97] { let e = at(v, 0.5); m.rod(vec3(0.0, e.y, 0.0), e, 0.018); }
                m.tube(&(0..=10).map(|j| at(j as f32 / 10.0, 0.0)).collect::<Vec<_>>(), &[0.018], 6);
                m.set(SAIL, if k == 0 { vec3(1.2, 0.95, 0.90) } else { vec3(1.12, 1.90, 1.95) });
                const N: usize = 10;
                let mut last: Option<[u32; 3]> = None;
                for j in 0..=N {
                    let v = j as f32 / N as f32;
                    let n = (at(v, 1.0) - at(v, 0.0)).cross(at((v + 0.05).min(1.0), 0.5) - at((v - 0.05).max(0.0), 0.5)).normalize_or(Vec3::X);
                    let id = [0.0f32, 0.5, 1.0].map(|u| m.vert(at(v, u) + n * 0.05 * (u * PI).sin(), n, vec2(u, v * 1.8)));
                    if let Some(l) = last { for u in 0..2 { m.i.extend([l[u], id[u], id[u + 1], l[u], id[u + 1], l[u + 1]]); } }
                    last = Some(id);
                }
            }
        }
        Id::Condenser => {
            m.set(COPPER, W);
            turned(m, 0.0, 0.0, 0.0, &[(0.40, 0.0), (0.40, 0.10), (0.34, 0.14)], 16);
            m.set(CERAMIC, TEAL);
            turned(m, 0.0, 0.14, 0.0, &[(0.30, 0.0), (0.33, 0.10), (0.33, 0.30), (0.28, 0.38)], 18);
            m.glow(vec3(0.35, 0.80, 1.0), 0.8);
            turned(m, 0.0, 0.52, 0.0, &[(0.22, 0.0), (0.24, 0.10), (0.24, 0.62), (0.18, 0.74), (0.0, 0.78)], 18);
            m.set(COPPER, W);
            for y in [0.52, 0.86, 1.22] { m.ring(vec3(0.0, y, 0.0), 0.25, 0.022, 20, Vec3::Y); }
            // A coil climbing the glass.
            m.tube(&(0..=60).map(|k| { let f = k as f32 / 60.0; let a = f * TAU * 4.0; vec3(a.cos() * 0.30, 0.50 + f * 0.70, a.sin() * 0.30) }).collect::<Vec<_>>(), &[0.018], 6);
            m.rod(vec3(0.30, 1.20, 0.0), vec3(0.0, 1.40, 0.0), 0.02);
            m.set(IRON, W);
            m.rod(vec3(0.0, 0.32, 0.30), vec3(0.0, 0.30, 0.46), 0.024);
            m.rod(vec3(0.0, 0.30, 0.45), vec3(0.0, 0.24, 0.45), 0.018);
        }
        Id::Hothouse => {
            m.set(BARK, WOOD);
            m.cube(vec3(0.0, 0.16, 0.0), vec3(0.52, 0.16, 0.42), 0.02);
            m.set(MOSS, vec3(0.7, 0.6, 0.5));
            m.cube(vec3(0.0, 0.33, 0.0), vec3(0.47, 0.03, 0.37), 0.01);
            m.set(COPPER, W);
            let arch = |x: f32| (0..=12).map(|k| { let a = PI * k as f32 / 12.0; vec3(x, 0.32 + 0.95 * a.sin().max(0.0).powf(0.8), -0.42 * a.cos()) }).collect::<Vec<_>>();
            for x in [-0.52, -0.17, 0.17, 0.52] { m.tube(&arch(x), &[0.018], 6); }
            for k in [0, 3, 6, 9, 12] { let p = arch(0.0)[k]; m.rod(vec3(-0.52, p.y, p.z), vec3(0.52, p.y, p.z), 0.013); }
            for k in 0..7 { let x = -0.40 + 0.133 * k as f32; let z = if k % 2 == 0 { 0.13 } else { -0.13 };
                m.set(LEAF, vec3(0.9, 1.1, 0.8)); m.at(mv(x, 0.34, z), |m| for j in 0..6 { m.blade(j as f32 * 1.05 + k as f32, 0.22, 0.05, 0.34, 0.20); });
                m.glow(WARM, 1.3); m.ball(vec3(x, 0.68, z), Vec3::splat(0.045), 8); }
            m.glow(vec3(1.0, 0.75, 0.85), 1.8);
            m.rod(vec3(-0.46, 1.18, 0.0), vec3(0.46, 1.18, 0.0), 0.022);
        }
        Id::Dredge => {
            m.set(IRON, W);
            m.cube(vec3(0.0, 0.06, 0.0), vec3(0.46, 0.06, 0.46), 0.02);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.30, 0.10, -0.32), vec3(s * 0.22, 1.10, 0.10)], &[0.035], 8); m.tube(&[vec3(s * 0.30, 0.10, 0.40), vec3(s * 0.22, 1.10, 0.10)], &[0.035], 8); }
            m.set(COPPER, W);
            m.at(mv(0.0, 0.52, -0.05) * rz(FRAC_PI_2), |m| m.lathe(&[(0.0, -0.26), (0.24, -0.26), (0.24, -0.22), (0.13, -0.20), (0.13, 0.20), (0.24, 0.22), (0.24, 0.26), (0.0, 0.26)], 18, false, 0.0));
            m.set(ROPE, W);
            m.at(mv(0.0, 0.52, -0.05) * rz(FRAC_PI_2), |m| m.lathe(&[(0.17, -0.19), (0.19, -0.10), (0.175, 0.0), (0.19, 0.10), (0.17, 0.19)], 16, false, 0.0));
            m.rod(vec3(0.0, 0.70, -0.02), vec3(0.0, 1.16, 0.12), 0.016);
            m.set(COPPER, W);
            m.ring(vec3(0.0, 1.12, 0.12), 0.11, 0.030, 18, Vec3::X);
            m.rod(vec3(-0.24, 1.12, 0.12), vec3(0.24, 1.12, 0.12), 0.026);
            // The grab, dripping.
            m.set(IRON, vec3(0.8, 0.9, 0.95));
            for k in 0..4 { let a = k as f32 * FRAC_PI_2 + 0.78; let (c, s) = (a.cos(), a.sin()); m.tube(&[vec3(c * 0.04, 0.98, 0.28 + s * 0.04), vec3(c * 0.17, 0.86, 0.28 + s * 0.17), vec3(c * 0.14, 0.70, 0.28 + s * 0.14), vec3(c * 0.03, 0.62, 0.28 + s * 0.03)], &[0.022, 0.026, 0.022, 0.008], 6); }
            m.glow(MINT, 1.5);
            m.ball(vec3(0.34, 0.30, 0.34), Vec3::splat(0.04), 8);
        }
        Id::ArcLamp => {
            m.set(IRON, W);
            turned(m, 0.0, 0.0, 0.0, &[(0.26, 0.0), (0.26, 0.05), (0.12, 0.12), (0.06, 0.30), (0.045, 1.72), (0.10, 1.78)], 10);
            m.set(COPPER, W);
            for k in 0..4 { let a = k as f32 * FRAC_PI_2; let (c, s) = (a.cos(), a.sin()); m.tube(&[vec3(c * 0.06, 1.72, s * 0.06), vec3(c * 0.22, 1.90, s * 0.22), vec3(c * 0.22, 2.20, s * 0.22), vec3(c * 0.05, 2.38, s * 0.05)], &[0.018], 6); }
            turned(m, 0.0, 2.36, 0.0, &[(0.13, 0.0), (0.09, 0.05), (0.02, 0.12), (0.0, 0.22)], 10);
            m.glow(vec3(0.75, 0.95, 1.0), 4.0);
            m.ball(vec3(0.0, 2.05, 0.0), Vec3::splat(0.13), 14);
        }
        Id::Table => {
            m.set(BARK, WOOD);
            turned(m, 0.0, 0.62, 0.0, &[(0.0, 0.0), (0.46, 0.0), (0.48, 0.02), (0.48, 0.05), (0.0, 0.06)], 22);
            m.set(COPPER, W);
            turned(m, 0.0, 0.0, 0.0, &[(0.24, 0.0), (0.24, 0.03), (0.06, 0.09), (0.05, 0.55), (0.14, 0.62)], 12);
            m.set(CERAMIC, TEAL);
            turned(m, 0.15, 0.68, 0.08, &[(0.05, 0.0), (0.07, 0.04), (0.075, 0.09), (0.065, 0.09), (0.05, 0.03), (0.0, 0.02)], 14);
            turned(m, -0.12, 0.68, 0.14, &[(0.0, 0.0), (0.08, 0.0), (0.13, 0.02), (0.12, 0.025), (0.0, 0.012)], 16);
            m.glow(WARM, 1.6);
            m.ball(vec3(-0.04, 0.74, -0.14), vec3(0.04, 0.055, 0.04), 10);
        }
        Id::Fern => {
            m.set(CERAMIC, vec3(1.0, 0.62, 0.44));
            turned(m, 0.0, 0.0, 0.0, &[(0.0, 0.0), (0.20, 0.0), (0.28, 0.22), (0.30, 0.34), (0.26, 0.34), (0.23, 0.28), (0.0, 0.28)], 16);
            m.set(LEAF, vec3(0.75, 1.05, 0.70));
            m.at(mv(0.0, 0.28, 0.0), |m| for k in 0..18 { let r = k as f32; m.blade(r * 2.4, 0.42 + 0.10 * (r * 1.7).sin(), 0.075, 0.55 + 0.20 * (r * 0.9).cos(), 0.50); });
        }
        // ---- the sea bed ----
        Id::Smoker => {
            m.set(BASALT, vec3(0.75, 0.72, 0.75));
            for (x, z, h, r) in [(0.0, 0.0, 2.6, 0.46), (0.55, 0.25, 1.5, 0.30), (-0.45, 0.40, 1.1, 0.26), (-0.20, -0.50, 1.8, 0.28)] {
                turned(m, x, -0.3, z, &[(r * 1.5, 0.0), (r * 1.1, h * 0.18), (r * 0.80, h * 0.35), (r * 0.92, h * 0.46), (r * 0.62, h * 0.62), (r * 0.70, h * 0.78), (r * 0.46, h * 0.96), (r * 0.52, h), (r * 0.30, h * 0.98), (r * 0.22, h * 0.86)], 9);
                m.glow(vec3(1.0, 0.34, 0.08), 1.6); turned(m, x, -0.3 + h * 0.92, z, &[(r * 0.30, 0.0), (0.0, 0.01)], 9); m.set(BASALT, vec3(0.75, 0.72, 0.75));
            }
            m.set(CERAMIC, vec3(1.0, 0.92, 0.86));
            for k in 0..16 { let a = k as f32 * 2.4; let r = 0.55 + 0.35 * (k as f32 * 0.618).fract(); let h = 0.25 + 0.3 * (k as f32 * 0.37).fract(); let b = vec3(a.cos() * r, -0.05, a.sin() * r); m.set(CERAMIC, vec3(1.0, 0.92, 0.86)); m.rod(b, b + vec3(0.03, h, 0.0), 0.022); m.set(HIDE, vec3(1.6, 0.22, 0.16)); m.sway = 0.6; m.ball(b + vec3(0.03, h + 0.05, 0.0), vec3(0.035, 0.07, 0.035), 7); }
        }
        Id::Sponge => {
            for k in 0..6 {
                let a = k as f32 * 2.4; let r = 0.10 + 0.07 * k as f32; let h = 1.15 - 0.13 * k as f32;
                m.set(HIDE, [vec3(1.5, 0.75, 0.30), vec3(1.4, 0.45, 0.85), vec3(1.5, 0.95, 0.35)][k % 3]);
                let w = 0.125 - 0.008 * k as f32;
                m.at(mv(a.cos() * r, -0.05, a.sin() * r) * rz(-a.cos() * 0.22) * rx(a.sin() * 0.22), |m| m.lathe(&[(w * 0.6, 0.0), (w * 0.85, h * 0.3), (w * 1.02, h * 0.55), (w * 0.95, h * 0.8), (w * 1.15, h), (w * 0.95, h * 1.02), (w * 0.62, h * 0.96), (w * 0.5, h * 0.7)], 12, false, 0.0));
            }
        }
        Id::SeaFan => {
            // Branches forking in one plane.
            m.set(HIDE, vec3(1.7, 0.35, 0.40));
            let mut open = vec![(vec2(0.0, -0.05), 1.571f32, 0.34f32, 0.030f32, 0)];
            while let Some((p, a, l, r, d)) = open.pop() {
                let q = p + vec2(a.cos(), a.sin()) * l;
                m.sway = 0.25 + 0.14 * d as f32;
                m.tube(&[vec3(p.x, p.y, 0.03 * (p.x * 9.0).sin()), vec3(q.x, q.y, 0.03 * (q.x * 9.0).sin())], &[r, r * 0.72], 5);
                if d < 5 { for t in [-0.42f32, 0.36] { open.push((q, a + t * (1.0 - 0.06 * d as f32) + (q.x * 13.0).sin() * 0.10, l * 0.80, r * 0.72, d + 1)); } }
            }
            m.sway = 0.0;
        }
        Id::Anemone => {
            m.set(HIDE, vec3(0.75, 0.30, 0.85));
            turned(m, 0.0, -0.06, 0.0, &[(0.22, 0.0), (0.17, 0.12), (0.19, 0.22), (0.13, 0.26), (0.0, 0.25)], 14);
            for k in 0..34 {
                let f = k as f32; let a = f * 2.4; let r = 0.055 + 0.125 * ((f + 0.5) / 34.0).sqrt(); let out = r / 0.18; let l = 0.34 + 0.06 * (f * 1.3).sin();
                let (c, s) = (a.cos(), a.sin());
                let (p0, p1, p2) = (vec3(c * r, 0.18, s * r), vec3(c * (r + 0.09 * out), 0.18 + l * 0.6, s * (r + 0.09 * out)), vec3(c * (r + 0.20 * out), 0.18 + l * (1.0 - 0.25 * out), s * (r + 0.20 * out)));
                m.set(HIDE, vec3(0.55, 0.95, 1.10)); m.sway = 0.6;
                m.tube(&[p0, p1, p2], &[0.020, 0.016, 0.012], 5);
                m.glow(vec3(0.95, 0.45, 1.0), 2.0); m.sway = 0.6;
                m.ball(p2, Vec3::splat(0.021), 6);
            }
            m.sway = 0.0;
        }
        Id::Vault => {
            // A strongroom door lying in a broken frame, its wheel still tight.
            m.set(BASALT, vec3(1.0, 1.1, 1.15));
            m.cube(vec3(0.0, 0.25, 0.0), vec3(1.30, 0.55, 1.05), 0.10);
            m.at(mv(0.0, 0.80, 0.0) * rz(0.05), |m| {
                m.set(IRON, vec3(0.70, 0.80, 0.85));
                m.lathe(&[(1.0, 0.0), (1.0, 0.12), (0.92, 0.17), (0.40, 0.19), (0.0, 0.20)], 28, false, 0.0);
                m.set(COPPER, W);
                m.ring(vec3(0.0, 0.14, 0.0), 0.90, 0.05, 32, Vec3::Y);
                for k in 0..10 { let a = k as f32 * TAU / 10.0; m.ball(vec3(a.cos() * 0.74, 0.18, a.sin() * 0.74), Vec3::splat(0.055), 8); }
                m.ring(vec3(0.0, 0.34, 0.0), 0.30, 0.035, 20, Vec3::Y);
                for k in 0..3 { let a = k as f32 * TAU / 3.0; m.rod(vec3(0.0, 0.32, 0.0), vec3(a.cos() * 0.30, 0.34, a.sin() * 0.30), 0.026); }
                m.rod(vec3(0.0, 0.18, 0.0), vec3(0.0, 0.36, 0.0), 0.06);
            });
            m.glow(MINT, 2.0);
            for s in [-1.0f32, 1.0] { m.cube(vec3(s * 1.05, 0.50, 1.06), vec3(0.10, 0.05, 0.015), 0.01); }
            m.set(CERAMIC, vec3(1.0, 0.75, 0.70));
            for k in 0..7 { let a = k as f32 * 2.4; m.ball(vec3(a.cos() * 1.15, 0.42, a.sin() * 0.95), vec3(0.09, 0.06, 0.09), 7); }
        }
        Id::DiveBell => {
            // An old diving bell on short legs. The air inside is still good.
            m.set(COPPER, W);
            turned(m, 0.0, 0.0, 0.0, &[(1.02, 0.95), (1.05, 1.00), (0.98, 1.10), (0.92, 1.70), (0.70, 2.15), (0.30, 2.38), (0.12, 2.42), (0.12, 2.62), (0.0, 2.66)], 24);
            m.set(IRON, vec3(0.6, 0.7, 0.7));
            turned(m, 0.0, 0.0, 0.0, &[(0.0, 2.30), (0.28, 2.28), (0.64, 2.06), (0.86, 1.66), (0.92, 1.10), (0.97, 0.95)], 24);
            m.set(COPPER, W);
            for y in [1.02, 1.62] { m.ring(vec3(0.0, y, 0.0), if y < 1.3 { 1.03 } else { 0.95 }, 0.045, 28, Vec3::Y); }
            for k in 0..4 { let a = 0.6 + k as f32 * FRAC_PI_2; let (c, s) = (a.cos(), a.sin()); m.set(IRON, W); m.rod(vec3(c * 1.0, 1.0, s * 1.0), vec3(c * 1.15, -0.15, s * 1.15), 0.05); m.set(COPPER, W); m.at(mv(c * 0.93, 1.42, s * 0.93) * ry(-a + FRAC_PI_2), |m| m.ring(Vec3::ZERO, 0.17, 0.035, 16, Vec3::Z)); m.glow(vec3(1.0, 0.80, 0.45), 2.2); m.at(mv(c * 0.93, 1.42, s * 0.93) * ry(-a + FRAC_PI_2), |m| m.ball(Vec3::ZERO, vec3(0.15, 0.15, 0.02), 10)); }
            m.set(ROPE, W);
            m.tube(&[vec3(0.0, 2.6, 0.0), vec3(0.4, 3.0, 0.1), vec3(1.3, 1.6, 0.5), vec3(1.9, 0.05, 0.9), vec3(2.9, 0.0, 0.6)], &[0.03], 6);
        }
        // ---- walls ----
        Id::Bulwark => {
            let w = crate::world::R * 0.5 - 0.02;
            m.set(CERAMIC, vec3(0.95, 0.70, 0.55));
            let rows = 9;
            for y in 0..rows { for k in 0..4 {
                let x = -w + (k as f32 + 0.5 + if y % 2 == 0 { 0.0 } else { 0.5 }) * w * 0.5;
                let (a, b) = ((x - w * 0.235).max(-w), (x + w * 0.235).min(w));
                if b - a > 0.05 { m.set(CERAMIC, vec3(0.95, 0.70, 0.55) * (0.82 + 0.08 * ((y * 5 + k * 3) % 5) as f32)); m.cube(vec3((a + b) * 0.5, 0.15 + y as f32 * 0.262, 0.0), vec3((b - a) * 0.5, 0.122, 0.085), 0.018); }
            }}
            m.set(BASALT, vec3(1.4, 1.35, 1.3));
            m.cube(vec3(0.0, 1.22, 0.0), vec3(w - 0.01, 1.20, 0.062), 0.0);
            m.set(COPPER, W);
            m.cube(vec3(0.0, 2.44, 0.0), vec3(w + 0.02, 0.045, 0.105), 0.015);
        }
        Id::Window => {
            let w = crate::world::R * 0.5 - 0.04;
            m.set(BARK, WOOD);
            for x in [-w, w] { m.cube(vec3(x, 1.22, 0.0), vec3(0.055, 1.22, 0.065), 0.015); }
            for y in [0.05, 0.78, 2.40] { m.cube(vec3(0.0, y, 0.0), vec3(w, 0.055, 0.065), 0.012); }
            for k in 0..5 { m.cube(vec3(-w + w * 0.4 * (k as f32 + 0.5), 0.42, 0.0), vec3(w * 0.19, 0.32, 0.028), 0.01); }
            m.cube(vec3(0.0, 1.60, 0.0), vec3(0.025, 0.78, 0.03), 0.006);
            m.cube(vec3(0.0, 1.60, 0.0), vec3(w, 0.022, 0.03), 0.006);
            m.set(GLASS, vec3(0.70, 0.95, 0.95));
            m.cube(vec3(0.0, 1.60, 0.0), vec3(w - 0.05, 0.76, 0.010), 0.0);
        }
        Id::Armour => {
            let r = crate::world::R;
            m.set(IRON, vec3(0.62, 0.72, 0.80));
            for k in 0..6 {
                let (a, b) = (k as f32 * TAU / 6.0, (k + 1) as f32 * TAU / 6.0);
                let (p, q) = (vec2(a.cos(), a.sin()) * r, vec2(b.cos(), b.sin()) * r);
                let mid = (p + q) * 0.5;
                let len = p.distance(q) * 0.5;
                m.at(mv(mid.x, -0.12, mid.y) * ry(-(q - p).y.atan2((q - p).x)), |m| { m.cube(vec3(0.0, 0.0, 0.0), vec3(len, 0.15, 0.05), 0.02); for x in [-0.4f32, 0.0, 0.4] { m.ball(vec3(x, 0.05, 0.05), Vec3::splat(0.028), 6); m.ball(vec3(x, 0.05, -0.05), Vec3::splat(0.028), 6); } });
            }
        }
        // ---- tools ----
        Id::Cutter => {
            m.scale = 2.0;
            m.set(BARK, WOOD);
            m.tube(&[vec3(0.0, -0.20, 0.02), vec3(0.0, 0.05, 0.0), vec3(0.0, 0.40, -0.01), vec3(0.0, 0.56, 0.0)], &[0.024, 0.019, 0.020, 0.026], 10);
            m.set(ROPE, vec3(1.0, 0.75, 0.6));
            m.scale = 8.0;
            m.rod(vec3(0.0, -0.17, 0.018), vec3(0.0, 0.02, 0.003), 0.026);
            m.scale = 2.0;
            // Broad blade one way, a pick the other.
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.50, 0.0), vec3(0.030, 0.055, 0.045), 0.01);
            m.set(IRON, vec3(0.85, 0.95, 1.0));
            m.tube(&[vec3(0.0, 0.50, 0.04), vec3(0.0, 0.515, 0.15), vec3(0.0, 0.46, 0.27)], &[0.022, 0.018, 0.003], 8);
            let blade = |y: f32, z: f32| vec3(0.0, 0.50 + y, z);
            for s in [-1.0f32, 1.0] { let o = vec3(s * 0.013, 0.0, 0.0); let e = Vec3::ZERO; let p = [blade(0.035, -0.04) + o, blade(0.105, -0.20) + e, blade(0.0, -0.245) + e, blade(-0.13, -0.20) + e, blade(-0.035, -0.04) + o]; let q: Vec<Vec3> = if s < 0.0 { p.to_vec() } else { p.iter().rev().copied().collect() }; m.poly(&q); }
        }
        Id::Glaive => {
            m.scale = 2.0;
            m.set(BARK, WOOD * 0.75);
            m.rod(vec3(0.0, 0.0, 0.62), vec3(0.0, 0.0, -0.50), 0.018);
            m.set(ROPE, vec3(1.0, 0.75, 0.6));
            m.scale = 8.0;
            m.rod(vec3(0.0, 0.0, 0.18), vec3(0.0, 0.0, -0.14), 0.023);
            m.scale = 2.0;
            m.set(COPPER, W);
            m.at(rx(-FRAC_PI_2), |m| m.lathe(&[(0.018, 0.44), (0.036, 0.47), (0.036, 0.53), (0.020, 0.56)], 10, false, 0.0));
            m.ball(vec3(0.0, 0.0, 0.64), Vec3::splat(0.032), 8);
            // A long curved blade cut from ray cartilage and edged in metal.
            let spine = |t: f32| vec3(0.0, 0.02 + 0.17 * t * t, -0.52 - 0.52 * t);
            for s in [-1.0f32, 1.0] { for k in 0..8 {
                let (a, b) = (k as f32 / 8.0, (k + 1) as f32 / 8.0);
                let wide = |t: f32| 0.085 * (1.0 - t * t * 0.96) * (0.7 + 0.5 * (t * PI).sin());
                let (p, q) = (spine(a), spine(b));
                let o = |t: f32| vec3(s * 0.011 * (1.0 - t), 0.0, 0.0);
                let quad = [p + o(a) + Vec3::Y * 0.02, q + o(b) + Vec3::Y * 0.02 * (1.0 - b), q - Vec3::Y * wide(b), p - Vec3::Y * wide(a)];
                m.set(IRON, vec3(0.75, 0.92, 1.0));
                let quad: Vec<Vec3> = if s < 0.0 { quad.to_vec() } else { quad.iter().rev().copied().collect() };
                m.poly(&quad);
            } }
            m.glow(MINT, 1.6);
            m.tube(&(0..=8).map(|k| spine(k as f32 / 8.0) + vec3(0.0, 0.012, 0.0)).collect::<Vec<_>>(), &[0.008, 0.008, 0.006, 0.006, 0.005, 0.004, 0.003, 0.002, 0.001], 6);
        }
        Id::Caster => {
            m.scale = 2.0;
            m.set(BARK, WOOD);
            m.cube(vec3(0.0, 0.0, 0.02), vec3(0.024, 0.030, 0.26), 0.01);
            m.tube(&[vec3(0.0, -0.01, 0.12), vec3(0.0, -0.10, 0.155), vec3(0.0, -0.16, 0.165)], &[0.024, 0.022, 0.020], 8);
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.036, -0.02), vec3(0.030, 0.010, 0.22), 0.004);
            m.cube(vec3(0.0, 0.0, -0.24), vec3(0.036, 0.040, 0.030), 0.01);
            m.set(IRON, vec3(0.75, 0.90, 0.95));
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(0.0, 0.015, -0.25), vec3(s * 0.12, 0.025, -0.27), vec3(s * 0.23, 0.02, -0.21), vec3(s * 0.27, 0.02, -0.13)], &[0.018, 0.015, 0.011, 0.007], 8); }
            m.set(ROPE, W);
            for s in [-1.0f32, 1.0] { m.rod(vec3(s * 0.27, 0.02, -0.13), vec3(0.0, 0.042, 0.10), 0.0045); }
            m.glow(MINT, 1.4);
            m.ball(vec3(0.0, 0.062, 0.14), Vec3::splat(0.014), 8);
        }
        Id::Dart => {
            m.set(BARK, WOOD);
            m.rod(vec3(0.0, 0.0, 0.20), vec3(0.0, 0.0, -0.14), 0.009);
            m.set(IRON, W);
            m.tube(&[vec3(0.0, 0.0, -0.13), vec3(0.0, 0.0, -0.16), vec3(0.0, 0.0, -0.25)], &[0.011, 0.020, 0.001], 8);
            m.set(CERAMIC, vec3(1.0, 0.45, 0.30));
            for k in 0..3 { m.at(rz(k as f32 * TAU / 3.0), |m| m.cube(vec3(0.0, 0.026, 0.17), vec3(0.002, 0.020, 0.045), 0.0)); }
        }
        Id::Sled => {
            // Held out in front under water: a lamp nose and a ducted screw.
            m.scale = 2.0;
            m.at(rx(FRAC_PI_2), |m| { m.set(COPPER, W); m.lathe(&[(0.0, -0.34), (0.06, -0.33), (0.10, -0.24), (0.11, 0.0), (0.08, 0.20), (0.05, 0.26)], 16, false, 0.0); m.set(IRON, W); m.lathe(&[(0.13, 0.16), (0.14, 0.18), (0.14, 0.32), (0.13, 0.33), (0.125, 0.32), (0.125, 0.18)], 18, false, 0.0); });
            m.glow(vec3(1.0, 0.9, 0.6), 2.4);
            m.ball(vec3(0.0, 0.0, -0.32), Vec3::splat(0.045), 10);
            m.set(ROPE, W);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.10, 0.02, -0.06), vec3(s * 0.20, 0.03, 0.0), vec3(s * 0.20, 0.03, 0.12), vec3(s * 0.12, 0.02, 0.18)], &[0.016], 7); }
        }
        // ---- animals ----
        Id::Mirehorn => {
            // A marsh bull: humped shoulders, a low broad head, one swept double horn, reeds caught in its mane.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 1.12, -0.32), vec3(0.42, 0.52, 0.56)), ell(q, vec3(0.0, 1.00, 0.52), vec3(0.37, 0.42, 0.58)), 0.24);
                d = smin(d, ell(q, vec3(0.0, 1.52, -0.36), vec3(0.20, 0.24, 0.42)), 0.18);
                d = smin(d, cap(q, vec3(0.0, 1.16, -0.75), vec3(0.0, 0.98, -1.12), 0.30, 0.20), 0.16);
                d = smin(d, ell(q, vec3(0.0, 0.93, -1.24), vec3(0.185, 0.185, 0.24)), 0.10);
                d = smin(d, ell(q, vec3(0.0, 0.80, -1.50), vec3(0.125, 0.105, 0.14)), 0.10);
                d = smin(d, ell(q, vec3(0.115, 1.03, -1.26), vec3(0.050, 0.035, 0.07)), 0.03);
                d = smax(d, -ell(q, vec3(0.052, 0.82, -1.635), vec3(0.018, 0.022, 0.025)), 0.012);
                // Horns sweep out, forward and up.
                for (a, b, r0, r1) in [(vec3(0.12, 1.08, -1.18), vec3(0.36, 1.10, -1.20), 0.070, 0.058), (vec3(0.36, 1.10, -1.20), vec3(0.50, 1.20, -1.42), 0.058, 0.038), (vec3(0.50, 1.20, -1.42), vec3(0.47, 1.42, -1.62), 0.038, 0.007)] { d = smin(d, cap(q, a, b, r0, r1), 0.03); }
                let e = q - vec3(0.24, 0.98, -1.06);
                d = smin(d, ell(vec3(e.x * 0.9 + e.y * 0.4, e.y * 0.9 - e.x * 0.4, e.z), Vec3::ZERO, vec3(0.11, 0.045, 0.030)), 0.02);
                for (a, b, r0, r1, k) in [
                    (vec3(0.24, 0.95, -0.52), vec3(0.24, 0.50, -0.50), 0.165, 0.098, 0.12), (vec3(0.24, 0.50, -0.50), vec3(0.24, 0.13, -0.51), 0.090, 0.072, 0.03), (vec3(0.24, 0.13, -0.51), vec3(0.24, 0.05, -0.55), 0.080, 0.095, 0.03),
                    (vec3(0.23, 0.92, 0.72), vec3(0.25, 0.58, 0.64), 0.205, 0.120, 0.14), (vec3(0.25, 0.58, 0.64), vec3(0.25, 0.36, 0.80), 0.105, 0.078, 0.05), (vec3(0.25, 0.36, 0.80), vec3(0.25, 0.12, 0.74), 0.074, 0.068, 0.03), (vec3(0.25, 0.12, 0.74), vec3(0.25, 0.05, 0.70), 0.076, 0.090, 0.03),
                ] { d = smin(d, cap(q, a, b, r0, r1), k); }
                d = smin(d, cap(q, vec3(0.0, 1.10, 1.06), vec3(0.0, 0.62, 1.20), 0.045, 0.026), 0.05);
                d = smin(d, ell(q, vec3(0.0, 0.52, 1.21), vec3(0.055, 0.13, 0.055)), 0.03);
                smax(d, 0.004 - q.y, 0.006)
            };
            m.scale = 1.0;
            sculpt(m, vec3(-0.62, -0.03, -1.78), vec3(0.62, 1.86, 1.34), 0.0310, &f, |p, n| {
                let q = mirror(p);
                let mut c = vec3(0.44, 0.33, 0.25).lerp(vec3(0.27, 0.20, 0.16), blotch(p, 3.0)).lerp(vec3(0.36, 0.40, 0.24), smooth(0.4, 0.9, n.y) * smooth(1.0, 1.4, q.y) * 0.8);
                c = c.lerp(vec3(0.62, 0.52, 0.42), smooth(-1.36, -1.52, q.z));
                let horn = q.x > 0.17 && q.z < -1.10 && q.y > 1.02 && (q - vec3(0.24, 0.98, -1.06)).length() > 0.125 || q.y > 1.22 && q.z < -1.2;
                let hoof = q.y < 0.10;
                let nose = q.z < -1.60;
                let leg = smooth(0.85, 0.15, q.y) * smooth(0.10, 0.20, q.x);
                let tail = if q.x < 0.09 { smooth(1.0, 0.55, q.y) * smooth(1.02, 1.12, q.z) } else { 0.0 };
                Coat { col: if horn { vec3(0.82, 0.74, 0.58) * (0.75 + 0.25 * (q.x * 90.0).sin()) } else if hoof || nose { vec3(0.16, 0.13, 0.12) } else { c }, layer: if horn { BARK } else if hoof || nose { GLOVE } else { FUR },
                    sway: if tail > 0.0 { loose(tail * 1.6) } else { leg * 2.4 * if (p.z > 0.1) == (p.x > 0.0) { 1.0 } else { -1.0 } }, emi: 0.0 }
            }, Some((6, 0.050)));
            eye(m, vec3(0.160, 0.995, -1.345), 0.021);
        }
        Id::Sailback => {
            // A lean running lizard with a ribbed sail it can catch the sun with.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 0.60, -0.12), vec3(0.135, 0.165, 0.30)), ell(q, vec3(0.0, 0.60, 0.22), vec3(0.120, 0.140, 0.26)), 0.10);
                d = smin(d, cap(q, vec3(0.0, 0.66, -0.34), vec3(0.0, 0.88, -0.58), 0.095, 0.065), 0.07);
                d = smin(d, ell(q, vec3(0.0, 0.915, -0.66), vec3(0.066, 0.062, 0.105)), 0.04);
                d = smin(d, ell(q, vec3(0.0, 0.890, -0.80), vec3(0.042, 0.036, 0.095)), 0.04);
                d = smin(d, ell(q, vec3(0.040, 0.955, -0.675), vec3(0.022, 0.018, 0.035)), 0.015);
                d = smax(d, -cap(q, vec3(0.0, 0.875, -0.92), vec3(0.055, 0.882, -0.68), 0.003, 0.003), 0.006);
                d = smin(d, cap(q, vec3(0.0, 0.60, 0.42), vec3(0.0, 0.62, 0.95), 0.085, 0.038), 0.08);
                d = smin(d, cap(q, vec3(0.0, 0.62, 0.95), vec3(0.0, 0.74, 1.45), 0.038, 0.008), 0.03);
                for (a, b, r0, r1, k) in [
                    (vec3(0.10, 0.56, -0.24), vec3(0.17, 0.34, -0.16), 0.060, 0.036, 0.04), (vec3(0.17, 0.34, -0.16), vec3(0.17, 0.05, -0.26), 0.034, 0.022, 0.015),
                    (vec3(0.09, 0.58, 0.30), vec3(0.17, 0.40, 0.14), 0.085, 0.052, 0.05), (vec3(0.17, 0.40, 0.14), vec3(0.17, 0.20, 0.40), 0.046, 0.030, 0.02), (vec3(0.17, 0.20, 0.40), vec3(0.17, 0.04, 0.28), 0.030, 0.022, 0.015),
                ] { d = smin(d, cap(q, a, b, r0, r1), k); }
                for z in [-0.26f32, 0.28] { for t in -1..=1 { let t = t as f32; let c = vec3(0.17, 0.035, z); d = smin(d, cap(q, c, c + vec3(0.035 * t, -0.015, -0.10), 0.018, 0.006), 0.012); } }
                // The sail: a thin sheet between spines, tallest over the shoulders.
                let u = ((q.z + 0.42) / 0.86).clamp(0.0, 1.0);
                let top = 0.70 + 0.52 * (u * PI).sin().max(0.0).powf(0.7) * (1.0 - 0.25 * u) - 0.035 * (q.z * 36.0).cos().abs();
                let rib = 0.006 * (1.0 - (q.z * 36.0).cos().abs()).powi(2);
                let sail = (q.x - 0.0085 - rib).max(q.y - top).max(0.60 - q.y).max((q.z - 0.01).abs() - 0.44);
                smin(d, sail, 0.020)
            };
            m.scale = 2.0;
            sculpt(m, vec3(-0.27, -0.03, -0.96), vec3(0.27, 1.30, 1.50), 0.0170, &f, |p, n| {
                let q = mirror(p);
                let sail = smooth(0.74, 0.84, q.y) * smooth(-0.46, -0.40, q.z) * smooth(0.50, 0.42, q.z);
                let mut c = vec3(0.30, 0.40, 0.34).lerp(vec3(0.13, 0.20, 0.20), smooth(0.45, 0.62, blotch(p, 11.0))).lerp(vec3(0.85, 0.78, 0.58), smooth(0.0, -0.8, n.y));
                c = c.lerp(vec3(0.95, 0.42, 0.18).lerp(vec3(0.25, 0.10, 0.12), smooth(0.92, 0.80, (q.z * 36.0).cos().abs())), sail);
                c = c.lerp(vec3(0.95, 0.55, 0.20), smooth(-0.62, -0.70, q.z) * smooth(0.90, 0.87, q.y) * 0.7);
                let leg = smooth(0.50, 0.05, q.y) * smooth(0.09, 0.14, q.x);
                let tail = smooth(0.45, 1.45, q.z);
                Coat { col: c, layer: SCALE, sway: if tail > 0.0 { loose(tail * 2.0) } else { leg * 2.0 * if (p.z > 0.0) == (p.x > 0.0) { 1.0 } else { -1.0 } }, emi: 0.0 }
            }, None);
            eye(m, vec3(0.056, 0.950, -0.695), 0.0135);
        }
        Id::Glowslug => {
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smax(smin(ell(q, vec3(0.0, 0.09, 0.05), vec3(0.15, 0.13, 0.34)), cap(q, vec3(0.0, 0.08, -0.20), vec3(0.0, 0.15, -0.40), 0.085, 0.062), 0.08), 0.004 - q.y, 0.03);
                d += 0.012 * (q.z * 26.0 + (q.x * 14.0).sin()).sin() * smooth(0.05, 0.14, q.y) * smooth(0.36, 0.2, q.z.abs());
                // Mantle frill, stalks and a crest of soft lamps.
                d = smin(d, (ell(q, vec3(0.0, 0.055, 0.04), vec3(0.235, 0.024, 0.40)) + 0.010 * (q.z * 30.0).sin()).max(-q.y + 0.01), 0.04);
                d = smin(d, cap(q, vec3(0.035, 0.18, -0.42), vec3(0.075, 0.34, -0.50), 0.018, 0.010), 0.015);
                d = smin(d, (q - vec3(0.077, 0.35, -0.505)).length() - 0.022, 0.008);
                for k in 0..4 { let z = -0.10 + 0.12 * k as f32; let r = 0.044 - 0.004 * (k as f32 - 1.0).abs(); d = smin(d, cap(q, vec3(0.045, 0.17, z), vec3(0.075, 0.25, z + 0.02), 0.020, r), 0.02); }
                d
            };
            m.scale = 3.0;
            sculpt(m, vec3(-0.27, -0.01, -0.56), vec3(0.27, 0.40, 0.48), 0.0110, &f, |p, _| {
                let q = mirror(p);
                let lamp = smooth(0.205, 0.235, q.y) * smooth(-0.18, -0.12, q.z);
                let tip = smooth(0.32, 0.34, q.y);
                let c = vec3(0.30, 0.22, 0.46).lerp(vec3(0.16, 0.36, 0.50), smooth(0.02, 0.10, q.y)).lerp(vec3(0.85, 0.45, 0.70), smooth(0.17, 0.22, q.x));
                Coat { col: if lamp.max(tip) > 0.3 { vec3(0.35, 1.0, 0.85) } else { c }, layer: if lamp.max(tip) > 0.3 { GLASS } else { GLOVE }, sway: 0.25 * (q.z * 9.0).sin(), emi: lamp.max(tip) * 2.6 }
            }, None);
        }
        Id::Sandmaw => {
            // An armoured burrower: ring on ring of plates and a three-part jaw.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = 1e3f32;
                for k in 0..7 { let t = k as f32 / 6.0; let z = -0.48 + 1.35 * t; let r = 0.44 * (1.0 - 0.62 * t * t); d = smin(d, smax(ell(q, vec3(0.0, 0.20 - 0.05 * t, z), vec3(r, r * 0.86, 0.185)), 0.012 - q.y, 0.03), 0.022); }
                d = smin(d, cap(q, vec3(0.0, 0.08, 0.90), vec3(0.0, 0.22, 1.35), 0.085, 0.010), 0.05);
                // Head shield and jaws.
                d = smin(d, ell(q, vec3(0.0, 0.30, -0.64), vec3(0.33, 0.18, 0.24)), 0.05);
                d = smin(d, cap(q, vec3(0.20, 0.20, -0.72), vec3(0.34, 0.16, -1.02), 0.085, 0.055), 0.04);
                d = smin(d, cap(q, vec3(0.34, 0.16, -1.02), vec3(0.09, 0.14, -1.28), 0.055, 0.008), 0.03);
                d = smin(d, cap(q, vec3(0.0, 0.36, -0.80), vec3(0.0, 0.24, -1.16), 0.090, 0.012), 0.04);
                for k in 0..3 { let z = -0.35 + 0.32 * k as f32; let (a, b, c) = (vec3(0.34, 0.17, z), vec3(0.62, 0.24, z - 0.06), vec3(0.72, 0.02, z - 0.14)); d = smin(d, cap(q, a, b, 0.060, 0.042).min(cap(q, b, c, 0.042, 0.010)), 0.02); }
                d + 0.007 * (q.x * 34.0).sin() * (q.z * 40.0).sin() * smooth(0.2, 0.35, q.y)
            };
            m.scale = 1.8;
            sculpt(m, vec3(-0.80, -0.02, -1.34), vec3(0.80, 0.66, 1.40), 0.0210, &f, |p, n| {
                let q = mirror(p);
                let c = vec3(0.72, 0.55, 0.36).lerp(vec3(0.40, 0.27, 0.18), blotch(p, 8.0)).lerp(vec3(0.95, 0.82, 0.62), smooth(0.0, -0.7, n.y));
                let jaw = smooth(-0.90, -1.05, q.z);
                let k = ((q.z + 0.35) / 0.32).round() as i32;
                Coat { col: c.lerp(vec3(0.20, 0.10, 0.09), jaw), layer: SCALE, sway: smooth(0.42, 0.62, q.x) * if q.z < -0.7 { 0.0 } else if (k + (p.x > 0.0) as i32) % 2 == 0 { 1.4 } else { -1.4 }, emi: 0.0 }
            }, None);
            eye(m, vec3(0.16, 0.42, -0.80), 0.024);
        }
        Id::Needlejaw => {
            // A deep hunter: long underslung jaw, fanned fins, a lure over the brow.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 0.0, -0.30), vec3(0.20, 0.30, 0.42)), cap(q, vec3(0.0, 0.0, 0.0), vec3(0.0, 0.02, 0.95), 0.20, 0.045), 0.14);
                d = smin(d, ell(q, vec3(0.0, -0.14, -0.66), vec3(0.135, 0.075, 0.26)), 0.06);
                d = smin(d, ell(q, vec3(0.0, 0.05, -0.60), vec3(0.130, 0.085, 0.22)), 0.06);
                d = smax(d, -smax(ell(q, vec3(0.0, -0.055, -0.80), vec3(0.170, 0.055, 0.36)), -(q.z + 1.2), 0.01), 0.02);
                // Teeth.
                for k in 0..5 { let z = -0.88 + 0.085 * k as f32; let x = 0.055 + 0.014 * k as f32; d = smin(d, cap(q, vec3(x, -0.115, z), vec3(x + 0.008, 0.010 - 0.012 * k as f32, z - 0.01), 0.013, 0.002), 0.008); d = smin(d, cap(q, vec3(x, 0.0, z + 0.05), vec3(x + 0.006, -0.085, z + 0.045), 0.011, 0.002), 0.008); }
                let thin = |c: Vec3, r: Vec3| ell(q, c, r);
                d = smin(d, thin(vec3(0.0, 0.30, 0.10), vec3(0.012, 0.19, 0.30)) + 0.006 * (q.z * 50.0).sin(), 0.03);
                d = smin(d, thin(vec3(0.0, 0.02, 1.12), vec3(0.012, 0.27, 0.17)) + 0.006 * (q.y * 50.0).sin(), 0.03);
                d = smin(d, thin(vec3(0.0, -0.24, 0.35), vec3(0.012, 0.12, 0.18)), 0.03);
                let e = q - vec3(0.27, -0.06, -0.10);
                d = smin(d, ell(vec3(e.x * 0.85 + e.y * 0.52, e.y * 0.85 - e.x * 0.52, e.z), Vec3::ZERO, vec3(0.17, 0.012, 0.11)), 0.03);
                d = smin(d, cap(q, vec3(0.0, 0.24, -0.45), vec3(0.0, 0.48, -0.66), 0.014, 0.008), 0.02);
                d = smin(d, cap(q, vec3(0.0, 0.48, -0.66), vec3(0.0, 0.42, -0.92), 0.008, 0.006), 0.01);
                smin(d, (q - vec3(0.0, 0.40, -0.95)).length() - 0.040, 0.01)
            };
            m.scale = 1.6;
            sculpt(m, vec3(-0.46, -0.42, -1.04), vec3(0.46, 0.56, 1.34), 0.0165, &f, |p, n| {
                let q = mirror(p);
                let lure = (q - vec3(0.0, 0.40, -0.95)).length() < 0.055;
                let line = smooth(0.030, 0.012, (q.y - 0.02 - 0.03 * (q.z * 6.0).sin()).abs()) * smooth(-0.45, -0.30, q.z) * smooth(0.95, 0.7, q.z) * (0.5 + 0.5 * (q.z * 60.0).sin()).round();
                let tooth = q.z < -0.50 && q.y > -0.11 && q.y < 0.005 && q.x > 0.045 && q.x < 0.135;
                let c = vec3(0.10, 0.15, 0.20).lerp(vec3(0.20, 0.30, 0.34), blotch(p, 9.0)).lerp(vec3(0.45, 0.48, 0.46), smooth(-0.1, -0.9, n.y) * 0.7);
                Coat { col: if lure { vec3(0.55, 1.0, 0.75) } else if line > 0.5 { vec3(0.30, 0.85, 1.0) } else if tooth { vec3(0.95, 0.92, 0.80) } else { c }, layer: if lure || line > 0.5 { GLASS } else { GLOVE }, sway: 0.2 + 2.0 * smooth(-0.4, 1.1, q.z), emi: if lure { 3.2 } else { line * 1.4 } }
            }, None);
            for s in [-1.0f32, 1.0] { m.set(GLASS, vec3(0.95, 0.75, 0.20)); m.emi = 0.9; m.sway = 0.2; m.ball(vec3(s * 0.150, 0.110, -0.585), Vec3::splat(0.036), 10); m.set(GLASS, vec3(0.01, 0.01, 0.01)); m.sway = 0.2; m.ball(vec3(s * 0.172, 0.112, -0.600), Vec3::splat(0.021), 8); }
        }
        Id::Squid => {
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = cap(q, vec3(0.0, 0.0, -0.55), vec3(0.0, 0.0, 0.12), 0.030, 0.115);
                d = smin(d, ell(q, vec3(0.0, 0.0, 0.26), vec3(0.085, 0.085, 0.11)), 0.05);
                let e = q - vec3(0.12, 0.0, -0.36);
                d = smin(d, ell(e, Vec3::ZERO, vec3(0.15, 0.010, 0.16)), 0.02);
                for k in 0..8 { let a = k as f32 * TAU / 8.0 + 0.39; let (c, s) = (a.cos(), a.sin()); let long = if k % 4 == 0 { 1.15 } else { 0.78 }; d = smin(d, cap(p, vec3(c * 0.045, s * 0.045, 0.32), vec3(c * 0.10, s * 0.10, long), 0.020, 0.005), 0.015); }
                d
            };
            m.scale = 2.0;
            sculpt(m, vec3(-0.30, -0.16, -0.60), vec3(0.30, 0.16, 1.18), 0.0140, &f, |p, _| {
                let dot = blotch(p, 34.0) > 0.78;
                Coat { col: if dot { vec3(1.0, 0.65, 0.35) } else { vec3(0.95, 0.55, 0.50).lerp(vec3(0.55, 0.30, 0.55), blotch(p, 7.0)) }, layer: GLOVE, sway: 0.3 + 1.6 * smooth(0.25, 1.1, p.z), emi: if dot { 0.9 } else { 0.0 } }
            }, None);
            for s in [-1.0f32, 1.0] { m.set(GLASS, vec3(0.02, 0.02, 0.02)); m.emi = 0.9; m.sway = 0.4; m.ball(vec3(s * 0.080, 0.0, 0.24), Vec3::splat(0.030), 8); }
        }
        Id::Kitewing => {
            // A great soaring bird with a forked tail and slotted wing tips.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 0.0, 0.0), vec3(0.13, 0.12, 0.42)), cap(q, vec3(0.0, 0.03, -0.35), vec3(0.0, 0.07, -0.60), 0.075, 0.055), 0.06);
                d = smin(d, ell(q, vec3(0.0, 0.08, -0.68), vec3(0.062, 0.060, 0.09)), 0.03);
                d = smin(d, cap(q, vec3(0.0, 0.075, -0.75), vec3(0.0, 0.045, -0.90), 0.026, 0.006), 0.015);
                // Wing: chord narrows, tips break into fingers.
                let u = (q.x / 2.3).clamp(0.0, 1.0);
                let fore = -0.30 - 0.18 * (u * PI * 0.8).sin() + 0.42 * u * u;
                let deep = 0.52 * (1.0 - 0.62 * u);
                let slot = if u > 0.72 { 0.10 * ((q.z - 0.3 * u) * 34.0).cos().max(0.0) * smooth(0.72, 0.95, u) } else { 0.0 };
                let up = 0.05 + 0.16 * u - 0.05 * ((q.z - fore) / deep).clamp(0.0, 1.0);
                let wing = ((q.y - up).abs() - 0.012 - 0.022 * (1.0 - u) * smooth(deep, 0.0, q.z - fore)).max(fore - q.z).max(q.z - fore - deep + 0.02 * (q.x * 24.0).cos().abs()).max(q.x - 2.3 + slot * 3.0);
                d = smin(d, wing * 0.8, 0.05);
                let tail = ((q.y - 0.0).abs() - 0.010).max(0.30 - q.z).max(q.x - 0.06 - 0.30 * (q.z - 0.30)).max(q.z - 0.72 - 1.3 * q.x);
                smin(d, tail * 0.8, 0.03)
            };
            m.scale = 1.4;
            sculpt(m, vec3(-2.36, -0.16, -0.94), vec3(2.36, 0.30, 1.12), 0.0300, &f, |p, n| {
                let q = mirror(p);
                let c = if n.y > 0.0 { vec3(0.36, 0.30, 0.28).lerp(vec3(0.16, 0.14, 0.15), smooth(0.9, 2.0, q.x)) } else { vec3(0.92, 0.86, 0.76).lerp(vec3(0.18, 0.16, 0.17), smooth(1.4, 2.1, q.x).max(smooth(0.10, 0.18, q.z) * smooth(0.3, 0.5, q.x) * 0.8)) };
                Coat { col: if q.z < -0.77 { vec3(0.95, 0.62, 0.20) } else if q.z < -0.52 { vec3(0.92, 0.88, 0.80) } else { c }, layer: if q.z < -0.77 { GLOVE } else { HIDE }, sway: 0.0, emi: 0.0 }
            }, None);
            eye(m, vec3(0.050, 0.095, -0.715), 0.012);
        }
        _ => return false,
    }
    let _ = hide;
    true
}
