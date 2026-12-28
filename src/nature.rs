//! Living things and rock: animals sculpted as distance fields, trees grown branch by branch.
use crate::human::{cap, ell, net, smax, smin, Mesh};
use crate::mesh::*;
use crate::util::*;
use glam::*;
use std::f32::consts::{PI, TAU};

/// What a point on an animal looks like.
pub(crate) struct Coat { pub col: Vec3, pub layer: f32, pub sway: f32, pub emi: f32 }
pub(crate) fn hide(col: Vec3, layer: f32) -> Coat { Coat { col, layer, sway: 0.0, emi: 0.0 } }
pub(crate) fn mirror(p: Vec3) -> Vec3 { vec3(p.x.abs(), p.y, p.z) }
pub(crate) fn blotch(p: Vec3, f: f32) -> f32 { let q = p * f; ((q.x + (q.y * 1.3).sin() * 1.1).sin() * (q.z * 1.1 + (q.x * 0.9).cos()).sin() + ((q.y * 1.7 + q.z * 0.6).sin() * (q.x * 1.9 - q.y).cos()) * 0.6) * 0.5 + 0.5 }

/// Meshes a field into the builder. Fur is grown as stacked shells that the shader thins into strands.
pub(crate) fn sculpt(m: &mut Mb, lo: Vec3, hi: Vec3, h: f32, f: &dyn Fn(Vec3) -> f32, look: impl Fn(Vec3, Vec3) -> Coat, fur: Option<(usize, f32)>) {
    let mut raw = Mesh::default();
    net(lo, hi, h, f, |_, _| (Vec3::ONE, 0.0, 0.0), &mut raw);
    let pts: Vec<(Vec3, Vec3)> = raw.v.chunks(crate::human::FLOATS).map(|c| (vec3(c[0], c[1], c[2]), vec3(c[3], c[4], c[5]))).collect();
    // Each triangle is textured from one side only; corners shared by two sides are split.
    let mut seen = std::collections::HashMap::new();
    let mut verts: Vec<(Vec3, Vec3, u8)> = vec![];
    let idx: Vec<u32> = raw.i.chunks(3).flat_map(|t| {
        let n = t.iter().map(|i| pts[*i as usize].1).sum::<Vec3>().abs();
        let side = if n.y > n.x && n.y > n.z { 1u8 } else if n.x > n.z { 0 } else { 2 };
        [t[0], t[1], t[2]].map(|i| *seen.entry((i, side)).or_insert_with(|| { let (p, n) = pts[i as usize]; verts.push((p, n, side)); verts.len() as u32 - 1 }))
    }).collect();
    let coats: Vec<Coat> = verts.iter().map(|(p, n, _)| look(*p, *n)).collect();
    let shells = fur.map_or(0, |f| f.0);
    for s in 0..=shells {
        let t = if shells == 0 { 0.0 } else { s as f32 / shells as f32 };
        let first = (m.v.len() / STRIDE) as u32;
        for ((p, n, side), c) in verts.iter().zip(&coats) {
            let furry = c.layer == FUR;
            let len = if furry { fur.unwrap_or((0, 0.0)).1 } else { 0.0 };
            // Hair lies back towards the tail and a little down.
            let q = *p + (*n * (1.0 - 0.35 * t) + vec3(0.0, -0.30, 0.55) * t) * len * t;
            m.mat = if furry { FUR + t * 0.9 } else { c.layer };
            m.emi = c.emi;
            m.sway = c.sway;
            m.col = c.col * if furry { 0.62 + 0.42 * t } else { 1.0 };
            let uv = m.scale * match side { 1 => p.xz(), 0 => vec2(p.z, p.y), _ => p.xy() };
            m.vert(q, *n, uv);
        }
        // Shells only where there is fur.
        for t in idx.chunks(3) { if s == 0 || t.iter().all(|i| coats[*i as usize].layer == FUR) { if s == 0 { m.i.extend(t.iter().map(|i| i + first)); } else { m.extra.extend(t.iter().map(|i| i + first)); } } }
    }
    m.sway = 0.0;
    m.emi = 0.0;
}
pub(crate) fn eye(m: &mut Mb, c: Vec3, r: f32) {
    for s in [-1.0f32, 1.0] { m.set(GLASS, vec3(0.030, 0.018, 0.010)); m.emi = 0.95; m.ball(vec3(c.x * s, c.y, c.z), Vec3::splat(r), 10); }
}

