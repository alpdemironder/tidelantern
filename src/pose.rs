//! How a body moves. Every limb is placed by where its hand or foot has to be: planted feet stay put, hands stay on what they hold.
use crate::util::*;
use glam::*;
use std::f32::consts::{PI, TAU};

pub const BONES: usize = 17;
/// Pelvis, chest, head, then thigh, shin, foot, upper arm, forearm, hand, fingers. The right side (x < 0) comes first.
pub const PELVIS: usize = 0;
pub const CHEST: usize = 1;
pub const HEAD: usize = 2;
const LEG: [usize; 2] = [3, 6];
const ARM: [usize; 2] = [9, 13];
/// Where the joints lie in the resting body, for the side with x > 0.
#[derive(Clone, Copy, Debug)]
pub struct Joints { pub shoulder: Vec3, pub elbow: Vec3, pub wrist: Vec3, pub hip: Vec3, pub knee: Vec3, pub ankle: Vec3 }
/// Eased motion, carried from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moves {
    /// Ground speed; negative when stepping backwards.
    pub run: f32,
    /// Fraction of a stride, two steps each.
    pub phase: f32,
    /// How far the hips turn towards the way the body goes.
    pub side: f32,
    pub air: f32,
    pub rise: f32,
    pub land: f32,
    pub swim: f32,
    pub stroke: f32,
    pub go: f32,
    pub tilt: f32,
    pub lean: f32,
    pub turn: f32,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Hold { #[default] Nothing, Tether, Lance, Glaive, Caster, Cutter, Mallet, Wheel, Sled, Pick, Drill }
/// What the hands are doing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Task { pub hold: Hold, pub punch: f32, pub back: f32, pub pitch: f32, pub t: f32,
    /// 1 when seated: hips low, feet ahead.
    pub sit: f32 }
pub struct Pose { pub bones: [Mat4; BONES], pub tool: Mat4 }

