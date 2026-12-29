//! Playing together. One raft belongs to the host, whose game runs the world for everybody.
//! A guest walks, swims and looks by itself and tells the host where it stands and what it presses;
//! the host lets each friend act by putting their body in the place of its own for a moment.
//! Messages are JSON objects that always tell the whole of the present, so a lost one does no harm.
//! How they travel (a room on the web, the local network on a phone) is not known here.
use super::*;
use crate::pose::Moves;
use serde_json::{json, Value};
use std::collections::VecDeque;

/// Friends aboard at once, besides the host, and how many are remembered in a save.
pub const MATES: usize = 3;
pub const BUNKS: usize = 12;
const CHUNK: usize = 1700;
const ALL: u8 = 255;
/// Seconds without a word before a friend counts as gone.
const SILENT: f32 = 20.0;
/// What everybody aboard hears of.
const SHARED: [&str; 28] = ["road", "arrive", "shut", "wake", "boom", "tune", "bell", "night", "dawn", "storm", "thunder", "bite", "sight", "giant", "anchor", "crash", "scrape", "near", "win", "quest", "repel", "flare", "sleep", "chart", "land", "chat", "aboard", "left"];
/// What a guest's own game may say; the rest comes from the host.
const OWN: [&str; 5] = ["foot_deck", "foot_sand", "step", "splash", "draw"];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Role { #[default] Solo, Host, Guest }

macro_rules! keeper {
    ($($f:ident: $t:ty),* $(,)?) => {
        /// Everything that belongs to one player and not to the raft.
        #[derive(Clone)]
        pub struct Keeper { $(pub $f: $t),* }
        impl Keeper {
            fn swap(&mut self, w: &mut World) { $(std::mem::swap(&mut self.$f, &mut w.$f);)* }
            fn of(w: World) -> Keeper { Keeper { $($f: w.$f),* } }
        }
    };
}
keeper! {
    pos: Vec3, vel: Vec3, eye_y: f32, yaw: f32, pitch: f32, swimming: bool, grounded: bool, bob: f32, vigor: f32, water: f32, food: f32,
    pack: Bag, kit: [u8; KIT], chest: Option<Key>, arm: usize, wind_up: f32, ammo: u8, tired: f32, blows: u8, moves: Moves, faced: f32, crushed: f32, full_told: f32,
    tool: usize, piece: usize, turn: u8, tether: Tether, head: Vec3, head_vel: Vec3, swing: f32, hurt: f32, glaze: u8, fold: u8, free: bool, helm: bool, trading: bool,
    ashore: bool, breath: f32, gear: u8, sprint: f32, undo: Vec<Vec<(Target, Piece)>>, repeat: f32, stride: f32, prev: Input, moved: f32, shots: u32, who: u8, boat: u8, seat: u8,
}
/// What a friend left in their bunk.
#[derive(Clone, Serialize, Deserialize)]
pub struct Stowed { name: String, pack: Bag, kit: Vec<u8>, gear: u8, vitals: [f32; 3] }

/// How a friend looks on this screen: eased between messages.
#[derive(Clone, Default)]
pub struct Shown { pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub pitch: f32, pub moves: Moves, faced: f32, fresh: bool }
#[derive(Clone)]
pub struct Mate {
    /// The transport's name for them, and the key their belongings are kept under.
    peer: String,
    uid: String,
    token: u32,
    pub name: String,
    /// Their character, packed by the page's side; opaque here.
    pub look: String,
    pub body: Keeper,
    pub shown: Shown,
    pub(super) input: Input,
    taps: [u8; 2],
    owed: [u8; 2],
    ack: u32,
    warp: u8,
    said: u32,
    frame: u32,
    heard: f32,
}
/// Where somebody is, for whatever has to mind everyone at once.
#[derive(Clone)]
pub struct Folk { pub who: u8, pub pos: Vec3, pub ashore: bool, pub swims: bool, pub helm: bool, pub boat: u8, pub seat: u8 }

/// A thing done from a menu. A guest's are sent to the host.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Act { Craft = 1, Shift, Send, Stow, Tidy, Toss, Use, Shut, Undo, Anchor, Eat, Drink, Trade, Mark, Turn, Lift, Road, Base, Name, Ship }

#[derive(Default)]
pub struct Net {
    pub role: Role,
    pub mates: Vec<Mate>,
    pub folk: Vec<Folk>,
    pub hits: Vec<(u8, f32)>,
    /// Bunks of friends who are not aboard.
    pub known: Vec<(String, Stowed)>,
    pub name: String,
    pub look: String,
    uid: String,
    token: u32,
    events: VecDeque<(u32, u8, String, String, f32)>,
    seq: u32,
    frame: u32,
    // Host: the slow part of the world, sent in pieces.
    blob: (u32, Vec<String>, String),
    at: usize,
    round: bool,
    dirty: bool,
    wait: f32,
    // Guest.
    ready: bool,
    heard: f32,
    acts: VecDeque<(u32, u8, [i32; 5])>,
    acted: u32,
    said: (u32, String),
    taps: [u8; 2],
    warp: u8,
    parts: (u32, Vec<Option<String>>),
    done: u32,
    place: Vec2,
    course: f32,
    rate: f32,
    last: f32,
    aims: [Vec<(Vec3, f32)>; 2],
    held_input: Input,
    raft_frame: u32,
    /// Gates that are awake, as the host tells them.
    pub roads: Vec<(Cell, bool)>,
}

impl Net {
    /// Something that is told slowly has changed.
    pub fn stir(&mut self) { self.dirty = true; }
}
/// Names are shown to others, so they stay short and plain.
pub fn plain(s: &str, most: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff0..=0xffff)).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect::<String>().trim().to_string()
}
fn wrap(a: f32) -> f32 { (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI }

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub fn to64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..=c.len() { s.push(B64[(n >> (18 - 6 * k) & 63) as usize] as char); }
    }
    s
}
pub fn from64(s: &str) -> Option<Vec<u8>> {
    let mut o = Vec::with_capacity(s.len() * 3 / 4);
    let (mut n, mut k) = (0u32, 0);
    for c in s.bytes() {
        n = n << 6 | B64.iter().position(|x| *x == c)? as u32;
        k += 6;
        if k >= 8 { k -= 8; o.push((n >> k) as u8); n &= (1 << k) - 1; }
    }
    Some(o)
}
/// A tight row of numbers.
#[derive(Default)]
struct Pen(Vec<u8>);
impl Pen {
    fn b(&mut self, v: u8) { self.0.push(v); }
    fn h(&mut self, v: u16) { self.0.extend(v.to_le_bytes()); }
    fn w(&mut self, v: u32) { self.0.extend(v.to_le_bytes()); }
    fn f(&mut self, v: f32) { self.0.extend(v.to_le_bytes()); }
    /// A fraction in hundredths, up to 327 either way.
    fn c(&mut self, v: f32) { self.h((v * 100.0).round().clamp(-32767.0, 32767.0) as i16 as u16); }
    /// 0 to `most` in one byte.
    fn u(&mut self, v: f32, most: f32) { self.b((v / most * 255.0).round().clamp(0.0, 255.0) as u8); }
    fn a(&mut self, v: f32) { self.h((wrap(v) * 10000.0) as i16 as u16); }
    fn v(&mut self, v: Vec3) { self.c(v.x); self.c(v.y); self.c(v.z); }
    fn flags(&mut self, f: &[bool]) { self.b(f.iter().enumerate().map(|(k, v)| (*v as u8) << k).sum()); }
}
/// Reads one back. Past the end everything is 0 and `bad` is set.
struct Eye<'a>(&'a [u8], bool);
impl Eye<'_> {
    fn n<const N: usize>(&mut self) -> [u8; N] {
        if self.0.len() < N { self.1 = true; self.0 = &[]; return [0; N]; }
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
    fn b(&mut self) -> u8 { self.n::<1>()[0] }
    fn h(&mut self) -> u16 { u16::from_le_bytes(self.n()) }
    fn w(&mut self) -> u32 { u32::from_le_bytes(self.n()) }
    fn f(&mut self) -> f32 { let v = f32::from_le_bytes(self.n()); if v.is_finite() { v } else { self.1 = true; 0.0 } }
    fn c(&mut self) -> f32 { self.h() as i16 as f32 / 100.0 }
    fn u(&mut self, most: f32) -> f32 { self.b() as f32 / 255.0 * most }
    fn a(&mut self) -> f32 { self.h() as i16 as f32 / 10000.0 }
    fn v(&mut self) -> Vec3 { vec3(self.c(), self.c(), self.c()) }
    fn flags(&mut self) -> [bool; 8] { let b = self.b(); std::array::from_fn(|k| b >> k & 1 == 1) }
}
const KINDS: [Kind; 6] = [Kind::Copper, Kind::Shell, Kind::Kelp, Kind::Glass, Kind::Capsule, Kind::Ember];
const STATES: [RayState; 5] = [RayState::Circle, RayState::Approach, RayState::Bite, RayState::Hunt, RayState::Flee];
use crate::island::Act as Mood;
fn mood(a: Mood) -> (u8, f32) { match a { Mood::Roam => (0, 0.0), Mood::Graze(t) => (1, t), Mood::Alert(t) => (2, t), Mood::Chase => (3, 0.0), Mood::Ready(t) => (4, t), Mood::Lunge(t) => (5, t), Mood::Rest(t) => (6, t), Mood::Flee(t) => (7, t), Mood::Buried => (8, 0.0) } }
fn moody(k: u8, t: f32) -> Mood { match k { 1 => Mood::Graze(t), 2 => Mood::Alert(t), 3 => Mood::Chase, 4 => Mood::Ready(t), 5 => Mood::Lunge(t), 6 => Mood::Rest(t), 7 => Mood::Flee(t), 8 => Mood::Buried, _ => Mood::Roam } }

