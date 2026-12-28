//! The player's body, sculpted from a list of slider values.
//! Smooth shapes are blended as a distance field, meshed with surface nets, then hair is grown strand by strand.
use crate::util::*;
use glam::*;

/// Slider values, 0 to 1 unless noted. The page names them in the same order.
pub const PARAMS: usize = 40;
pub type Params = [f32; PARAMS];
pub const FRAME: usize = 0; // narrow to broad
pub const HEIGHT: usize = 1;
pub const WEIGHT: usize = 2;
pub const MUSCLE: usize = 3;
pub const SKIN: usize = 4;
pub const UNDER: usize = 5;
pub const HEADW: usize = 6;
pub const JAW: usize = 7;
pub const CHIN: usize = 8;
pub const CHEEK: usize = 9;
pub const BROW: usize = 10;
pub const EYES: usize = 11;
pub const EYEGAP: usize = 12;
pub const TILT: usize = 13;
pub const NOSEW: usize = 14;
pub const NOSEL: usize = 15;
pub const BRIDGE: usize = 16;
pub const LIPS: usize = 17;
pub const MOUTH: usize = 18;
pub const EARS: usize = 19;
pub const AGE: usize = 20;
pub const FRECKLES: usize = 21;
// Whole-number choices.
pub const HAIR: usize = 22;
pub const HAIRC: usize = 23;
pub const BEARD: usize = 24;
pub const EYEC: usize = 25;
pub const COAT: usize = 26;
pub const LEGS: usize = 27; // belt, boots and gloves
pub const HELMET: usize = 28;
pub const METAL: usize = 29;
pub const PATTERN: usize = 30;
pub const COAT2: usize = 31;
pub const SHAPE: usize = 32;
pub const VISOR: usize = 33;
pub const CREST: usize = 34;
pub const BACK: usize = 35;
pub const SCARF: usize = 36;
pub const GLOVES: usize = 37;
pub const EMBLEM: usize = 38;
pub const ACCENT: usize = 39; // crest, scarf and cape
pub const DEFAULT: Params = [
    0.5, 0.5, 0.4, 0.45, 0.24, 0.5, 0.5, 0.45, 0.5, 0.5, 0.45, 0.5, 0.5, 0.5, 0.45, 0.45, 0.5, 0.5, 0.5, 0.45, 0.25, 0.15, 2.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0,
    0.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0,
];
/// Whole-number choices and how many of each there are.
pub const CHOICES: [(usize, usize); 18] = [(HAIR, 8), (HAIRC, 9), (BEARD, 6), (EYEC, 6), (COAT, 10), (LEGS, 6), (HELMET, 2), (METAL, 6),
    (PATTERN, 6), (COAT2, 10), (SHAPE, 5), (VISOR, 6), (CREST, 5), (BACK, 4), (SCARF, 2), (GLOVES, 2), (EMBLEM, 6), (ACCENT, 10)];
pub fn clean(p: &[f32]) -> Params {
    let mut o = DEFAULT;
    for (i, v) in p.iter().take(PARAMS).enumerate() {
        if !v.is_finite() { continue; }
        o[i] = match CHOICES.iter().find(|c| c.0 == i) { Some(c) => v.round().clamp(0.0, c.1 as f32 - 1.0), None => v.clamp(0.0, 1.0) };
    }
    // Faces are never shown: the helmet stays on.
    o[HELMET] = 1.0;
    o
}
/// The choices packed for sending: one byte each.
pub fn pack(p: &Params) -> String { crate::world::coop::to64(&p.iter().enumerate().map(|(i, v)| if CHOICES.iter().any(|c| c.0 == i) { *v as u8 } else { (v * 255.0).round() as u8 }).collect::<Vec<_>>()) }
pub fn unpack(s: &str) -> Params {
    let b = crate::world::coop::from64(s).unwrap_or_default();
    clean(&b.iter().enumerate().map(|(i, v)| if CHOICES.iter().any(|c| c.0 == i) { *v as f32 } else { *v as f32 / 255.0 }).collect::<Vec<_>>())
}
/// The suit's second colour and its pattern, for the shader.
pub fn wear(p: &Params) -> Vec4 { COAT_COL[p[COAT2] as usize].extend(p[PATTERN]) }
/// Joints of the resting body.
pub fn joints(p: &Params) -> crate::pose::Joints {
    let b = Body::new(p);
    crate::pose::Joints { shoulder: vec3(b.sh, 1.375, -0.018), elbow: b.elbow(), wrist: b.wrist(), hip: vec3(0.088, 0.895, -0.006), knee: vec3(0.098, 0.490, 0.004), ankle: vec3(0.102, 0.100, -0.026) }
}
/// Along the knuckles, down the fingers, and which way they curl.
pub fn hand_axes() -> (Vec3, Vec3, f32) {
    let down = vec3(0.10, -0.97, 0.20).normalize();
    let across = vec3(0.12, 0.21, 0.97).normalize();
    ((across - down * across.dot(down)).normalize(), down, 1.0)
}
pub fn stature(p: &Params) -> f32 { 0.90 + 0.18 * p[HEIGHT] }

pub const FLOATS: usize = 14; // position, normal, colour, material, gloss, tangent
const M_SKIN: f32 = 0.0;
const M_EYE: f32 = 1.0;
const M_HAIR: f32 = 2.0;
const M_COAT: f32 = 3.0;
const M_LEGS: f32 = 4.0;
const M_LEATHER: f32 = 5.0;
const M_METAL: f32 = 6.0;
const M_PANE: f32 = 7.0;
const M_CLOTH: f32 = 8.0;
#[derive(Default)]
pub struct Mesh { pub v: Vec<f32>, pub i: Vec<u32> }
impl Mesh {
    fn push(&mut self, p: Vec3, n: Vec3, c: Vec3, mat: f32, gloss: f32, t: Vec3) -> u32 {
        self.v.extend([p.x, p.y, p.z, n.x, n.y, n.z, c.x, c.y, c.z, mat, gloss, t.x, t.y, t.z]);
        (self.v.len() / FLOATS - 1) as u32
    }
}

