//! Models of boats and ships. The bow points to -z, and y = 0 is the water line.
use crate::mesh::*;
use crate::util::Rng;
use glam::*;
use std::f32::consts::{PI, TAU};

const PALE: Vec3 = Vec3::new(1.10, 1.02, 0.90);
const WARM: Vec3 = Vec3::new(1.0, 0.80, 0.58);
const TEAL: Vec3 = Vec3::new(0.34, 0.74, 0.72);
const LAMP: Vec3 = Vec3::new(1.0, 0.58, 0.22);
fn mv(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }

/// The shape of a hull: half its length and width, keel, rail, how much bow and stern rise, how wide the stern stays, height of the floor.
#[derive(Clone, Copy)]
struct Form { long: f32, beam: f32, keel: f32, rail: f32, sheer: f32, stern: f32, floor: f32 }
impl Form {
    /// Half the width at the rail, keel and rail height, for t from -1 at the bow to 1 at the stern.
    fn rib(&self, t: f32) -> (f32, f32, f32) {
        let w = if t < 0.0 { (1.0 - (-t).powf(2.3)).max(0.0).powf(0.8) } else { 1.0 - (1.0 - self.stern) * t.powf(2.2) };
        let up = if t < 0.0 { (-t).powf(3.4) } else { 0.35 * t.powi(4) };
        (self.beam * w.max(0.018), self.keel + (self.rail - self.keel) * 0.62 * up, self.rail + self.sheer * if t < 0.0 { t * t } else { 0.45 * t * t })
    }
    /// A place on the skin; u runs from the keel to the rail.
    fn at(&self, t: f32, u: f32, side: f32, inner: f32) -> Vec3 {
        let (b, k, r) = self.rib(t);
        let a = u * PI * 0.5;
        let x = (b - inner).max(0.004) * a.sin().powf(0.72);
        vec3(side * x, k + inner + (r - k - inner) * (1.0 - a.cos()).powf(0.95), t * (self.long - inner * 1.2))
    }
    /// How wide the inside is at a height.
    fn wide_at(&self, t: f32, y: f32) -> f32 { let (_, k, r) = self.rib(t); let c = 1.0 - ((y - k) / (r - k)).clamp(0.0, 1.0).powf(1.0 / 0.95); let a = c.acos(); (self.rib(t).0 - 0.03).max(0.0) * a.sin().powf(0.72) }
}
/// Planked skin inside and out, a rail, a stern board, ribs and a floor.
fn hull(m: &mut Mb, rng: &mut Rng, f: Form, wood: Vec3, stripe: Vec3, rail: f32, strakes: usize, gaps: &[(usize, usize)]) {
    let n = 18;
    m.scale = 1.6;
    for s in [-1.0f32, 1.0] { for r in 0..strakes {
        let tone = 0.80 + 0.22 * rng.f();
        let paint = if r + 1 == strakes { stripe } else { wood } * tone;
        for j in 0..n {
            if s > 0.0 && gaps.contains(&(r, j)) { continue; }
            m.set(TIMBER, paint);
            m.grain = (2, vec2(r as f32 * 0.37 + s, j as f32 * 0.0));
            let (t0, t1) = (-1.0 + 2.0 * j as f32 / n as f32, -1.0 + 2.0 * (j + 1) as f32 / n as f32);
            let (u0, u1) = (r as f32 / strakes as f32, (r + 1) as f32 / strakes as f32);
            // Each plank laps a little over the one below.
            let lap = vec3(s * 0.012, 0.0, 0.0);
            let q = [f.at(t0, u0, s, 0.0) + lap, f.at(t1, u0, s, 0.0) + lap, f.at(t1, u1, s, 0.0), f.at(t0, u1, s, 0.0)];
            if s > 0.0 { m.poly(&[q[0], q[3], q[2], q[1]]); } else { m.poly(&q); }
            m.set(TIMBER, wood * tone * 0.72);
            m.grain = (2, vec2(r as f32 * 0.71, 0.0));
            let q = [f.at(t0, u0, s, 0.03), f.at(t1, u0, s, 0.03), f.at(t1, u1, s, 0.03), f.at(t0, u1, s, 0.03)];
            if s > 0.0 { m.poly(&q); } else { m.poly(&[q[0], q[3], q[2], q[1]]); }
        }
    } }
    m.scale = 0.6;
    m.grain = (1, Vec2::ZERO);
    // The rail, all the way round.
    let line: Vec<Vec3> = (0..=n).map(|j| f.at(-1.0 + 2.0 * j as f32 / n as f32, 1.0, -1.0, 0.012)).collect();
    let other: Vec<Vec3> = line.iter().map(|p| vec3(-p.x, p.y, p.z)).collect();
    m.set(rail, if rail == COPPER { Vec3::ONE } else { wood * 0.7 });
    m.tube(&line, &[0.034], 7);
    m.tube(&other, &[0.034], 7);
    // Keel and stem.
    m.set(TIMBER, wood * 0.62);
    let keel: Vec<Vec3> = (0..=n).map(|j| { let t = -1.0 + 2.0 * j as f32 / n as f32; vec3(0.0, f.rib(t).1 - 0.02, t * f.long) }).collect();
    m.tube(&keel, &[0.045], 6);
    m.tube(&[f.at(-1.0, 0.0, 1.0, 0.0), vec3(0.0, f.rib(-1.0).2 + 0.10, -f.long - 0.03)], &[0.05, 0.04], 7);
    // Stern board.
    for (z, flip) in [(f.long, false), (f.long - 0.045, true)] {
        let mut p: Vec<Vec3> = (0..=6).map(|k| f.at(1.0, 1.0 - k as f32 / 6.0, -1.0, 0.0)).chain((1..=6).map(|k| f.at(1.0, k as f32 / 6.0, 1.0, 0.0))).map(|p| vec3(p.x, p.y, z)).collect();
        if flip { p.reverse(); }
        m.set(TIMBER, wood * if flip { 0.7 } else { 0.92 });
        m.poly(&p);
    }
    m.rod(f.at(1.0, 1.0, -1.0, 0.0), f.at(1.0, 1.0, 1.0, 0.0), 0.036);
    // Ribs, then boards to stand on.
    m.set(TIMBER, wood * 0.66);
    for k in 0..(f.long * 3.0) as usize { let t = -0.84 + 1.72 * k as f32 / (f.long * 3.0 - 1.0); m.tube(&(0..=8).map(|j| { let u = j as f32 / 8.0; let s = if u < 0.5 { -1.0 } else { 1.0 }; f.at(t, (u - 0.5).abs() * 1.94, s, 0.045) }).collect::<Vec<_>>(), &[0.022], 5); }
    for k in 0..16 {
        let (t0, t1) = (-0.86 + 1.82 * k as f32 / 16.0, -0.86 + 1.82 * (k as f32 + 0.94) / 16.0);
        let (a, b) = (f.wide_at(t0, f.floor), f.wide_at(t1, f.floor));
        m.set(TIMBER, wood * (0.74 + 0.16 * rng.f()));
        m.grain = (0, vec2(k as f32 * 0.31, 0.0));
        let y = f.floor;
        m.poly(&[vec3(-a, y, t0 * f.long), vec3(-b, y, t1 * f.long), vec3(b, y, t1 * f.long), vec3(a, y, t0 * f.long)]);
    }
    m.grain = (1, Vec2::ZERO);
}
fn bench(m: &mut Mb, f: Form, z: f32, y: f32) { let w = f.wide_at(z / f.long, y) - 0.02; m.set(TIMBER, PALE * 0.86); m.cube(vec3(0.0, y, z), vec3(w, 0.022, 0.13), 0.01); }
/// A lantern that hangs from a point.
fn lantern(m: &mut Mb, c: Vec3, r: f32, col: Vec3, e: f32) {
    m.set(COPPER, Vec3::ONE);
    m.rod(c, c - Vec3::Y * r * 0.9, r * 0.10);
    m.at(Mat4::from_translation(c - Vec3::Y * r * 2.9), |m| {
        m.lathe(&[(0.0, 0.0), (r * 0.7, 0.0), (r * 0.8, r * 0.2), (r * 0.6, r * 0.25)], 8, false, 0.0);
        m.lathe(&[(r * 0.95, r * 1.55), (r * 0.6, r * 1.85), (r * 0.15, r * 2.1), (0.0, r * 2.15)], 8, false, 0.0);
        for k in 0..4 { let a = TAU * k as f32 / 4.0 + 0.4; m.rod(vec3(a.cos() * r * 0.68, r * 0.2, a.sin() * r * 0.68), vec3(a.cos() * r * 0.72, r * 1.6, a.sin() * r * 0.72), r * 0.05); }
        m.glow(col, e);
        m.ball(vec3(0.0, r * 0.88, 0.0), vec3(r * 0.52, r * 0.64, r * 0.52), 12);
    });
}
/// Cloth stretched between four corners, with a belly, both sides drawn a hair apart.
fn sheet(m: &mut Mb, c: [Vec3; 4], belly: Vec3, holes: &[(usize, usize)], seams: Vec3, cloth: Vec3) {
    let n = 8;
    let p = |u: f32, v: f32| { let a = c[0].lerp(c[1], u); let b = c[3].lerp(c[2], u); a.lerp(b, v) + belly * ((u * PI).sin() * (v * PI).sin()) };
    for i in 0..n { for j in 0..n {
        if holes.contains(&(i, j)) { continue; }
        let (u, v, d) = (i as f32 / n as f32, j as f32 / n as f32, 1.0 / n as f32);
        m.set(WEAVE, if j % 4 == 3 { seams } else { cloth });
        let q = [p(u, v), p(u + d, v), p(u + d, v + d), p(u, v + d)];
        let o = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or_zero() * 0.006;
        if (q[1] - q[0]).length() < 0.002 || (q[3] - q[0]).length() < 0.002 { continue; }
        m.poly(&q.map(|x| x + o));
        let r = q.map(|x| x - o);
        m.poly(&[r[0], r[3], r[2], r[1]]);
    } }
}
const SKIFF: Form = Form { long: 1.75, beam: 0.68, keel: -0.24, rail: 0.46, sheer: 0.20, stern: 0.66, floor: 0.12 };
const CUTTER: Form = Form { long: 2.80, beam: 0.98, keel: -0.44, rail: 0.62, sheer: 0.34, stern: 0.72, floor: 0.19 };
const LAUNCH: Form = Form { long: 2.60, beam: 0.92, keel: -0.38, rail: 0.56, sheer: 0.30, stern: 0.84, floor: 0.17 };
const DRIFTER: Form = Form { long: 5.60, beam: 1.70, keel: -0.90, rail: 1.30, sheer: 0.80, stern: 0.70, floor: 0.80 };
const BARGE: Form = Form { long: 6.60, beam: 2.10, keel: -0.70, rail: 1.05, sheer: 0.95, stern: 0.62, floor: 0.62 };
const RAIDER: Form = Form { long: 4.60, beam: 1.30, keel: -0.50, rail: 0.82, sheer: 0.90, stern: 0.40, floor: 0.32 };
/// Where the cutter's sail hangs from its mast, and where the raider's lamp hangs.
pub const MAST: Vec3 = Vec3::new(0.0, 0.0, -0.75);
pub const LURE: Vec3 = Vec3::new(0.0, 4.35, -0.35);
pub const OAR: Vec3 = Vec3::new(0.70, 0.52, -0.38);