impl Shown {
    fn aim(&mut self, dt: f32, b: &Keeper) {
        if !self.fresh || self.pos.distance(b.pos) > 6.0 { (self.pos, self.vel, self.yaw, self.pitch, self.faced, self.fresh) = (b.pos, b.vel, b.yaw, b.pitch, b.yaw, true); }
        let k = 1.0 - (-dt * 11.0).exp();
        let was = self.pos;
        self.pos = (self.pos + b.vel * dt * 0.6).lerp(b.pos + b.vel * 0.05, k);
        let v = (self.pos - was) / dt.max(1e-3);
        self.vel = self.vel.lerp(v, 1.0 - (-dt * 14.0).exp());
        self.yaw += wrap(b.yaw - self.yaw) * k;
        self.pitch += (b.pitch - self.pitch) * k;
        let (s, c) = self.yaw.sin_cos();
        let turn = wrap(self.yaw - self.faced) / dt.max(1e-3);
        self.faced = self.yaw;
        let v = self.vel;
        self.moves.step(dt, vec3(v.z * s - v.x * c, v.y, -v.x * s - v.z * c), b.grounded, b.swimming, turn, self.pitch);
    }
}
fn fresh_keeper(seed: u32) -> Keeper { let mut k = Keeper::of(World::new(seed)); k.pos = vec3(0.0, 0.0, -1.9); k }
fn stowed(name: &str, b: &Keeper) -> Stowed { Stowed { name: name.into(), pack: b.pack.clone(), kit: b.kit.to_vec(), gear: b.gear, vitals: [b.vigor, b.water, b.food] } }

// ---- everybody -----------------------------------------------------------------
impl World {
    pub fn event(&mut self, kind: &'static str, text: impl Into<String>) {
        let text = text.into();
        match self.net.role {
            Role::Guest => if !OWN.contains(&kind) { return; },
            Role::Host => {
                let shared = SHARED.contains(&kind);
                if (shared || self.who != 0) && !OWN[..3].contains(&kind) { self.tell(if shared { ALL } else { self.who }, kind, &text); }
                if self.who != 0 && !shared { return; }
            }
            Role::Solo => {}
        }
        self.events.push(Event { kind: kind.into(), text });
    }
    fn tell(&mut self, who: u8, kind: &str, text: &str) {
        self.net.seq += 1;
        self.net.events.push_back((self.net.seq, who, kind.into(), text.into(), self.clock));
        while self.net.events.len() > 24 { self.net.events.pop_front(); }
    }
    /// Notes where everybody is, for this step.
    pub(super) fn muster(&mut self) {
        self.net.folk.clear();
        if self.net.role != Role::Host { return; }
        self.net.folk.push(Folk { who: self.who, pos: self.pos, ashore: self.ashore, swims: self.swimming, helm: self.helm, boat: self.boat, seat: self.seat });
        for m in &self.net.mates { let b = &m.body; self.net.folk.push(Folk { who: b.who, pos: b.pos, ashore: b.ashore, swims: b.swimming, helm: b.helm, boat: b.boat, seat: b.seat }); }
    }
    fn others(&self) -> impl Iterator<Item = &Folk> { self.net.folk.iter().filter(|f| f.who != self.who) }
    /// Nobody is standing on the raft.
    pub(super) fn deserted(&self) -> bool { (self.ashore || self.swimming || self.boat != 0) && self.others().all(|f| f.ashore || f.swims || f.boat != 0) }
    pub(super) fn anyone_out(&self) -> bool { self.ashore || self.swimming || self.others().any(|f| f.ashore || f.swims) }
    /// The swimmer nearest to a place.
    pub(super) fn swimmer(&self, to: Vec2) -> Option<(u8, Vec2)> {
        self.swimming.then_some((self.who, self.pos.xz())).into_iter().chain(self.others().filter(|f| f.swims).map(|f| (f.who, f.pos.xz())))
            .min_by(|a, b| a.1.distance(to).total_cmp(&b.1.distance(to)))
    }
    /// What the hands at the wheel ask for, whoever they belong to: rudder and sail.
    pub(super) fn wheel(&self, input: &Input) -> Option<Vec2> {
        if self.helm { return Some(vec2(input.mx, input.mz)); }
        self.net.mates.iter().find(|m| m.body.helm).map(|m| vec2(m.input.mx, m.input.mz))
    }
    /// With somebody ashore the raft waits.
    pub(super) fn moor(&mut self) {
        if !self.anchored { self.anchored = true; self.sail = 0.0; self.event("anchor", "Anchor down. The raft will wait."); }
    }
    /// Does something from a menu, or asks the host to.
    pub fn act(&mut self, act: Act, a: [i32; 5]) {
        if self.net.role == Role::Guest {
            self.net.acted += 1;
            self.net.acts.push_back((self.net.acted, act as u8, a));
            while self.net.acts.len() > 12 { self.net.acts.pop_front(); }
            // Moving things about shows at once; the host's word follows. The rest waits for it.
            if !matches!(act, Act::Shift | Act::Send | Act::Tidy | Act::Stow | Act::Toss | Act::Shut) { return; }
        }
        self.perform(act, a);
        self.net.dirty = true;
    }
    fn perform(&mut self, act: Act, a: [i32; 5]) {
        let n = a.map(|v| v.max(0) as usize);
        match act {
            Act::Craft => self.craft(n[0]),
            Act::Shift => self.shift(n[0].min(1), n[1], n[2].min(1), n[3], a[4]),
            Act::Send => self.send(n[0].min(1), n[1]),
            Act::Stow => self.stow(),
            Act::Tidy => self.tidy(n[0].min(1)),
            Act::Toss => self.toss(n[0].min(1), n[1], a[2]),
            Act::Use => self.use_slot(n[0].min(1), n[1]),
            Act::Shut => self.chest = None,
            Act::Undo => self.undo(),
            Act::Anchor => self.anchor(),
            Act::Eat => self.eat(),
            Act::Drink => self.drink(),
            Act::Trade => self.trade(n[0]),
            Act::Mark => self.set_mark((a[0], a[1])),
            Act::Turn => self.turn_placed(a[0] != 0, a[1].clamp(0, 18) as u8),
            Act::Lift => self.lift(),
            Act::Road => self.call_road((a[0], a[1])),
            Act::Base => self.tend_base(a[0]),
            Act::Name => self.name_base(a),
            Act::Ship => self.shipwright(a[0], a[1]),
        }
    }
    /// How this world is played. Only its owner can change it.
    pub fn set_rules(&mut self, r: Rules) {
        if self.net.role == Role::Guest { return; }
        self.rules = Rules { danger: r.danger.min(2), day: r.day.min(2), needs: r.needs.min(2), gratis: r.gratis };
        self.net.dirty = true;
    }
    /// Says something to everybody aboard.
    pub fn say(&mut self, text: &str) {
        let t = plain(text, 90);
        if t.is_empty() { return; }
        match self.net.role {
            Role::Guest => self.net.said = (self.net.said.0 + 1, t),
            Role::Host => { let line = format!("{}: {t}", self.net.name); self.event("chat", line); }
            Role::Solo => {}
        }
    }
    /// Opens the raft to friends.
    pub fn host(&mut self, name: &str, look: &str) {
        self.net.role = Role::Host;
        self.net.dirty = true;
        self.introduce(name, look);
    }
    pub fn introduce(&mut self, name: &str, look: &str) {
        let n = plain(name, 16);
        self.net.name = if n.is_empty() { "Keeper".into() } else { n };
        self.net.look = plain(look, 160);
        self.net.dirty = true;
    }
    /// An empty world waiting to hear from a host. `uid` is what the host keeps this player's things under.
    pub fn visit(name: &str, look: &str, uid: &str, token: u32) -> World {
        let mut w = World::new(1);
        w.fixed = false;
        w.drop_isle();
        w.salvage.clear();
        w.stacks.clear();
        w.events.clear();
        w.net.role = Role::Guest;
        (w.net.uid, w.net.token) = (plain(uid, 40), token.max(1));
        w.introduce(name, look);
        w
    }
    /// Goes on alone. Friends' things stay in their bunks.
    pub fn close(&mut self) {
        while !self.net.mates.is_empty() { self.bunk(0); }
        self.net.role = Role::Solo;
        self.net.folk.clear();
        self.net.events.clear();
        self.net.blob = Default::default();
    }
    /// Whether the host has let this guest aboard, and seconds since it was last heard.
    pub fn joined(&self) -> (bool, f32) { (self.net.ready, self.clock - self.net.heard) }
    fn bunk(&mut self, n: usize) {
        let m = self.net.mates.remove(n);
        for s in &mut self.salvage { if s.by == m.body.who { s.held = false; } }
        if self.net.role != Role::Host { return; }
        self.net.known.retain(|k| k.0 != m.uid);
        self.net.known.insert(0, (m.uid.clone(), stowed(&m.name, &m.body)));
        self.net.known.truncate(BUNKS);
        self.net.dirty = true;
        self.event("left", format!("{} left", m.name));
    }
    pub(super) fn crew(&self) -> Vec<(String, Stowed)> {
        if self.net.role == Role::Guest { return vec![]; }
        self.net.mates.iter().map(|m| (m.uid.clone(), stowed(&m.name, &m.body))).chain(self.net.known.iter().cloned()).take(BUNKS).collect()
    }
    /// Lets one of the crew do something: their body and pack stand in for this player's.
    pub(super) fn for_mate(&mut self, who: u8, f: impl FnOnce(&mut World)) -> bool {
        let Some(n) = self.net.mates.iter().position(|m| m.body.who == who) else { return false };
        let mut m = self.net.mates.remove(n);
        let was = m.body.pos;
        m.body.swap(self);
        f(self);
        m.body.swap(self);
        if m.body.pos != was { m.warp = m.warp.wrapping_add(1); }
        self.net.mates.insert(n, m);
        true
    }
    /// Tells the crew of a stroke in the ground.
    pub(super) fn tell_dug(&mut self, b: crate::island::dig::Bite) { if self.net.role == Role::Host { self.tell(ALL, "dug", &crate::island::dig::written(&[b])); self.net.dirty = true; } }
    /// Takes over strokes that were made elsewhere. What is there already is left alone.
    pub(super) fn dug_too(&mut self, s: &str) {
        let Some(i) = &mut self.isle else { return };
        let have: BTreeSet<u64> = i.strokes().iter().map(|b| b.0).collect();
        let new: Vec<_> = crate::island::dig::read(s).into_iter().filter(|b| !have.contains(&b.0)).collect();
        i.dig_all(&new);
        if new.len() == 1 { self.chip(new[0], 9); }
    }
    /// The transport lost somebody.
    pub fn gone(&mut self, peer: &str) { if self.net.role == Role::Host { if let Some(n) = self.net.mates.iter().position(|m| m.peer == peer) { self.bunk(n); } } }
}