// ---- distance field pieces ---------------------------------------------------
pub(crate) fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
pub(crate) fn smax(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k) }
pub(crate) fn ell(p: Vec3, c: Vec3, r: Vec3) -> f32 { let q = p - c; let a = (q / r).length(); let b = (q / (r * r)).length(); if b < 1e-6 { -r.min_element() } else { a * (a - 1.0) / b } }
pub(crate) fn cap(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 { let (d, q) = (b - a, p - a); let t = (q.dot(d) / d.length_squared()).clamp(0.0, 1.0); (q - d * t).length() - (ra + (rb - ra) * t) }
fn l(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Measurements of the head worked out once per build.
struct Head { hw: f32, eye: Vec3, er: f32, open: Vec2, tilt: f32, nose: Vec3, mouth: Vec3, mw: f32, lip: f32, p: Params, chin: Vec3 }
impl Head {
    fn new(p: &Params) -> Self {
        let m = p[FRAME];
        let hw = l(0.92, 1.08, p[HEADW]) * l(0.97, 1.02, m);
        Head {
            hw, er: 0.0126,
            eye: vec3(l(0.0285, 0.0345, p[EYEGAP]), 1.610, 0.0705),
            open: vec2(l(0.0136, 0.0160, p[EYES]), l(0.0039, 0.0060, p[EYES]) * l(1.06, 0.94, m)),
            tilt: l(-0.16, 0.22, p[TILT]),
            nose: vec3(0.0, l(1.577, 1.565, p[NOSEL]), l(0.1035, 0.1125, p[NOSEL] * 0.6 + p[BRIDGE] * 0.4)),
            mouth: vec3(0.0, 1.5385, 0.0855),
            mw: l(0.0195, 0.0275, p[MOUTH]),
            lip: l(0.0040, 0.0084, p[LIPS]) * l(1.08, 0.94, m),
            chin: vec3(0.0, l(1.512, 1.503, p[CHIN]), l(0.066, 0.076, p[CHIN])),
            p: *p,
        }
    }
    /// How far inside the almond eye opening, positive inside.
    fn almond(&self, q: Vec3) -> f32 {
        let d = q - self.eye;
        let (x, y) = (d.x / self.open.x, d.y - d.x * self.tilt);
        let up = self.open.y * 0.80 * (1.0 - x * x * x.abs().sqrt()) * (1.0 + 0.25 * x.clamp(-1.0, 1.0) * -0.6);
        let lo = self.open.y * 0.96 * (1.0 - x * x * x.abs());
        (up - y).min(y + lo).min((1.0 - x.abs()) * self.open.x)
    }
    fn mouth_line(&self, x: f32) -> f32 { let t = x / self.mw; self.mouth.y + 0.0010 * t * t * t + 0.0007 * (t * 4.5).cos() * (1.0 - t * t).max(0.0) }
    fn field(&self, p0: Vec3) -> f32 {
        let p = &self.p;
        let m = p[FRAME];
        let q = vec3(p0.x.abs(), p0.y, p0.z);
        let hw = self.hw;
        let fat = p[WEIGHT];
        // Skull and face mass.
        let mut d = ell(q, vec3(0.0, 1.650, -0.014), vec3(0.0755 * hw, 0.0930, 0.0960));
        d = smin(d, ell(q, vec3(0.0, 1.628, 0.030), vec3(0.0640 * hw, 0.0680, 0.0590)), 0.040);
        d = smin(d, ell(q, vec3(0.0, 1.570, 0.030), vec3(0.0485 * hw, 0.0620, 0.0545)), 0.040);
        let jw = l(0.029, 0.045, p[JAW] * 0.7 + m * 0.3) * hw;
        d = smin(d, cap(q, vec3(jw, 1.548, -0.004), vec3(0.012 + 0.008 * p[JAW], self.chin.y + 0.006, self.chin.z - 0.010), 0.0165 + 0.004 * fat, 0.0125), 0.030);
        d = smin(d, ell(q, self.chin, vec3(0.0155 + 0.006 * m, 0.0125, 0.0125)), 0.024);
        // Cheek bones and the soft cheek under them.
        d = smin(d, ell(q, vec3(0.0445 * hw, 1.5890, 0.0520), vec3(0.0200, 0.0120, 0.0170) * l(0.80, 1.18, p[CHEEK])), 0.026);
        d = smin(d, ell(q, vec3(0.0360 * hw, 1.5600, 0.0500), Vec3::splat(0.0150 + 0.0110 * fat - 0.0035 * p[CHEEK])), 0.032);
        // Brow ridge, then the hollow the eye sits in.
        d = smin(d, cap(q, vec3(0.010, 1.6250, 0.0805), vec3(0.0430 * hw, 1.6275, 0.0615), 0.0078 + 0.0050 * p[BROW], 0.0070), 0.018);
        d = smax(d, -ell(q, vec3(self.eye.x - 0.001, 1.6095, 0.0980), vec3(0.0185, 0.0125, 0.0175)), 0.016);
        // Nose.
        let bz = l(0.0835, 0.0925, p[BRIDGE]);
        let nw = l(0.80, 1.32, p[NOSEW]);
        let bridge = vec3(0.0, self.nose.y + 0.022, l(bz, self.nose.z, 0.52) + 0.0012 * p[BRIDGE]);
        d = smin(d, cap(q, vec3(0.0, 1.6190, bz - 0.0040), bridge, 0.0046, 0.0062), 0.011);
        d = smin(d, cap(q, bridge, self.nose - vec3(0.0, 0.0, 0.0085), 0.0064, 0.0084 * nw.sqrt()), 0.010);
        d = smin(d, ell(q, self.nose + vec3(0.0098 * nw, -0.0010, -0.0150), vec3(0.0064 * nw, 0.0066, 0.0092)), 0.0085);
        d = smin(d, cap(q, self.nose + vec3(0.0, -0.0050, -0.0075), self.nose + vec3(0.0, -0.0085, -0.0210), 0.0036, 0.0040), 0.0060);
        d = smax(d, -ell(q, self.nose + vec3(0.0064 * nw, -0.0092, -0.0135), vec3(0.0031 * nw, 0.0042, 0.0052)), 0.0028);
        // Muzzle, lips, and the line between them.
        d = smin(d, ell(q, vec3(0.0, 1.5400, 0.0660), vec3(0.0255, 0.0200, 0.0185)), 0.022);
        let t = (q.x / self.mw).min(1.0);
        let curve = 0.0105 * t * t;
        let bow = 0.0014 * (t * 5.0).cos() * (1.0 - t);
        let thin = (1.0 - t * t).max(0.0).powf(0.6);
        let (mz, ln) = (self.mouth.z - curve, self.mouth_line(q.x));
        let lipx = (q.x - self.mw).max(0.0);
        let up = vec3(lipx, q.y - ln - self.lip * 0.62 + bow, q.z - mz + 0.0022);
        let lo = vec3(lipx, q.y - ln + self.lip * 0.80, q.z - mz + 0.0032);
        let lips = smin((up / vec3(1.0, 1.0, 0.95)).length() - self.lip * l(0.25, 0.82, thin), (lo / vec3(1.0, 1.0, 0.95)).length() - self.lip * l(0.25, 1.02, thin), 0.0010);
        d = smin(d, lips, 0.0050);
        d = smax(d, -(vec3((q.x - self.mw * 0.96).max(0.0), q.y - ln, (q.z - mz - 0.0020).min(0.0) * 0.55).length() - 0.00085), 0.0022);
        d = smax(d, -cap(q, vec3(0.0, self.mouth.y + 0.0145, mz + 0.0052), vec3(0.0, self.mouth.y + 0.0225, mz + 0.0065), 0.0030, 0.0024), 0.0060);
        d = smax(d, -cap(q, vec3(0.0, self.mouth.y - 0.0180, self.mouth.z + 0.0030), vec3(0.0110, self.mouth.y - 0.0175, self.mouth.z - 0.0020), 0.0040, 0.0020), 0.0130);
        // Folds that deepen with age and weight.
        let fold = l(-0.0030, 0.0022, p[AGE]);
        d = smax(d, -cap(q, self.nose + vec3(0.0165 * nw, 0.0020, -0.0130), vec3(self.mw + 0.0085, self.mouth.y - 0.0020, 0.0725), fold, fold * 0.6), 0.0055);
        d = smax(d, -cap(q, vec3(self.eye.x - 0.011, 1.5985, 0.0830), vec3(self.eye.x + 0.011, 1.5965, 0.0790), fold * 0.6, fold * 0.5), 0.0050);
        // Eyelids wrap the eyeball, with a crease above.
        let ed = (q - self.eye).length();
        d = smin(d, ed - self.er - 0.0019, 0.0055);
        let crease = vec3(q.x - self.eye.x, q.y - self.eye.y - self.open.y * 0.80 - 0.0034 + (q.x - self.eye.x).powi(2) * 16.0 - (q.x - self.eye.x) * self.tilt, 0.0);
        if q.z > self.eye.z { d = smax(d, -(vec2((crease.x.abs() - 0.011).max(0.0), crease.y).length().max((self.er + 0.0010) - ed) - 0.0004), 0.0016); }
        let open = self.almond(q);
        if q.z > self.eye.z && ed < 0.030 { d = d.max(open.min(0.0030)); }
        // Ears.
        let es = l(0.84, 1.16, p[EARS]);
        let a = 0.22f32;
        let e0 = q - vec3(0.0765 * hw, 1.5990, -0.0080);
        let e = vec3(e0.x - (e0.z.min(0.0)).abs() * 0.42, e0.y * a.cos() + e0.z * a.sin(), e0.z * a.cos() - e0.y * a.sin()) / es;
        let mut ear = ell(e, Vec3::ZERO, vec3(0.0080, 0.0310, 0.0180)) * es;
        ear = smax(ear, -ell(e, vec3(0.0100, 0.0030, 0.0020), vec3(0.0055, 0.0200, 0.0105)) * es, 0.0040);
        ear = smin(ear, cap(e, vec3(0.0030, -0.0060, -0.0040), vec3(0.0030, 0.0150, -0.0050), 0.0022, 0.0018) * es, 0.0030);
        ear = smin(ear, ell(e, vec3(0.0015, -0.0240, 0.0060), vec3(0.0042, 0.0085, 0.0070)) * es, 0.0050);
        ear = smin(ear, ell(e, vec3(0.0020, -0.0030, 0.0140), vec3(0.0030, 0.0055, 0.0032)) * es, 0.0030);
        d = smin(d, ear, 0.0060);
        // Neck.
        let nk = l(0.043, 0.058, m * 0.6 + p[MUSCLE] * 0.25 + fat * 0.15);
        d = smin(d, cap(q, vec3(0.0, 1.40, -0.022), vec3(0.0, 1.560, -0.020), nk * 1.06, nk * 0.96), 0.026);
        d = smin(d, cap(q, vec3(0.018, 1.432, 0.026), vec3(0.058, 1.560, -0.022), 0.0085, 0.0100), 0.020);
        d = smin(d, ell(q, vec3(0.0, 1.486, 0.032), vec3(0.0090, 0.0140, 0.0050 + 0.0065 * m)), 0.014);
        d = smin(d, ell(q, vec3(0.0, 1.502 , 0.036), vec3(0.030, 0.012 + 0.012 * fat, 0.030)), 0.030);
        // Chest showing in the open collar.
        smin(d, ell(q, vec3(0.0, 1.352, -0.012), vec3(0.150, 0.085, 0.082)), 0.050)
    }
}
struct Body { chest: f32, belly: f32, waist: f32, hip: f32, arm: f32, leg: f32, sh: f32 }
impl Body {
    fn new(p: &Params) -> Self {
        let (m, w, u) = (p[FRAME], p[WEIGHT], p[MUSCLE]);
        Body {
            sh: l(0.166, 0.208, m * 0.7 + u * 0.3), chest: l(0.130, 0.174, m * 0.5 + u * 0.3 + w * 0.2), belly: l(0.084, 0.160, w), waist: l(0.112, 0.150, m * 0.45 + w * 0.55) + 0.022 * w,
            hip: l(0.158, 0.146, m) + 0.030 * w, arm: l(0.036, 0.057, u * 0.65 + w * 0.35), leg: l(0.068, 0.092, u * 0.45 + w * 0.55),
        }
    }
    fn elbow(&self) -> Vec3 { vec3(self.sh + 0.075, 1.115, -0.020) }
    fn wrist(&self) -> Vec3 { vec3(self.sh + 0.108, 0.880, 0.035) }
    fn coat(&self, p: Vec3, par: &Params) -> f32 {
        let q = vec3(p.x.abs(), p.y, p.z);
        let m = par[FRAME];
        let mut d = ell(q, vec3(0.0, 1.290, -0.012), vec3(self.chest + 0.012, 0.165, 0.112 + 0.016 * par[WEIGHT]));
        d = smin(d, ell(q, vec3(0.0, 1.110, 0.0), vec3(self.waist + 0.012, 0.150, self.belly + 0.020)), 0.09);
        d = smin(d, ell(q, vec3(0.0, 0.930, -0.004), vec3(self.hip + 0.016, 0.120, 0.112 + 0.02 * par[WEIGHT])), 0.08);
        d = smin(d, ell(q, vec3(0.066, 1.272, 0.062), vec3(0.062, l(0.056, 0.046, m), l(0.062, 0.040, m))), 0.040);
        let u = par[MUSCLE];
        // Trapezius, collar, the cap of the shoulder, and the broad back under it.
        d = smin(d, cap(q, vec3(0.040, 1.430, -0.034), vec3(self.sh - 0.010, 1.388, -0.020), 0.046, 0.050), 0.045);
        d = smin(d, ell(q, vec3(self.sh + 0.012, 1.358, -0.016), vec3(0.052 + 0.012 * u, 0.074, 0.058 + 0.010 * u)), 0.040);
        d = smin(d, ell(q, vec3(0.092 + 0.02 * m, 1.255, -0.052), vec3(0.070 + 0.014 * u, 0.120, 0.058)), 0.050);
        d = smin(d, ell(q, vec3(0.074, 0.925, -0.070), vec3(0.082, 0.088, 0.066)), 0.055);
        let (e, w) = (self.elbow(), self.wrist());
        let mut arm = smin(cap(q, vec3(self.sh, 1.375, -0.018), e, self.arm + 0.017, self.arm + 0.007), cap(q, e, w, self.arm + 0.008, 0.034), 0.020);
        // Upper arm and forearm swell between the joints.
        arm = smin(arm, ell(q, vec3(self.sh, 1.375, -0.018).lerp(e, 0.50) + vec3(0.0, 0.0, 0.010), vec3(self.arm + 0.014, 0.090, self.arm + 0.019)), 0.030);
        arm = smin(arm, ell(q, e.lerp(w, 0.27) + vec3(0.004, 0.0, 0.0), vec3(self.arm + 0.012, 0.080, self.arm + 0.012)), 0.030);
        d = smin(d, arm, 0.030);
        // Turned cuff.
        let ax = (w - e).normalize();
        let s = (q - w).dot(ax);
        d = smin(d, (((q - w) - ax * s).length() - 0.041).max(s.abs() - 0.024), 0.005);
        // Creases gather at the elbow, armpit and waist.
        let el = (-(q - e).length_squared() * 90.0).exp();
        let wa = (-(q.y - 1.055).powi(2) * 130.0).exp();
        let warp = (p.x * 41.0 + p.y * 9.0).sin() * 1.6 + (p.z * 37.0 - p.y * 21.0 + p.x * 13.0).sin() * 1.9;
        d += 0.0036 * el * ((q.y - q.z * 0.9) * 105.0 + warp).sin() * (0.6 + 0.4 * (p.x * 53.0 + p.z * 31.0).sin()) + 0.0030 * wa * (p.y * 95.0 + warp * 1.4).sin() + 0.0016 * ((p.x * 31.0 + p.y * 17.0).sin() * (p.z * 27.0 - p.y * 23.0).sin());
        d -= 0.007;
        // Neck opening and sleeve ends; the legs join on below.
        d = smax(d, 0.870 - q.y, 0.010);
        d = smax(d, -cap(q, vec3(0.0, 1.425, 0.004), vec3(0.0, 1.62, -0.045), 0.060, 0.090), 0.010);
        smax(d, s - 0.022, 0.004)
    }
    fn suit(&self, p: Vec3, par: &Params) -> f32 {
        // One loose canvas piece from neck to ankle, with sagging folds.
        let d = smin(self.coat(p, par), self.trousers(p) - 0.010, 0.045);
        let sag = |a: f32| (p.y * 58.0 + (p.x * 23.0 + a).sin() * 1.7 + (p.z * 29.0 - a).cos() * 1.4).sin();
        d + 0.0030 * sag(0.0) * smooth(0.86, 0.60, p.y) * smooth(0.18, 0.30, p.y) + 0.0022 * sag(2.0) * smooth(0.96, 1.05, p.y) * smooth(1.22, 1.10, p.y)
    }
    /// Metal breastplate and neck ring, belt weights, buckle.
    fn metalwork(&self, p: Vec3, par: &Params, bolts: &[Vec3]) -> f32 {
        let q = vec3(p.x.abs(), p.y, p.z);
        let c = self.coat(p, par);
        let edge = smax(q.x - 0.150, 1.312 + 0.10 * q.x * q.x * 6.0 - q.y, 0.05);
        let plate = smax(c.abs() - 0.0180, edge, 0.006);
        // A raised rim where the plate is bolted to the canvas.
        let rim = ((c - 0.011).abs() - 0.0115).max((edge + 0.011).abs() - 0.0105);
        let mut d = smin(plate, rim, 0.004);
        let r = vec2(p.x, p.z + 0.006).length();
        if p.y > 1.395 { d = smax(d, (0.092 - r).min(p.y - 1.400), 0.004); }
        let ring = ((r - 0.106).abs() - 0.0090).max((p.y - 1.436).abs() - 0.052);
        d = smin(d, ring - 0.002, 0.012);
        d = smin(d, ((r - 0.112).abs() - 0.0110).max((p.y - 1.482).abs() - 0.0085) - 0.0015, 0.003);
        for b in bolts { if (p - *b).length_squared() < 0.002 { d = smin(d, ell(p, *b, vec3(0.0085, 0.0085, 0.0085)), 0.002); } }
        d
    }
    fn bolts(&self, par: &Params) -> Vec<Vec3> {
        let mut v = vec![];
        for (x, y) in [(-0.105f32, 1.329f32), (-0.036, 1.323), (0.036, 1.323), (0.105, 1.329), (-0.138, 1.372), (0.138, 1.372)] { for s in [-1.0f32, 1.0] {
            let mut p = vec3(x, y, 0.30 * s);
            for _ in 0..40 { let d = self.coat(p, par) - 0.024; p.z -= d * s * 0.8; if d < 5e-4 { break; } }
            v.push(p);
        }}
        v
    }
    /// Leather belt with lead weights. Returns the distance and whether the weight is nearer.
    fn belt(&self, p: Vec3, par: &Params) -> (f32, bool) {
        let s = self.suit(p, par);
        let y = (p.y - 1.010).abs();
        let strap = ((s - 0.006).abs() - 0.0055).max(y - 0.024);
        let a = p.x.atan2(p.z);
        let seg = ((a / (std::f32::consts::TAU / 9.0) + 0.5).fract() - 0.5).abs() * std::f32::consts::TAU / 9.0 * vec2(p.x, p.z).length();
        let lead = smax(smax((s - 0.017).abs() - 0.0120, y - 0.034, 0.008), seg - 0.031, 0.008);
        let off = p.x.abs() - self.hip.max(self.waist) - 0.042; // not on the sleeves
        (strap.min(lead).max(off), lead < strap)
    }
    fn trousers(&self, p: Vec3) -> f32 {
        let q = vec3(p.x.abs(), p.y, p.z);
        let mut d = ell(q, vec3(0.0, 0.930, -0.008), vec3(self.hip + 0.004, 0.110, 0.104));
        let (h, k, a) = (vec3(0.088, 0.880, -0.006), vec3(0.098, 0.490, 0.004), vec3(0.102, 0.170, -0.024));
        // Thigh forward of the bone, knee cap, calf behind.
        d = smin(d, ell(q, vec3(0.094, 0.700, 0.016), vec3(self.leg * 0.92 + 0.012, 0.165, self.leg + 0.013)), 0.050);
        d = smin(d, ell(q, vec3(0.098, 0.492, 0.034), vec3(0.046, 0.050, 0.036)), 0.035);
        d = smin(d, ell(q, vec3(0.103, 0.365, -0.030), vec3(self.leg * 0.70 + 0.010, 0.110, self.leg * 0.72 + 0.014)), 0.045);
        d = smin(d, smin(cap(q, h, k, self.leg + 0.012, self.leg * 0.66 + 0.012), cap(q, k, a, self.leg * 0.66 + 0.012, self.leg * 0.54 + 0.012), 0.02), 0.045);
        let kn = (-(q.y - 0.49).powi(2) * 110.0).exp();
        let warp = (p.x * 47.0 + p.y * 11.0).sin() * 1.7 + (p.z * 43.0 + p.y * 17.0 - p.x * 19.0).sin() * 2.0;
        d += 0.0030 * kn * ((q.y - q.z * 0.8) * 88.0 + warp).sin() * (0.5 + 0.5 * (p.z * 40.0 + p.x * 21.0).sin()) + 0.0042 * (-(q.y - 0.255).powi(2) * 260.0).exp() * (q.y * 98.0 + warp * 1.5).sin() + 0.0025 * (-(q.y - 0.83).powi(2) * 90.0).exp() * (q.y * 120.0 - q.x * 90.0).sin();
        smax(d, 0.210 - q.y, 0.008)
    }
    fn boots(&self, p: Vec3) -> f32 {
        let q = vec3(p.x.abs(), p.y, p.z);
        let x = 0.102;
        let mut d = cap(q, vec3(x, 0.300, -0.024), vec3(x, 0.090, -0.030), self.leg * 0.62 + 0.014, 0.043);
        d = smin(d, cap(q, vec3(x, 0.058, -0.040), vec3(x + 0.012, 0.044, 0.112), 0.044, 0.040), 0.040);
        d = smin(d, ell(q, vec3(x + 0.013, 0.046, 0.135), vec3(0.046, 0.038, 0.050)), 0.02);
        let r = (q.y - 0.290).abs() - 0.012;
        d = smin(d, (vec2(q.x - x, q.z + 0.024).length() - self.leg * 0.62 - 0.021).max(r), 0.004);
        d += 0.0020 * (-(q.y - 0.115).powi(2) * 500.0).exp() * (q.y * 260.0 + q.z * 50.0).sin();
        d = smax(d, q.y - 0.300, 0.004);
        // Thick sole with a step in front of the heel.
        let sole = vec2(q.x - x - 0.007 - (q.z * 0.05), 0.0).length() - 0.047 + (q.z - 0.045).powi(2) * 1.1;
        d = d.min(sole.max((q.y - 0.013).abs() - 0.013).max(q.z - 0.192).max(-0.088 - q.z));
        d.max(0.002 - q.y)
    }
    fn hands(&self, p: Vec3) -> f32 {
        // Work in a frame at the wrist: y down the hand, x across the knuckles, z out of the palm.
        let w = self.wrist();
        let q0 = vec3(p.x.abs(), p.y, p.z) - w;
        let down = vec3(0.10, -0.97, 0.20).normalize();
        let across = vec3(0.12, 0.21, 0.97).normalize();
        let across = (across - down * across.dot(down)).normalize();
        let out = across.cross(down);
        let q = vec3(q0.dot(across), q0.dot(down), q0.dot(out));
        let mut d = cap(q, vec3(0.0, -0.05, 0.0), vec3(0.0, 0.012, 0.0), 0.0275, 0.0225);
        d = smin(d, ell(q, vec3(0.001, 0.052, 0.0), vec3(0.0400, 0.0460, 0.0145)), 0.022);
        d = smin(d, ell(q, vec3(0.022, 0.036, -0.010), vec3(0.015, 0.028, 0.013)), 0.014);
        for (x, len, r) in [(0.0285f32, 0.071f32, 0.0083f32), (0.0095, 0.079, 0.0086), (-0.0095, 0.073, 0.0082), (-0.0270, 0.057, 0.0073)] {
            let a = vec3(x, 0.084 - x.abs() * 0.22, 0.0015);
            let b = a + vec3(x * 0.09, len * 0.46, -0.006);
            let c = b + vec3(x * 0.03, len * 0.30, -0.014);
            let e = c + vec3(0.0, len * 0.17, -0.013);
            let f = cap(q, a, b, r * 1.06, r).min(cap(q, b, c, r, r * 0.90)).min(cap(q, c, e, r * 0.90, r * 0.78));
            d = smin(d, smin(f, ell(q, b, Vec3::splat(r * 1.10)), 0.004), 0.006);
        }
        let (a, b, c) = (vec3(0.024, 0.026, -0.012), vec3(0.046, 0.058, -0.026), vec3(0.050, 0.088, -0.034));
        smin(d, cap(q, a, b, 0.0135, 0.0098).min(cap(q, b, c, 0.0098, 0.0078)), 0.010)
    }
}

struct Dims { x: usize, y: usize, z: usize }
/// Surface nets over a box, skipping blocks the field says are empty.
pub(crate) fn net(lo: Vec3, hi: Vec3, h: f32, f: &dyn Fn(Vec3) -> f32, mut paint: impl FnMut(Vec3, Vec3) -> (Vec3, f32, f32), out: &mut Mesh) {
    const B: usize = 8;
    let n = ((hi - lo) / h / B as f32).ceil();
    let n = Dims { x: n.x as usize * B, y: n.y as usize * B, z: n.z as usize * B };
    let (sx, sy) = (n.x + 1, (n.x + 1) * (n.y + 1));
    let mut g = vec![f32::NAN; sy * (n.z + 1)];
    let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * h;
    let reach = B as f32 * h * 0.87 * 1.7;
    let mut blocks = vec![];
    for bz in 0..n.z / B { for by in 0..n.y / B { for bx in 0..n.x / B {
        let c = at(bx * B + B / 2, by * B + B / 2, bz * B + B / 2);
        if f(c).abs() > reach { continue; }
        blocks.push((bx * B, by * B, bz * B));
        for z in 0..=B { for y in 0..=B { for x in 0..=B {
            let (x, y, z) = (bx * B + x, by * B + y, bz * B + z);
            let k = x + y * sx + z * sy;
            if g[k].is_nan() { g[k] = f(at(x, y, z)); }
        }}}
    }}}
    let mut id = vec![u32::MAX; g.len()];
    for &(bx, by, bz) in &blocks { for z in bz..bz + B { for y in by..by + B { for x in bx..bx + B {
        let k = x + y * sx + z * sy;
        let c = [0, 1, sx, sx + 1, sy, sy + 1, sy + sx, sy + sx + 1].map(|o| g[k + o]);
        let neg = c.iter().filter(|v| **v < 0.0).count();
        if neg == 0 || neg == 8 { continue; }
        let (mut s, mut m) = (Vec3::ZERO, 0.0);
        for a in 0..8usize { for bit in [1usize, 2, 4] {
            let b = a | bit;
            if a & bit != 0 || (c[a] < 0.0) == (c[b] < 0.0) { continue; }
            let p = |i: usize| vec3((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32);
            s += p(a).lerp(p(b), c[a] / (c[a] - c[b]));
            m += 1.0;
        }}
        let p = at(x, y, z) + s / m * h;
        let e = h * 0.5;
        let mut nrm = Vec3::ZERO;
        for t in [vec3(1.0, -1.0, -1.0), vec3(-1.0, -1.0, 1.0), vec3(-1.0, 1.0, -1.0), vec3(1.0, 1.0, 1.0)] { nrm += t * f(p + t * e); }
        let nrm = nrm.normalize_or(Vec3::Y);
        let (col, mat, gloss) = paint(p, nrm);
        id[k] = out.push(p, nrm, col, mat, gloss, Vec3::X);
    }}}}
    for &(bx, by, bz) in &blocks { for z in bz..bz + B { for y in by..by + B { for x in bx..bx + B {
        let k = x + y * sx + z * sy;
        for (o, u, v) in [(1, sx, sy), (sx, sy, 1), (sy, 1, sx)] {
            if g[k].is_nan() || g[k + o].is_nan() || (g[k] < 0.0) == (g[k + o] < 0.0) || k < u + v { continue; }
            let q = [id[k - u - v], id[k - v], id[k], id[k - u]];
            if q.contains(&u32::MAX) { continue; }
            if g[k] < 0.0 { out.i.extend([q[0], q[1], q[2], q[0], q[2], q[3]]); } else { out.i.extend([q[0], q[2], q[1], q[0], q[3], q[2]]); }
        }
    }}}}
}

// ---- colours -----------------------------------------------------------------
pub fn skin_tone(p: &Params) -> Vec3 {
    const T: [Vec3; 7] = [vec3(0.80, 0.58, 0.47), vec3(0.72, 0.47, 0.34), vec3(0.60, 0.365, 0.235), vec3(0.45, 0.250, 0.145), vec3(0.29, 0.150, 0.085), vec3(0.165, 0.082, 0.048), vec3(0.085, 0.043, 0.028)];
    let t = p[SKIN] * 6.0;
    let i = (t as usize).min(5);
    let c = T[i].lerp(T[i + 1], t - i as f32);
    c * vec3(1.06, 0.97, 0.98).lerp(vec3(0.99, 1.01, 0.93), p[UNDER])
}
const HAIR_COL: [Vec3; 9] = [vec3(0.012, 0.010, 0.010), vec3(0.040, 0.021, 0.013), vec3(0.095, 0.045, 0.022), vec3(0.20, 0.105, 0.045), vec3(0.42, 0.27, 0.12), vec3(0.62, 0.48, 0.28), vec3(0.30, 0.070, 0.022), vec3(0.34, 0.33, 0.32), vec3(0.78, 0.77, 0.75)];
const EYE_COL: [Vec3; 6] = [vec3(0.055, 0.026, 0.013), vec3(0.16, 0.075, 0.028), vec3(0.20, 0.17, 0.055), vec3(0.075, 0.16, 0.085), vec3(0.085, 0.19, 0.32), vec3(0.22, 0.27, 0.30)];
/// Suit canvas: raw canvas, off-white, mustard, rust, olive, teal, navy, oxblood, grey, black.
pub const COAT_COL: [Vec3; 10] = [vec3(0.33, 0.235, 0.125), vec3(0.50, 0.46, 0.36), vec3(0.43, 0.245, 0.050), vec3(0.36, 0.110, 0.035), vec3(0.115, 0.130, 0.055), vec3(0.035, 0.130, 0.130), vec3(0.032, 0.055, 0.110), vec3(0.170, 0.030, 0.030), vec3(0.150, 0.155, 0.160), vec3(0.025, 0.026, 0.030)];
/// Belt, boots and cuffs: brown leather, black rubber, red rubber, tan, grey, white.
const LEG_COL: [Vec3; 6] = [vec3(0.115, 0.058, 0.030), vec3(0.022, 0.022, 0.025), vec3(0.230, 0.040, 0.025), vec3(0.330, 0.200, 0.095), vec3(0.120, 0.125, 0.130), vec3(0.500, 0.480, 0.430)];
/// Helmet and breastplate: copper, brass, steel, sea-worn green, black iron, white enamel.
const METAL_COL: [Vec3; 6] = [vec3(0.72, 0.32, 0.17), vec3(0.74, 0.50, 0.17), vec3(0.50, 0.51, 0.52), vec3(0.20, 0.40, 0.33), vec3(0.060, 0.060, 0.065), vec3(0.70, 0.68, 0.62)];
/// Window glass: smoke, gold, sea, rose, violet, ember.
const VISOR_COL: [Vec3; 6] = [Vec3::ONE, vec3(1.9, 1.15, 0.35), vec3(0.35, 1.35, 1.45), vec3(1.7, 0.60, 0.75), vec3(0.95, 0.55, 1.75), vec3(1.9, 0.55, 0.18)];
const HC: Vec3 = vec3(0.0, 1.618, -0.004);
const HR: f32 = 0.166;
/// Spun metal helmet with a round front window, two barred side windows, valve and hose fitting.
/// Solid behind the glass, so that a coarse mesh has no thin walls to tear.
fn helmet(p: Vec3, shape: usize) -> f32 {
    let c = p - HC;
    // The bell stands taller over the crown.
    let r = vec3(c.x, c.y * if shape == 4 { l(0.985, 0.86, smooth(0.0, 0.10, c.y)) } else { 0.985 }, c.z).length();
    let mut d = smax(r - HR - 0.0035, 1.484 - p.y, 0.004);
    d = smin(d, ((vec2(p.x, p.z + 0.006).length() - 0.110).abs() - 0.0090).max((p.y - 1.502).abs() - 0.0095) - 0.0015, 0.010);
    if shape == 1 { for x in [-0.062f32, 0.0, 0.062] { let w = (HR * HR - x * x).sqrt(); d = smin(d, vec2(c.x - x, (vec2(c.y, c.z).length() - w).max(-c.y - 0.02)).length() - 0.0075, 0.006); } }
    let mut port = |axis: Vec3, w: f32, bars: bool| {
        let t = c.dot(axis);
        if t < 0.0 { return; }
        let o = c - axis * t;
        let a = o.length();
        let lip = (HR * HR - w * w).sqrt();
        d = smax(d, (w - a).min(t - lip + 0.022), 0.004);
        d = smin(d, ((a - w - 0.0070).abs() - 0.0065).max((t - lip - 0.002).abs() - 0.0140) - 0.0012, 0.004);
        // Bolts round the frame.
        let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(axis);
        let k = (o.dot(up).atan2(o.dot(side)) / (std::f32::consts::TAU / 8.0)).round() * std::f32::consts::TAU / 8.0;
        let b = axis * (lip + 0.0150) + (side * k.cos() + up * k.sin()) * (w + 0.0070);
        d = smin(d, (c - b).length() - 0.0052, 0.0015);
        if bars { for x in [-0.4f32, 0.4] { d = d.min(((vec2(o.dot(side) - x * w, t - lip - 0.012)).length() - 0.0032).max(a - w - 0.003)); } }
    };
    port(vec3(0.0, -0.02, 1.0).normalize(), if shape == 2 { 0.096 } else { 0.078 }, shape == 3);
    port(vec3(0.985, 0.02, 0.17).normalize(), 0.046, true);
    port(vec3(-0.985, 0.02, 0.17).normalize(), 0.046, true);
    // Exhaust valve, air elbow at the back, lifting eye on the crown.
    d = smin(d, cap(p, HC + vec3(0.118, -0.085, 0.060), HC + vec3(0.150, -0.105, 0.085), 0.015, 0.018), 0.006);
    d = smin(d, cap(p, HC + vec3(-0.050, 0.020, -0.150), HC + vec3(-0.060, 0.000, -0.190), 0.017, 0.015), 0.008);
    let e = c - vec3(0.0, if shape == 4 { HR / 0.86 } else { HR } + 0.014, 0.0);
    smin(d, (vec2(vec2(e.x, e.y).length() - 0.013, e.z).length()) - 0.0040, 0.006)
}
/// What stands on the helmet: a brush, a fin, a brow lamp, twin fins.
fn crest(p: Vec3, kind: usize, shape: usize) -> f32 {
    let c = p - HC;
    let top = if shape == 4 { 0.188 } else { 0.168 };
    let a = c.z.atan2(c.y);
    let r = vec2(c.y, c.z).length();
    match kind {
        1 => { let h = 0.080 * smooth(1.25, 0.2, a.abs()); let tuft = 0.004 * ((a * 46.0).sin() + (r * 160.0 + a * 9.0).sin()); (c.x.abs() - 0.013 - 0.012 * smooth(top, top + 0.07, r) + tuft * 0.5).max(r - top - h - tuft).max(a.abs() - 1.2) * 0.7 }
        2 => { let h = 0.075 * smooth(0.6, -1.0, a) * smooth(-1.75, -1.0, a); (c.x.abs() - 0.0065).max(r - top - h).max((a + 0.55).abs() - 1.2) * 0.7 }
        3 => { let b = vec3(0.0, 0.128, 0.128); smin((c - b).length() - 0.027, cap(c, vec3(0.0, 0.10, 0.09), b, 0.024, 0.020), 0.006) }
        _ => { let q = vec3(c.x.abs(), c.y, c.z) - vec3(0.105, 0.118, -0.02); let f = vec2(q.dot(vec3(0.66, 0.75, 0.0)), q.z + 0.35 * q.dot(vec3(0.66, 0.75, 0.0))); (q.dot(vec3(0.75, -0.66, 0.0)).abs() - 0.0065).max((f / vec2(0.080, 0.055)).length() * 0.055 - 0.055) }
    }
}
/// Air tanks on the back: one or two, with a valve and straps.
fn tanks(p: Vec3, two: bool) -> f32 {
    let q = if two { vec3(p.x.abs() - 0.062, p.y, p.z) } else { p - Vec3::X * 0.045 };
    let r = if two { 0.050 } else { 0.060 };
    let mut d = cap(q, vec3(0.0, 1.11, -0.232), vec3(0.0, 1.34, -0.232), r, r);
    d = smin(d, cap(q, vec3(0.0, 1.38, -0.232), vec3(0.0, 1.435, -0.232), 0.016, 0.013), 0.008);
    for y in [1.14f32, 1.30] { d = smin(d, ((vec2(q.x, q.z + 0.232).length() - r - 0.003).abs() - 0.004).max((q.y - y).abs() - 0.011), 0.003); }
    d
}
fn scarf(p: Vec3) -> f32 {
    let ring = vec2(vec2(p.x, (p.z + 0.004) * 0.94).length() - 0.142, (p.y - 1.462 - 0.012 * p.z / 0.14) * 0.85).length() - 0.026 - 0.004 * ((p.x.atan2(p.z)) * 7.0 + p.y * 60.0).sin();
    let t = ((1.45 - p.y) / 0.24).clamp(0.0, 1.0);
    let q = p - vec3(0.070 + 0.018 * t, 0.0, 0.150 + 0.026 * (t * 3.0).sin());
    let tail = (q.x.abs() - 0.024 - 0.012 * t).max(q.z.abs() - 0.0085 - 0.003 * (q.x * 170.0).sin()).max((p.y - 1.335).abs() - 0.115) * 0.8;
    smin(ring, tail, 0.012)
}
fn cape(p: Vec3) -> f32 {
    let t = ((1.44 - p.y) / 0.86).clamp(0.0, 1.0);
    let half = l(0.150, 0.235, t.powf(0.7));
    let bend = -0.150 - 0.100 * smooth(0.0, 0.25, t) - 0.075 * t + 0.42 * p.x * p.x + 0.011 * (p.x * 46.0).cos() * smooth(0.05, 0.6, t);
    ((p.z - bend).abs() - 0.0085).max(p.x.abs() - half).max((p.y - 1.01).abs() - 0.43) * 0.72
}
/// Ribbed air hose from the helmet down to the belt.
fn hose(p: Vec3) -> f32 {
    let pt = |t: f32| { let (a, b, c, e) = (HC + vec3(-0.060, 0.0, -0.190), vec3(-0.075, 1.50, -0.290), vec3(-0.210, 1.28, -0.280), vec3(-0.150, 1.050, -0.150)); let u = 1.0 - t; a * u * u * u + b * 3.0 * u * u * t + c * 3.0 * u * t * t + e * t * t * t };
    let (mut d, mut at) = (9.0f32, 0.0);
    for k in 0..10 { let (a, b) = (pt(k as f32 / 10.0), pt((k + 1) as f32 / 10.0)); let e = cap(p, a, b, 0.0125, 0.0125); if e < d { d = e; let v = b - a; at = k as f32 + ((p - a).dot(v) / v.length_squared()).clamp(0.0, 1.0); } }
    d - 0.0020 * (at * 26.0).sin()
}

/// Builds the whole person. Detail 2 is for close-ups, 1 for sliders on the move, 0 for shadows and distant views.
pub fn build(p: &Params, detail: u8) -> Mesh {
    let mut out = Mesh::default();
    let (hd, body) = (Head::new(p), Body::new(p));
    let tone = skin_tone(p);
    let hair = HAIR_COL[p[HAIRC] as usize].lerp(vec3(0.42, 0.41, 0.40), smooth(0.62, 1.0, p[AGE]) * 0.55);
    let style = p[HAIR] as usize;
    let beard = p[BEARD] as usize;
    let dark = p[SKIN];
    let hf = |q: Vec3| hd.field(q);
    let paint = |q: Vec3, _n: Vec3| {
        let a = vec3(q.x.abs(), q.y, q.z);
        let mut c = tone;
        let near = |c: Vec3, r: f32| (-(a - c).length_squared() / (r * r)).exp();
        // Blood nearer the surface at cheeks, nose, ears and chin.
        let red = near(vec3(0.040, 1.578, 0.066), 0.022) * 0.55 + near(hd.nose, 0.016) * 0.60 + near(vec3(0.080, 1.600, -0.012), 0.026) * 0.55 + near(hd.chin, 0.018) * 0.20 + near(hd.eye + vec3(-0.004, -0.002, 0.012), 0.012) * 0.40;
        c *= Vec3::ONE.lerp(vec3(1.03, 0.85, 0.83), red * l(0.62, 0.36, dark));
        // Under the eyes.
        c *= Vec3::ONE.lerp(vec3(0.80, 0.70, 0.76), near(hd.eye + vec3(-0.002, -0.0125, 0.012), 0.010) * l(0.25, 0.75, p[AGE]));
        let mut gloss = l(0.50, 0.40, near(hd.nose, 0.020) + 0.6 * near(vec3(0.0, 1.655, 0.080), 0.030));
        // Lips.
        let t = a.x / hd.mw;
        let ln = hd.mouth_line(a.x);
        let taper = (1.0 - t * t).max(0.0).powf(0.55);
        let (up, lo) = (ln + hd.lip * 1.45 * taper - 0.0012 * (t * 5.0).cos() * (1.0 - t).max(0.0), ln - hd.lip * 1.75 * taper);
        let e = 0.0011;
        let lip = if a.z > 0.055 && t < 1.05 { smooth(up + e, up - e, a.y) * smooth(lo - e, lo + e, a.y) } else { 0.0 };
        let lc = tone.lerp(vec3(0.42, 0.10, 0.095), l(0.50, 0.28, dark)) * vec3(0.98, 0.72, 0.74);
        c = c.lerp(lc, lip * 0.85);
        gloss = l(gloss, 0.30, lip);
        if (a.y - ln).abs() < 0.0010 && t < 1.0 && a.z > 0.06 { c *= 0.42; }
        // Waterline and lash shadow round the eye.
        let al = hd.almond(a);
        if a.z > hd.eye.z && al > -0.0013 && a.y > hd.eye.y - 0.0006 { c = c.lerp(tone * 0.10, smooth(-0.0013, -0.0003, al) * 0.85); }
        else if a.z > hd.eye.z && al > -0.0022 { c = c.lerp(tone * vec3(0.62, 0.36, 0.34), smooth(-0.0022, -0.0002, al) * 0.75); }
        // Shaved scalp and stubble tint the skin.
        let sc = scalp(&hd, a);
        if sc > 0.0 { c = c.lerp(hair * 0.8 + tone * 0.12, sc * if style == 0 { 0.55 } else { 0.92 }); }
        let bd = chin_hair(&hd, a, if beard == 1 { 2 } else { beard });
        if beard > 0 { c = c.lerp(hair * 0.7 + tone * 0.25, bd * if beard == 1 { 0.50 } else { 0.72 }); }
        (c, M_SKIN, gloss)
    };
    let pick = |a: f32, b: f32, c: f32| [a, b, c][detail.min(2) as usize];
    let hh = pick(0.0085, 0.0040, 0.0021);
    let worn = p[HELMET] > 0.5;
    if !worn { net(vec3(-0.112, 1.375, -0.128), vec3(0.112, 1.765, 0.132), hh, &hf, paint, &mut out); }
    let bh = pick(0.0200, 0.0120, 0.0070);
    let coat = COAT_COL[p[COAT] as usize];
    let trim = LEG_COL[p[LEGS] as usize];
    let metal = METAL_COL[p[METAL] as usize];
    let gloss = [0.30, 0.27, 0.32, 0.58, 0.44, 0.22][p[METAL] as usize];
    let wr = body.wrist();
    let cuff = move |q: Vec3| q.y < wr.y + 0.030 && q.x.abs() > wr.x - 0.075 && q.y > 0.80;
    net(vec3(-0.42, 0.17, -0.24), vec3(0.42, 1.50, 0.30), bh, &|q| body.suit(q, p), |q, _| if cuff(q) { (trim, M_LEGS, 0.55) } else { (coat, M_COAT, 0.86) }, &mut out);
    let bolts = body.bolts(p);
    let mh = pick(0.0110, 0.0075, 0.0042);
    net(vec3(-0.19, 1.28, -0.21), vec3(0.19, 1.51, 0.23), mh, &|q| body.metalwork(q, p, &bolts), |_, _| (metal, M_METAL, gloss), &mut out);
    net(vec3(-0.25, 0.965, -0.22), vec3(0.25, 1.055, 0.27), mh, &|q| body.belt(q, p).0, |q, _| if body.belt(q, p).1 { (vec3(0.085, 0.088, 0.095), M_METAL, 0.62) } else { (trim, M_LEATHER, 0.5) }, &mut out);
    net(vec3(-0.19, -0.02, -0.15), vec3(0.19, 0.32, 0.24), bh * 0.8, &|q| body.boots(q), |q, _| if q.y < 0.026 { (vec3(0.10, 0.10, 0.105), M_METAL, 0.60) } else if q.z > 0.128 { (metal * 0.9, M_METAL, gloss + 0.12) } else { (trim, M_LEATHER, 0.46) }, &mut out);
    if worn {
        let shape = p[SHAPE] as usize;
        let accent = COAT_COL[p[ACCENT] as usize];
        net(vec3(-0.200, 1.480, -0.225), vec3(0.200, 1.865, 0.205), mh, &|q| helmet(q, shape), |_, _| (metal, M_METAL, gloss), &mut out);
        let kind = p[CREST] as usize;
        if kind > 0 { net(vec3(-0.20, 1.60, -0.29), vec3(0.20, 1.915, 0.27), mh * 0.9, &|q| crest(q, kind, shape), |q, _| match kind { 1 => (accent, M_CLOTH, 0.80), 3 if q.z > 0.140 => (vec3(0.95, 0.80, 0.50), M_METAL, 0.12), _ => (metal, M_METAL, gloss) }, &mut out); }
        match p[BACK] as usize {
            0 => {}
            3 => net(vec3(-0.26, 0.56, -0.40), vec3(0.26, 1.46, -0.10), pick(0.014, 0.009, 0.006), &cape, |_, _| (accent, M_CLOTH, 0.82), &mut out),
            n => net(vec3(-0.13, 1.03, -0.31), vec3(0.13, 1.46, -0.15), mh, &|q| tanks(q, n == 2), |_, _| (metal, M_METAL, gloss), &mut out),
        }
        if p[SCARF] > 0.5 { net(vec3(-0.20, 1.20, -0.20), vec3(0.20, 1.52, 0.23), mh, &scarf, |_, _| (accent, M_CLOTH, 0.82), &mut out); }
        net(vec3(-0.26, 1.02, -0.32), vec3(-0.02, 1.65, -0.11), mh, &hose, |_, _| (vec3(0.030, 0.030, 0.033), M_LEATHER, 0.55), &mut out);
        // Panes: shallow glass discs set in the frames.
        for (axis, w) in [(vec3(0.0, -0.02, 1.0), if shape == 2 { 0.0955 } else { 0.0775f32 }), (vec3(0.985, 0.02, 0.17), 0.0455), (vec3(-0.985, 0.02, 0.17), 0.0455)] {
            let axis = axis.normalize();
            let side = axis.cross(Vec3::Y).normalize();
            let up = side.cross(axis);
            let lip = (HR * HR - w * w).sqrt();
            let mut last: Vec<u32> = vec![];
            for r in 0..=5 { let f = r as f32 / 5.0; let ring: Vec<u32> = (0..=28).map(|k| { let a = k as f32 / 28.0 * std::f32::consts::TAU; let o = (side * a.cos() + up * a.sin()) * f; out.push(HC + axis * (lip + 0.012 - 0.010 * f * f) + o * w, (axis + o * 0.35).normalize(), VISOR_COL[p[VISOR] as usize], M_PANE, 0.05, side) }).collect();
                if r > 0 { for k in 0..28 { out.i.extend([last[k], ring[k], ring[k + 1], last[k], ring[k + 1], last[k + 1]]); } } last = ring; }
        }
    }
    let w = body.wrist();
    for s in [-1.0f32, 1.0] {
        let c = vec3(w.x * s, w.y - 0.075, w.z + 0.012);
        net(c - vec3(0.075, 0.125, 0.085), c + vec3(0.075, 0.115, 0.085), pick(0.0090, 0.0055, 0.0034), &|q| body.hands(q), |q, _| {
            // A gloss above 1 marks a glove: it still bends like a hand.
            if p[GLOVES] > 0.5 { return (trim, M_SKIN, 1.55); }
            let red = smooth(0.0, 0.10, w.y - 0.08 - q.y);
            (tone * Vec3::ONE.lerp(vec3(1.06, 0.80, 0.78), red * 0.6), M_SKIN, 0.55)
        }, &mut out);
    }
    if worn { return out; }
    eyes(&hd, EYE_COL[p[EYEC] as usize], &mut out);
    grow(&hd, p, hair, detail, &mut out);
    out
}
fn eyes(hd: &Head, iris: Vec3, out: &mut Mesh) {
    const SEG: usize = 40;
    let mut rng = Rng(77);
    let fibre: Vec<f32> = (0..SEG).map(|_| rng.range(0.65, 1.35)).collect();
    // Angles from the pupil's centre with doubled rings at each colour change.
    let rings: [(f32, u8); 13] = [(0.0, 0), (0.17, 0), (0.185, 1), (0.28, 1), (0.40, 2), (0.465, 3), (0.50, 4), (0.62, 4), (0.85, 4), (1.1, 4), (1.4, 4), (1.7, 4), (2.0, 4)];
    for s in [-1.0f32, 1.0] {
        let c = vec3(hd.eye.x * s, hd.eye.y, hd.eye.z);
        let first = (out.v.len() / FLOATS) as u32;
        for (a, kind) in rings {
            for k in 0..=SEG {
                let b = k as f32 / SEG as f32 * std::f32::consts::TAU;
                let f = fibre[k % SEG];
                let n = vec3(a.sin() * b.cos(), a.sin() * b.sin(), a.cos());
                // The cornea bulges a little.
                let r = hd.er + 0.0007 * smooth(0.55, 0.0, a);
                let col = match kind {
                    0 => Vec3::splat(0.003), 1 => iris * vec3(1.5, 1.35, 1.1) * f, 2 => iris * 1.15 * f, 3 => iris * 0.22,
                    _ => vec3(0.60, 0.56, 0.53).lerp(vec3(0.62, 0.34, 0.30), smooth(0.75, 1.35, a) * 0.7),
                } * (1.0 - 0.45 * smooth(-0.0010, 0.0036, n.y * r)); // shade from the upper lid
                out.push(c + n * r, n, col, M_EYE, 0.05, Vec3::X);
            }
        }
        let w = SEG as u32 + 1;
        for r in 0..rings.len() as u32 - 1 { for k in 0..SEG as u32 { let i = first + r * w + k; out.i.extend([i, i + w, i + w + 1, i, i + w + 1, i + 1]); } }
    }
}

// ---- hair --------------------------------------------------------------------
/// 1 where the scalp grows hair, fading across the hairline.
fn scalp(hd: &Head, a: Vec3) -> f32 {
    let x = a.x / hd.hw;
    // Height of the hairline as it runs from forehead past the ear to the nape.
    let front = 1.678 + 0.010 * smooth(0.020, 0.045, x) * (1.0 - smooth(0.050, 0.064, x)) - 0.052 * smooth(0.052, 0.074, x);
    let line = if a.z > 0.022 { front } else if a.z > -0.012 { l(1.632, front.min(1.640), (a.z + 0.012) / 0.034) } else { l(1.545, 1.632, smooth(-0.050, -0.012, a.z)) };
    let burn = smooth(0.012, 0.004, (a.z - 0.016).abs()) * smooth(1.592, 1.600, a.y) * smooth(0.066, 0.070, x);
    let ear = (a - vec3(0.080 * hd.hw, 1.600, -0.010)).length();
    let line = line + 0.0035 * ((a.z * 310.0).sin() + (a.x * 420.0 + a.y * 260.0).sin()) * 0.6;
    (smooth(line - 0.006, line + 0.013, a.y).max(burn * 0.8) * smooth(0.034, 0.042, ear.max(if a.y > 1.632 { 1.0 } else { 0.0 }))).clamp(0.0, 1.0)
}
/// Where each beard grows. 1 stubble, 2 short, 3 full, 4 moustache, 5 goatee.
fn chin_hair(hd: &Head, a: Vec3, kind: usize) -> f32 {
    if kind == 0 || a.y < 1.478 || a.z < 0.000 { return 0.0; }
    let ln = hd.mouth_line(a.x.min(hd.mw));
    let off_lip = smooth(1.0, 1.35, ((a.x / (hd.mw * 1.05)).powi(2) + ((a.y - ln) / (hd.lip * 1.9)).powi(2)).sqrt());
    let line = l(1.548, 1.590, smooth(0.028, 0.068, a.x));
    let jaw = smooth(line + 0.004, line - 0.004, a.y) * smooth(1.480, 1.496, a.y);
    let under = hd.nose.y - 0.0105;
    let tache = smooth(under + 0.001, under - 0.003, a.y) * smooth(ln, ln + 0.002, a.y) * smooth(hd.mw + 0.010, hd.mw + 0.002, a.x);
    let strip = smooth(hd.mw + 0.010, hd.mw + 0.004, a.x);
    let v = match kind { 4 => tache, 5 => tache.max(jaw * strip), _ => jaw.max(tache) };
    v * if a.y > ln - hd.lip * 2.2 || a.x < hd.mw { off_lip } else { 1.0 }
}
struct Cut { len: f32, n: usize, width: f32, curl: f32, lift: f32, fall: f32 }
fn grow(hd: &Head, p: &Params, hair: Vec3, detail: u8, out: &mut Mesh) {
    let mut rng = Rng(4021);
    let worn = p[HELMET] > 0.5;
    let style = p[HAIR] as usize;
    // Roots are spread evenly by area over the head that was just meshed.
    let skin = out.i.chunks(3).take_while(|t| out.v[t[0] as usize * FLOATS + 9] == M_SKIN).map(|t| [t[0], t[1], t[2]]).collect::<Vec<_>>();
    let pos = |i: u32| Vec3::from_slice(&out.v[i as usize * FLOATS..]);
    let nor = |i: u32| Vec3::from_slice(&out.v[i as usize * FLOATS + 3..]);
    let mut sum = vec![0.0f32];
    for t in &skin { let a = (pos(t[1]) - pos(t[0])).cross(pos(t[2]) - pos(t[0])).length() * 0.5; let c = (pos(t[0]) + pos(t[1]) + pos(t[2])) / 3.0; sum.push(sum[sum.len() - 1] + if c.y > 1.47 { a } else { 0.0 }); }
    let total = *sum.last().unwrap();
    let pick = |rng: &mut Rng| {
        let r = rng.f() * total;
        let k = sum.partition_point(|v| *v <= r).clamp(1, skin.len()) - 1;
        let (mut u, mut v) = (rng.f(), rng.f());
        if u + v > 1.0 { (u, v) = (1.0 - u, 1.0 - v); }
        let t = skin[k];
        (pos(t[0]) * (1.0 - u - v) + pos(t[1]) * u + pos(t[2]) * v, (nor(t[0]) * (1.0 - u - v) + nor(t[1]) * u + nor(t[2]) * v).normalize())
    };
    let mut roots: Vec<(Vec3, Vec3, u8)> = vec![];
    let cut = match style {
        1 => Cut { len: 0.020, n: 5200, width: 0.0011, curl: 0.0, lift: 0.75, fall: 0.25 },
        2 => Cut { len: 0.068, n: 6400, width: 0.0012, curl: 0.10, lift: 0.34, fall: 0.40 },
        3 => Cut { len: 0.095, n: 5200, width: 0.0014, curl: 0.06, lift: 0.34, fall: 0.10 },
        4 => Cut { len: 0.070, n: 5600, width: 0.0014, curl: 1.0, lift: 0.95, fall: 0.10 },
        5 => Cut { len: 0.185, n: 7200, width: 0.0013, curl: 0.12, lift: 0.0, fall: 1.0 },
        6 => Cut { len: 0.370, n: 7600, width: 0.0014, curl: 0.22, lift: 0.0, fall: 1.0 },
        7 => Cut { len: 0.110, n: 5000, width: 0.0014, curl: 0.05, lift: 0.10, fall: 0.0 },
        _ => Cut { len: 0.0, n: 0, width: 0.0, curl: 0.0, lift: 0.0, fall: 0.0 },
    };
    let share = [0.07, 0.45, 1.0][detail.min(2) as usize];
    let thicken = if detail == 0 { 3.5 } else { 1.0 };
    let mut tries = 0;
    let want = (cut.n as f32 * share) as usize;
    while roots.len() < want && tries < want * 12 { tries += 1; let (q, n) = pick(&mut rng); if rng.f() < scalp(hd, vec3(q.x.abs(), q.y, q.z)) { roots.push((q, n, 0)); } }
    let beard = p[BEARD] as usize;
    if beard >= 2 {
        let want = ([0, 0, 2600, 3400, 900, 1500][beard] as f32 * share) as usize;
        let (mut n0, mut tries) = (0, 0);
        while n0 < want && tries < want * 40 { tries += 1; let (q, n) = pick(&mut rng); if rng.f() < chin_hair(hd, vec3(q.x.abs(), q.y, q.z), beard) { roots.push((q, n, 1)); n0 += 1; } }
    }
    // Eyebrows and lashes are placed directly.
    let thick = l(0.0030, 0.0052, p[BROW]);
    for k in 0..(620.0 * share.max(0.7)) as usize {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let t = rng.f().powf(0.85);
        if t < 0.12 && rng.f() > 0.35 { continue; }
        let x = l(0.0125, 0.0530, t) * hd.hw;
        let y = 1.6262 + 0.0065 * (t * 2.3).sin() - 0.0045 * t * t + (rng.f() - 0.5) * thick * (1.15 - 0.85 * t);
        let mut q = vec3(x * s, y, 0.105);
        for _ in 0..24 { let d = hd.field(q); q.z -= d * 0.8; if d.abs() < 2e-4 { break; } }
        roots.push((q, vec3(0.3 * s, 0.1, 1.0).normalize(), 2));
    }
    for k in 0..76usize {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let upper = k % 4 < 3;
        let x = rng.range(-0.93, 0.97);
        let y = if upper { hd.open.y * 0.80 * (1.0 - x * x * f32::sqrt(f32::abs(x))) } else { -hd.open.y * 0.96 * (1.0 - x * x * f32::abs(x)) } + x * hd.open.x * hd.tilt;
        let d = vec2(x * hd.open.x, y);
        let r = hd.er + 0.0014;
        roots.push((hd.eye * vec3(s, 1.0, 1.0) + vec3(d.x * s, d.y, (r * r - d.length_squared()).max(0.0).sqrt()), vec3(x * 0.5 * s, if upper { 0.55 } else { -0.45 }, 1.0).normalize(), if upper { 3 } else { 4 }));
    }
    let knot = if worn { vec3(0.0, 1.725, -0.080) } else { vec3(0.0, 1.752, -0.050) };
    let part = 0.022;
    for (q0, n, kind) in roots {
        let mut q = q0;
        let side = if q.x >= 0.0 { 1.0 } else { -1.0 };
        let (len, wide, steps) = match kind {
            0 => (cut.len * rng.range(0.78, 1.08), cut.width, if cut.len > 0.15 { 14 } else if cut.len < 0.03 { 3 } else { 9 }),
            1 => ([0.0f32, 0.0, 0.010, 0.036, 0.013, 0.020][beard].min(if q0.y > hd.mouth.y && q0.x.abs() < hd.mw + 0.004 { 0.0035 + 0.5 * (q0.y - hd.mouth.y) } else { 1.0 }) * rng.range(0.7, 1.15), 0.0009, 5),
            2 => (rng.range(0.0050, 0.0085), 0.00036, 3),
            3 => (rng.range(0.0038, 0.0062) * (0.7 + 0.5 * (q0.x.abs() / hd.eye.x - 0.6).clamp(0.0, 1.0)), 0.00016, 3),
            _ => (rng.range(0.0018, 0.0028), 0.00012, 3),
        };
        // Sideburns and the hair over the ears stay short on short cuts.
        let len = if kind == 0 && matches!(style, 1..=3) { len.min(0.007 + 0.020 * smooth(1.60, 1.680, q.y) + 0.10 * smooth(1.680, 1.722, q.y)) } else { len };
        let step = len / steps as f32;
        let phase = rng.f() * std::f32::consts::TAU;
        let lock = ((q0.x * 90.0).sin() + (q0.z * 80.0 + q0.y * 60.0).sin()) * 0.5;
        let shade = rng.range(0.72, 1.28) * (1.0 + 0.22 * lock);
        let depth = rng.f();
        let mut last: Option<[u32; 2]> = None;
        let mut dir = n;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let out_n = { let e = 0.003; let f = |v: Vec3| hd.field(q + v); vec3(f(Vec3::X * e) - f(Vec3::X * -e), f(Vec3::Y * e) - f(Vec3::Y * -e), f(Vec3::Z * e) - f(Vec3::Z * -e)).normalize_or(n) };
            let flow = match kind {
                0 => match style {
                    1 => { let dn = smooth(1.735, 1.690, q.y); vec3(0.0, 0.1 - 1.1 * dn, if q0.z > 0.0 { 0.5 * (1.0 - dn) } else { -0.4 }) }
                    2 => { let s = if q0.x + (depth - 0.5) * 0.020 > part { 1.0 } else { -1.0 }; let dn = smooth(1.735, 1.690, q.y); vec3(s * (1.0 - dn), 0.05 - 1.1 * dn, 0.30 - 0.65 * t - 0.25 * dn) }
                    3 => vec3(0.10 * side, 0.0, -1.0),
                    4 => vec3((phase + t * 9.0).cos(), 0.35, (phase + t * 9.0).sin()),
                    5 | 6 => { let s = if q0.x + (depth - 0.5) * 0.014 > 0.004 { 1.0 } else { -1.0 }; vec3(s * (1.0 - t).powi(5) * 1.2, -1.0, -0.95 * (1.0 - t).powi(2)) }
                    _ => (knot - q).normalize_or(Vec3::Y),
                },
                1 => vec3(0.12 * side, -1.0, 0.25),
                2 => vec3(side, 0.55 - 1.1 * smooth(0.010, 0.046, q0.x.abs()), -0.25),
                3 => vec3(n.x * 0.9, 0.10 + t * 1.3, 1.0 - t * 0.5),
                _ => vec3(n.x, -0.8, 0.5),
            }.normalize();
            let (lift, fall, curl) = if kind == 0 { (cut.lift * if style < 4 { 0.25 + 0.75 * smooth(1.690, 1.735, q0.y) } else { 1.0 }, cut.fall, cut.curl) } else { (0.25, if kind == 1 { 0.5 } else { 0.0 }, if kind == 1 { 0.25 } else { 0.0 }) };
            let along = (flow - out_n * flow.dot(out_n)).normalize_or(flow);
            let w = if kind >= 2 { flow } else { (out_n * lift * (1.0 - t * 0.7) + along * (1.0 - lift * 0.6) - Vec3::Y * fall * t * t * 1.3).normalize_or(along) };
            let swirl = vec3((phase + t * 7.0 + lock * 2.0).sin(), (phase * 1.7 + t * 6.0).sin() * 0.5, (phase * 0.6 + t * 8.0).cos()) * curl * 0.55;
            dir = (dir * 0.45 + w * 0.75 + swirl).normalize_or(w);
            let s = dir.cross(out_n).normalize_or(Vec3::X);
            let tip = (1.0 - t * t * 0.85) * wide * thicken;
            let col = if kind >= 3 { hair * 0.25 } else { hair * shade * l(0.55, 1.10, t.sqrt() * 0.6 + depth * 0.4) };
            let nn = (out_n + s * 0.25 * (phase).sin()).normalize();
            let id = [out.push(q - s * tip, nn, col, M_HAIR, t, dir), out.push(q + s * tip, nn, col, M_HAIR, t, dir)];
            if let Some(o) = last { out.i.extend([o[0], o[1], id[1], o[0], id[1], id[0]]); }
            last = Some(id);
            q += dir * step;
            if worn && kind == 0 { let c = q - HC; if c.length() > HR - 0.010 { q = HC + c.normalize() * (HR - 0.010); } if q.y < 1.500 { break; } }
            if worn && kind == 1 && q.y < 1.490 { q.y = 1.490; }
            // Keep strands outside the head and shoulders.
            if kind < 2 {
                let clear = 0.0015 + 0.010 * depth * lift.min(0.5) + if kind == 0 && cut.len > 0.05 { 0.006 * depth * smooth(0.0, 0.35, t) } else { 0.0 };
                let d = hd.field(q).min(ell(q, vec3(0.0, 1.352, -0.020), vec3(0.215, 0.098, 0.105)));
                if d < clear { let e = 0.004; let f = |v: Vec3| hd.field(q + v).min(ell(q + v, vec3(0.0, 1.352, -0.020), vec3(0.215, 0.098, 0.105))); let g = vec3(f(Vec3::X * e) - f(Vec3::X * -e), f(Vec3::Y * e) - f(Vec3::Y * -e), f(Vec3::Z * e) - f(Vec3::Z * -e)).normalize_or(Vec3::Y); q += g * (clear - d); }
                if style == 7 && kind == 0 && q.distance(knot) < 0.012 { q = knot + (q - knot).normalize_or(Vec3::Y) * 0.012; }
            }
        }
    }
    if style == 7 {
        // Coil the knot itself.
        for k in 0..(900.0 * share) as usize {
            let (a, b) = (rng.f() * std::f32::consts::TAU, rng.range(-1.0, 1.0));
            let r = 0.026 * rng.range(0.85, 1.05);
            let shade = rng.range(0.7, 1.3);
            let mut last: Option<[u32; 2]> = None;
            for j in 0..=7 {
                let t = a + j as f32 * 0.22;
                let h = (b + 0.25 * (t * 2.0 + k as f32).sin()).clamp(-0.97, 0.97);
                let n = vec3(t.cos() * (1.0 - h * h).sqrt(), h, t.sin() * (1.0 - h * h).sqrt());
                let q = knot + vec3(0.0, 0.018, 0.0) + n * r * vec3(1.0, 0.85, 1.0);
                let d = vec3(-t.sin(), 0.0, t.cos());
                let s = d.cross(n).normalize_or(Vec3::Y) * 0.0014;
                let id = [out.push(q - s, n, hair * shade, M_HAIR, 0.5, d), out.push(q + s, n, hair * shade, M_HAIR, 0.5, d)];
                if let Some(o) = last { out.i.extend([o[0], o[1], id[1], o[0], id[1], id[0]]); }
                last = Some(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(p: &Params) -> Mesh {
        let m = build(p, 1);
        let n = (m.v.len() / FLOATS) as u32;
        assert!(m.v.iter().all(|v| v.is_finite()), "bad number for {p:?}");
        assert!(m.i.iter().all(|i| *i < n));
        for c in m.v.chunks(FLOATS) { assert!(c[1] > -0.02 && c[1] < 1.95 && c[0].abs() < 0.5 && c[2].abs() < 0.5, "vertex out at {:?} for {p:?}", &c[..3]); }
        m
    }
    #[test]
    fn close_up_build_time() {
        let t = std::time::Instant::now();
        let m = build(&DEFAULT, 2);
        println!("fine {} tris {:?}", m.i.len() / 3, t.elapsed());
        let t = std::time::Instant::now();
        let m = build(&DEFAULT, 1);
        println!("quick {} tris {:?}", m.i.len() / 3, t.elapsed());
        assert!(m.i.len() / 3 < 400_000);
    }
    #[test]
    fn every_choice_builds() {
        for (i, n) in CHOICES { for k in 0..n { let mut p = DEFAULT; p[i] = k as f32; assert!(check(&p).i.len() > 30_000); } }
    }
    #[test]
    fn extremes_build() {
        check(&[0.0; PARAMS]);
        let mut p = [1.0; PARAMS];
        for (i, n) in CHOICES { p[i] = n as f32 - 1.0; }
        check(&p);
        let mut r = Rng(5);
        for _ in 0..12 { let v: Vec<f32> = (0..PARAMS).map(|_| r.f() * 1.0).collect(); check(&clean(&v)); }
    }
    #[test]
    fn a_cape_hangs_straight() {
        let mut p = DEFAULT;
        p[BACK] = 3.0;
        let m = build(&p, 0);
        let x: Vec<f32> = m.v.chunks(14).filter(|c| c[9] > 7.5).map(|c| c[0]).collect();
        let (lo, hi) = x.iter().fold((9.0f32, -9.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
        assert!(x.len() > 100 && (lo + hi).abs() < 0.02 && hi > 0.2, "{lo} {hi}");
    }
    #[test]
    fn junk_is_cleaned() {
        let p = clean(&[f32::NAN, 9.0, -4.0]);
        assert_eq!((p[0], p[1], p[2]), (DEFAULT[0], 1.0, 0.0));
        let mut bare = DEFAULT;
        bare[HELMET] = 0.0;
        assert_eq!(clean(&bare)[HELMET], 1.0, "the helmet hides the face");
        assert_eq!(unpack(&pack(&p))[1], 1.0);
        assert_eq!(unpack("!"), DEFAULT);
        let mut big = [99.0; 60];
        big[HAIR] = 1e9;
        assert_eq!(clean(&big)[HAIR], 7.0);
    }
}
