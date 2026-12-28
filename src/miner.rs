//! Work under the ground: walking in dug places, the pick, and blasting kegs.
use super::*;
use crate::island::dig::{self, Bite};

/// Feet go up a step this high by themselves.
pub(super) const STEP: f32 = 0.62;
/// Seconds a keg burns before it goes.
pub const FUSE: f32 = 4.0;
/// How far a blast is felt.
const FELT: f32 = 5.5;
/// How far the shaft under a winch goes with each order, what that takes, and the most there can be.
pub const DROP: f32 = 2.4;
const LENGTH: Cost = some(&[(Thing::Cord, 1), (Thing::Coal, 1)]);
const SHAFTS: i8 = 10;

/// A flying bit of rock, only to be seen.
#[derive(Clone)]
pub struct Chip { pub pos: Vec3, pub vel: Vec3, pub size: f32, pub left: f32, pub tint: Vec3 }
/// A keg with its fuse lit: place in the raft's frame, seconds left, and whose it is.
#[derive(Clone)]
pub struct Keg { pub pos: Vec3, pub left: f32, pub by: u8 }

/// The colour that rock breaks in.
fn rock_of(b: Biome) -> Vec3 {
    match b {
        Biome::Emberfell | Biome::Howl => vec3(0.36, 0.33, 0.36),
        Biome::Frostmere | Biome::Shelf => vec3(1.05, 1.20, 1.30),
        Biome::Saltcrown | Biome::Ribs => vec3(1.25, 1.18, 1.10),
        Biome::Glasswaste | Biome::Shoals | Biome::Crescent => vec3(1.10, 0.90, 0.68),
        Biome::Sporefen => vec3(0.55, 0.62, 0.56),
        _ => vec3(0.80, 0.75, 0.70),
    }
}
impl World {
    // ---- the ground under foot and over head ----------------------------------------
    pub(super) fn worked(&self, p: Vec2) -> bool { self.isle.as_ref().is_some_and(|i| i.worked(i.to(p))) }
    /// The ground as it was before anybody dug.
    pub(super) fn ground_before(&self, p: Vec2) -> f32 { self.isle.as_ref().map_or(-20.0, |i| i.land(i.to(p))) - DECK_Y }
    pub(super) fn all_mined(&self) -> Vec<(Cell, String)> {
        let here = self.isle.as_ref().filter(|i| !i.strokes().is_empty()).map(|i| (i.cell, dig::written(i.strokes())));
        let cell = here.as_ref().map(|h| h.0);
        here.into_iter().chain(self.mined.iter().filter(|m| Some(*m.0) != cell).map(|(c, s)| (*c, s.clone()))).collect()
    }
    /// The highest ground at a place that is not above `y`, in the raft's frame. In rock it is `y` itself.
    pub fn foot(&self, p: Vec2, y: f32) -> f32 {
        let g = self.isle.as_ref().map_or(-20.0, |i| { let l = i.to(p); if i.dug.bites.is_empty() { i.local(l) } else { i.floor_under(l, y + DECK_Y) } }) - DECK_Y;
        let g = self.platform(p, y).map_or(g, |f| f.max(g));
        self.storey(p, y).map_or(g, |f| f.max(g))
    }
    /// The rock over a place, if there is any.
    pub fn roof(&self, p: Vec2, y: f32) -> Option<f32> { let i = self.isle.as_ref().filter(|i| !i.dug.bites.is_empty())?; i.roof_over(i.to(p), y + DECK_Y).map(|r| r - DECK_Y) }
    pub fn rock(&self, p: Vec3) -> bool { self.isle.as_ref().is_some_and(|i| !i.dug.bites.is_empty() && i.solid(i.to(p.xz()).extend(p.y + DECK_Y).xzy())) }
    /// Dug into dry land: no sea there, however deep.
    pub fn dry(&self, p: Vec2) -> bool { self.isle.as_ref().is_some_and(|i| i.dry(i.to(p))) }
    /// 0 in the open, 1 well under the ground.
    pub fn sunk(&self) -> f32 { if !self.below() { return 0.0; } let p = self.pos.xz(); let i = self.isle.as_ref().unwrap(); smooth(0.8, 3.0, i.land(i.to(p)) - DECK_Y - self.pos.y) }
    /// The player has rock overhead.
    pub fn below(&self) -> bool { !self.swimming && self.roof(self.pos.xz(), self.pos.y + 0.6).is_some() }
    /// Nothing solid between two places. Only asked where somebody has dug or built.
    pub(super) fn clear(&self, a: Vec3, b: Vec3) -> bool { let n = (a.distance(b) / 0.22).ceil() as usize; (1..n).all(|k| { let p = a.lerp(b, k as f32 / n as f32); !self.rock(p) && !self.stones(p) }) }
    /// Keeps a standing player out of the walls of dug ground.
    pub(super) fn unstick(&self, p: Vec2, y: f32) -> Vec2 {
        if !self.worked(p) { return p; }
        // Knees go over steps that the shoulders are still in front of.
        const BODY: [(f32, f32); 4] = [(0.12, STEP + 0.03), (0.30, 1.0), (0.30, 1.3), (0.30, 1.62)];
        let hits = |p: Vec2| (0..12).map(|k| Vec2::from_angle(k as f32 * 0.5236)).filter(|d| BODY.iter().any(|(r, h)| self.rock((p + *d * *r).extend(y + h).xzy()))).fold((Vec2::ZERO, 0), |a, d| (a.0 - d, a.1 + 1));
        let mut p = p;
        for _ in 0..3 {
            let (push, n) = hits(p);
            if n == 0 { break; }
            let d = push.normalize_or_zero();
            if d == Vec2::ZERO { return self.pos.xz(); }
            // The shortest way out along it.
            let (mut lo, mut hi) = (0.0, 0.03);
            while hi < 0.34 && hits(p + d * hi).0.dot(d) > 0.05 { lo = hi; hi *= 1.7; }
            for _ in 0..4 { let m = (lo + hi) * 0.5; if hits(p + d * m).0.dot(d) > 0.05 { lo = m; } else { hi = m; } }
            p += d * hi;
        }
        if hits(p).1 > 6 { self.pos.xz() } else { p }
    }

