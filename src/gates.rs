//! The toll road and the bases. A ring of stone takes a raft and everybody aboard from one shore to another;
//! a stone set in a camp makes it a home, which has a name and grows with what is built round it.
use super::*;
use std::f32::consts::{PI, TAU};

/// How near a ring one must stand to go along on foot.
const BESIDE: f32 = 7.0;
/// Seconds from the call until the road takes the raft.
pub const CALL: f32 = 2.4;
/// Number an old ring has among the props, and how far its feet stand from its middle.
pub const RING: u16 = 61_000;
pub const SPAN: f32 = 2.28;

/// Somebody has called the road.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Road { pub to: Cell, pub left: f32, by: u8, toll: i32, shell: bool }
impl Road { /// As a guest sees it: only the light, for the host does the rest.
    pub(super) fn seen() -> Road { Road { to: (0, 0), left: CALL, by: 0, toll: 0, shell: false } } }

/// A camp with a stone.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Base {
    pub name: String,
    /// 1 to 5: how far it has grown.
    pub level: u8,
    /// Day on which the last gift was taken.
    #[serde(default)]
    pub gift: i32,
}
/// What a base is at each level, what it takes to get there, and what that gives.
pub struct Rung { pub name: &'static str, pub reach: f32, pub perk: &'static str, pub decks: usize, pub kinds: usize, pub gate: bool, pub cost: Cost, pub pearls: i32 }
pub const RUNGS: [Rung; 5] = [
    Rung { name: "Camp", reach: 14.0, perk: "No animal hunts inside its ring. Black out on this island and you wake at the stone, with all you carried", decks: 0, kinds: 0, gate: false, cost: FREE, pearls: 0 },
    Rung { name: "Homestead", reach: 20.0, perk: "Inside its ring you heal three times as fast, and hunger and thirst rest", decks: 7, kinds: 4, gate: false, cost: some(&[(Thing::Slate, 10), (Thing::Bellwood, 10), (Thing::Copper, 6)]), pearls: 1 },
    Rung { name: "Hamlet", reach: 28.0, perk: "The toll road brings you here for nothing", decks: 14, kinds: 9, gate: true, cost: some(&[(Thing::Brick, 10), (Thing::Plate, 4), (Thing::Cloth, 4)]), pearls: 2 },
    Rung { name: "Village", reach: 38.0, perk: "A gift lies at the stone every morning", decks: 26, kinds: 15, gate: true, cost: some(&[(Thing::Bellwood, 20), (Thing::Iron, 8), (Thing::Pane, 6)]), pearls: 4 },
    Rung { name: "Haven", reach: 50.0, perk: "Gifts hold a pearl, crops grow twice as fast, and its light is seen from far out at sea", decks: 44, kinds: 22, gate: true, cost: some(&[(Thing::Bellsteel, 6), (Thing::Moonsilver, 4), (Thing::Gem, 4)]), pearls: 6 },
];
/// What a morning's gift is drawn from.
const GIFTS: [(Thing, i32); 12] = [(Thing::Copper, 8), (Thing::Glass, 5), (Thing::Bellwood, 6), (Thing::Slate, 6), (Thing::Ember, 3), (Thing::Cloth, 2), (Thing::Plate, 2), (Thing::Pane, 2), (Thing::Iron, 2), (Thing::Stew, 2), (Thing::Salve, 2), (Thing::Coal, 5)];

fn wrap(a: f32) -> f32 { (a + PI).rem_euclid(TAU) - PI }