// ---- the host -------------------------------------------------------------------
impl World {
    pub(super) fn step_mates(&mut self, dt: f32) {
        if self.net.role != Role::Host { return; }
        while let Some(n) = self.net.mates.iter().position(|m| self.clock - m.heard > SILENT) { self.bunk(n); }
        let mut mates = std::mem::take(&mut self.net.mates);
        let hits = std::mem::take(&mut self.net.hits);
        for m in &mut mates {
            let raft = self.rev;
            m.body.swap(self);
            self.sit();
            let (pos, was) = (self.pos, (self.chest, self.pack.clone(), self.kit, self.gear));
            self.swing = (self.swing - dt * 2.6).max(0.0);
            self.hurt = (self.hurt - dt * 1.4).max(0.0);
            if self.boat == 0 { self.eye_y = self.pos.y + EYE; }
            self.full_told -= dt;
            for (who, b) in &hits { if *who == self.who { self.wound(*b); } }
            if self.helm && (m.input.jump || self.swimming || self.ashore || !self.has(Item::Helm)) { self.helm = false; }
            if self.ashore { self.moor(); }
            self.step_breath(dt);
            // A press that came and went between two messages still counts once.
            let mut i = m.input.clone();
            if m.owed[0] > 0 { m.owed[0] -= 1; self.prev.action = false; i.action = true; }
            self.step_tool(dt, &i);
            if m.owed[1] > 0 { m.owed[1] -= 1; self.interact(); }
            self.touch();
            self.watch_chest();
            self.step_vitals(dt);
            self.land();
            self.step_quest();
            self.prev = i;
            if self.pos != pos { m.warp = m.warp.wrapping_add(1); }
            if self.rev != raft || was != (self.chest, self.pack.clone(), self.kit, self.gear) { self.net.dirty = true; }
            m.body.swap(self);
            m.shown.aim(dt, &m.body);
        }
        // Whoever joined or left meanwhile was handled in `hear`, never here.
        self.net.mates = mates;
    }
    fn hear_guest(&mut self, peer: &str, v: &Value) {
        let text = |k: &str, n: usize| plain(v[k].as_str().unwrap_or(""), n);
        let (Some(p), token) = (v["p"].as_str().and_then(from64), v["t"].as_u64().unwrap_or(0) as u32) else { return };
        if token == 0 { return; }
        let n = match self.net.mates.iter().position(|m| m.peer == peer) {
            Some(n) if self.net.mates[n].token == token => n,
            Some(n) => { self.bunk(n); return; }
            None => {
                if self.net.mates.len() >= MATES { return; }
                let mut uid = text("u", 40);
                // The same account twice at once: the second is a stranger.
                if uid.is_empty() || self.net.mates.iter().any(|m| m.uid == uid) { uid = format!("{uid}~{token}"); }
                let who = (1..=MATES as u8).find(|k| self.net.mates.iter().all(|m| m.body.who != *k)).unwrap_or(1);
                let mut body = fresh_keeper(token);
                body.who = who;
                if let Some(k) = self.net.known.iter().position(|k| k.0 == uid) {
                    let s = self.net.known.remove(k).1;
                    for (k, t) in s.kit.iter().enumerate().take(KIT) { body.kit[k] = (*t).clamp(START[k], 3); }
                    body.pack = s.pack;
                    body.pack.0.retain(|x| (x.0 as usize) < THINGS && x.1 >= 0);
                    body.pack.resize(SLOTS[body.kit[PACK] as usize % 3]);
                    body.gear = s.gear.min(4);
                    [body.vigor, body.water, body.food] = s.vitals.map(|v| if v.is_finite() { v.clamp(5.0, 100.0) } else { 80.0 });
                }
                let name = { let n = text("n", 16); if n.is_empty() { "Keeper".to_string() } else { n } };
                self.net.mates.push(Mate { peer: peer.into(), uid, token, name: name.clone(), look: String::new(), body, shown: Shown::default(), input: Input::default(), taps: [0; 2], owed: [0; 2], ack: 0, warp: 1, said: v["c"][0].as_u64().unwrap_or(0) as u32, frame: 0, heard: self.clock });
                self.net.dirty = true;
                self.event("aboard", format!("{name} came aboard"));
                self.net.mates.len() - 1
            }
        };
        let clock = self.clock;
        let (mut acts, mut said) = (vec![], None);
        {
            let m = &mut self.net.mates[n];
            let (name, look) = (text("n", 16), text("l", 160));
            if !name.is_empty() && name != m.name { m.name = name; self.net.dirty = true; }
            if look != m.look { m.look = look; self.net.dirty = true; }
            let mut e = Eye(&p, false);
            let frame = e.w();
            if frame <= m.frame { return; }
            let (pos, vel, yaw, pitch) = (vec3(e.f(), e.f(), e.f()), e.v(), e.f(), e.a());
            let [swims, grounded, ashore, held, jump, sprint, ..] = e.flags();
            let pick: [u8; 6] = std::array::from_fn(|_| e.b());
            let taps = [e.b(), e.b()];
            let (mx, mz) = (e.u(2.0) - 1.0, e.u(2.0) - 1.0);
            let warp = e.b();
            let more = e.flags();
            if e.1 { return; }
            m.frame = frame;
            m.heard = clock;
            let b = &mut m.body;
            // Until the guest has gone where the host put it, its own idea of the place is old.
            if warp == m.warp && pos.abs().max_element() < 600.0 { (b.pos, b.vel, b.swimming, b.grounded, b.ashore) = (pos, vel.clamp(Vec3::splat(-20.0), Vec3::splat(20.0)), swims, grounded, ashore); (b.yaw, b.pitch) = (yaw, pitch.clamp(-1.5, 1.5)); }
            b.tool = match pick[0] { 3 if b.kit[CUTTER] == 0 => 0, 4 if b.kit[PICK] == 0 => 0, t => t.min(4) as usize };
            b.arm = match pick[1] as usize { GLAIVES if b.kit[GLAIVE] > 0 => GLAIVES, CASTERS if b.kit[CASTER] > 0 => CASTERS, _ => LANCES };
            b.piece = (pick[2] as usize).min(PIECES.len() - 1);
            b.turn = pick[3] % 72;
            b.free = more[0];
            b.glaze = pick[4] % GLAZES as u8;
            b.fold = if matches!(pick[5], 2 | 3 | 6) { pick[5] } else { 1 };
            m.input = Input { mx: if mx.abs() < 0.02 { 0.0 } else { mx }, mz: if mz.abs() < 0.02 { 0.0 } else { mz }, jump, action: held, interact: false, sprint };
            if m.frame > 1 { for k in 0..2 { m.owed[k] = (m.owed[k] + taps[k].wrapping_sub(m.taps[k])).min(3); } }
            m.taps = taps;
            for o in v["o"].as_array().into_iter().flatten().take(16) {
                let g = |k: usize| o[k].as_i64().unwrap_or(0);
                if g(0) as u32 > m.ack { m.ack = g(0) as u32; acts.push((g(1) as u8, [2, 3, 4, 5, 6].map(|k| g(k) as i32))); }
            }
            let c = v["c"][0].as_u64().unwrap_or(0) as u32;
            if c > m.said { m.said = c; said = Some(format!("{}: {}", m.name, plain(v["c"][1].as_str().unwrap_or(""), 90))); }
        }
        if let Some(s) = said { self.event("chat", s); }
        if acts.is_empty() { return; }
        self.net.dirty = true;
        self.muster();
        let mut m = self.net.mates.remove(n);
        m.body.swap(self);
        for (k, a) in acts { if let Some(act) = ACTS.iter().find(|x| **x as u8 == k) { self.perform(*act, a); } }
        m.body.swap(self);
        self.net.mates.insert(n, m);
    }
    /// The part of the world that changes seldom: the raft, the chart, packs.
    fn slow(&self) -> String {
        let mut s = self.record();
        (s.pack, s.kit, s.vitals, s.time, s.place, s.course, s.crew, s.isles) = (Bag::default(), vec![], [0.0; 3], 0.0, [0.0; 2], 0.0, vec![], 0);
        // Only the camp in sight matters to them.
        s.camps.retain(|c| self.isle.as_ref().is_some_and(|i| i.cell == c.0));
        s.mined.retain(|c| self.isle.as_ref().is_some_and(|i| i.cell == c.0));
        s.bases.retain(|b| self.has_stone(b.0));
        s.boats.clear();
        for (_, c) in &mut s.camps { c.seen = 0.0; }
        for (_, t) in s.tiles.iter_mut().chain(s.camps.iter_mut().flat_map(|c| &mut c.1.tiles)) { t.hp = t.hp.ceil(); t.grow = (t.grow * 20.0).floor() / 20.0; }
        let crew: Vec<Value> = std::iter::once(json!([0, 0, self.net.name, self.net.look, null, self.kit, 0, 0]))
            .chain(self.net.mates.iter().map(|m| json!([m.body.who, m.token, m.name, m.look, m.body.pack, m.body.kit, m.body.gear, m.ack]))).collect();
        json!({ "save": s, "open": self.open.iter().collect::<Vec<_>>(), "crew": crew, "fixed": self.fixed, "roads": self.roads() }).to_string()
    }
    fn fast(&mut self) -> String {
        self.net.frame += 1;
        let mut p = Pen::default();
        p.w(self.net.frame);
        for v in [self.time, self.place.x, self.place.y, self.course] { p.f(v); }
        p.c(self.speed);
        p.c(self.rudder);
        p.c(self.sail);
        p.u(self.storm, 1.0);
        p.u(self.flash, 1.0);
        p.u(self.flow, 1.0);
        p.u(self.flow_land, 1.0);
        p.flags(&[self.anchored, self.giant.is_some(), self.isle.is_some()]);
        if let Some((at, yaw, _)) = self.giant { p.v(at); p.a(yaw); }
        // Everybody aboard, the host first.
        let me = (self.who, self.pos, self.vel, self.yaw, self.pitch, self.tether, self.head);
        let row = |p: &mut Pen, me: (u8, Vec3, Vec3, f32, f32, Tether, Vec3), flags: [bool; 5], hands: [usize; 2], marks: [f32; 7], ammo: u8, chest: Option<Key>, warp: u8| {
            p.b(me.0); p.v(me.1); p.v(me.2); p.a(me.3); p.a(me.4);
            p.flags(&flags);
            p.b((hands[0] * 4 + hands[1]) as u8);
            for (v, most) in marks.into_iter().zip([1.0, 1.0, 100.0, 100.0, 100.0, 200.0, 1.0]) { p.u(v, most); }
            let (k, c) = match me.5 { Tether::Idle => (0, 0.0), Tether::Charging(c) => (1, c), Tether::Flying => (2, 0.0), Tether::Reeling => (3, 0.0) };
            p.b(k);
            if k == 1 { p.u(c, 1.0); } else if k > 1 { p.v(me.6); }
            p.b(ammo);
            let c = chest.unwrap_or((99, 0, 0));
            for v in [c.0, c.1, c.2] { p.h(v as i16 as u16); }
            p.b(warp);
        };
        p.b(1 + self.net.mates.len() as u8);
        row(&mut p, me, [self.swimming, self.grounded, self.ashore, self.helm, self.trading], [self.tool, self.arm], [self.swing, self.wind_up, 0.0, 0.0, 0.0, 0.0, 0.0], 0, None, 0);
        p.b(self.boat << 3 | self.seat);
        for m in &self.net.mates {
            let b = &m.body;
            row(&mut p, (b.who, b.pos, b.vel, b.yaw, b.pitch, b.tether, b.head), [b.swimming, b.grounded, b.ashore, b.helm, b.trading], [b.tool, b.arm], [b.swing, b.wind_up, b.vigor, b.water, b.food, b.breath, b.hurt], b.ammo, b.chest, m.warp);
            p.b(b.boat << 3 | b.seat);
        }
        let near: Vec<&Salvage> = self.salvage.iter().take(60).collect();
        p.b(near.len() as u8);
        for s in near { p.b(KINDS.iter().position(|k| *k == s.kind).unwrap_or(0) as u8 | (s.held as u8) << 3 | (s.stack.is_some() as u8) << 4 | s.by << 5); p.v(s.pos); p.u(s.rot.rem_euclid(std::f32::consts::TAU), 6.2832); }
        p.b(self.stacks.len().min(12) as u8);
        for s in self.stacks.iter().take(12) { p.c(s.pos.x); p.c(s.pos.y); p.a(s.rot); p.u(s.scale, 2.0); p.b(s.variant); }
        p.b(self.rays.len().min(4) as u8);
        for r in self.rays.iter().take(4) { p.v(r.pos); p.a(r.yaw); p.a(r.pitch); p.a(r.roll); p.b(STATES.iter().position(|s| *s == r.state).unwrap_or(0) as u8); p.u(r.flash, 1.0); p.flags(&[r.burn > 0.0, r.stun > 0.0]); }
        if let Some(i) = &self.isle {
            (p.h(i.cell.0 as i16 as u16), p.h(i.cell.1 as i16 as u16));
            let none = vec![];
            let gone = self.taken.get(&i.cell).map_or(&none, |t| &t.1);
            p.h(gone.len() as u16);
            for g in gone { p.h(*g); }
            p.b(i.beasts.len().min(40) as u8);
            for b in i.beasts.iter().take(40) {
                let (k, t) = mood(b.act);
                p.b(SPECIES.iter().position(|s| *s == b.kind).unwrap_or(0) as u8 | k << 4);
                p.v(vec3(b.pos.x, b.y, b.pos.y)); p.a(b.yaw); p.u(t, 5.0); p.u(b.pace, 12.0); p.u(b.flash, 1.0); p.flags(&[b.burn > 0.0, b.stun > 0.0]);
            }
        }
        p.b(self.shots_out.len().min(8) as u8);
        for s in self.shots_out.iter().take(8) { p.v(s.pos); p.v(s.vel); p.b(s.kind); }
        p.b(self.bolts.len().min(4) as u8);
        for b in self.bolts.iter().take(4) { p.v(b.from); p.v(b.to); p.u(b.t, 1.0); }
        p.b(self.kegs.len().min(4) as u8);
        for k in self.kegs.iter().take(4) { p.v(k.pos); p.u(k.left, FUSE); }
        self.pen_boats(&mut p);
        to64(&p.0)
    }
    /// What to publish now, as a JSON object of at most 4 kB. Call about ten times a second.
    pub fn outgoing(&mut self, since: f32) -> String {
        match self.net.role {
            Role::Solo => "{}".into(),
            Role::Guest => {
                self.net.frame += 1;
                let mut p = Pen::default();
                p.w(self.net.frame);
                for v in self.pos.to_array() { p.f(v); }
                p.v(self.vel);
                p.f(self.yaw);
                p.a(self.pitch);
                let i = self.net.held_input.clone();
                p.flags(&[self.swimming, self.grounded, self.ashore, i.action, i.jump, i.sprint]);
                for v in [self.tool, self.arm, self.piece, self.turn as usize, self.glaze as usize, self.fold as usize] { p.b(v as u8); }
                for t in self.net.taps { p.b(t); }
                p.u(i.mx + 1.0, 2.0);
                p.u(i.mz + 1.0, 2.0);
                p.b(self.net.warp);
                p.flags(&[self.free]);
                let acts: Vec<Value> = self.net.acts.iter().map(|(s, k, a)| json!([s, k, a[0], a[1], a[2], a[3], a[4]])).collect();
                json!({ "n": self.net.name, "l": self.net.look, "u": self.net.uid, "t": self.net.token, "p": to64(&p.0), "o": acts, "c": [self.net.said.0, self.net.said.1] }).to_string()
            }
            Role::Host => {
                self.net.wait -= since;
                let whole = self.net.round || self.net.blob.1.is_empty();
                if whole && (self.net.dirty || self.net.wait <= 0.0) {
                    (self.net.dirty, self.net.wait) = (false, 0.4);
                    let s = self.slow();
                    if s != self.net.blob.2 {
                        let packed = to64(&miniz_oxide::deflate::compress_to_vec(s.as_bytes(), 6));
                        self.net.blob = (self.net.blob.0 + 1, packed.as_bytes().chunks(CHUNK).map(|c| String::from_utf8_lossy(c).into_owned()).collect(), s);
                        (self.net.at, self.net.round) = (0, false);
                    }
                }
                let n = self.net.blob.1.len().max(1);
                let part = self.net.blob.1.get(self.net.at).cloned().unwrap_or_default();
                let at = self.net.at;
                self.net.at = (at + 1) % n;
                if self.net.at == 0 { self.net.round = true; }
                let now = self.clock;
                self.net.events.retain(|e| now - e.4 < 2.5);
                let mut room = 700usize;
                let ev: Vec<Value> = self.net.events.iter().take_while(|e| { let l = e.2.len() + e.3.len() + 20; let ok = room >= l; room = room.saturating_sub(l); ok }).map(|e| json!([e.0, e.1, e.2, e.3])).collect();
                let fast = self.fast();
                json!({ "h": 4, "n": self.net.name, "k": self.net.mates.len(), "f": fast, "s": [self.net.blob.0, at, n, part], "e": ev }).to_string()
            }
        }
    }
    /// A message from somebody. Nothing in it is trusted.
    pub fn hear(&mut self, peer: &str, message: &str) {
        if message.len() > 16384 { return; }
        let Ok(v) = serde_json::from_str::<Value>(message) else { return };
        match self.net.role { Role::Host => if v["h"].is_null() { self.hear_guest(peer, &v) }, Role::Guest => if v["h"] == 4 { self.hear_host(&v) } else if v["h"].is_u64() && !self.net.ready && self.net.frame % 90 == 9 { self.event("deny", "Your friend plays an older version") }, Role::Solo => {} }
    }
}
const ACTS: [Act; 20] = [Act::Craft, Act::Shift, Act::Send, Act::Stow, Act::Tidy, Act::Toss, Act::Use, Act::Shut, Act::Undo, Act::Anchor, Act::Eat, Act::Drink, Act::Trade, Act::Mark, Act::Turn, Act::Lift, Act::Road, Act::Base, Act::Name, Act::Ship];
const SPECIES: [Species; 9] = [Species::Crab, Species::Cinderback, Species::Hopper, Species::Stiltback, Species::Mirehorn, Species::Sailback, Species::Glowslug, Species::Sandmaw, Species::Needlejaw];