// ---- trees -------------------------------------------------------------------
struct Grow { bark: Vec3, tips: Vec<(Vec3, Vec3)> }
fn limb(m: &mut Mb, g: &mut Grow, rng: &mut Rng, a: Vec3, dir: Vec3, len: f32, r: f32, depth: u32, spread: f32, rise: f32) {
    let mut p = vec![a];
    let mut d = dir;
    for _ in 0..4 {
        d = (d + vec3(rng.range(-1.0, 1.0), rng.range(-0.6, 0.8) + rise, rng.range(-1.0, 1.0)) * 0.20).normalize();
        p.push(p[p.len() - 1] + d * len * 0.25);
    }
    m.set(BARK, g.bark);
    m.sway = if depth < 2 { 0.30 } else { 0.0 };
    let first = m.i.len();
    m.tube(&p, &[r, r * 0.88, r * 0.78, r * 0.70, r * 0.60], if r > 0.08 { 10 } else { 5 });
    if depth == 0 { let twig = m.i.split_off(first); m.extra.extend(twig); }
    if depth == 0 { for q in &p[1..] { g.tips.push((*q, d)); } return; }
    let n = 3;
    let turn = rng.range(0.0, TAU);
    for k in 0..n {
        let at = if k == 0 { 4 } else { 3 + (k % 2) };
        let t = turn + k as f32 * 2.3 + rng.range(-0.4, 0.4);
        let s = d.any_orthonormal_vector();
        let u = d.cross(s);
        let e = (d + (s * t.cos() + u * t.sin()) * spread * rng.range(0.75, 1.2)).normalize();
        let l = len * rng.range(0.62, 0.82);
        limb(m, g, rng, p[at], e, l, r * 0.58, depth - 1, spread, rise);
    }
}
/// Small folded leaves round every twig. Normals lean out from the crown so it shades as one mass.
fn leaves(m: &mut Mb, g: &Grow, rng: &mut Rng, per: usize, size: f32, puff: f32, a: Vec3, b: Vec3) {
    let mid = g.tips.iter().map(|t| t.0).sum::<Vec3>() / g.tips.len().max(1) as f32;
    for (c, d) in &g.tips { for n0 in 0..per {
        let o = vec3(rng.range(-1.0, 1.0), rng.range(-0.7, 0.9), rng.range(-1.0, 1.0));
        let q = *c + o * puff + *d * rng.range(0.0, puff);
        let dir = (o + *d * 0.6 + Vec3::Y * -0.15).normalize_or(Vec3::Y);
        let side = dir.cross(vec3(rng.range(-0.4, 0.4), 1.0, rng.range(-0.4, 0.4))).normalize_or(Vec3::X);
        let up = side.cross(dir).normalize();
        let far = n0 % 2 == 0;
        let l = size * rng.range(0.7, 1.25) * if far { 1.18 } else { 0.9 };
        let n = ((q - mid).normalize_or(Vec3::Y) * 0.75 + up * 0.5 + Vec3::Y * 0.35).normalize();
        let deep = ((q - mid).length() / 2.2).clamp(0.45, 1.0);
        m.set(LEAF, a.lerp(b, rng.f()) * deep);
        m.sway = 0.9;
        let v = [(q, 0.0, 0.0), (q + dir * l * 0.42 + side * l * 0.26 - up * l * 0.05, 0.42, 0.5), (q + dir * l, 1.0, 0.25), (q + dir * l * 0.42 - side * l * 0.26 - up * l * 0.05, 0.42, 0.0), (q + dir * l * 0.45 + up * l * 0.03, 0.45, 0.25)];
        let i = v.map(|(p, t, u)| m.vert(p, n, vec2(u, t * 0.5)));
        if far { &mut m.i } else { &mut m.extra }.extend([i[0], i[1], i[4], i[1], i[2], i[4], i[2], i[3], i[4], i[3], i[0], i[4]]);
    }}
}
fn flare(m: &mut Mb, bark: Vec3, r: f32, n: usize, out: f32) {
    m.set(BARK, bark);
    for k in 0..n { let a = TAU * k as f32 / n as f32 + 0.3 * (k as f32 * 2.7).sin(); let d = vec3(a.cos(), 0.0, a.sin()); m.tube(&[vec3(0.0, 0.75, 0.0) + d * r * 0.35, d * r * 1.1 + Vec3::Y * 0.16, d * (r + out * 0.6) - Vec3::Y * 0.10, d * (r + out) - Vec3::Y * 0.45], &[r * 0.55, r * 0.44, r * 0.30, r * 0.12], 7); }
}
/// Weathered rock: a field roughened by layered noise, with softer bands cut back.
pub(crate) fn rock(m: &mut Mb, lo: Vec3, hi: Vec3, h: f32, col: Vec3, seed: f32, f: &dyn Fn(Vec3) -> f32) {
    let g = |p: Vec3| {
        let q = p + vec3(seed, seed * 0.7, -seed);
        let n = blotch(q, 1.3) * 0.5 + blotch(q.zxy(), 3.1) * 0.28 + blotch(q.yzx(), 7.3) * 0.14;
        let band = ((p.y * 5.2 + blotch(q, 0.8) * 1.6).sin() * 0.5 + 0.5).powi(3);
        f(p) + (n - 0.45) * 0.34 + band * 0.06
    };
    m.scale = 0.42;
    sculpt(m, lo, hi, h, &g, |p, n| { let moss = smooth(0.62, 0.92, n.y) * blotch(p, 2.0); hide(col.lerp(vec3(0.62, 0.78, 0.45), moss * 0.6) * (0.80 + 0.35 * blotch(p, 1.1)), ROCK) }, None);
}