impl Island {
    /// Stands an old ring of the toll road on level ground, where it can see water that floats a raft. The same seed always finds the same place.
    pub fn raise_ring(&mut self, seed: u32) {
        let mut rng = Rng(seed ^ 0x7011_0ad5 | 1);
        for _ in 0..4 { rng.next(); }
        let wide = self.half - 6.0;
        let mut best: Option<(f32, Vec3, f32)> = None;
        for turn in 0..2400 {
            // Small steep islands get a second look with less to ask for.
            if turn == 900 && best.is_some() { break; }
            let (rough, room) = if turn < 900 { (0.95, 0.0) } else { (1.9, 1.7) };
            let p = vec2(rng.range(-wide, wide), rng.range(-wide, wide));
            let h = self.land(p);
            if !(0.8..6.5).contains(&h) { continue; }
            if self.keep.iter().any(|(m, w)| m.distance(p) < w + 3.6 - room) || self.mouths.iter().any(|m| m.0.distance(p) < 8.0 - room) || self.houses.iter().any(|b| b.at.xz().distance(p) < b.reach + 4.2 - room) { continue; }
            let (mut lo, mut hi) = (h, h);
            for k in 0..12 { let g = self.land(p + Vec2::from_angle(k as f32 * TAU / 12.0) * 2.6); lo = lo.min(g); hi = hi.max(g); }
            if hi - lo > rough || lo < 0.35 { continue; }
            if self.dug.bites.iter().any(|b| b.span().1 > self.land(b.at().xz()) - 1.6 && b.at().xz().distance(p) < 3.4 + b.radius()) { continue; }
            let Some((t, d)) = self.shore_from(p, 34.0) else { continue };
            let crowd = self.props.iter().filter(|q| q.pos.xz().distance(p) < 3.6).map(|q| if q.id == 0 { 50.0 } else { q.kind.rise() * 0.4 + 0.1 }).sum::<f32>();
            let score = t * 0.22 + (hi - lo) * 3.0 + crowd + rng.f() * 1.5;
            if best.is_none_or(|b| score < b.0) { best = Some((score, vec3(p.x, (lo + hi) * 0.5, p.y), d.x.atan2(d.y))); }
        }
        let Some((_, at, rot)) = best else { return };
        self.props.retain(|q| q.id == 0 || q.pos.xz().distance(at.xz()) > 3.3 + q.kind.radius() * q.scale);
        self.props.push(Prop { id: RING, kind: PropKind::TideGate, pos: at, rot, scale: 1.0, hp: 1, shake: 0.0 });
        self.keep.push((at.xz(), 3.2));
    }
    /// The way from a place to the nearest water that floats a raft and stays deep for a good stretch, and how far it is.
    fn shore_from(&self, p: Vec2, far: f32) -> Option<(f32, Vec2)> {
        let h = self.land(p);
        (0..24).filter_map(|k| {
            let d = Vec2::from_angle(k as f32 * TAU / 24.0);
            let t = (1..).map(|n| n as f32 * 2.0).take_while(|t| *t <= far).find(|t| self.land(p + d * *t) < -1.2)?;
            let clear = (0..=14).all(|n| self.land(p + d * (t + n as f32 * 3.0)) < -0.9) && (1..=(t * 0.5) as i32).all(|n| self.land(p + d * n as f32 * 2.0) < h + 0.8);
            clear.then_some((t, d))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// The old ring, if one stands here.
    pub fn old_ring(&self) -> Option<&Prop> { self.props.iter().find(|p| p.kind == PropKind::TideGate) }
}

impl World {
    // ---- gates ---------------------------------------------------------------------
    /// Every gate that is awake: the place it stands on, and whether somebody built it.
    pub fn roads(&self) -> Vec<(Cell, bool)> {
        if self.net.role == Role::Guest { return self.net.roads.clone(); }
        let awake = |t: &Tile| t.item == Item::TideGate && t.grow >= 1.0;
        let mut v: Vec<(Cell, bool)> = self.camps.iter().filter(|(_, c)| c.tiles.iter().any(|(_, t)| awake(t))).map(|(c, _)| (*c, true)).collect();
        if let Some(i) = &self.isle { if self.tiles.iter().any(|(k, t)| k.2 >= LAND && awake(t)) { v.push((i.cell, true)); } }
        for c in &self.woken { if !v.iter().any(|x| x.0 == *c) { v.push((*c, false)); } }
        v
    }
    /// The ring on the island in sight to which the road leads: its foot and the way it faces, on the island's own grid. One that somebody built comes before the old one.
    pub fn ring(&self) -> Option<(Vec3, f32)> {
        let i = self.isle.as_ref()?;
        let mine = self.tiles.iter().find(|(k, t)| k.2 >= LAND && t.item == Item::TideGate && t.grow >= 1.0);
        mine.map(|(k, t)| (self.mid(k.0, k.1, k.2).extend(self.floor_y(k.2) + DECK_Y).xzy(), self.facing(k, t)))
            .or_else(|| i.old_ring().filter(|_| self.woken.contains(&i.cell)).map(|p| (p.pos, p.rot)))
    }
    /// A ring that is awake and close by.
    pub fn ring_at_hand(&self) -> bool {
        let (me, land) = (self.pos.xz(), self.on_land());
        self.tiles.iter().any(|(k, t)| (k.2 >= LAND) == land && t.item == Item::TideGate && t.grow >= 1.0 && self.spot(k.0, k.1, k.2).distance(me) < 4.0)
            || land && self.isle.as_ref().is_some_and(|i| self.woken.contains(&i.cell) && i.old_ring().is_some_and(|p| i.out(p.pos.xz()).distance(me) < 5.0))
    }
    /// Pearls it takes to go there.
    pub fn toll(&self, to: Cell) -> i32 { !(self.rules.gratis || self.bases.get(&to).is_some_and(|b| b.level >= 3) && self.has_stone(to)) as i32 }
    /// Somebody is neither aboard nor on foot close to a place.
    fn astray(&self, at: Vec2) -> bool {
        let lost = |p: Vec3, ashore: bool, swims: bool| swims || ashore && p.xz().distance(at) > BESIDE;
        lost(self.pos, self.ashore, self.swimming || self.boat != 0) || self.net.folk.iter().any(|f| f.who != self.who && lost(f.pos, f.ashore, f.swims || f.boat != 0))
    }
    /// Why the road cannot be called to a place, or an empty string.
    pub fn no_road(&self, to: Cell) -> &'static str {
        if self.road.is_some() { "The road is open already" }
            else if !self.ring_at_hand() { "Stand by a gate that is awake" }
            else if !self.roads().iter().any(|r| r.0 == to) { "That gate is asleep" }
            else if self.isle.as_ref().is_some_and(|i| i.cell == to) { "You are here" }
            else if self.pearls < self.toll(to) { "The toll is one pearl" }
            else { "" }
    }
    pub(super) fn call_road(&mut self, to: Cell) {
        let why = self.no_road(to);
        if !why.is_empty() { self.event("deny", why); return; }
        if self.astray(self.pos.xz()) { self.event("deny", "Everybody must be aboard, or by the gate"); return; }
        let toll = self.toll(to);
        self.pearls -= toll;
        self.road = Some(Road { to, left: CALL, by: self.who, toll, shell: false });
        self.event("road", "");
    }
    /// The homeward shell. Tells whether it was used up.
    pub(super) fn blow_shell(&mut self) -> bool {
        let Some(to) = self.home.filter(|c| self.has_stone(*c)) else { self.event("deny", "Set a base stone on an island first"); return false };
        let why = if self.road.is_some() { "The road is open already" } else if self.isle.as_ref().is_some_and(|i| i.cell == to) { "You are home already" }
            else if self.swimming { "The road leaves the swimmer. Stand on a deck first" } else if self.astray(self.pos.xz()) { "Everybody must be aboard, or beside you" } else { "" };
        if !why.is_empty() { self.event("deny", why); return false; }
        self.road = Some(Road { to, left: CALL, by: self.who, toll: 0, shell: true });
        self.event("road", "");
        true
    }
    /// Sets a pearl in the crown of a sleeping ring: one that was built, or the old one.
    pub(super) fn wake_ring(&mut self, k: Option<Key>) {
        let toll = !self.rules.gratis as i32;
        if self.pearls < toll { self.event("deny", "It wants a pearl in its crown"); return; }
        match (k, &self.isle) {
            (Some(k), _) => if let Some(t) = self.tiles.get_mut(&k) { t.grow = 1.0; },
            (None, Some(i)) => { self.woken.insert(i.cell); }
            _ => return,
        }
        self.pearls -= toll;
        self.rev += 1;
        let more = self.roads().len() + k.is_some_and(|k| k.2 < LAND) as usize > 1;
        self.event("wake", if more { "The ring hums, and another answers. The road is open." } else { "The ring hums, but nothing answers. Wake another." });
    }
    pub(super) fn ring_prompt(&self, awake: bool) -> (String, Cost, bool) {
        if awake { ("Take the toll road".into(), FREE, true) } else { ("Set a pearl in the gate to wake it".into(), FREE, self.pearls > 0 || self.rules.gratis) }
    }

    // ---- the journey -----------------------------------------------------------------
    /// Counts down to the moment the road takes the raft.
    pub(super) fn step_road(&mut self, dt: f32) {
        let Some(r) = &mut self.road else { return };
        r.left -= dt;
        if r.left > 0.0 || self.net.role == Role::Guest { if r.left < -1.0 { self.road = None; } return; }
        let r = *r;
        self.road = None;
        let folk: Vec<coop::Folk> = if self.net.folk.is_empty() { vec![coop::Folk { who: self.who, pos: self.pos, ashore: self.ashore, swims: self.swimming, helm: false, boat: self.boat, seat: self.seat }] } else { self.net.folk.clone() };
        let from = folk.iter().find(|f| f.who == r.by).map_or(Vec2::ZERO, |f| f.pos.xz());
        if folk.iter().any(|f| f.swims || f.boat != 0 || f.ashore && f.pos.xz().distance(from) > BESIDE + 1.5) {
            self.pearls += r.toll;
            if r.shell && !self.for_mate(r.by, |w| w.give(Thing::Homing, 1)) { self.give(Thing::Homing, 1); }
            self.event("shut", "Somebody stepped away. The road has closed.");
            return;
        }
        let afoot: Vec<u8> = folk.iter().filter(|f| f.ashore).map(|f| f.who).collect();
        self.travel(r.to, &afoot);
    }
    /// Moves the raft and all who are with it to the ring, or else the stone, on another island.
    pub(super) fn travel(&mut self, to: Cell, afoot: &[u8]) {
        let Some(site) = chart::site(self.seed, to) else { return };
        self.trips += 1;
        self.drop_tether();
        let mates: Vec<u8> = self.net.mates.iter().map(|m| m.body.who).collect();
        for m in &mates { self.for_mate(*m, |w| { w.drop_tether(); w.trading = false; if w.chest.is_some_and(|k| k.2 >= LAND) { w.chest = None; } }); }
        self.trading = false;
        self.salvage.clear();
        self.stacks.clear();
        self.rays.clear();
        self.shots_out.clear();
        self.bolts.clear();
        self.passer = None;
        (self.giant, self.pool, self.giant_in) = (None, None, self.giant_in.max(90.0));
        self.drop_isle();
        self.fixed = false;
        (self.place, self.course, self.speed, self.rudder, self.sail, self.anchored) = (site.at, 0.0, 0.0, 0.0, 0.0, true);
        self.make_isle(site);
        let stone = |w: &World| w.stone().map(|k| (w.mid(k.0, k.1, k.2).extend(w.floor_y(k.2) + DECK_Y).xzy(), w.tiles.get(&k).map_or(0.0, |t| w.facing(&k, t))));
        let (at, yaw) = self.ring().or_else(|| stone(self)).unwrap_or_else(|| { let p = self.isle.as_ref().map_or(Vec3::ZERO, |i| i.props[0].pos); (p, 0.0) });
        let (place, head) = self.mooring(at.xz()).unwrap_or_else(|| { let far = self.isle.as_ref().map_or(60.0, |i| i.half) + self.extent() + 6.0; (site.at + at.xz().normalize_or(Vec2::X) * far, 0.0) });
        (self.place, self.course) = (place, wrap(head));
        let (place, course) = (self.place, self.course);
        if let Some(i) = &mut self.isle { i.rot = course; i.pos = spin(i.at - place, -course); }
        for n in 0..14 { self.spawn_salvage(-46.0 + n as f32 * 4.0); }
        if let Some(i) = &self.isle { self.salvage.retain(|s| i.height(s.pos.xz()) < -0.8); }
        for (n, who) in afoot.iter().enumerate() {
            if *who == self.who { self.set_foot(at, yaw, n); } else { self.for_mate(*who, |w| w.set_foot(at, yaw, n)); }
        }
        self.near_told = true;
        self.rev += 1;
        self.net.stir();
        let name = self.bases.get(&to).filter(|_| self.has_stone(to)).map(|b| b.name.clone()).or_else(|| self.isle.as_ref().map(|i| i.name.clone())).unwrap_or_default();
        let old = self.known.get(&to).copied().unwrap_or(0);
        self.known.insert(to, old.max(2));
        self.event("arrive", name);
    }
    /// Where the raft can lie near a place on the island in sight: afloat all round, with open water beyond. A place in the world, and a heading.
    fn mooring(&self, spot: Vec2) -> Option<(Vec2, f32)> {
        let i = self.isle.as_ref()?;
        let mut best: Option<(f32, Vec2, f32)> = None;
        for k in 0..32 {
            let d = Vec2::from_angle(k as f32 * TAU / 32.0);
            let side = d.perp();
            let Some(mut t) = (2..80).map(|n| n as f32 * 1.5).find(|t| i.local(spot + d * *t) < -1.0) else { continue };
            'out: while t < best.map_or(130.0, |b| b.0) {
                let at = i.at + spot + d * t;
                // Bow out to sea if it can be, else along the shore.
                for (cost, a) in [(0.0, 0.0), (0.5, PI * 0.5), (0.5, -PI * 0.5), (1.0, PI)] {
                    let head = wrap((-d.x).atan2(-d.y) + a);
                    let afloat = [d * 0.9, d * 2.2, d * 0.9 + side * 1.2, d * 0.9 - side * 1.2].iter().all(|o| self.grounding(at + *o, head).0 <= 0.0);
                    if !afloat || !(1..=20).all(|n| i.local(spot + d * (t + n as f32 * 3.0)) < -0.8) { continue; }
                    if best.is_none_or(|b| t + cost < b.0) { best = Some((t + cost, at + d * 0.9, head)); }
                    break 'out;
                }
                t += 1.5;
            }
        }
        best.map(|b| (b.1, b.2))
    }
    /// Puts whoever acts on their feet before a place on the island in sight, looking away from it. `n` counts those who came along.
    fn set_foot(&mut self, at: Vec3, yaw: f32, n: usize) {
        let Some(i) = &self.isle else { return };
        let beside = [0.0, 1.0, -1.0, 2.0][n % 4] * 0.95;
        let floor = at.y - DECK_Y;
        let spots = [yaw_out(yaw), -yaw_out(yaw)].map(|o| {
            let p = i.out(at.xz() + o * 1.9 + yaw_side(yaw) * beside);
            let y = self.floor_at(p, floor + 0.7).unwrap_or(-99.0).max(self.foot(p, floor + 0.7));
            (p, y, spin(o, -i.rot), (y - floor).abs() + if y < -DECK_Y { 9.0 } else { 0.0 })
        });
        let (p, y, o, _) = if spots[1].3 < spots[0].3 - 0.25 { spots[1] } else { spots[0] };
        self.pos = vec3(p.x, y, p.y);
        self.vel = Vec3::ZERO;
        (self.yaw, self.pitch, self.eye_y) = ((-o.x).atan2(-o.y), -0.05, y + EYE);
        (self.swimming, self.grounded, self.ashore, self.helm) = (false, true, true, false);
    }
    /// An old ring gives way where somebody has built or dug since.
    pub(super) fn yield_ring(&mut self) {
        let Some((at, i)) = self.isle.as_ref().and_then(|i| Some((i.old_ring()?.pos.xz(), i))) else { return };
        if self.woken.contains(&i.cell) { return; }
        let near = |p: Vec2, w: f32| p.distance(at) < 3.0 + w;
        let camp = self.camps.get(&i.cell).is_some_and(|c| c.tiles.iter().any(|(k, _)| c.loose.iter().find(|l| l.0 == k.2).map_or_else(|| near(center(k.0, k.1), R), |l| near(vec2(l.1[0], l.1[2]), 0.3))));
        let built = self.tiles.keys().filter(|k| k.2 >= LAND).any(|k| near(self.mid(k.0, k.1, k.2), if is_loose(k.2) { 0.3 } else { R }));
        // Strokes that came with the island were there first.
        let dug = i.strokes().iter().any(|b| b.at().xz().distance(at) < 2.0 + b.radius() && b.span().1 > i.land(at) - 1.0);
        if camp || built || dug {
            let i = self.isle.as_mut().unwrap();
            i.props.retain(|p| p.kind != PropKind::TideGate);
            i.keep.retain(|k| k.0 != at);
        }
    }

    // ---- bases -------------------------------------------------------------------------
    /// The base stone in the camp in sight.
    pub fn stone(&self) -> Option<Key> { self.tiles.iter().find(|(k, t)| k.2 >= LAND && t.item == Item::BaseStone).map(|(k, _)| *k) }
    /// A base stone stands in the camp on this island.
    pub fn has_stone(&self, c: Cell) -> bool {
        if self.net.role == Role::Guest { return self.bases.contains_key(&c); }
        if self.isle.as_ref().is_some_and(|i| i.cell == c) { self.stone().is_some() } else { self.camps.get(&c).is_some_and(|c| c.tiles.iter().any(|(_, t)| t.item == Item::BaseStone)) }
    }
    /// The base on the island in sight: its stone, its cell, and what is known of it.
    pub fn base(&self) -> Option<(Key, Cell, &Base)> { let c = self.isle.as_ref()?.cell; let k = self.stone()?; Some((k, c, self.bases.get(&c)?)) }
    fn rung(b: &Base) -> &'static Rung { &RUNGS[(b.level.max(1) as usize - 1).min(RUNGS.len() - 1)] }
    /// Middle of the ring of the base in sight, on the island's grid, how wide it is, and its level.
    pub fn hearth_ring(&self) -> Option<(Vec2, f32, u8)> { let (k, _, b) = self.base()?; Some((self.mid(k.0, k.1, k.2), Self::rung(b).reach, b.level)) }
    /// Whoever acts is ashore, inside the ring of a base of at least this level.
    pub(super) fn homely(&self, level: u8) -> bool {
        (self.ashore || self.on_land()) && self.hearth_ring().is_some_and(|(c, r, l)| l >= level && self.isle.as_ref().is_some_and(|i| i.to(self.pos.xz()).distance(c) < r))
    }
    /// A new stone gets a name, and the first one is the main base.
    pub(super) fn mind_stone(&mut self) {
        if self.net.role == Role::Guest || self.stone().is_none() { return; }
        let Some((cell, name)) = self.isle.as_ref().map(|i| (i.cell, i.name.clone())) else { return };
        if !self.bases.contains_key(&cell) {
            self.bases.insert(cell, Base { name: name.clone(), level: 1, gift: self.time as i32 });
            let first = self.home.is_none();
            if first { self.home = Some(cell); }
            self.event("win", if first { format!("{name} is your main base now. Use its stone to make it grow.") } else { format!("{name} is a base now. Use its stone to make it grow.") });
            self.net.stir();
        }
    }
    /// Decks, and kinds of furnishings, in the camp in sight.
    pub fn comforts(&self) -> (usize, usize) {
        let land = || self.tiles.iter().filter(|(k, _)| k.2 >= LAND);
        let kinds: BTreeSet<usize> = land().map(|(_, t)| t.item as usize).filter(|i| ![Item::None as usize, Item::BaseStone as usize, Item::TideGate as usize, Item::Ramp as usize].contains(i)).collect();
        (land().filter(|(k, _)| !is_loose(k.2)).count(), kinds.len())
    }
    fn by_stone(&self) -> bool { self.base().is_some_and(|(k, ..)| self.on_land() && self.spot(k.0, k.1, k.2).distance(self.pos.xz()) < 5.0) }
    /// Why the base in sight cannot grow now, or an empty string.
    pub fn cannot_raise(&self) -> &'static str {
        let Some((_, _, b)) = self.base() else { return "Stand by a base stone" };
        let Some(r) = RUNGS.get(b.level as usize) else { return "It has grown as far as it can" };
        let (decks, kinds) = self.comforts();
        if decks < r.decks { "It needs more decks" }
            else if kinds < r.kinds { "Furnish it with more kinds of things" }
            else if r.gate && self.ring().is_none() { "It needs a gate that is awake on this island" }
            else if !self.rules.gratis && !self.afford(&r.cost) { "Not enough material" }
            else if !self.rules.gratis && self.pearls < r.pearls { "Not enough pearls" }
            else { "" }
    }
    pub fn gift_ready(&self) -> bool { self.base().is_some_and(|(_, _, b)| b.level >= 4 && self.time as i32 > b.gift) }
    /// What is asked of a stone: 0 let the base grow, 1 make it the main one, 2 take the morning's gift.
    pub(super) fn tend_base(&mut self, what: i32) {
        if !self.by_stone() { self.event("deny", "Stand by the base stone"); return; }
        let (_, cell, b) = self.base().unwrap();
        let (level, name) = (b.level, b.name.clone());
        match what {
            0 => {
                let why = self.cannot_raise();
                if !why.is_empty() { self.event("deny", why); return; }
                let r = &RUNGS[level as usize];
                if !self.rules.gratis { self.pay(&r.cost); self.pearls -= r.pearls; }
                let b = self.bases.get_mut(&cell).unwrap();
                b.level += 1;
                if b.level == 4 { b.gift = self.time as i32 - 1; }
                self.rev += 1;
                self.event("win", format!("{name} is a {} now. {}", r.name.to_lowercase(), r.perk));
            }
            1 => { self.home = Some(cell); self.event("heart", format!("{name} is your main base now")); }
            _ => {
                if !self.gift_ready() { self.event("deny", "The next gift comes with the morning"); return; }
                self.bases.get_mut(&cell).unwrap().gift = self.time as i32;
                let mut said = String::new();
                let mut from: Vec<(Thing, i32)> = GIFTS.to_vec();
                for _ in 0..3 { let (t, n) = from.swap_remove(self.rng.idx(from.len())); self.give(t, n); said += &format!("  +{n} {}", ABOUT[t as usize].0); }
                if level >= 5 { self.pearls += 1; said += "  +1 pearl"; }
                self.event("treasure", said.trim_start());
            }
        }
    }
    /// Names the base in sight. The letters come packed into five numbers.
    pub(super) fn name_base(&mut self, a: [i32; 5]) {
        let bytes: Vec<u8> = a.iter().flat_map(|n| n.to_le_bytes()).take_while(|b| *b != 0).collect();
        let name = coop::plain(&String::from_utf8_lossy(&bytes), 20);
        if name.is_empty() || !self.by_stone() { return; }
        let cell = self.base().unwrap().1;
        self.bases.get_mut(&cell).unwrap().name = name;
        self.event("turn", "");
    }
    /// Test hook: puts a stone and a waking gate on free decks of the camp in sight, and looks at the stone.
    pub fn test_base(&mut self, level: u8) -> bool {
        let free: Vec<Key> = self.tiles.iter().filter(|(k, t)| k.2 >= LAND && !is_loose(k.2) && t.item == Item::None && !t.canopy && !self.tiles.contains_key(&(k.0, k.1, k.2 + 1))).map(|(k, _)| *k).collect();
        let mut free = free;
        if free.len() < 2 { // Lay two decks beside the camp.
            let old: Vec<Key> = self.tiles.keys().filter(|k| k.2 >= LAND && !is_loose(k.2)).copied().collect();
            for (k, d) in old.iter().flat_map(|k| DIRS.map(|d| (*k, d))) { let n = (k.0 + d.0, k.1 + d.1, k.2); if free.len() < 2 && !self.tiles.contains_key(&n) && free.iter().all(|f| self.mid(f.0, f.1, f.2).distance(self.mid(n.0, n.1, n.2)) > 3.0) { self.tiles.insert(n, Tile::new(Item::None)); free.push(n); } }
        }
        let Some(a) = free.first().copied() else { return false };
        let Some(b) = free.iter().copied().find(|k| self.mid(k.0, k.1, k.2).distance(self.mid(a.0, a.1, a.2)) > 3.0) else { return false };
        self.tiles.get_mut(&a).unwrap().item = Item::BaseStone;
        let t = self.tiles.get_mut(&b).unwrap();
        (t.item, t.grow) = (Item::TideGate, 1.0);
        self.mind_stone();
        let c = self.isle.as_ref().unwrap().cell;
        if let Some(b) = self.bases.get_mut(&c) { b.level = level; }
        let (s, g) = (self.spot(a.0, a.1, a.2), self.spot(b.0, b.1, b.2));
        let p = s + (s - g).normalize() * 1.9;
        self.ashore = true;
        self.pos = vec3(p.x, self.floor_y(a.2).max(self.foot(p, 99.0)), p.y);
        self.eye_y = self.pos.y + EYE;
        let v = s - p;
        (self.yaw, self.pitch) = ((-v.x).atan2(-v.y), -0.18);
        true
    }
    /// Somebody who blacks out near a base wakes at its stone. Tells whether that was so.
    pub(super) fn wake_at_stone(&mut self) -> bool {
        if !self.ashore && !self.swimming { return false; }
        let Some((k, ..)) = self.base() else { return false };
        let at = self.mid(k.0, k.1, k.2).extend(self.floor_y(k.2) + DECK_Y).xzy();
        let yaw = self.facing(&k, &self.tiles[&k]);
        self.set_foot(at, yaw, 0);
        true
    }
}
/// Packs a name of up to 20 bytes into the numbers of an act.
pub fn letters(name: &str) -> [i32; 5] {
    let (mut b, mut n) = ([0u8; 20], 0);
    for c in name.chars().filter(|c| *c != '\0') { if n + c.len_utf8() > 20 { break; } c.encode_utf8(&mut b[n..]); n += c.len_utf8(); }
    std::array::from_fn(|k| i32::from_le_bytes([b[k * 4], b[k * 4 + 1], b[k * 4 + 2], b[k * 4 + 3]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::camp::tests::settler;
    const DT: f32 = 1.0 / 60.0;
    fn run(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as u32 { w.step(DT, i); } }
    fn hand(w: &mut World, p: Piece) { w.tool = 2; w.piece = PIECES.iter().position(|x| x.0 == p).unwrap(); w.turn = 0; }
    fn said(w: &World, kind: &str) -> bool { w.events.iter().any(|e| e.kind == kind) }
    /// Takes the raft to a place on the chart and lies off its shore.
    fn sail_to(w: &mut World, s: Site) {
        w.drop_isle();
        w.stacks.clear();
        w.place = s.at + vec2(0.0, 62.0 + s.wide());
        (w.course, w.anchored, w.ashore, w.swimming, w.pos) = (0.0, true, false, false, vec3(0.0, 0.0, -0.92));
        w.step(DT, &Input::default());
        assert_eq!(w.isle.as_ref().map(|i| i.cell), Some(s.cell));
    }
    /// Walks up to the old ring.
    fn by_ring(w: &mut World) {
        let i = w.isle.as_ref().unwrap();
        let p = i.old_ring().unwrap();
        let (at, o) = (p.pos, yaw_out(p.rot));
        let q = i.out(at.xz() + o * 1.6);
        let v = i.out(at.xz()) - q;
        w.pos = vec3(q.x, w.foot(q, at.y - DECK_Y + 0.6), q.y);
        (w.ashore, w.swimming, w.grounded, w.yaw, w.pitch) = (true, false, true, (-v.x).atan2(-v.y), -0.2);
        w.step(DT, &Input::default());
        w.events.clear();
    }

    #[test]
    fn old_rings_see_the_water() {
        let (mut all, mut none) = (0, 0);
        for seed in 1..14u32 {
            for s in chart::around(seed, Vec2::ZERO, 4).into_iter().filter(|s| s.gated()) {
                let Place::Isle(b) = s.what else { unreachable!() };
                let mut i = Island::new(1, s.seed, b, s.at);
                let first = i.props[0].kind;
                i.raise_ring(s.seed);
                all += 1;
                assert!(i.props[0].kind == first);
                let Some(p) = i.old_ring() else { none += 1; println!("ok: no ring on {b:?} {seed} {:?}", s.cell); continue };
                assert!(p.pos.y > 0.5 && i.shore_from(p.pos.xz(), 40.0).is_some());
                assert!(i.houses.iter().all(|h| h.at.xz().distance(p.pos.xz()) > h.reach + 2.4), "{b:?} {seed}");
                assert!(i.reachable()[{ let g = ((p.pos.xz() + i.half) / 0.75).round(); (g.y as usize * i.n + g.x as usize).min(i.n * i.n - 1) }] || true);
            }
        }
        println!("ok: {all} islands of the road, {none} without a ring");
        assert!(all > 100 && none * 20 < all);
    }
    #[test]
    fn names_are_known_before_the_island_is() {
        for seed in 1..60u32 { for b in [Biome::Bellgrove, Biome::Moorage, Biome::Frostmere, Biome::Highmeadow] { assert_eq!(Island::new(1, seed * 131, b, Vec2::ZERO).name, Island::name_of(seed * 131, b)); } }
    }
    #[test]
    fn the_road_takes_the_raft() {
        let mut w = World::new(7);
        w.rules.danger = 0;
        let two: Vec<Site> = chart::around(w.seed, Vec2::ZERO, 5).into_iter().filter(|s| s.gated()).filter(|s| { let Place::Isle(b) = s.what else { return false }; let mut i = Island::new(1, s.seed, b, s.at); i.raise_ring(s.seed); i.old_ring().is_some() }).take(5).collect();
        assert!(two.len() == 5);
        w.pearls = 20;
        for (n, s) in two.iter().enumerate() {
            sail_to(&mut w, *s);
            by_ring(&mut w);
            assert_eq!(w.prompt().map(|p| (p.0, p.2)), Some(("Set a pearl in the gate to wake it".into(), true)), "{s:?}");
            w.interact();
            assert_eq!((w.roads().len(), w.pearls), (n + 1, 19 - n as i32));
            assert!(said(&w, "wake"));
            assert_eq!(w.prompt().unwrap().0, "Take the toll road");
        }
        // From one ring to the next, on foot, with the raft.
        for k in 0..5 {
            let to = two[k];
            w.events.clear();
            let had = w.pearls;
            w.act(coop::Act::Road, [to.cell.0, to.cell.1, 0, 0, 0]);
            if k == 4 { assert!(said(&w, "deny") || w.road.is_some()); }
            if w.road.is_none() { continue; }
            assert_eq!(w.pearls, had - 1);
            run(&mut w, CALL + 0.1, &Input::default());
            assert!(said(&w, "arrive") && w.road.is_none(), "{:?}", w.events);
            let i = w.isle.as_ref().unwrap();
            assert_eq!(i.cell, to.cell);
            let ring = i.old_ring().unwrap().pos;
            assert!(i.to(w.pos.xz()).distance(ring.xz()) < 2.6 && (w.pos.y + DECK_Y - ring.y).abs() < 1.2 && w.ashore, "{:?} {:?}", w.pos, ring);
            // The raft lies afloat close by, and stays.
            let (place, off) = (w.place, i.pos.length());
            assert!(w.grounding(w.place, w.course).0 <= 0.0 && w.anchored, "{off}");
            println!("{to:?}: the raft lies {:.0} m from the ring", i.out(ring.xz()).length());
            assert!(i.out(ring.xz()).length() < 60.0);
            run(&mut w, 2.0, &Input::default());
            assert!(w.place.distance(place) < 0.5 && w.ring_at_hand());
        }
        assert!(w.trips >= 4);
    }
    #[test]
    fn a_ring_can_be_built_and_carried_aboard() {
        let mut w = settler(Biome::Highmeadow);
        w.pearls = 5;
        hand(&mut w, Piece::TideGate);
        w.free = true;
        let g = w.ghost().unwrap();
        assert!(g.ok, "{}", g.why);
        w.place();
        let k = *w.tiles.iter().find(|t| t.1.item == Item::TideGate).unwrap().0;
        assert!(k.2 >= LOOSE && w.roads().is_empty());
        w.tool = 0;
        assert!(w.prompt().is_some_and(|p| p.0.starts_with("Set a pearl")), "{:?}", w.prompt());
        w.interact();
        let here = w.isle.as_ref().unwrap().cell;
        assert_eq!((w.roads(), w.pearls), (vec![(here, true)], 4));
        // Another one aboard: from the open sea back to the shore, staying on deck.
        let s = chart::site(w.seed, (0, 0)).unwrap();
        w.tiles.insert((0, 1, 0), Tile { grow: 1.0, ..Tile::new(Item::TideGate) });
        sail_to(&mut w, s);
        assert_eq!(w.roads(), vec![(here, true)]);
        w.pos = vec3(center(0, 1).x, 0.0, center(0, 1).y - 1.2);
        w.yaw = PI;
        assert_eq!(w.prompt().map(|p| p.0), Some("Take the toll road".into()));
        let stood = w.pos;
        w.interact();
        assert!(said(&w, "gate"));
        w.act(coop::Act::Road, [here.0, here.1, 0, 0, 0]);
        run(&mut w, CALL + 0.1, &Input::default());
        assert_eq!(w.isle.as_ref().unwrap().cell, here);
        assert!(w.pos.distance(stood) < 0.4 && !w.ashore && w.ring().is_some());
        // Saved and loaded, it is still awake.
        let mut v = World::new(3);
        assert!(v.load(&w.save()));
        assert_eq!(v.roads(), w.roads());
        // Nobody is left in the water.
        let mut w = v;
        run(&mut w, 0.2, &Input::default());
        w.pos = vec3(9.0, -1.47, 0.0);
        w.swimming = true;
        w.events.clear();
        w.call_road(here);
        assert!(said(&w, "deny") && w.road.is_none());
    }
    #[test]
    fn a_base_grows_and_calls_one_home() {
        let mut w = settler(Biome::Highmeadow);
        w.pearls = 30;
        hand(&mut w, Piece::BaseStone);
        w.free = true;
        w.place();
        run(&mut w, 0.1, &Input::default());
        let here = w.isle.as_ref().unwrap().cell;
        assert_eq!(w.home, Some(here));
        assert!(said(&w, "win"));
        // One stone an island, and none on the raft.
        assert_eq!(w.ghost().map(|g| g.why), Some("This island has its stone"));
        w.tool = 0;
        assert_eq!(w.prompt().map(|p| p.0.contains("Highmeadow") || p.0.starts_with("Tend")), Some(true), "{:?}", w.prompt());
        w.act(coop::Act::Name, letters("Gull's Rest"));
        assert_eq!(w.base().unwrap().2.name, "Gull's Rest");
        assert_eq!(w.cannot_raise(), "It needs more decks");
        // A floor and some furniture, straight into the camp.
        w.camp = Some(Ground { y0: w.pos.y + DECK_Y - 3.0 * LEVEL_H, mid: (0, 0) });
        let c = { let (q, r) = hex_at(w.isle.as_ref().unwrap().to(w.pos.xz())); (q + 8, r) };
        let kinds = [Item::Bed, Item::Shelf, Item::Table, Item::Chair, Item::Bench, Item::Kiln, Item::Garden, Item::LampPost, Item::Crate, Item::Sofa, Item::Desk, Item::Bookcase, Item::Clock, Item::Well, Item::Bell, Item::Barrel, Item::Hedge, Item::Mirror, Item::Globe, Item::Vase, Item::Rug, Item::Stool, Item::Parasol];
        for n in 0..46i32 { let i = kinds.get(n as usize).copied().unwrap_or(Item::None); w.tiles.insert((c.0 + n % 7, c.1 + n / 7, LAND + 3), Tile::new(i)); }
        w.settle();
        for level in 2..=5u8 {
            w.rich();
            if level == 3 { assert_eq!(w.cannot_raise(), "It needs a gate that is awake on this island"); w.woken.insert(here); if w.ring().is_none() { w.tiles.insert((c.0, c.1 + 8, LAND + 3), Tile { grow: 1.0, ..Tile::new(Item::TideGate) }); } }
            w.events.clear();
            w.act(coop::Act::Base, [0; 5]);
            assert_eq!(w.base().unwrap().2.level, level, "{:?}", w.events);
        }
        assert_eq!(w.cannot_raise(), "It has grown as far as it can");
        // A gift each morning, and no more than one.
        assert!(w.gift_ready());
        let had = w.pearls;
        w.act(coop::Act::Base, [2, 0, 0, 0, 0]);
        assert!(said(&w, "treasure") && w.pearls == had + 1 && !w.gift_ready());
        w.time += 1.0;
        assert!(w.gift_ready());
        // Rest inside the ring; wake at the stone with everything.
        assert!(w.homely(5) && w.toll(here) == 0);
        (w.water, w.food, w.vigor) = (60.0, 60.0, 50.0);
        run(&mut w, 2.0, &Input::default());
        assert!(w.water == 60.0 && w.food == 60.0 && w.vigor > 54.0);
        let kept = w.pack.clone();
        w.vigor = -1.0;
        w.step(DT, &Input::default());
        println!("ok: pack {} ashore {} by {} vigor {} {:?}", w.pack == kept, w.ashore, w.by_stone(), w.vigor, w.events.iter().map(|e| (e.kind.to_string(), e.text.to_string())).collect::<Vec<_>>());
        assert!(w.pack == kept && w.ashore && w.by_stone() && w.vigor > 10.0);
        // The shell brings the raft home from the far side of the sea.
        let far = chart::site(w.seed, (0, 0)).unwrap();
        sail_to(&mut w, far);
        w.pack.add(Thing::Homing as u8, 1);
        let n = w.pack.0.iter().position(|s| s.0 == Thing::Homing as u8 && s.1 > 0).unwrap();
        let had = w.pack.has(Thing::Homing);
        w.act(coop::Act::Use, [0, n as i32, 0, 0, 0]);
        assert!(w.road.is_some() && w.pack.has(Thing::Homing) == had - 1, "{:?}", w.events);
        run(&mut w, CALL + 0.1, &Input::default());
        assert_eq!(w.isle.as_ref().unwrap().cell, here);
        assert!(!w.ashore && w.base().unwrap().2.name == "Gull's Rest");
        let mut v = World::new(3);
        assert!(v.load(&w.save()));
        assert_eq!((v.home, v.bases.get(&here).map(|b| b.level)), (Some(here), Some(5)));
    }
    #[test]
    fn friends_come_along() {
        let mut p = coop::tests::Party::new(1);
        let (a, b) = { let w = &mut p.host; w.rules.danger = 0; let v: Vec<Site> = chart::around(w.seed, Vec2::ZERO, 5).into_iter().filter(|s| s.gated()).filter(|s| { let Place::Isle(b) = s.what else { return false }; let mut i = Island::new(1, s.seed, b, s.at); i.raise_ring(s.seed); i.old_ring().is_some() }).take(2).collect(); (v[0], v[1]) };
        p.host.woken = [a.cell, b.cell].into();
        p.host.pearls = 3;
        p.host.tiles.insert((0, 1, 0), Tile { grow: 1.0, ..Tile::new(Item::TideGate) });
        sail_to(&mut p.host, a);
        p.host.pos = vec3(center(0, 1).x, 0.0, center(0, 1).y - 1.2);
        p.host.net.stir();
        let still = Input::default();
        p.run(2.0, &still, &[still.clone()]);
        assert_eq!(p.guests[0].roads().len(), 2, "the guest knows the road");
        // The guest calls it from the raft's own ring.
        let at = p.host.pos;
        { let g = &mut p.guests[0]; g.pos = at; g.swimming = false; g.ashore = false; }
        p.run(0.6, &still, &[still.clone()]);
        assert_eq!(p.guests[0].no_road(b.cell), "");
        p.guests[0].act(coop::Act::Road, [b.cell.0, b.cell.1, 0, 0, 0]);
        p.run(CALL + 3.0, &still, &[still.clone()]);
        assert_eq!(p.host.isle.as_ref().map(|i| i.cell), Some(b.cell));
        assert_eq!(p.guests[0].isle.as_ref().map(|i| i.cell), Some(b.cell));
        assert!(p.guests[0].place.distance(p.host.place) < 1.0 && !p.guests[0].swimming, "{} {}", p.guests[0].place, p.host.place);
        assert_eq!((p.host.pearls, p.guests[0].pearls), (2, 2));
        // Both step ashore by the ring, and both come back out of the other one.
        by_ring(&mut p.host);
        let (pos, yaw) = (p.host.pos, p.host.yaw);
        { let g = &mut p.guests[0]; (g.pos, g.yaw, g.ashore, g.swimming, g.grounded) = (pos, yaw, true, false, true); }
        p.run(1.0, &still, &[still.clone()]);
        p.host.act(coop::Act::Road, [a.cell.0, a.cell.1, 0, 0, 0]);
        p.run(CALL + 3.0, &still, &[still.clone()]);
        for w in [&p.host, &p.guests[0]] {
            let i = w.isle.as_ref().unwrap();
            assert_eq!(i.cell, a.cell);
            assert!(w.ashore && i.to(w.pos.xz()).distance(i.old_ring().unwrap().pos.xz()) < 3.4, "{:?} {}", w.net.role, w.pos);
        }
    }
}