    // ---- the pick ---------------------------------------------------------------------
    /// The next stroke of the pick in hand, or why there is none (nothing at all if there is only air).
    pub fn dig_aim(&self) -> Result<Bite, &'static str> {
        let Some(i) = self.isle.as_ref().filter(|_| self.on_land() || self.ashore) else { return Err("The pick works on islands") };
        let d = self.look();
        let ahead = self.grid_dir(d.xz().normalize_or(vec2(0.0, -1.0)), true);
        let (me, feet) = (i.to(self.pos.xz()), self.pos.y + DECK_Y);
        let on = if self.kit[PICK] > 2 { dig::DRILL } else { dig::ON };
        // Straight on, a step up or down, or right overhead or underfoot. Half of each stroke lies in the last one, so that nothing is left standing between them.
        let (kind, y, from, to) = match self.pitch { p if p > 0.62 => (dig::UP, 0.0, 0.7, 2.3), p if p > 0.30 => (on, feet + 0.4, 0.15, 1.05), p if p > -0.30 => (on, feet, 0.15, 1.7), p if p > -0.66 => (on, feet - 0.4, 0.15, 1.05), p => (on, feet - 0.45, 0.0, (1.0 + (p + 0.66) * 1.6).max(0.05)) };
        let mut best: (f32, Option<Bite>) = (0.04, None);
        let mut t = from;
        while t <= to {
            let at = if kind == dig::UP { me.extend(feet + EYE).xzy() + vec3(ahead.x * d.xz().length(), d.y, ahead.y * d.xz().length()) * t } else { (me + ahead * t).extend(y).xzy() };
            let b = Bite::new(at, kind);
            let full = i.bulk_of(b);
            if full > best.0 { best = (full, Some(b)); }
            if full > 0.5 { break; }
            t += 0.12;
        }
        let Some(b) = best.1 else { return Err("") };
        if let Some(why) = i.refuses(b) { return Err(why); }
        // What was built stays on its feet.
        let (c, top) = (b.at(), b.span().1);
        if (0..9).map(|k| c.xz() + if k == 0 { Vec2::ZERO } else { Vec2::from_angle(k as f32 * 0.785) * b.radius() }).any(|q| i.has_deck(q) && top > i.land(q) - 0.5) { return Err("This ground carries your camp"); }
        Ok(b)
    }
    pub(super) fn step_pick(&mut self, press: bool, held: bool) {
        if !(press || held) || self.tired > 0.0 { return; }
        let tier = self.kit[PICK] as usize % 4;
        if tier == 0 || self.swimming { return; }
        self.tired = [0.5, 0.50, 0.46, 0.22][tier];
        self.swing = 1.0;
        match self.dig_aim() {
            Err("") => self.event("swing", ""),
            Err(why) => if press { self.event("deny", why) },
            // The plain pick needs two blows.
            Ok(b) if tier == 1 && self.blows == 0 => { self.blows = 1; self.chip(b, 5); self.event("pick", ""); }
            Ok(b) => { self.blows = 0; self.dig(b); }
        }
    }
    /// Makes a stroke and takes up what it loosens.
    pub(super) fn dig(&mut self, b: Bite) {
        let Some(i) = &mut self.isle else { return };
        let bulk = i.bulk_of(b);
        let loose = i.dig(b);
        let blast = b.kind() == dig::BLAST;
        let mut got = FREE;
        for l in &loose { got[l.ore.thing() as usize] += 1 + (l.size > 0.36) as i32 + (self.kit[PICK] > 1 && self.rng.f() < 0.5) as i32 + self.learned(3) as i32; }
        if blast { got[Thing::Slate as usize] += 6; } else if self.rng.f() < bulk * 0.55 { got[Thing::Slate as usize] += 1; }
        self.chip(b, if blast { 26 } else { 9 });
        self.give_all(&got);
        let say: Vec<String> = got.iter().enumerate().filter(|g| *g.1 > 0).map(|(t, n)| format!("+{n} {}", ABOUT[t].0)).collect();
        self.event(if loose.is_empty() { "dig" } else { "ore" }, say.join("  "));
        self.tell_dug(b);
        // Loose pieces come down with the ground they stood on.
        if let Some(i) = &self.isle { let (c, r) = (b.at().xz(), b.radius() + 0.8); if self.loose.range(LOOSE..).any(|(_, o)| vec2(o[0], o[2]).distance(c) < r) && i.whole.len() > 0 { self.drop_loose(); } }
    }
    /// Rock flies where a stroke lands.
    pub(super) fn chip(&mut self, b: Bite, n: usize) {
        let Some(i) = &self.isle else { return };
        let (c, r) = (b.at(), b.radius());
        let (lo, hi) = b.span();
        let at = i.out(c.xz()).extend(lo + (hi - lo) * 0.45 - DECK_Y).xzy();
        let tint = rock_of(i.biome);
        let back = (self.eye() - at).normalize_or(Vec3::Y);
        for _ in 0..n {
            let d = vec3(self.rng.range(-1.0, 1.0), self.rng.range(-0.6, 1.0), self.rng.range(-1.0, 1.0));
            self.chips.push(Chip { pos: at + back * r * 0.5 + d * r * 0.4, vel: back * self.rng.range(1.0, 3.4) + d * 2.2 + Vec3::Y * 1.4, size: self.rng.range(0.022, 0.075), left: self.rng.range(0.7, 1.5), tint: tint * self.rng.range(0.6, 1.15) });
        }
        let over = self.chips.len().saturating_sub(90);
        self.chips.drain(..over);
    }
    pub(super) fn step_chips(&mut self, dt: f32) {
        let mut chips = std::mem::take(&mut self.chips);
        for c in &mut chips {
            c.left -= dt;
            c.vel.y -= 12.0 * dt;
            let to = c.pos + c.vel * dt;
            let f = self.foot(to.xz(), c.pos.y + 0.1);
            if to.y < f { c.pos.y = f; c.vel = vec3(c.vel.x * 0.4, -c.vel.y * 0.3, c.vel.z * 0.4); } else { c.pos = to; }
        }
        chips.retain(|c| c.left > 0.0);
        self.chips = chips;
    }

    // ---- blasting ------------------------------------------------------------------------
    /// Sets a keg down before the player's feet. True if it could be.
    pub(super) fn set_keg(&mut self) -> bool {
        if !self.on_land() || self.swimming { self.event("deny", "Blast on islands only"); return false; }
        if self.kegs.len() >= 4 { self.event("deny", "Wait for the others to go off"); return false; }
        let d = self.look().xz().normalize_or(vec2(0.0, -1.0));
        let p = (0..8).map(|k| self.pos.xz() + d * (1.1 - 0.15 * k as f32)).find(|p| !self.rock(p.extend(self.pos.y + 0.8).xzy())).unwrap_or(self.pos.xz());
        let pos = p.extend(self.foot(p, self.pos.y + 0.6)).xzy();
        let i = self.isle.as_ref().unwrap();
        let b = Self::blast_of(i, pos);
        if let Some(why) = i.refuses(b).or_else(|| (0..13).any(|k| i.has_deck(b.at().xz() + Vec2::from_angle(k as f32 * 0.5) * if k == 12 { 0.0 } else { 3.0 })).then_some("Too close to your camp")) { self.event("deny", why); return false; }
        self.kegs.push(Keg { pos, left: FUSE, by: self.who });
        self.event("fuse", "Stand back!");
        true
    }
    fn blast_of(i: &Island, pos: Vec3) -> Bite { Bite::new(i.to(pos.xz()).extend(pos.y + DECK_Y + 0.7).xzy(), dig::BLAST) }
    pub(super) fn step_kegs(&mut self, dt: f32) {
        for k in &mut self.kegs { k.left -= dt; }
        while let Some(n) = self.kegs.iter().position(|k| k.left <= 0.0) {
            let k = self.kegs.remove(n);
            let Some(i) = &self.isle else { continue };
            let (b, at) = (Self::blast_of(i, k.pos), i.to(k.pos.xz()));
            if i.refuses(b).is_none() { self.dig_for(b, k.by); }
            // Whoever stands too close feels it, on two legs or more.
            let Some(i) = &mut self.isle else { continue };
            for x in &mut i.beasts { let d = x.pos.distance(at); if d < FELT && (x.y - k.pos.y - DECK_Y).abs() < 4.0 { x.hp -= 6.0 * (1.0 - d / FELT); x.flash = 1.0; x.stun = 1.5; } }
            let hurt = |p: Vec3| { let d = p.distance(k.pos); if d < FELT { 62.0 * (1.0 - d / FELT) } else { 0.0 } };
            let me = hurt(self.pos);
            if me > 0.0 { self.wound(me); }
            let far: Vec<(u8, f32)> = self.net.folk.iter().filter(|f| f.who != self.who).map(|f| (f.who, hurt(f.pos))).filter(|h| h.1 > 0.0).collect();
            self.net.hits.extend(far);
            self.flash = self.flash.max(0.35);
            self.event("boom", "");
        }
    }
    /// A stroke whose finds go to one of the crew.
    fn dig_for(&mut self, b: Bite, who: u8) {
        if who == self.who { return self.dig(b); }
        if !self.for_mate(who, |w| w.dig(b)) { self.dig(b); }
    }

    // ---- the shaft --------------------------------------------------------------------------
    /// The lift of a winch at a place, if it is not above `y`.
    pub(super) fn platform(&self, p: Vec2, y: f32) -> Option<f32> {
        if self.isle.is_none() { return None; }
        self.tiles.iter().filter(|(k, t)| t.item == Item::Winch && k.2 >= LAND).filter_map(|(k, t)| (self.spot(k.0, k.1, k.2).distance(p) < 1.34).then(|| self.floor_y(k.2) - t.grow)).filter(|f| *f <= y).reduce(f32::max)
    }
    /// The stroke that makes a winch's shaft so many lengths deep.
    pub(super) fn shaft_at(&self, o: &Pose, lengths: i8) -> Bite { Bite::new(vec3(o[0], o[1] - lengths as f32 * DROP, o[2]), dig::SHAFT) }
    /// The winch can be worked from here: beside its frame, on its lift, or at the bottom.
    pub(super) fn by_shaft(&self, k: &Key, t: &Tile) -> bool {
        if t.item != Item::Winch || !self.on_land() { return false; }
        let f = self.floor_y(k.2);
        (f - t.deep.unsigned_abs() as f32 * DROP - 0.6..f + 1.3).contains(&self.pos.y)
    }
    fn on_lift(&self, k: &Key, t: &Tile) -> bool { (self.floor_y(k.2) - t.grow - self.pos.y).abs() < 0.3 && self.spot(k.0, k.1, k.2).distance(self.pos.xz()) < 1.34 }
    fn lift_moves(t: &Tile) -> bool { (t.deep.max(0) as f32 * DROP - t.grow).abs() > 0.02 }
    /// With the lift at the bottom, whoever stands on it and looks down goes on digging.
    fn deepens(&self, k: &Key, t: &Tile) -> bool { t.deep == 0 || t.deep > 0 && self.on_lift(k, t) && self.pitch < -0.6 }
    pub(super) fn lift_prompt(&self, k: Key, t: &Tile) -> (String, Cost, bool) {
        if Self::lift_moves(t) { return ("The lift is moving".into(), FREE, false); }
        if self.deepens(&k, t) { return if t.deep >= SHAFTS { ("The shaft goes no deeper".into(), FREE, false) } else { (if t.deep == 0 { "Dig a shaft" } else { "Dig deeper" }.into(), LENGTH, self.afford(&LENGTH)) }; }
        let low = self.pos.y < self.floor_y(k.2) - 1.2;
        (match (t.deep > 0, self.on_lift(&k, t)) { (true, true) => "Ride up. Look down to dig deeper", (false, true) => "Ride down", (true, false) => if low { "Send the lift up" } else { "Call the lift" }, (false, false) => if low { "Call the lift" } else { "Send the lift down" } }.into(), FREE, true)
    }
    pub(super) fn use_lift(&mut self, k: Key) {
        let (Some(t), Some(o)) = (self.tiles.get(&k).cloned(), self.loose.get(&k.2).copied()) else { return };
        if Self::lift_moves(&t) { return; }
        if !self.deepens(&k, &t) { self.tiles.get_mut(&k).unwrap().deep = -t.deep; self.event("lift", ""); return; }
        if t.deep >= SHAFTS { return self.event("deny", "The shaft goes no deeper"); }
        let b = self.shaft_at(&o, t.deep + 1);
        if let Some(why) = self.isle.as_ref().and_then(|i| i.refuses(b)) { return self.event("deny", why); }
        if !self.afford(&LENGTH) { return self.event("deny", "Needs 1 cord and 1 coal"); }
        self.pay(&LENGTH);
        // The first length clears what stands up inside the frame.
        if t.deep == 0 { let top = self.shaft_at(&o, 0); if self.isle.as_ref().is_some_and(|i| i.bulk_of(top) > 0.0) { self.dig(top); } }
        self.dig(b);
        if let Some(t) = self.tiles.get_mut(&k) { t.deep += 1; }
        self.event("lift", "");
    }
    pub(super) fn step_lifts(&mut self, dt: f32) {
        for t in self.tiles.values_mut().filter(|t| t.item == Item::Winch) { t.grow += (t.deep.max(0) as f32 * DROP - t.grow).clamp(-2.4 * dt, 2.4 * dt); }
    }

    // ---- machines that work ore ------------------------------------------------------------------
    /// What a drill rig brings up: some of what lies in the rock near it.
    pub(super) fn bore(&mut self, k: Key) {
        let Some(i) = &self.isle else { return };
        let c = self.mid(k.0, k.1, k.2);
        let near: Vec<Thing> = i.lumps.iter().filter(|l| l.at.xz().distance(c) < 16.0).map(|l| l.ore.thing()).collect();
        let t = if near.is_empty() || self.rng.f() < 0.25 { Thing::Slate } else { near[self.rng.idx(near.len())] };
        let left = self.tiles.get_mut(&k).and_then(|t| t.bag.as_mut()).map_or(1, |b| b.add(t as u8, 1));
        if left == 0 || self.to_crates(true, t as u8, 1) == 0 { self.tiles.get_mut(&k).unwrap().grow = 0.0; self.net.stir(); }
    }
    /// The ore and coal in the crates that a smelter would take next, and what comes of it.
    pub(super) fn melts(&self, land: bool) -> Option<(Thing, Thing)> {
        let mut c = FREE;
        for (_, t) in self.tiles.iter().filter(|(k, _)| (k.2 >= LAND) == land) { if let Some(b) = &t.bag { b.count(&mut c); } }
        [(Thing::MoonOre, Thing::Moonsilver), (Thing::IronOre, Thing::Iron)].into_iter().find(|m| c[m.0 as usize] >= 2 && c[Thing::Coal as usize] >= 1)
    }
    pub(super) fn melt(&mut self, k: Key) {
        let land = k.2 >= LAND;
        if let Some((ore, bar)) = self.melts(land) {
            for (t, n) in [(ore, 2), (Thing::Coal, 1)] {
                let mut left = n;
                for (_, x) in self.tiles.iter_mut().filter(|(k, _)| (k.2 >= LAND) == land) { if let Some(b) = &mut x.bag { left -= b.take(t as u8, left); } }
            }
            self.to_crates(land, bar as u8, 1);
            self.net.stir();
        }
        if let Some(t) = self.tiles.get_mut(&k) { t.grow = 0.0; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::camp::tests::settler;
    const DT: f32 = 1.0 / 60.0;
    fn run(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as u32 { w.step(DT, i); } }
    /// Digs and walks on for a while, looking one way.
    fn delve(w: &mut World, secs: f32, pitch: f32) {
        w.tool = 4;
        w.pitch = pitch;
        for n in 0..(secs / DT) as u32 { w.step(DT, &Input { action: n % 4 < 3, mz: 0.4, ..Default::default() }); }
    }
    fn miner(tier: u8) -> World {
        let mut w = settler(Biome::Highmeadow);
        w.kit[PICK] = tier;
        w.pack = Bag::new(32);
        w.events.clear();
        w
    }
    /// Height of the ground over the player.
    fn over(w: &World) -> f32 { w.ground_before(w.pos.xz()) - w.pos.y }
    #[test]
    fn a_player_can_dig_down_along_and_up_again() {
        for tier in 1..=3 {
            let mut w = miner(tier);
            let start = w.pos;
            delve(&mut w, 24.0, -0.45);
            let deep = over(&w);
            assert!(deep > 3.0 && w.grounded && !w.swimming, "tier {tier}: {deep} under, {:?}, {:?}", w.pos, w.events.last());
            assert!(w.below() && w.on_land(), "rock overhead");
            // Along a level gallery: the floor stays where it is, near enough.
            let (y, p) = (w.pos.y, w.pos.xz());
            delve(&mut w, 14.0, 0.0);
            assert!((w.pos.y - y).abs() < 0.5 && w.pos.xz().distance(p) > 3.0, "tier {tier}: went {} m, from {y} to {}", w.pos.xz().distance(p), w.pos.y);
            assert!(!w.rock(w.eye()) && !w.rock(w.pos + Vec3::Y * 0.7), "never inside the rock");
            // Back the same way.
            w.yaw += std::f32::consts::PI;
            w.tool = 0;
            w.pitch = 0.0;
            let mut best = f32::MAX;
            for n in 0..60 * 30 { w.step(DT, &Input { mz: 1.0, sprint: true, jump: n % 50 == 0, ..Default::default() }); best = best.min(w.pos.xz().distance(start.xz())); if best < 1.0 { break; } }
            assert!(best < 1.5 && over(&w) < 2.0, "tier {tier}: back at the mouth, {best} m off, {} under", over(&w));
            // And up through the roof by another way.
            let mut w = miner(tier);
            delve(&mut w, if tier == 3 { 8.0 } else { 16.0 }, -0.45);
            let low = over(&w);
            for _ in 0..24 { delve(&mut w, 5.0, 0.45); if over(&w) < 0.65 { break; } }
            assert!(over(&w) < 0.65, "tier {tier}: from {low} up to {}", over(&w));
            assert!(w.pack.has(Thing::Slate) > 3);
        }
    }
    #[test]
    fn digging_is_kept_and_no_sea_gets_in() {
        let mut w = miner(3);
        delve(&mut w, 40.0, -0.62);
        let n = w.isle.as_ref().unwrap().strokes().len();
        assert!(n > 30 && !w.swimming && w.grounded, "{n} strokes, {:?}", w.pos);
        assert!(w.pos.y < -DECK_Y - 2.0, "deeper than the sea: {}", w.pos.y);
        let s = w.save();
        let mut o = World::new(1);
        assert!(o.load(&s));
        assert_eq!(o.isle.as_ref().unwrap().strokes().len(), n);
        let (a, b) = (w.isle.as_ref().unwrap(), o.isle.as_ref().unwrap());
        let l = a.to(w.pos.xz());
        assert!((a.floor_under(l, w.pos.y + DECK_Y + 0.3) - b.floor_under(l, w.pos.y + DECK_Y + 0.3)).abs() < 1e-3);
        // Out of sight and back again.
        let cell = o.isle.as_ref().unwrap().cell;
        let at = o.place;
        o.place += vec2(900.0, 0.0);
        run(&mut o, 0.5, &Input::default());
        assert!(o.isle.as_ref().is_none_or(|i| i.cell != cell));
        assert_eq!(o.record().mined.iter().find(|m| m.0 == cell).unwrap().1.len(), n * 7);
        o.place = at;
        run(&mut o, 0.5, &Input::default());
        assert_eq!(o.isle.as_ref().unwrap().strokes().len(), n);
    }
    #[test]
    fn a_shaft_goes_down_and_its_lift_comes_up() {
        let mut w = miner(1);
        w.rich();
        w.kit[PICK] = 1;
        w.pack.add(Thing::Coal as u8, 40);
        w.piece = PIECES.iter().position(|x| x.0 == Piece::Winch).unwrap();
        w.tool = 2;
        w.pitch = -0.6;
        w.place();
        let k = *w.tiles.iter().find(|t| t.1.item == Item::Winch).unwrap_or_else(|| panic!("{:?}", w.events)).0;
        let c = w.spot(k.0, k.1, k.2);
        let top = w.floor_y(k.2);
        w.pos = vec3(c.x, top, c.y);
        run(&mut w, 0.2, &Input::default());
        assert_eq!(w.prompt().unwrap().0, "Dig a shaft");
        for n in 0..5 {
            w.pitch = -1.2;
            w.interact();
            run(&mut w, 1.6, &Input::default());
            assert!((w.pos.y - (top - DROP * (n + 1) as f32)).abs() < 0.05, "{n}: {} under {top}, {:?}", w.pos.y, w.events.last());
        }
        assert!(w.grounded && w.on_land() && !w.swimming);
        w.pitch = 0.0;
        assert!(w.prompt().unwrap().0.starts_with("Ride up"));
        w.interact();
        run(&mut w, 6.0, &Input::default());
        assert!((w.pos.y - top).abs() < 0.05, "{} of {top}", w.pos.y);
        // It cannot be taken down from under somebody, but can from the top.
        w.interact();
        run(&mut w, 6.0, &Input::default());
        assert_eq!(w.check(Piece::Dismantle, Target::Tile(k)), "Bring the lift up first");
        assert!((w.pos.y - (top - 5.0 * DROP)).abs() < 0.05);
        // Off the lift into the rock.
        delve(&mut w, 14.0, 0.0);
        assert!(w.pos.xz().distance(c) > 3.0 && (w.pos.y - (top - 5.0 * DROP)).abs() < 0.5);
        let mut o = World::new(1);
        assert!(o.load(&w.save()));
        assert_eq!(o.tiles[&k].deep, 5);
    }
    #[test]
    fn a_keg_blows_a_cave() {
        let mut w = miner(2);
        delve(&mut w, 16.0, -0.45);
        w.pack = Bag::new(8);
        w.pack.0[0] = (Thing::Charge as u8, 2);
        let n = w.isle.as_ref().unwrap().strokes().len();
        w.use_slot(0, 0);
        assert_eq!((w.kegs.len(), w.pack.0[0].1), (1, 1));
        let v = w.vigor;
        run(&mut w, FUSE + 0.2, &Input::default());
        assert_eq!(w.isle.as_ref().unwrap().strokes().len(), n + 1);
        assert!(w.vigor < v - 20.0 && w.kegs.is_empty(), "too close: {}", w.vigor);
        assert!(w.pack.has(Thing::Slate) >= 6);
        run(&mut w, 2.0, &Input::default());
        assert!(w.grounded && !w.rock(w.eye()));
    }
    #[test]
    fn machines_bring_up_ore_and_melt_it() {
        let mut w = miner(1);
        let p = w.isle.as_ref().unwrap().to(w.pos.xz());
        let h = w.pos.y + DECK_Y;
        for (n, i) in [Item::DrillRig, Item::Smelter, Item::Crate].into_iter().enumerate() {
            w.loose.insert(LOOSE + n as i32, [p.x + 2.0 * n as f32, h, p.y + 3.0, 0.0]);
            w.tiles.insert((0, 0, LOOSE + n as i32), Tile::new(i));
        }
        run(&mut w, 30.0, &Input::default());
        let of = |w: &World, n: i32| { let mut c = FREE; w.tiles[&(0, 0, LOOSE + n)].bag.as_ref().unwrap().count(&mut c); c };
        assert_eq!(of(&w, 0).iter().sum::<i32>(), 0, "no power, no ore");
        w.loose.insert(LOOSE + 9, [p.x - 3.0, h, p.y - 3.0, 0.0]);
        w.tiles.insert((0, 0, LOOSE + 9), Tile::new(Item::Mill));
        run(&mut w, 100.0, &Input::default());
        assert!(of(&w, 0).iter().sum::<i32>() >= 6, "{:?}", w.tiles[&(0, 0, LOOSE)].bag);
        let b = w.tiles.get_mut(&(0, 0, LOOSE + 2)).unwrap().bag.as_mut().unwrap();
        b.add(Thing::IronOre as u8, 6);
        b.add(Thing::Coal as u8, 3);
        run(&mut w, 40.0, &Input::default());
        assert!(of(&w, 2)[Thing::Iron as usize] >= 3, "{:?}", w.tiles[&(0, 0, LOOSE + 2)].bag);
    }
    #[test]
    fn a_track_goes_on_and_a_cart_stands_on_it() {
        let mut w = miner(1);
        w.rich();
        w.pack.add(Thing::Iron as u8, 20);
        w.tool = 2;
        w.pitch = -0.7;
        let put = |w: &mut World, p: Piece| { w.piece = PIECES.iter().position(|x| x.0 == p).unwrap(); w.events.clear(); w.place(); assert!(w.events.iter().any(|e| e.kind == "build"), "{p:?} {:?}", w.events); };
        put(&mut w, Piece::Track);
        for _ in 0..3 { w.pos += (w.look() * vec3(1.0, 0.0, 1.0)).normalize() * 1.1; w.pos.y = w.ground(w.pos.xz()); run(&mut w, 0.1, &Input::default()); put(&mut w, Piece::Track); }
        let r: Vec<_> = w.rails(true).collect();
        assert_eq!(r.len(), 4);
        for k in 1..4 { assert!((r[k].0.xz().distance(r[k - 1].0.xz()) - 1.25).abs() < 0.02 && r[k].1.dot(r[0].1).abs() > 0.999, "{r:?}"); }
        put(&mut w, Piece::Cart);
        let c = w.tiles.iter().find(|t| t.1.item == Item::Cart).map(|(k, _)| w.spot(k.0, k.1, k.2)).unwrap();
        assert!(r.iter().any(|t| (c - t.0.xz()).perp_dot(t.1).abs() < 0.02 && t.0.xz().distance(c) < 0.7));
    }
}
