//! Turns the simulation into instance lists, lights and a colour palette.
use crate::island::{Act, Biome, Deep, PropKind, Species};
use crate::mesh::{Id, ALL};
use crate::pose::{pose, Hold, Moves, Task};
use crate::{roadworks, util::*};
use crate::world::*;
use glam::*;

pub const INST: usize = 20;
#[derive(Clone, Copy)]
pub struct Look { pub tint: Vec3, pub emi: f32, pub anim: f32, pub phase: f32, pub dmg: f32, pub flash: f32 }
pub const PLAIN: Look = Look { tint: Vec3::ONE, emi: 1.0, anim: 0.0, phase: 0.0, dmg: 0.0, flash: 0.0 };
fn id_of(k: crate::island::Species) -> usize { crate::island::SPECIES.iter().position(|s| *s == k).unwrap_or(0) }
/// What `beasts.glsl` needs to move an animal, packed into one instance.
fn living(kind: f32, phase: f32, run: f32, strike: f32, head: f32, flash: f32, seed: f32, tint: Vec3) -> Look {
    let phase = if kind == 12.0 { phase.fract() } else { phase.rem_euclid(std::f32::consts::TAU * 2.0) };
    Look { anim: kind, phase, dmg: run.clamp(0.0, 2.0) + 4.0 * (64.0 + (strike.clamp(-1.0, 1.0) * 63.0).round()), flash: flash.clamp(0.0, 0.98) + 32.0 + (head.clamp(-1.0, 1.0) * 32.0).round(), emi: 1.0 + seed / 64.0, tint }
}
#[derive(Default)]
/// Instances by model. Those near the eye come first and are counted, so they can be drawn in full detail.
pub struct Batch(pub Vec<Vec<f32>>, pub Vec<i32>, pub Vec2, pub Vec<i32>);
impl Batch {
    pub fn new(eye: Vec2) -> Self { Batch(vec![vec![]; Id::Count as usize], vec![0; Id::Count as usize], eye, vec![0; Id::Count as usize]) }
    pub fn add(&mut self, id: Id, m: Mat4, l: Look) {
        let (a, b, c) = (m.row(0), m.row(1), m.row(2));
        self.0[id as usize].extend([a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w, c.x, c.y, c.z, c.w, l.tint.x, l.tint.y, l.tint.z, l.emi, l.anim, l.phase, l.dmg, l.flash]);
        // Order: within 18 m, within 38 m, the rest.
        let (d, k) = (vec2(a.w, c.w).distance(self.2), id as usize);
        if d < 18.0 { self.0[k].rotate_right(20); self.1[k] += 1; self.3[k] += 1; }
        else if d < 38.0 { let at = self.1[k] as usize * 20; self.0[k][at..].rotate_right(20); self.3[k] += 1; }
    }
}
pub struct Light { pub pos: Vec3, pub range: f32, pub col: Vec3 }
#[derive(Clone, Copy)]
pub struct Palette {
    pub sun_dir: Vec3, pub sun: Vec3, pub top: Vec3, pub hor: Vec3, pub glow: Vec3, pub night: f32,
    pub lift: Vec3, pub gamma: Vec3, pub gain: Vec3, pub sat: f32, pub expo: f32,
}
/// The player's own body as drawn: in full from outside, otherwise only its shadow and reflection.
pub struct Body { pub bones: [Mat4; crate::pose::BONES], pub model: Mat4, pub gait: Vec4, pub skin: Vec4, pub wear: Vec4, pub seen: bool, /// Which uploaded mesh it is: 0 the player, then friends by number.
    pub slot: usize }
/// Where the picture is taken from.
#[derive(Clone, Copy, PartialEq)]
pub enum Cam {
    Eyes,
    Shoulder,
    /// Yaw, pitch, distance around the raft.
    Orbit(Vec3),
    /// Character screen: yaw, pitch, distance, and the height looked at; `shift` slides the figure aside for the panel.
    Studio { at: Vec4, shift: Vec2 },
}
pub struct Scene {
    pub humans: Vec<Body>,
    /// Name tags: friend, place above their head in clip space, distance.
    pub tags: Vec<(u8, Vec3, f32)>,
    /// Tight shadow box: centre and half size.
    pub focus: Option<(Vec3, f32)>,
    pub main: Batch,
    pub held: Batch,
    pub ghost: Batch,
    pub ghost_ok: bool,
    /// Sheets of light, added to what is behind them.
    pub films: Batch,
    pub lights: Vec<Light>,
    pub cam: Vec3,
    pub view: Mat4,
    pub fov: f32,
    pub pal: Palette,
    pub beam: Option<(Vec3, Vec3)>,
    pub raft: Mat4,
    pub under: bool,
    pub outside: bool,
    pub cover: bool,
    /// How strongly the island's own weather is felt, 0 to 1.
    pub mood: f32,
}
/// Glaze colours the player can put on any piece.
pub const GLAZE: [Vec3; GLAZES] = [Vec3::ONE, Vec3::new(1.25, 0.62, 0.50), Vec3::new(0.50, 0.86, 1.20), Vec3::new(1.22, 0.95, 0.46), Vec3::new(0.62, 1.10, 0.66), Vec3::new(0.52, 0.50, 0.66)];

