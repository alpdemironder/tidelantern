//! Models for furnishing: things that stand, lie or hang wherever they are put.
use crate::mesh::*;
use crate::util::Rng;
use crate::world::R;
use glam::*;
use std::f32::consts::{PI, TAU};

/// Woven cloth that takes any colour.
const CLOTH: f32 = LINEN;
const W: Vec3 = Vec3::ONE;
const WOOD: Vec3 = Vec3::new(1.25, 0.92, 0.66);
const DARK: Vec3 = Vec3::new(0.80, 0.56, 0.42);
const STONE: Vec3 = Vec3::new(1.05, 1.08, 1.12);
const LEAFY: Vec3 = Vec3::new(0.62, 0.92, 0.50);
const RED: Vec3 = Vec3::new(0.98, 0.27, 0.17);
const TEAL: Vec3 = Vec3::new(0.27, 0.64, 0.68);
/// Glass that throws the sky back: a mirror, a lens.
fn shiny(m: &mut Mb, col: Vec3) { m.glow(col, 0.95); }
const CREAM: Vec3 = Vec3::new(1.30, 1.18, 0.98);
const AMBER: Vec3 = Vec3::new(1.0, 0.62, 0.26);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn turned(m: &mut Mb, x: f32, y: f32, z: f32, prof: &[P2], n: usize) { m.at(mv(x, y, z), |m| m.lathe(prof, n, false, 0.0)); }
/// A turned wooden leg.
fn leg(m: &mut Mb, x: f32, z: f32, h: f32, r: f32) { turned(m, x, 0.0, z, &[(r * 0.6, 0.0), (r * 0.8, h * 0.08), (r * 0.55, h * 0.16), (r, h * 0.55), (r * 0.7, h * 0.72), (r * 1.1, h * 0.84), (r * 1.1, h)], 8); }
fn board(m: &mut Mb, c: Vec3, h: Vec3, tint: f32) { let col = WOOD * tint; m.set(TIMBER, col); m.cube(c, h, 0.012f32.min(h.min_element() * 0.6)); }
/// A soft cushion: a box with bulging sides.
fn pillow(m: &mut Mb, c: Vec3, h: Vec3) {
    const N: usize = 7;
    let f = |u: f32, v: f32| { let e = |x: f32| (1.0 - x.abs().powi(4)).max(0.0).sqrt(); vec3(u * (1.0 - 0.06 * v * v), e(u) * e(v), v * (1.0 - 0.06 * u * u)) };
    for s in [1.0f32, -1.0] {
        for a in 0..N { for b in 0..N {
            let g = |a: usize, b: usize| { let p = f(a as f32 / N as f32 * 2.0 - 1.0, b as f32 / N as f32 * 2.0 - 1.0); c + vec3(p.x, p.y * s, p.z) * h };
            let mut q = [g(a, b), g(a, b + 1), g(a + 1, b + 1), g(a + 1, b)];
            if s < 0.0 { q.reverse(); }
            let ids = q.map(|p| { let l = (p - c) / h; let n = vec3(l.x.powi(5) * 0.9, l.y.signum() * (0.25 + l.y.abs()), l.z.powi(5) * 0.9) / h * 0.1; let uv = vec2(p.x + p.y * 0.4, p.z + p.y * 0.4) * m.scale; m.vert(p, n, uv) });
            m.i.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
        }}
    }
}
fn flame(m: &mut Mb, p: Vec3, s: f32) { m.glow(vec3(1.0, 0.62, 0.20), 3.4); m.at(Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(s)), |m| m.lathe(&[(0.0, 0.0), (0.5, 0.35), (0.42, 0.75), (0.16, 1.5), (0.0, 2.1)], 7, false, 0.0)); }
fn leaves(m: &mut Mb, rng: &mut Rng, c: Vec3, r: Vec3, n: usize, size: f32, col: Vec3) {
    for _ in 0..n {
        let d = vec3(rng.f() * 2.0 - 1.0, rng.f() * 2.0 - 1.0, rng.f() * 2.0 - 1.0).normalize_or(Vec3::Y);
        let p = c + d * r * (0.82 + 0.22 * rng.f());
        let up = (d + vec3(rng.f() - 0.5, 0.5, rng.f() - 0.5)).normalize();
        let s = up.cross(vec3(rng.f() - 0.5, 0.2, rng.f() - 0.5)).normalize_or(Vec3::X) * size * 0.42;
        let l = s.cross(d).normalize_or(Vec3::Y) * size;
        m.set(LEAF, col * (0.75 + 0.5 * rng.f()));
        m.sway = 0.10 + 0.14 * rng.f();
        m.poly(&[p - l * 0.5, p + s + d * size * 0.15, p + l * 0.6, p - s + d * size * 0.15]);
        m.poly(&[p - s + d * size * 0.15, p + l * 0.6, p + s + d * size * 0.15, p - l * 0.5]);
    }
}
/// A flat ring of cloth, for rugs.
fn band(m: &mut Mb, r0: f32, r1: f32, y: f32) {
    let n = 40;
    for k in 0..n {
        let p = |r: f32, k: usize| { let a = TAU * k as f32 / n as f32; vec3(a.cos() * r, y, a.sin() * r) };
        if r0 < 0.01 { m.poly(&[Vec3::Y * y, p(r1, k + 1), p(r1, k)]); } else { m.poly(&[p(r0, k), p(r0, k + 1), p(r1, k + 1), p(r1, k)]); }
    }
}
fn books(m: &mut Mb, rng: &mut Rng, x0: f32, x1: f32, y: f32, z: f32, tall: f32) {
    let mut x = x0;
    while x < x1 - 0.03 {
        let (w, h) = (0.022 + 0.026 * rng.f(), tall * (0.72 + 0.26 * rng.f()));
        if rng.f() < 0.10 { x += 0.05; continue; }
        let col = [RED, TEAL * 0.7, CREAM * 0.8, vec3(0.45, 0.62, 0.40), vec3(0.50, 0.42, 0.66), vec3(1.0, 0.72, 0.32)][rng.idx(6)];
        let lean = if rng.f() < 0.12 { 0.14 } else { 0.0 };
        m.at(mv(x + w, y, z) * Mat4::from_rotation_z(lean), |m| {
            m.set(LINEN, col * 0.62);
            m.cube(vec3(0.0, h * 0.5, 0.0), vec3(w * 0.92, h * 0.5, 0.085), 0.005);
            m.set(COPPER, vec3(1.2, 1.0, 0.7));
            m.cube(vec3(0.0, h * 0.82, 0.083), vec3(w * 0.94, 0.006, 0.004), 0.0);
        });
        x += w * 2.0 + 0.002 + lean * h;
    }
}

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 7919 + 31);
    m.scale = 0.9;
    match id {
        Id::Stool => {
            m.set(TIMBER, WOOD * 0.8);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; m.tube(&[vec3(a.cos() * 0.19, 0.0, a.sin() * 0.19), vec3(a.cos() * 0.10, 0.42, a.sin() * 0.10)], &[0.018, 0.026], 7); }
            m.ring(vec3(0.0, 0.17, 0.0), 0.148, 0.010, 18, Vec3::Y);
            m.set(TIMBER, WOOD);
            turned(m, 0.0, 0.40, 0.0, &[(0.0, 0.0), (0.17, 0.005), (0.195, 0.03), (0.18, 0.055), (0.0, 0.045)], 18);
        }
        Id::Sofa => {
            m.set(TIMBER, DARK);
            for x in [-0.68f32, 0.68] { for z in [-0.26f32, 0.26] { leg(m, x, z, 0.16, 0.035); } }
            m.cube(vec3(0.0, 0.20, 0.0), vec3(0.74, 0.045, 0.33), 0.015);
            m.at(mv(0.0, 0.22, -0.30) * Mat4::from_rotation_x(-0.14), |m| {
                m.set(TIMBER, DARK);
                for x in [-0.70f32, 0.70] { turned(m, x, 0.0, 0.0, &[(0.034, 0.0), (0.030, 0.55), (0.045, 0.62), (0.0, 0.68)], 8); }
                m.cube(vec3(0.0, 0.58, 0.0), vec3(0.68, 0.035, 0.024), 0.012);
                m.set(WEAVE, WOOD);
                m.cube(vec3(0.0, 0.32, 0.0), vec3(0.67, 0.24, 0.014), 0.004);
                m.set(CLOTH, vec3(0.42, 0.74, 0.76));
                for x in [-0.34f32, 0.34] { m.at(mv(x, 0.33, 0.09) * Mat4::from_rotation_x(PI / 2.0), |m| pillow(m, Vec3::ZERO, vec3(0.32, 0.085, 0.24))); }
            });
            m.set(CLOTH, vec3(0.40, 0.70, 0.73));
            for x in [-0.35f32, 0.35] { pillow(m, vec3(x, 0.32, 0.03), vec3(0.345, 0.105, 0.30)); }
            for s in [-1.0f32, 1.0] {
                m.set(TIMBER, DARK);
                turned(m, s * 0.70, 0.22, 0.28, &[(0.030, 0.0), (0.028, 0.26), (0.0, 0.27)], 8);
                m.cube(vec3(s * 0.70, 0.50, 0.0), vec3(0.055, 0.022, 0.33), 0.014);
            }
            m.set(CLOTH, RED);
            m.at(mv(-0.50, 0.52, -0.02) * ry(0.4) * Mat4::from_rotation_x(1.05), |m| pillow(m, Vec3::ZERO, vec3(0.17, 0.07, 0.17)));
        }
        Id::Desk => {
            board(m, vec3(0.0, 0.745, 0.0), vec3(0.66, 0.020, 0.30), 1.0);
            m.set(TIMBER, DARK);
            for x in [-0.60f32, 0.60] { for z in [-0.24f32, 0.24] { leg(m, x, z, 0.73, 0.032); } }
            for x in [-0.42f32, 0.42] {
                board(m, vec3(x, 0.62, 0.0), vec3(0.17, 0.10, 0.26), 0.86);
                for y in [0.575, 0.665] { board(m, vec3(x, y, 0.262), vec3(0.15, 0.038, 0.008), 1.08); m.set(COPPER, W); m.ball(vec3(x, y, 0.280), Vec3::splat(0.012), 6); }
            }
            // A chart held open by a compass, an inkwell with its quill, a candle.
            m.set(CLOTH, CREAM);
            m.at(mv(0.02, 0.767, 0.02) * ry(0.12), |m| m.cube(Vec3::ZERO, vec3(0.20, 0.0015, 0.15), 0.0));
            m.set(ROPE, vec3(0.4, 0.32, 0.26));
            for (a, b) in [((-0.13, -0.08), (0.02, -0.03)), ((0.02, -0.03), (0.09, 0.07)), ((0.09, 0.07), (0.16, 0.03))] { m.rod(vec3(a.0, 0.770, a.1), vec3(b.0, 0.770, b.1), 0.0022); }
            m.set(COPPER, W);
            turned(m, 0.16, 0.766, 0.10, &[(0.0, 0.0), (0.036, 0.0), (0.040, 0.012), (0.034, 0.020), (0.0, 0.018)], 14);
            m.set(CERAMIC, TEAL);
            turned(m, -0.34, 0.765, -0.14, &[(0.0, 0.0), (0.034, 0.0), (0.038, 0.02), (0.020, 0.045), (0.024, 0.052), (0.0, 0.050)], 12);
            m.set(CLOTH, W * 1.2);
            m.tube(&[vec3(-0.34, 0.80, -0.14), vec3(-0.31, 0.92, -0.16), vec3(-0.25, 1.00, -0.19)], &[0.003, 0.012, 0.002], 5);
            m.set(CERAMIC, CREAM);
            turned(m, 0.46, 0.765, -0.14, &[(0.0, 0.0), (0.045, 0.0), (0.050, 0.012), (0.020, 0.016), (0.020, 0.13), (0.0, 0.13)], 12);
            flame(m, vec3(0.46, 0.895, -0.14), 0.024);
        }
        Id::Bookcase => {
            for x in [-0.52f32, 0.52] { board(m, vec3(x, 1.0, 0.0), vec3(0.022, 1.0, 0.17), 0.82); }
            board(m, vec3(0.0, 1.0, -0.155), vec3(0.50, 0.97, 0.012), 0.62);
            for y in [0.07f32, 0.45, 0.83, 1.21, 1.59, 1.97] { board(m, vec3(0.0, y, 0.0), vec3(0.51, 0.016, 0.165), 0.95); }
            m.set(TIMBER, DARK);
            m.cube(vec3(0.0, 2.02, 0.01), vec3(0.58, 0.028, 0.20), 0.014);
            for (y, a, b) in [(0.09f32, -0.49f32, 0.49f32), (0.47, -0.49, 0.18), (0.85, -0.20, 0.49), (1.23, -0.49, 0.49), (1.61, -0.49, 0.05)] { books(m, &mut rng, a, b, y, 0.02, 0.31); }
            m.set(CERAMIC, TEAL);
            turned(m, 0.34, 0.466, 0.02, &[(0.0, 0.0), (0.05, 0.0), (0.075, 0.08), (0.030, 0.17), (0.042, 0.20), (0.0, 0.19)], 14);
            m.set(COPPER, W);
            turned(m, -0.36, 0.846, 0.02, &[(0.0, 0.0), (0.05, 0.0), (0.015, 0.02), (0.015, 0.08), (0.0, 0.08)], 12);
            m.glow(vec3(0.35, 1.0, 0.8), 0.7);
            m.ball(vec3(-0.36, 0.975, 0.02), Vec3::splat(0.052), 12);
            m.set(CERAMIC, W);
            for (x, s) in [(0.22f32, 1.0f32), (0.36, 0.8)] { m.at(mv(x, 1.606, 0.03) * ry(x * 9.0) * Mat4::from_scale(Vec3::splat(s)), |m| m.lathe(&[(0.0, 0.0), (0.06, 0.01), (0.075, 0.05), (0.03, 0.12), (0.0, 0.16)], 9, false, 0.0)); }
        }
        Id::Wardrobe => {
            m.set(TIMBER, DARK);
            for x in [-0.44f32, 0.44] { for z in [-0.20f32, 0.20] { turned(m, x, 0.0, z, &[(0.03, 0.0), (0.045, 0.04), (0.03, 0.09)], 8); } }
            board(m, vec3(0.0, 0.99, -0.01), vec3(0.50, 0.90, 0.245), 0.80);
            m.set(TIMBER, DARK);
            m.cube(vec3(0.0, 1.93, 0.0), vec3(0.56, 0.035, 0.30), 0.016);
            m.cube(vec3(0.0, 0.10, 0.0), vec3(0.53, 0.03, 0.28), 0.014);
            for s in [-1.0f32, 1.0] {
                board(m, vec3(s * 0.245, 1.0, 0.245), vec3(0.232, 0.82, 0.014), 1.05);
                for (y, h) in [(0.60f32, 0.34f32), (1.42, 0.36)] { m.set(WEAVE, WOOD * 1.1); m.cube(vec3(s * 0.245, y, 0.262), vec3(0.17, h, 0.006), 0.003); m.set(TIMBER, DARK); for d in [-1.0f32, 1.0] { m.cube(vec3(s * 0.245 + d * 0.175, y, 0.264), vec3(0.012, h + 0.012, 0.009), 0.004); m.cube(vec3(s * 0.245, y + d * h, 0.264), vec3(0.18, 0.012, 0.009), 0.004); } }
                m.set(COPPER, W);
                m.tube(&[vec3(s * 0.035, 0.95, 0.262), vec3(s * 0.035, 0.97, 0.295), vec3(s * 0.035, 1.07, 0.295), vec3(s * 0.035, 1.09, 0.262)], &[0.008], 6);
            }
        }
        Id::Screen => {
            // Three leaves that zigzag.
            for (k, x) in [(-1.0f32, -0.46f32), (0.0, 0.0), (1.0, 0.46)] {
                m.at(mv(x, 0.0, 0.0) * ry(if k == 0.0 { -0.32 } else { 0.32 }), |m| {
                    m.set(TIMBER, DARK);
                    for s in [-1.0f32, 1.0] { m.cube(vec3(s * 0.225, 0.85, 0.0), vec3(0.016, 0.85, 0.016), 0.006); }
                    for y in [0.12f32, 0.62, 1.64] { m.cube(vec3(0.0, y, 0.0), vec3(0.22, 0.016, 0.013), 0.005); }
                    m.set(CLOTH, CREAM);
                    m.cube(vec3(0.0, 1.13, 0.0), vec3(0.215, 0.50, 0.004), 0.0);
                    m.set(WEAVE, WOOD);
                    m.cube(vec3(0.0, 0.37, 0.0), vec3(0.215, 0.24, 0.005), 0.0);
                    // A painted wave runs across all three.
                    m.set(CLOTH, TEAL * 0.6);
                    for z in [0.006f32, -0.006] { for j in 0..3 { let y = 0.86 + 0.16 * j as f32; let p: Vec<Vec3> = (0..=8).map(|i| { let u = i as f32 / 8.0; vec3((u - 0.5) * 0.42, y + 0.05 * (u * TAU + k * 1.4 + j as f32).sin(), z) }).collect(); m.tube(&p, &[0.007], 4); } }
                });
            }
        }
        Id::Rug => {
            for (k, (a, b)) in [(0.0f32, 0.16f32), (0.16, 0.24), (0.24, 0.46), (0.46, 0.53), (0.53, 0.76), (0.76, 0.84), (0.84, 0.92)].into_iter().enumerate() {
                m.set(WEAVE, [RED, CREAM, TEAL * 0.8, CREAM, RED * 0.9, CREAM, TEAL * 0.6][k]);
                m.scale = 1.6;
                band(m, a, b, 0.012);
            }
            m.set(WEAVE, TEAL * 0.5);
            m.lathe(&[(0.93, 0.0), (0.92, 0.012)], 40, false, 0.0);
            m.set(ROPE, CREAM);
            for k in 0..60 { let a = TAU * k as f32 / 60.0; m.rod(vec3(a.cos() * 0.92, 0.008, a.sin() * 0.92), vec3(a.cos() * 0.985, 0.004, a.sin() * 0.985), 0.006); }
            m.set(CLOTH, CREAM);
            for k in 0..12 { let a = TAU * k as f32 / 12.0; m.at(ry(a), |m| { m.poly(&[vec3(0.27, 0.014, 0.0), vec3(0.35, 0.014, 0.045), vec3(0.43, 0.014, 0.0), vec3(0.35, 0.014, -0.045)]); m.poly(&[vec3(0.57, 0.014, 0.0), vec3(0.645, 0.014, 0.035), vec3(0.72, 0.014, 0.0), vec3(0.645, 0.014, -0.035)]); }); }
        }
        Id::Runner => {
            m.scale = 1.6;
            let mut x = -0.95;
            for (k, w) in [0.10f32, 0.05, 0.22, 0.05, 0.10, 0.05, 0.76, 0.05, 0.10, 0.05, 0.22, 0.05, 0.10].into_iter().enumerate() {
                m.set(WEAVE, [TEAL * 0.6, CREAM, RED, CREAM, TEAL * 0.8, CREAM, RED * 0.9][k.min(12 - k)]);
                m.cube(vec3(x + w * 0.5, 0.007, 0.0), vec3(w * 0.5, 0.007, 0.40), 0.0);
                x += w;
            }
            m.set(CLOTH, CREAM);
            for k in 0..5 { let x = -0.28 + 0.14 * k as f32; for s in [-1.0f32, 1.0] { let z = s * 0.17; m.poly(&[vec3(x - 0.055, 0.016, z), vec3(x, 0.016, z + 0.10), vec3(x + 0.055, 0.016, z), vec3(x, 0.016, z - 0.10)]); } }
            m.set(ROPE, CREAM);
            for s in [-1.0f32, 1.0] { for k in 0..22 { let z = -0.39 + k as f32 * 0.0371; m.rod(vec3(s * 0.95, 0.007, z), vec3(s * 1.02, 0.004, z), 0.006); } }
        }
        Id::Fireplace => {
            // Split stone round a hearth, a thick wooden mantel, logs on irons.
            m.scale = 0.9;
            let stone = |m: &mut Mb, c: Vec3, h: Vec3, rng: &mut Rng| { let g = 0.72 + 0.42 * rng.f(); m.set(ROCK, STONE * vec3(g, g * (0.97 + 0.06 * rng.f()), g * 1.02)); m.cube(c, h - Vec3::splat(0.006), 0.022); };
            for s in [-1.0f32, 1.0] { for k in 0..5 { stone(m, vec3(s * (0.50 + 0.02 * rng.f()), 0.10 + 0.195 * k as f32, 0.0), vec3(0.17, 0.0975, 0.31), &mut rng); } }
            for x in [-0.44f32, -0.15, 0.15, 0.44] { stone(m, vec3(x, 1.09, 0.0), vec3(0.15 + if x.abs() > 0.3 { 0.09 } else { 0.0 }, 0.10, 0.30), &mut rng); }
            for x in [-0.45f32, 0.0, 0.45] { stone(m, vec3(x, 0.03, 0.10), vec3(0.23, 0.035, 0.40), &mut rng); }
            m.set(BASALT, W * 0.55);
            m.cube(vec3(0.0, 0.52, -0.24), vec3(0.36, 0.48, 0.05), 0.0);
            board(m, vec3(0.0, 1.215, 0.03), vec3(0.76, 0.035, 0.37), 0.85);
            m.set(IRON, W);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.20, 0.07, 0.24), vec3(s * 0.20, 0.13, 0.20), vec3(s * 0.20, 0.13, -0.12)], &[0.014], 6); m.ball(vec3(s * 0.20, 0.17, 0.24), Vec3::splat(0.022), 8); m.rod(vec3(s * 0.20, 0.07, 0.24), vec3(s * 0.20, 0.16, 0.24), 0.012); }
            for (y, z, a) in [(0.19f32, 0.08f32, 0.05f32), (0.19, -0.06, -0.08), (0.29, 0.01, 0.12)] { m.set(TIMBER, DARK * 0.7); m.at(mv(0.0, y, z) * ry(a), |m| m.rod(vec3(-0.27, 0.0, 0.0), vec3(0.27, 0.0, 0.0), 0.055)); }
            m.glow(vec3(1.0, 0.36, 0.10), 1.6);
            for k in 0..9 { m.ball(vec3(-0.24 + 0.06 * k as f32, 0.09, 0.03 * (k as f32 * 2.1).sin()), Vec3::splat(0.026), 6); }
            // On the mantel.
            m.set(CERAMIC, TEAL);
            turned(m, -0.55, 1.25, 0.02, &[(0.0, 0.0), (0.05, 0.0), (0.07, 0.07), (0.035, 0.14), (0.045, 0.17), (0.0, 0.16)], 14);
        }
        Id::Telescope => {
            m.set(TIMBER, DARK);
            for k in 0..3 { let a = TAU * k as f32 / 3.0 + 0.5; m.tube(&[vec3(a.cos() * 0.34, 0.0, a.sin() * 0.34), vec3(a.cos() * 0.05, 1.10, a.sin() * 0.05)], &[0.016, 0.024], 7); }
            m.set(COPPER, W);
            turned(m, 0.0, 1.06, 0.0, &[(0.05, 0.0), (0.065, 0.02), (0.065, 0.08), (0.03, 0.10), (0.03, 0.17), (0.0, 0.18)], 12);
            m.at(mv(0.0, 1.30, 0.0) * Mat4::from_rotation_x(PI / 2.0 - 0.42), |m| {
                m.lathe(&[(0.0, -0.44), (0.030, -0.44), (0.034, -0.40), (0.026, -0.38), (0.026, -0.20), (0.040, -0.19), (0.040, 0.10), (0.052, 0.11), (0.052, 0.46), (0.064, 0.47), (0.064, 0.52), (0.05, 0.52)], 16, false, 0.0);
                m.set(HIDE, DARK);
                m.lathe(&[(0.043, -0.12), (0.046, -0.11), (0.046, 0.05), (0.043, 0.06)], 16, false, 0.0);
                shiny(m, vec3(0.10, 0.16, 0.22));
                m.lathe(&[(0.052, 0.505), (0.0, 0.515)], 16, false, 0.0);
            });
        }
        Id::Vase => {
            m.set(CERAMIC, TEAL);
            m.lathe(&[(0.0, 0.0), (0.055, 0.0), (0.065, 0.015), (0.115, 0.13), (0.10, 0.23), (0.045, 0.30), (0.058, 0.34), (0.046, 0.335), (0.03, 0.28)], 20, false, 0.0);
            m.set(COPPER, W);
            m.ring(vec3(0.0, 0.235, 0.0), 0.099, 0.005, 20, Vec3::Y);
            for k in 0..7 {
                let a = k as f32 * 2.4;
                let (d, h) = (vec3(a.cos(), 0.0, a.sin()) * (0.05 + 0.02 * (k % 3) as f32), 0.62 + 0.10 * rng.f());
                m.set(LEAF, vec3(0.9, 0.95, 0.55));
                m.sway = 0.15;
                m.tube(&[vec3(0.0, 0.28, 0.0) + d * 0.3, vec3(d.x, h * 0.75, d.z), vec3(d.x * 1.9, h, d.z * 1.9)], &[0.004, 0.0035, 0.003], 5);
                m.set(ROPE, vec3(1.3, 0.95, 0.62));
                m.sway = 0.2;
                m.ball(vec3(d.x * 1.9, h + 0.035, d.z * 1.9), vec3(0.014, 0.045, 0.014), 7);
            }
        }
        Id::Candles => {
            m.set(COPPER, W);
            m.lathe(&[(0.0, 0.0), (0.115, 0.0), (0.125, 0.012), (0.105, 0.012), (0.0, 0.008)], 20, false, 0.0);
            for (x, z, h) in [(-0.045f32, 0.01f32, 0.20f32), (0.035, 0.045, 0.14), (0.03, -0.045, 0.10)] {
                m.set(CERAMIC, CREAM * 1.05);
                turned(m, x, 0.008, z, &[(0.028, 0.0), (0.026, h * 0.5), (0.027, h - 0.006), (0.020, h), (0.0, h - 0.004)], 10);
                m.set(ROPE, W * 0.3);
                m.rod(vec3(x, h, z), vec3(x, h + 0.022, z), 0.0025);
                flame(m, vec3(x, h + 0.018, z), 0.020);
            }
        }
        Id::TeaSet => {
            m.set(TIMBER, WOOD);
            m.lathe(&[(0.0, 0.0), (0.155, 0.0), (0.165, 0.018), (0.155, 0.018), (0.145, 0.010), (0.0, 0.010)], 22, false, 0.0);
            m.set(CERAMIC, CREAM);
            turned(m, -0.045, 0.01, 0.0, &[(0.0, 0.0), (0.045, 0.0), (0.070, 0.04), (0.055, 0.085), (0.020, 0.095), (0.012, 0.11), (0.0, 0.118)], 18);
            m.tube(&[vec3(0.015, 0.045, 0.0), vec3(0.045, 0.060, 0.0), vec3(0.060, 0.095, 0.0)], &[0.013, 0.010, 0.008], 8);
            m.tube(&[vec3(-0.095, 0.03, 0.0), vec3(-0.135, 0.045, 0.0), vec3(-0.130, 0.080, 0.0), vec3(-0.092, 0.080, 0.0)], &[0.007], 7);
            for (x, z) in [(0.075f32, 0.075f32), (0.085, -0.065)] { m.set(CERAMIC, CREAM); turned(m, x, 0.01, z, &[(0.0, 0.0), (0.016, 0.0), (0.030, 0.035), (0.026, 0.033), (0.0, 0.022)], 14); m.set(CERAMIC, vec3(0.8, 0.42, 0.18)); turned(m, x, 0.036, z, &[(0.026, 0.0), (0.0, 0.0005)], 14); }
        }
        Id::Globe => {
            m.set(TIMBER, DARK);
            m.lathe(&[(0.0, 0.0), (0.095, 0.0), (0.105, 0.014), (0.06, 0.03), (0.020, 0.045), (0.018, 0.08), (0.0, 0.08)], 18, false, 0.0);
            m.set(COPPER, W);
            let p: Vec<Vec3> = (0..=16).map(|k| { let a = -0.35 - PI * 0.5 + PI * k as f32 / 16.0; vec3(a.cos() * 0.152, 0.245 + a.sin() * 0.152, 0.0) }).collect();
            m.tube(&p, &[0.007], 7);
        }
        Id::GlobeBall => {
            m.set(CERAMIC, TEAL * 0.75);
            m.ball(Vec3::ZERO, Vec3::splat(0.128), 26);
            for k in 0..11 { let a = k as f32 * 2.399; let y = -0.85 + 1.7 * (k as f32 * 0.618).fract(); let r = (1.0 - y * y).sqrt(); let d = vec3(a.cos() * r, y, a.sin() * r); m.set(MOSS, vec3(1.3, 1.1, 0.7) * (0.8 + 0.4 * rng.f())); m.at(Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, d)), |m| m.ball(vec3(0.0, 0.119, 0.0), vec3(0.020 + 0.030 * rng.f(), 0.013, 0.018 + 0.024 * rng.f()), 9)); }
            m.set(COPPER, W);
            m.rod(vec3(0.0, -0.155, 0.0), vec3(0.0, 0.155, 0.0), 0.005);
        }
        Id::MusicBox => {
            board(m, vec3(0.0, 0.055, 0.0), vec3(0.125, 0.052, 0.09), 0.9);
            m.set(COPPER, W);
            for y in [0.012f32, 0.100] { for z in [-0.091f32, 0.091] { m.cube(vec3(0.0, y, z), vec3(0.128, 0.007, 0.004), 0.002); } for x in [-0.126f32, 0.126] { m.cube(vec3(x, y, 0.0), vec3(0.004, 0.007, 0.092), 0.002); } }
            m.tube(&[vec3(0.125, 0.055, 0.0), vec3(0.165, 0.055, 0.0), vec3(0.165, 0.095, 0.0), vec3(0.19, 0.095, 0.0)], &[0.006], 6);
            m.set(HIDE, RED);
            m.cube(vec3(0.0, 0.108, 0.0), vec3(0.112, 0.003, 0.078), 0.0);
            m.at(mv(0.0, 0.110, -0.088) * Mat4::from_rotation_x(-1.9), |m| board(m, vec3(0.0, 0.008, 0.086), vec3(0.125, 0.010, 0.086), 0.9));
        }
        Id::MusicTop => {
            // A copper skimmer on a turning post.
            m.set(COPPER, W);
            m.lathe(&[(0.0, 0.0), (0.045, 0.0), (0.045, 0.008), (0.006, 0.012), (0.006, 0.075), (0.0, 0.075)], 14, false, 0.0);
            m.ball(vec3(0.0, 0.095, 0.0), vec3(0.014, 0.013, 0.036), 9);
            for s in [-1.0f32, 1.0] { let p = [vec3(s * 0.008, 0.10, -0.016), vec3(s * 0.065, 0.125, 0.004), vec3(s * 0.008, 0.10, 0.018)]; m.poly(&p); m.poly(&[p[2], p[1], p[0]]); }
        }
        Id::FishTank => {
            m.set(COPPER, W);
            for y in [0.015f32, 0.435] { for s in [-1.0f32, 1.0] { m.cube(vec3(0.0, y, s * 0.17), vec3(0.355, 0.015, 0.012), 0.004); m.cube(vec3(s * 0.345, y, 0.0), vec3(0.012, 0.015, 0.17), 0.004); } }
            for x in [-0.345f32, 0.345] { for z in [-0.17f32, 0.17] { m.cube(vec3(x, 0.225, z), vec3(0.011, 0.21, 0.011), 0.004); } }
            m.set(SAND, W);
            m.cube(vec3(0.0, 0.045, 0.0), vec3(0.335, 0.025, 0.16), 0.01);
            // Water: a faint glow behind the glass and a bright surface.
            m.glow(vec3(0.10, 0.42, 0.46), 0.35);
            m.cube(vec3(0.0, 0.22, -0.155), vec3(0.335, 0.17, 0.003), 0.0);
            m.set(CERAMIC, vec3(0.55, 1.0, 1.05));
            m.cube(vec3(0.0, 0.392, 0.0), vec3(0.335, 0.002, 0.16), 0.0);
            for (x, z, h, c) in [(-0.22f32, -0.06f32, 0.26f32, LEAFY), (-0.17, 0.03, 0.18, vec3(1.2, 0.5, 0.6)), (0.24, -0.05, 0.22, LEAFY), (0.19, 0.06, 0.13, vec3(1.2, 0.8, 0.4))] { m.set(LEAF, c); m.sway = 0.03; for k in 0..4 { let a = k as f32 * 1.7; m.tube(&[vec3(x, 0.06, z), vec3(x + a.cos() * 0.018, 0.06 + h * 0.6, z + a.sin() * 0.018), vec3(x + a.cos() * 0.035, 0.06 + h, z + a.sin() * 0.03)], &[0.008, 0.007, 0.002], 5); } }
            m.set(ROCK, STONE * 0.8);
            m.ball(vec3(0.02, 0.08, -0.05), vec3(0.075, 0.055, 0.05), 8);
        }
        Id::WindChime => {
            m.set(TIMBER, DARK);
            m.lathe(&[(0.0, 0.0), (0.16, 0.0), (0.16, 0.03), (0.03, 0.05), (0.022, 0.10), (0.018, 1.85), (0.0, 1.86)], 12, false, 0.0);
            m.tube(&[vec3(0.0, 1.80, 0.0), vec3(0.06, 1.98, 0.0), vec3(0.22, 2.00, 0.0), vec3(0.30, 1.90, 0.0)], &[0.018, 0.016, 0.014, 0.010], 8);
        }
        Id::ChimeTubes => {
            // Hangs from its origin.
            m.set(ROPE, W);
            m.rod(Vec3::ZERO, vec3(0.0, -0.12, 0.0), 0.004);
            m.set(TIMBER, WOOD);
            turned(m, 0.0, -0.14, 0.0, &[(0.0, 0.0), (0.085, 0.004), (0.085, 0.016), (0.0, 0.022)], 14);
            for k in 0..6 { let a = TAU * k as f32 / 6.0; let l = 0.34 + 0.055 * k as f32; let p = vec3(a.cos() * 0.066, -0.14, a.sin() * 0.066); m.set(ROPE, W); m.rod(p, p - Vec3::Y * 0.05, 0.002); m.set(COPPER, vec3(1.1, 1.05, 0.9)); m.tube(&[p - Vec3::Y * 0.05, p - Vec3::Y * (0.05 + l)], &[0.011], 8); }
            m.set(ROPE, W);
            m.rod(vec3(0.0, -0.14, 0.0), vec3(0.0, -0.86, 0.0), 0.002);
            m.set(CERAMIC, TEAL);
            m.ball(vec3(0.0, -0.42, 0.0), vec3(0.034, 0.012, 0.034), 12);
            m.cube(vec3(0.0, -0.89, 0.0), vec3(0.035, 0.05, 0.004), 0.003);
        }
        Id::Painting => {
            // The lantern at sea under a red sun. The middle of the wall side is the origin, facing +z.
            m.set(TIMBER, DARK);
            for s in [-1.0f32, 1.0] { m.cube(vec3(s * 0.385, 0.0, 0.02), vec3(0.022, 0.31, 0.02), 0.009); m.cube(vec3(0.0, s * 0.29, 0.02), vec3(0.40, 0.022, 0.02), 0.009); }
            let mut paint = |x0: f32, x1: f32, y0: f32, y1: f32, z: f32, c: Vec3| { m.set(CLOTH, c); m.poly(&[vec3(x0, y0, z), vec3(x1, y0, z), vec3(x1, y1, z), vec3(x0, y1, z)]); };
            for k in 0..7 { let f = k as f32 / 6.0; paint(-0.365, 0.365, -0.03 + f * 0.257, 0.01 + f * 0.257, 0.012, vec3(1.35, 0.62, 0.34).lerp(vec3(0.30, 0.42, 0.62), f)); }
            for k in 0..6 { let f = k as f32 / 5.0; paint(-0.365, 0.365, -0.27 + f * 0.20, -0.23 + f * 0.20, 0.012, vec3(0.10, 0.26, 0.32).lerp(vec3(0.70, 0.44, 0.34), f * f)); }
            m.set(CLOTH, vec3(1.7, 0.72, 0.30));
            let disc: Vec<Vec3> = (0..18).map(|k| { let a = PI * k as f32 / 17.0; vec3(0.12 + a.cos() * 0.10, -0.03 + a.sin() * 0.10, 0.015) }).collect();
            m.poly(&disc);
            m.set(CLOTH, vec3(0.16, 0.13, 0.15));
            m.poly(&[vec3(-0.24, -0.09, 0.017), vec3(-0.02, -0.09, 0.017), vec3(0.01, -0.06, 0.017), vec3(-0.27, -0.06, 0.017)]);
            m.poly(&[vec3(-0.135, -0.06, 0.017), vec3(-0.115, -0.06, 0.017), vec3(-0.115, 0.12, 0.017), vec3(-0.135, 0.12, 0.017)]);
            m.set(CLOTH, vec3(1.35, 1.1, 0.8));
            m.poly(&[vec3(-0.112, -0.03, 0.018), vec3(-0.01, -0.03, 0.018), vec3(-0.112, 0.11, 0.018)]);
            m.glow(AMBER, 1.2);
            m.ball(vec3(-0.19, -0.035, 0.016), vec3(0.012, 0.016, 0.004), 8);
        }
        Id::Clock => {
            m.at(Mat4::from_rotation_x(PI / 2.0), |m| {
                m.set(COPPER, W);
                m.lathe(&[(0.0, 0.0), (0.21, 0.0), (0.215, 0.03), (0.20, 0.055), (0.180, 0.050), (0.178, 0.030)], 30, false, 0.0);
                m.set(CERAMIC, CREAM * 1.1);
                m.lathe(&[(0.180, 0.030), (0.0, 0.031)], 30, false, 0.0);
            });
            m.set(IRON, W * 0.4);
            for k in 0..12 { let a = TAU * k as f32 / 12.0; let l = if k % 3 == 0 { 0.030 } else { 0.015 }; m.at(Mat4::from_rotation_z(a), |m| m.cube(vec3(0.0, 0.158 - l, 0.034), vec3(0.005, l, 0.002), 0.0)); }
            m.set(COPPER, W);
            m.rod(vec3(0.0, 0.0, 0.030), vec3(0.0, 0.0, 0.052), 0.010);
        }
        Id::ClockHand => { m.set(IRON, W * 0.35); m.poly(&[vec3(-0.010, -0.02, 0.0), vec3(0.010, -0.02, 0.0), vec3(0.006, 0.10, 0.0), vec3(0.0, 0.13, 0.0), vec3(-0.006, 0.10, 0.0)]); }
        Id::WallLamp => {
            m.set(COPPER, W);
            m.at(Mat4::from_rotation_x(PI / 2.0), |m| m.lathe(&[(0.0, 0.0), (0.06, 0.0), (0.065, 0.012), (0.03, 0.022), (0.0, 0.024)], 14, false, 0.0));
            m.tube(&[vec3(0.0, 0.0, 0.02), vec3(0.0, -0.06, 0.07), vec3(0.0, -0.06, 0.13), vec3(0.0, 0.0, 0.16)], &[0.010], 8);
            turned(m, 0.0, 0.0, 0.16, &[(0.0, 0.0), (0.045, 0.004), (0.05, 0.016), (0.0, 0.018)], 12);
            turned(m, 0.0, 0.175, 0.16, &[(0.058, 0.0), (0.03, 0.03), (0.010, 0.045), (0.012, 0.06), (0.0, 0.068)], 12);
            m.glow(AMBER, 2.6);
            turned(m, 0.0, 0.018, 0.16, &[(0.038, 0.0), (0.052, 0.05), (0.050, 0.12), (0.040, 0.157)], 12);
        }
        Id::Trophy => {
            // A crab's great claw and back plate on a board.
            m.at(Mat4::from_rotation_x(PI / 2.0), |m| { m.set(TIMBER, DARK); m.at(Mat4::from_scale(vec3(1.0, 1.0, 1.15)), |m| m.lathe(&[(0.0, 0.0), (0.21, 0.0), (0.215, 0.012), (0.19, 0.028), (0.0, 0.028)], 26, false, 0.0)); });
            m.set(SCALE, vec3(1.15, 0.55, 0.38));
            m.at(mv(0.0, 0.03, 0.05), |m| m.ball(Vec3::ZERO, vec3(0.13, 0.10, 0.07), 14));
            for s in [-1.0f32, 1.0] {
                m.tube(&[vec3(s * 0.09, 0.04, 0.06), vec3(s * 0.20, 0.10, 0.09), vec3(s * 0.23, 0.19, 0.12)], &[0.030, 0.026, 0.040], 9);
                m.tube(&[vec3(s * 0.23, 0.19, 0.12), vec3(s * 0.26, 0.26, 0.14), vec3(s * 0.19, 0.33, 0.15)], &[0.042, 0.036, 0.004], 9);
                m.tube(&[vec3(s * 0.21, 0.21, 0.13), vec3(s * 0.17, 0.27, 0.15), vec3(s * 0.17, 0.32, 0.16)], &[0.024, 0.018, 0.003], 7);
                m.set(COPPER, W); m.ball(vec3(s * 0.045, 0.10, 0.11), Vec3::splat(0.016), 8); m.set(SCALE, vec3(1.15, 0.55, 0.38));
            }
            m.set(COPPER, W);
            m.cube(vec3(0.0, -0.17, 0.034), vec3(0.075, 0.022, 0.004), 0.003);
        }
        Id::WallShelf => {
            board(m, vec3(0.0, 0.0, 0.125), vec3(0.41, 0.016, 0.122), 1.0);
            m.set(COPPER, W);
            for s in [-1.0f32, 1.0] { m.cube(vec3(s * 0.28, -0.085, 0.008), vec3(0.012, 0.085, 0.006), 0.003); m.tube(&[vec3(s * 0.28, -0.16, 0.012), vec3(s * 0.28, -0.13, 0.09), vec3(s * 0.28, -0.022, 0.19)], &[0.008], 6); }
        }
        Id::Mirror => {
            m.set(COPPER, W);
            let p: Vec<Vec3> = (0..=28).map(|k| { let a = TAU * k as f32 / 28.0; vec3(a.cos() * 0.215, a.sin() * 0.40, 0.022) }).collect();
            m.tube(&p, &[0.022], 8);
            shiny(m, vec3(0.34, 0.40, 0.43));
            let face: Vec<Vec3> = (0..28).map(|k| { let a = TAU * k as f32 / 28.0; vec3(a.cos() * 0.21, a.sin() * 0.395, 0.016) }).collect();
            m.poly(&face);
            m.set(COPPER, W);
            for k in 0..5 { let a = PI * (0.3 + 0.1 * k as f32); m.ball(vec3(a.cos() * 0.24, a.sin() * 0.44, 0.024), Vec3::splat(0.022 + 0.010 * (k == 2) as i32 as f32), 8); }
        }
        Id::Ivy => {
            for k in 0..7 {
                let x0 = -0.36 + 0.12 * k as f32;
                let mut p = vec3(x0, 0.62 - 0.10 * rng.f(), 0.02);
                let mut path = vec![p];
                for _ in 0..6 { p += vec3((rng.f() - 0.5) * 0.14, -0.12 - 0.08 * rng.f(), 0.012 * (rng.f() - 0.4)); p.z = p.z.max(0.015); path.push(p); }
                m.set(BARK, vec3(0.62, 0.66, 0.42));
                m.tube(&path, &[0.008, 0.005], 5);
                for q in path { for _ in 0..9 {
                    let c = q + vec3((rng.f() - 0.5) * 0.17, (rng.f() - 0.5) * 0.15, 0.015 + 0.05 * rng.f());
                    let (a, s) = (rng.f() * TAU, 0.030 + 0.022 * rng.f());
                    m.set(LEAF, LEAFY * (0.7 + 0.6 * rng.f()));
                    m.sway = 0.05;
                    let d = |t: f32, l: f32| c + vec3((a + t).cos() * l * s, (a + t).sin() * l * s, 0.012 * l);
                    m.poly(&[d(0.0, 1.5), d(1.1, 1.0), d(2.3, 1.0), d(PI, 0.4), d(-2.3, 1.0), d(-1.1, 1.0)]);
                }}
            }
        }
        Id::PottedTree => {
            m.set(CERAMIC, vec3(1.15, 0.62, 0.44));
            m.lathe(&[(0.0, 0.0), (0.17, 0.0), (0.24, 0.30), (0.265, 0.31), (0.265, 0.37), (0.235, 0.37), (0.225, 0.33)], 20, false, 0.0);
            m.set(MOSS, vec3(0.7, 0.55, 0.4));
            m.lathe(&[(0.23, 0.33), (0.0, 0.345)], 14, false, 0.0);
            m.set(BARK, WOOD * 0.7);
            m.tube(&[vec3(0.0, 0.32, 0.0), vec3(0.04, 0.70, 0.02), vec3(-0.03, 1.05, 0.0), vec3(0.02, 1.40, 0.02)], &[0.045, 0.036, 0.030, 0.016], 9);
            for (c, r) in [(vec3(0.02, 1.52, 0.02), 0.34f32), (vec3(0.24, 1.22, 0.08), 0.20), (vec3(-0.22, 1.18, -0.06), 0.22)] {
                m.set(BARK, WOOD * 0.7);
                m.tube(&[vec3(0.0, 1.0, 0.0), c], &[0.018, 0.008], 6);
                m.set(LEAF, LEAFY * 0.42); m.sway = 0.1;
                m.ball(c, Vec3::splat(r * 0.74), 12);
                leaves(m, &mut rng, c, vec3(r, r * 0.86, r), (r * 620.0) as usize, 0.10, LEAFY);
            }
            m.set(CLOTH, vec3(1.4, 0.75, 0.35));
            m.sway = 0.1;
            for k in 0..7 { let a = k as f32 * 2.2; m.ball(vec3(0.02 + a.cos() * 0.27, 1.42 + 0.14 * (a * 1.7).sin(), 0.02 + a.sin() * 0.27), Vec3::splat(0.036), 9); }
        }
        Id::Hedge => {
            m.set(MOSS, LEAFY * 0.34);
            m.cube(vec3(0.0, 0.50, 0.0), vec3(0.62, 0.46, 0.19), 0.08);
            for _ in 0..860 {
                let (u, v, side) = (rng.f() * 2.0 - 1.0, rng.f(), rng.idx(11));
                let (p, d) = match side { 9 | 10 => (vec3(u * 0.64, 0.975, (v - 0.5) * 0.44), Vec3::Y), 0..=3 => (vec3(u * 0.64, 0.04 + v * 0.92, 0.215), Vec3::Z), 4..=7 => (vec3(u * 0.64, 0.04 + v * 0.92, -0.215), Vec3::NEG_Z), 8 => (vec3(u * 0.64, 0.985, (v - 0.5) * 0.44), Vec3::Y), _ => (vec3(0.645 * u.signum(), 0.04 + v * 0.92, u.fract() * 0.40 - 0.2 * u.signum()), Vec3::X * u.signum()) };
                let (a, s) = (rng.f() * TAU, 0.040 + 0.022 * rng.f());
                let (x, y) = (d.any_orthonormal_vector(), d.cross(d.any_orthonormal_vector()));
                let q = |t: f32, l: f32| p + (x * (a + t).cos() + y * (a + t).sin()) * l * s + d * 0.03 * (rng.0 as f32 / u32::MAX as f32);
                let v = [q(0.0, 1.5), q(1.3, 0.8), q(PI, 0.7), q(-1.3, 0.8)];
                m.set(LEAF, LEAFY * (0.62 + 0.62 * rng.f()));
                m.sway = 0.05;
                let w = if (v[1] - v[0]).cross(v[2] - v[0]).dot(d) < 0.0 { [v[3], v[2], v[1], v[0]] } else { v };
                m.poly(&w);
            }
            m.set(CLOTH, vec3(1.4, 1.2, 1.3));
            m.sway = 0.05;
            for _ in 0..16 { let (x, y, s) = (rng.f() * 1.2 - 0.6, 0.2 + 0.75 * rng.f(), if rng.f() < 0.5 { 1.0 } else { -1.0 }); m.ball(vec3(x, y, s * 0.235), vec3(0.020, 0.020, 0.012), 7); }
        }
        Id::StoneLamp => {
            m.scale = 0.9;
            m.set(ROCK, STONE * 0.9);
            m.lathe(&[(0.0, 0.0), (0.24, 0.0), (0.24, 0.07), (0.14, 0.11), (0.10, 0.18), (0.09, 0.55), (0.14, 0.62), (0.22, 0.66), (0.22, 0.72), (0.0, 0.72)], 6, true, 0.0);
            for k in 0..6 { let a = TAU * k as f32 / 6.0; m.at(ry(a) * mv(0.150, 0.83, 0.0), |m| m.cube(Vec3::ZERO, vec3(0.022, 0.115, 0.022), 0.006)); }
            m.set(ROCK, STONE * 0.8);
            m.lathe(&[(0.0, 0.94), (0.33, 0.92), (0.345, 0.96), (0.16, 1.06), (0.06, 1.12), (0.07, 1.16), (0.05, 1.22), (0.0, 1.26)], 6, true, 0.0);
            m.set(MOSS, LEAFY);
            for k in 0..5 { let a = k as f32 * 1.4; m.ball(vec3(a.cos() * 0.20, 1.01, a.sin() * 0.20), vec3(0.06, 0.018, 0.05), 7); }
            m.glow(AMBER, 2.4);
            m.lathe(&[(0.0, 0.73), (0.09, 0.74), (0.11, 0.82), (0.07, 0.91), (0.0, 0.92)], 10, false, 0.0);
        }
        Id::Well => {
            m.scale = 0.9;
            for row in 0..4 { for k in 0..11 { let a = TAU * (k as f32 + 0.5 * (row % 2) as f32) / 11.0; let g = 0.70 + 0.45 * rng.f(); m.set(ROCK, STONE * vec3(g, g, g * 1.03)); m.at(ry(a) * mv(0.50, 0.09 + 0.17 * row as f32, 0.0), |m| m.cube(Vec3::ZERO, vec3(0.075, 0.080, 0.135), 0.022)); } }
            m.set(BASALT, W * 0.4);
            m.lathe(&[(0.45, 0.68), (0.45, 0.05)], 20, false, 0.0);
            m.set(GLASS, vec3(0.10, 0.34, 0.40));
            m.lathe(&[(0.45, 0.30), (0.0, 0.30)], 20, false, 0.0);
            for s in [-1.0f32, 1.0] { board(m, vec3(s * 0.56, 0.95, 0.0), vec3(0.045, 0.95, 0.05), 0.85); }
            m.set(TIMBER, DARK);
            m.rod(vec3(-0.60, 1.30, 0.0), vec3(0.66, 1.30, 0.0), 0.045);
            m.set(IRON, W);
            m.tube(&[vec3(0.66, 1.30, 0.0), vec3(0.70, 1.30, 0.0), vec3(0.70, 1.12, 0.0), vec3(0.80, 1.12, 0.0)], &[0.013], 7);
            m.set(ROPE, W);
            for k in 0..7 { m.ring(vec3(-0.10 + 0.032 * k as f32, 1.30, 0.0), 0.052, 0.015, 12, Vec3::X); }
            m.rod(vec3(0.0, 1.27, 0.05), vec3(0.0, 0.98, 0.05), 0.012);
            m.set(TIMBER, WOOD);
            turned(m, 0.0, 0.70, 0.05, &[(0.0, 0.0), (0.09, 0.0), (0.115, 0.20), (0.105, 0.20), (0.085, 0.03)], 12);
            m.set(COPPER, W);
            for y in [0.74f32, 0.86] { m.ring(vec3(0.0, y, 0.05), 0.092 + (y - 0.70) * 0.125, 0.007, 14, Vec3::Y); }
            m.tube(&(0..=10).map(|k| { let a = PI * k as f32 / 10.0; vec3(a.cos() * 0.112, 0.90 + a.sin() * 0.09, 0.05) }).collect::<Vec<_>>(), &[0.006], 5);
            for s in [-1.0f32, 1.0] { for r in 0..4 { let f = r as f32; board(m, vec3(0.0, 2.08 - 0.075 * f, s * (0.07 + 0.115 * f)), vec3(0.72, 0.012, 0.075), 0.70 + 0.12 * rng.f()); } }
            for s in [-1.0f32, 1.0] { m.set(TIMBER, DARK); for t in [-1.0f32, 1.0] { m.rod(vec3(s * 0.56, 1.80, t * 0.42), vec3(s * 0.56, 2.07, 0.0), 0.024); } }
        }
        Id::Sundial => {
            m.scale = 0.9;
            m.set(ROCK, STONE);
            m.lathe(&[(0.0, 0.0), (0.25, 0.0), (0.25, 0.08), (0.15, 0.12), (0.11, 0.20), (0.10, 0.72), (0.15, 0.80), (0.27, 0.84), (0.28, 0.91), (0.0, 0.92)], 8, true, 0.0);
            m.set(COPPER, W);
            m.lathe(&[(0.22, 0.915), (0.215, 0.932), (0.0, 0.934)], 26, false, 0.0);
            m.set(IRON, W * 0.5);
            for k in 0..13 { let a = PI * k as f32 / 12.0; m.at(mv(0.0, 0.936, 0.0) * ry(a), |m| m.cube(vec3(0.175, 0.0, 0.0), vec3(0.022, 0.002, 0.003), 0.0)); }
            m.set(COPPER, vec3(1.1, 1.05, 0.9));
            for s in [1.0f32, -1.0] { let mut p = vec![vec3(0.004 * s, 0.93, 0.11), vec3(0.004 * s, 0.93, -0.12), vec3(0.004 * s, 1.10, -0.12)]; if s > 0.0 { p.reverse(); } m.poly(&p); }
        }
        Id::Barrel => {
            for k in 0..14 {
                let (a, b) = (TAU * k as f32 / 14.0, TAU * (k as f32 + 0.96) / 14.0);
                m.set(TIMBER, WOOD * (0.78 + 0.28 * rng.f()));
                let prof = [(0.225f32, 0.0f32), (0.265, 0.22), (0.280, 0.42), (0.265, 0.62), (0.225, 0.84)];
                for w in prof.windows(2) { let p = |a: f32, q: P2| vec3(a.cos() * q.0, q.1, a.sin() * q.0); m.poly(&[p(a, w[0]), p(a, w[1]), p(b, w[1]), p(b, w[0])]); }
            }
            m.set(TIMBER, WOOD * 0.9);
            for y in [0.80f32, 0.03] { let p: Vec<Vec3> = (0..20).map(|k| { let a = -TAU * k as f32 / 20.0; vec3(a.cos() * 0.225, y, a.sin() * 0.225) }).collect(); m.poly(&p); }
            m.set(COPPER, W);
            for (y, r) in [(0.10f32, 0.250f32), (0.27, 0.274), (0.57, 0.274), (0.74, 0.250)] { m.at(mv(0.0, y, 0.0), |m| m.lathe(&[(r, -0.022), (r + 0.006, -0.018), (r + 0.006, 0.018), (r, 0.022)], 22, false, 0.0)); }
            m.set(COPPER, W);
            m.at(mv(0.0, 0.32, 0.275) * Mat4::from_rotation_x(PI / 2.0), |m| m.lathe(&[(0.020, 0.0), (0.020, 0.05), (0.010, 0.055), (0.0, 0.055)], 9, false, 0.0));
        }
        Id::Signpost => {
            m.set(TIMBER, DARK);
            turned(m, 0.0, 0.0, 0.0, &[(0.05, 0.0), (0.042, 0.8), (0.045, 1.62), (0.0, 1.70)], 7);
            for (y, a, l) in [(1.46f32, 0.12f32, 0.36f32), (1.20, 2.75, 0.30), (0.94, -0.35, 0.26)] {
                m.at(mv(0.0, y, 0.0) * ry(a), |m| {
                    let z = 0.052;
                    m.set(TIMBER, WOOD * (0.9 + 0.2 * rng.f()));
                    let o = [vec2(-0.12, -0.075), vec2(l, -0.075), vec2(l + 0.10, 0.0), vec2(l, 0.075), vec2(-0.12, 0.075)];
                    let f: Vec<Vec3> = o.iter().map(|p| vec3(p.x, p.y, z + 0.012)).collect();
                    m.poly(&f);
                    let b: Vec<Vec3> = o.iter().rev().map(|p| vec3(p.x, p.y, z - 0.012)).collect();
                    m.poly(&b);
                    for k in 0..5 { let j = (k + 1) % 5; m.poly(&[b[4 - k], b[4 - j], f[j], f[k]]); }
                    m.set(IRON, W * 0.35);
                    let mut x = -0.05; while x < l - 0.03 { let w = 0.012 + 0.03 * rng.f(); m.cube(vec3(x + w, 0.005, z + 0.013), vec3(w, 0.006 + 0.012 * rng.f(), 0.0015), 0.0); x += w * 2.0 + 0.022; }
                });
            }
            m.set(ROCK, STONE * 0.9);
            for k in 0..6 { let a = k as f32 * 1.05; m.ball(vec3(a.cos() * 0.10, 0.03, a.sin() * 0.10), vec3(0.06, 0.045, 0.05), 6); }
        }
        Id::Parasol => {
            m.set(ROCK, STONE * 0.9);
            m.lathe(&[(0.0, 0.0), (0.22, 0.0), (0.21, 0.07), (0.06, 0.09), (0.05, 0.12)], 8, true, 0.0);
            m.set(TIMBER, WOOD);
            turned(m, 0.0, 0.10, 0.0, &[(0.026, 0.0), (0.024, 2.20), (0.05, 2.24), (0.0, 2.34)], 9);
            for k in 0..8 {
                let (a, b) = (TAU * k as f32 / 8.0, TAU * (k + 1) as f32 / 8.0);
                let at = |a: f32, t: f32| vec3(a.cos() * 1.12 * t, 2.30 - 0.42 * t * t - 0.06 * t, a.sin() * 1.12 * t);
                m.set(CLOTH, if k % 2 == 0 { RED } else { CREAM });
                for j in 0..4 { let (t, u) = (j as f32 / 4.0, (j + 1) as f32 / 4.0); if j == 0 { m.poly(&[at(a, 0.0), at(b, u), at(a, u)]); m.poly(&[at(a, 0.0), at(a, u), at(b, u)]); } else { m.poly(&[at(a, t), at(b, t), at(b, u), at(a, u)]); m.poly(&[at(a, u), at(b, u), at(b, t), at(a, t)]); } }
                let (p, q) = (at(a, 1.0), at(b, 1.0));
                m.sway = 0.12;
                let d = Vec3::Y * 0.10; m.poly(&[p - d, p, q, q - d * 0.7]); m.poly(&[q - d * 0.7, q, p, p - d]);
                m.set(TIMBER, WOOD * 0.8);
                m.tube(&[at(a, 0.02) - Vec3::Y * 0.015, at(a, 0.5) - Vec3::Y * 0.015, at(a, 1.0) - Vec3::Y * 0.01], &[0.007], 5);
                m.rod(vec3(0.0, 1.62, 0.0), at(a, 0.5) - Vec3::Y * 0.02, 0.006);
            }
        }
        Id::FlagPole => {
            m.set(ROCK, STONE * 0.9);
            m.lathe(&[(0.0, 0.0), (0.24, 0.0), (0.22, 0.10), (0.08, 0.13)], 8, true, 0.0);
            m.set(TIMBER, WOOD);
            turned(m, 0.0, 0.10, 0.0, &[(0.05, 0.0), (0.028, 4.20), (0.0, 4.22)], 10);
            m.set(COPPER, W);
            m.ball(vec3(0.0, 4.36, 0.0), Vec3::splat(0.052), 12);
            m.set(ROPE, W);
            m.rod(vec3(0.045, 0.9, 0.0), vec3(0.035, 4.22, 0.0), 0.006);
            m.set(COPPER, W);
            m.cube(vec3(0.045, 0.92, 0.0), vec3(0.012, 0.05, 0.012), 0.004);
        }
        Id::Flag => {
            // Flies along +x from its origin.
            let n = 12;
            let at = |i: usize, j: usize| { let (u, v) = (i as f32 / n as f32, j as f32 / 6.0); vec3(0.03 + 1.15 * u, (v - 0.5) * 0.72 * (1.0 - 0.10 * u), 0.05 * (u * 7.0).sin() * u) };
            for i in 0..n { for j in 0..6 {
                let u = (i as f32 + 0.5) / n as f32;
                let ring = vec2((u - 0.45) * 1.15, (j as f32 + 0.5) / 6.0 * 0.72 - 0.36).length();
                m.set(CLOTH, if (0.13..0.22).contains(&ring) { AMBER * 1.25 } else if j == 0 || j == 5 { CREAM } else { vec3(0.20, 0.48, 0.56) });
                m.sway = 0.35 * u;
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                m.poly(&q);
                m.poly(&[q[3], q[2], q[1], q[0]]);
            }}
        }
        Id::StringLights => {
            for s in [-1.0f32, 1.0] { m.set(TIMBER, DARK); turned(m, s * R * 0.94, 0.0, 0.0, &[(0.10, 0.0), (0.10, 0.03), (0.032, 0.06), (0.026, 2.16), (0.04, 2.18), (0.0, 2.24)], 8); }
            let at = |t: f32| vec3((t * 2.0 - 1.0) * R * 0.94, 2.14 - 0.42 * (1.0 - (t * 2.0 - 1.0).powi(2)), 0.0);
            m.set(ROPE, W);
            m.tube(&(0..=16).map(|k| at(k as f32 / 16.0)).collect::<Vec<_>>(), &[0.007], 5);
            for k in 1..8 {
                let p = at(k as f32 / 8.0);
                m.set(COPPER, W);
                turned(m, p.x, p.y - 0.045, 0.0, &[(0.022, 0.0), (0.014, 0.03), (0.0, 0.045)], 8);
                m.glow([AMBER, vec3(0.4, 1.0, 0.85), vec3(1.0, 0.45, 0.35)][k % 3], 2.0);
                m.ball(p - Vec3::Y * 0.085, vec3(0.036, 0.046, 0.036), 10);
            }
        }
        Id::Brazier => {
            m.set(IRON, W);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; m.tube(&[vec3(a.cos() * 0.26, 0.0, a.sin() * 0.26), vec3(a.cos() * 0.10, 0.34, a.sin() * 0.10), vec3(a.cos() * 0.22, 0.62, a.sin() * 0.22)], &[0.015], 7); }
            m.ring(vec3(0.0, 0.30, 0.0), 0.115, 0.010, 16, Vec3::Y);
            m.set(COPPER, W);
            m.lathe(&[(0.0, 0.50), (0.12, 0.51), (0.24, 0.58), (0.30, 0.70), (0.315, 0.72), (0.29, 0.72), (0.22, 0.62), (0.0, 0.58)], 22, false, 0.0);
            m.set(TIMBER, DARK * 0.5);
            for k in 0..5 { let a = k as f32 * 1.26; m.rod(vec3(a.cos() * 0.20, 0.64, a.sin() * 0.20), vec3(-a.cos() * 0.05, 0.76, -a.sin() * 0.05), 0.026); }
            m.glow(vec3(1.0, 0.36, 0.10), 1.8);
            for k in 0..10 { let a = k as f32 * 2.4; m.ball(vec3(a.cos() * 0.05 * (k as f32).sqrt(), 0.65, a.sin() * 0.05 * (k as f32).sqrt()), Vec3::splat(0.035), 6); }
        }
        Id::Bell => {
            for s in [-1.0f32, 1.0] { board(m, vec3(s * 0.48, 0.90, 0.0), vec3(0.05, 0.90, 0.055), 0.85); board(m, vec3(s * 0.48, 0.04, 0.0), vec3(0.06, 0.04, 0.24), 0.75); m.set(TIMBER, DARK); for t in [-1.0f32, 1.0] { m.rod(vec3(s * 0.48, 0.08, t * 0.20), vec3(s * 0.48, 0.48, t * 0.03), 0.025); } }
            m.set(TIMBER, DARK);
            m.cube(vec3(0.0, 1.74, 0.0), vec3(0.62, 0.055, 0.065), 0.02);
            for s in [-1.0f32, 1.0] { m.set(COPPER, W); m.cube(vec3(s * 0.60, 1.74, 0.0), vec3(0.03, 0.065, 0.075), 0.01); }
        }
        Id::BellBody => {
            // Hangs from its origin.
            m.set(IRON, W);
            m.ring(vec3(0.0, -0.05, 0.0), 0.045, 0.013, 12, Vec3::X);
            m.set(COPPER, vec3(1.15, 1.0, 0.72));
            m.lathe(&[(0.245, -0.62), (0.265, -0.60), (0.215, -0.50), (0.165, -0.34), (0.145, -0.20), (0.10, -0.12), (0.04, -0.09), (0.0, -0.09)], 26, false, 0.0);
            m.lathe(&[(0.0, -0.13), (0.12, -0.20), (0.145, -0.34), (0.20, -0.52), (0.245, -0.62)], 26, false, 0.0);
            m.ring(vec3(0.0, -0.46, 0.0), 0.200, 0.008, 26, Vec3::Y);
            m.ring(vec3(0.0, -0.23, 0.0), 0.150, 0.007, 24, Vec3::Y);
            m.set(IRON, W * 0.7);
            m.rod(vec3(0.0, -0.13, 0.0), vec3(0.0, -0.60, 0.0), 0.010);
            m.ball(vec3(0.0, -0.61, 0.0), Vec3::splat(0.042), 10);
            m.set(ROPE, W);
            m.rod(vec3(0.0, -0.64, 0.0), vec3(0.0, -0.92, 0.0), 0.009);
        }
        Id::Woodpile => {
            m.set(TIMBER, DARK);
            for s in [-1.0f32, 1.0] { for z in [-0.18f32, 0.18] { m.cube(vec3(s * 0.62, 0.38, z), vec3(0.025, 0.38, 0.025), 0.008); } m.cube(vec3(s * 0.62, 0.04, 0.0), vec3(0.025, 0.03, 0.22), 0.006); }
            for row in 0..5 { let n = 9 - row % 2; for k in 0..n {
                let r = 0.060 + 0.010 * rng.f();
                let c = vec3(-0.53 + (k as f32 + 0.5 * (row % 2) as f32) * 0.132, 0.12 + row as f32 * 0.118, 0.02 * (rng.f() - 0.5));
                let l = 0.22 + 0.03 * rng.f();
                m.set(BARK, DARK * (0.72 + 0.4 * rng.f()));
                m.at(Mat4::from_translation(c) * Mat4::from_rotation_x(PI / 2.0), |m| { m.lathe(&[(r, -l), (r, l)], 8, false, rng.f()); m.set(TIMBER, CREAM * (0.85 + 0.2 * rng.f())); m.lathe(&[(r, l), (0.0, l + 0.002)], 8, false, 0.3); m.lathe(&[(0.0, -l - 0.002), (r, -l)], 8, false, 0.3); });
            }}
        }
        _ => return false,
    }
    true
}