fn stance(v: f32) -> (f32, f32, f32) { let r = smooth(1.8, 3.6, v); (r, l(0.62, l(0.38, 0.31, smooth(4.0, 6.2, v)), r), l(0.28 + 0.24 * v, 0.96, r)) }
fn l(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn rx(a: f32) -> Quat { Quat::from_rotation_x(a) }
fn ry(a: f32) -> Quat { Quat::from_rotation_y(a) }
fn rz(a: f32) -> Quat { Quat::from_rotation_z(a) }

/// How much lower a seated body has its hips.
pub const SIT: f32 = 0.45;
impl Moves {
    /// `vel` is in the body's own frame: x to its left, z ahead.
    pub fn step(&mut self, dt: f32, vel: Vec3, grounded: bool, swimming: bool, turn: f32, pitch: f32) {
        let ease = |a: &mut f32, b: f32, k: f32| *a += (b - *a) * (1.0 - (-dt * k).exp());
        let flat = vec2(vel.x, vel.z);
        let v = flat.length();
        // Walking backwards runs the stride in reverse; sidesteps turn the hips.
        let (mut want, mut way) = (0.0, 1.0);
        if v > 0.3 { let a = flat.x.atan2(flat.y); if a.abs() > 1.75 { way = -1.0; want = a - PI * a.signum(); } else { want = a; } }
        ease(&mut self.side, want.clamp(-1.1, 1.1), 9.0);
        let was = self.run;
        ease(&mut self.run, if grounded { v * way } else { was * 0.9 }, 12.0);
        ease(&mut self.lean, ((self.run - was) / dt.max(1e-3) * 0.02).clamp(-0.16, 0.16), 8.0);
        ease(&mut self.turn, (turn * 0.06).clamp(-0.14, 0.14), 8.0);
        let (_, duty, len) = stance(self.run.abs());
        self.phase = (self.phase + self.run * duty / len * dt).rem_euclid(1.0);
        if grounded && self.air > 0.5 && self.rise < -2.0 { self.land = (-self.rise / 6.0).min(1.0); }
        self.land *= (-dt * 6.0).exp();
        self.rise = if grounded || swimming { 0.0 } else { vel.y };
        ease(&mut self.air, (!grounded && !swimming) as i32 as f32, if grounded { 18.0 } else { 9.0 });
        ease(&mut self.swim, swimming as i32 as f32, 5.0);
        let s = vel.length();
        ease(&mut self.go, smooth(0.4, 1.8, s), 4.0);
        ease(&mut self.tilt, if swimming { pitch } else { 0.0 }, 5.0);
        self.stroke = (self.stroke + dt * l(0.55, 0.52 + 0.10 * s, self.go)).rem_euclid(1.0);
    }
}

/// Bends a two-boned limb so that its end meets `to`. `knee` picks which way the middle joint folds.
fn reach(rest: [Vec3; 3], root: Vec3, to: Vec3, pole: Vec3, knee: bool) -> ([Mat4; 2], Vec3) {
    let (a, b) = (rest[0].distance(rest[1]), rest[1].distance(rest[2]));
    let d = to - root;
    let len = d.length().clamp((a - b).abs() + 0.06, (a + b) * 0.996);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let x = (a * a - b * b + len * len) / (2.0 * len);
    let h = (a * a - x * x).max(0.0).sqrt();
    let perp = (pole - dir * pole.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let mid = root + dir * x + perp * h;
    let end = root + dir * len;
    let hinge = if knee { perp.cross(dir) } else { dir.cross(perp) };
    let turn = |r0: Vec3, r1: Vec3, p0: Vec3, p1: Vec3| {
        let basis = |d: Vec3, h: Vec3| { let h = (h - d * h.dot(d)).normalize(); Mat3::from_cols(h, d, h.cross(d)) };
        let m = basis((p1 - p0).normalize(), hinge) * basis((r1 - r0).normalize(), Vec3::X).transpose();
        Mat4::from_translation(p0) * Mat4::from_mat3(m) * Mat4::from_translation(-r0)
    };
    ([turn(rest[0], rest[1], root, mid), turn(rest[1], rest[2], mid, end)], end)
}
fn about(c: Vec3, q: Quat) -> Mat4 { Mat4::from_translation(c) * Mat4::from_quat(q) * Mat4::from_translation(-c) }
/// Smooth path through timed points that closes on itself.
fn path(keys: &[(f32, Vec3)], u: f32) -> Vec3 {
    let n = keys.len();
    let k = (0..n).rev().find(|k| keys[*k].0 <= u).unwrap_or(n - 1);
    let (a, b) = (keys[k], keys[(k + 1) % n]);
    let span = (b.0 - a.0).rem_euclid(1.0);
    let f = (u - a.0).rem_euclid(1.0) / span.max(1e-3);
    a.1.lerp(b.1, f * f * (3.0 - 2.0 * f))
}
/// Offset of one foot from where it rests, and its pitch, at `c` of its own stride.
fn step_of(c: f32, v: f32) -> (Vec3, f32) {
    let (r, duty, len) = stance(v);
    let (strike, off) = (l(-0.34, -0.10, r), l(0.62, 0.95, r));
    let (front, back) = (len * l(0.5, 0.42, r), -len * l(0.5, 0.58, r));
    if c < duty {
        let f = c / duty;
        let a = strike * smooth(0.22, 0.0, f) + off * smooth(0.52, 1.0, f).powf(1.4);
        // Rolls over the heel, then the ball of the foot.
        let pivot = if a > 0.0 { vec3(0.0, -0.10, 0.126) } else { vec3(0.0, -0.10, -0.034) };
        (vec3(0.0, 0.0, l(front, back, f)) + pivot - rx(a) * pivot, a)
    } else {
        let u = (c - duty) / (1.0 - duty);
        let e = u * u * (3.0 - 2.0 * u);
        let a = l(off, strike, smooth(0.0, 0.85, u)) + r * 0.55 * (u * PI).sin() * (1.0 - u);
        let pivot = if a > 0.0 { vec3(0.0, -0.10, 0.126) } else { vec3(0.0, -0.10, -0.034) };
        let lift = l(0.055, 0.30, r) * (PI * u.powf(0.75)).sin().max(0.0);
        (vec3(0.0, lift, l(back, front + 0.04 * (u * PI).sin(), e)) + (pivot - rx(a) * pivot) * (1.0 - 0.5 * (u * PI).sin()), a)
    }
}

pub fn pose(j: &Joints, m: &Moves, k: &Task) -> Pose {
    let side = |p: Vec3, n: usize| if n == 0 { vec3(-p.x, p.y, p.z) } else { p };
    let v = m.run.abs();
    let (r, duty, _) = stance(v);
    let moving = smooth(0.08, 0.7, v) * (1.0 - m.swim);
    let ground = (1.0 - m.air) * (1.0 - m.swim);
    let still = (1.0 - moving) * ground;
    let c = m.phase;
    let beat = (c * TAU).cos();
    // ---- trunk ----
    let shift = (k.t * 0.42).sin() * still;
    let bob = l(0.020 * (2.0 * TAU * (c - 0.31)).cos(), 0.040 * (2.0 * TAU * (c - (duty + 0.5) * 0.5)).cos(), r) * moving * ground;
    let drop = 0.012 + l(0.030, 0.075, r) * moving + 0.20 * m.land + 0.05 * m.air;
    let lean = (l(0.03, 0.15, r) + 0.12 * smooth(4.0, 6.2, v)) * moving * m.run.signum() + m.lean + 0.30 * m.land + 0.06 * m.air;
    let mut hips = vec3(shift * 0.022 + m.turn * 0.1, 0.93 - drop + bob, 0.0);
    let mut hipq = ry(m.side * ground) * rx(lean * 0.45) * ry(-0.13 * beat * moving) * rz(shift * -0.030 + 0.045 * (c * TAU).sin() * moving);
    let breath = (k.t * 1.5).sin();
    let mut spine = ry(-m.side * 0.75 * ground) * rx(lean * 0.55 - k.pitch * 0.22 * (1.0 - m.swim) + 0.012 * breath) * ry((0.13 + 0.17) * beat * moving) * rz(shift * 0.045 - 0.05 * (c * TAU).sin() * moving + m.turn);
    // A strike turns the shoulders into it.
    let into = match k.hold { Hold::Glaive => 0.9 * k.punch, Hold::Lance => 0.35 * k.punch - 0.35 * k.back, Hold::Mallet | Hold::Cutter | Hold::Pick => 0.25 * k.punch, Hold::Tether => -0.40 * k.back, _ => 0.0 };
    spine = ry(into) * spine;
    let glance = ((k.t * 0.23).sin() * 0.30 + (k.t * 0.61).sin().powi(3) * 0.22) * still * (k.hold == Hold::Nothing) as i32 as f32;
    let mut neck = rx(-lean * 0.9 - k.pitch * 0.50) * ry(glance - into * 0.8 - m.side * 0.25 * ground);
    hips.y -= SIT * k.sit;
    // Swimming lays the body out along the water, or lets it hang while it treads.
    if m.swim > 0.001 {
        let flat = l(0.16, (PI * 0.5 - m.tilt).clamp(0.4, 2.7) - 0.10, m.go);
        let q = rx(flat + 0.07 * (m.stroke * TAU).sin() * m.go);
        let head = vec3(0.0, 1.60, 0.0);
        let at = head + q * (vec3(0.0, 0.93, 0.0) - head) + vec3(0.0, -0.05 + 0.03 * (m.stroke * TAU).sin(), 0.0);
        hips = hips.lerp(at, m.swim);
        hipq = hipq.slerp(q, m.swim);
        spine = spine.slerp(rx(-0.10 * m.go + 0.05 * (m.stroke * TAU).cos()), m.swim);
        neck = neck.slerp(rx(-(flat - 0.35).clamp(0.0, 0.75) * m.go), m.swim);
    }
    let pelvis = Mat4::from_rotation_translation(hipq, hips) * Mat4::from_translation(vec3(0.0, -0.93, 0.0));
    let chest = pelvis * about(vec3(0.0, 1.10, -0.01), spine);
    let mut bones = [Mat4::IDENTITY; BONES];
    bones[PELVIS] = pelvis;
    bones[CHEST] = chest;
    bones[HEAD] = chest * about(vec3(0.0, 1.49, -0.012), neck);
    // ---- legs ----
    let face = ry(m.side * ground);
    for n in 0..2 {
        let s = n as f32 * 2.0 - 1.0;
        let rest = [side(j.hip, n), side(j.knee, n), side(j.ankle, n)];
        let (go, a) = step_of((c + 0.5 * (1 - n) as f32).fract(), v);
        let narrow = l(1.0, 0.55, r);
        let mut to = rest[2] * vec3(1.0, 1.0, 1.0) + vec3(s * 0.020, 0.0, 0.03 * s * still) ;
        to = to.lerp(face * (rest[2] * vec3(narrow, 1.0, 1.0) + go), moving);
        let mut foot = face * ry(s * 0.10 * (1.0 - moving)) * rx(a * moving);
        let mut pole = face * vec3(s * 0.12, 0.05, 1.0);
        if k.sit > 0.0 { to = to.lerp(rest[2] + vec3(s * 0.05, 0.0, 0.44), k.sit); foot = foot.slerp(rx(-0.12), k.sit); pole = pole.lerp(vec3(s * 0.25, 1.0, 0.6), k.sit); }
        // In the air one knee comes up and the other leg trails, both reaching down before landing.
        let fall = smooth(1.0, -5.0, m.rise);
        let jump = vec3(s * 0.11, l(if n == 0 { 0.46 } else { 0.26 }, 0.17, fall), l(if n == 0 { 0.20 } else { -0.30 }, if n == 0 { 0.10 } else { -0.10 }, fall));
        to = to.lerp(jump, m.air);
        foot = foot.slerp(rx(l(0.55, 0.15, fall)), m.air);
        if m.swim > 0.001 {
            let u = m.stroke;
            let frog = path(&[(0.0, vec3(0.075, 0.115, -0.03)), (0.38, vec3(0.085, 0.13, -0.05)), (0.60, vec3(0.17, 0.50, -0.27)), (0.74, vec3(0.40, 0.36, -0.10)), (0.90, vec3(0.10, 0.12, -0.02))], u);
            let w = (u + 0.5 * n as f32) * TAU * 2.0;
            let tread = vec3(0.20 + 0.07 * w.cos(), 0.27 + 0.05 * w.sin(), 0.02 + 0.17 * w.sin());
            let p = pelvis.transform_point3(side(tread.lerp(frog, m.go), n));
            to = to.lerp(p, m.swim);
            let flex = smooth(0.45, 0.60, u) * smooth(0.86, 0.72, u);
            foot = foot.slerp(hipq * ry(s * 0.7 * flex * m.go) * rx(l(0.45, l(1.15, 0.1, flex), m.go)), m.swim);
            pole = pole.lerp(hipq * vec3(s * l(0.35, 0.75, m.go), 0.0, 1.0), m.swim);
        }
        let (b, end) = reach(rest, pelvis.transform_point3(rest[0]), to, pole, true);
        bones[LEG[n]] = b[0];
        bones[LEG[n] + 1] = b[1];
        bones[LEG[n] + 2] = Mat4::from_translation(end) * Mat4::from_quat(foot) * Mat4::from_translation(-rest[2]);
    }
    // ---- what is held ----
    let aim = |at: Vec3, yaw: f32, tip: f32, roll: f32| {
        let p = vec3(0.0, 1.34, 0.0);
        let q = rx(-k.pitch * 0.85);
        Mat4::from_translation(vec3(0.0, hips.y - 0.93, 0.0) + p + q * (at - p)) * Mat4::from_quat(q * ry(PI + yaw) * rx(tip) * rz(roll))
    };
    let (e, b) = (k.punch, k.back);
    // The tool in the body's frame, then where each hand takes hold of it.
    let (tool, right, left): (Mat4, Option<Vec3>, Option<Vec3>) = match k.hold {
        Hold::Tether => (aim(vec3(-0.17, 1.22 + 0.05 * b, 0.36 - 0.12 * b + 0.10 * e), 0.05, 0.10 * b, 0.0), Some(vec3(0.0, -0.09, 0.13)), Some(vec3(0.03, -0.05, -0.12))),
        Hold::Caster => (aim(vec3(-0.12, 1.30 + 0.03 * e, 0.36 - 0.08 * e), 0.04, 0.10 * e, 0.0), Some(vec3(0.0, -0.10, 0.18)), Some(vec3(0.02, -0.06, -0.16))),
        Hold::Lance => (aim(vec3(-0.17, 1.14 + 0.10 * e, 0.26 + 0.42 * e - 0.28 * b), 0.10 - 0.10 * e, -0.04, 0.0), Some(vec3(0.0, 0.0, 0.10)), Some(vec3(0.0, 0.0, -0.24 + 0.10 * e))),
        Hold::Glaive => (aim(vec3(-0.22 + 0.30 * e, 1.16 + 0.06 * e, 0.32 + 0.08 * e), -0.55 + 1.9 * e, 0.22 - 0.2 * e, -0.5 - 0.8 * e), Some(vec3(0.0, 0.0, 0.06)), Some(vec3(0.0, 0.0, 0.24))),
        Hold::Cutter => (aim(vec3(-0.24 + 0.08 * e, 1.18 + 0.10 * e, 0.32 + 0.12 * e), 0.05, 0.10 - 1.0 * e, 0.2), Some(vec3(0.0, 0.0, 0.02)), None),
        Hold::Mallet => (aim(vec3(-0.24 + 0.06 * e, 1.14 + 0.12 * e, 0.34 + 0.10 * e), 0.05, 0.10 - 0.95 * e, 0.1), Some(vec3(0.0, 0.0, 0.0)), None),
        Hold::Pick => (aim(vec3(-0.15 + 0.05 * e, 1.16 + 0.16 * e, 0.33 + 0.12 * e), 0.04, 0.35 - 1.40 * e, 0.14), Some(vec3(0.0, 0.04, 0.01)), Some(vec3(0.0, -0.24, 0.0))),
        Hold::Drill => (aim(vec3(-0.10, 1.17 + 0.006 * (k.t * 91.0).sin() * e, 0.38 + 0.02 * e + 0.006 * (k.t * 67.0).sin() * e), 0.03, 0.02, 0.0), Some(vec3(0.0, -0.17, 0.16)), Some(vec3(0.0, -0.15, -0.12))),
        Hold::Wheel => { let f = b; let low = 0.32 * k.sit; let away = 0.44 + 0.12 * k.sit * k.punch; (Mat4::IDENTITY, Some(vec3(-0.27, 1.10 - low + 0.16 * f, away)), Some(vec3(0.27, 1.10 - low - 0.16 * f, away))) }
        Hold::Sled => (Mat4::IDENTITY, None, None),
        Hold::Nothing => (Mat4::IDENTITY, None, None),
    };
    // Underwater the arms swim until a blow needs them.
    let hold = if k.hold == Hold::Nothing { 0.0 } else { l(1.0, smooth(0.0, 0.3, e.max(b)), m.swim * (k.hold != Hold::Sled) as i32 as f32) };
    let tool = if m.swim > 0.5 && k.hold != Hold::Nothing { Mat4::from_translation(vec3(0.0, 0.10, 0.10)) * tool } else { tool };
    // ---- arms ----
    for n in 0..2 {
        let s = n as f32 * 2.0 - 1.0;
        let rest = [side(j.shoulder, n), side(j.elbow, n), side(j.wrist, n)];
        let root = chest.transform_point3(rest[0]);
        // Hanging and swinging against the legs.
        let swing = if n == 0 { 1.0 } else { -1.0 } * beat * moving;
        let ahead = -swing * l(0.42, 0.72, r) - l(0.0, 0.10, r) * moving - 0.05 + 0.02 * breath * still;
        let flex = l(0.10, l(0.28, 1.45, r), moving) + 0.22 * swing * moving * r;
        let out = l(0.0, 0.10, r) * moving + 1.05 * m.air * smooth(-6.0, 3.0, m.rise).max(0.5) + 0.35 * m.land;
        let up = chest * about(rest[0], rz(s * out) * rx(ahead));
        let low = up * about(rest[1], ry(s * -0.30 * r * moving) * rx(-flex));
        let mut to = low.transform_point3(rest[2]);
        let mut pole = up.transform_vector3(vec3(s * 0.35, 0.0, -1.0));
        if m.swim > 0.001 {
            let u = m.stroke;
            let pull = path(&[(0.0, vec3(0.10, 1.90, 0.06)), (0.14, vec3(0.12, 1.89, 0.06)), (0.36, vec3(0.62, 1.56, 0.12)), (0.50, vec3(0.36, 1.14, 0.30)), (0.62, vec3(0.10, 1.26, 0.30)), (0.84, vec3(0.09, 1.88, 0.08))], u);
            let w = u * TAU * 2.0;
            let scull = vec3(0.44 + 0.15 * w.sin(), 1.10 + 0.04 * w.cos(), 0.30 + 0.05 * w.cos());
            to = to.lerp(chest.transform_point3(side(scull.lerp(pull, m.go), n)), m.swim);
            pole = pole.lerp(chest.transform_vector3(vec3(s * 0.9, -0.2, -0.55)), m.swim);
        }
        let mut fist = l(0.30, 0.75, r * moving) * (1.0 - m.swim) + 0.12;
        let grip = if n == 0 { right } else { left };
        if let Some(g) = grip {
            let g = tool.transform_point3(g);
            // The palm, not the wrist, meets the handle.
            let pole2 = vec3(s * 0.75, -1.0, -0.35);
            let (first, end) = reach(rest, root, g, pole2, false);
            let fd = (end - first[1].transform_point3(rest[1])).normalize_or(Vec3::Z);
            to = to.lerp(g - fd * 0.085, hold);
            pole = pole.lerp(pole2, hold);
            fist = l(fist, 1.25, hold);
        } else if k.hold == Hold::Sled {
            to = chest.transform_point3(vec3(s * 0.15, 1.80, 0.16));
            fist = 1.2;
        }
        let (b, _) = reach(rest, root, to, pole, false);
        bones[ARM[n]] = b[0];
        bones[ARM[n] + 1] = b[1];
        // The wrist gives a little; the fingers close.
        let hand = b[1] * about(rest[2], rx(0.10 * m.swim * m.go * (m.stroke * TAU).sin()));
        bones[ARM[n] + 2] = hand;
        let f = crate::human::hand_axes();
        let axis = side(f.0, n) * if n == 0 { -1.0 } else { 1.0 };
        bones[ARM[n] + 3] = hand * about(rest[2] + side(f.1, n) * 0.086, Quat::from_axis_angle(axis, fist * f.2));
    }
    Pose { bones, tool }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn joints() -> Joints { crate::human::joints(&crate::human::DEFAULT) }
    #[test]
    fn planted_feet_do_not_slide() {
        let j = joints();
        for v in [1.0f32, 2.0, 3.9, 6.2] {
            let mut m = Moves::default();
            for _ in 0..200 { m.step(1.0 / 60.0, vec3(0.0, 0.0, v), true, false, 0.0, 0.0); }
            let ball = |m: &Moves| pose(&j, m, &Task::default()).bones[LEG[1] + 2].transform_point3(vec3(0.102, 0.0, 0.07));
            let (mut worst, mut low, mut n) = (0.0f32, 9.0f32, 0);
            let mut last = ball(&m);
            for _ in 0..120 {
                m.step(1.0 / 60.0, vec3(0.0, 0.0, v), true, false, 0.0, 0.0);
                let p = ball(&m);
                low = low.min(p.y);
                let (_, duty, _) = stance(v);
                if m.phase > duty * 0.25 && m.phase < duty * 0.9 { worst = worst.max((p.z - last.z + v / 60.0).abs() * 60.0 / v); n += 1; }
                last = p;
            }
            println!("{v} m/s: slip {worst:.2}, lowest {low:.3}, {n} frames");
            assert!(worst < 0.25 && low > -0.03, "{v}: {worst} {low}");
        }
    }
    #[test]
    fn poses_are_sound() {
        let j = joints();
        let mut m = Moves::default();
        for f in 0..900 {
            let g = f / 100;
            let vel = [vec3(0.0, 0.0, 3.9), vec3(3.0, 0.0, 0.0), vec3(0.0, 0.0, -3.0), vec3(0.0, 4.0 - 0.13 * (f % 100) as f32, 2.0), Vec3::ZERO, vec3(0.0, 0.0, 2.7), vec3(0.0, -2.0, 1.0), Vec3::ZERO, vec3(-2.0, 0.0, -2.0)][g];
            m.step(1.0 / 60.0, vel, !(3..=3).contains(&g) && !(5..=7).contains(&g), (5..=7).contains(&g), 1.0, -0.6);
            for hold in [Hold::Nothing, Hold::Tether, Hold::Lance, Hold::Glaive, Hold::Caster, Hold::Cutter, Hold::Mallet, Hold::Wheel, Hold::Sled, Hold::Pick, Hold::Drill] {
                let p = pose(&j, &m, &Task { hold, punch: (f % 9) as f32 / 9.0, back: (f % 7) as f32 / 7.0, pitch: -0.6, t: f as f32 / 60.0, sit: 0.0 });
                for b in p.bones { assert!(b.is_finite() && (b.determinant() - 1.0).abs() < 0.01, "{f} {hold:?} {b}"); }
                // Limbs stay joined to the trunk and to themselves.
                let joined = |a: usize, b: usize, at: Vec3| p.bones[a].transform_point3(at).distance(p.bones[b].transform_point3(at));
                assert!(joined(PELVIS, LEG[1], j.hip) < 1e-3 && joined(LEG[1], LEG[1] + 1, j.knee) < 1e-3 && joined(CHEST, ARM[1], j.shoulder) < 1e-3 && joined(ARM[1], ARM[1] + 1, j.elbow) < 1e-3);
            }
        }
    }
}