// ---- a guest --------------------------------------------------------------------
impl World {
    /// Moves this player, and carries everything else on between two messages.
    pub(super) fn step_guest(&mut self, dt: f32, input: &Input) {
        self.clock += dt;
        if !self.net.ready { return; }
        self.step_road(dt);
        self.time += dt / self.day_len();
        self.swing = (self.swing - dt * 2.6).max(0.0);
        self.hurt = (self.hurt - dt * 1.4).max(0.0);
        self.flash = (self.flash - dt * 2.8).max(0.0);
        // The raft, a little ahead of the last word from the host.
        let bow = spin(vec2(0.0, -1.0), self.net.course);
        self.net.place += bow * self.speed * dt;
        if self.clock - self.net.last < 0.4 { self.net.course += self.net.rate * dt; }
        let (old, was) = (self.place, self.course);
        let far = self.place.distance(self.net.place) > 25.0;
        let k = if far { 1.0 } else { 1.0 - (-dt * 5.0).exp() };
        self.place = self.place.lerp(self.net.place, k);
        self.course = wrap(self.course + wrap(self.net.course - self.course) * k);
        if far { self.drop_isle(); } else { self.slide(old, was); }
        self.pool = chart::around(self.seed, self.place, 1).into_iter().find(|s| s.what == Place::Gyre && s.at.distance(self.place) < SIGHT).map(|s| s.at).filter(|_| !self.fixed);
        self.giant_in = 1e9;
        self.step_world(0.0);
        if let Some(i) = &mut self.isle {
            for p in &mut i.props { p.shake = (p.shake - dt * 3.0).max(0.0); }
            i.props.retain(|p| p.hp > 0 || p.shake > 0.0 || p.kind == PropKind::Coffer);
            i.rot = self.course;
            i.pos = spin(i.at - self.place, -self.course);
        }
        let hands = Input { mx: 0.0, mz: 0.0, jump: false, sprint: false, ..input.clone() };
        if self.boat == 0 { self.step_player(dt, if self.helm { &hands } else { input }); }
        self.glide_boats(dt);
        self.ride(dt);
        self.gesture(dt, input);
        for (k, (now, was)) in [(input.action, self.prev.action), (input.interact, self.prev.interact)].into_iter().enumerate() { if now && !was { self.net.taps[k] = self.net.taps[k].wrapping_add(1); } }
        self.net.held_input = input.clone();
        self.prev = input.clone();
        // Creatures glide to where the host last saw them.
        let k = 1.0 - (-dt * 9.0).exp();
        for (r, a) in self.rays.iter_mut().zip(&self.net.aims[0]) { r.pos = r.pos.lerp(a.0, k); r.yaw += wrap(a.1 - r.yaw) * k; r.flash = (r.flash - dt * 3.0).max(0.0); }
        if let Some(i) = &mut self.isle {
            for (b, a) in i.beasts.iter_mut().zip(&self.net.aims[1]) {
                let was = b.pos;
                b.pos = b.pos.lerp(a.0.xz(), k);
                b.y += (a.0.y - b.y) * k;
                b.walk += b.stride(b.pos.distance(was));
                b.yaw += wrap(a.1 - b.yaw) * k;
                b.flash = (b.flash - dt * 3.0).max(0.0);
                if b.stun > 0.0 { b.stun -= dt; }
                b.act = match b.act { Mood::Ready(t) => Mood::Ready((t - dt).max(0.0)), Mood::Lunge(t) => Mood::Lunge((t - dt).max(0.0)), Mood::Rest(t) => Mood::Rest((t - dt).max(0.0)), a => a };
            }
        }
        for b in &mut self.bolts { b.t += dt * 2.2; }
        self.bolts.retain(|b| b.t < 1.0);
        for s in &mut self.shots_out { s.vel.y -= 5.0 * dt; s.pos += s.vel * dt; }
        for k in &mut self.kegs { k.left = (k.left - dt).max(0.0); }
        self.step_lifts(dt);
        self.step_chips(dt);
        for s in &mut self.salvage { if s.stack.is_none() && !s.held { s.rot += dt * 0.12; } }
        for m in &mut self.net.mates { m.body.swing = (m.body.swing - dt * 2.6).max(0.0); m.shown.aim(dt, &m.body); }
    }
    /// Shows this player's own hands moving at once. What it does to the world is for the host to say.
    fn gesture(&mut self, dt: f32, i: &Input) {
        let (salvage, isle, rays, shots, pack) = (std::mem::take(&mut self.salvage), self.isle.take(), std::mem::take(&mut self.rays), self.shots_out.len(), self.pack.clone());
        if self.tool != 2 { self.step_tool(dt, i); } else { self.wind_up = 0.0; if i.action && !self.prev.action { self.swing = 1.0; } }
        self.shots_out.truncate(shots);
        (self.salvage, self.isle, self.rays, self.pack) = (salvage, isle, rays, pack);
    }
    /// Boats that lie within sight and the ship that passes.
    fn pen_boats(&self, p: &mut Pen) {
        let near: Vec<&Boat> = self.boats.iter().filter(|b| b.berth.is_some() || b.at.distance(self.place) < 300.0).take(FLEET).collect();
        p.b(near.len() as u8);
        for b in near {
            p.b(b.id << 3 | b.hull as u8 | (b.berth.is_some() as u8) << 2);
            let (at, yaw) = b.berth.unwrap_or((b.at - self.place, b.yaw));
            p.c(at.x); p.c(at.y); p.a(yaw); p.c(b.y); p.c(b.v); p.u(b.rudder + 1.0, 2.0); p.u(b.fuel, TANK);
        }
        let Some(s) = self.passer.filter(|s| s.at.distance(self.place) < 300.0) else { p.b(0); return };
        p.b(1 + s.sort as u8);
        let at = s.at - self.place;
        p.c(at.x); p.c(at.y); p.a(s.yaw); p.c(s.y); p.b(s.calls); p.u(s.flash, 1.0); p.flags(&[s.left > 0.0, s.told]);
    }
    fn read_boats(&mut self, e: &mut Eye, place: Vec2) {
        let old = std::mem::take(&mut self.boats);
        for _ in 0..e.b().min(FLEET as u8) {
            let k = e.b();
            let (at, yaw, y, v, rudder, fuel) = (vec2(e.c(), e.c()), e.a(), e.c(), e.c(), e.u(2.0) - 1.0, e.u(TANK));
            let (id, tied) = (k >> 3, k >> 2 & 1 == 1);
            let mut b = Boat { id, hull: MAKES[(k & 3) as usize].hull, at: place + at, yaw, y, v, rudder, fuel, berth: tied.then_some((at, yaw)), goal: (place + at, yaw, y) };
            if tied { b.at = place + spin(at, self.course); b.yaw = wrap(yaw + self.course); }
            else if let Some(o) = old.iter().find(|o| o.id == id && o.at.distance(b.at) < 9.0) { (b.at, b.yaw, b.y) = (o.at, o.yaw, o.y); }
            self.boats.push(b);
        }
        let k = e.b();
        let old = self.passer.take();
        if (1..=3).contains(&k) && !e.1 {
            let (at, yaw, y, calls, flash, f) = (place + vec2(e.c(), e.c()), e.a(), e.c(), e.b(), e.u(1.0), e.flags());
            let sort = [Sort::Derelict, Sort::Pilgrims, Sort::Wreckers][k as usize - 1];
            let from = old.filter(|o| o.sort == sort && o.at.distance(at) < 20.0).map_or((at, yaw), |o| (o.at, o.yaw));
            self.passer = Some(Passer { sort, at: from.0, yaw: from.1, v: 0.0, y, calls, hp: 1.0, flash, left: if f[0] { 1.0 } else { 0.0 }, next: 9.0, told: f[1], goal: (at, yaw) });
        }
    }
    fn hear_host(&mut self, v: &Value) {
        self.net.heard = self.clock;
        self.hear_slow(&v["s"]);
        if !self.net.ready { return; }
        if let Some(b) = v["f"].as_str().and_then(from64) { self.hear_fast(&b); }
        for e in v["e"].as_array().into_iter().flatten().take(30) {
            let (seq, who) = (e[0].as_u64().unwrap_or(0) as u32, e[1].as_u64().unwrap_or(0) as u8);
            if seq <= self.net.seq { continue; }
            self.net.seq = seq;
            if who != ALL && who != self.who { continue; }
            let (kind, text) = (plain(e[2].as_str().unwrap_or(""), 16), e[3].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(200).collect());
            if kind == "dug" { self.dug_too(e[3].as_str().unwrap_or("")); continue; }
            if kind == "road" { self.road = Some(Road::seen()); }
            if kind == "arrive" || kind == "shut" { self.road = None; }
            if kind == "chip" || kind == "hit" { self.swing = self.swing.max(0.6); }
            self.events.push(Event { kind: kind.into(), text });
        }
    }
    fn hear_slow(&mut self, s: &Value) {
        let n = |k: usize| s[k].as_u64().unwrap_or(0) as usize;
        let (rev, at, all) = (n(0) as u32, n(1), n(2));
        if rev == 0 || rev == self.net.done || all == 0 || all > 200 || at >= all { return; }
        if self.net.parts.0 != rev || self.net.parts.1.len() != all { self.net.parts = (rev, vec![None; all]); }
        self.net.parts.1[at] = s[3].as_str().map(Into::into);
        if self.net.parts.1.iter().any(Option::is_none) { return; }
        let whole: String = self.net.parts.1.iter().flatten().map(String::as_str).collect();
        self.net.done = rev;
        let Some(v) = from64(&whole).and_then(|b| miniz_oxide::inflate::decompress_to_vec_with_limit(&b, 1 << 20).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return };
        let Ok(save) = serde_json::from_value::<Save>(v["save"].clone()) else { return };
        if !save.tiles.iter().any(|(k, t)| *k == (0, 0, 0) && t.item == Item::Heart) || save.heart > 3 { return; }
        // Who is aboard, and which of them this is.
        let mut old = std::mem::take(&mut self.net.mates);
        let mut settled = true;
        let mut found = false;
        for c in v["crew"].as_array().into_iter().flatten().take(MATES + 1) {
            let (who, token) = (c[0].as_u64().unwrap_or(0) as u8, c[1].as_u64().unwrap_or(0) as u32);
            let kit: Vec<u8> = serde_json::from_value(c[5].clone()).unwrap_or_default();
            let fit = |to: &mut [u8; KIT]| for (k, t) in kit.iter().enumerate().take(KIT) { to[k] = (*t).clamp(START[k], 3); };
            if token == self.net.token {
                found = true;
                self.who = who;
                settled = c[7].as_u64().unwrap_or(0) as u32 >= self.net.acted;
                self.net.acts.retain(|a| a.0 > c[7].as_u64().unwrap_or(0) as u32);
                fit(&mut self.kit);
                self.gear = c[6].as_u64().unwrap_or(0).min(4) as u8;
                if settled { if let Ok(b) = serde_json::from_value::<Bag>(c[4].clone()) { self.pack = b; self.pack.0.retain(|x| (x.0 as usize) < THINGS && x.1 >= 0); self.pack.0.truncate(64); } }
                continue;
            }
            let mut m = old.iter().position(|m| m.body.who == who).map(|k| old.remove(k)).unwrap_or_else(|| { let mut body = fresh_keeper(1); body.who = who; Mate { peer: String::new(), uid: String::new(), token, name: String::new(), look: String::new(), body, shown: Shown::default(), input: Input::default(), taps: [0; 2], owed: [0; 2], ack: 0, warp: 0, said: 0, frame: 0, heard: 0.0 } });
            (m.name, m.look) = (plain(c[2].as_str().unwrap_or(""), 16), plain(c[3].as_str().unwrap_or(""), 160));
            fit(&mut m.body.kit);
            self.net.mates.push(m);
        }
        if !found { self.net.mates.clear(); self.net.ready = false; return; }
        self.adopt(save, settled);
        self.open = serde_json::from_value(v["open"].clone()).unwrap_or_default();
        self.fixed = v["fixed"] == true;
        self.net.roads = serde_json::from_value(v["roads"].clone()).unwrap_or_default();
        self.net.ready = true;
    }
    fn adopt(&mut self, s: Save, settled: bool) {
        if self.seed != s.seed.max(1) { self.drop_isle(); }
        self.seed = s.seed.max(1);
        let mut tiles: BTreeMap<Key, Tile> = s.tiles.into_iter().filter(|(k, _)| k.2 < LAND).take(2000).collect();
        self.edges = s.edges.into_iter().filter(|(k, _)| k.2 < LAND).collect();
        self.glazes = s.glazes.into_iter().collect();
        self.loose = s.loose.into_iter().filter(|(l, p)| *l < 0 && p.iter().all(|x| x.is_finite())).collect();
        self.camps = s.camps.into_iter().map(|(c, k)| (c, k.sound())).collect();
        self.mined = s.mined.into_iter().collect();
        if let Some(t) = self.isle.as_ref().and_then(|i| self.mined.get(&i.cell)).cloned() { self.dug_too(&t); }
        self.camp = None;
        if let Some(c) = self.isle.as_ref().and_then(|i| self.camps.remove(&i.cell)) {
            self.camp = c.ground;
            self.loose.extend(c.loose);
            tiles.extend(c.tiles);
            self.edges.extend(c.edges);
            self.glazes.extend(c.glazes);
        }
        for (k, t) in &mut tiles { if t.item.slots() == 0 { t.bag = None; } if let Some(b) = &mut t.bag { b.0.retain(|x| (x.0 as usize) < THINGS); b.0.truncate(64); if !settled { if let Some(mine) = self.tiles.get(k).and_then(|m| m.bag.clone()) { *b = mine; } } } }
        self.tiles = tiles;
        self.settle();
        self.rev += 1;
        (self.heart, self.quest, self.repelled, self.patterns) = (s.heart, s.quest, s.repelled, s.patterns);
        (self.pearls, self.extras, self.mark, self.crowned) = (s.pearls, s.extras, s.mark, s.crowned);
        self.pages = s.pages;
        self.rules = s.rules;
        (self.woken, self.bases, self.home) = (s.woken.into_iter().collect(), s.bases.into_iter().collect(), s.home);
        self.stands = s.stands.into_iter().map(|(c, n, p)| ((c, n), p)).collect();
        self.lit = s.lit.into_iter().collect();
        self.known = s.known.into_iter().collect();
        self.taken = s.taken.into_iter().map(|(c, d, v)| (c, (d, v))).collect();
        if let Some(i) = &mut self.isle { i.found = self.known.get(&i.cell) == Some(&3); }
        self.yield_houses();
        self.yield_ring();
    }
    fn hear_fast(&mut self, b: &[u8]) {
        let mut e = Eye(b, false);
        let frame = e.w();
        if frame <= self.net.raft_frame { return; }
        let first = self.net.raft_frame == 0;
        self.net.raft_frame = frame;
        self.time = e.f();
        let place = vec2(e.f(), e.f());
        let course = e.f();
        let gap = self.clock - self.net.last;
        self.net.rate = if first || !(0.02..0.6).contains(&gap) { 0.0 } else { let r = (wrap(course - self.net.course) / gap).clamp(-1.5, 1.5) * 0.5; r + self.net.rate * 0.5 };
        (self.net.place, self.net.course, self.net.last) = (place, wrap(course), self.clock);
        if first { (self.place, self.course) = (place, wrap(course)); }
        (self.speed, self.rudder, self.sail) = (e.c(), e.c(), e.c());
        self.storm = e.u(1.0);
        self.flash = self.flash.max(e.u(1.0));
        self.flow = e.u(1.0);
        self.flow_land = e.u(1.0);
        let [anchored, giant, isle, ..] = e.flags();
        self.anchored = anchored;
        self.giant = giant.then(|| (e.v(), e.a(), 10.0));
        for _ in 0..e.b().min(8) {
            let who = e.b();
            let (pos, vel, yaw, pitch) = (e.v(), e.v(), e.a(), e.a());
            let [swims, grounded, ashore, helm, trading, ..] = e.flags();
            let hands = e.b();
            let m: [f32; 7] = [1.0, 1.0, 100.0, 100.0, 100.0, 200.0, 1.0].map(|most| e.u(most));
            let (tether, head) = match e.b() { 1 => (Tether::Charging(e.u(1.0)), Vec3::ZERO), 2 => (Tether::Flying, e.v()), 3 => (Tether::Reeling, e.v()), _ => (Tether::Idle, Vec3::ZERO) };
            let ammo = e.b();
            let c = [e.h() as i16 as i32, e.h() as i16 as i32, e.h() as i16 as i32];
            let warp = e.b();
            let ride = e.b();
            if e.1 { return; }
            if who == self.who {
                [self.vigor, self.water, self.food, self.breath] = [m[2], m[3], m[4], m[5]];
                self.hurt = self.hurt.max(m[6]);
                (self.helm, self.trading, self.ammo) = (helm, trading, ammo);
                (self.boat, self.seat) = (ride >> 3, ride & 7);
                self.chest = (c[0] != 99).then_some((c[0], c[1], c[2]));
                if warp != self.net.warp {
                    self.net.warp = warp;
                    (self.pos, self.vel, self.yaw, self.pitch) = (pos, Vec3::ZERO, yaw, pitch);
                    self.eye_y = pos.y + EYE;
                    (self.swimming, self.ashore, self.grounded) = (swims, ashore, grounded);
                }
                if tether == Tether::Reeling { if self.tether != Tether::Reeling { self.head = head; } else { self.head = self.head.lerp(head, 0.3); } self.tether = tether; }
                else if tether == Tether::Idle && self.tether == Tether::Reeling && self.head.distance(self.eye()) < 4.0 { self.tether = Tether::Idle; }
            } else if let Some(x) = self.net.mates.iter_mut().find(|x| x.body.who == who) {
                let b = &mut x.body;
                (b.pos, b.vel, b.yaw, b.pitch, b.swimming, b.grounded, b.ashore, b.helm) = (pos, vel, yaw, pitch, swims, grounded, ashore, helm);
                (b.tool, b.arm, b.tether, b.head) = ((hands / 4).min(4) as usize, (hands % 4).min(2) as usize, tether, head);
                (b.swing, b.wind_up) = (b.swing.max(m[0]), m[1]);
                (b.boat, b.seat) = (ride >> 3, ride & 7);
            }
        }
        // Drifting things keep their place where they already were, so they do not jump.
        let mut old = std::mem::take(&mut self.salvage);
        for _ in 0..e.b().min(80) {
            let f = e.b();
            let (pos, rot) = (e.v(), e.u(6.2832));
            let kind = KINDS[(f & 7) as usize % 6];
            let mut s = Salvage { kind, pos, rot, held: f >> 3 & 1 == 1, by: f >> 5, stack: (f >> 4 & 1 == 1).then_some(0) };
            if let Some(k) = old.iter().position(|o| o.kind == kind && o.pos.distance(pos) < 2.5) { let o = old.swap_remove(k); s.pos = o.pos.lerp(pos, 0.4); s.rot = o.rot; }
            self.salvage.push(s);
        }
        let old = std::mem::take(&mut self.stacks);
        for k in 0..e.b().min(20) as usize {
            let mut s = Stack { id: 0, pos: vec2(e.c(), e.c()), rot: e.a(), scale: e.u(2.0), variant: e.b() % 2 };
            if let Some(o) = old.get(k).filter(|o| o.pos.distance(s.pos) < 3.0) { s.pos = o.pos.lerp(s.pos, 0.4); }
            self.stacks.push(s);
        }
        let old = std::mem::take(&mut self.rays);
        self.net.aims[0].clear();
        for k in 0..e.b().min(4) as usize {
            let (pos, yaw, pitch, roll, state, flash, f) = (e.v(), e.a(), e.a(), e.a(), STATES[e.b() as usize % 5], e.u(1.0), e.flags());
            let from = old.get(k).filter(|o| o.pos.distance(pos) < 8.0).map_or((pos, yaw), |o| (o.pos, o.yaw));
            self.net.aims[0].push((pos, yaw));
            self.rays.push(Veilray { pos: from.0, yaw: from.1, pitch, roll, hp: 3.0, state, burn: f[0] as u8 as f32, stun: f[1] as u8 as f32, timer: 1.0, orbit: 1.0, target: None, flash });
        }
        if isle {
            let cell = (e.h() as i16 as i32, e.h() as i16 as i32);
            let gone: Vec<u16> = (0..e.h().min(2000)).map(|_| e.h()).collect();
            let day = self.time;
            let here = self.isle.as_mut().filter(|i| i.cell == cell);
            let mut all = vec![];
            for _ in 0..e.b().min(60) {
                let f = e.b();
                let (at, yaw, t, pace, flash, m) = (e.v(), e.a(), e.u(5.0), e.u(12.0), e.u(1.0), e.flags());
                let mut b = Beast::new(SPECIES[(f & 15) as usize % 9], at.xz(), at.y);
                (b.yaw, b.act, b.pace, b.flash, b.burn, b.stun) = (yaw, moody(f >> 4, t), pace, flash, m[0] as u8 as f32, m[1] as u8 as f32);
                all.push(b);
            }
            if e.1 { return; }
            if let Some(i) = here {
                // The last blow shakes a thing before it goes.
                for p in i.props.iter_mut().filter(|p| p.hp > 0 && gone.contains(&p.id)) { p.hp = 0; p.shake = 1.0; }
                self.net.aims[1] = all.iter().map(|b| (vec3(b.pos.x, b.y, b.pos.y), b.yaw)).collect();
                for (k, b) in all.iter_mut().enumerate() { if let Some(o) = i.beasts.get(k).filter(|o| o.kind == b.kind && o.pos.distance(b.pos) < 5.0) { (b.pos, b.y, b.yaw, b.walk, b.head, b.strike, b.seed) = (o.pos, o.y, o.yaw, o.walk, o.head, o.strike, o.seed); } }
                // One that was hurt and is no longer told of has died.
                let dead: Vec<Beast> = i.beasts.iter().filter(|o| (o.flash > 0.0 || o.burn > 0.0) && all.len() < i.beasts.len() && !all.iter().any(|b| b.kind == o.kind && b.pos.distance(o.pos) < 3.0)).cloned().collect();
                i.fallen.extend(dead.into_iter().map(|b| (b, 0.0)));
                i.beasts = all;
            }
            self.taken.insert(cell, (day, gone));
        }
        self.shots_out = (0..e.b().min(12)).map(|_| Shot { pos: e.v(), vel: e.v(), kind: e.b() % 3, left: 1.0 }).collect();
        self.bolts = (0..e.b().min(8)).map(|_| Bolt { from: e.v(), to: e.v(), t: e.u(1.0) }).collect();
        self.kegs = (0..e.b().min(8)).map(|_| Keg { pos: e.v(), left: e.u(FUSE), by: 0 }).collect();
        self.read_boats(&mut e, place);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    /// A host and its guests in one room, a message about every tenth of a second. `lose` drops one message in so many.
    pub struct Party { pub host: World, pub guests: Vec<World>, n: u32, lose: u32, longest: usize }
    impl Party {
        pub fn new(guests: usize) -> Party {
            let mut host = World::new(7);
            host.host("Ada", "");
            let mut p = Party { host, guests: (0..guests).map(|k| World::visit(&format!("Guest {k}"), "abc", &format!("id{k}"), 100 + k as u32)).collect(), n: 0, lose: 0, longest: 0 };
            p.run(1.5, &Input::default(), &[]);
            assert!(p.guests.iter().all(|g| g.joined().0), "everybody gets aboard");
            p
        }
        pub fn run(&mut self, secs: f32, host: &Input, guests: &[Input]) {
            for _ in 0..(secs / DT) as u32 {
                self.n += 1;
                self.host.step(DT, host);
                for (k, g) in self.guests.iter_mut().enumerate() { g.step(DT, guests.get(k).unwrap_or(&Input::default())); }
                if self.n % 6 != 0 { continue; }
                let lost = |n: u32, l: u32| l > 0 && (n / 6) % l == 0;
                for (k, g) in self.guests.iter_mut().enumerate() { let m = g.outgoing(0.1); self.longest = self.longest.max(m.len()); if !lost(self.n + k as u32 * 6, self.lose) { self.host.hear(&format!("p{k}"), &m); } }
                let m = self.host.outgoing(0.1);
                self.longest = self.longest.max(m.len());
                for (k, g) in self.guests.iter_mut().enumerate() { if !lost(self.n + 12 + k as u32 * 6, self.lose) { g.hear("h", &m); } }
            }
            assert!(self.longest < 4096, "a message of {} bytes", self.longest);
        }
        fn body(&self, k: usize) -> &Keeper { &self.host.net.mates.iter().find(|m| m.token == 100 + k as u32).unwrap().body }
    }
    fn still() -> Input { Input::default() }
    #[test]
    fn numbers_survive_the_trip() {
        for n in 0..70 { let b: Vec<u8> = (0..n).map(|k| (k * 37 + n) as u8).collect(); assert_eq!(from64(&to64(&b)).unwrap(), b); }
        assert_eq!(plain("  A\u{202e}b\n c\u{200b}  ", 16), "Ab c");
    }
    #[test]
    fn friends_see_each_other_and_the_same_sea() {
        let mut p = Party::new(3);
        p.guests[0].yaw = 1.0;
        p.run(1.2, &still(), &[Input { mz: 0.5, ..still() }]);
        p.run(0.6, &still(), &[]);
        let g = &p.guests[0];
        assert!(p.body(0).pos.distance(g.pos) < 0.2, "{} {}", p.body(0).pos, g.pos);
        let seen = p.guests[1].net.mates.iter().find(|m| m.name == "Guest 0").expect("others are listed");
        assert!(seen.shown.pos.distance(g.pos) < 0.3 && seen.look == "abc");
        assert_eq!(p.guests[2].net.mates.len(), 3);
        assert!(p.guests[1].net.mates.iter().any(|m| m.name == "Ada"));
        assert_eq!(g.tiles.len(), p.host.tiles.len());
        assert!((g.salvage.len() as i32 - p.host.salvage.len() as i32).abs() < 3);
        assert_eq!(g.isle.as_ref().map(|i| i.cell), p.host.isle.as_ref().map(|i| i.cell));
        assert!((g.time - p.host.time).abs() < 0.01);
    }
    #[test]
    fn a_guest_throws_builds_and_crafts() {
        let mut p = Party::new(2);
        p.lose = 4;
        // Salvage right ahead of the guest.
        p.guests[0].yaw = 0.0;
        p.guests[0].pitch = -0.12;
        let (me, before) = (p.guests[0].pos, p.body(0).pack.clone());
        for k in 0..12 { p.host.salvage.push(Salvage { kind: Kind::Copper, pos: vec3(me.x, 0.0, me.z - 7.0 - k as f32), rot: 0.0, held: false, by: 0, stack: None }); }
        p.run(0.5, &still(), &[Input { action: true, ..still() }]);
        p.run(5.0, &still(), &[]);
        assert!(p.body(0).pack.has(Thing::Copper) > before.has(Thing::Copper), "the tether brought copper to the guest");
        assert_eq!(p.guests[0].pack, p.body(0).pack);
        // Building, with one tap.
        let k = p.host.net.mates.iter().position(|m| m.token == 100).unwrap();
        p.host.net.mates[k].body.pack.0.extend((0..THINGS).map(|t| (t as u8, 20)));
        p.host.net.dirty = true;
        let decks = p.host.tiles.len();
        let g = &mut p.guests[0];
        (g.tool, g.piece, g.pitch) = (2, 0, -0.35);
        g.yaw = (-g.pos.x).atan2(-g.pos.z) + 3.1;
        p.run(0.6, &still(), &[]);
        assert!(p.guests[0].ghost().is_some_and(|g| g.ok), "{:?}", p.guests[0].ghost().map(|g| g.why));
        p.run(0.05, &still(), &[Input { action: true, ..still() }]);
        p.run(1.5, &still(), &[]);
        assert_eq!(p.host.tiles.len(), decks + 1);
        assert_eq!(p.guests[1].tiles.len(), decks + 1, "the other guest sees it too");
        // Crafting is asked for once and happens once.
        let n = (0..RECIPES.len()).find(|n| matches!(RECIPES[*n].out, Out::Things(Thing::Cord, _))).unwrap();
        let had = p.body(0).pack.has(Thing::Cord);
        p.guests[0].act(Act::Craft, [n as i32, 0, 0, 0, 0]);
        p.run(1.5, &still(), &[]);
        let Out::Things(_, made) = RECIPES[n].out else { unreachable!() };
        assert_eq!(p.body(0).pack.has(Thing::Cord), had + made);
        assert_eq!(p.guests[0].pack.has(Thing::Cord), had + made);
    }
    #[test]
    fn a_guest_builds_on_land_and_turns_what_stands_there() {
        let mut p = Party::new(2);
        let mut land = crate::world::camp::tests::settler(Biome::Highmeadow);
        // The same shore for everybody, with a fresh pack.
        land.host("Ada", "");
        let at = land.pos;
        p.host = land;
        p.guests = (0..2).map(|k| World::visit(&format!("Guest {k}"), "abc", &format!("id{k}"), 100 + k as u32)).collect();
        p.run(2.0, &still(), &[]);
        assert!(p.guests.iter().all(|g| g.joined().0));
        assert_eq!(p.guests[0].isle.as_ref().unwrap().biome, Biome::Highmeadow);
        let k = p.host.net.mates.iter().position(|m| m.token == 100).unwrap();
        p.host.net.mates[k].body.pack.0.extend((0..THINGS).map(|t| (t as u8, 20)));
        p.host.net.dirty = true;
        let g = &mut p.guests[0];
        (g.pos, g.ashore, g.grounded) = (at, true, true);
        (g.tool, g.piece, g.pitch, g.yaw) = (2, 0, -0.8, 0.0);
        p.run(0.6, &still(), &[]);
        let count = |w: &World| w.tiles.keys().filter(|k| k.2 >= LAND).count();
        p.run(0.05, &still(), &[Input { action: true, ..still() }]);
        p.run(1.5, &still(), &[]);
        assert_eq!((count(&p.host), count(&p.guests[0]), count(&p.guests[1])), (1, 1, 1));
        assert_eq!(p.host.camp, p.guests[1].camp);
        assert_eq!(p.host.isle.as_ref().unwrap().h, p.guests[1].isle.as_ref().unwrap().h, "the same ground");
        let k = *p.host.tiles.keys().find(|k| k.2 >= LAND).unwrap();
        p.host.tiles.get_mut(&k).unwrap().item = Item::Bed;
        p.host.net.dirty = true;
        p.run(1.5, &still(), &[]);
        assert!(p.guests[0].turnable().is_some());
        p.guests[0].act(Act::Turn, [0, 3, 0, 0, 0]);
        p.run(1.5, &still(), &[]);
        assert_eq!((p.host.tiles[&k].rot, p.guests[1].tiles[&k].rot), (rot_from(1), rot_from(1)));
    }
    #[test]
    fn rules_are_the_owners() {
        let mut p = Party::new(2);
        let calm = Rules { danger: 0, day: 0, needs: 0, gratis: true };
        p.host.set_rules(calm);
        p.run(3.0, &still(), &[]);
        assert_eq!(p.guests[0].rules, calm);
        p.guests[0].set_rules(Rules::default());
        assert_eq!(p.guests[0].rules, calm, "a guest cannot change them");
        // Nor does it feel hunger where the host does not.
        let food = p.guests[0].food;
        p.run(6.0, &still(), &[]);
        assert_eq!(p.guests[0].food, food);
    }
    #[test]
    fn friends_share_the_old_houses() {
        use crate::island::plans::Kind;
        let mut p = Party::new(2);
        // A real place on the chart with an old house on it that has a door on the ground.
        let mut land = [Biome::Highmeadow, Biome::Crescent, Biome::Redmesa].into_iter().map(crate::world::camp::tests::settler).find(|w| w.isle.as_ref().unwrap().houses.iter().any(|h| h.kind != Kind::Watchtower && h.chest.is_some())).expect("a house");
        land.host("Ada", "");
        p.host = land;
        p.guests = (0..2).map(|k| World::visit(&format!("Guest {k}"), "abc", &format!("id{k}"), 100 + k as u32)).collect();
        p.run(2.5, &still(), &[]);
        let homes = |w: &World| w.isle.as_ref().unwrap().houses.iter().map(|h| (h.id, h.kind, h.at, h.walls.len(), h.bits.len())).collect::<Vec<_>>();
        assert!(!homes(&p.host).is_empty());
        for g in &p.guests { assert_eq!(homes(g), homes(&p.host)); }
        // A guest stands before something in it, and uses it.
        let front = |w: &World, chest: bool| {
            let i = w.isle.as_ref().unwrap();
            let h = i.houses.iter().find(|h| h.kind != Kind::Watchtower && h.chest.is_some()).unwrap();
            let (d, t) = if chest { h.chest.unwrap() } else { h.desk };
            let (at, q) = (i.out(h.from(d.xz() + spin(vec2(0.0, 0.8), t))), i.out(h.from(d.xz())));
            (vec3(at.x, h.at.y + d.y - DECK_Y, at.y), (at.x - q.x).atan2(at.y - q.y))
        };
        let mut pearls = p.host.pearls;
        for chest in [false, true] {
            let (at, yaw) = front(&p.guests[0], chest);
            let g = &mut p.guests[0];
            (g.pos, g.vel, g.ashore, g.grounded, g.yaw, g.pitch, g.tool) = (at, Vec3::ZERO, true, true, yaw, -0.5, 0);
            p.run(1.0, &still(), &[]);
            assert_eq!(p.guests[0].prompt().map(|q| q.0).as_deref(), Some(if chest { "Open the chest" } else { "Read the book" }));
            for w in p.guests.iter_mut().chain([&mut p.host]) { w.events.clear(); }
            p.run(0.3, &still(), &[Input { interact: true, ..still() }]);
            p.run(2.5, &still(), &[]);
            let told = |w: &World, kind: &str| w.events.iter().filter(|e| e.kind == kind).count();
            if chest {
                assert_eq!((told(&p.guests[0], "treasure"), told(&p.guests[1], "treasure")), (1, 0), "{:?}", p.guests[0].events);
                assert!(p.guests[0].prompt().is_none_or(|q| q.0 != "Open the chest"), "it is empty now");
            } else {
                assert_eq!((told(&p.guests[0], "page"), told(&p.guests[1], "page"), told(&p.host, "page")), (1, 0, 0), "the one who reads sees the page");
                assert_eq!(p.host.pages.count_ones(), 2);
                for g in &p.guests { assert_eq!((g.pages, g.stands.len()), (p.host.pages, 1), "the journal is everybody's"); }
            }
            assert!(p.host.pearls > pearls && p.guests.iter().all(|g| g.pearls == p.host.pearls));
            pearls = p.host.pearls;
        }
    }
    #[test]
    fn a_tunnel_is_the_same_for_everybody() {
        for lose in [0, 3] {
            let mut p = Party::new(2);
            let mut land = crate::world::camp::tests::settler(Biome::Highmeadow);
            land.host("Ada", "");
            let at = land.pos;
            p.host = land;
            p.guests = (0..2).map(|k| World::visit(&format!("Guest {k}"), "abc", &format!("id{k}"), 100 + k as u32)).collect();
            p.run(2.0, &still(), &[]);
            let k = p.host.net.mates.iter().position(|m| m.token == 100).unwrap();
            p.host.net.mates[k].body.kit[PICK] = 2;
            p.host.net.dirty = true;
            p.run(1.0, &still(), &[]);
            assert_eq!(p.guests[0].kit[PICK], 2);
            p.lose = lose;
            let g = &mut p.guests[0];
            (g.pos, g.ashore, g.grounded) = (at, true, true);
            (g.tool, g.pitch, g.yaw) = (4, -0.45, 0.0);
            p.run(16.0, &still(), &[Input { action: true, mz: 0.35, ..still() }]);
            p.guests[0].pitch = 0.0;
            p.run(12.0, &still(), &[Input { action: true, mz: 0.35, ..still() }]);
            p.run(3.0, &still(), &[]);
            let set = |w: &World| { let mut v: Vec<u64> = w.isle.as_ref().unwrap().strokes().iter().map(|b| b.0).collect(); v.sort(); v };
            let n = set(&p.host).len();
            assert!(n > 20, "{n} strokes");
            for g in &p.guests { assert!(set(g) == set(&p.host), "lose {lose}: {} against {n}", set(g).len()); }
            assert!(p.guests[0].below() && p.guests[0].pack.has(Thing::Slate) > 2 && p.host.pack.has(Thing::Slate) == p.guests[1].pack.has(Thing::Slate).max(p.host.pack.has(Thing::Slate)));
            // Somebody who comes later finds it dug.
            p.guests[1] = World::visit("Cy", "abc", "id9", 900);
            p.run(6.0, &still(), &[]);
            assert!(set(&p.guests[1]) == set(&p.host), "{} against {n}", set(&p.guests[1]).len());
            // A keg is seen by all, and goes off once.
            let k = p.host.net.mates.iter().position(|m| m.token == 100).unwrap();
            p.host.net.mates[k].body.pack.0[15] = (Thing::Charge as u8, 1);
            p.host.net.dirty = true;
            p.run(2.0, &still(), &[]);
            p.guests[0].act(Act::Use, [0, 15, 0, 0, 0]);
            p.run(1.5, &still(), &[]);
            assert_eq!((p.host.kegs.len(), p.guests[0].kegs.len(), p.guests[1].kegs.len()), (1, 1, 1));
            p.run(5.0, &still(), &[]);
            assert!(p.host.kegs.is_empty() && p.guests[0].kegs.is_empty());
            for g in &p.guests { assert!(set(g).len() == n + 1 && set(g) == set(&p.host)); }
            assert!(p.guests[0].vigor < 75.0, "it hurts: {}", p.guests[0].vigor);
        }
    }
    #[test]
    fn a_guest_steers_and_everyone_moves() {
        let mut p = Party::new(1);
        p.host.isle = None;
        p.guests[0].pos = vec3(center(0, -1).x, 0.0, center(0, -1).y + 1.2);
        p.guests[0].yaw = 0.0;
        p.run(0.4, &still(), &[]);
        p.run(0.05, &still(), &[Input { interact: true, ..still() }]);
        p.run(0.6, &still(), &[]);
        assert!(p.guests[0].helm && p.body(0).helm, "at the wheel");
        let from = p.host.place;
        p.run(6.0, &still(), &[Input { mz: 1.0, mx: 0.3, ..still() }]);
        assert!(p.host.sail > 0.9 && p.host.place.distance(from) > 6.0, "{} {}", p.host.sail, p.host.place.distance(from));
        let g = &p.guests[0];
        assert!(g.place.distance(p.host.place) < 1.2 && wrap(g.course - p.host.course).abs() < 0.06, "{} {}", g.place.distance(p.host.place), wrap(g.course - p.host.course));
        // The host cannot take the wheel now.
        p.host.pos = p.guests[0].pos;
        p.host.yaw = 0.0;
        p.run(0.1, &Input { interact: true, ..still() }, &[Input { mz: 1.0, ..still() }]);
        assert!(!p.host.helm);
    }
    #[test]
    fn things_wait_for_a_friend_who_comes_back() {
        let mut p = Party::new(1);
        let k = 0;
        p.host.net.mates[k].body.pack = { let mut b = Bag::new(16); b.add(Thing::Ember as u8, 9); b };
        p.host.net.mates[k].body.kit[LANCE] = 2;
        p.host.gone("p0");
        assert!(p.host.net.mates.is_empty());
        let kept = p.host.save();
        let mut host = World::new(1);
        assert!(host.load(&kept));
        host.host("Ada", "");
        p.host = host;
        p.guests[0] = World::visit("Bo", "", "id0", 555);
        p.run(1.5, &still(), &[]);
        assert!(p.guests[0].joined().0);
        assert_eq!((p.guests[0].pack.has(Thing::Ember), p.guests[0].kit[LANCE]), (9, 2));
        p.host.close();
        assert!(p.host.save().contains("id0") && p.host.net.role == Role::Solo);
    }
    #[test]
    fn chat_and_news_reach_everyone_once() {
        let mut p = Party::new(2);
        for w in p.guests.iter_mut().chain([&mut p.host]) { w.events.clear(); }
        p.guests[0].say("hello\u{202e} there");
        p.host.say("hi");
        p.run(4.0, &still(), &[]);
        for w in p.guests.iter().chain([&p.host]) {
            for line in ["Guest 0: hello there", "Ada: hi"] { assert_eq!(w.events.iter().filter(|e| e.kind == "chat" && e.text == line).count(), 1, "{line}"); }
        }
    }
    #[test]
    fn hunters_and_rays_mind_guests_too() {
        let mut p = Party::new(1);
        p.guests[0].pos = vec3(7.0, SWIM_Y, 0.0);
        p.guests[0].swimming = true;
        p.run(0.3, &still(), &[]);
        assert!(p.body(0).swimming && p.host.swimmer(Vec2::ZERO).is_none_or(|s| s.0 == 1));
        let full = p.body(0).vigor;
        p.host.spawn_ray();
        p.host.rays[0].pos = vec3(9.0, -0.4, 3.0);
        p.run(7.0, &still(), &[]);
        assert!(p.body(0).vigor < full - 3.0, "bumped: {}", p.body(0).vigor);
        assert_eq!(p.host.vigor, 100.0);
        assert!((p.guests[0].vigor - p.body(0).vigor).abs() < 1.5);
    }
    #[test]
    fn nonsense_does_no_harm() {
        let mut p = Party::new(1);
        let good = p.guests[0].outgoing(0.1);
        for m in ["", "[]", "{}", "{\"p\":\"AAAA\",\"t\":9}", "{\"p\":\"!!\",\"t\":9}", "{\"h\":1,\"f\":\"AAAA\"}"] { p.host.hear("x", m); p.guests[0].hear("h", m); }
        let mut rng = Rng(99);
        let host = p.host.outgoing(0.1);
        for _ in 0..3000 {
            for (w, m) in [(&mut p.host, &good), (&mut p.guests[0], &host)] {
                let mut b: Vec<u8> = m.bytes().collect();
                for _ in 0..1 + rng.idx(5) { let k = rng.idx(b.len()); b[k] = b"ABCxyz019-_"[rng.idx(11)]; }
                w.hear("p0", &String::from_utf8_lossy(&b));
                w.step(DT, &still());
            }
        }
        assert!(p.host.pos.is_finite() && p.host.place.is_finite() && p.guests[0].pos.is_finite());
        assert!(World::new(1).load(&p.host.save()));
        // A fourth guest finds no room.
        let mut q = Party::new(3);
        let mut late = World::visit("Late", "", "id9", 900);
        q.host.hear("p9", &late.outgoing(0.1));
        assert_eq!(q.host.net.mates.len(), MATES);
        late.hear("h", &q.host.outgoing(0.1));
        assert!(!late.joined().0);
    }
    #[test]
    fn a_long_evening_together() {
        let mut p = Party::new(3);
        p.lose = 7;
        let mut rng = Rng(5);
        for k in 0..40 {
            let any = |rng: &mut Rng| Input { mx: rng.range(-1.0, 1.0), mz: rng.range(-1.0, 1.0), jump: rng.f() < 0.1, action: rng.f() < 0.5, interact: rng.f() < 0.4, sprint: rng.f() < 0.3 };
            let (a, b): (Input, Vec<Input>) = (any(&mut rng), (0..3).map(|_| any(&mut rng)).collect());
            for g in p.guests.iter_mut().chain([&mut p.host]) { g.yaw += rng.range(-1.5, 1.5); g.tool = rng.idx(3); g.piece = rng.idx(PIECES.len()); }
            if k == 20 { p.host.time = 1.74; }
            p.run(2.0, &a, &b);
        }
        p.run(2.0, &still(), &[]);
        for (k, g) in p.guests.iter().enumerate() {
            assert!(g.pos.distance(p.body(k).pos) < 1.0, "guest {k}: {} {}", g.pos, p.body(k).pos);
            assert_eq!(g.tiles.len(), p.host.tiles.len());
            assert_eq!(g.pack, p.body(k).pack);
        }
    }
}