pub fn build(id: Id, m: &mut Mb) -> bool {
    let mut rng = Rng(id as u32 * 7919 + 13);
    match id {
        Id::BoatSkiff => {
            hull(m, &mut rng, SKIFF, PALE * 0.92, TEAL * 1.1, COPPER, 5, &[]);
            for (z, y) in [(0.34, 0.43), (1.24, 0.43), (-0.95, 0.40)] { bench(m, SKIFF, z, y); }
            m.set(COPPER, Vec3::ONE);
            for s in [-1.0f32, 1.0] { let c = vec3(s * OAR.x, 0.48, OAR.z); m.rod(c - Vec3::Y * 0.04, c + Vec3::Y * 0.05, 0.02); m.ring(c + Vec3::Y * 0.07, 0.045, 0.012, 10, Vec3::X); }
            lantern(m, vec3(0.0, 1.10, -1.60), 0.075, LAMP, 2.2);
            m.set(COPPER, Vec3::ONE);
            m.tube(&[vec3(0.0, 0.62, -1.72), vec3(0.0, 1.0, -1.78), vec3(0.0, 1.13, -1.70), vec3(0.0, 1.10, -1.60)], &[0.018], 6);
            m.set(ROPE, Vec3::ONE);
            for k in 0..3 { m.ring(vec3(0.0, 0.16 + 0.035 * k as f32, -1.15), 0.15 - 0.012 * k as f32, 0.02, 14, Vec3::Y); }
        }
        // An oar from its lock, reaching out along +x.
        Id::BoatOar => {
            m.set(TIMBER, PALE);
            m.tube(&[vec3(-0.50, 0.0, 0.0), vec3(-0.34, 0.0, 0.0), vec3(1.05, 0.0, 0.0)], &[0.018, 0.024, 0.020], 7);
            m.cube(vec3(1.28, 0.0, 0.0), vec3(0.28, 0.075, 0.012), 0.006);
            m.set(WEAVE, TEAL);
            m.rod(vec3(-0.07, 0.0, 0.0), vec3(0.07, 0.0, 0.0), 0.030);
        }
        Id::BoatCutter => {
            hull(m, &mut rng, CUTTER, WARM * 0.92, vec3(0.90, 0.42, 0.20), COPPER, 7, &[]);
            for z in [0.92, -1.55] { bench(m, CUTTER, z, 0.50); }
            // A short deck over the bow, then mast, stays and tiller.
            m.set(TIMBER, PALE * 0.9);
            for k in 0..5 { let t = -0.93 + 0.075 * k as f32; let w = CUTTER.wide_at(t, 0.62); m.cube(vec3(0.0, 0.64 + 0.16 * t * t, t * 2.8), vec3(w, 0.018, 0.098), 0.006); }
            m.set(TIMBER, WARM * 0.8);
            m.tube(&[MAST + Vec3::Y * 0.1, MAST + Vec3::Y * 2.4, MAST + Vec3::Y * 5.0], &[0.070, 0.058, 0.036], 9);
            m.set(ROPE, vec3(0.8, 0.72, 0.6));
            for p in [vec3(-0.94, 0.68, -0.35), vec3(0.94, 0.68, -0.35), vec3(0.0, 0.96, -2.80)] { m.rod(MAST + Vec3::Y * 4.75, p, 0.011); }
            m.set(COPPER, Vec3::ONE);
            m.ball(MAST + Vec3::Y * 5.04, Vec3::splat(0.06), 10);
            m.cube(vec3(0.0, 0.10, 2.86), vec3(0.022, 0.48, 0.16), 0.008);
            m.set(TIMBER, PALE);
            m.tube(&[vec3(0.0, 0.76, 2.80), vec3(0.0, 0.94, 2.35), vec3(0.0, 1.02, 1.98)], &[0.030, 0.026, 0.024], 7);
            // The jib is always set.
            sheet(m, [vec3(0.0, 1.0, -2.72), vec3(0.0, 1.02, -0.98), vec3(0.0, 4.2, -0.85), vec3(0.0, 4.2, -0.88)], vec3(0.16, 0.0, 0.0), &[], vec3(0.90, 0.42, 0.20), vec3(1.10, 1.02, 0.88));
            lantern(m, vec3(0.0, 1.50, 2.72), 0.08, LAMP, 2.2);
            m.set(COPPER, Vec3::ONE);
            m.tube(&[vec3(0.0, 0.82, 2.78), vec3(0.0, 1.46, 2.84), vec3(0.0, 1.55, 2.78), vec3(0.0, 1.50, 2.72)], &[0.016], 6);
        }
        // Boom, gaff and main sail; swings about the mast. The belly is towards +x.
        Id::BoatSail => {
            m.set(TIMBER, WARM * 0.85);
            m.rod(vec3(0.0, 2.04, 0.06), vec3(0.0, 2.32, 2.75), 0.034);
            m.rod(vec3(0.0, 3.55, 0.06), vec3(0.0, 4.95, 1.70), 0.028);
            sheet(m, [vec3(0.0, 2.12, 0.10), vec3(0.0, 2.39, 2.68), vec3(0.0, 4.86, 1.62), vec3(0.0, 3.62, 0.12)], vec3(0.42, 0.0, 0.0), &[], vec3(0.90, 0.42, 0.20), vec3(1.10, 1.02, 0.88));
            // A teal ray sewn in the middle.
            m.set(WEAVE, TEAL);
            for s in [0.50f32, 0.30] { let c = vec3(s, 3.3, 1.12); m.poly(&[c + vec3(0.0, 0.42, 0.0), c + vec3(-0.06, 0.0, -0.40), c + vec3(-0.02, -0.34, 0.0), c + vec3(-0.06, 0.0, 0.40)]); m.poly(&[c + vec3(-0.004, 0.42, 0.0), c + vec3(-0.064, 0.0, 0.40), c + vec3(-0.024, -0.34, 0.0), c + vec3(-0.064, 0.0, -0.40)]); }
        }
        Id::BoatLaunch => {
            hull(m, &mut rng, LAUNCH, vec3(0.92, 0.86, 0.78), vec3(0.72, 0.24, 0.14), COPPER, 6, &[]);
            for z in [0.60, -0.58, 1.46] { bench(m, LAUNCH, z, 0.48); }
            // A copper bow deck with a wind screen, and the ember boiler aft.
            m.set(COPPER, vec3(0.95, 0.96, 0.92));
            for k in 0..6 { let t = -0.95 + 0.08 * k as f32; let w = LAUNCH.wide_at(t, 0.56); m.cube(vec3(0.0, 0.58 + 0.20 * t * t, t * 2.6), vec3(w, 0.016, 0.104), 0.006); }
            for s in [-1.0f32, 1.0] { m.rod(vec3(s * 0.62, 0.62, -1.30), vec3(s * 0.46, 1.04, -1.05), 0.016); }
            m.rod(vec3(-0.46, 1.04, -1.05), vec3(0.46, 1.04, -1.05), 0.016);
            m.glow(vec3(0.40, 0.80, 0.80), 0.10);
            m.poly(&[vec3(-0.60, 0.66, -1.28), vec3(0.60, 0.66, -1.28), vec3(0.45, 1.02, -1.06), vec3(-0.45, 1.02, -1.06)]);
            m.set(COPPER, Vec3::ONE);
            m.at(mv(0.0, 0.18, 2.10), |m| {
                m.lathe(&[(0.30, 0.0), (0.33, 0.06), (0.30, 0.14), (0.30, 0.52), (0.24, 0.66), (0.11, 0.74), (0.10, 1.34), (0.15, 1.40), (0.13, 1.46), (0.08, 1.44)], 16, false, 0.0);
                for y in [0.22, 0.48] { m.ring(vec3(0.0, y, 0.0), 0.305, 0.016, 18, Vec3::Y); }
                m.set(IRON, vec3(0.7, 0.7, 0.72));
                m.cube(vec3(0.0, 0.30, -0.305), vec3(0.13, 0.10, 0.014), 0.006);
                m.glow(vec3(1.0, 0.36, 0.10), 2.6);
                for k in 0..4 { m.cube(vec3(-0.075 + 0.05 * k as f32, 0.30, -0.322), vec3(0.013, 0.072, 0.006), 0.002); }
            });
            // The wheel on its column.
            m.set(COPPER, Vec3::ONE);
            m.rod(vec3(0.0, 0.17, 0.02), vec3(0.0, 0.92, 0.0), 0.030);
            m.at(mv(0.0, 0.96, 0.04) * rx(1.15), |m| { m.ring(Vec3::ZERO, 0.19, 0.017, 20, Vec3::Y); for k in 0..5 { let a = TAU * k as f32 / 5.0; m.rod(Vec3::ZERO, vec3(a.cos() * 0.24, 0.0, a.sin() * 0.24), 0.011); } });
            lantern(m, vec3(0.0, 1.34, -2.25), 0.08, LAMP, 2.4);
            m.set(COPPER, Vec3::ONE);
            m.tube(&[vec3(0.0, 0.80, -2.38), vec3(0.0, 1.30, -2.42), vec3(0.0, 1.40, -2.34), vec3(0.0, 1.34, -2.25)], &[0.017], 6);
        }
        // A copper cage round a bubble of glass, on two floats, with a screw behind.
        Id::BoatPod => {
            m.set(COPPER, Vec3::ONE);
            m.lathe(&[(0.0, -0.72), (0.34, -0.70), (0.70, -0.52), (0.90, -0.24), (0.96, 0.02), (0.97, 0.09), (0.94, 0.12)], 26, false, 0.0);
            m.set(TIMBER, WARM * 0.75);
            m.lathe(&[(0.90, 0.12), (0.0, 0.121)], 20, false, 0.0);
            m.set(COPPER, vec3(0.90, 0.95, 0.92));
            for k in 0..6 { let a = TAU * k as f32 / 6.0; m.tube(&(0..=8).map(|j| { let e = j as f32 / 8.0 * 1.36; vec3(a.cos() * 0.96 * e.cos(), 0.10 + 1.42 * e.sin(), a.sin() * 0.96 * e.cos()) }).collect::<Vec<_>>(), &[0.022], 6); }
            m.ring(vec3(0.0, 0.10, 0.0), 0.96, 0.036, 30, Vec3::Y);
            m.ring(vec3(0.0, 0.92, 0.0), 0.79, 0.018, 26, Vec3::Y);
            m.at(mv(0.0, 1.44, 0.0), |m| m.lathe(&[(0.26, 0.0), (0.27, 0.06), (0.20, 0.11), (0.05, 0.13), (0.05, 0.20), (0.0, 0.21)], 14, false, 0.0));
            // Floats, struts, tail and screw guard.
            for s in [-1.0f32, 1.0] {
                m.set(CERAMIC, vec3(0.95, 0.52, 0.26));
                m.tube(&[vec3(s * 1.02, -0.30, -1.10), vec3(s * 1.05, -0.30, -0.86), vec3(s * 1.05, -0.30, 0.86), vec3(s * 1.02, -0.30, 1.14)], &[0.04, 0.17, 0.17, 0.05], 12);
                m.set(COPPER, Vec3::ONE);
                for z in [-0.6, 0.6] { m.ring(vec3(s * 1.05, -0.30, z), 0.176, 0.016, 14, Vec3::Z); }
                m.glow(vec3(0.70, 1.0, 0.95), 2.4);
                m.ball(vec3(s * 0.52, -0.34, -0.86), Vec3::splat(0.10), 12);
                m.set(COPPER, Vec3::ONE);
                m.ring(vec3(s * 0.52, -0.34, -0.90), 0.115, 0.022, 14, vec3(0.0, 0.0, 1.0));
            }
            m.tube(&[vec3(0.0, -0.18, 0.86), vec3(0.0, -0.10, 1.30)], &[0.16, 0.06], 10);
            m.ring(vec3(0.0, -0.10, 1.36), 0.34, 0.028, 22, Vec3::Z);
            for a in [0.0f32, PI * 0.5] { let d = vec3(a.cos(), a.sin(), 0.0) * 0.34; m.rod(vec3(0.0, -0.10, 1.34) - d, vec3(0.0, -0.10, 1.34) + d, 0.012); }
            // Two stools and a pair of levers.
            m.set(HIDE, vec3(0.9, 0.55, 0.38));
            for z in [0.04, 0.70] { m.at(mv(0.0, 0.12, z), |m| m.lathe(&[(0.10, 0.0), (0.05, 0.06), (0.05, 0.34), (0.19, 0.40), (0.20, 0.45), (0.0, 0.47)], 12, false, 0.0)); }
            m.set(IRON, Vec3::ONE);
            for s in [-1.0f32, 1.0] { m.rod(vec3(s * 0.24, 0.12, -0.60), vec3(s * 0.24, 0.78, -0.50), 0.016); }
        }
        Id::BoatScrew => { m.set(COPPER, Vec3::ONE); m.ball(Vec3::ZERO, vec3(0.05, 0.05, 0.07), 8); for k in 0..4 { m.at(rz(TAU * k as f32 / 4.0) * mv(0.16, 0.0, 0.0) * rx(0.6), |m| m.cube(Vec3::ZERO, vec3(0.13, 0.055, 0.008), 0.003)); } }
        // The bubble itself: thin panes that only catch the light.
        Id::BoatGlass => {
            m.glow(vec3(0.55, 0.95, 0.95), 0.10);
            for k in 0..24 { for j in 0..7 {
                let p = |k: usize, j: usize| { let (a, e) = (TAU * k as f32 / 24.0, 1.36 * j as f32 / 7.0); vec3(a.cos() * 0.95 * e.cos(), 0.10 + 1.40 * e.sin(), a.sin() * 0.95 * e.cos()) };
                m.poly(&[p(k, j), p(k, j + 1), p(k + 1, j + 1), p(k + 1, j)]);
            } }
        }
        Id::ShipDrifter => {
            hull(m, &mut rng, DRIFTER, vec3(0.62, 0.60, 0.56), vec3(0.36, 0.50, 0.50), TIMBER, 8, &[(4, 11), (5, 11), (5, 12), (6, 5)]);
            // A cabin with a hatch, a broken mast and a torn sail over the side.
            m.set(TIMBER, vec3(0.60, 0.55, 0.50));
            m.cube(vec3(0.0, 1.32, 2.6), vec3(1.05, 0.54, 1.25), 0.03);
            for k in 0..7 { m.set(TIMBER, vec3(0.50, 0.52, 0.52) * (0.85 + 0.25 * rng.f())); m.cube(vec3(0.0, 1.90 + 0.05 * (k % 2) as f32, 1.42 + 0.39 * k as f32), vec3(1.18, 0.030, 0.20), 0.008); }
            m.set(TIMBER, vec3(0.42, 0.36, 0.32));
            m.cube(vec3(0.0, 1.30, 1.335), vec3(0.36, 0.48, 0.02), 0.008);
            m.set(IRON, vec3(0.8, 0.6, 0.5));
            m.ring(vec3(0.22, 1.32, 1.30), 0.055, 0.012, 12, Vec3::Z);
            for s in [-1.0f32, 1.0] { m.set(COPPER, vec3(0.6, 0.9, 0.85)); m.ring(vec3(s * 1.06, 1.40, 2.6), 0.20, 0.03, 16, Vec3::X); m.set(GLASS, vec3(0.03, 0.05, 0.06)); m.ball(vec3(s * 1.04, 1.40, 2.6), vec3(0.03, 0.18, 0.18), 12); }
            m.set(TIMBER, vec3(0.56, 0.50, 0.44));
            m.tube(&[vec3(0.0, 0.6, -0.9), vec3(0.05, 2.6, -0.95), vec3(0.10, 3.5, -1.0)], &[0.13, 0.12, 0.10], 9);
            m.at(mv(0.12, 3.4, -1.0) * rz(-2.05) * rx(0.25), |m| m.tube(&[Vec3::ZERO, vec3(0.0, 3.6, 0.0)], &[0.10, 0.05], 8));
            m.set(TIMBER, vec3(0.9, 0.8, 0.62));
            for k in 0..5 { let a = TAU * k as f32 / 5.0; m.rod(vec3(0.10 + a.cos() * 0.05, 3.45, -1.0 + a.sin() * 0.05), vec3(0.11 + a.cos() * 0.06, 3.66 + 0.10 * rng.f(), -1.0 + a.sin() * 0.06), 0.018); }
            sheet(m, [vec3(0.35, 3.15, -1.0), vec3(2.45, 2.0, -0.2), vec3(2.35, 0.15, 0.9), vec3(0.95, 1.2, 0.7)], vec3(0.12, -0.35, 0.1), &[(2, 5), (3, 5), (3, 6), (6, 7), (5, 7), (7, 2), (1, 7), (6, 3)], vec3(0.42, 0.50, 0.50), vec3(0.72, 0.72, 0.66));
            m.set(MOSS, vec3(0.8, 1.1, 0.8));
            for k in 0..26 { let t = -0.8 + 1.7 * rng.f(); let s = if k % 2 == 0 { -1.0 } else { 1.0 }; let p = DRIFTER.at(t, 0.52 + 0.14 * rng.f(), s, -0.01); m.ball(p, vec3(0.05, 0.05 + 0.12 * rng.f(), 0.10 + 0.20 * rng.f()), 6); }
            m.set(ROPE, vec3(0.6, 0.6, 0.5));
            m.tube(&[vec3(-1.6, 1.36, -0.6), vec3(-1.76, 0.7, -0.4), vec3(-1.68, -0.4, -0.5)], &[0.022], 5);
            m.set(TIMBER, vec3(0.62, 0.55, 0.46));
            for (x, z, a) in [(-0.7, -2.6, 0.3f32), (0.5, -3.2, 0.9), (-0.5, 0.6, 0.1)] { m.at(mv(x, 1.06, z) * ry(a), |m| { m.cube(Vec3::ZERO, vec3(0.30, 0.25, 0.26), 0.02); }); }
        }
        Id::ShipBarge => {
            hull(m, &mut rng, BARGE, vec3(1.08, 0.92, 0.72), vec3(0.90, 0.60, 0.22), COPPER, 7, &[]);
            // A long awning on carved posts, hung with lamps.
            let post = |z: f32| 2.75 + 0.20 * (z * 0.45).cos();
            for k in 0..5 { let z = -3.4 + 1.75 * k as f32; for s in [-1.0f32, 1.0] {
                let x = s * (BARGE.wide_at(z / 6.6, 1.0) - 0.14);
                m.set(TIMBER, WARM * 0.8);
                m.tube(&[vec3(x, 0.6, z), vec3(x, 1.5, z), vec3(x, post(z), z)], &[0.055, 0.045, 0.04], 8);
                m.set(COPPER, Vec3::ONE);
                m.ball(vec3(x, post(z) + 0.05, z), Vec3::splat(0.07), 10);
                if k < 4 { lantern(m, vec3(x, 2.36, z + 0.88), 0.11, if (k + (s > 0.0) as usize) % 2 == 0 { LAMP } else { vec3(1.0, 0.78, 0.40) }, 2.8); m.set(ROPE, Vec3::ONE); let x2 = s * (BARGE.wide_at((z + 1.75) / 6.6, 1.0) - 0.14); m.tube(&[vec3(x, post(z), z), vec3((x + x2) * 0.5, 2.34, z + 0.88), vec3(x2, post(z + 1.75), z + 1.75)], &[0.014], 5); }
            } }
            for k in 0..4 { let (z0, z1) = (-3.4 + 1.75 * k as f32, -1.65 + 1.75 * k as f32); let x = |z: f32| BARGE.wide_at(z / 6.6, 1.0) - 0.10; for s in [-1.0f32, 1.0] {
                sheet(m, [vec3(s * x(z0), post(z0), z0), vec3(s * x(z1), post(z1), z1), vec3(0.0, post(z1) + 0.72, z1), vec3(0.0, post(z0) + 0.72, z0)], vec3(0.0, -0.10, 0.0), &[], vec3(0.80, 0.34, 0.14), if k % 2 == 0 { vec3(1.12, 0.78, 0.34) } else { vec3(1.05, 0.98, 0.86) });
            } }
            m.set(TIMBER, WARM * 0.8);
            m.rod(vec3(0.0, post(-3.4) + 0.70, -3.5), vec3(0.0, post(3.6) + 0.70, 3.7), 0.045);
            // The honest lamp, high over the bow, on a curled stem.
            m.set(TIMBER, WARM * 0.9);
            m.tube(&[vec3(0.0, 1.9, -6.55), vec3(0.0, 3.1, -6.95), vec3(0.0, 4.2, -6.70), vec3(0.0, 4.6, -6.0), vec3(0.0, 4.35, -5.55)], &[0.12, 0.10, 0.08, 0.06, 0.04], 9);
            lantern(m, vec3(0.0, 4.35, -5.55), 0.24, vec3(1.0, 0.74, 0.36), 3.6);
            m.tube(&[vec3(0.0, 1.4, 6.5), vec3(0.0, 2.6, 6.9), vec3(0.0, 3.3, 6.5), vec3(0.0, 3.3, 6.1)], &[0.11, 0.09, 0.06, 0.03], 9);
            // Bundles, jars and a hearth amidships.
            for (x, z, r) in [(-1.0, -2.2f32, 0.30), (-1.1, -1.5, 0.26), (1.1, 1.8, 0.34), (0.9, 2.5, 0.25), (-1.0, 3.0, 0.32)] { m.set(CERAMIC, [vec3(0.92, 0.46, 0.24), TEAL * 1.1, vec3(1.0, 0.92, 0.8)][(z.abs() * 3.0) as usize % 3]); m.at(mv(x, 0.62, z), |m| m.lathe(&[(r * 0.6, 0.0), (r, r * 0.8), (r * 0.9, r * 1.5), (r * 0.45, r * 1.95), (r * 0.55, r * 2.2), (0.0, r * 2.1)], 12, false, 0.0)); }
            for (x, z, a) in [(1.0, -2.6f32, 0.2f32), (1.1, -1.7, 1.0), (-1.1, 1.2, 0.5)] { m.set(WEAVE, [vec3(0.92, 0.5, 0.25), TEAL, vec3(1.0, 0.9, 0.7)][(z.abs() * 7.0) as usize % 3]); m.at(mv(x, 0.86, z) * ry(a), |m| m.cube(Vec3::ZERO, vec3(0.34, 0.24, 0.28), 0.09)); }
            m.set(ROCK, Vec3::ONE);
            m.at(mv(0.0, 0.62, 0.2), |m| m.lathe(&[(0.42, 0.0), (0.46, 0.22), (0.36, 0.30), (0.30, 0.18), (0.0, 0.17)], 12, true, 0.0));
            m.glow(vec3(1.0, 0.42, 0.12), 2.6);
            m.ball(vec3(0.0, 0.84, 0.2), vec3(0.24, 0.08, 0.24), 10);
            // Long sweeps over the stern.
            m.set(TIMBER, WARM * 0.8);
            m.tube(&[vec3(0.6, 1.9, 5.0), vec3(1.4, 0.5, 7.6), vec3(1.6, 0.1, 8.4)], &[0.045, 0.04, 0.07], 7);
        }
        // Folded figures in hoods, seated in two rows. No faces show.
        Id::ShipSingers => for (n, (x, z)) in [(-1.25f32, -0.6f32), (-1.3, 0.3), (1.3, -0.7), (1.35, 0.4), (1.2, -3.0), (-0.5, 4.0)].into_iter().enumerate() {
            let col = [vec3(0.92, 0.50, 0.24), vec3(0.34, 0.60, 0.60), vec3(0.95, 0.84, 0.62), vec3(0.62, 0.30, 0.22)][n % 4];
            m.at(mv(x, 0.62, z) * ry(if x > 0.0 { 0.5 * PI } else { -0.5 * PI }), |m| {
                m.set(WEAVE, col);
                m.lathe(&[(0.36, 0.0), (0.38, 0.10), (0.30, 0.36), (0.22, 0.66), (0.20, 0.78), (0.10, 0.84)], 12, false, 0.0);
                m.ball(vec3(0.0, 0.95, 0.0), vec3(0.155, 0.185, 0.17), 14);
                m.set(HIDE, vec3(0.05, 0.05, 0.06));
                m.ball(vec3(0.0, 0.94, 0.075), vec3(0.105, 0.125, 0.115), 12);
                m.set(WEAVE, col * 0.8);
                for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.20, 0.70, 0.02), vec3(s * 0.24, 0.48, 0.22), vec3(s * 0.05, 0.46, 0.34)], &[0.07, 0.06, 0.045], 8); }
            });
        },
        Id::ShipRaider => {
            hull(m, &mut rng, RAIDER, vec3(0.24, 0.22, 0.24), vec3(0.46, 0.12, 0.10), IRON, 7, &[]);
            for z in [-1.8, 0.4, 1.6, 2.7] { bench(m, RAIDER, z, 0.62); }
            // A ram, shields of scrap, and the pole that carries the false lamp.
            m.set(IRON, vec3(0.55, 0.50, 0.50));
            m.tube(&[vec3(0.0, 0.30, -4.4), vec3(0.0, 0.18, -5.2), vec3(0.0, 0.34, -5.9)], &[0.16, 0.12, 0.01], 9);
            for k in 0..5 { for s in [-1.0f32, 1.0] { let t = -0.45 + 0.27 * k as f32; let p = RAIDER.at(t, 0.92, s, -0.05); m.set(if k % 2 == 0 { IRON } else { COPPER }, [vec3(0.55, 0.42, 0.38), vec3(0.42, 0.62, 0.58), vec3(0.60, 0.20, 0.14)][(k + (s > 0.0) as usize) % 3]); m.at(Mat4::from_translation(p) * rz(-s * PI * 0.5), |m| m.lathe(&[(0.34, 0.0), (0.34, 0.03), (0.10, 0.09), (0.0, 0.12)], [7, 9, 6][k % 3], true, 0.3 * k as f32)); } }
            m.set(TIMBER, vec3(0.30, 0.25, 0.24));
            m.tube(&[vec3(0.0, 0.3, 0.6), vec3(0.0, 2.6, 0.55), vec3(0.0, 4.5, 0.35), vec3(0.0, 4.9, -0.05), LURE + Vec3::Y * 0.1], &[0.09, 0.075, 0.06, 0.045, 0.03], 9);
            m.set(ROPE, vec3(0.5, 0.45, 0.4));
            for p in [vec3(-1.2, 0.9, 1.4), vec3(1.2, 0.9, 1.4)] { m.rod(vec3(0.0, 4.3, 0.38), p, 0.012); }
            sheet(m, [vec3(-0.85, 3.4, 0.62), vec3(0.85, 3.4, 0.62), vec3(0.75, 1.5, 0.75), vec3(-0.75, 1.5, 0.75)], vec3(0.0, 0.0, -0.25), &[(0, 7), (3, 7), (6, 7), (7, 6), (5, 3)], vec3(0.45, 0.12, 0.10), vec3(0.26, 0.22, 0.24));
            for (n, (x, z)) in [(-0.45f32, -1.5f32), (0.45, 0.65), (-0.4, 1.9), (0.0, 3.0)].into_iter().enumerate() { m.at(mv(x, 0.62, z) * ry(PI), |m| {
                m.set(WEAVE, [vec3(0.30, 0.24, 0.26), vec3(0.42, 0.14, 0.12)][n % 2]);
                m.lathe(&[(0.28, 0.0), (0.30, 0.12), (0.24, 0.40), (0.24, 0.62), (0.10, 0.74)], 11, false, 0.0);
                m.set(IRON, vec3(0.6, 0.5, 0.46));
                m.ball(vec3(0.0, 0.88, 0.0), vec3(0.15, 0.18, 0.16), 12);
                m.glow(vec3(1.0, 0.30, 0.10), 1.6);
                m.cube(vec3(0.0, 0.90, 0.155), vec3(0.075, 0.014, 0.012), 0.004);
            }); }
        }
        Id::ShipLure => { m.at(mv(0.0, 0.0, 0.0), |m| lantern(m, Vec3::ZERO, 0.24, vec3(1.0, 0.66, 0.30), 4.0)); }

        // ---- pieces ----
        // Two davits with a winch between them, a coil, and a board with a boat cut into it.
        Id::Slipway => {
            for s in [-1.0f32, 1.0] {
                m.set(TIMBER, WARM * 0.86);
                m.tube(&[vec3(s * 0.56, 0.0, 0.16), vec3(s * 0.56, 0.95, 0.14), vec3(s * 0.56, 1.36, -0.02), vec3(s * 0.56, 1.42, -0.34)], &[0.062, 0.055, 0.048, 0.034], 9);
                m.set(COPPER, Vec3::ONE);
                m.at(mv(s * 0.56, 0.0, 0.16), |m| m.lathe(&[(0.13, 0.0), (0.13, 0.05), (0.08, 0.09), (0.07, 0.16)], 10, false, 0.0));
                m.ring(vec3(s * 0.56, 1.33, -0.35), 0.06, 0.016, 12, Vec3::X);
                m.set(ROPE, Vec3::ONE);
                m.tube(&[vec3(s * 0.56, 1.28, -0.35), vec3(s * 0.56, 0.72, -0.36)], &[0.013], 5);
                m.set(IRON, Vec3::ONE);
                m.tube(&[vec3(s * 0.56, 0.72, -0.36), vec3(s * 0.56, 0.62, -0.36), vec3(s * 0.56, 0.57, -0.31), vec3(s * 0.56, 0.61, -0.27)], &[0.013], 6);
            }
            m.set(TIMBER, PALE * 0.9);
            m.rod(vec3(-0.54, 0.62, 0.16), vec3(0.54, 0.62, 0.16), 0.034);
            m.set(ROPE, vec3(1.0, 0.92, 0.8));
            for k in 0..9 { m.ring(vec3(-0.20 + 0.05 * k as f32, 0.62, 0.16), 0.075, 0.026, 12, Vec3::X); }
            m.set(COPPER, Vec3::ONE);
            m.at(mv(0.66, 0.62, 0.16) * ry(PI * 0.5), |m| { m.ring(Vec3::ZERO, 0.16, 0.017, 18, Vec3::Z); for k in 0..4 { let a = TAU * k as f32 / 4.0; m.rod(Vec3::ZERO, vec3(a.cos() * 0.21, a.sin() * 0.21, 0.0), 0.012); } });
            m.set(TIMBER, TEAL * 0.9);
            m.cube(vec3(0.0, 1.13, 0.10), vec3(0.44, 0.15, 0.022), 0.01);
            m.glow(vec3(1.0, 0.72, 0.36), 1.0);
            m.tube(&[vec3(-0.22, 1.11, 0.128), vec3(-0.13, 1.05, 0.128), vec3(0.13, 1.05, 0.128), vec3(0.22, 1.11, 0.128), vec3(-0.22, 1.11, 0.128)], &[0.011], 5);
            m.tube(&[vec3(0.0, 1.12, 0.128), vec3(0.0, 1.22, 0.128), vec3(0.12, 1.13, 0.128)], &[0.010], 5);
        }
        // A carved ray that looks out over the water, on a curved stem.
        Id::Prow => {
            m.set(TIMBER, WARM * 0.86);
            m.tube(&[vec3(0.0, 0.0, 0.34), vec3(0.0, 0.55, 0.16), vec3(0.0, 1.05, -0.14), vec3(0.0, 1.38, -0.42)], &[0.15, 0.125, 0.10, 0.08], 10);
            m.cube(vec3(0.0, 0.05, 0.26), vec3(0.24, 0.05, 0.22), 0.02);
            for s in [-1.0f32, 1.0] {
                m.tube(&[vec3(s * 0.18, 0.06, 0.24), vec3(s * 0.12, 0.42, 0.18), vec3(0.0, 0.72, 0.06)], &[0.045, 0.04, 0.02], 7);
                // Wings swept back.
                m.set(COPPER, vec3(0.90, 1.0, 0.96));
                for k in 0..5 { let a = 0.35 + 0.22 * k as f32; let l = 0.66 - 0.07 * k as f32; let c = vec3(s * 0.05, 1.32 - 0.10 * k as f32, -0.34 + 0.07 * k as f32); m.at(Mat4::from_translation(c) * ry(-s * 0.45) * rz(s * a), |m| m.cube(vec3(s * l * 0.5, 0.0, 0.0), vec3(l * 0.5, 0.05, 0.016), 0.008)); }
                m.glow(vec3(1.0, 0.66, 0.28), 2.0);
                m.ball(vec3(s * 0.085, 1.55, -0.56), Vec3::splat(0.026), 8);
                m.set(TIMBER, WARM * 0.86);
            }
            m.ball(vec3(0.0, 1.50, -0.50), vec3(0.13, 0.15, 0.20), 14);
            m.set(COPPER, Vec3::ONE);
            for s in [-1.0f32, 1.0] { m.tube(&[vec3(s * 0.05, 1.58, -0.44), vec3(s * 0.10, 1.76, -0.34), vec3(s * 0.08, 1.90, -0.16)], &[0.030, 0.022, 0.006], 7); }
        }
        // Three lamps on a crooked post, as ships carry astern.
        Id::SternLamp => {
            m.set(COPPER, Vec3::ONE);
            m.lathe(&[(0.19, 0.0), (0.19, 0.05), (0.09, 0.12), (0.055, 0.26), (0.045, 1.70), (0.07, 1.74), (0.05, 1.80)], 12, false, 0.0);
            m.ring(vec3(0.0, 1.10, 0.0), 0.06, 0.018, 12, Vec3::Y);
            for k in 0..3 { let a = TAU * k as f32 / 3.0; let (c, s) = (a.cos(), a.sin()); m.set(COPPER, Vec3::ONE); m.tube(&[vec3(0.0, 1.70, 0.0), vec3(c * 0.13, 1.86, s * 0.13), vec3(c * 0.25, 1.88, s * 0.25), vec3(c * 0.27, 1.80, s * 0.27)], &[0.020, 0.018, 0.015, 0.012], 6); lantern(m, vec3(c * 0.27, 1.80, s * 0.27), 0.085, LAMP, 2.2); }
            m.set(COPPER, Vec3::ONE);
            m.rod(vec3(0.0, 1.78, 0.0), vec3(0.0, 2.02, 0.0), 0.022);
            m.glow(LAMP, 2.6);
            m.ball(vec3(0.0, 2.15, 0.0), vec3(0.115, 0.135, 0.115), 14);
            m.set(COPPER, Vec3::ONE);
            for k in 0..4 { let a = TAU * k as f32 / 4.0; m.tube(&(0..=6).map(|j| { let e = -1.4 + 2.8 * j as f32 / 6.0; vec3(a.cos() * 0.125 * e.cos(), 2.15 + 0.15 * e.sin(), a.sin() * 0.125 * e.cos()) }).collect::<Vec<_>>(), &[0.009], 5); }
            m.at(mv(0.0, 2.29, 0.0), |m| m.lathe(&[(0.06, 0.0), (0.03, 0.05), (0.03, 0.12), (0.0, 0.18)], 10, false, 0.0));
        }
        _ => return false,
    }
    true
}