pub fn build(id: Id, m: &mut Mb) {
    let mut rng = Rng(id as u32 * 7919 + 13);
    match id {
        Id::BellTree => {
            // Broad coastal hardwood.
            let bark = vec3(0.78, 0.72, 0.66);
            let mut g = Grow { bark, tips: vec![] };
            flare(m, bark, 0.26, 6, 0.55);
            m.tube(&[vec3(0.0, -0.5, 0.0), vec3(0.02, 0.4, 0.0), vec3(0.10, 1.3, 0.05), vec3(0.06, 2.1, 0.10)], &[0.34, 0.25, 0.21, 0.19], 12);
            for k in 0..4 { let a = k as f32 * 1.65 + 0.3; limb(m, &mut g, &mut rng, vec3(0.06, 1.8 + 0.12 * k as f32, 0.10), vec3(a.cos() * 0.8, 0.85, a.sin() * 0.8).normalize(), 1.55, 0.125, 2, 0.75, 0.10); }
            leaves(m, &g, &mut rng, 7, 0.27, 0.36, vec3(0.62, 0.74, 0.42), vec3(0.95, 0.95, 0.50));
        }
        Id::Puffcap => {
            // Mangrove: arching prop roots under a low dense crown.
            let bark = vec3(0.66, 0.58, 0.52);
            let mut g = Grow { bark, tips: vec![] };
            m.set(BARK, bark);
            for k in 0..11 {
                let a = k as f32 * 2.4;
                let r = 0.7 + 0.75 * rng.f();
                let d = vec3(a.cos(), 0.0, a.sin());
                let y = 0.75 + 0.55 * rng.f();
                m.tube(&[vec3(0.0, y + 0.25, 0.0), d * r * 0.40 + Vec3::Y * (y + 0.12), d * r * 0.78 + Vec3::Y * y * 0.62, d * r - Vec3::Y * 0.05, d * r * 1.06 - Vec3::Y * 0.6], &[0.075, 0.060, 0.050, 0.042, 0.035], 6);
            }
            m.tube(&[vec3(0.0, 0.8, 0.0), vec3(0.06, 1.6, 0.0), vec3(-0.04, 2.3, 0.08)], &[0.17, 0.15, 0.12], 9);
            for k in 0..4 { let a = k as f32 * 1.6; limb(m, &mut g, &mut rng, vec3(0.0, 1.75 + 0.12 * k as f32, 0.04), vec3(a.cos(), 0.55, a.sin()).normalize(), 1.15, 0.085, 2, 0.85, 0.02); }
            leaves(m, &g, &mut rng, 7, 0.23, 0.30, vec3(0.42, 0.62, 0.36), vec3(0.66, 0.80, 0.42));
        }
        Id::FanTree => {
            // Wind-bent umbrella pine: bare trunk, flat top.
            let bark = vec3(1.02, 0.74, 0.56);
            let mut g = Grow { bark, tips: vec![] };
            flare(m, bark, 0.19, 5, 0.35);
            m.tube(&[vec3(0.0, -0.5, 0.0), vec3(0.10, 0.8, 0.0), vec3(0.34, 2.0, 0.08), vec3(0.42, 3.1, 0.12)], &[0.24, 0.18, 0.15, 0.12], 10);
            for k in 0..6 { let a = k as f32 * 1.1; limb(m, &mut g, &mut rng, vec3(0.40, 2.7 + 0.08 * k as f32, 0.12), vec3(a.cos(), 0.30, a.sin()).normalize(), 1.10, 0.065, 1, 0.55, 0.05); }
            leaves(m, &g, &mut rng, 34, 0.20, 0.30, vec3(0.40, 0.55, 0.38), vec3(0.62, 0.72, 0.42));
        }
        Id::RimeTree => {
            // Spruce with snow lying on its boughs.
            m.set(BARK, vec3(0.58, 0.50, 0.46));
            m.tube(&[vec3(0.0, -0.6, 0.0), vec3(0.03, 1.5, 0.0), vec3(0.0, 3.4, 0.03), vec3(0.0, 5.3, 0.0)], &[0.24, 0.17, 0.10, 0.02], 9);
            for w in 0..17 {
                let f = w as f32 / 16.0;
                let y = 0.75 + 4.4 * f;
                let r = 1.55 * (1.0 - f).powf(0.8) + 0.12;
                let n = 9 - (f * 4.0) as usize;
                for k in 0..n {
                    let a = TAU * k as f32 / n as f32 + w as f32 * 0.8 + rng.range(-0.2, 0.2);
                    let (d, s) = (vec3(a.cos(), 0.0, a.sin()), vec3(-a.sin(), 0.0, a.cos()));
                    let l = r * rng.range(0.82, 1.1);
                    let at = |t: f32| vec3(0.0, y, 0.0) + d * l * t - Vec3::Y * l * (0.34 * t - 0.10 * t * t * t);
                    m.set(BARK, vec3(0.5, 0.44, 0.40));
                    m.sway = 0.2;
                    m.tube(&[at(0.0), at(0.5), at(1.0)], &[0.022, 0.014, 0.004], 4);
                    let steps = (6.0 + l * 13.0) as usize;
                    for j in 1..=steps {
                        let t = j as f32 / steps as f32;
                        let wide = rng.range(0.55, 1.25) * 0.34 * (1.0 - t * 0.72) * (0.6 + 0.4 * (l / 1.5));
                        for q in [-1.0f32, 1.0] {
                            let c = at(t);
                            let tip = c + s * q * wide + d * wide * rng.range(0.4, 0.9) - Vec3::Y * rng.range(0.04, 0.13);
                            let b = c + d * 0.075;
                            m.set(LEAF, vec3(0.26, 0.40, 0.34).lerp(vec3(0.40, 0.54, 0.40), rng.f()));
                            m.sway = 0.3;
                            let nn = (Vec3::Y * 0.8 + d * 0.5).normalize();
                            let i = [m.vert(c, nn, vec2(0.0, 0.0)), m.vert(b, nn, vec2(0.1, 0.0)), m.vert(tip, nn, vec2(0.05, 0.4))];
                            if j % 2 == 0 { &mut m.i } else { &mut m.extra }.extend(i);
                            // Snow sits on the upper side and thins at the tips.
                            m.set(SAND, vec3(1.25, 1.45, 1.70));
                            m.sway = 0.3;
                            let up = Vec3::Y * 0.030;
                            let i = [m.vert(c + up, Vec3::Y, vec2(0.0, 0.0)), m.vert(b + up * 0.8, Vec3::Y, vec2(0.05, 0.0)), m.vert(c.lerp(tip, 0.72) + up * 0.6, nn, vec2(0.02, 0.05))];
                            if j % 2 == 0 { &mut m.i } else { &mut m.extra }.extend(i);
                        }
                    }
                }
            }
        }
        Id::Spire => rock(m, vec3(-1.3, -0.9, -1.3), vec3(1.3, 5.0, 1.3), 0.10, vec3(1.18, 1.0, 0.78), 3.7, &|p| {
            smin(cap(p, vec3(0.0, -0.8, 0.0), vec3(0.25, 3.7, 0.1), 0.85, 0.34), ell(p, vec3(0.30, 3.75, 0.1), vec3(0.72, 0.46, 0.62)), 0.35)
        }),
        Id::SaltSpire => rock(m, vec3(-1.7, -0.9, -1.7), vec3(1.7, 4.7, 1.7), 0.11, vec3(1.35, 0.84, 0.64), 8.1, &|p| {
            smin(cap(p, vec3(-0.3, -0.8, 0.0), vec3(-0.2, 3.5, 0.1), 0.80, 0.46), cap(p, vec3(0.75, -0.8, 0.35), vec3(0.70, 1.7, 0.30), 0.55, 0.32), 0.30)
        }),
        Id::Boulder => rock(m, vec3(-1.5, -0.9, -1.5), vec3(1.5, 1.6, 1.5), 0.085, vec3(0.95, 0.95, 0.92), 1.9, &|p| {
            smin(ell(p, vec3(0.0, 0.15, 0.0), vec3(1.05, 0.80, 0.85)), ell(p, vec3(0.45, 0.0, 0.5), vec3(0.60, 0.50, 0.55)), 0.25)
        }),
        Id::FireVent => {
            rock(m, vec3(-1.7, -0.9, -1.7), vec3(1.7, 1.9, 1.7), 0.09, vec3(0.42, 0.38, 0.37), 5.3, &|p| {
                let r = p.xz().length();
                smax(smax(p.y - 1.45, (r - 1.25 + p.y * 0.52) * 0.85, 0.2), -(vec2(r, 0.0).length() - 0.36).max(0.75 - p.y), 0.12)
            });
            m.set(GLASS, vec3(1.0, 0.24, 0.05));
            m.emi = 2.2;
            m.lathe(&[(0.44, 0.90), (0.0, 0.94)], 9, true, 0.0);
        }
        Id::Lampweed => {
            // Berry bush.
            let bark = vec3(0.62, 0.50, 0.42);
            let mut g = Grow { bark, tips: vec![] };
            for k in 0..6 { let a = k as f32 * 1.05; limb(m, &mut g, &mut rng, Vec3::ZERO, vec3(a.cos() * 0.6, 1.0, a.sin() * 0.6).normalize(), 0.46, 0.022, 1, 0.6, 0.05); }
            leaves(m, &g, &mut rng, 4, 0.12, 0.10, vec3(0.50, 0.66, 0.40), vec3(0.85, 0.85, 0.45));
            for (k, t) in g.tips.iter().enumerate() { if k % 4 == 0 { m.set(GLASS, vec3(0.75, 0.10, 0.05)); m.emi = 0.95; m.sway = 0.9; m.ball(t.0 + vec3(0.03, -0.05, 0.02), Vec3::splat(0.030), 7); m.ball(t.0 + vec3(-0.02, -0.08, -0.02), Vec3::splat(0.026), 7); } }
        }
        Id::Crab => {
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smax(ell(q, vec3(0.0, 0.27, 0.02), vec3(0.40, 0.17, 0.28)), 0.17 - q.y, 0.05);
                d = smin(d, ell(q, vec3(0.20, 0.36, 0.02), vec3(0.12, 0.05, 0.14)), 0.06);
                d += 0.006 * (q.x * 60.0).sin() * (q.z * 55.0).sin() * smooth(0.28, 0.36, q.y);
                for k in 0..4 {
                    let z = -0.10 + 0.11 * k as f32;
                    let lean = (k as f32 - 1.2) * 0.16;
                    let (a, b, c, e) = (vec3(0.30, 0.25, z), vec3(0.52, 0.40, z + lean * 0.8), vec3(0.70, 0.20, z + lean * 1.4), vec3(0.76, 0.0, z + lean * 1.6));
                    d = smin(d, cap(q, a, b, 0.040, 0.034).min(cap(q, b, c, 0.032, 0.022)).min(cap(q, c, e, 0.020, 0.006)), 0.012);
                }
                let (a, b, c) = (vec3(0.28, 0.25, -0.18), vec3(0.46, 0.29, -0.34), vec3(0.36, 0.28, -0.50));
                d = smin(d, cap(q, a, b, 0.045, 0.050), 0.02);
                d = smin(d, ell(q, c, vec3(0.085, 0.075, 0.125)), 0.03);
                d = smin(d, cap(q, c + vec3(-0.02, 0.025, -0.09), c + vec3(-0.09, 0.0, -0.23), 0.036, 0.007), 0.015);
                d = smin(d, cap(q, c + vec3(-0.03, -0.045, -0.08), c + vec3(-0.10, -0.03, -0.20), 0.024, 0.006), 0.010);
                smin(d, cap(q, vec3(0.075, 0.32, -0.23), vec3(0.085, 0.405, -0.28), 0.014, 0.018), 0.01)
            };
            m.scale = 4.2;
            sculpt(m, vec3(-0.85, -0.04, -0.80), vec3(0.85, 0.50, 0.60), 0.0135, &f, |p, n| {
                let q = mirror(p);
                let k = ((q.z + 0.10) / 0.11).round() as i32;
                let leg = smooth(0.36, 0.60, q.x) * if q.z < -0.28 { 0.0 } else { 1.0 };
                let c = vec3(0.62, 0.36, 0.22).lerp(vec3(0.32, 0.20, 0.15), blotch(p, 17.0)).lerp(vec3(1.0, 0.82, 0.62), smooth(0.1, -0.7, n.y) * 0.8);
                Coat { col: c.lerp(vec3(0.80, 0.30, 0.16), smooth(-0.40, -0.55, q.z) * 0.6), layer: SCALE, sway: leg * if (k + (p.x > 0.0) as i32) % 2 == 0 { 1.0 } else { -1.0 }, emi: 0.0 }
            }, None);
            eye(m, vec3(0.086, 0.415, -0.285), 0.022);
        }
        Id::Cinderback => {
            // Heavy ground lizard, like a monitor in volcanic colours.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 0.30, 0.05), vec3(0.20, 0.17, 0.50)), ell(q, vec3(0.0, 0.31, -0.35), vec3(0.17, 0.15, 0.24)), 0.10);
                d = smin(d, cap(q, vec3(0.0, 0.33, -0.50), vec3(0.0, 0.37, -0.76), 0.115, 0.085), 0.08);
                d = smin(d, ell(q, vec3(0.0, 0.385, -0.86), vec3(0.092, 0.070, 0.13)), 0.05);
                d = smin(d, ell(q, vec3(0.0, 0.355, -1.00), vec3(0.060, 0.042, 0.10)), 0.05);
                d = smin(d, ell(q, vec3(0.056, 0.432, -0.875), vec3(0.030, 0.020, 0.042)), 0.02);
                d = smax(d, -cap(q, vec3(0.0, 0.345, -1.12), vec3(0.075, 0.352, -0.86), 0.004, 0.003), 0.008);
                d = smin(d, cap(q, vec3(0.0, 0.29, 0.45), vec3(0.05, 0.13, 1.00), 0.135, 0.060), 0.10);
                d = smin(d, cap(q, vec3(0.05, 0.13, 1.00), vec3(-0.04, 0.05, 1.55), 0.060, 0.012), 0.05);
                for (z, w) in [(-0.34f32, 1.0f32), (0.36, 1.12)] {
                    let (a, b, c) = (vec3(0.13, 0.28, z), vec3(0.33, 0.235, z + 0.08 * w), vec3(0.36, 0.035, z - 0.04));
                    d = smin(d, cap(q, a, b, 0.082 * w, 0.058), 0.05);
                    d = smin(d, cap(q, b, c, 0.056, 0.038), 0.025);
                    for t in -2..=2 { let t = t as f32; d = smin(d, cap(q, c, c + vec3(0.034 * t, -0.018, -0.105 + 0.012 * t * t), 0.018, 0.007), 0.014); }
                }
                // Raised scutes in rows along the back.
                let back = smooth(0.33, 0.44, q.y) * smooth(0.95, 0.60, q.z) * smooth(-0.70, -0.55, q.z);
                d - 0.016 * back * ((q.z * 46.0).cos().max(0.0) * (q.x * 44.0).cos().max(0.0))
            };
            m.scale = 1.5;
            sculpt(m, vec3(-0.52, -0.05, -1.15), vec3(0.52, 0.58, 1.62), 0.0165, &f, |p, n| {
                let q = mirror(p);
                let leg = smooth(0.17, 0.34, q.x) * smooth(0.27, 0.05, q.y);
                let c = vec3(0.24, 0.215, 0.20).lerp(vec3(0.44, 0.33, 0.23), smooth(0.45, 0.72, blotch(p, 8.0))).lerp(vec3(0.72, 0.58, 0.42), smooth(0.0, -0.8, n.y));
                Coat { col: c, layer: SCALE, sway: leg * 1.4 * if (p.z > 0.0) == (p.x > 0.0) { 1.0 } else { -1.0 }, emi: 0.0 }
            }, None);
            eye(m, vec3(0.076, 0.428, -0.905), 0.017);
        }
        Id::Hopper => {
            // Long-eared jumper, between a hare and a jerboa.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 0.215, 0.06), vec3(0.092, 0.115, 0.145)), ell(q, vec3(0.0, 0.235, -0.07), vec3(0.070, 0.085, 0.090)), 0.06);
                d = smin(d, ell(q, vec3(0.0, 0.325, -0.165), vec3(0.050, 0.052, 0.068)), 0.045);
                d = smin(d, ell(q, vec3(0.0, 0.308, -0.222), vec3(0.029, 0.026, 0.034)), 0.028);
                d = smin(d, ell(q, vec3(0.030, 0.302, -0.185), vec3(0.022, 0.022, 0.030)), 0.02);
                // Ears.
                let e = q - vec3(0.050, 0.440, -0.110);
                let e = vec3(e.x * 0.94 - e.y * 0.24, e.y * 0.94 + e.x * 0.24, e.z - e.y * 0.20);
                let ear = smax(ell(e, Vec3::ZERO, vec3(0.030, 0.092, 0.012)), -ell(e, vec3(0.0, 0.004, -0.013), vec3(0.021, 0.080, 0.012)), 0.004);
                d = smin(d, ear, 0.016);
                // Folded hind legs, small forepaws.
                d = smin(d, ell(q, vec3(0.074, 0.150, 0.095), vec3(0.042, 0.080, 0.088)), 0.03);
                d = smin(d, cap(q, vec3(0.082, 0.090, 0.150), vec3(0.086, 0.030, 0.165), 0.026, 0.018), 0.02);
                d = smin(d, cap(q, vec3(0.086, 0.020, 0.170), vec3(0.082, 0.014, -0.010), 0.018, 0.013), 0.012);
                d = smin(d, cap(q, vec3(0.040, 0.190, -0.105), vec3(0.036, 0.018, -0.120), 0.024, 0.012), 0.02);
                smin(d, ell(q, vec3(0.0, 0.225, 0.205), vec3(0.028, 0.032, 0.030)), 0.02)
            };
            m.scale = 3.4;
            sculpt(m, vec3(-0.16, -0.02, -0.28), vec3(0.16, 0.56, 0.26), 0.0084, &f, |p, n| {
                let q = mirror(p);
                let mut c = vec3(0.92, 0.70, 0.50).lerp(vec3(0.60, 0.42, 0.30), blotch(p, 23.0) * 0.7).lerp(vec3(1.35, 1.25, 1.12), smooth(0.15, -0.6, n.y).max(smooth(0.19, 0.215, q.z)));
                c = c.lerp(vec3(0.24, 0.18, 0.15), smooth(0.49, 0.53, q.y));
                let inner = q.y > 0.37 && n.z < -0.5;
                if inner { c = vec3(1.0, 0.62, 0.52); }
                let leg = smooth(0.10, 0.0, q.y);
                let bare = inner || (q.z < -0.248);
                Coat { col: if q.z < -0.248 { vec3(0.30, 0.18, 0.16) } else { c }, layer: if bare { GLOVE } else { FUR }, sway: leg * if p.z > 0.0 { 1.0 } else { -0.8 }, emi: 0.0 }
            }, Some((6, 0.016)));
            eye(m, vec3(0.043, 0.338, -0.188), 0.0125);
        }
        Id::Stiltback => {
            // Tall marsh grazer: deep chest, long neck, hocked legs, short curved horns.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut d = smin(ell(q, vec3(0.0, 1.50, -0.30), vec3(0.235, 0.330, 0.400)), ell(q, vec3(0.0, 1.47, 0.32), vec3(0.225, 0.275, 0.420)), 0.18);
                d = smin(d, ell(q, vec3(0.0, 1.70, -0.32), vec3(0.090, 0.150, 0.230)), 0.12);
                d = smin(d, ell(q, vec3(0.110, 1.48, 0.55), vec3(0.120, 0.230, 0.190)), 0.10);
                let (a, b, c) = (vec3(0.0, 1.62, -0.55), vec3(0.0, 2.02, -0.86), vec3(0.0, 2.36, -0.98));
                d = smin(d, cap(q, a, b, 0.185, 0.115), 0.14);
                d = smin(d, cap(q, b, c, 0.115, 0.082), 0.07);
                d = smin(d, ell(q, vec3(0.0, 2.42, -1.06), vec3(0.085, 0.100, 0.130)), 0.06);
                d = smin(d, cap(q, vec3(0.0, 2.39, -1.12), vec3(0.0, 2.27, -1.36), 0.070, 0.050), 0.05);
                d = smin(d, ell(q, vec3(0.0, 2.245, -1.385), vec3(0.052, 0.046, 0.050)), 0.03);
                d = smax(d, -ell(q, vec3(0.030, 2.265, -1.425), vec3(0.010, 0.013, 0.016)), 0.008);
                d = smin(d, ell(q, vec3(0.058, 2.455, -1.105), vec3(0.026, 0.020, 0.040)), 0.02);
                // Ears and horns.
                let e = q - vec3(0.165, 2.455, -0.985);
                let e = vec3(e.x * 0.90 + e.y * 0.43, e.y * 0.90 - e.x * 0.43, e.z);
                d = smin(d, smax(ell(e, Vec3::ZERO, vec3(0.105, 0.040, 0.022)), -ell(e, vec3(0.01, 0.0, -0.022), vec3(0.075, 0.026, 0.016)), 0.006), 0.018);
                for (a, b, r0, r1) in [(vec3(0.045, 2.49, -1.02), vec3(0.085, 2.66, -0.97), 0.024, 0.019), (vec3(0.085, 2.66, -0.97), vec3(0.075, 2.82, -1.04), 0.019, 0.007)] { d = smin(d, cap(q, a, b, r0, r1), 0.010); }
                // Fore legs straight, hind legs with a hock.
                for (a, b, r0, r1, k) in [
                    (vec3(0.135, 1.36, -0.44), vec3(0.140, 0.78, -0.42), 0.098, 0.050, 0.10), (vec3(0.140, 0.78, -0.42), vec3(0.140, 0.12, -0.43), 0.050, 0.031, 0.02), (vec3(0.140, 0.12, -0.43), vec3(0.140, 0.035, -0.48), 0.036, 0.046, 0.02),
                    (vec3(0.140, 1.38, 0.52), vec3(0.150, 0.92, 0.42), 0.140, 0.076, 0.12), (vec3(0.150, 0.92, 0.42), vec3(0.150, 0.60, 0.66), 0.070, 0.044, 0.04), (vec3(0.150, 0.60, 0.66), vec3(0.150, 0.12, 0.57), 0.044, 0.031, 0.02), (vec3(0.150, 0.12, 0.57), vec3(0.150, 0.035, 0.52), 0.036, 0.046, 0.02),
                ] { d = smin(d, cap(q, a, b, r0, r1), k); }
                d = smin(d, cap(q, vec3(0.0, 1.60, 0.72), vec3(0.0, 1.20, 0.86), 0.034, 0.022), 0.03);
                d = smin(d, ell(q, vec3(0.0, 1.08, 0.88), vec3(0.036, 0.120, 0.036)), 0.02);
                smax(d, 0.004 - q.y, 0.006)
            };
            m.scale = 1.1;
            sculpt(m, vec3(-0.34, -0.03, -1.50), vec3(0.34, 2.90, 1.00), 0.0270, &f, |p, n| {
                let q = mirror(p);
                let mut c = vec3(0.74, 0.50, 0.32).lerp(vec3(0.50, 0.32, 0.21), smooth(0.40, 0.70, blotch(p, 3.4)) * 0.6);
                // Pale belly and rump, dark mane, face blaze and socks.
                c = c.lerp(vec3(1.20, 1.05, 0.86), smooth(0.0, -0.75, n.y) * smooth(1.0, 1.25, q.y));
                c = c.lerp(vec3(1.15, 1.02, 0.86), smooth(0.70, 0.80, q.z) * smooth(1.2, 1.35, q.y));
                c = c.lerp(vec3(0.20, 0.13, 0.10), smooth(0.045, 0.015, q.x) * smooth(0.3, 0.8, n.z.max(n.y)) * smooth(1.70, 1.85, q.y) * smooth(-0.40, -0.55, q.z));
                c = c.lerp(vec3(0.22, 0.15, 0.12), smooth(0.70, 0.45, q.y));
                let horn = q.y > 2.53;
                let hoof = q.y < 0.075;
                let nose = q.z < -1.395;
                let leg = smooth(1.25, 0.30, q.y);
                let pair = if (p.z > 0.0) == (p.x > 0.0) { 1.0 } else { -1.0 };
                Coat { col: if horn { vec3(0.70, 0.62, 0.50) * (0.8 + 0.3 * (q.y * 120.0).sin()) } else if hoof { vec3(0.20, 0.17, 0.15) } else if nose { vec3(0.22, 0.17, 0.16) } else { c }, layer: if horn { BARK } else if hoof || nose { GLOVE } else { FUR }, sway: leg * 3.0 * pair, emi: 0.0 }
            }, Some((6, 0.030)));
            eye(m, vec3(0.079, 2.452, -1.118), 0.0185);
        }
        Id::Skimmer => {
            // Long-winged seabird. The scene draws it at a third of this size.
            let f = |p: Vec3| {
                let mut d = ell(p, vec3(0.0, 0.0, 0.02), vec3(0.150, 0.145, 0.52));
                d = smin(d, ell(p, vec3(0.0, 0.055, -0.52), vec3(0.092, 0.092, 0.13)), 0.10);
                d = smin(d, cap(p, vec3(0.0, 0.045, -0.62), vec3(0.0, 0.020, -0.86), 0.036, 0.010), 0.03);
                smin(d, cap(p, vec3(0.0, 0.02, 0.45), vec3(0.0, 0.02, 0.72), 0.075, 0.030), 0.08)
            };
            m.scale = 1.3;
            sculpt(m, vec3(-0.2, -0.2, -0.92), vec3(0.2, 0.2, 0.80), 0.026, &f, |p, n| hide(if p.z < -0.66 { vec3(1.05, 0.62, 0.22) } else { vec3(1.25, 1.22, 1.16).lerp(vec3(0.52, 0.54, 0.58), smooth(0.2, 0.8, n.y) * smooth(-0.40, -0.2, p.z)) }, GLOVE), None);
            for s in [-1.0f32, 1.0] {
                // Coverts, then separate flight feathers.
                let lead = |t: f32| vec3(s * (0.08 + 2.45 * t), 0.03, -0.26 - 0.20 * (t * PI).sin() * 0.9 + 0.55 * t * t);
                for k in 0..22 {
                    let t = k as f32 / 21.0;
                    let a = lead(t);
                    let b = lead((t + 0.075).min(1.03));
                    let l = 0.62 * (1.0 - 0.28 * t) + if t > 0.75 { (t - 0.75) * 1.1 } else { 0.0 };
                    let back = vec3(s * (0.10 + 0.95 * t * t), -0.015, 1.0).normalize() * l;
                    m.set(GLOVE, vec3(0.95, 0.96, 0.98).lerp(vec3(0.16, 0.16, 0.19), smooth(0.62, 0.92, t)) * (0.92 + 0.08 * (k % 2) as f32));
                    let y = Vec3::Y * 0.004 * k as f32;
                    m.poly(&[a + y, b + y, b + back * 0.92 + y, a.lerp(b, 0.55) + back * 1.04 + y, a + back + y]);
                }
            }
            for k in -3..=3 { let x = k as f32; m.set(GLOVE, vec3(1.2, 1.2, 1.16)); let y = 0.02 + 0.003 * x; m.poly(&[vec3(x * 0.012, y, 0.55), vec3(x * 0.055 + 0.03, y, 1.02 - x.abs() * 0.02), vec3(x * 0.055 - 0.03, y, 1.02 - x.abs() * 0.02)]); }
            eye(m, vec3(0.075, 0.085, -0.57), 0.017);
        }
        Id::Moth => {
            // Butterfly with patterned wings.
            m.set(GLOVE, vec3(0.35, 0.26, 0.20));
            m.tube(&[vec3(0.0, 0.0, -0.075), vec3(0.0, 0.0, -0.03), vec3(0.0, 0.0, 0.02), vec3(0.0, -0.004, 0.10)], &[0.008, 0.013, 0.010, 0.003], 7);
            for s in [-1.0f32, 1.0] {
                m.set(GLOVE, vec3(0.25, 0.2, 0.16));
                m.tube(&[vec3(s * 0.004, 0.004, -0.075), vec3(s * 0.035, 0.018, -0.125)], &[0.0015, 0.0008], 3);
                for (c, rx, rz, a, col) in [(vec3(s * 0.070, 0.0, -0.035), 0.078, 0.046, -0.45f32, vec3(1.35, 0.72, 0.22)), (vec3(s * 0.055, -0.002, 0.040), 0.056, 0.044, 0.5, vec3(1.25, 0.82, 0.34))] {
                    let at = |r: f32, t: f32| { let (x, z) = (r * rx * t.cos(), r * rz * t.sin() * (1.0 + 0.10 * (t * 5.0).cos())); c + vec3(x * a.cos() - z * a.sin() * s, 0.0, x * a.sin() * s + z * a.cos()) };
                    for k in 0..12 {
                        let (t0, t1) = (TAU * k as f32 / 12.0, TAU * (k + 1) as f32 / 12.0);
                        m.set(GLOVE, col * (0.85 + 0.25 * (k % 2) as f32));
                        m.poly(&[c, at(0.80, t0), at(0.80, t1)]);
                        m.set(GLOVE, vec3(0.12, 0.09, 0.08));
                        m.poly(&[at(0.80, t0), at(1.0, t0), at(1.0, t1), at(0.80, t1)]);
                    }
                }
            }
        }
        Id::Fish => {
            // Reef fish: deep flank, forked tail, spined fin. Kind 4 sways it from head to tail.
            let f = |p: Vec3| {
                let mut d = ell(p, vec3(0.0, 0.0, -0.02), vec3(0.042, 0.088, 0.235));
                d = smin(d, ell(p, vec3(0.0, -0.006, -0.20), vec3(0.030, 0.045, 0.075)), 0.05);
                smin(d, cap(p, vec3(0.0, 0.0, 0.16), vec3(0.0, 0.0, 0.27), 0.030, 0.013), 0.05)
            };
            m.scale = 2.6;
            sculpt(m, vec3(-0.07, -0.12, -0.31), vec3(0.07, 0.12, 0.31), 0.0190, &f, |p, _| {
                let c = vec3(0.34, 0.44, 0.50).lerp(vec3(1.15, 1.18, 1.12), smooth(0.05, -0.045, p.y));
                let bar = smooth(0.35, 0.75, (p.z * 52.0).sin()) * smooth(-0.05, 0.03, p.y);
                Coat { col: c.lerp(vec3(0.16, 0.20, 0.24), bar * 0.7), layer: SCALE, sway: smooth(-0.15, 0.30, p.z), emi: 0.0 }
            }, None);
            let mut fin = |pts: &[Vec3], col: Vec3, sway: f32| { m.set(LEAF, col); m.sway = sway; m.poly(pts); };
            for k in 0..7 { let z = -0.10 + 0.036 * k as f32; let h = 0.060 - 0.006 * k as f32; fin(&[vec3(0.0, 0.072 - 0.004 * k as f32, z), vec3(0.0, 0.080 + h, z + 0.035), vec3(0.0, 0.070 - 0.005 * k as f32, z + 0.040)], vec3(1.0, 0.95, 0.9), 0.35); }
            for s in [-1.0f32, 1.0] {
                for k in 0..4 { let a = k as f32 * 0.035; fin(&[vec3(0.0, s * 0.008, 0.26), vec3(0.0, s * (0.135 - a), 0.41 - a * 0.9), vec3(0.0, s * (0.105 - a), 0.38 - a * 1.2)], vec3(0.9, 0.95, 1.0), 1.15); }
                fin(&[vec3(s * 0.038, -0.018, -0.09), vec3(s * 0.098, -0.055, 0.02), vec3(s * 0.075, -0.012, 0.00)], vec3(1.0, 1.0, 1.0), 0.2);
            }
            eye(m, vec3(0.029, 0.014, -0.205), 0.0125);
        }
        Id::Eel => {
            // Moray: heavy head, long ribbon fin, mottled skin.
            let f = |p: Vec3| {
                let mut d = cap(p, vec3(0.0, 0.0, -0.75), vec3(0.0, 0.0, 0.55), 0.098, 0.082);
                d = smin(d, cap(p, vec3(0.0, 0.0, 0.55), vec3(0.0, 0.0, 1.62), 0.082, 0.010), 0.04);
                d = smin(d, ell(p, vec3(0.0, 0.012, -0.92), vec3(0.075, 0.082, 0.16)), 0.06);
                d = smax(d, -cap(vec3(p.x.abs(), p.y, p.z), vec3(0.0, -0.018, -1.12), vec3(0.075, -0.012, -0.90), 0.006, 0.003), 0.008);
                let fin = (p.x.abs() - 0.008).max((p.y - 0.10).abs() - 0.075).max(-0.55 - p.z).max(p.z - 1.55);
                smin(d, fin, 0.02)
            };
            m.scale = 1.7;
            sculpt(m, vec3(-0.13, -0.13, -1.12), vec3(0.13, 0.20, 1.66), 0.0165, &f, |p, n| Coat { col: vec3(0.62, 0.50, 0.28).lerp(vec3(0.20, 0.15, 0.10), smooth(0.42, 0.60, blotch(p, 19.0))).lerp(vec3(0.95, 0.85, 0.62), smooth(-0.2, -0.9, n.y) * 0.6), layer: GLOVE, sway: 0.5 + 1.9 * smooth(-0.9, 0.8, p.z), emi: 0.0 }, None);
            m.sway = 0.5;
            for s in [-1.0f32, 1.0] { m.set(GLASS, vec3(0.05, 0.04, 0.03)); m.emi = 0.95; m.sway = 0.5; m.ball(vec3(s * 0.058, 0.052, -0.985), Vec3::splat(0.014), 8); }
        }
        Id::Ray => {
            // Giant ray, head towards -z. Wings are one swept surface; the shader flaps them.
            const SPAN: f32 = 2.6;
            let front = |a: f32| -0.95 + 1.50 * a.powf(1.75);
            let back = |a: f32| 1.10 - 0.72 * smooth(0.02, 0.50, a) + 0.36 * smooth(0.48, 1.0, a);
            let droop = |a: f32| -0.07 * a * a;
            let f = |p: Vec3| {
                let q = mirror(p);
                let a = (q.x / SPAN).min(1.0);
                let (z0, z1) = (front(a), back(a));
                let t = ((q.z - z0) / (z1 - z0).max(0.05)).clamp(0.0, 1.0);
                let foil = 1.75 * t.powf(0.55) * (1.0 - t).powf(0.80);
                let y = q.y - droop(a);
                let thick = 0.030 + (0.33 * (1.0 - a).powf(2.4) + 0.055 * (1.0 - a)) * foil * if y > 0.0 { 1.0 } else { 0.62 };
                let mut d = smax(y.abs() - thick, (z0 - q.z).max(q.z - z1).max(q.x - SPAN) * 0.75, 0.035);
                // Head between two furled lobes that funnel water into a wide mouth.
                d = smin(d, ell(q, vec3(0.0, 0.015, -0.72), vec3(0.50, 0.155, 0.34)), 0.12);
                let lobe = |v: Vec3| vec3(v.x * 1.5, v.y * 0.75, v.z);
                d = smin(d, cap(lobe(q), lobe(vec3(0.43, 0.0, -0.84)), lobe(vec3(0.45, -0.05, -1.16)), 0.125, 0.090), 0.07);
                d = smin(d, cap(lobe(q), lobe(vec3(0.45, -0.05, -1.16)), lobe(vec3(0.36, -0.11, -1.42)), 0.090, 0.040), 0.05);
                d = smax(d, -ell(q, vec3(0.0, -0.020, -1.06), vec3(0.335, 0.062, 0.20)), 0.030);
                // Tail root, a small back fin and claspers.
                d = smin(d, cap(q, vec3(0.0, 0.03, 0.85), vec3(0.0, 0.03, 1.45), 0.085, 0.036), 0.09);
                d = smin(d, smax(cap(q, vec3(0.0, 0.08, 0.98), vec3(0.0, 0.21, 1.20), 0.10, 0.035), q.x - 0.026, 0.012), 0.03);
                smin(d, ell(q, vec3(0.17, -0.02, 1.10), vec3(0.085, 0.032, 0.20)), 0.05)
            };
            m.scale = 9.0;
            sculpt(m, vec3(-2.72, -0.36, -1.52), vec3(2.72, 0.46, 1.52), 0.034, &f, |p, n| {
                let q = mirror(p);
                let a = (q.x / SPAN).min(1.0);
                let grain = blotch(p, 5.5);
                let mut top = vec3(0.115, 0.135, 0.155).lerp(vec3(0.21, 0.235, 0.25), 0.55 * grain);
                // Pale shoulder bands and a worn trailing edge, as on real mantas.
                let band = smooth(0.17, 0.04, (q.z + 0.42 - 0.62 * q.x).abs()) * smooth(0.12, 0.45, q.x) * smooth(1.35, 0.75, q.x);
                top = top.lerp(vec3(0.60, 0.63, 0.63), band * (0.50 + 0.35 * grain));
                top = top.lerp(vec3(0.34, 0.37, 0.38), smooth(0.14, 0.02, back(a) - q.z) * 0.6);
                let mut low = vec3(0.86, 0.86, 0.82).lerp(vec3(0.30, 0.33, 0.35), smooth(0.45, 0.95, a) * 0.85 + 0.20 * smooth(0.62, 0.8, blotch(p, 9.0)));
                // Five gill slits each side.
                let g = q.z + 0.42 + 0.30 * (q.x - 0.30);
                let slit = (0..5).map(|k| smooth(0.020, 0.006, (g - 0.105 * k as f32).abs())).fold(0.0f32, f32::max) * smooth(0.17, 0.21, q.x) * smooth(0.45, 0.40, q.x);
                low = low.lerp(vec3(0.10, 0.07, 0.07), slit);
                let mut c = low.lerp(top, smooth(-0.30, 0.10, n.y));
                if ell(q, vec3(0.0, -0.020, -1.06), vec3(0.345, 0.075, 0.23)) < 0.0 && q.z > -1.02 { c = vec3(0.030, 0.022, 0.024); }
                // A line of light organs along the wing: dark by day, faint blue at night.
                let line = (q.z - front(a) - 0.17).abs();
                let bead = smooth(0.030, 0.012, vec2(line, ((q.x * 5.2).fract() - 0.5) / 5.2).length()) * smooth(0.55, 0.75, q.x) * smooth(0.0, 0.4, n.y);
                Coat { col: c.lerp(vec3(0.35, 0.75, 0.85), bead * 0.7), layer: SCALE, sway: 0.0, emi: bead * 0.10 }
            }, None);
            m.set(SCALE, vec3(0.13, 0.15, 0.17));
            m.tube(&(0..12).map(|k| vec3(0.0, 0.03 - 0.0012 * (k * k) as f32, 1.36 + k as f32 * 0.25)).collect::<Vec<_>>(), &[0.042, 0.036, 0.031, 0.027, 0.023, 0.020, 0.017, 0.014, 0.011, 0.009, 0.006, 0.002], 8);
            m.set(IRON, vec3(0.02, 0.018, 0.016));
            for s in [-1.0f32, 1.0] { m.ball(vec3(s * 0.545, 0.045, -0.83), Vec3::splat(0.036), 10); }
        }
        Id::Plateback => {
            // Giant sea turtle.
            let f = |p: Vec3| {
                let q = mirror(p);
                let mut shell = smax(ell(q, vec3(0.0, 0.05, 0.25), vec3(1.05, 0.62, 1.35)), -0.10 - q.y, 0.10);
                shell = smin(shell, smax(ell(q, vec3(0.0, 0.0, 0.25), vec3(0.98, 0.32, 1.28)), q.y - 0.02, 0.05), 0.05);
                let ridge = |a: f32| (1.0 - (a.fract() - 0.5).abs() * 2.0).powi(6);
                shell += 0.030 * smooth(0.10, 0.3, q.y) * ridge(q.z * 1.55 + 0.2).max(ridge(q.x * 1.45 + 0.5));
                let mut d = cap(q, vec3(0.0, 0.02, -0.95), vec3(0.0, 0.10, -1.45), 0.24, 0.20);
                d = smin(d, ell(q, vec3(0.0, 0.12, -1.66), vec3(0.205, 0.180, 0.30)), 0.10);
                d = smin(d, ell(q, vec3(0.0, 0.06, -1.90), vec3(0.085, 0.085, 0.10)), 0.10);
                d = smax(d, -cap(q, vec3(0.0, 0.035, -2.02), vec3(0.17, 0.050, -1.66), 0.010, 0.006), 0.014);
                // Fore flippers sweep back like wings.
                let wing = |q: Vec3, a: Vec3, b: Vec3, c: Vec3, w: f32| { let g = vec3(q.x, (q.y + 0.02) * 2.9, q.z); let k = |v: Vec3| vec3(v.x, (v.y + 0.02) * 2.9, v.z); smin(cap(g, k(a), k(b), w * 0.85, w), cap(g, k(b), k(c), w, w * 0.22), 0.1) / 2.9 };
                d = smin(d, wing(q, vec3(0.60, -0.02, -0.70), vec3(1.45, -0.04, -0.95), vec3(2.45, -0.02, 0.10), 0.26), 0.06);
                d = smin(d, wing(q, vec3(0.55, -0.02, 1.15), vec3(0.95, -0.03, 1.55), vec3(1.15, -0.03, 2.05), 0.20), 0.05);
                d.min(shell)
            };
            m.scale = 0.75;
            sculpt(m, vec3(-2.7, -0.5, -2.1), vec3(2.7, 0.85, 2.3), 0.052, &f, |p, n| {
                let q = mirror(p);
                let shell = ell(q, vec3(0.0, 0.05, 0.25), vec3(1.08, 0.66, 1.38)) < 0.06 && q.z > -1.05;
                let c = if shell { vec3(0.42, 0.31, 0.17).lerp(vec3(0.72, 0.56, 0.30), blotch(p, 4.5)) } else { vec3(0.36, 0.38, 0.32).lerp(vec3(0.70, 0.68, 0.55), 0.6 * blotch(p, 9.0)) };
                hide(c.lerp(vec3(1.05, 0.96, 0.75), smooth(-0.2, -0.8, n.y)), SCALE)
            }, None);
            eye(m, vec3(0.185, 0.17, -1.74), 0.034);
        }
        _ => {}
    }
}
