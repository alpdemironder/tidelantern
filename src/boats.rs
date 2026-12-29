//! Boats that players build and take out, and the ships they meet. Boats keep their place in the world, except those
//! tied to the raft, which keep their place beside it.
use super::*;
use std::f32::consts::{PI, TAU};

/// How far from the raft anybody rows, and how many boats one raft looks after.
pub const TETHER_SEA: f32 = 235.0;
pub const FLEET: usize = 5;
/// How near a slipway one must stand to give orders.
const AT_SLIP: f32 = 5.0;
/// Seconds that one ember, or one lump of coal, drives a launch.
pub const BURN: f32 = 45.0;
pub const TANK: f32 = 180.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Hull { Skiff, Cutter, Launch, Pod }
/// What there is to know about a kind of boat. Seats are in the boat's own frame: bow at -z, 0 is the water line.
pub struct Make { pub hull: Hull, pub name: &'static str, pub about: &'static str, pub cost: Cost, pub pace: f32, pub turn: f32, pub long: f32, pub beam: f32, pub draught: f32, pub seats: &'static [Vec3], pub stand: bool }
pub const MAKES: [Make; 4] = [
    Make { hull: Hull::Skiff, name: "Skiff", about: "Two oars and two seats. Goes anywhere there is a hand of water.", cost: some(&[(Thing::Bellwood, 6), (Thing::Copper, 4), (Thing::Cord, 2)]),
        pace: 4.2, turn: 1.15, long: 3.5, beam: 0.68, draught: 0.22, seats: &[vec3(0.0, 0.12, 0.30), vec3(0.0, 0.12, 1.20)], stand: false },
    Make { hull: Hull::Cutter, name: "Sail cutter", about: "Three aboard. Fast before the wind, slow against it, and it eats nothing.", cost: some(&[(Thing::Bellwood, 12), (Thing::Cloth, 6), (Thing::Cord, 4), (Thing::Plate, 2)]),
        pace: 8.6, turn: 0.80, long: 5.6, beam: 0.98, draught: 0.42, seats: &[vec3(0.0, 0.19, 1.72), vec3(-0.40, 0.19, 0.55), vec3(0.40, 0.19, 0.55)], stand: true },
    Make { hull: Hull::Launch, name: "Ember launch", about: "Four aboard. The fastest thing afloat while it has embers or coal to burn.", cost: some(&[(Thing::Bellwood, 8), (Thing::Plate, 6), (Thing::Iron, 4), (Thing::Ember, 6), (Thing::Cell, 1)]),
        pace: 9.8, turn: 1.0, long: 5.2, beam: 0.92, draught: 0.36, seats: &[vec3(0.0, 0.17, 0.55), vec3(0.0, 0.17, -0.62), vec3(-0.42, 0.17, 1.40), vec3(0.42, 0.17, 1.40)], stand: false },
    Make { hull: Hull::Pod, name: "Diving pod", about: "Two aboard, with air for as long as you like, down to where nothing else goes.", cost: some(&[(Thing::Plate, 8), (Thing::Pane, 4), (Thing::Bellsteel, 2), (Thing::Cell, 2)]),
        pace: 4.6, turn: 1.2, long: 2.9, beam: 0.98, draught: 0.85, seats: &[vec3(0.0, 0.12, 0.02), vec3(0.0, 0.12, 0.62)], stand: false },
];
impl Hull { pub fn make(self) -> &'static Make { &MAKES[self as usize] } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boat {
    pub id: u8, pub hull: Hull,
    /// In the world; `y` is how far the water line lies from the sea, below it for a pod that dives.
    pub at: Vec2, pub yaw: f32, pub y: f32, pub v: f32, pub rudder: f32,
    /// Seconds of fire left.
    pub fuel: f32,
    /// Tied to the raft: place and heading in the raft's frame.
    pub berth: Option<(Vec2, f32)>,
    /// Where the host last saw it.
    pub goal: (Vec2, f32, f32),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort { Derelict, Pilgrims, Wreckers }
/// Another ship. One is about at a time.
#[derive(Clone, Copy, Debug)]
pub struct Passer { pub sort: Sort, pub at: Vec2, pub yaw: f32, pub v: f32, pub y: f32, pub calls: u8, pub hp: f32, pub flash: f32,
    /// Seconds until it goes its way, and until it does what it does next.
    pub left: f32, pub next: f32, pub told: bool, pub goal: (Vec2, f32) }
/// Half the length of each kind of ship, and half its width.
pub fn ship_size(s: Sort) -> (f32, f32) { match s { Sort::Derelict => (5.6, 1.7), Sort::Pilgrims => (6.6, 2.1), Sort::Wreckers => (4.6, 1.3) } }
/// Calls it takes before one may knock, and the mark of a ship that has given what it had.
pub const CALLS: u8 = 3;
const DONE: u8 = 9;

fn wrap(a: f32) -> f32 { (a + PI).rem_euclid(TAU) - PI }
fn ahead(yaw: f32) -> Vec2 { spin(vec2(0.0, -1.0), yaw) }
/// How far a place is from the line down the middle of a hull.
fn off_keel(p: Vec2, at: Vec2, yaw: f32, half: f32) -> (f32, Vec2) { let d = ahead(yaw); let q = at + d * (p - at).dot(d).clamp(-half, half); (p.distance(q), q) }

impl World {
    pub fn riding(&self) -> Option<&Boat> { if self.boat == 0 { None } else { self.boats.iter().find(|b| b.id == self.boat) } }
    /// Where a boat lies in the raft's frame, and its heading there.
    pub fn lies(&self, b: &Boat) -> (Vec2, f32) { b.berth.unwrap_or_else(|| (self.from_world(b.at), wrap(b.yaw - self.course))) }
    /// Puts whoever acts in their seat.
    pub(super) fn sit(&mut self) {
        let Some(b) = self.riding().copied() else { if self.boat != 0 { self.boat = 0; } return };
        let make = b.hull.make();
        let s = make.seats[(self.seat as usize).min(make.seats.len() - 1)];
        let (at, yaw) = self.lies(&b);
        let p = at + spin(vec2(s.x, s.z), yaw);
        self.pos = vec3(p.x, b.y + s.y - DECK_Y, p.y);
        self.vel = Vec3::ZERO;
        self.eye_y = self.pos.y + if make.stand { EYE } else { EYE - 0.45 };
        (self.swimming, self.ashore, self.grounded, self.helm) = (false, false, false, false);
        self.sprint = 0.0;
    }
    /// What riding does to a body: air, and a figure that sits still.
    pub(super) fn ride(&mut self, dt: f32) {
        if self.boat == 0 { return; }
        self.step_breath(dt);
        let turn = wrap(self.yaw - self.faced) / dt.max(1e-3);
        self.faced = self.yaw;
        self.moves.step(dt, Vec3::ZERO, true, false, turn, self.pitch);
    }
    /// Everybody who sits in a boat: who, boat, seat.
    pub fn riders(&self) -> Vec<(u8, u8, u8)> {
        let me = std::iter::once((self.who, self.boat, self.seat));
        if self.net.role == Role::Guest { return me.chain(self.net.mates.iter().map(|m| (m.body.who, m.body.boat, m.body.seat))).filter(|r| r.1 != 0).collect(); }
        me.chain(self.net.folk.iter().filter(|f| f.who != self.who).map(|f| (f.who, f.boat, f.seat))).filter(|r| r.1 != 0).collect()
    }
    /// Lets the others know at once which seat is taken or free.
    fn note_seat(&mut self) { let (who, boat, seat) = (self.who, self.boat, self.seat); if let Some(f) = self.net.folk.iter_mut().find(|f| f.who == who) { (f.boat, f.seat) = (boat, seat); } }
    /// Where a hull may not go, and the way out: ground, piers, wrecks, the raft and other hulls.
    fn foul(&self, b: &Boat, at: Vec2, yaw: f32) -> Option<Vec2> {
        let m = b.hull.make();
        let d = ahead(yaw);
        let mut worst: Option<(f32, Vec2)> = None;
        let mut hit = |into: f32, way: Vec2| if into > 0.0 && worst.is_none_or(|w| into > w.0) { worst = Some((into, way)); };
        let deep = b.y < -3.0;
        for k in [-1.0f32, 0.0, 1.0] {
            let p = at + d * k * (m.long * 0.5 - m.beam * 0.8);
            if let Some(i) = self.isle.as_ref().filter(|i| i.at.distance(p) < i.half + 4.0) {
                let l = p - i.at;
                let g = |q: Vec2| i.local(q);
                let into = g(l) - (b.y - m.draught);
                if into > 0.0 {
                    let slope = vec2(g(l + Vec2::X * 0.8) - g(l - Vec2::X * 0.8), g(l + Vec2::Y * 0.8) - g(l - Vec2::Y * 0.8));
                    hit(into.min(1.0) * 0.4 + 0.02, -slope.normalize_or(l.normalize_or(Vec2::X) * -1.0));
                }
                if !deep { for c in &i.piers { hit(R + m.beam - c.distance(l), (l - *c).normalize_or(Vec2::X)); } }
                for q in i.props.iter().filter(|q| q.kind.rise() > 0.6 && q.pos.xz().distance_squared(l) < 160.0 && q.pos.y + q.kind.rise() * q.scale > b.y - m.draught && q.pos.y < b.y + 1.2) {
                    let feet = if q.kind == PropKind::Rib { let e = Vec2::from_angle(-q.rot) * 6.6 * q.scale; [e, -e] } else { [Vec2::ZERO; 2] };
                    for f in feet { let c = q.pos.xz() + f; hit(q.kind.radius().max(0.3) * q.scale + m.beam - c.distance(l), (l - c).normalize_or(Vec2::X)); }
                }
            }
            for s in &self.stacks { let c = self.to_world(s.pos); hit(3.5 * s.scale + m.beam - c.distance(p), (p - c).normalize_or(Vec2::X)); }
            if b.y > -2.4 {
                let q = self.from_world(p);
                if q.length() < self.extent() + 4.0 { for t in self.tiles.keys().filter(|t| t.2 == 0) { let c = center(t.0, t.1); let into = m.beam - hex_sdf(q, c); if into > 0.0 { hit(into, spin((q - c).normalize_or(Vec2::X), self.course)); } } }
            }
            if let Some(s) = self.passer.as_ref().filter(|_| !deep) { let (half, wide) = ship_size(s.sort); let (o, c) = off_keel(p, s.at, s.yaw, half - wide); hit(wide + m.beam - o, (p - c).normalize_or(Vec2::X)); }
            for o in self.boats.iter().filter(|o| o.id != b.id && (o.y - b.y).abs() < 1.8) {
                let (w, (a, y)) = (o.hull.make(), self.lies(o));
                let (l, c) = off_keel(p, self.to_world(a), wrap(y + self.course), w.long * 0.5 - w.beam);
                hit(w.beam + m.beam - l, (p - c).normalize_or(Vec2::X));
            }
        }
        worst.map(|(into, way)| way * into)
    }
    /// A free place alongside the raft for a boat, the nearest to a place on it.
    fn find_berth(&self, b: &Boat, near: Vec2) -> Option<(Vec2, f32)> {
        let m = b.hull.make();
        let mut all: Vec<(f32, Vec2, f32)> = self.tiles.keys().filter(|k| k.2 == 0).flat_map(|k| (0..6).map(move |s| (*k, s))).filter(|(k, s)| !self.tiles.contains_key(&(k.0 + DIRS[*s].0, k.1 + DIRS[*s].1, 0))).map(|(k, s)| {
            let d = dir_vec(s);
            let at = center(k.0, k.1) + d * (APO + m.beam + 0.16);
            let yaw = (-d.perp().x).atan2(-d.perp().y);
            (at.distance(near), at, if yaw.abs() > PI * 0.5 { wrap(yaw + PI) } else { yaw })
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().find(|(_, at, yaw)| self.foul(&Boat { y: 0.0, ..*b }, self.to_world(*at), wrap(yaw + self.course)).is_none()).map(|x| (x.1, x.2))
    }
    /// Deep enough water near a place on land.
    fn find_launch(&self, b: &Boat, near: Vec2) -> Option<(Vec2, f32)> {
        (1..34).flat_map(|r| (0..20).map(move |a| (r as f32 * 1.3, a as f32 * TAU / 20.0))).map(|(r, a)| (near + Vec2::from_angle(a) * r, (-a.cos()).atan2(-a.sin())))
            .find(|(p, yaw)| self.isle.as_ref().is_some_and(|i| i.local(i.to(*p)) < -b.hull.make().draught - 0.25) && self.foul(b, self.to_world(*p), wrap(yaw + self.course)).is_none())
    }

    // ---- the slipway -----------------------------------------------------------------
    /// The slipway at hand: where it stands, and whether that is on land.
    pub fn slipway(&self) -> Option<(Vec2, bool)> {
        if self.swimming || self.boat != 0 { return None; }
        self.tiles.iter().filter(|(k, t)| t.item == Item::Slipway && self.beside(k.2)).map(|(k, _)| (self.spot(k.0, k.1, k.2), k.2 >= LAND)).find(|s| s.0.distance(self.pos.xz()) < AT_SLIP)
    }
    /// Why a boat cannot be built now, or an empty string.
    pub fn cannot_launch(&self, n: usize) -> &'static str {
        if n >= MAKES.len() { "No such boat" } else if self.slipway().is_none() { "Stand by a slipway" } else if self.boats.len() >= FLEET { "Five boats are enough to look after" }
            else if !self.rules.gratis && !self.afford(&MAKES[n].cost) { "Not enough material" } else { "" }
    }
    /// Orders at a slipway: 0 builds the nth kind, 1 calls a boat back, 2 breaks one up for half of what went into it.
    pub(super) fn shipwright(&mut self, what: i32, n: i32) {
        let n = n.max(0) as usize;
        let slip = self.slipway();
        match what {
            0 => {
                let why = self.cannot_launch(n);
                if !why.is_empty() { self.event("deny", why); return; }
                let id = (1..=31u8).find(|k| self.boats.iter().all(|b| b.id != *k)).unwrap_or(1);
                let mut b = Boat { id, hull: MAKES[n].hull, at: self.place, yaw: self.course, y: 0.0, v: 0.0, rudder: 0.0, fuel: if MAKES[n].hull == Hull::Launch { BURN * 2.0 } else { 0.0 }, berth: None, goal: (Vec2::ZERO, 0.0, 0.0) };
                if !self.lay(&mut b, slip) { self.event("deny", "There is no room in the water here"); return; }
                if !self.rules.gratis { self.pay(&MAKES[n].cost); }
                self.boats.push(b);
                self.net.stir();
                self.event("launch", format!("{} afloat. Step up to it and climb in.", MAKES[n].name));
            }
            1 | 2 => {
                let Some(k) = self.boats.iter().position(|b| b.id as usize == n) else { return };
                if slip.is_none() { self.event("deny", "Stand by a slipway"); return; }
                if self.riders().iter().any(|r| r.1 as usize == n) { self.event("deny", "Somebody is in it"); return; }
                let mut b = self.boats.remove(k);
                if what == 2 {
                    if !self.rules.gratis { let half = b.hull.make().cost.map(|c| c / 2); self.give_all(&half); }
                    self.event("break", format!("{} broken up", b.hull.make().name));
                    return;
                }
                let was = b;
                (b.v, b.y, b.berth) = (0.0, 0.0, None);
                let ok = self.lay(&mut b, slip);
                self.boats.insert(k, if ok { b } else { was });
                if ok { self.event("launch", format!("{} is back", b.hull.make().name)); } else { self.event("deny", "There is no room in the water here"); }
            }
            _ => {}
        }
    }
    /// Lays a boat in the water by a slipway.
    fn lay(&self, b: &mut Boat, slip: Option<(Vec2, bool)>) -> bool {
        let (near, land) = slip.unwrap_or((self.pos.xz(), false));
        let spot = if land { self.find_launch(b, near) } else { self.find_berth(b, near) };
        let Some((at, yaw)) = spot else { return false };
        (b.at, b.yaw, b.berth) = (self.to_world(at), wrap(yaw + self.course), (!land).then_some((at, yaw)));
        true
    }

    // ---- getting in and out ------------------------------------------------------------
    /// The boat in reach with a free seat, and that seat.
    pub fn boat_at_hand(&self) -> Option<(u8, u8)> {
        if self.boat != 0 { return None; }
        let (me, f) = (self.pos.xz(), self.look().xz().normalize_or_zero());
        let taken = self.riders();
        self.boats.iter().filter_map(|b| {
            let m = b.hull.make();
            let (at, yaw) = self.lies(b);
            let (d, c) = off_keel(me, at, yaw, m.long * 0.5 - 0.3);
            let v = c - me;
            let up = self.pos.y + DECK_Y - b.y;
            if d - m.beam > 1.5 || !(-3.4..2.6).contains(&up) || (d > 1.1 && v.normalize_or_zero().dot(f) < 0.35) { return None; }
            let seat = (0..m.seats.len() as u8).find(|s| !taken.iter().any(|r| r.1 == b.id && r.2 == *s))?;
            Some((d, b.id, seat))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2))
    }
    /// How far off a boat that can be entered crosses the line of sight.
    pub(super) fn boat_in_view(&self) -> Option<f32> {
        let (id, _) = self.boat_at_hand()?;
        let b = self.boats.iter().find(|b| b.id == id)?;
        let (m, (at, yaw)) = (b.hull.make(), self.lies(b));
        let f = self.look().xz().normalize_or_zero();
        (0..16).map(|k| k as f32 * 0.2).find(|t| off_keel(self.pos.xz() + f * *t, at, yaw, m.long * 0.5).0 < m.beam)
    }
    pub(super) fn boat_prompt(&self) -> Option<(String, Cost, bool)> {
        if self.riding().is_some() { return Some(("Step out".into(), FREE, true)); }
        let (id, seat) = self.boat_at_hand()?;
        let h = self.boats.iter().find(|b| b.id == id)?.hull;
        Some((if seat > 0 { "Climb in".into() } else { match h { Hull::Skiff => "Take the oars", Hull::Cutter => "Take the tiller", Hull::Launch => "Take the wheel", Hull::Pod => "Climb into the pod" }.into() }, FREE, true))
    }
    /// Gets into the boat at hand, or out of the one sat in. Tells whether there was one.
    pub(super) fn step_in_or_out(&mut self) -> bool {
        if self.boat != 0 { self.step_out(); return true; }
        let Some((id, seat)) = self.boat_at_hand() else { return false };
        self.drop_tether();
        (self.boat, self.seat, self.chest, self.trading) = (id, seat, None, false);
        self.note_seat();
        if let Some(b) = self.boats.iter_mut().find(|b| b.id == id) { if let Some((at, yaw)) = b.berth.take() { (b.at, b.yaw) = (self.place + spin(at, self.course), wrap(yaw + self.course)); } }
        self.sit();
        self.net.stir();
        let say = if seat > 0 { "" } else { match self.riding().map(|b| b.hull) { Some(Hull::Pod) => "Look down and push on to dive, up to rise", Some(Hull::Cutter) => "Keep the wind behind you", _ => "" } };
        self.event("aboat", say);
        true
    }
    fn step_out(&mut self) {
        let Some(b) = self.riding().copied() else { self.boat = 0; return };
        let (at, yaw) = self.lies(&b);
        let m = b.hull.make();
        let f = self.look().xz().normalize_or_zero();
        self.boat = 0;
        self.note_seat();
        // Something to stand on within a stride: a deck, a pier or the shore.
        let mut best: Option<(f32, Vec3)> = None;
        if b.y > -1.2 {
            for k in 0..24 { for r in 1..7 {
                let d = Vec2::from_angle(k as f32 * TAU / 24.0);
                let (_, c) = off_keel(self.pos.xz() + d * 2.0, at, yaw, m.long * 0.5 - 0.4);
                let p = c + d * (m.beam + 0.2 + r as f32 * 0.42);
                let top = b.y - DECK_Y + 1.9;
                let land = Some(self.ground(p)).filter(|g| (-DECK_Y - 0.55..top).contains(g));
                let Some(y) = self.floor_at(p, top).map_or(land, |a| Some(land.map_or(a, |b| a.max(b)))) else { continue };
                if self.blocked(p, y).distance(p) > 0.04 || off_keel(p, at, yaw, m.long * 0.5).0 < m.beam { continue; }
                let score = r as f32 * 0.42 - 1.6 * d.dot(f);
                if best.is_none_or(|b| score < b.0) { best = Some((score, vec3(p.x, y, p.y))); }
            } }
        }
        let raft = best.is_some_and(|b| self.floor_in(false, b.1.xz(), b.1.y + 0.1).is_some_and(|f| f > b.1.y - 0.3));
        self.vel = Vec3::ZERO;
        match best {
            Some((_, p)) => { self.pos = p; (self.swimming, self.grounded, self.ashore) = (false, true, !raft); }
            None => {
                let side = spin(Vec2::X, yaw) * if spin(Vec2::X, yaw).dot(f) < 0.0 { -1.0 } else { 1.0 };
                let p = at + side * (m.beam + 0.7);
                self.pos = vec3(p.x, (b.y + SWIM_Y).max(self.ground(p)), p.y);
                (self.swimming, self.grounded, self.ashore) = (true, false, false);
                self.event("splash", "");
            }
        }
        self.eye_y = self.pos.y + EYE;
        // The boat is made fast if it lies by the raft.
        let empty = !self.riders().iter().any(|r| r.1 == b.id);
        let by_raft = self.tiles.keys().filter(|t| t.2 == 0).any(|t| hex_sdf(at, center(t.0, t.1)) < m.beam + 2.4);
        if let Some(x) = self.boats.iter_mut().find(|x| x.id == b.id) { x.v = 0.0; if empty && by_raft && x.y > -0.5 { x.berth = Some((at, yaw)); } }
        self.net.stir();
        self.event("ashoat", "");
    }

    // ---- every step ----------------------------------------------------------------------
    /// Moves all boats. A boat goes where the one in its first seat steers it.
    pub(super) fn step_boats(&mut self, dt: f32, input: &Input) {
        // Whoever sits nearest takes over an empty first seat.
        let r = self.riders();
        for b in &self.boats { if r.iter().any(|x| x.1 == b.id) && !r.iter().any(|x| x.1 == b.id && x.2 == 0) {
            let who = r.iter().filter(|x| x.1 == b.id).min_by_key(|x| x.2).unwrap().0;
            if who == self.who { self.seat = 0; } else if let Some(m) = self.net.mates.iter_mut().find(|m| m.body.who == who) { m.body.seat = 0; }
        } }
        let mut boats = std::mem::take(&mut self.boats);
        let mut fed = vec![];
        for n in 0..boats.len() {
            let mut b = boats[n];
            let m = b.hull.make();
            let crew: Vec<u8> = r.iter().filter(|x| x.1 == b.id).map(|x| x.0).collect();
            if let (Some((at, yaw)), true) = (b.berth, crew.is_empty()) {
                (b.at, b.yaw, b.v, b.rudder) = (self.to_world(at), wrap(yaw + self.course), 0.0, 0.0);
                b.y += (0.0 - b.y) * (1.0 - (-dt * 1.5).exp());
                // A deck was built where it lay.
                if self.tiles.keys().filter(|t| t.2 == 0).any(|t| hex_sdf(at, center(t.0, t.1)) < m.beam - 0.25) { self.boats = boats.iter().enumerate().filter(|x| x.0 != n).map(|x| *x.1).collect(); b.berth = self.find_berth(&b, at); self.boats.clear(); }
                boats[n] = b;
                continue;
            }
            b.berth = None;
            let hand = if self.boat == b.id && self.seat == 0 { Some((self.who, input.clone(), self.pitch)) } else { self.net.mates.iter().find(|m| m.body.boat == b.id && m.body.seat == 0).map(|m| (m.body.who, m.input.clone(), m.body.pitch)) };
            let (mut push, mut turn, mut rise) = (0.0f32, 0.0, 0.0);
            let mut pace = m.pace;
            if let Some((who, i, pitch)) = &hand {
                (push, turn) = (i.mz.clamp(-1.0, 1.0), i.mx.clamp(-1.0, 1.0));
                match b.hull {
                    Hull::Skiff => if i.sprint { pace *= 1.25; },
                    Hull::Cutter => pace *= 0.24 + 0.76 * if self.boon(Biome::Ring) { 1.0 } else { smooth(-0.9, 0.35, ahead(b.yaw).dot(WIND)) } * (1.0 + 0.2 * self.storm),
                    Hull::Launch => {
                        if b.fuel <= 0.0 && push.abs() > 0.05 { fed.push((n, *who)); }
                        if b.fuel > 0.0 { let hot = if i.sprint && push > 0.5 { pace *= 1.28; 2.0 } else { 1.0 }; b.fuel = (b.fuel - dt * push.abs() * hot).max(0.0); } else { pace = 1.3; }
                    }
                    Hull::Pod => rise = if i.jump { 2.0 } else if push > 0.1 && (*pitch).abs() > 0.14 { (pitch * 1.5).sin() * 2.6 * push } else { 0.0 },
                }
                if push < 0.0 { pace *= 0.4; }
            }
            let grip = if push.abs() > 0.05 { [1.3, 0.55, 0.8, 1.1][b.hull as usize] } else { [0.8, 0.35, 0.5, 1.4][b.hull as usize] };
            b.v += (push * pace - b.v) * (1.0 - (-dt * grip).exp());
            b.rudder += (turn - b.rudder) * (1.0 - (-dt * 4.0).exp());
            // Oars and screws turn a hull that lies still; a rudder needs way on.
            let way = (b.v.abs() / 2.5).min(1.0);
            let bite = if b.hull == Hull::Cutter { 0.22 + 0.78 * way } else { 0.55 + 0.45 * way };
            let was = b.yaw;
            let yaw = wrap(b.yaw - b.rudder * m.turn * bite * if b.v < -0.2 { -1.0 } else { 1.0 } * dt);
            self.boats = boats.iter().enumerate().filter(|x| x.0 != n).map(|x| *x.1).collect();
            if b.hull == Hull::Pod {
                let floor = self.isle.as_ref().filter(|i| i.at.distance(b.at) < i.half).map_or(DEEP + 1.0, |i| i.local(b.at - i.at)) + m.draught + 0.15;
                let y = if crew.is_empty() { b.y + (0.0 - b.y).clamp(-1.2 * dt, 1.2 * dt) } else { b.y + rise * dt };
                b.y = y.max(floor).min(0.0).max(b.y - 3.0 * dt);
            }
            let stuck = self.foul(&b, b.at, b.yaw).is_some();
            if stuck || self.foul(&b, b.at, yaw).is_none() { b.yaw = yaw; }
            let to = b.at + ahead(b.yaw) * b.v * dt;
            match self.foul(&b, to, b.yaw) {
                None => b.at = to,
                Some(out) => {
                    // Slides along whatever is in the way.
                    let way = out.normalize_or_zero();
                    let go = to - b.at;
                    if b.v.abs() > 3.5 && ahead(b.yaw).dot(way) * b.v.signum() < -0.6 { if hand.is_some() { self.event("bump", ""); } b.v *= 0.35; }
                    b.at += go - way * go.dot(way).min(0.0) + out.clamp_length_max(dt * 9.0);
                    b.v *= 1.0 - (dt * 1.6).min(0.5);
                }
            }
            // Nobody goes out of sight of the raft's lamp.
            let off = b.at - self.place;
            if off.length() > TETHER_SEA && !crew.is_empty() {
                b.at = self.place + off.normalize() * TETHER_SEA;
                b.v *= 0.9;
                if self.far_told <= 0.0 { self.far_told = 12.0; self.event("deny", "Any further and you would lose sight of the raft"); }
            }
            // The view turns with the hull.
            if self.boat == b.id { self.yaw += wrap(b.yaw - was); }
            // Scoops up what floats in its way.
            if b.y > -1.0 { if let Some((who, ..)) = hand {
                let at = self.from_world(b.at);
                let head = wrap(b.yaw - self.course);
                if let Some(k) = self.salvage.iter().position(|s| !s.held && s.stack.is_none() && off_keel(s.pos.xz(), at, head, m.long * 0.5).0 < m.beam + 0.75) {
                    let s = self.salvage.remove(k);
                    if who == self.who { self.collect(s.kind); } else { self.for_mate(who, |w| w.collect(s.kind)); }
                }
            } }
            boats[n] = b;
        }
        self.far_told -= dt;
        for (n, who) in fed {
            let feed = |w: &mut World| [Thing::Coal, Thing::Ember].into_iter().find(|t| w.pack.take(*t as u8, 1) == 1).is_some();
            let mut ok = false;
            if who == self.who { ok = feed(self); } else { self.for_mate(who, |w| ok = feed(w)); }
            if ok { boats[n].fuel = (boats[n].fuel + BURN).min(TANK); }
            else if self.cold_told <= 0.0 { self.cold_told = 10.0; self.event("deny", "The launch is cold. It burns embers or coal from your pack"); }
        }
        self.cold_told -= dt;
        self.boats = boats;
        self.sit();
        // The raft waits when nobody is left on it.
        if self.boat != 0 && self.deserted() && !self.anchored { self.moor(); }
        self.step_passer(dt);
    }

    // ---- other ships -----------------------------------------------------------------------
    /// The ship in front, how far its side is, if it wants something said to it.
    pub fn hail(&self) -> Option<f32> {
        let s = self.passer.as_ref().filter(|s| s.sort != Sort::Wreckers && s.calls < DONE && s.left > 0.0)?;
        let (half, wide) = ship_size(s.sort);
        let (d, c) = off_keel(self.pos.xz(), self.from_world(s.at), wrap(s.yaw - self.course), half - wide);
        let v = (c - self.pos.xz()).normalize_or_zero();
        let (d, seen) = (d - wide, v.dot(self.look().xz().normalize_or_zero()));
        (d < if s.sort == Sort::Pilgrims { 14.0 } else { 24.0 } && seen > 0.6 && self.pos.y > -3.0).then_some(d)
    }
    pub(super) fn ship_prompt(&self) -> Option<(String, Cost, bool)> {
        let d = self.hail()?;
        let s = self.passer.as_ref()?;
        Some((match s.sort {
            Sort::Pilgrims => "Trade with the pilgrims".into(),
            _ if d < 5.0 && s.calls >= CALLS => "Knock, and climb aboard".into(),
            _ if d < 5.0 => "Climb aboard".into(),
            _ if s.calls < CALLS => ["Call out to the ship", "Call again", "Call a third time"][s.calls as usize].into(),
            _ => "Nobody answers. Come alongside".into(),
        }, FREE, d < 5.0 || s.calls < CALLS || s.sort == Sort::Pilgrims))
    }
    pub(super) fn meet(&mut self) -> bool {
        let Some(d) = self.hail() else { return false };
        let Some(mut s) = self.passer else { return false };
        match s.sort {
            Sort::Pilgrims => {
                self.trading = true;
                self.event("trade", "");
                if s.calls == 0 { s.calls = 1; self.give(Thing::Stew, 1); let n = self.reveal(1); self.event("treasure", if n > 0 { "They sing while they hand down a hot bowl, and mark a place on your chart." } else { "They sing while they hand down a hot bowl." }); }
            }
            Sort::Derelict if d >= 5.0 => { if s.calls < CALLS { s.calls += 1; self.event("call", if s.calls == CALLS { "Something stirs aboard, and slips over the side. Now you may knock." } else { "" }); } }
            Sort::Derelict => {
                let kind = s.calls >= CALLS;
                let loot = if kind { some(&[(Thing::Plate, 3), (Thing::Cloth, 4), (Thing::Copper, 10), (Thing::Pane, 2), (Thing::Gem, 1), (Thing::Salve, 1)]) } else { some(&[(Thing::Cloth, 2), (Thing::Copper, 5), (Thing::Plate, 1)]) };
                self.give_all(&loot);
                let say = if kind { self.pearls += 1; self.reveal(1); "You knock, and the hatch swings open. Stores, a pearl, and a page of a chart." }
                    else if self.rules.danger > 0 { self.wound(14.0); self.hurt = 1.0; self.spawn_ray(); "Something was asleep in the hold! You get away with what you can carry." }
                    else { "Something bolts from the hold and spoils most of the stores." };
                self.event(if kind { "treasure" } else { "bite" }, say);
                s.calls = DONE;
                s.left = 14.0;
            }
            Sort::Wreckers => return false,
        }
        self.passer = Some(s);
        true
    }
    /// A blow or a dart lands on the wreckers.
    pub(super) fn hit_ship(&mut self, hit: f32) {
        let Some(s) = &mut self.passer else { return };
        s.hp -= hit;
        s.flash = 1.0;
        s.told = true;
        let (gone, at) = (s.hp <= 0.0, s.at);
        if !gone { self.event("hit", ""); return; }
        if let Some(s) = &mut self.passer { s.left = -1.0; }
        self.pearls += 1;
        let at = self.from_world(at);
        for k in 0..9 { let p = at + Vec2::from_angle(k as f32 * 2.4) * (1.5 + k as f32 * 0.5); self.salvage.push(Salvage { kind: [Kind::Copper, Kind::Glass, Kind::Capsule, Kind::Ember][k % 4], pos: vec3(p.x, 0.0, p.y), rot: k as f32, held: false, by: 0, stack: None }); }
        self.event("repel", "The wreckers throw their loot overboard and row for it. A pearl was in it.");
    }
    /// How far a stretch of flight passes from the wreckers' hull.
    pub(super) fn near_ship(&self, p: Vec3, reach: f32) -> bool {
        let Some(s) = self.passer.as_ref().filter(|s| s.sort == Sort::Wreckers && s.left > 0.0) else { return false };
        let (half, wide) = ship_size(s.sort);
        off_keel(p.xz(), self.from_world(s.at), wrap(s.yaw - self.course), half - wide).0 < wide + reach && (-1.5..3.5).contains(&(p.y + DECK_Y))
    }
    fn open_sea(&self, p: Vec2, room: f32) -> bool { chart::around(self.seed, p, 1).iter().all(|s| s.at.distance(p) > 62.0 + s.wide() + room) && self.isle.as_ref().is_none_or(|i| i.at.distance(p) > i.half + room) }
    /// Sends a ship across the raft's way.
    pub fn send_ship(&mut self, sort: Sort) -> bool {
        for _ in 0..10 {
            let a = self.rng.range(-1.3, 1.3);
            let at = self.place + spin(ahead(self.course), a) * self.rng.range(105.0, 150.0);
            if !self.open_sea(at, 26.0) { continue; }
            let yaw = self.rng.range(-PI, PI);
            self.passer = Some(Passer { sort, at, yaw, v: 0.0, y: 0.0, calls: 0, hp: 5.0, flash: 0.0, left: match sort { Sort::Derelict => 420.0, Sort::Pilgrims => 260.0, Sort::Wreckers => 230.0 }, next: 5.0, told: false, goal: (at, yaw) });
            self.event("sight", match sort { Sort::Derelict => "A hull adrift, and no light in it", Sort::Pilgrims => "A lamp on the water, and somebody singing near it", Sort::Wreckers => "A harbour lamp ahead" });
            return true;
        }
        false
    }
    fn step_passer(&mut self, dt: f32) {
        let Some(mut s) = self.passer else {
            self.passer_in -= dt;
            if self.passer_in <= 0.0 {
                let roll = self.rng.f();
                let sort = if self.night() > 0.5 && self.rules.danger > 0 && self.time > 1.0 && roll < 0.4 { Sort::Wreckers } else if roll < 0.7 { Sort::Derelict } else { Sort::Pilgrims };
                let sent = !self.fixed && self.quest >= 4 && self.giant.is_none() && self.send_ship(sort);
                self.passer_in = if sent { self.rng.range(420.0, 760.0) } else { 25.0 };
            }
            return;
        };
        s.left -= dt;
        s.flash = (s.flash - dt * 2.8).max(0.0);
        let raft = self.place;
        let off = s.at - raft;
        let far = off.length();
        let gone = s.left <= 0.0;
        // Where it wants to be, and how fast it goes there.
        let (mut to, mut pace) = (s.at + off.normalize_or(Vec2::X) * 40.0, 4.5);
        match s.sort {
            Sort::Derelict => {
                s.yaw = wrap(s.yaw + dt * 0.012);
                pace = 0.0;
                if s.calls == DONE { s.y -= dt * 0.28; }
                if gone { s.y -= dt * 0.35; }
            }
            Sort::Pilgrims => if !gone {
                // Comes alongside and keeps abreast.
                let side = spin(Vec2::X, self.course) * if spin(Vec2::X, self.course).dot(off) < 0.0 { -1.0 } else { 1.0 };
                to = raft + side * (self.extent() + 7.5) + self.bow() * 6.0;
                pace = (s.at.distance(to) * 0.22).clamp(0.0, 5.0) + self.speed.max(0.0) * smooth(40.0, 12.0, s.at.distance(to));
            },
            Sort::Wreckers => {
                if self.night() < 0.4 && !gone { s.left = 0.0; }
                let mut prey: Vec<(f32, Vec2, u8)> = self.riders().iter().filter_map(|r| Some((r.0, self.boats.iter().find(|b| b.id == r.1)?.at))).map(|(w, p)| (p.distance(s.at), p, w)).collect();
                prey.push((far - self.extent(), raft, u8::MAX));
                let near = prey.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                if !gone && !s.told && near.0 < 56.0 { s.told = true; s.left = s.left.max(100.0); self.event("bite", "Wreckers! That was no harbour. Drive them off with darts, or outrun them."); }
                if gone { pace = 8.0; }
                else if s.told {
                    let away = (s.at - near.1).normalize_or(Vec2::X);
                    let ring = if near.2 == u8::MAX { self.extent() + 17.0 } else { 15.0 };
                    to = near.1 + spin(away, 0.35) * ring;
                    pace = (s.at.distance(to) * 0.5).min(6.2);
                    s.next -= dt;
                    if s.next <= 0.0 && near.0 < 34.0 {
                        s.next = self.rng.range(4.6, 6.4);
                        let from = self.from_world(s.at).extend(1.6 - DECK_Y).xzy();
                        if near.2 == u8::MAX {
                            let f = from.xz();
                            let k = self.tiles.keys().filter(|k| k.2 == 0).min_by(|a, b| center(a.0, a.1).distance(f).total_cmp(&center(b.0, b.1).distance(f))).copied();
                            if let Some(k) = k { let c = center(k.0, k.1); self.bolts.push(Bolt { from, to: vec3(c.x, 0.1, c.y), t: 0.0 }); if let Some(t) = self.tiles.get_mut(&k).filter(|t| t.item != Item::Heart) { t.hp = (t.hp - 16.0).max(4.0); } }
                            self.event("bump", "");
                        } else {
                            let p = self.from_world(near.1);
                            self.bolts.push(Bolt { from, to: vec3(p.x, 0.6 - DECK_Y, p.y), t: 0.0 });
                            if near.2 == self.who { self.wound(6.0); self.hurt = self.hurt.max(0.5); } else { self.net.hits.push((near.2, 6.0)); }
                        }
                        self.event("crash", "");
                    }
                } else {
                    // The lamp walks up and down, as no harbour's does.
                    to = s.at + spin(off.normalize_or(Vec2::X), PI * 0.5) * if (self.clock * 0.11).sin() > 0.0 { 20.0 } else { -20.0 };
                    pace = 1.8;
                }
            }
        }
        if pace > 0.05 {
            let mut way = (to - s.at).normalize_or(ahead(s.yaw));
            // Keeps off the land and off the raft.
            if let Some(i) = self.isle.as_ref().filter(|i| i.at.distance(s.at) < i.half + 8.0) { way = (way * 0.3 + (s.at - i.at).normalize_or(Vec2::X)).normalize_or(way); }
            let clear = self.extent() + ship_size(s.sort).1 + 3.0;
            if far < clear { way = off.normalize_or(Vec2::X); }
            let want = (-way.x).atan2(-way.y);
            s.v += (pace - s.v) * (1.0 - (-dt * 0.8).exp());
            let slow = s.sort == Sort::Pilgrims && s.at.distance(to) < 7.0;
            let want = if slow { self.course } else { want };
            s.yaw = wrap(s.yaw + wrap(want - s.yaw).clamp(-0.7 * dt, 0.7 * dt));
            s.at += if slow { way * (s.at.distance(to) * 0.22).min(5.0) * dt + self.bow() * self.speed.max(0.0) * dt } else { way.lerp(ahead(s.yaw), 0.6) * s.v * dt };
        }
        // A drifting hull is nudged aside by the raft.
        let (half, wide) = ship_size(s.sort);
        let (d, c) = off_keel(raft, s.at, s.yaw, half - wide);
        let room = self.tiles.keys().filter(|k| k.2 == 0).map(|k| hex_sdf(self.from_world(c), center(k.0, k.1))).fold(99.0, f32::min);
        if room < wide + 0.3 && d > 0.01 { s.at += (c - raft).normalize_or(Vec2::X) * (wide + 0.3 - room).min(9.0 * dt); }
        self.passer = if far > 260.0 || gone && far > 150.0 || s.y < -7.0 { self.passer_in = self.passer_in.max(260.0); None } else { Some(s) };
    }
    /// Boats and ships as this player should see them until the host's next word.
    pub(super) fn glide_boats(&mut self, dt: f32) {
        let k = 1.0 - (-dt * 8.0).exp();
        let mut turned = 0.0;
        for b in &mut self.boats {
            if let Some((at, yaw)) = b.berth { (b.at, b.yaw) = (self.place + spin(at, self.course), wrap(yaw + self.course)); continue; }
            b.goal.0 += ahead(b.goal.1) * b.v * dt;
            b.at = b.at.lerp(b.goal.0, k);
            let d = wrap(b.goal.1 - b.yaw) * k;
            b.yaw = wrap(b.yaw + d);
            b.y += (b.goal.2 - b.y) * k;
            if b.id == self.boat { turned = d; }
        }
        self.yaw += turned;
        if let Some(s) = &mut self.passer { s.at = s.at.lerp(s.goal.0, k); s.yaw = wrap(s.yaw + wrap(s.goal.1 - s.yaw) * k); s.flash = (s.flash - dt * 2.8).max(0.0); }
        self.sit();
    }
}
impl World {
    /// A slipway on the raft, with the player before it.
    pub fn test_yard(&mut self) {
        self.tiles.insert((0, 1, 0), Tile::new(Item::Slipway));
        let p = self.spot(0, 1, 0);
        (self.pos, self.swimming, self.ashore, self.boat) = (vec3(p.x, 0.0, p.y - 1.1), false, false, 0);
        (self.yaw, self.pitch, self.eye_y) = (std::f32::consts::PI, -0.5, EYE);
    }
    pub fn test_boat(&mut self, n: usize, yaw: f32, pitch: f32, y: f32) -> bool {
        let m = &MAKES[n % 4];
        self.boats.clear();
        let at = self.place + vec2(0.0, 22.0);
        self.boats.push(Boat { id: 1, hull: m.hull, at, yaw: 0.6, y, v: m.pace * 0.7, rudder: 0.0, fuel: 120.0, berth: None, goal: (at, 0.6, y) });
        (self.boat, self.seat, self.tool, self.anchored) = (1, 0, 0, true);
        self.sit();
        (self.yaw, self.pitch) = (0.6 + yaw - self.course, pitch);
        true
    }
    pub fn test_ship(&mut self, n: usize, x: f32, z: f32, yaw: f32) {
        let at = self.to_world(vec2(x, z));
        self.passer = Some(Passer { sort: [Sort::Derelict, Sort::Pilgrims, Sort::Wreckers][n % 3], at, yaw, v: 0.0, y: 0.0, calls: 0, hp: 5.0, flash: 0.0, left: 200.0, next: 5.0, told: false, goal: (at, yaw) });
    }
}
/// A boat as it is saved: kind, place and heading, fire left, and whether it was tied up (then the place is in the raft's frame).
pub(super) type Laid = (Hull, [f32; 3], f32, bool);
impl Boat {
    pub(super) fn laid(&self) -> Laid { let (p, y) = self.berth.unwrap_or((self.at, self.yaw)); (self.hull, [p.x, p.y, y], self.fuel, self.berth.is_some()) }
    pub(super) fn from(n: usize, l: &Laid) -> Option<Boat> {
        let (hull, [x, z, yaw], fuel, tied) = *l;
        if ![x, z, yaw, fuel].iter().all(|v| v.is_finite()) { return None; }
        let at = vec2(x, z);
        Some(Boat { id: n as u8 + 1, hull, at, yaw, y: 0.0, v: 0.0, rudder: 0.0, fuel: fuel.clamp(0.0, TANK), berth: tied.then_some((at, yaw)), goal: (at, yaw, 0.0) })
    }
}
/// Whether the hands at the oars are pulling: 0 to 1 and back, by the way the boat makes.
pub fn stroke(b: &Boat, t: f32) -> f32 { (t * 3.4).sin() * (b.v.abs() / 2.0 + b.rudder.abs()).min(1.0) }

#[cfg(test)]
#[path = "boat_tests.rs"]
mod tests;
