//! Models for sailing and for the far places: wheel, sail, engine, beacons, ruins, bones, ice and the great back.
use crate::human::{cap, ell, smax, smin};
use crate::mesh::*;
use crate::nature::{hide, mirror, rock, sculpt, Coat};
use crate::util::*;
use glam::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const W: Vec3 = Vec3::ONE;
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn corner(k: usize, r: f32) -> Vec2 { let a = TAU * k as f32 / 6.0; vec2(a.cos(), a.sin()) * r }
fn boxy(p: Vec3, c: Vec3, h: Vec3) -> f32 { let q = (p - c).abs() - h; q.max(Vec3::ZERO).length() + q.max_element().min(0.0) }

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(0x71de ^ (id as u32 + 1).wrapping_mul(7919));
    match id {
        Id::Helm => {
            m.set(COPPER, W);
            m.lathe(&[(0.34, 0.0), (0.34, 0.05), (0.24, 0.10), (0.13, 0.22), (0.10, 0.60), (0.13, 0.86), (0.20, 0.94), (0.20, 0.99), (0.0, 1.0)], 6, true, 0.0);
            m.set(CERAMIC, vec3(0.45, 0.78, 0.80));
            m.at(mv(0.0, 1.02, -0.10) * Mat4::from_rotation_x(0.25), |m| m.lathe(&[(0.0, -0.06), (0.21, -0.04), (0.24, 0.03), (0.17, 0.06), (0.0, 0.05)], 12, false, 0.0));
            // Compass under glass.
            m.glow(vec3(1.0, 0.78, 0.42), 0.7);
            m.ball(vec3(0.0, 1.07, -0.12), vec3(0.14, 0.07, 0.14), 12);
            m.set(COPPER, W);
            m.rod(vec3(0.0, 1.06, 0.10), vec3(0.0, 1.10, 0.20), 0.045);
            m.set(IRON, W);
            for s in [-1.0, 1.0] { m.tube(&[vec3(s * 0.12, 0.90, -0.05), vec3(s * 0.30, 0.72, -0.10), vec3(s * 0.27, 0.10, -0.05)], &[0.022], 6); }
        }
        Id::Wheel => {
            m.set(COPPER, W);
            m.ring(vec3(0.0, 0.0, 0.04), 0.33, 0.028, 30, Vec3::Z);
            m.set(IRON, W);
            m.ring(vec3(0.0, 0.0, 0.04), 0.16, 0.014, 24, Vec3::Z);
            for k in 0..6 {
                let c = corner(k, 1.0);
                m.set(COPPER, W);
                m.rod(vec3(c.x * 0.05, c.y * 0.05, 0.04), vec3(c.x * 0.44, c.y * 0.44, 0.04), 0.016);
                m.set(CERAMIC, if k == 1 { vec3(1.0, 0.45, 0.30) } else { vec3(0.50, 0.80, 0.80) });
                m.ball(vec3(c.x * 0.45, c.y * 0.45, 0.04), vec3(0.035, 0.035, 0.035), 8);
            }
            m.glow(vec3(1.0, 0.60, 0.25), 1.2);
            m.ball(vec3(0.0, 0.0, 0.05), vec3(0.055, 0.055, 0.04), 10);
        }
        Id::Mast => {
            m.set(COPPER, W);
            m.lathe(&[(0.30, 0.0), (0.30, 0.06), (0.17, 0.14), (0.115, 0.40), (0.10, 2.4), (0.125, 2.45), (0.125, 2.55), (0.085, 2.62), (0.070, 5.55), (0.12, 5.62), (0.12, 5.78), (0.05, 5.85), (0.035, 6.30), (0.0, 6.42)], 10, false, 0.0);
            m.set(CERAMIC, vec3(0.45, 0.78, 0.80));
            for y in [1.1, 4.0] { m.at(mv(0.0, y, 0.0), |m| m.lathe(&[(0.10, -0.05), (0.135, -0.03), (0.135, 0.03), (0.10, 0.05)], 10, false, 0.0)); }
            m.glow(vec3(0.40, 1.0, 0.85), 1.4);
            m.ball(vec3(0.0, 6.36, 0.0), Vec3::splat(0.075), 10);
            m.set(ROPE, W);
            for k in 0..3 { let c = Vec2::from_angle(0.52 + k as f32 * TAU / 3.0) * 0.92; m.rod(vec3(c.x, 0.05, c.y), vec3(0.0, 2.48, 0.0), 0.014); }
        }
        Id::Yard => {
            m.set(COPPER, W);
            let p: Vec<Vec3> = (0..=12).map(|k| { let x = -1.75 + 3.5 * k as f32 / 12.0; vec3(x, 0.10 - 0.085 * x * x, -0.10) }).collect();
            m.tube(&p, &[0.05], 8);
            for s in [-1.0f32, 1.0] { m.set(CERAMIC, vec3(1.0, 0.50, 0.35)); m.ball(vec3(s * 1.75, -0.16, -0.10), Vec3::splat(0.075), 9); m.set(ROPE, W); m.rod(vec3(s * 1.70, -0.14, -0.10), vec3(0.0, 0.55, 0.0), 0.011); }
        }
        // Hangs down from the yard: y 0 to -3.3, bellied towards the bow.
        Id::Cloth => {
            const U: usize = 14;
            const V: usize = 12;
            let at = |u: f32, v: f32| {
                let x = (u * 2.0 - 1.0) * (1.68 - 0.52 * v + 0.12 * (v * PI).sin());
                let foot = 3.05 + 0.25 * (u * PI * 5.0).cos().abs();
                let y = 0.06 - 0.085 * x * x * (1.0 - v) - foot * v;
                vec3(x, y, -0.10 - 0.95 * (u * PI).sin().max(0.0).powf(0.7) * (v * PI * 0.62 + 0.25).sin() * (0.25 + v).min(1.0))
            };
            for i in 0..U { for j in 0..V {
                let panel = i / 2;
                let q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(a, b)| (a as f32 / U as f32, b as f32 / V as f32));
                m.set(SAIL, if panel == 3 { vec3(0.95, 0.80, 0.80) } else if panel % 2 == 0 { vec3(1.22, 2.10, 2.15) } else { vec3(1.12, 1.90, 1.95) });
                let id = q.map(|(u, v)| {
                    let e = 0.02;
                    let n = (at((u + e).min(1.0), v) - at((u - e).max(0.0), v)).cross(at(u, (v - e).max(0.0)) - at(u, (v + e).min(1.0))).normalize_or(Vec3::Z);
                    m.sway = 0.25 + v;
                    m.vert(at(u, v), -n, vec2(u * 1.75, v * 1.6))
                });
                m.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
            }}
            m.set(COPPER, W);
            for v in [0.33, 0.66, 1.0] { m.tube(&(0..=10).map(|k| at(k as f32 / 10.0, v) + vec3(0.0, 0.0, 0.02)).collect::<Vec<_>>(), &[0.016], 5); }
        }
        Id::Engine => {
            m.set(IRON, W);
            m.cube(vec3(0.0, 0.07, 0.0), vec3(0.50, 0.07, 0.66), 0.03);
            m.set(COPPER, W);
            m.at(mv(0.0, 0.62, -0.52) * Mat4::from_rotation_x(FRAC_PI_2), |m| m.lathe(&[(0.0, -0.06), (0.24, -0.03), (0.37, 0.06), (0.37, 1.02), (0.30, 1.08), (0.0, 1.09)], 18, false, 0.0));
            m.set(IRON, W);
            for z in [-0.40, 0.0, 0.40] { m.ring(vec3(0.0, 0.62, z), 0.375, 0.026, 24, Vec3::Z); }
            // Firebox grate.
            m.glow(vec3(1.0, 0.36, 0.08), 1.0);
            m.ball(vec3(0.0, 0.62, 0.56), vec3(0.20, 0.20, 0.035), 12);
            m.set(IRON, W);
            for x in [-0.12, -0.04, 0.04, 0.12] { m.rod(vec3(x, 0.44, 0.60), vec3(x, 0.80, 0.60), 0.013); }
            m.ring(vec3(0.0, 0.62, 0.58), 0.225, 0.028, 22, Vec3::Z);
            m.set(COPPER, W);
            m.at(mv(0.0, 0.92, -0.30), |m| m.lathe(&[(0.15, 0.0), (0.10, 0.10), (0.09, 1.05), (0.15, 1.20), (0.17, 1.24), (0.11, 1.26), (0.08, 1.10)], 12, false, 0.0));
            m.tube(&[vec3(-0.30, 0.85, 0.25), vec3(-0.46, 0.95, 0.10), vec3(-0.48, 0.60, -0.10), vec3(-0.42, 0.14, -0.20)], &[0.035], 8);
            m.set(CERAMIC, vec3(1.0, 0.95, 0.85));
            m.ball(vec3(0.20, 1.00, 0.20), vec3(0.075, 0.075, 0.03), 10);
        }
        Id::Flywheel => {
            m.set(IRON, W);
            m.ring(Vec3::ZERO, 0.36, 0.04, 28, Vec3::X);
            m.set(COPPER, W);
            for k in 0..6 { let c = corner(k, 0.35); m.rod(Vec3::ZERO, vec3(0.0, c.x, c.y), 0.018); }
            m.ball(Vec3::ZERO, vec3(0.05, 0.06, 0.06), 8);
        }
        Id::Beacon => {
            m.set(BASALT, vec3(0.9, 1.0, 1.05));
            m.lathe(&[(1.15, -1.2), (1.10, 0.22), (0.95, 0.30), (0.86, 0.55), (0.62, 0.62), (0.46, 1.25), (0.55, 1.35), (0.0, 1.38)], 6, true, 0.0);
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0 + 0.3;
                let d = |r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
                m.set(COPPER, W);
                m.tube(&[d(0.42, 1.25), d(0.95, 1.9), d(1.02, 2.9), d(0.72, 3.75), d(0.25, 4.25)], &[0.11, 0.09, 0.075, 0.06, 0.03], 9);
                m.set(CERAMIC, vec3(0.45, 0.78, 0.80));
                m.ball(d(1.03, 2.75), Vec3::splat(0.12), 9);
            }
            m.set(COPPER, W);
            m.ring(vec3(0.0, 2.95, 0.0), 0.86, 0.045, 36, Vec3::Y);
            m.glow(vec3(1.0, 0.74, 0.36), 1.0);
            m.ball(vec3(0.0, 2.95, 0.0), vec3(0.52, 0.62, 0.52), 20);
            m.glow(vec3(0.3, 1.0, 0.8), 0.6);
            for k in 0..6 { let c = corner(k, 0.98); m.ball(vec3(c.x, 0.27, c.y), vec3(0.07, 0.03, 0.07), 7); }
        }
        Id::Tower => {
            let mut y = -4.0;
            for (k, (r, h)) in [(1.95f32, 6.6f32), (1.65, 2.9), (1.30, 2.3)].into_iter().enumerate() {
                m.set(CERAMIC, vec3(0.92, 0.93, 0.86) * (1.0 - 0.05 * k as f32));
                m.scale = 0.32;
                m.at(mv(0.0, y, 0.0), |m| m.lathe(&[(r, 0.0), (r * 0.94, h - 0.45), (r * 1.10, h - 0.32), (r * 1.10, h - 0.08), (r * 0.92, h), (r * 0.55, h + 0.02)], 8, true, 0.0));
                m.scale = 0.6;
                m.set(BASALT, vec3(0.16, 0.20, 0.24));
                for j in 0..8 {
                    let a = TAU * (j as f32 + 0.5) / 8.0;
                    if (j + k) % 3 == 2 { continue; }
                    let c = vec3(a.cos(), 0.0, a.sin()) * r * 0.90;
                    m.at(mv(c.x, y + h - 1.45, c.z) * Mat4::from_rotation_y(-a + FRAC_PI_2), |m| { m.cube(Vec3::ZERO, vec3(r * 0.17, 0.55, 0.05), 0.02); });
                }
                y += h;
            }
            // Broken crown.
            for k in 0..5 { let a = TAU * k as f32 / 8.0 + 0.4; let h = rng.range(0.3, 1.2); m.set(CERAMIC, vec3(0.86, 0.88, 0.80)); m.at(mv(a.cos() * 1.0, y + h * 0.5 - 0.1, a.sin() * 1.0) * Mat4::from_rotation_y(-a), |m| m.cube(Vec3::ZERO, vec3(0.16, h * 0.5 + 0.1, 0.34), 0.04)); }
            m.set(MOSS, vec3(0.9, 1.4, 0.9));
            for k in 0..14 { let a = rng.range(0.0, TAU); let t = [2.55, 5.45, 0.15][k % 3]; let r = [1.95, 1.65, 1.95][k % 3]; m.ball(vec3(a.cos() * r, t, a.sin() * r), vec3(rng.range(0.2, 0.5), 0.13, rng.range(0.2, 0.5)), 7); }
        }
        Id::Rib => {
            rock(m, vec3(-8.2, -2.2, -1.4), vec3(8.2, 10.4, 1.4), 0.24, vec3(4.3, 3.85, 3.05), 2.3, &|p| {
                let q = mirror(p);
                let a = cap(q, vec3(6.6, -2.4, 0.15), vec3(7.0, 3.0, 0.0), 0.42, 0.62);
                let b = cap(q, vec3(7.0, 3.0, 0.0), vec3(4.6, 7.2, 0.0), 0.62, 0.74);
                let c = cap(q, vec3(4.6, 7.2, 0.0), vec3(1.0, 9.0, 0.0), 0.74, 0.80);
                let spine = smin(ell(p, vec3(0.0, 9.0, 0.0), vec3(1.35, 0.95, 1.15)), cap(p, vec3(0.0, 9.2, 0.0), vec3(0.0, 10.0, 0.5), 0.42, 0.20), 0.4);
                smin(smin(smin(a, b, 0.6), c, 0.6), spine, 0.5)
            });
        }
        Id::Skull => {
            rock(m, vec3(-4.6, -1.6, -2.9), vec3(6.6, 4.9, 2.9), 0.17, vec3(4.3, 3.85, 3.05), 6.1, &|p| {
                let q = vec3(p.x, p.y, p.z.abs());
                let brain = ell(p, vec3(-1.8, 2.0, 0.0), vec3(2.5, 2.1, 2.2));
                let snout = cap(p, vec3(-0.6, 1.7, 0.0), vec3(5.2, 0.6, 0.0), 1.55, 0.62);
                let brow = cap(q, vec3(-0.9, 3.0, 1.0), vec3(1.5, 2.3, 1.45), 0.50, 0.30);
                let jaw = cap(q, vec3(-2.6, 0.2, 1.85), vec3(4.6, -0.8, 0.5), 0.42, 0.30);
                let head = smin(smin(brain, snout, 0.9), brow, 0.4);
                let eye = ell(q, vec3(0.6, 1.95, 1.75), vec3(0.95, 0.70, 0.85));
                let nose = ell(q, vec3(3.4, 1.65, 0.32), vec3(0.75, 0.40, 0.22));
                let crown = cap(p, vec3(-3.6, 2.9, 0.0), vec3(-4.2, 4.3, 0.0), 0.5, 0.15);
                smin(smax(smax(smin(head, crown, 0.5), -eye, 0.25), -nose, 0.12), jaw, 0.15)
            });
        }
        Id::Berg => {
            let planes: Vec<(Vec3, f32)> = (0..11).map(|_| { let a = rng.range(0.0, TAU); let y = rng.range(-0.15, 0.95); (vec3(a.cos(), y, a.sin()).normalize(), rng.range(1.5, 2.3)) }).collect();
            rock(m, vec3(-3.0, -2.0, -3.0), vec3(3.0, 7.0, 3.0), 0.16, vec3(2.3, 2.75, 3.15), 4.4, &|p| {
                let q = vec3(p.x, (p.y - 1.4) * 0.52, p.z);
                let cut = |s: f32, o: Vec3| planes.iter().map(|(n, d)| (q - o).dot(*n) - d * s).fold(f32::MIN, f32::max);
                smin(cut(0.95, Vec3::ZERO), cut(0.55, vec3(1.3, 1.6, -0.5)), 0.12) * 0.85
            });
            m.set(GLASS, vec3(0.30, 0.75, 0.95));
            for k in 0..5 { let a = TAU * k as f32 / 5.0 + 0.5; m.at(mv(a.cos() * 1.9, 0.0, a.sin() * 1.9) * Mat4::from_rotation_z(-a.cos() * 0.35) * Mat4::from_rotation_x(a.sin() * 0.35), |m| m.lathe(&[(0.30, -0.6), (0.34, 0.6), (0.20, 1.3 + 0.2 * k as f32), (0.0, 1.8 + 0.2 * k as f32)], 5, true, 0.0)); }
        }
        Id::Trader => {
            // The Tollkeeper: a soft old crab in a borrowed shell, facing -z.
            sculpt(m, vec3(-1.7, -0.2, -1.8), vec3(1.7, 2.3, 1.0), 0.052, &|p| {
                let q = mirror(p);
                let body = ell(p, vec3(0.0, 0.95, 0.0), vec3(0.62, 0.58, 0.75));
                let head = smin(ell(p, vec3(0.0, 1.25, -0.72), vec3(0.40, 0.32, 0.36)), cap(q, vec3(0.15, 1.35, -0.85), vec3(0.20, 1.80, -1.00), 0.075, 0.055), 0.10);
                let eye = (q - vec3(0.20, 1.86, -1.02)).length() - 0.105;
                let arm = smin(cap(q, vec3(0.50, 1.05, -0.45), vec3(1.02, 0.95, -0.85), 0.17, 0.13), cap(q, vec3(1.02, 0.95, -0.85), vec3(0.72, 1.02, -1.35), 0.13, 0.17), 0.10);
                let claw = smin(cap(q, vec3(0.72, 1.02, -1.35), vec3(0.50, 1.18, -1.62), 0.16, 0.05), cap(q, vec3(0.78, 0.98, -1.35), vec3(0.62, 0.90, -1.66), 0.13, 0.04), 0.05);
                let mut legs = 9.0f32;
                for k in 0..3 { let z = -0.35 + 0.42 * k as f32; let knee = vec3(1.02, 0.86, z * 1.35); legs = legs.min(smin(cap(q, vec3(0.42, 0.75, z), knee, 0.14, 0.10), cap(q, knee, vec3(1.32, -0.05, z * 1.6), 0.10, 0.035), 0.05)); }
                let beard = (0..4).map(|k| { let x = 0.06 + 0.09 * k as f32; cap(q, vec3(x, 1.10, -0.98), vec3(x * 1.2, 0.72 + 0.06 * k as f32, -1.12), 0.045, 0.018) }).fold(9.0f32, f32::min);
                smin(smin(smin(smin(body, head, 0.18), arm, 0.12), legs, 0.10), beard, 0.05).min(claw).min(eye)
            }, |p, n| {
                let q = mirror(p);
                if (q - vec3(0.20, 1.86, -1.02)).length() < 0.118 { return if n.z < -0.55 { Coat { col: vec3(0.03, 0.02, 0.015), layer: GLASS, sway: 0.0, emi: 0.95 } } else { hide(vec3(1.0, 0.80, 0.50), SCALE) }; }
                let pale = smooth(0.2, -0.7, n.y);
                let claw = smooth(-1.25, -1.6, p.z);
                hide(vec3(0.62, 0.24, 0.17).lerp(vec3(0.95, 0.72, 0.52), pale * 0.7).lerp(vec3(0.95, 0.90, 0.80), claw), SCALE)
            }, None);
            // Its shell winds up and back.
            m.set(CERAMIC, vec3(0.80, 0.86, 0.80));
            let p: Vec<Vec3> = (0..=44).map(|k| { let t = k as f32 / 44.0; let a = t * TAU * 2.3; let r = 0.60 * (1.0 - t).powf(1.15); vec3(a.sin() * r, 1.35 + 1.45 * t, 0.45 + 0.35 * t - a.cos() * r) }).collect();
            let r: Vec<f32> = (0..=44).map(|k| 0.62 * (1.0 - k as f32 / 44.0).powf(0.9) + 0.03).collect();
            m.tube(&p, &r, 16);
            m.set(COPPER, W);
            for k in [6usize, 16, 26] { m.ball(p[k] + vec3(0.0, r[k] * 0.98, 0.0), Vec3::splat(0.07), 7); }
            // Lamp on a bent pole, and a counter of wares.
            m.set(IRON, W);
            m.tube(&[vec3(0.55, 1.4, 0.3), vec3(0.85, 2.6, 0.1), vec3(0.75, 3.15, -0.5), vec3(0.45, 3.1, -1.0)], &[0.045, 0.04, 0.032, 0.025], 7);
            m.glow(vec3(1.0, 0.66, 0.28), 1.6);
            m.ball(vec3(0.45, 2.75, -1.0), vec3(0.15, 0.19, 0.15), 12);
            m.set(COPPER, W);
            m.rod(vec3(0.45, 3.1, -1.0), vec3(0.45, 2.9, -1.0), 0.012);
            m.at(mv(0.45, 2.92, -1.0), |m| m.lathe(&[(0.18, -0.02), (0.05, 0.05), (0.0, 0.06)], 6, true, 0.0));
            m.set(WEAVE, W);
            m.cube(vec3(0.0, 0.32, -2.15), vec3(1.15, 0.30, 0.34), 0.05);
            m.set(COPPER, W);
            m.cube(vec3(0.0, 0.66, -2.15), vec3(1.25, 0.035, 0.42), 0.02);
            m.set(CERAMIC, vec3(1.0, 0.60, 0.42));
            m.at(mv(-0.75, 0.70, -2.1), |m| m.lathe(&[(0.10, 0.0), (0.17, 0.14), (0.09, 0.26), (0.11, 0.31)], 10, false, 0.0));
            m.set(GLASS, vec3(0.35, 0.85, 0.75));
            m.at(mv(-0.35, 0.70, -2.2), |m| m.lathe(&[(0.08, 0.0), (0.10, 0.16), (0.03, 0.24), (0.03, 0.30)], 8, false, 0.0));
            m.glow(vec3(1.0, 0.92, 0.95), 0.35);
            for k in 0..7 { let a = k as f32 * 2.4; let r = 0.05 * (k as f32).sqrt(); m.ball(vec3(0.62 + a.cos() * r, 0.74, -2.15 + a.sin() * r), Vec3::splat(0.035), 7); }
            m.glow(vec3(1.0, 0.40, 0.12), 1.2);
            m.ball(vec3(0.15, 0.78, -2.12), vec3(0.07, 0.09, 0.07), 6);
        }
        // Mooring posts with a rope between them and a lamp at the end.
        Id::Jetty => {
            for k in 0..4 {
                let (x, z) = (-3.6 + 2.4 * k as f32, 0.12 * (k as f32 * 2.1).sin());
                m.set(COPPER, W);
                m.at(mv(x, -4.0, z), |m| m.lathe(&[(0.16, 0.0), (0.14, 4.9), (0.21, 4.95), (0.21, 5.08), (0.0, 5.12)], 8, false, 0.0));
                m.set(ROPE, W);
                m.ring(vec3(x, 0.72, z), 0.16, 0.035, 14, Vec3::Y);
                if k < 3 { m.tube(&(0..=8).map(|j| { let f = j as f32 / 8.0; vec3(x + 2.4 * f, 0.80 - 0.9 * f * (1.0 - f), z) }).collect::<Vec<_>>(), &[0.028], 6); }
            }
            m.set(IRON, W);
            m.tube(&[vec3(3.6, 1.0, 0.0), vec3(3.6, 2.1, 0.0), vec3(3.9, 2.35, 0.0)], &[0.035], 7);
            m.glow(vec3(1.0, 0.62, 0.25), 1.6);
            m.ball(vec3(3.95, 2.12, 0.0), vec3(0.13, 0.17, 0.13), 10);
        }
        Id::Needle => {
            rock(m, vec3(-3.0, -2.0, -3.0), vec3(3.0, 13.0, 3.0), 0.20, vec3(0.30, 0.28, 0.42), 9.2, &|p| {
                let a = p.y * 0.16;
                let q = Quat::from_rotation_y(a) * p;
                let w = 1.95 - p.y * 0.115;
                let spike = boxy(vec3(q.x, 0.0, q.z), Vec3::ZERO, vec3(w * 0.62, 1.0, w * 0.62)).max(p.y - 9.3 + (q.x + q.z) * 0.6) * 0.8;
                let claws = (0..3).map(|k| { let b = TAU * k as f32 / 3.0; let d = vec3(b.cos(), 0.0, b.sin()); smin(cap(p, d * 0.7 + Vec3::Y * 8.4, d * 1.65 + Vec3::Y * 10.4, 0.30, 0.22), cap(p, d * 1.65 + Vec3::Y * 10.4, d * 0.75 + Vec3::Y * 12.4, 0.22, 0.06), 0.15) }).fold(9.0f32, f32::min);
                smin(smin(spike, claws, 0.3), ell(p, vec3(0.0, -0.2, 0.0), vec3(2.5, 1.0, 2.5)), 0.6)
            });
            m.glow(vec3(0.95, 0.72, 0.85), 1.0);
            m.ball(vec3(0.0, 10.7, 0.0), vec3(0.95, 1.15, 0.95), 24);
            m.set(COPPER, W);
            m.ring(vec3(0.0, 10.7, 0.0), 1.45, 0.07, 40, Vec3::Y);
        }
        Id::Buoy => {
            m.set(COPPER, W);
            m.lathe(&[(0.0, -0.7), (0.45, -0.35), (0.62, 0.0), (0.50, 0.24), (0.16, 0.34), (0.10, 1.05), (0.20, 1.10), (0.0, 1.12)], 12, false, 0.0);
            m.set(CERAMIC, vec3(1.0, 0.42, 0.28));
            m.ring(vec3(0.0, 0.05, 0.0), 0.62, 0.07, 26, Vec3::Y);
            m.glow(vec3(1.0, 0.32, 0.14), 1.8);
            m.ball(vec3(0.0, 1.30, 0.0), vec3(0.16, 0.20, 0.16), 12);
        }
        // An old swimmer with a hillside on its back. Head at -z.
        Id::Giant => {
            m.scale = 0.22;
            sculpt(m, vec3(-9.5, -4.4, -15.0), vec3(9.5, 4.4, 19.5), 0.34, &|p| {
                let q = mirror(p);
                let body = ell(p, vec3(0.0, 0.0, 0.0), vec3(4.6, 3.0, 9.6));
                let head = smin(ell(p, vec3(0.0, -0.35, -9.6), vec3(2.9, 1.9, 4.2)), ell(q, vec3(1.7, 0.55, -9.4), vec3(0.75, 0.65, 0.9)), 0.5);
                let tail = cap(p, vec3(0.0, 0.0, 6.0), vec3(0.0, 0.1, 16.2), 2.2, 0.55);
                let fluke = ell(vec3(q.x, p.y, p.z - q.x * 0.35), vec3(2.0, 0.1, 16.6), vec3(3.2, 0.28, 1.2));
                let fin = ell(vec3(q.x, p.y + q.x * 0.22, p.z - q.x * 0.55), vec3(6.0, 0.2, -5.8), vec3(3.3, 0.34, 1.35));
                let ridge = (0..6).map(|k| { let z = -4.5 + 2.6 * k as f32; ell(p, vec3(0.0, 2.75 - 0.07 * z.max(0.0) * z.max(0.0) * 0.35, z), vec3(1.3, 0.75, 1.15)) }).fold(9.0f32, f32::min);
                smin(smin(smin(smin(smin(body, head, 1.6), tail, 1.4), fluke, 0.6), fin, 0.7), ridge, 0.6)
            }, |p, n| {
                let q = mirror(p);
                let green = smooth(0.35, 0.75, n.y + 0.18 * ((p.x * 1.7).sin() + (p.z * 1.3).cos())) * smooth(-11.0, -7.0, p.z) * smooth(10.0, 6.0, p.z) * smooth(3.9, 2.8, q.x);
                if green > 0.5 { return hide(vec3(0.85, 1.20, 0.70), MOSS); }
                let spot = smooth(0.80, 0.95, ((p.x * 1.9).sin() * (p.z * 1.4 + p.y).sin()).abs());
                let side = smooth(0.5, -0.4, n.y);
                Coat { col: vec3(0.20, 0.27, 0.32).lerp(vec3(0.72, 0.72, 0.66), side * 0.8) + vec3(0.05, 0.12, 0.12) * spot, layer: SCALE, sway: 0.0, emi: 0.0 }
            }, None);
            for s in [-1.0f32, 1.0] { m.set(GLASS, vec3(0.04, 0.03, 0.02)); m.emi = 0.95; m.ball(vec3(s * 2.35, 0.55, -10.1), Vec3::splat(0.30), 12); }
            m.scale = 0.6;
        }
        _ => return false,
    }
    true
}