pub fn palette(w: &World) -> Palette {
    let t = w.day_t();
    let n = w.night();
    let f = ((t - 0.10) / 0.65).clamp(0.0, 1.0);
    let el = (f * std::f32::consts::PI).sin() * 0.78 + 0.05;
    let az = (f * 2.0 - 1.0) * 0.95;
    let day_dir = vec3(az.sin() * el.cos(), el.sin(), -az.cos() * el.cos());
    let moon = vec3(0.62, 0.44, -0.66).normalize();
    let low = 1.0 - smooth(0.10, 0.55, el); // golden near the horizon
    let is_day = t > 0.10 && t < 0.75;
    let day_i = smooth(0.0, 0.05, f) * smooth(1.0, 0.95, f);
    let sun = vec3(5.4, 4.5, 3.3).lerp(vec3(6.2, 2.5, 1.05), low) * day_i;
    let mix3 = |d: Vec3, k: Vec3, x: Vec3| d.lerp(k, low).lerp(x, n);
    let calm = 1.0 - w.storm * 0.82;
    Palette {
        sun_dir: if is_day { day_dir } else { moon },
        sun: if is_day { sun } else { vec3(0.30, 0.52, 0.66) * smooth(0.5, 1.0, n) } * calm,
        top: mix3(vec3(0.045, 0.24, 0.42), vec3(0.09, 0.12, 0.27), vec3(0.008, 0.016, 0.040)),
        hor: mix3(vec3(0.44, 0.66, 0.66), vec3(0.88, 0.40, 0.27), vec3(0.030, 0.075, 0.100)),
        glow: mix3(vec3(1.1, 0.85, 0.55), vec3(1.7, 0.62, 0.22), vec3(0.06, 0.12, 0.15)),
        night: n,
        lift: mix3(vec3(0.0, 0.012, 0.018), vec3(0.018, 0.004, 0.030), vec3(0.0, 0.012, 0.030)),
        gamma: mix3(vec3(1.02, 1.03, 1.0), vec3(1.04, 0.98, 1.0), vec3(0.96, 1.02, 1.08)),
        gain: mix3(vec3(1.03, 1.0, 0.95), vec3(1.07, 0.98, 0.92), vec3(0.94, 1.02, 1.08)),
        sat: mix3(Vec3::splat(1.04), Vec3::splat(1.08), Vec3::splat(1.06)).x,
        expo: mix3(Vec3::splat(0.74), Vec3::splat(0.86), Vec3::splat(1.55)).x,
    }
}
fn t3(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
fn piece_mat(q: i32, r: i32, l: i32) -> Mat4 { let c = center(q, r); t3(c.x, l as f32 * LEVEL_H, c.y) }
fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
fn edge_mat(e: &EdgeKey) -> Mat4 {
    let p = edge_mid(e);
    // Models run along x facing z, so turn z onto the edge normal.
    let n = dir_vec(e.3 as usize);
    t3(p.x, e.2 as f32 * LEVEL_H, p.y) * ry(n.x.atan2(n.y))
}
/// Turns 0 to 5 face the sides of the hex, 6 to 11 the corners between them.
fn rot_mat(r: u8) -> Mat4 { ry(-(30.0 + 30.0 * steps_of(r) as f32).to_radians()) }

/// `orbit` is an outside camera for the photo mode: yaw, pitch, distance.
pub fn build(w: &World, from: Cam, me: &crate::human::Params, crew: &[(u8, crate::human::Params)], aspect: f32) -> Scene {
    let orbit = match from { Cam::Orbit(o) => Some(o), Cam::Studio { at, .. } => Some(at.truncate()), _ => None };
    let studio = matches!(from, Cam::Studio { .. });
    let t = w.clock;
    let mut pal = palette(w);
    // The picture is drawn in the world's axes with the raft at the origin; the game thinks in the raft's own frame.
    let course = if studio { 0.0 } else { w.course };
    let turned = ry(course);
    let out = |p: Vec3| turned.transform_point3(p);
    let me_at = out(w.pos);
    let mood = w.isle.as_ref().map_or(0.0, |i| 1.0 - smooth(i.half - 26.0, i.half + 12.0, i.pos.distance(w.pos.xz())));
    if let Some(i) = &w.isle {
        let (top, hor, sun, sat) = match i.biome {
            Biome::Shelf => (vec3(1.30, 1.10, 1.04), vec3(1.06, 1.04, 1.10), vec3(0.88, 0.94, 1.02), 0.84),
            Biome::Shoals => (vec3(0.90, 0.92, 0.88), vec3(0.88, 0.90, 0.84), vec3(0.80, 0.82, 0.76), 0.80),
            Biome::Ribs => (vec3(1.0, 0.95, 0.90), vec3(1.05, 0.98, 0.88), vec3(1.04, 1.0, 0.92), 0.92),
            Biome::Howl => (vec3(0.70, 0.62, 0.86), vec3(0.60, 0.56, 0.80), vec3(0.80, 0.74, 0.92), 0.86),
            Biome::Sporefen => (vec3(0.92, 1.0, 0.92), vec3(0.88, 0.97, 0.90), vec3(0.88, 0.92, 0.84), 0.95),
            Biome::Emberfell => (vec3(1.05, 0.88, 0.80), vec3(0.92, 0.78, 0.70), vec3(0.92, 0.84, 0.76), 0.90),
            Biome::Frostmere => (vec3(1.25, 1.08, 1.02), vec3(1.05, 1.02, 1.06), vec3(0.86, 0.92, 1.00), 0.86),
            Biome::Redmesa | Biome::Sunlands => (vec3(1.08, 0.96, 0.88), vec3(1.10, 0.95, 0.84), vec3(1.08, 0.98, 0.88), 1.02),
            Biome::Crescent => (vec3(0.94, 1.04, 1.04), vec3(0.96, 1.05, 1.02), vec3(1.02, 1.0, 0.94), 1.05),
            Biome::Saltcrown => (vec3(1.05, 1.0, 0.98), vec3(1.06, 0.97, 0.92), vec3(1.04, 0.97, 0.92), 1.0),
            _ => (Vec3::ONE, Vec3::ONE, Vec3::ONE, 1.0),
        };
        pal.top *= Vec3::ONE.lerp(top, mood);
        pal.hor *= Vec3::ONE.lerp(hor, mood);
        pal.sun *= Vec3::ONE.lerp(sun, mood);
        pal.sat *= 1.0 + (sat - 1.0) * mood;
    }
    if studio {
        // Steady soft light from the side, whatever the time of day.
        pal = Palette { sun_dir: vec3(0.62, 0.50, 0.60).normalize(), sun: vec3(3.7, 3.55, 3.35), top: vec3(0.10, 0.22, 0.34), hor: vec3(0.42, 0.50, 0.50), glow: vec3(0.8, 0.6, 0.4), night: 0.0,
            lift: Vec3::ZERO, gamma: Vec3::ONE, gain: vec3(1.02, 1.0, 0.97), sat: 1.02, expo: 0.74 };
    }
    let pal = pal;
    let mut films = Batch::new(me_at.xz());
    let (mut main, mut held, mut ghost) = (Batch::new(me_at.xz()), Batch::new(me_at.xz()), Batch::new(me_at.xz()));
    let mut lights = vec![];
    let sea = 1.0 + w.storm * 0.9;
    let h = |x: f32, z: f32| wave_height(x + w.place.x, z + w.place.y, t) * sea - w.pool.map_or(0.0, |c| pool_dip((c - w.place - vec2(x, z)).length()));
    let (a, b, c, d) = (h(2.5, 0.0), h(-2.5, 0.0), h(0.0, 2.5), h(0.0, -2.5));
    let raft = t3(0.0, DECK_Y + (a + b + c + d) * 0.12, 0.0) * Mat4::from_rotation_z((a - b) * 0.045) * Mat4::from_rotation_x(-(c - d) * 0.045) * turned
        // Leans out of a turn and lifts its bow with speed.
        * Mat4::from_rotation_z(w.rudder * 0.022 * w.speed.clamp(0.0, 6.0) / 4.0) * Mat4::from_rotation_x(0.004 * w.speed.clamp(0.0, 7.0));
    let heart_glow = [0.0, 0.7, 1.2, 3.0][w.heart];
    let flick = |s: f32| 0.92 + 0.08 * (t * 7.0 + s * 3.0).sin() * (t * 3.1 + s).sin();
    const AMBER: Vec3 = Vec3::new(1.0, 0.52, 0.18);

    // Camps stand still on their island; everything else rides the raft.
    let camp = w.isle.as_ref().map_or(Vec2::ZERO, |i| i.at - w.place);
    let land_y = |l: i32| w.floor_y(l) + DECK_Y - l as f32 * LEVEL_H;
    let place = |m: Mat4, l: i32| if l >= LAND { t3(camp.x, land_y(l), camp.y) * m } else { raft * m };
    // Off the grid a piece has a place of its own.
    let stand = |o: &Pose, l: i32| { let m = t3(o[0], o[1], o[2]) * ry(o[3]); if l >= LAND { t3(camp.x, 0.0, camp.y) * m } else { raft * m } };
    // A loose piece keeps turn 0, which its model matrix undoes.
    let undo = ry(30f32.to_radians());
    for (k, tile) in &w.tiles {
        let land = k.2 >= LAND;
        let flow = w.flow_at(k.2);
        let loose = w.loose.get(&k.2);
        let m = loose.map_or_else(|| place(piece_mat(k.0, k.1, k.2), k.2), |o| stand(o, k.2) * if matches!(tile.item, Item::Rug | Item::Runner) { t3(0.0, 0.004 + 0.0015 * (k.2.rem_euclid(9)) as f32, 0.0) } else { Mat4::IDENTITY } * undo);
        if loose.is_some() && !studio && k.2 >= LAND && m.w_axis.truncate().distance(me_at) > 150.0 { continue; }
        let s = ((k.0 * 37 + k.1 * 91 + k.2 * 13) as f32 * 0.713).sin() * 0.06;
        let glaze = GLAZE[tile.glaze as usize % GLAZES];
        let look = Look { tint: glaze * (1.0 + s), dmg: (1.0 - tile.hp / tile.full()) * 0.85, ..PLAIN };
        let paint = Look { tint: glaze, ..PLAIN };
        let turn = ry((k.0 * 2 + k.1 * 3).rem_euclid(3) as f32 * std::f32::consts::TAU / 3.0);
        if loose.is_none() { main.add(Id::Deck, m * turn, look); }
        if loose.is_some() {}
        else if !land || w.tiles.contains_key(&(k.0, k.1, k.2 - 1)) { main.add(if k.2 == 0 { Id::Float } else { Id::Struts }, m, Look { tint: Vec3::ONE, ..look }); }
        else if let Some(i) = &w.isle {
            // On the ground: a stone footing, or posts where it falls away.
            let floor = m.w_axis.y;
            let c = center(k.0, k.1);
            let feet: Vec<(Vec2, f32)> = [0, 2, 4].map(|n| { let a = std::f32::consts::TAU * n as f32 / 6.0; let p = vec2(a.cos(), a.sin()) * (R - 0.14); (p, floor - i.local(c + p)) }).to_vec();
            if feet.iter().any(|f| f.1 > 0.55) {
                main.add(Id::Struts, m, Look { tint: Vec3::ONE, ..look });
                for (p, d) in feet { main.add(Id::Post, m * t3(p.x, 0.0, p.y) * Mat4::from_scale(vec3(1.0, d.max(0.2) + 0.25, 1.0)), PLAIN); }
            } else { main.add(Id::Footing, m, PLAIN); }
        }
        if tile.plated { main.add(Id::Plating, m, look); }
        match tile.item {
            Item::Heart => {
                if studio { continue; }
                main.add(Id::HeartBase, m, Look { dmg: if w.heart == 0 { 0.35 } else { 0.0 }, ..PLAIN });
                let y = if w.heart >= 2 { 4.28 } else { 1.12 };
                if w.heart < 2 { main.add(Id::HeartFrame, m, PLAIN); } else { main.add(Id::HeartTower, m, PLAIN); }
                if w.heart >= 3 { main.add(Id::HeartLens, m, PLAIN); }
                let r = [0.07, 0.13, 0.15, 0.20][w.heart];
                let f = flick(1.0);
                // The flame is a slowly turning ember cluster.
                main.add(Id::Ember, m * t3(0.0, y - r * 1.6, 0.0) * ry(t * 0.4) * Mat4::from_scale(Vec3::splat(r * 4.2 * f)), Look { emi: 0.6 + heart_glow, tint: vec3(1.0, 1.15, 1.2), ..PLAIN });
                lights.push(Light { pos: m.transform_point3(vec3(0.0, y + 0.1, 0.0)), range: 5.0 + w.heart as f32 * 3.0, col: AMBER * (1.2 + heart_glow * 5.0) * f });
            }
            Item::Ramp => main.add(Id::Ramp, m * rot_mat(tile.rot), paint),
            Item::Hammock => main.add(Id::Hammock, m * rot_mat(tile.rot), paint),
            Item::Nook => { main.add(Id::Nook, m * rot_mat(tile.rot), paint); lights.push(Light { pos: m.transform_point3(vec3(-0.1, 0.95, 0.0)), range: 3.0, col: AMBER * 0.6 }); }
            Item::Locker => main.add(Id::Locker, m * rot_mat(tile.rot), Look { emi: 0.4 + w.gear as f32 * 0.6, ..paint }),
            Item::Banner => main.add(Id::Banner, m * rot_mat(tile.rot), Look { anim: 1.0, phase: k.0 as f32, ..paint }),
            Item::Spinner => {
                main.add(Id::SpinPost, m, PLAIN);
                main.add(Id::SpinRotor, m * t3(0.0, 1.65, 0.0) * ry(t * (1.4 + w.storm * 4.0) + k.0 as f32), paint);
            }
            Item::Flare => {
                main.add(Id::Flare, m * rot_mat(tile.rot), Look { emi: 0.15 + tile.grow, ..PLAIN });
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 1.9, 0.0)), range: 6.0, col: vec3(1.0, 0.32, 0.14) * 3.0 * tile.grow });
            }
            Item::Still => {
                let r = rot_mat(tile.rot);
                main.add(Id::Still, m * r, PLAIN);
                main.add(Id::StillWater, m * t3(0.0, 0.52 + 0.08 * tile.grow, 0.0) * Mat4::from_scale(Vec3::splat(0.72 + 0.08 * tile.grow)), PLAIN);
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.3, 0.0)), range: 2.6, col: AMBER * 0.7 * flick(k.0 as f32) });
            }
            Item::Planter => {
                main.add(Id::Planter, m * rot_mat(tile.rot), PLAIN);
                let g = 0.25 + 0.75 * tile.grow;
                let pm = m * t3(0.0, 0.46, 0.0) * Mat4::from_scale(Vec3::splat(g));
                main.add(Id::Plant, pm, Look { anim: 1.0, phase: k.0 as f32 * 2.0, ..PLAIN });
                if tile.grow > 0.6 {
                    main.add(Id::Fruit, pm, Look { anim: 1.0, phase: k.0 as f32 * 2.0, emi: smooth(0.6, 1.0, tile.grow), ..PLAIN });
                }
            }
            Item::Lantern => {
                let lm = m * rot_mat(tile.rot);
                main.add(Id::Lantern, lm, Look { emi: flick(k.1 as f32), ..PLAIN });
                lights.push(Light { pos: lm.transform_point3(vec3(0.36, 1.40, 0.0)), range: 8.0, col: AMBER * 6.5 * flick(k.1 as f32) });
            }
            // The wheel always faces the bow.
            Item::Helm => {
                main.add(Id::Helm, m, paint);
                main.add(Id::Wheel, m * t3(0.0, 1.00, 0.14) * Mat4::from_rotation_x(-0.42) * Mat4::from_scale(Vec3::splat(0.80)) * Mat4::from_rotation_z(-w.rudder * 1.9), paint);
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 1.5, -0.2)), range: 2.6, col: AMBER * 0.7 });
            }
            Item::Sail => {
                main.add(Id::Mast, m, paint);
                // The yard swings to meet the wind.
                let wind = crate::util::spin(WIND, -w.course);
                let a = ((-wind.x).atan2(-wind.y) * 0.5).clamp(-0.85, 0.85);
                let set = w.sail.max(0.0);
                let full = set * w.draw_of_wind();
                main.add(Id::Yard, m * t3(0.0, 5.7, 0.0) * ry(a), paint);
                main.add(Id::Cloth, m * t3(0.0, 5.7, 0.0) * ry(a) * Mat4::from_scale(vec3(0.75 + 0.25 * set, 0.12 + 0.88 * set, (0.15 + 0.85 * full) * (1.0 + 0.06 * (t * 2.3 + k.0 as f32).sin()))), Look { anim: if set > 0.05 { 0.0 } else { 1.0 }, phase: k.0 as f32, ..paint });
            }
            Item::Engine => {
                let on = tile.grow > 0.0;
                let m = m * rot_mat(tile.rot);
                main.add(Id::Engine, m, Look { emi: if on { 0.7 + 1.6 * w.sail.max(0.0) * flick(k.1 as f32) } else { 0.05 }, ..paint });
                let turning = if on { w.speed * 2.2 } else { 0.0 };
                main.add(Id::Flywheel, m * t3(0.47, 0.62, 0.0) * Mat4::from_rotation_x(-t * turning), paint);
                if on { lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.6, 0.7)), range: 4.5, col: vec3(1.0, 0.40, 0.12) * (1.0 + 2.5 * w.sail.max(0.0)) }); }
            }
            Item::Bench => { main.add(Id::Bench, m * rot_mat(tile.rot), paint); lights.push(Light { pos: m.transform_point3(vec3(0.0, 1.3, 0.0)), range: 2.8, col: AMBER * 0.8 }); }
            Item::Kiln => { main.add(Id::Kiln, m * rot_mat(tile.rot), Look { emi: flick(k.0 as f32), ..paint }); lights.push(Light { pos: (m * rot_mat(tile.rot)).transform_point3(vec3(0.0, 0.5, 0.7)), range: 4.0, col: vec3(1.0, 0.40, 0.12) * 2.2 * flick(k.0 as f32) }); }
            Item::Galley => { main.add(Id::Galley, m * rot_mat(tile.rot), Look { emi: flick(k.1 as f32), ..paint }); lights.push(Light { pos: (m * rot_mat(tile.rot)).transform_point3(vec3(0.0, 0.4, 0.7)), range: 3.0, col: vec3(1.0, 0.42, 0.14) * 1.4 }); }
            Item::Mill => { main.add(Id::Mill, m, paint); main.add(Id::MillRotor, m * t3(0.0, 1.05, 0.0) * ry(t * (1.8 + w.storm * 4.0) + k.0 as f32), PLAIN); }
            Item::Condenser => { main.add(Id::Condenser, m * rot_mat(tile.rot), Look { emi: 0.15 + flow * (0.4 + 0.12 * tile.grow), ..paint }); }
            Item::Hothouse => { main.add(Id::Hothouse, m * rot_mat(tile.rot), Look { emi: 0.10 + flow * (0.35 + tile.grow / 6.0), ..PLAIN }); lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.9, 0.0)), range: 3.4, col: vec3(1.0, 0.65, 0.85) * 1.6 * flow }); }
            Item::Dredge => main.add(Id::Dredge, m * rot_mat(tile.rot) * t3(0.0, 0.015 * flow * (t * 11.0).sin(), 0.0), paint),
            Item::ArcLamp => { let on = tile.grow * (0.94 + 0.06 * (t * 21.0).sin()); main.add(Id::ArcLamp, m, Look { emi: 0.05 + on, ..PLAIN }); lights.push(Light { pos: m.transform_point3(vec3(0.0, 2.05, 0.0)), range: 13.0, col: vec3(0.72, 0.92, 1.0) * 11.0 * on }); }
            Item::Crate => main.add(Id::Crate, m * rot_mat(tile.rot), paint),
            Item::Hold => main.add(Id::Hold, m * rot_mat(tile.rot), paint),
            Item::Table => main.add(Id::Table, m * rot_mat(tile.rot), paint),
            Item::Fern => main.add(Id::Fern, m, Look { anim: 1.0, phase: k.0 as f32, ..paint }),
            Item::Campfire => {
                main.add(Id::Campfire, m * rot_mat(tile.rot), PLAIN);
                let f = flick(k.0 as f32 * 1.7 + k.1 as f32);
                for n in 0..7 {
                    let s = (t * (1.3 + 0.13 * n as f32) + n as f32 * 0.37).fract();
                    let a = n as f32 * 2.4 + t * 0.6;
                    main.add(Id::Flame, m * t3(a.cos() * 0.10 * (1.0 - s), 0.12 + 0.42 * s, a.sin() * 0.10 * (1.0 - s)) * ry(a) * Mat4::from_scale(vec3(1.0 - 0.8 * s, 1.0 - 0.35 * s, 1.0 - 0.8 * s) * (0.75 + 0.25 * f)), Look { emi: 2.6 - 1.6 * s, ..PLAIN });
                }
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.7, 0.0)), range: 9.0, col: vec3(1.0, 0.42, 0.14) * 7.5 * f });
            }
            Item::Bed => main.add(Id::Bed, m * rot_mat(tile.rot), paint),
            Item::Garden => {
                main.add(Id::Garden, m * rot_mat(tile.rot), paint);
                let g = 0.18 + 0.52 * tile.grow;
                for (n, (x, z)) in [(-0.34, -0.40), (0.30, -0.42), (-0.42, 0.02), (0.08, 0.0), (0.46, 0.04), (-0.28, 0.42), (0.32, 0.40)].into_iter().enumerate() {
                    let pm = m * rot_mat(tile.rot) * t3(x, 0.28, z) * ry(n as f32 * 2.1) * Mat4::from_scale(Vec3::splat(g * (0.9 + 0.2 * ((n * 7 % 5) as f32 / 5.0))));
                    let look = Look { anim: 1.0, phase: k.0 as f32 * 2.0 + n as f32, ..PLAIN };
                    main.add(Id::Plant, pm, look);
                    if tile.grow > 0.6 { main.add(Id::Fruit, pm, Look { emi: smooth(0.6, 1.0, tile.grow), ..look }); }
                }
            }
            Item::Chair => main.add(Id::Chair, m * rot_mat(tile.rot), paint),
            Item::Shelf => main.add(Id::Shelf, m * rot_mat(tile.rot), paint),
            Item::SternLamp => { let f = flick(k.1 as f32 + 0.8); main.add(Id::SternLamp, m * rot_mat(tile.rot), Look { emi: f, ..PLAIN }); lights.push(Light { pos: m.transform_point3(vec3(0.0, 2.1, 0.0)), range: 12.0, col: AMBER * 9.0 * f }); }
            Item::LampPost => { let f = flick(k.1 as f32 + 0.5); main.add(Id::LampPost, m * rot_mat(tile.rot), Look { emi: f, ..PLAIN }); lights.push(Light { pos: m.transform_point3(vec3(0.0, 2.46, 0.0)), range: 11.0, col: AMBER * 9.0 * f }); }
            Item::FlowerBed => main.add(Id::FlowerBed, m * rot_mat(tile.rot), Look { anim: 1.0, phase: k.0 as f32, ..PLAIN }),
            Item::Fountain => {
                main.add(Id::Fountain, m * rot_mat(tile.rot), PLAIN);
                for n in 0..18 {
                    // Drops leap from the top and fall into the bowl; some run over its lip.
                    let s = (t * 0.9 + n as f32 / 18.0).fract();
                    let a = n as f32 * 2.4;
                    let p = if n % 3 == 0 { vec3(a.cos() * (0.42 + 0.14 * s), 1.07 - 0.66 * s * s, a.sin() * (0.42 + 0.14 * s)) } else { vec3(a.cos() * 0.26 * s, 1.30 + 0.62 * s - 0.88 * s * s, a.sin() * 0.26 * s) };
                    main.add(Id::Bubble, m * Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(0.030)), Look { tint: vec3(0.9, 1.1, 1.15), ..PLAIN });
                }
            }
            Item::Statue => { main.add(Id::Statue, m * rot_mat(tile.rot), paint); lights.push(Light { pos: (m * rot_mat(tile.rot)).transform_point3(vec3(0.42, 2.55, 0.30)), range: 4.5, col: AMBER * 1.8 }); }
            Item::Winch => {
                main.add(Id::Winch, m * rot_mat(tile.rot), paint);
                main.add(Id::Platform, m * t3(0.0, 0.07 - tile.grow, 0.0), PLAIN);
                main.add(Id::Rope, m * t3(0.0, 2.50 - tile.grow, 0.0) * Mat4::from_scale(vec3(1.0, 0.56 + tile.grow, 1.0)), PLAIN);
            }
            Item::DrillRig => {
                let on = if flow > 0.05 { 1.0 } else { 0.0 };
                main.add(Id::DrillRig, m * rot_mat(tile.rot) * t3(0.0, 0.006 * on * (t * 31.0).sin(), 0.0), Look { emi: 0.3 + flow, ..paint });
                main.add(Id::DrillBit, m * t3(0.0, -0.10 + 0.10 * on * (t * 1.1).sin(), 0.0) * ry(t * 7.0 * on), PLAIN);
            }
            Item::Cart => { let m = m * rot_mat(tile.rot); main.add(Id::Cart, m, paint); if tile.bag.as_ref().is_some_and(|b| !b.empty()) { main.add(Id::CartLoad, m, PLAIN); } }
            Item::Smelter => {
                let (hot, f) = (if tile.grow > 0.0 { 1.0 } else { 0.3 }, flick(k.2 as f32));
                main.add(Id::Smelter, m * rot_mat(tile.rot), Look { emi: hot * f, ..paint });
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.5, 0.75)), range: 6.0, col: vec3(1.0, 0.42, 0.14) * 5.0 * hot * f });
            }
            Item::None => {}
            Item::TideGate => {
                let m = m * rot_mat(tile.rot);
                main.add(Id::GateNew, m, Look { emi: if tile.grow >= 1.0 { 1.0 } else { 0.0 }, ..paint });
                if tile.grow >= 1.0 { shine(&mut main, &mut films, &mut lights, m, roadworks::NEW_MID, 0.85, w, t); }
            }
            Item::BaseStone => {
                let level = if k.2 >= LAND { w.base().map_or(1, |b| b.2.level as usize) } else { 0 };
                let (m, f) = (m * rot_mat(tile.rot), flick(k.2 as f32));
                main.add(Id::BaseStone, m, Look { emi: f, ..paint });
                for n in 0..level.min(5) { let y = roadworks::band(n); let r = (0.36 - 0.10 * y) / 0.332; main.add(Id::BaseBand, m * t3(0.0, y, 0.0) * Mat4::from_scale(vec3(r, 1.0, r)), Look { emi: 0.75 + 0.25 * (t * 1.3 - n as f32 * 0.8).sin(), ..PLAIN }); }
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 1.45, 0.0)), range: 7.0 + level as f32, col: AMBER * (3.0 + level as f32 * 1.1) * f });
            }
            _ => {
                let m = m * rot_mat(tile.rot);
                let ph = k.0 as f32 * 1.7 + k.1 as f32 + k.2 as f32 * 0.37;
                let sways = matches!(tile.item, Item::Vase | Item::PottedTree | Item::Hedge | Item::Ivy | Item::Parasol);
                main.add(item_id(tile.item), m, Look { anim: if sways { 1.0 } else { 0.0 }, phase: ph, ..paint });
                furnish(&mut main, tile.item, m, paint, t, ph, tile.grow, w);
                let f = flick(ph);
                let glow = match tile.item {
                    Item::Candles => Some((vec3(0.0, 0.30, 0.0), 4.5, AMBER * 2.6 * f)), Item::Desk => Some((vec3(0.46, 1.0, -0.1), 3.0, AMBER * 1.2 * f)), Item::WallLamp => Some((vec3(0.0, 0.1, 0.30), 7.0, AMBER * 4.6 * f)),
                    Item::StoneLamp => Some((vec3(0.0, 0.95, 0.0), 7.0, AMBER * 4.8 * f)), Item::Brazier => Some((vec3(0.0, 1.1, 0.0), 9.0, vec3(1.0, 0.42, 0.14) * 7.5 * f)), Item::Fireplace => Some((vec3(0.0, 0.55, 0.45), 8.0, vec3(1.0, 0.42, 0.14) * 6.0 * f)),
                    Item::MineLamp => Some((vec3(0.0, 1.5, 0.22), 9.0, vec3(1.0, 0.70, 0.38) * 5.6 * f)), Item::StringLights => Some((vec3(0.0, 1.7, 0.0), 8.0, vec3(1.0, 0.72, 0.42) * 5.0)), Item::FishTank => Some((vec3(0.0, 0.3, 0.2), 2.6, vec3(0.2, 0.8, 0.9) * 0.9)), _ => None,
                };
                if let Some((p, range, col)) = glow { lights.push(Light { pos: m.transform_point3(p), range, col }); }
            }
        }
        if tile.steel { main.add(Id::Armour, m, paint); }
        if tile.canopy { main.add(roof_id(tile.roof), m, paint); }
    }
    for (e, k) in &w.edges {
        let look = Look { tint: GLAZE[w.glazes.get(e).copied().unwrap_or(0) as usize % GLAZES], ..PLAIN };
        let m = w.loose.get(&e.2).map_or_else(|| place(edge_fix(w, e, *k), e.2), |o| stand(o, e.2));
        main.add(edge_id(*k), m, look);
        if *k == EdgeKind::Door {
            let a = if w.open.contains(e) { 1.75 } else { 0.0 };
            main.add(Id::DoorLeaf, m * t3(-0.52, 0.05, 0.0) * ry(a), look);
        }
        if *k == EdgeKind::Gate { main.add(Id::GateLeaf, m * t3(-0.50, 0.03, 0.0) * ry(if w.open.contains(e) { 1.6 } else { 0.0 }), look); }
    }
    if let Some(isle) = &w.isle {
        let o = { let p = isle.at - w.place; vec3(p.x, 0.0, p.y) };
        for (n, p) in isle.props.iter().enumerate() {
            let id = match p.kind {
                PropKind::BellTree => Id::BellTree, PropKind::Spire => Id::Spire, PropKind::Column => Id::Column, PropKind::Arch => Id::RuinArch, PropKind::RingRuin => Id::RingRuin,
                PropKind::Boulder => Id::Boulder, PropKind::Vein => Id::Vein, PropKind::Reeds => Id::Reeds, PropKind::Tiles => Id::Shell, PropKind::Bloom => Id::Ember,
                PropKind::GlassNode => Id::GlassNode, PropKind::Chest => Id::Capsule, PropKind::Stone => Id::Stone, PropKind::Coral => if n % 2 == 0 { Id::CoralA } else { Id::CoralB },
                PropKind::Puffcap => Id::Puffcap, PropKind::FanTree => Id::FanTree, PropKind::RimeTree => Id::RimeTree, PropKind::FireVent => Id::FireVent, PropKind::SaltSpire => Id::SaltSpire,
                PropKind::Lampweed => Id::Lampweed, PropKind::AirVent => Id::AirVent, PropKind::Clam => Id::Clam, PropKind::Kelp => Id::KelpTree, PropKind::Wreck => if p.pos.y > -4.0 { Id::Hulk } else { Id::Wreck },
                PropKind::Beacon => Id::Beacon, PropKind::Tower => Id::Tower, PropKind::Rib => Id::Rib, PropKind::Skull => Id::Skull, PropKind::Berg => Id::Berg, PropKind::Trader => Id::Trader, PropKind::Jetty => Id::Jetty, PropKind::Needle => Id::Needle,
                PropKind::Smoker => Id::Smoker, PropKind::Sponge => Id::Sponge, PropKind::SeaFan => Id::SeaFan, PropKind::Anemone => Id::Anemone, PropKind::Vault => Id::Vault, PropKind::Bell => Id::DiveBell,
                PropKind::PitProp => Id::PitProp, PropKind::Track => Id::Track, PropKind::Cart => Id::Cart, PropKind::MineLamp => Id::MineLamp, PropKind::Lectern => Id::Lectern, PropKind::Coffer => Id::Coffer, PropKind::TideGate => Id::GateOld,
            };
            let lift = if p.kind == PropKind::Chest { 0.18 } else { 0.0 };
            let size = p.scale * match p.kind { PropKind::Tiles => 1.9, PropKind::Bloom => 1.3, _ => 1.0 } * (1.0 - 0.10 * (p.shake * 18.0).sin().abs() * p.shake);
            let m = Mat4::from_translation(o + p.pos + Vec3::Y * lift) * ry(p.rot) * Mat4::from_scale(Vec3::splat(size));
            let (emi, anim) = match p.kind { PropKind::TideGate => (if w.woken.contains(&isle.cell) { 1.0 } else { 0.0 }, 0.0), PropKind::BellTree => (1.0, 1.0), PropKind::Puffcap | PropKind::Lampweed | PropKind::FanTree | PropKind::RimeTree => (1.0, 1.0), PropKind::Kelp => (0.5, 1.0), PropKind::Smoker | PropKind::Sponge | PropKind::SeaFan => (1.0, 1.0), PropKind::Anemone => (0.8 + pal.night, 1.0), PropKind::Reeds | PropKind::Coral => (0.6 + pal.night, 1.0), PropKind::GlassNode => (0.5 + pal.night * 1.4, 0.0), PropKind::Beacon => (if w.lit.contains(&isle.cell) { 3.0 } else { 0.12 }, 0.0), PropKind::Needle => (if w.crowned { 3.4 } else { 0.25 + 0.2 * (t * 1.3).sin() }, 0.0), _ => (0.9, 0.0) };
            // Under water nothing is seen past the haze.
            let far = (o + p.pos).xz().distance(me_at.xz());
            if p.pos.y < -2.5 && far > 42.0 { continue; }
            // Across a mainland small things are lost to sight.
            if far > 130.0 && isle.biome.vast() && (p.kind.rise() * p.scale < 3.0 && !matches!(p.kind, PropKind::Stone | PropKind::TideGate) || far > 260.0) { continue; }
            // Nor what is down a mine, from far off.
            if far > 34.0 && matches!(p.kind, PropKind::Lectern | PropKind::Coffer) { continue; }
            if far > 24.0 && matches!(p.kind, PropKind::PitProp | PropKind::Track | PropKind::Cart | PropKind::MineLamp | PropKind::Chest | PropKind::Lectern) && p.pos.y < isle.land(p.pos.xz()) - 1.5 { continue; }
            // The Tollkeeper breathes, and turns to whoever comes near.
            let m = if p.kind == PropKind::Trader { let v = me_at.xz() - (o + p.pos).xz(); let a = if v.length() < 14.0 { v.x.atan2(v.y) + std::f32::consts::PI } else { p.rot }; Mat4::from_translation(o + p.pos) * ry(a) * Mat4::from_scale(vec3(1.0, 1.0 + 0.012 * (t * 1.6).sin(), 1.0)) } else { m };
            main.add(id, m, Look { emi, anim, phase: n as f32 * 1.3, tint: Vec3::splat(0.92 + 0.16 * ((n * 37 % 17) as f32 / 17.0)) * if p.kind == PropKind::Coral { [vec3(3.4, 0.75, 0.7), vec3(2.0, 0.7, 2.6), vec3(3.2, 1.5, 0.5), vec3(0.8, 1.1, 2.4)][n / 2 % 4] } else { Vec3::ONE }, ..PLAIN });
            let glow = match p.kind {
                PropKind::BellTree if false => Some((3.6 * p.scale, 8.0, vec3(1.0, 0.55, 0.32) * 7.0 * pal.night.max(w.storm * 0.6))),
                PropKind::Bloom => Some((0.7, 4.5, vec3(1.0, 0.35, 0.12) * 1.6)),
                PropKind::Chest => Some((0.6, 4.5, vec3(0.2, 1.0, 0.8) * 1.4)),
                PropKind::Puffcap if false => Some((2.2 * p.scale, 6.0, vec3(0.2, 1.0, 0.75) * 3.5 * pal.night)),
                PropKind::FireVent => Some((1.6 * p.scale, 7.0, vec3(1.0, 0.32, 0.08) * 5.0 * flick(n as f32))),
                PropKind::AirVent => Some((0.8, 5.0, vec3(0.3, 0.9, 1.0) * 1.6)),
                PropKind::Clam => Some((0.4, 3.0, vec3(1.0, 0.75, 0.9) * 1.2)),
                PropKind::Beacon if w.lit.contains(&isle.cell) => Some((3.6, 16.0, vec3(1.0, 0.72, 0.36) * 14.0 * flick(n as f32))),
                PropKind::Needle => Some((10.5, if w.crowned { 26.0 } else { 12.0 }, if w.crowned { vec3(1.0, 0.75, 0.40) * 40.0 } else { vec3(0.55, 0.30, 1.0) * 6.0 })),
                PropKind::Trader => Some((2.6, 9.0, AMBER * 6.0 * flick(3.0))),
                PropKind::Jetty => Some((1.9, 8.0, AMBER * 4.0 * (0.25 + pal.night) * flick(n as f32))),
                PropKind::Smoker => Some((2.2 * p.scale, 4.5, vec3(1.0, 0.32, 0.08) * 2.4 * flick(n as f32))),
                PropKind::Anemone => Some((0.6, 3.2, vec3(0.75, 0.35, 1.0) * 1.3)),
                PropKind::Vault => Some((1.3, 6.0, vec3(0.3, 1.0, 0.8) * 1.6)),
                PropKind::Bell => Some((1.5, 8.0, vec3(1.0, 0.78, 0.45) * 3.4)),
                PropKind::Stone => Some((1.6, 7.0, vec3(0.25, 1.0, 0.8) * 2.2)),
                PropKind::Lectern if p.id >= 60_100 => Some((1.4, 4.6, vec3(1.0, 0.60, 0.26) * 2.6 * flick(n as f32))),
                PropKind::MineLamp => Some((1.5, 9.0, vec3(1.0, 0.66, 0.34) * 5.0 * flick(n as f32))),
                _ => None,
            };
            if p.kind == PropKind::Smoker {
                for k in 0..6 { let f = (t * 0.10 + k as f32 / 6.0 + n as f32 * 0.37).fract(); let y = 2.3 * p.scale + f * 5.0; let a = k as f32 * 2.4 + t * 0.5; main.add(Id::Bubble, Mat4::from_translation(o + p.pos + vec3(a.cos() * f * 0.7, y, a.sin() * f * 0.7)) * Mat4::from_scale(Vec3::splat(0.12 + 0.35 * f)), Look { tint: Vec3::splat(0.10), emi: 0.0, ..PLAIN }); }
            }
            if p.kind == PropKind::AirVent {
                for k in 0..14 {
                    let f = (t * 0.16 + k as f32 / 14.0 + n as f32 * 0.37).fract();
                    let y = 0.5 + f * (-p.pos.y - 0.6).max(0.5);
                    let a = k as f32 * 2.4 + t * 1.3;
                    main.add(Id::Bubble, Mat4::from_translation(o + p.pos + vec3(a.cos() * (0.08 + 0.3 * f), y, a.sin() * (0.08 + 0.3 * f))) * Mat4::from_scale(Vec3::splat(0.05 + 0.09 * f + 0.03 * (k % 3) as f32)), PLAIN);
                }
            }
            if p.kind == PropKind::TideGate && w.woken.contains(&isle.cell) {
                let m = Mat4::from_translation(o + p.pos) * ry(p.rot);
                shine(&mut main, &mut films, &mut lights, m, roadworks::OLD_MID, 1.98, w, t);
            }
            if let Some((y, range, col)) = glow { lights.push(Light { pos: o + p.pos + Vec3::Y * y, range, col }); }
        }
        for p in isle.props.iter().filter(|p| p.kind == PropKind::Coffer && (o + p.pos).distance(me_at) < 34.0) {
            // The lid swings up when it is opened.
            let a = if p.hp > 0 { 0.0 } else { -1.85 * (1.0 - p.shake * p.shake) };
            main.add(Id::CofferLid, Mat4::from_translation(o + p.pos) * ry(p.rot) * t3(0.0, 0.345, -0.25) * Mat4::from_rotation_x(a), PLAIN);
        }
        // Old houses: every stone close by, plain blocks from far off.
        for h in &isle.houses {
            let at = o + h.at;
            let far = at.xz().distance(me_at.xz()) - h.reach;
            let m = Mat4::from_translation(at) * ry(h.rot);
            for (n, b) in h.bits.iter().enumerate() {
                if b.fine && far > 26.0 { continue; }
                let look = Look { tint: b.tint, emi: b.emi, phase: n as f32 * 0.7, anim: matches!(b.id, Id::PottedTree | Id::Fern | Id::FlowerBed) as i32 as f32, ..PLAIN };
                let bm = m * b.m;
                if far > 38.0 {
                    if let Some(v) = b.plain {
                        let half = vec3(if v.x < 0.0 { -v.x } else { crate::ruins::WIDE * 0.5 }, v.y.abs(), v.z);
                        main.add(Id::Brick, bm * t3(0.0, v.y, 0.0) * Mat4::from_scale(half), look);
                        continue;
                    }
                }
                let id = match b.id { Id::RSlates if far > 30.0 => Id::FarSlates, Id::RThatch if far > 30.0 => Id::FarThatch, k => k };
                main.add(id, if b.spin != 0.0 { bm * Mat4::from_rotation_z(t * b.spin * (0.6 + 1.6 * w.storm)) } else { bm }, look);
            }
            if far < 30.0 { for (n, (p, range, col)) in h.lamps.iter().enumerate() { lights.push(Light { pos: m.transform_point3(*p), range: *range, col: *col * flick(n as f32 * 1.7 + h.id as f32) }); } }
        }
        // Ore that shows in the walls, what burns, and what flies about.
        for (n, l) in isle.lumps.iter().enumerate().filter(|l| l.1.live && l.1.seen && (o + l.1.at).distance(me_at) < 26.0) {
            use crate::island::Ore;
            let (id, tint, emi) = match l.ore {
                Ore::Copper => (Id::Nugget, vec3(1.7, 0.85, 0.45), 0.0), Ore::Iron => (Id::Nugget, vec3(0.95, 0.55, 0.38), 0.0), Ore::Coal => (Id::Nugget, vec3(0.10, 0.10, 0.12), 0.0), Ore::Moon => (Id::Nugget, vec3(1.35, 1.6, 1.9), 0.0),
                Ore::Gem => (Id::Shard, vec3(0.35, 1.5, 1.2), 1.0), Ore::Ember => (Id::Shard, vec3(1.9, 0.55, 0.18), 1.4), Ore::Glass => (Id::Shard, vec3(1.0, 1.15, 1.25), 0.35),
            };
            main.add(id, Mat4::from_translation(o + l.at) * ry(n as f32 * 2.4) * Mat4::from_rotation_x(n as f32 * 1.1) * Mat4::from_scale(Vec3::splat(l.size)), Look { tint, emi, ..PLAIN });
        }
        for (c, dead) in isle.beasts.iter().map(|b| (b, 0.0)).chain(isle.fallen.iter().map(|f| (&f.0, f.1 + 1e-4))) {
            let up = isle.normal(c.pos);
            let ph = c.seed * 6.0;
            // Model, size, and radians of its gait for each metre walked.
            let (id, size, turn) = match c.kind {
                Species::Crab => (Id::Crab, 1.25, 12.0), Species::Cinderback => (Id::Cinderback, 1.2, 8.0), Species::Hopper => (Id::Hopper, 1.0, 1.05), Species::Stiltback => (Id::Stiltback, 1.0, 3.2),
                Species::Mirehorn => (Id::Mirehorn, 1.0, 4.2), Species::Sailback => (Id::Sailback, 1.15, 5.1), Species::Glowslug => (Id::Glowslug, 1.3, 16.0), Species::Sandmaw => (Id::Sandmaw, 1.15, 11.0), Species::Needlejaw => (Id::Needlejaw, 1.05, 1.5),
            };
            let size = size * (0.93 + 0.14 * c.seed);
            let at = vec2(o.x + c.pos.x, o.z + c.pos.y);
            let wet = c.kind == Species::Needlejaw;
            if wet && at.distance(me_at.xz()) > 40.0 { continue; }
            // Weight: it sinks back on its haunches, then throws itself forward; a blow rocks it.
            let (back, hit) = ((-c.strike).max(0.0), c.strike.max(0.0));
            let heavy = matches!(c.kind, Species::Mirehorn | Species::Stiltback);
            let jolt = c.flash * c.flash * (t * 26.0).sin() * 0.05 + c.flash * 0.10;
            let mut sink = 0.07 * back * (1.0 - c.pace / 4.0).max(0.0) + if c.act == Act::Buried { 0.80 } else { 0.0 };
            let mut nose = if heavy { 0.0 } else { 0.10 * back - 0.08 * hit } + jolt;
            let mut roll = if c.stun > 0.0 { (t * 7.0 + ph).sin() * 0.12 } else { 0.0 };
            let long = 1.0 - 0.07 * back + 0.09 * hit;
            let mut run = if wet { (c.pace / 1.5).min(1.0) + ((c.pace - 1.5) / 4.0).clamp(0.0, 1.0) } else { (c.pace / if c.kind == Species::Glowslug { 0.3 } else { 0.9 }).min(1.0) + ((c.pace - 1.8) / 2.6).clamp(0.0, 1.0) };
            let mut phase = c.walk * turn;
            if dead > 0.0 {
                // It keels over, bounces once, kicks a little and settles; then the ground takes it.
                let f = (dead / 0.55).min(1.0);
                let over = f * f + 0.10 * ((dead - 0.55) / 0.30).clamp(0.0, 1.0).mul_add(std::f32::consts::PI, 0.0).sin() * -1.0;
                let side = if c.seed > 0.5 { 1.0 } else { -1.0 };
                roll = side * over * if wet { 3.0 } else { 1.45 };
                run = 0.55 * (1.0 - dead / 1.1).max(0.0);
                phase += dead * 9.0;
                nose = 0.0;
                sink = -0.16 * over * if heavy { 1.6 } else { 0.6 } * (1.0 - smooth(2.2, 3.5, dead)) + smooth(2.2, 3.5, dead) * if heavy { 1.1 } else { 0.7 };
            }
            let tint = match isle.biome { Biome::Frostmere | Biome::Shelf => vec3(1.35, 1.42, 1.50), Biome::Howl => vec3(0.55, 0.50, 0.72), Biome::Emberfell => vec3(0.75, 0.70, 0.68), Biome::Sporefen => vec3(0.92, 0.95, 0.86), _ => Vec3::ONE } * if matches!(c.kind, Species::Glowslug | Species::Needlejaw) { 1.0 } else { 0.90 + 0.2 * (c.seed * 7.0).fract() };
            let tint = if matches!(c.kind, Species::Glowslug | Species::Needlejaw) { Vec3::ONE } else { tint };
            if c.burn > 0.0 { let p = vec3(at.x, isle.stand(c) + 0.6, at.y); main.add(Id::Ember, Mat4::from_translation(p + vec3((t * 5.0 + ph).sin() * 0.2, 0.3, 0.0)) * ry(t * 6.0) * Mat4::from_scale(Vec3::splat(0.7)), Look { emi: 3.0, ..PLAIN }); lights.push(Light { pos: p, range: 6.0, col: vec3(1.0, 0.4, 0.15) * 5.0 * flick(ph) }); }
            if c.kind == Species::Glowslug { lights.push(Light { pos: vec3(at.x, isle.local(c.pos) + 0.5, at.y), range: 3.5, col: vec3(0.2, 1.0, 0.8) * (0.4 + 1.6 * pal.night) }); }
            let mut yaw = c.yaw;
            // A crab goes sideways until it means to fight.
            if c.kind == Species::Crab { yaw += 1.25 * run.min(1.0) * (1.0 - back.max(hit)) * if c.seed > 0.5 { 1.0 } else { -1.0 }; }
            // A hopper's leap has a crouch, a flight and a landing.
            let hop = if c.kind == Species::Hopper { let (f, a) = (phase.fract(), (c.pace / 1.5).min(1.0)); nose += (0.5 - f) * 0.9 * a; 4.0 * f * (1.0 - f) * a * (0.18 + 0.09 * c.pace.min(4.0)) } else { 0.0 };
            // Tall animals stay upright on slopes.
            let up = if heavy { up.lerp(Vec3::Y, 0.75).normalize() } else if wet { Vec3::Y } else { up };
            let ground = if wet { c.y - dead * 0.35 } else { isle.local(c.pos) + hop - sink * size };
            let m = t3(at.x, ground, at.y) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, up)) * ry(yaw) * Mat4::from_rotation_x(nose) * Mat4::from_rotation_z(roll) * Mat4::from_scale(vec3(1.0, 1.0, long) * size);
            if wet { lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.4, -0.95)), range: 4.0, col: vec3(0.4, 1.0, 0.7) * 1.6 * (1.0 - dead / 3.6) }); }
            main.add(id, m, living(9.0 + (id_of(c.kind) + 1) as f32, phase, run, c.strike, c.head, c.flash, c.seed, tint));
        }
        // Glowmoths over the greener islands.
        // How much further out everything goes round a great island.
        let wide = isle.half - 60.0;
        let moths = match isle.biome { Biome::Sporefen => 36, Biome::Bellgrove | Biome::Saltcrown | Biome::Moorage => 18, Biome::Ring => 26, Biome::Highmeadow => 40, Biome::Heartland => 60, Biome::Crescent => 30, Biome::Observatory | Biome::Stair => 10, _ => 0 };
        for k in 0..moths {
            let f = k as f32;
            let a = f * 2.4 + t * 0.05;
            let p = vec2(a.cos(), a.sin()) * (4.0 + (isle.half - 40.0) * (f * 0.618).fract()) + vec2((t * 0.8 + f).sin(), (t * 0.63 + f * 1.9).cos()) * 1.6;
            let y = isle.local(p).max(0.0) + 1.5 + (t * 1.1 + f * 2.0).sin() * 0.7;
            main.add(Id::Moth, t3(o.x + p.x, y, o.z + p.y) * ry(a * 3.0 + t * 0.5), Look { anim: 6.0, phase: f * 1.7, emi: 1.0, ..PLAIN });
        }
        // Jellies drift off the reef, ribbon eels patrol lower, one plateback circles the island.
        for k in 0..16 {
            let f = k as f32;
            let a = f * 2.4 + t * 0.012;
            let p = vec2(a.cos(), a.sin()) * (42.0 + wide + 13.0 * (f * 0.618).fract());
            let bed = isle.local(p);
            if bed > -4.5 { continue; }
            let y = bed * (0.35 + 0.3 * (f * 0.37).fract()) + (t * 0.35 + f).sin() * 0.6;
            let m = t3(o.x + p.x, y, o.z + p.y) * ry(f) * Mat4::from_scale(Vec3::splat(0.7 + 0.8 * (f * 0.77).fract()));
            main.add(Id::Jelly, m, Look { anim: 5.0, phase: f * 1.3, emi: 0.5 + pal.night * 1.5, tint: [Vec3::ONE, vec3(1.3, 0.6, 1.1), vec3(1.4, 1.0, 0.5)][k % 3], ..PLAIN });
            if k % 4 == 0 { lights.push(Light { pos: m.w_axis.truncate(), range: 5.0, col: vec3(0.5, 0.7, 1.0) * (0.5 + pal.night * 2.0) }); }
        }
        let glide = |a: f32, r: f32, y: f32, s: f32| { let p = vec2(a.cos(), a.sin()) * r; t3(o.x + p.x, y.max(isle.local(p) + 0.9), o.z + p.y) * ry(-a + std::f32::consts::PI) * Mat4::from_scale(Vec3::splat(s)) };
        for k in 0..5 {
            let f = k as f32;
            main.add(Id::Eel, glide(f * 1.26 + t * 0.055, wide + 45.0 + 2.0 * f + 2.0 * (t * 0.3 + f).sin(), -6.5 - f * 0.7, 1.1), Look { anim: 4.0, phase: f * 2.0, ..PLAIN });
        }
        main.add(Id::Plateback, glide(t * 0.028 + 2.0, wide + 50.0, -5.5 + (t * 0.2).sin() * 0.8, 1.5), Look { anim: 2.0, phase: 1.0, ..PLAIN });
        if isle.deep == Deep::Kelpwood { for k in 0..18 {
            let f = k as f32;
            main.add(Id::Fish, glide(f * 0.35 + t * 0.07, wide + 41.0 + (f * 1.7).sin() * 3.0, -4.0 - (f * 0.9).sin(), 0.8), Look { anim: 4.0, phase: f, tint: vec3(1.4, 1.15, 0.6), ..PLAIN });
        }}
        // Reef fish school in slow rings round the shallows.
        for k in 0..42 {
            let (g, i) = ((k / 7) as f32, (k % 7) as f32);
            let a = t * 0.10 * if g as i32 % 2 == 0 { 1.0 } else { -1.0 } + g * 1.05 + i * 0.025;
            // Follow the reef edge: the outermost ring where the bed rises past 3 m.
            let dir = vec2(a.cos(), a.sin());
            // Only those near the player are worth the search.
            let on_way = me_at.xz() - o.xz();
            if wide > 0.0 && (on_way.length() < 20.0 || on_way.normalize_or_zero().dot(dir) < 0.75) { continue; }
            let edge = (0..26 + wide as i32).map(|n| 50.0 + wide - n as f32).find(|r| isle.local(dir * *r) > -3.0).unwrap_or(30.0);
            let over = (isle.local(dir * edge) + 3.0) / (isle.local(dir * edge) - isle.local(dir * (edge + 1.0))).max(0.05);
            let r = edge + over.min(1.0) + 1.2 + (t * 0.13 + g * 2.0).sin() + (i * 1.7).sin() * 0.7;
            let p = dir * r;
            let bed = isle.local(p);
            if bed > -1.4 || r > isle.half { continue; }
            let y = (bed * 0.55 + (t * 0.7 + i * 2.1).sin() * 0.25).min(-0.7);
            let fwd = vec2(-a.sin(), a.cos()) * if g as i32 % 2 == 0 { 1.0 } else { -1.0 };
            if vec2(o.x + p.x, o.z + p.y).distance(me_at.xz()) > 42.0 { continue; }
            main.add(Id::Fish, t3(o.x + p.x, y, o.z + p.y) * ry((-fwd.x).atan2(-fwd.y)) * Mat4::from_scale(Vec3::splat(1.1)), Look { anim: 4.0, phase: k as f32, tint: [Vec3::ONE, vec3(1.35, 0.85, 0.60), vec3(1.25, 1.10, 0.70)][g as usize % 3], ..PLAIN });
        }
    }
    // A squid shoal jets past in pulses, and kitewings ride high over land.
    if let Some(isle) = &w.isle {
        let o = isle.at - w.place;
        for k in 0..9 {
            let f = k as f32;
            let a = t * 0.045 + (f * 0.9).sin() * 0.16 + 3.6 + 0.02 * (t * 2.4 + f).sin();
            let p = vec2(a.cos(), a.sin()) * (isle.half - 14.0 + (f * 2.1).sin() * 2.2);
            if (o + p).distance(me_at.xz()) > 42.0 || isle.local(p) > -5.0 { continue; }
            main.add(Id::Squid, t3(o.x + p.x, -3.0 + (f * 1.3).sin() * 0.9 + (t * 0.8 + f).sin() * 0.3, o.y + p.y) * ry((a.sin()).atan2(-a.cos()) ) * Mat4::from_scale(vec3(1.0, 1.0, 1.0 + 0.12 * (t * 2.4 + f).sin()) * 0.9), Look { anim: 4.0, phase: f, emi: 0.7 + pal.night, ..PLAIN });
        }
        for k in 0..3 {
            let f = k as f32;
            let a = -t * (0.10 + 0.02 * f) + f * 2.1;
            let r = 20.0 + 6.0 * f;
            main.add(Id::Kitewing, t3(o.x + a.cos() * r, 24.0 + 4.0 * f + (t * 0.2 + f).sin() * 2.5, o.y + a.sin() * r) * ry(-a) * Mat4::from_rotation_z(-0.42), Look { anim: 2.0, phase: f * 2.0 + (t * 0.23 + f).sin() * 2.0, ..PLAIN });
        }
    }
    for s in &w.shots_out {
        let q = Quat::from_rotation_arc(Vec3::NEG_Z, s.vel.normalize_or(Vec3::NEG_Z));
        let p = out(s.pos);
        main.add(Id::Dart, Mat4::from_scale_rotation_translation(Vec3::splat(1.5), Quat::from_rotation_y(w.course) * q, p), PLAIN);
        if s.kind > 0 { let c = if s.kind == 1 { vec3(1.0, 0.4, 0.15) } else { vec3(0.3, 0.9, 1.0) }; main.add(Id::Bubble, Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(0.07)), Look { tint: c * 3.0, emi: 3.0, ..PLAIN }); lights.push(Light { pos: p, range: 6.0, col: c * 4.0 }); }
    }
    // Skimmers wheel overhead except in storms.
    if w.storm < 0.7 && pal.night < 0.8 {
        let hub = w.isle.as_ref().map_or(vec2(14.0, -30.0), |i| i.at - w.place);
        for k in 0..11 {
            let f = k as f32;
            let a = t * (0.13 + 0.01 * f) + f * 2.4;
            let r = 13.0 + 2.6 * f;
            let y = 13.0 + 1.3 * f + (t * 0.4 + f).sin() * 1.6;
            main.add(Id::Skimmer, t3(hub.x + a.cos() * r, y, hub.y + a.sin() * r) * ry(-a) * Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_rotation_z(0.35) * Mat4::from_scale(Vec3::splat(0.36)), Look { anim: 2.0, phase: f * 1.7, ..PLAIN });
        }
    }
    for b in &w.bolts {
        let p = out(b.from.lerp(b.to, b.t)) + Vec3::Y * (b.t * std::f32::consts::PI).sin() * 1.6;
        main.add(Id::Ember, Mat4::from_translation(p) * ry(t * 9.0) * Mat4::from_scale(Vec3::splat(0.6)), Look { emi: 3.0, ..PLAIN });
        lights.push(Light { pos: p, range: 9.0, col: vec3(1.0, 0.4, 0.18) * 9.0 });
    }
    for s in &w.stacks {
        main.add(if s.variant == 0 { Id::StackA } else { Id::StackB }, turned * t3(s.pos.x, 0.0, s.pos.y) * ry(s.rot) * Mat4::from_scale(Vec3::splat(s.scale)), Look { anim: 1.0, ..PLAIN });
    }
    for s in &w.salvage {
        let id = match s.kind { Kind::Copper => Id::Copper, Kind::Shell => Id::Shell, Kind::Kelp => Id::Kelp, Kind::Glass => Id::Glass, Kind::Capsule => Id::Capsule, Kind::Ember => Id::Ember };
        let p = out(s.pos);
        let m = if let Some(k) = s.stack {
            // Hangs off the side of its stack.
            let v = w.stacks.iter().find(|q| q.id == k).map_or(Vec2::X, |q| crate::util::spin(s.pos.xz() - q.pos, w.course).normalize_or(Vec2::X));
            t3(p.x, p.y, p.z) * ry((-v.y).atan2(v.x)) * Mat4::from_rotation_z(-1.0) * Mat4::from_scale(Vec3::splat(1.5))
        } else {
            let e = 0.4;
            let n = vec3(h(p.x - e, p.z) - h(p.x + e, p.z), 2.0 * e, h(p.x, p.z - e) - h(p.x, p.z + e)).normalize();
            t3(p.x, p.y + h(p.x, p.z), p.z) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, n)) * ry(s.rot)
        };
        let pulse = 0.8 + 0.3 * (t * 2.0 + s.rot * 5.0).sin();
        main.add(id, m, Look { emi: pulse, anim: if s.kind == Kind::Kelp { 1.0 } else { 0.0 }, phase: s.rot, ..PLAIN });
        if s.kind == Kind::Capsule || s.kind == Kind::Ember {
            let c = if s.kind == Kind::Ember { vec3(1.0, 0.35, 0.12) } else { vec3(0.2, 1.0, 0.8) };
            lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.5, 0.0)), range: 4.0, col: c * 0.8 * pulse });
        }
    }
    for (n, r) in w.rays.iter().enumerate() {
        let q = out(r.pos);
        let m = t3(q.x, q.y + h(q.x, q.z) * 0.6, q.z) * ry(r.yaw + w.course) * Mat4::from_rotation_x(r.pitch) * Mat4::from_rotation_z(r.roll);
        // It chews: a pull and a snap, over and over.
        let chew = (r.pitch / 0.28).clamp(0.0, 1.0);
        let bite = chew * (0.5 + 0.5 * (t * 7.0 + n as f32).sin()).powi(2);
        let m = m * t3(0.0, 0.05 * bite, -0.16 * bite) * Mat4::from_rotation_z(0.06 * chew * (t * 3.5).sin());
        main.add(Id::Ray, m, Look { emi: pal.night * 2.5, ..living(19.0, n as f32 * 2.0, 0.0, bite, 0.0, r.flash, 0.0, Vec3::ONE) });
    }

    if let Some((p, yaw, _)) = w.giant {
        let q = out(p);
        let m = t3(q.x, q.y + (t * 0.45).sin() * 0.35, q.z) * ry(yaw + w.course) * Mat4::from_rotation_x((t * 0.45 + 0.8).sin() * 0.018);
        main.add(Id::Giant, m, Look { anim: 7.0, ..PLAIN });
        for (x, y, z, s) in [(0.3, 3.2, -1.6, 0.62), (-1.5, 2.6, 1.6, 0.48), (1.6, 2.5, 3.4, 0.40)] { main.add(Id::BellTree, m * t3(x, y, z) * ry(z) * Mat4::from_scale(Vec3::splat(s)), Look { anim: 1.0, phase: z, ..PLAIN }); }
        for (x, y, z) in [(-1.0, 3.0, -4.0), (1.7, 2.6, -0.2), (-2.2, 2.2, 3.6)] { main.add(Id::Reeds, m * t3(x, y, z), Look { anim: 1.0, phase: x, ..PLAIN }); }
    }
    // Lamp buoys ring a whirlpool.
    if let Some(c) = w.pool {
        for k in 0..9 {
            let a = k as f32 * std::f32::consts::TAU / 9.0 + t * 0.03;
            let p = c - w.place + vec2(a.cos(), a.sin()) * (POOL + 5.0);
            let m = t3(p.x, h(p.x, p.y), p.y) * Mat4::from_rotation_z((t * 1.1 + a).sin() * 0.12);
            main.add(Id::Buoy, m, Look { emi: 1.0 + pal.night, ..PLAIN });
            lights.push(Light { pos: m.transform_point3(vec3(0.0, 1.3, 0.0)), range: 7.0, col: vec3(1.0, 0.30, 0.14) * 3.0 * (0.4 + pal.night) });
        }
    }
    for k in &w.kegs {
        let (p, f) = (out(k.pos) + Vec3::Y * DECK_Y, (t * (6.0 + 22.0 * (1.0 - k.left / FUSE))).sin() * 0.5 + 0.5);
        main.add(Id::Keg, Mat4::from_translation(p), PLAIN);
        let tip = p + vec3(0.06, 0.48, 0.0);
        main.add(Id::Ember, Mat4::from_translation(tip) * ry(t * 9.0) * Mat4::from_scale(Vec3::splat(0.10 + 0.08 * f)), Look { emi: 3.0, ..PLAIN });
        lights.push(Light { pos: tip + Vec3::Y * 0.2, range: 5.0, col: vec3(1.0, 0.45, 0.14) * (1.0 + 4.0 * f) });
    }
    for (n, c) in w.chips.iter().enumerate() { main.add(Id::Chip, Mat4::from_translation(out(c.pos) + Vec3::Y * DECK_Y) * Mat4::from_rotation_x(t * 7.0 + n as f32) * ry(n as f32) * Mat4::from_scale(Vec3::splat(c.size * (c.left * 3.0).min(1.0))), Look { tint: c.tint, ..PLAIN }); }
    let yaw = w.yaw + w.course;
    if !studio { boats(w, &h, &pal, &mut main, &mut films, &mut lights); }
    let craft = w.riding().filter(|_| !studio).map(|b| (hull_at(w, b, &h), b));

    // Camera rides the raft unless swimming.
    let spot = if w.swimming || w.ashore { let c = center(0, 1); vec3(c.x, 0.0, c.y) } else { w.pos };
    let (fov, cam, rot) = if let Cam::Studio { at, shift } = from {
        let q = Quat::from_rotation_y(at.x) * Quat::from_rotation_x(at.y);
        let size = crate::human::stature(me);
        let tall = 2.0 * at.z * (0.42f32 * 0.5).tan();
        let c = raft.transform_point3(spot + Vec3::Y * at.w * size) + q * vec3(-shift.x * tall * aspect * 0.5, -shift.y * tall * 0.5, at.z * size);
        (0.42, c, q)
    } else if let Some(o) = orbit {
        let dir = yaw_pitch_dir(o.x, o.y);
        let q = Quat::from_rotation_y(o.x) * Quat::from_rotation_x(o.y);
        // The menu keeps its left side free: the raft stands to the right of it.
        let mut c = vec3(0.0, 2.2, 0.0) - dir * o.z - q * Vec3::X * (w.aside * o.z * 0.425f32.tan() * aspect);
        c.y = c.y.max(0.6);
        (0.85, c, q)
    } else {
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(w.pitch);
        let mut e = w.eye();
        e.y += (w.bob).sin() * 0.028 * w.sway;
        let afloat = !w.swimming && !w.ashore;
        if let Some((m, b)) = &craft {
            // Leans with the hull, but only half as much, which is kinder to the stomach.
            let lean = Quat::from_mat4(m) * Quat::from_rotation_y(-(w.lies(b).1 + w.course));
            (1.20, m.transform_point3(seat_of(b, w.seat) + Vec3::Y * (w.eye_y - w.pos.y)), Quat::IDENTITY.slerp(lean, 0.5) * q)
        } else {
        let e = if afloat { e } else { out(e) };
        if w.swimming {
            (1.20, vec3(e.x, e.y + DECK_Y + h(e.x, e.z) * smooth(-1.6, 0.4, e.y), e.z), q)
        } else if w.ashore {
            (1.20, e + Vec3::Y * DECK_Y, q)
        } else {
            let rq = Quat::from_mat4(&raft);
            (1.20, raft.transform_point3(e), rq * Quat::from_rotation_y(w.yaw) * Quat::from_rotation_x(w.pitch))
        }
        }
    };
    let cam = if from == Cam::Shoulder {
        let mut c = cam + rot * vec3(0.42, 0.18, 2.7);
        if let Some(i) = &w.isle {
            let l = |p: Vec3| (p.xz() + w.place - i.at).extend(p.y).xzy();
            // Under the ground it keeps to the tunnel.
            let deep = i.land(l(cam).xz()) > cam.y + 0.1;
            let near = i.house_at(l(cam).xz());
            if near.is_some_and(|h| !h.solid(l(cam))) { let h = near.unwrap(); let free = (1..=24).take_while(|k| { let q = cam.lerp(c, *k as f32 / 24.0); let q = l(q); !h.solid(q) && !h.solid(q + Vec3::Y * 0.18) && !h.solid(q - Vec3::Y * 0.18) && !h.roofed(q) }).count(); c = cam.lerp(c, (free as f32 - 1.5).max(0.0) / 24.0); }
            if deep { let free = (1..=18).take_while(|k| { let q = cam.lerp(c, *k as f32 / 18.0); !i.solid(l(q)) && !i.solid(l(q) + Vec3::Y * 0.2) && !i.solid(l(q) - Vec3::Y * 0.2) }).count(); c = cam.lerp(c, (free as f32 - 1.0).max(0.0) / 18.0); }
            else { c.y = c.y.max(i.local(l(c).xz()) + 0.25); }
        }
        if !w.swimming && !w.dry(w.pos.xz()) { c.y = c.y.max(h(c.x, c.z) + 0.25); }
        c
    } else { cam };
    let fov = if studio { fov } else if aspect < 1.0 { fov * 1.12 * w.wide } else { fov * w.wide } + if studio { 0.0 } else { 0.10 * w.sprint };
    let size = Mat4::from_scale(Vec3::splat(crate::human::stature(me)));
    let model = if studio {
        raft * Mat4::from_translation(spot) * size
    } else if let Some((m, b)) = &craft {
        *m * Mat4::from_translation(seat_of(b, w.seat)) * ry(facing(b, w.yaw - w.lies(b).1) + std::f32::consts::PI) * size
    } else if w.swimming {
        let e = out(w.eye());
        let y = e.y + DECK_Y + h(e.x, e.z) * smooth(-1.6, 0.4, e.y);
        t3(e.x, y, e.z) * ry(yaw + std::f32::consts::PI) * size * t3(0.0, -1.62, 0.0)
    } else {
        let p = vec3(w.pos.x, w.eye_y - EYE, w.pos.z);
        let base = if w.ashore { turned * Mat4::from_translation(p + Vec3::Y * DECK_Y) } else { raft * Mat4::from_translation(p) };
        base * ry(w.yaw + std::f32::consts::PI) * size
    };
    let j = crate::human::joints(me);
    let task = if studio { Task { t, ..Default::default() } } else { task(w) };
    let posed = pose(&j, &if studio { Moves::default() } else { w.moves }, &task);
    let mut humans = vec![Body { slot: 0, bones: posed.bones, model, wear: crate::human::wear(me), gait: vec4((t * 1.5).sin(), j.shoulder.x, j.wrist.x, j.wrist.z), skin: vec4(me[crate::human::FRECKLES], me[crate::human::AGE], me[crate::human::HELMET], me[crate::human::EMBLEM]), seen: studio || from == Cam::Shoulder || matches!(from, Cam::Orbit(_)) }];
    if (from == Cam::Shoulder || (matches!(from, Cam::Orbit(_)) && !studio)) && (!w.swimming || task.punch.max(task.back) > 0.1 || task.hold == Hold::Sled) {
        let (id, tint) = in_hand(task.hold, &w.kit);
        let at = if task.hold == Hold::Sled { posed.bones[crate::pose::CHEST] * t3(0.0, 1.86, 0.16) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) } else { posed.tool };
        if let Some(id) = id { main.add(id, model * at, Look { tint, ..PLAIN }); }
    }
    let mut heads = vec![];
    if !studio {
        for m in &w.net.mates {
            let look = crew.iter().find(|c| c.0 == m.body.who).map_or(&crate::human::DEFAULT, |c| &c.1);
            let (b, tool, head) = friend(w, m, look, raft, turned, &h);
            if let Some((id, at, tint)) = tool { main.add(id, at, Look { tint, ..PLAIN }); }
            // The line of a thrown tether.
            if matches!(m.body.tether, Tether::Flying | Tether::Reeling) {
                let (mut to, hand) = (out(m.body.head), b.model.transform_point3(vec3(-0.2, 1.2, 0.5)));
                to.y += h(to.x, to.z) * if to.y < 0.5 { 1.0 } else { 0.0 };
                for k in 0..10 {
                    let at = |k: usize| { let f = k as f32 / 10.0; hand.lerp(to, f) - Vec3::Y * 1.2 * f * (1.0 - f) };
                    let (p, q) = (at(k), at(k + 1));
                    main.add(Id::RopeSeg, Mat4::from_scale_rotation_translation(vec3(0.014, 0.014, p.distance(q) * 1.04), Quat::from_rotation_arc(Vec3::NEG_Z, (q - p).normalize_or(Vec3::NEG_Z)), p), PLAIN);
                }
                main.add(Id::Magnet, Mat4::from_scale_rotation_translation(Vec3::splat(1.5), Quat::from_rotation_arc(Vec3::NEG_Z, (to - hand).normalize_or(Vec3::NEG_Z)), to), Look { emi: 2.0, ..PLAIN });
            }
            heads.push((m.body.who, head));
            humans.push(b);
        }
    }
    if studio {
        let c = model.transform_point3(vec3(0.0, 1.6, 0.0));
        // Cool rim from behind and a weak fill by the camera.
        lights.clear();
        lights.push(Light { pos: c + vec3(-1.1, 0.5, -1.0), range: 5.0, col: vec3(0.55, 0.80, 1.0) * 3.2 });
        lights.push(Light { pos: cam + rot * vec3(-0.5, 0.25, 0.0), range: 7.0, col: vec3(1.0, 0.90, 0.80) * 0.9 });
    }
    let focus = studio.then(|| (model.transform_point3(vec3(0.0, if orbit.is_some_and(|o| o.z < 1.6) { 1.58 } else { 0.95 }, 0.0)), if orbit.is_some_and(|o| o.z < 1.6) { 0.32 } else { 1.15 }));
    // Shake when hurt or when thunder lands.
    let k = (w.hurt * 0.5 + w.flash * 0.25) * orbit.is_none() as i32 as f32;
    let rot = rot * Quat::from_rotation_z((t * 41.0).sin() * 0.012 * k) * Quat::from_rotation_x((t * 53.0).sin() * 0.010 * k);
    let under = cam.y < h(cam.x, cam.z) - 0.02 && w.isle.as_ref().is_none_or(|i| i.land(cam.xz() + w.place - i.at) < 0.0);
    let world = Mat4::from_rotation_translation(rot, cam);
    let view = world.inverse();
    let clip = Mat4::perspective_rh(fov, aspect, 0.1, 1000.0) * view;
    let tags = heads.into_iter().filter_map(|(who, p)| { let c = clip * p.extend(1.0); (c.w > 0.2).then(|| (who, vec3(c.x / c.w, c.y / c.w, 0.0), p.distance(cam))) }).collect();

    if from == Cam::Eyes && !w.swimming && !((w.helm || w.boat != 0 && w.seat == 0 && w.tool == 0) && w.tether == Tether::Idle) {
        let sway = vec3((w.bob * 0.5).sin() * 0.008, (w.bob).cos().abs() * -0.010, 0.0);
        let narrow = (aspect / 1.5).clamp(0.45, 1.0);
        let base = world * Mat4::from_translation(sway + vec3(0.31 * narrow, -0.275, -0.62 - (1.0 - narrow) * 0.45)) * Mat4::from_scale(Vec3::splat(0.72));
        let s = w.swing;
        let punch = (s * std::f32::consts::PI).sin();
        match w.tool {
            0 => {
                let back = if let Tether::Charging(c) = w.tether { c } else { 0.0 };
                let m = base * t3(0.0, 0.03, back * 0.10) * ry(0.10) * Mat4::from_rotation_x(0.06 + back * 0.12);
                held.add(Id::Launcher, m, Look { emi: 1.0 + back * 3.0, tint: tier(w.kit[crate::items::TETHER] - 1), ..PLAIN });
                held.add(Id::Glove, m * t3(0.0, -0.10, 0.115) * Mat4::from_rotation_x(1.0), PLAIN);
                let muzzle = m.transform_point3(vec3(0.0, 0.0, -0.22));
                if matches!(w.tether, Tether::Idle | Tether::Charging(_)) {
                    held.add(Id::Magnet, m * t3(0.0, 0.0, -0.20) * Mat4::from_scale(Vec3::splat(0.6)), Look { emi: 1.0 + back * 2.0, ..PLAIN });
                } else {
                    let mut hp = out(w.head);
                    hp.y += h(hp.x, hp.z) * if hp.y < 0.5 { 1.0 } else { 0.0 };
                    let sag = if w.tether == Tether::Flying { 0.9 } else { 0.15 } * (hp.distance(muzzle) / 14.0).min(1.0);
                    const N: usize = 18;
                    let at = |k: usize| { let f = k as f32 / N as f32; muzzle.lerp(hp, f) - Vec3::Y * sag * 4.0 * f * (1.0 - f) };
                    for k in 0..N {
                        let (p, q) = (at(k), at(k + 1));
                        let l = p.distance(q);
                        let r = Quat::from_rotation_arc(Vec3::NEG_Z, (q - p).normalize_or(Vec3::NEG_Z));
                        main.add(Id::RopeSeg, Mat4::from_scale_rotation_translation(vec3(0.014, 0.014, l * 1.04), r, p), PLAIN);
                    }
                    let r = Quat::from_rotation_arc(Vec3::NEG_Z, (hp - muzzle).normalize_or(Vec3::NEG_Z));
                    main.add(Id::Magnet, Mat4::from_scale_rotation_translation(Vec3::splat(1.5), r, hp), Look { emi: 2.0, ..PLAIN });
                    lights.push(Light { pos: hp + Vec3::Y * 0.4, range: 4.0, col: vec3(0.3, 1.0, 0.8) * 0.8 });
                }
            }
            1 if w.arm == GLAIVES => {
                // A flat sweep from right to left.
                let m = base * t3(0.10 - 0.42 * punch, 0.05 * punch, -0.18 * punch) * ry(-0.35 + 1.75 * punch) * Mat4::from_rotation_x(0.10) * Mat4::from_rotation_z(-0.5 - 0.7 * punch);
                held.add(Id::Glaive, m, Look { emi: 1.0 + punch * 2.0, tint: tier(w.kit[crate::items::GLAIVE]), ..PLAIN });
                held.add(Id::Glove, m, PLAIN);
            }
            1 if w.arm == CASTERS => {
                let m = base * t3(-0.05, 0.03 + 0.02 * punch, 0.10 * punch) * ry(0.06) * Mat4::from_rotation_x(0.03 + 0.10 * punch);
                held.add(Id::Caster, m, Look { tint: tier(w.kit[crate::items::CASTER]), ..PLAIN });
                if w.loaded().is_some() && s < 0.2 { held.add(Id::Dart, m * t3(0.0, 0.050, -0.10), PLAIN); }
                held.add(Id::Glove, m * t3(0.0, -0.12, 0.16) * Mat4::from_rotation_x(1.0), PLAIN);
            }
            1 => {
                let punch = punch - 0.55 * w.wind_up;
                let m = base * t3(-0.05 * punch, 0.02 + punch * 0.06, -0.42 * punch) * ry(0.16) * Mat4::from_rotation_x(0.12 - punch * 0.10);
                held.add(Id::Lance, m, Look { emi: 1.0 + punch.max(0.0) * 2.0 + w.wind_up * 4.0, tint: tier(w.kit[crate::items::LANCE] - 1), ..PLAIN });
                held.add(Id::Glove, m, PLAIN);
            }
            3 => {
                let m = base * t3(0.02 - 0.10 * punch, 0.04 + 0.05 * punch, 0.04 - 0.22 * punch) * Mat4::from_rotation_x(-0.05 - 0.95 * punch) * Mat4::from_rotation_z(0.20 + 0.25 * punch);
                held.add(Id::Cutter, m, Look { tint: tier(w.kit[crate::items::CUTTER].max(1) - 1), ..PLAIN });
                held.add(Id::Glove, m * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2), PLAIN);
            }
            4 if w.kit[crate::items::PICK] > 2 => {
                let on = w.swing.min(1.0);
                let m = base * t3(-0.05 + 0.004 * (t * 83.0).sin() * on, 0.03 + 0.004 * (t * 97.0).sin() * on, 0.03 - 0.05 * on) * ry(0.08) * Mat4::from_rotation_x(0.03);
                held.add(Id::DrillGun, m * Mat4::from_rotation_z(0.0), Look { emi: 0.7 + 1.6 * on, ..PLAIN });
                held.add(Id::Glove, m * t3(0.0, -0.18, 0.16) * Mat4::from_rotation_x(1.2), PLAIN);
            }
            4 => {
                let m = base * t3(0.0 - 0.14 * punch, 0.0 + 0.12 * punch, 0.05 - 0.24 * punch) * Mat4::from_rotation_x(0.22 - 1.25 * punch) * Mat4::from_rotation_z(0.16 + 0.12 * punch);
                held.add(Id::Pick, m, Look { tint: head_of(w.kit[crate::items::PICK]), ..PLAIN });
                held.add(Id::Glove, m * t3(0.0, -0.16, 0.0) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2), PLAIN);
            }
            _ => {
                let m = base * t3(0.02, 0.02, 0.04) * Mat4::from_rotation_x(-0.25 - punch * 1.0) * Mat4::from_rotation_z(0.12);
                held.add(Id::Mallet, m, Look { emi: 1.0 + punch * 4.0, tint: tier(w.kit[crate::items::MALLET] - 1), ..PLAIN });
                held.add(Id::Glove, m * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2), PLAIN);
            }
        }
    }

    let mut ghost_ok = true;
    if orbit.is_none() {
        let piece = PIECES[w.piece].0;
        for (n, g) in w.ghosts().iter().enumerate() {
            if n == 0 { ghost_ok = g.ok && piece != Piece::Dismantle; } else if !g.ok { continue; }
            let on_old = matches!(piece, Piece::Dismantle | Piece::Glaze);
            let grow = Mat4::from_scale(Vec3::splat(if on_old { 1.02 } else { 1.004 }));
            match g.target {
                Target::Edge(e) => {
                    let Some(kind) = piece.edge().or_else(|| w.edges.get(&e).copied()) else { continue };
                    let at = |m: Mat4| if e.2 >= LAND { t3(camp.x, g.at.y + DECK_Y - e.2 as f32 * LEVEL_H, camp.y) * m } else { raft * m };
                    let m = g.pose.as_ref().or(w.loose.get(&e.2)).map_or_else(|| at(edge_fix(w, &e, kind)), |o| stand(o, e.2)) * grow;
                    ghost.add(edge_id(kind), m, PLAIN);
                    if kind == EdgeKind::Gate { ghost.add(Id::GateLeaf, m * t3(-0.50, 0.03, 0.0), PLAIN); }
                    if kind == EdgeKind::Door { ghost.add(Id::DoorLeaf, m * t3(-0.52, 0.05, 0.0), PLAIN); }
                }
                Target::Tile(k) => {
                    let at = |m: Mat4| if k.2 >= LAND { t3(camp.x, g.at.y + DECK_Y - k.2 as f32 * LEVEL_H, camp.y) * m } else { raft * m };
                    let m = g.pose.as_ref().or(w.loose.get(&k.2)).map_or_else(|| at(piece_mat(k.0, k.1, k.2)), |o| stand(o, k.2) * undo) * grow;
                    let (item, roof, rot) = if on_old {
                        let Some(t) = w.tiles.get(&k) else { continue };
                        let bare = t.item == Item::None || piece == Piece::Glaze;
                        (if piece == Piece::Glaze { None } else { Some(t.item) }.filter(|i| *i != Item::None), (bare && t.canopy && piece != Piece::Glaze).then_some(t.roof), t.rot)
                    } else { (piece.item(), piece.roof(), g.rot) };
                    if let Some(r) = roof { ghost.add(roof_id(r), m, PLAIN); }
                    else if piece == Piece::Plating { ghost.add(Id::Plating, m, PLAIN); }
                    else if piece == Piece::Armour { ghost.add(Id::Armour, m, PLAIN); }
                    else if let Some(i) = item { ghost.add(item_id(i), if matches!(i, Item::Helm | Item::Sail) { m } else { m * rot_mat(rot) }, PLAIN); extras(&mut ghost, i, if i == Item::Engine { m * rot_mat(rot) } else { m }); }
                    else { ghost.add(Id::Deck, m, PLAIN); if k.2 > 0 && !on_old { ghost.add(Id::Struts, m, PLAIN); } }
                }
            }
        }
    }
    // Down a mine everybody has the small lamp on their helmet; a hand lamp is much better.
    let sunk = |p: Vec3| smooth(1.2, 3.0, w.isle.as_ref().map_or(0.0, |i| i.land(i.to(p.xz())) - DECK_Y - p.y));
    let deep = if w.swimming { 0.0 } else { sunk(w.pos) };
    // A lamp held out ahead must not end up inside a wall.
    let clear = |d: Vec3| if deep <= 0.0 { d } else { w.isle.as_ref().map_or(d, |i| { let l = |p: Vec3| (p.xz() + w.place - i.at).extend(p.y).xzy(); let n = (1..=8).take_while(|k| !i.solid(l(cam + d * (*k as f32 / 8.0 + 0.1)))).count(); d * ((n as f32 - 2.0).max(0.0) / 8.0) }) };
    if deep > 0.0 && w.kit[crate::items::LAMP] == 0 && (from == Cam::Eyes || from == Cam::Shoulder) { let f = -view.inverse().z_axis.truncate(); lights.push(Light { pos: cam + clear(f * 0.8 + Vec3::Y * 0.2) + Vec3::Y * 0.05, range: 9.0, col: vec3(1.0, 0.86, 0.66) * 2.4 * deep }); }
    for m in &w.net.mates { let (p, b) = (m.shown.pos, &m.body); if b.ashore && p.distance(w.pos) < 26.0 { let d = sunk(p); if d > 0.0 { lights.push(Light { pos: out(p) + Vec3::Y * (DECK_Y + 1.8), range: 8.0, col: vec3(1.0, 0.86, 0.66) * 2.4 * d }); } } }
    if w.kit[crate::items::LAMP] > 0 && !under && (from == Cam::Eyes || from == Cam::Shoulder) {
        let dark = pal.night.max(w.storm * 0.5).max(deep);
        if dark > 0.15 { let f = -view.inverse().z_axis.truncate(); lights.push(Light { pos: cam + clear(f * 1.6 + Vec3::Y * 0.2), range: 12.0, col: vec3(1.0, 0.80, 0.52) * 4.6 * dark }); }
    }
    if from == Cam::Eyes && w.swimming && w.kit[crate::items::SLED] > 0 && w.pos.y < -DECK_Y - 1.35 {
        held.add(Id::Sled, world * t3(0.0, -0.30, -0.62) * Mat4::from_scale(Vec3::splat(0.75)), PLAIN);
    }
    if under && w.gear >= 3 {
        let f = -view.inverse().z_axis.truncate();
        lights.push(Light { pos: cam + f * 2.2, range: 13.0, col: vec3(1.0, 0.9, 0.7) * 5.0 });
    }
    let beam = (w.heart >= 3).then(|| {
        let a = t * 0.25;
        (raft.transform_point3(vec3(0.0, 4.4, 0.0)), vec3(a.cos(), 0.03, a.sin()).normalize())
    });
    lights.sort_by(|x, y| (x.pos.distance(cam) - x.range).total_cmp(&(y.pos.distance(cam) - y.range)));
    lights.truncate(8);
        let cover = w.below() || w.indoors() || !w.swimming && { let l = w.level(); let (q, r) = hex_at(w.on_grid(w.pos.xz(), l)); w.tiles.contains_key(&(q, r, l + 1)) || w.tiles.get(&(q, r, l)).is_some_and(|t| t.canopy) };
    Scene { humans, tags, focus, mood, under, outside: orbit.is_some(), cover, main, held, ghost, ghost_ok, films, lights, cam, view, fov, pal, beam, raft }
}
/// What the player's hands are busy with.
/// The model of what is held, and its tint.
fn in_hand(hold: Hold, kit: &[u8; crate::items::KIT]) -> (Option<Id>, Vec3) {
    use crate::items::*;
    match hold {
        Hold::Tether => (Some(Id::Launcher), tier(kit[TETHER].max(1) - 1)), Hold::Glaive => (Some(Id::Glaive), tier(kit[GLAIVE])), Hold::Caster => (Some(Id::Caster), tier(kit[CASTER])), Hold::Lance => (Some(Id::Lance), tier(kit[LANCE].max(1) - 1)),
        Hold::Cutter => (Some(Id::Cutter), tier(kit[CUTTER].max(1) - 1)), Hold::Mallet => (Some(Id::Mallet), tier(kit[MALLET].max(1) - 1)), Hold::Sled => (Some(Id::Sled), Vec3::ONE), Hold::Pick => (Some(Id::Pick), head_of(kit[PICK])), Hold::Drill => (Some(Id::DrillGun), Vec3::ONE), _ => (None, Vec3::ONE),
    }
}
/// A friend, standing where they were last seen.
/// The way a rower faces: with the hull, and only the head and shoulders turn. Whoever stands turns altogether.
fn facing(b: &Boat, a: f32) -> f32 { let a = (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; if b.hull.make().stand { a } else { a.clamp(-0.5, 0.5) } }
fn seat_of(b: &Boat, seat: u8) -> Vec3 { let s = b.hull.make().seats; s[(seat as usize).min(s.len() - 1)] }
/// How far the hands are out with the oars.
fn oar(b: &Boat, t: f32) -> f32 { if b.hull == Hull::Skiff { stroke(b, t) } else { 0.0 } }
/// A hull on the waves: in the world's axes round the raft, bow to -z.
fn hull_at(w: &World, b: &Boat, h: &impl Fn(f32, f32) -> f32) -> Mat4 {
    let (at, yaw) = w.lies(b);
    let m = b.hull.make();
    riding_waves(w, at, yaw, m.long * 0.5, m.beam, b.y, h) * Mat4::from_rotation_z(b.rudder * b.v * if b.hull == Hull::Cutter { 0.030 } else { 0.016 }) * Mat4::from_rotation_x(0.010 * b.v.max(0.0) * (b.hull == Hull::Launch) as u8 as f32)
}
fn riding_waves(w: &World, at: Vec2, yaw: f32, half: f32, wide: f32, y: f32, h: &impl Fn(f32, f32) -> f32) -> Mat4 {
    let (p, yaw) = (spin(at, w.course), yaw + w.course);
    let (d, s) = (spin(vec2(0.0, -1.0), yaw) * half * 0.8, spin(Vec2::X, yaw) * wide);
    let calm = smooth(-3.5, -0.2, y);
    let g = |q: Vec2| h(q.x, q.y) * calm;
    let (f, b, r, l) = (g(p + d), g(p - d), g(p + s), g(p - s));
    t3(p.x, (f + b + r + l) * 0.25 + 0.04 + y, p.y) * ry(yaw) * Mat4::from_rotation_x((f - b).atan2(half * 1.6) * 0.85) * Mat4::from_rotation_z((r - l).atan2(wide * 2.0) * 0.5)
}
/// Boats, and the ship that passes.
fn boats(w: &World, h: &impl Fn(f32, f32) -> f32, pal: &Palette, main: &mut Batch, films: &mut Batch, lights: &mut Vec<Light>) {
    let t = w.clock;
    let lamp = |lights: &mut Vec<Light>, p: Vec3, range: f32, col: Vec3| lights.push(Light { pos: p, range, col: col * (0.25 + pal.night) });
    for b in &w.boats {
        let m = hull_at(w, b, h);
        let glow = Look { emi: 0.5 + 0.7 * pal.night, ..PLAIN };
        let full = w.riders().iter().any(|r| r.1 == b.id);
        match b.hull {
            Hull::Skiff => {
                main.add(Id::BoatSkiff, m, glow);
                let (a, dip) = ((t * 3.4).sin(), (t * 3.4).cos());
                let (go, turn) = ((b.v / 1.8).clamp(-1.0, 1.0), b.rudder);
                for s in [-1.0f32, 1.0] {
                    let pull = if full { (go.abs() + turn.abs()).min(1.0) } else { 0.0 };
                    // Backing with one oar turns her.
                    let way = if go.abs() > 0.25 || turn * s < 0.0 { 1.0 } else { -1.0 } * if go < -0.1 { -1.0 } else { 1.0 };
                    let o = vec3(crate::ships::OAR.x * s, crate::ships::OAR.y, crate::ships::OAR.z);
                    let m = m * Mat4::from_translation(o) * if s < 0.0 { ry(std::f32::consts::PI) } else { Mat4::IDENTITY };
                    let m = if full { m * ry(s * a * 0.55 * pull) * Mat4::from_rotation_z(-0.30 + 0.16 * dip * pull * way - 0.05 * pull) } else { m * ry(-s * 1.35) * Mat4::from_rotation_z(0.05) };
                    main.add(Id::BoatOar, m, PLAIN);
                }
                lamp(lights, m.transform_point3(vec3(0.0, 0.95, -1.60)), 7.0, AMBER_LAMP * 4.0);
            }
            Hull::Cutter => {
                main.add(Id::BoatCutter, m, glow);
                // The boom swings to the side the wind blows to; a cutter at rest has it amidships.
                let wind = spin(WIND, -(w.lies(b).1 + w.course));
                let (side, aft) = (if wind.x < 0.0 { -1.0 } else { 1.0 }, smooth(0.5, -1.0, wind.y));
                let a = if full { side * (0.18 + 1.05 * aft) } else { 0.10 } + 0.03 * (t * 1.3).sin();
                let belly = side * if full { 1.0 + 0.10 * (t * 2.1).sin() } else { 0.3 };
                main.add(Id::BoatSail, m * Mat4::from_translation(crate::ships::MAST) * ry(a) * Mat4::from_scale(vec3(belly, 1.0, 1.0)), PLAIN);
                lamp(lights, m.transform_point3(vec3(0.0, 1.30, 2.72)), 8.0, AMBER_LAMP * 4.0);
            }
            Hull::Launch => {
                let hot = if b.fuel > 0.0 && full { 1.0 } else { 0.35 };
                main.add(Id::BoatLaunch, m, Look { emi: 0.5 + 0.6 * hot, ..PLAIN });
                lights.push(Light { pos: m.transform_point3(vec3(0.0, 0.55, 1.55)), range: 4.5, col: vec3(1.0, 0.36, 0.12) * 3.0 * hot });
                lamp(lights, m.transform_point3(vec3(0.0, 1.12, -2.35)), 10.0, AMBER_LAMP * 6.0);
            }
            Hull::Pod => {
                let deep = smooth(-1.0, -6.0, b.y);
                main.add(Id::BoatPod, m, Look { emi: 0.6 + deep + 0.5 * pal.night, ..PLAIN });
                main.add(Id::BoatScrew, m * t3(0.0, -0.10, 1.36) * Mat4::from_rotation_z(t * 1.5 + b.at.x * 2.0 + b.at.y * 2.0), PLAIN);
                films.add(Id::BoatGlass, m, Look { emi: 0.5, ..PLAIN });
                for s in [-1.0f32, 1.0] { lights.push(Light { pos: m.transform_point3(vec3(s * 0.7, -0.3, -2.6)), range: 11.0 + 6.0 * deep, col: vec3(0.70, 1.0, 0.92) * (1.0 + 7.0 * deep + 2.0 * pal.night) }); }
            }
        }
    }
    let Some(s) = &w.passer else { return };
    let (half, wide) = ship_size(s.sort);
    let at = w.from_world(s.at);
    if at.length() > 330.0 { return; }
    let m = riding_waves(w, at, s.yaw - w.course, half, wide, s.y, h);
    let flick = 0.92 + 0.08 * (t * 7.0).sin() * (t * 3.1).sin();
    let look = Look { flash: s.flash, ..PLAIN };
    match s.sort {
        Sort::Derelict => { main.add(Id::ShipDrifter, m * Mat4::from_rotation_z(0.10 + 0.02 * (t * 0.5).sin()), look); }
        Sort::Pilgrims => {
            main.add(Id::ShipBarge, m, Look { emi: (0.7 + 0.5 * pal.night) * flick, ..look });
            main.add(Id::ShipSingers, m * Mat4::from_rotation_z(0.015 * (t * 1.1).sin()), PLAIN);
            for (p, r, k) in [(vec3(0.0, 3.8, -5.55), 14.0, 9.0), (vec3(0.0, 2.2, 0.0), 9.0, 7.0), (vec3(0.0, 1.3, 0.2), 5.0, 5.0)] { lights.push(Light { pos: m.transform_point3(p), range: r, col: AMBER_LAMP * k * flick * (0.3 + pal.night) }); }
        }
        Sort::Wreckers => {
            main.add(Id::ShipRaider, m, look);
            if s.left > 0.0 {
                let l = m * Mat4::from_translation(crate::ships::LURE) * Mat4::from_rotation_z(0.22 * (t * 1.2).sin());
                main.add(Id::ShipLure, l, Look { emi: 1.3 * flick, ..PLAIN });
                lights.push(Light { pos: l.transform_point3(vec3(0.0, -0.5, 0.0)), range: 16.0, col: AMBER_LAMP * 14.0 * flick });
            }
        }
    }
}
const AMBER_LAMP: Vec3 = Vec3::new(1.0, 0.58, 0.24);
fn friend(w: &World, m: &coop::Mate, me: &crate::human::Params, raft: Mat4, turned: Mat4, h: impl Fn(f32, f32) -> f32) -> (Body, Option<(Id, Mat4, Vec3)>, Vec3) {
    let (b, s) = (&m.body, &m.shown);
    let size = Mat4::from_scale(Vec3::splat(crate::human::stature(me)));
    let craft = w.boats.iter().find(|c| c.id == b.boat && b.boat != 0);
    let model = if let Some(c) = craft {
        hull_at(w, c, &h) * Mat4::from_translation(seat_of(c, b.seat)) * ry(facing(c, s.yaw - w.lies(c).1) + std::f32::consts::PI) * size
    } else if b.swimming {
        let e = turned.transform_point3(s.pos + Vec3::Y * EYE);
        t3(e.x, e.y + DECK_Y + h(e.x, e.z) * smooth(-1.6, 0.4, e.y), e.z) * turned * ry(s.yaw + std::f32::consts::PI) * size * t3(0.0, -1.62, 0.0)
    } else {
        (if b.ashore { turned * Mat4::from_translation(s.pos + Vec3::Y * DECK_Y) } else { raft * Mat4::from_translation(s.pos) }) * ry(s.yaw + std::f32::consts::PI) * size
    };
    let hold = if b.boat != 0 && b.seat == 0 && b.tool == 0 && b.tether == Tether::Idle { Hold::Wheel } else if b.swimming && b.kit[crate::items::SLED] > 0 && s.pos.y < -DECK_Y - 1.35 && b.swing <= 0.0 { Hold::Sled } else if b.helm { Hold::Wheel } else { match (b.tool, b.arm) { (0, _) => Hold::Tether, (1, 1) => Hold::Glaive, (1, 2) => Hold::Caster, (1, _) => Hold::Lance, (3, _) => Hold::Cutter, (4, _) => if b.kit[crate::items::PICK] > 2 { Hold::Drill } else { Hold::Pick }, _ => Hold::Mallet } };
    let back = match hold { Hold::Tether => if let Tether::Charging(c) = b.tether { c } else { 0.0 }, Hold::Lance => b.wind_up, Hold::Wheel => craft.map_or(w.rudder, |c| c.rudder), _ => 0.0 };
    let task = Task { hold, punch: craft.map_or((b.swing * std::f32::consts::PI).sin(), |c| if hold == Hold::Wheel { oar(c, w.clock) } else { (b.swing * std::f32::consts::PI).sin() }), back, pitch: if hold == Hold::Wheel { s.pitch * 0.4 } else { s.pitch }, t: w.clock + b.who as f32 * 2.7, sit: craft.is_some_and(|c| !c.hull.make().stand) as u8 as f32 };
    let j = crate::human::joints(me);
    let posed = pose(&j, &s.moves, &task);
    let (id, tint) = in_hand(hold, &b.kit);
    let at = if hold == Hold::Sled { posed.bones[crate::pose::CHEST] * t3(0.0, 1.86, 0.16) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) } else { posed.tool };
    let tool = id.filter(|_| !b.swimming || task.punch.max(back) > 0.1 || hold == Hold::Sled).map(|id| (id, model * at, tint));
    use crate::human::{AGE, EMBLEM, FRECKLES, HELMET};
    let head = (model * posed.bones[crate::pose::HEAD]).transform_point3(vec3(0.0, 2.02, 0.0));
    (Body { slot: b.who as usize + 1, bones: posed.bones, model, wear: crate::human::wear(me), gait: vec4((task.t * 1.5).sin(), j.shoulder.x, j.wrist.x, j.wrist.z), skin: vec4(me[FRECKLES], me[AGE], me[HELMET], me[EMBLEM]), seen: true }, tool, head)
}
fn task(w: &World) -> Task {
    let s = (w.swing * std::f32::consts::PI).sin();
    let craft = w.riding();
    let hold = if craft.is_some() && w.seat == 0 && w.tool == 0 && w.tether == Tether::Idle { Hold::Wheel } else if w.swimming && w.kit[crate::items::SLED] > 0 && w.pos.y < -DECK_Y - 1.35 && w.swing <= 0.0 { Hold::Sled } else if w.helm { Hold::Wheel } else { match (w.tool, w.arm) { (0, _) => Hold::Tether, (1, 1) => Hold::Glaive, (1, 2) => Hold::Caster, (1, _) => Hold::Lance, (3, _) => Hold::Cutter, (4, _) => if w.kit[crate::items::PICK] > 2 { Hold::Drill } else { Hold::Pick }, _ => Hold::Mallet } };
    let back = match hold { Hold::Tether => if let Tether::Charging(c) = w.tether { c } else { 0.0 }, Hold::Lance => w.wind_up, Hold::Wheel => craft.map_or(w.rudder, |c| c.rudder), _ => 0.0 };
    let s = craft.filter(|_| hold == Hold::Wheel).map_or(s, |c| oar(c, w.clock));
    Task { hold, punch: s, back, pitch: if hold == Hold::Wheel { w.pitch * 0.4 } else { w.pitch }, t: w.clock, sit: craft.is_some_and(|c| !c.hull.make().stand) as u8 as f32 }
}
/// A copper pick, then an iron one.
fn head_of(t: u8) -> Vec3 { if t < 2 { vec3(1.35, 0.88, 0.62) } else { Vec3::ONE } }
/// Better tools are tinted: bell metal, then storm glass.
fn tier(t: u8) -> Vec3 { [Vec3::ONE, vec3(0.80, 1.12, 1.25), vec3(1.15, 0.85, 1.45)][t as usize % 3] }
/// The models that make up a build piece, for its picture in the menu.
pub fn piece_batch(p: Piece, m: Mat4) -> Batch {
    let mut b = Batch::new(m.w_axis.truncate().xz());
    if let Some(plan) = p.plan() {
        for p in plan {
            let t = m * piece_mat(p.q, p.r, p.l);
            if p.piece.edge().is_some() { let e = edge_key(p.q, p.r, p.l, p.turn as usize); for (n, v) in piece_batch(p.piece, m * edge_mat(&e)).0.into_iter().enumerate() { b.0[n].extend(v); } }
            else { for (n, v) in piece_batch(p.piece, t * rot_mat(rot_from(p.turn))).0.into_iter().enumerate() { b.0[n].extend(v); } }
        }
        return b;
    }
    if let Some(k) = p.edge() {
        b.add(edge_id(k), m, PLAIN);
        if k == EdgeKind::Gate { b.add(Id::GateLeaf, m * t3(-0.50, 0.03, 0.0), PLAIN); }
        if k == EdgeKind::Door { b.add(Id::DoorLeaf, m * t3(-0.52, 0.05, 0.0), PLAIN); }
    } else if let Some(r) = p.roof() { b.add(roof_id(r), m, PLAIN); }
    else if p == Piece::Plating || p == Piece::Armour { b.add(Id::Deck, m, PLAIN); b.add(if p == Piece::Armour { Id::Armour } else { Id::Plating }, m, PLAIN); }
    else if let Some(i) = p.item() { b.add(item_id(i), m, PLAIN); extras(&mut b, i, m); }
    else { b.add(Id::Deck, m, PLAIN); if p == Piece::Loft { b.add(Id::Struts, m, PLAIN); } }
    b
}
fn edge_id(k: EdgeKind) -> Id {
    match k {
        EdgeKind::Rail => Id::Rail, EdgeKind::Wall => Id::Wall, EdgeKind::Porthole => Id::Porthole, EdgeKind::HalfWall => Id::HalfWall, EdgeKind::Arch => Id::Arch,
        EdgeKind::Door => Id::DoorFrame, EdgeKind::Lattice => Id::Lattice, EdgeKind::Ladder => Id::Ladder, EdgeKind::Net => Id::Net, EdgeKind::Bulwark => Id::Bulwark, EdgeKind::Window => Id::Window,
        EdgeKind::Steps => Id::Steps, EdgeKind::StoneWall => Id::StoneWall, EdgeKind::Picket => Id::Picket, EdgeKind::Gate => Id::GateFrame,
    }
}
/// All that glows in a ring that is awake. It swells while the road is open.
fn shine(main: &mut Batch, films: &mut Batch, lights: &mut Vec<Light>, m: Mat4, mid: f32, r: f32, w: &World, t: f32) {
    let open = w.road.as_ref().map_or(0.0, |r| 1.0 - (r.left / CALL).clamp(0.0, 1.0));
    let k = 0.55 + 0.08 * (t * 1.7).sin() + 2.6 * open * open;
    let c = m * t3(0.0, mid, 0.0);
    let big = r / 1.98;
    for (n, (size, pace)) in [(0.985, 0.5 + 5.0 * open), (0.93, -0.8 - 7.0 * open)].into_iter().enumerate() { main.add(Id::GateArcs, c * t3(0.0, 0.0, [0.05, -0.05][n] * big) * Mat4::from_rotation_z(t * pace) * Mat4::from_scale(vec3(r * size, r * size, r)), Look { emi: 0.8 + k * 0.5, ..PLAIN }); }
    films.add(Id::GateFilm, c * Mat4::from_scale(vec3(r, r, 1.0)), Look { emi: k, ..PLAIN });
    main.add(Id::GatePearl, m * t3(0.0, mid + if big > 0.9 { 2.90 } else { 1.23 }, 0.0) * Mat4::from_scale(Vec3::splat(if big > 0.9 { 1.0 } else { 0.44 })), Look { emi: 1.0 + open, ..PLAIN });
    lights.push(Light { pos: c.transform_point3(Vec3::ZERO), range: 6.0 + 5.0 * big + 5.0 * open, col: roadworks::LIGHT * (2.2 + 2.2 * big + 16.0 * open) });
}
pub fn item_id(i: Item) -> Id {
    match i {
        Item::TideGate => Id::GateNew, Item::BaseStone => Id::BaseStone, Item::Slipway => Id::Slipway, Item::Prow => Id::Prow, Item::SternLamp => Id::SternLamp,
        Item::Ramp => Id::Ramp, Item::Still => Id::Still, Item::Planter => Id::Planter, Item::Lantern => Id::Lantern, Item::Hammock => Id::Hammock,
        Item::Flare => Id::Flare, Item::Banner => Id::Banner, Item::Spinner => Id::SpinPost, Item::Nook => Id::Nook, Item::Locker => Id::Locker, Item::Helm => Id::Helm, Item::Sail => Id::Mast, Item::Engine => Id::Engine, Item::Bench => Id::Bench, Item::Kiln => Id::Kiln, Item::Galley => Id::Galley, Item::Mill => Id::Mill, Item::Condenser => Id::Condenser, Item::Hothouse => Id::Hothouse, Item::Dredge => Id::Dredge, Item::ArcLamp => Id::ArcLamp, Item::Crate => Id::Crate, Item::Hold => Id::Hold, Item::Table => Id::Table, Item::Fern => Id::Fern,
        Item::Campfire => Id::Campfire, Item::Bed => Id::Bed, Item::Garden => Id::Garden, Item::Chair => Id::Chair, Item::Shelf => Id::Shelf, Item::LampPost => Id::LampPost, Item::FlowerBed => Id::FlowerBed, Item::Fountain => Id::Fountain, Item::Statue => Id::Statue,
        Item::None | Item::Heart => Id::Deck,
        Item::PitProp => Id::PitProp, Item::MineLamp => Id::MineLamp, Item::Track => Id::Track, Item::Cart => Id::Cart, Item::Winch => Id::Winch, Item::DrillRig => Id::DrillRig, Item::Smelter => Id::Smelter,
        _ => ALL[Id::Stool as usize + i as usize - Item::Stool as usize],
    }
}
fn roof_id(r: u8) -> Id { [Id::Canopy, Id::Dome, Id::Roof, Id::Thatch, Id::Steeple][r as usize % 5] }
/// Nets and steps must be on the open side of their edge.
fn edge_fix(w: &World, e: &EdgeKey, k: EdgeKind) -> Mat4 {
    let flip = matches!(k, EdgeKind::Net | EdgeKind::Steps) && !w.tiles.contains_key(&(e.0, e.1, e.2));
    edge_mat(e) * if flip { ry(std::f32::consts::PI) } else { Mat4::IDENTITY }
}
/// Moving parts that stand on an item's fixed one.
fn extras(b: &mut Batch, i: Item, m: Mat4) {
    match i {
        Item::Campfire => for n in 0..4 { let a = n as f32 * 1.6; b.add(Id::Flame, m * t3(a.cos() * 0.07, 0.14 + 0.07 * n as f32, a.sin() * 0.07) * ry(a), Look { emi: 2.0, ..PLAIN }); },
        Item::Garden => for (x, z) in [(-0.34, -0.40), (0.30, -0.42), (0.0, 0.0), (-0.28, 0.42), (0.40, 0.36)] { let p = m * t3(x, 0.28, z) * ry(x * 9.0) * Mat4::from_scale(Vec3::splat(0.65)); b.add(Id::Plant, p, PLAIN); b.add(Id::Fruit, p, PLAIN); },
        Item::Spinner => b.add(Id::SpinRotor, m * t3(0.0, 1.65, 0.0), PLAIN),
        Item::Mill => b.add(Id::MillRotor, m * t3(0.0, 1.05, 0.0), PLAIN),
        Item::Helm => b.add(Id::Wheel, m * t3(0.0, 1.00, 0.14) * Mat4::from_rotation_x(-0.42) * Mat4::from_scale(Vec3::splat(0.80)), PLAIN),
        Item::Sail => { b.add(Id::Yard, m * t3(0.0, 5.7, 0.0), PLAIN); b.add(Id::Cloth, m * t3(0.0, 5.7, 0.0), PLAIN); }
        Item::Engine => b.add(Id::Flywheel, m * t3(0.47, 0.62, 0.0), PLAIN),
        Item::Winch => { b.add(Id::Platform, m * t3(0.0, 0.07, 0.0), PLAIN); b.add(Id::Rope, m * t3(0.0, 2.44, 0.0) * Mat4::from_scale(vec3(1.0, 0.62, 1.0)), PLAIN); }
        Item::DrillRig => b.add(Id::DrillBit, m, PLAIN),
        Item::Cart => b.add(Id::CartLoad, m, PLAIN),
        _ => {}
    }
    furnish(b, i, m, PLAIN, 1.0, 0.0, 0.0, None);
}
/// What moves in furnishings: flames, fish, hands of clocks. Without a world, as they look in the menu.
fn furnish<'a>(b: &mut Batch, i: Item, m: Mat4, paint: Look, t: f32, ph: f32, grow: f32, w: impl Into<Option<&'a World>>) {
    let w = w.into();
    let mut fire = |at: Vec3, wide: f32, tall: f32, n: usize| for k in 0..n {
        let s = (t * (1.3 + 0.13 * k as f32) + k as f32 * 0.37 + ph).fract();
        let a = k as f32 * 2.4 + t * 0.6;
        b.add(Id::Flame, m * Mat4::from_translation(at + vec3(a.cos() * wide * (1.0 - s), tall * s, a.sin() * wide * 0.7 * (1.0 - s))) * ry(a) * Mat4::from_scale(vec3(1.0 - 0.8 * s, 1.0 - 0.35 * s, 1.0 - 0.8 * s) * 0.95), Look { emi: 2.6 - 1.6 * s, ..PLAIN });
    };
    match i {
        Item::Fireplace => fire(vec3(0.0, 0.24, 0.0), 0.20, 0.30, 7),
        Item::Brazier => fire(vec3(0.0, 0.66, 0.0), 0.12, 0.34, 6),
        Item::Globe => b.add(Id::GlobeBall, m * t3(0.0, 0.245, 0.0) * Mat4::from_rotation_z(-0.35) * ry(t * 0.12 + ph), paint),
        Item::MusicBox => b.add(Id::MusicTop, m * t3(0.0, 0.110, 0.0) * ry(if grow > 0.0 { t * 2.6 } else { ph }), paint),
        Item::WindChime => { let wind = 0.05 + 0.10 * w.map_or(0.0, |w| w.storm); b.add(Id::ChimeTubes, m * t3(0.30, 1.90, 0.0) * Mat4::from_rotation_x((t * 1.7 + ph).sin() * wind) * Mat4::from_rotation_z((t * 1.3 + ph * 2.0).sin() * wind) * ry((t * 0.4 + ph).sin() * 0.5), paint); }
        Item::Bell => b.add(Id::BellBody, m * t3(0.0, 1.68, 0.0) * Mat4::from_rotation_x((t * 5.2).sin() * 0.62 * grow * grow + 0.012 * (t * 0.9 + ph).sin()), paint),
        Item::FlagPole => {
            // Flies down the wind, wherever its pole faces.
            let a = m.x_axis.z.atan2(m.x_axis.x);
            b.add(Id::Flag, m * t3(0.0, 3.74, 0.0) * ry(a - WIND.y.atan2(WIND.x) + 0.10 * (t * 0.7 + ph).sin()), Look { anim: 1.0, phase: ph, ..paint });
        }
        Item::Clock => {
            let h = w.map_or(0.42, |w| w.day_t()) * 24.0;
            for (a, s, z) in [(h / 12.0, vec3(1.5, 0.80, 1.0), 0.040), (h.fract(), vec3(1.0, 1.20, 1.0), 0.046)] { b.add(Id::ClockHand, m * t3(0.0, 0.0, z) * Mat4::from_rotation_z(-a * std::f32::consts::TAU) * Mat4::from_scale(s), PLAIN); }
        }
        Item::FishTank => for k in 0..3 {
            let f = k as f32;
            let a = t * (0.5 + 0.12 * f) * if k == 1 { -1.0 } else { 1.0 } + f * 2.1 + ph;
            let p = vec3(a.cos() * (0.21 - 0.03 * f), 0.16 + 0.07 * f + 0.02 * (t * 0.9 + f).sin(), a.sin() * 0.075);
            let v = vec2(-a.sin() * 0.21, a.cos() * 0.075) * if k == 1 { -1.0 } else { 1.0 };
            b.add(Id::Fish, m * Mat4::from_translation(p) * ry((-v.x).atan2(-v.y)) * Mat4::from_scale(Vec3::splat(0.22)), Look { anim: 4.0, phase: f * 2.0, tint: [vec3(1.5, 0.7, 0.4), vec3(1.3, 1.1, 0.5), vec3(0.7, 1.1, 1.4)][k], ..PLAIN });
        },
        _ => {}
    }
}
/// How far the sea falls away at a distance from a whirlpool's middle. Mirrored in water.vert.
pub fn pool_dip(d: f32) -> f32 { 5.2 * (-(d * d) / 190.0).exp() + 1.1 * (1.0 - smooth(0.0, POOL, d)) }
