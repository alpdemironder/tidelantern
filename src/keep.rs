//! What the keeper carries and makes, the machines aboard, and fighting. Part of `World`.
use super::*;

/// Seconds between darts, and between swings of the glaive.
const DART_SPEED: f32 = 34.0;
impl World {
    // ---- pack and crates ------------------------------------------------------
    pub fn aboard(&self) -> bool { !self.swimming && !self.on_land() }
    /// Everything at hand: the pack, and the crates aboard or in the camp, wherever the keeper is.
    pub fn stock(&self) -> Cost {
        let mut c = FREE;
        self.pack.count(&mut c);
        if !self.swimming { let land = self.on_land(); for (_, t) in self.tiles.iter().filter(|(k, _)| (k.2 >= LAND) == land) { if let Some(b) = &t.bag { b.count(&mut c); } } }
        c
    }
    pub fn count_of(&self, t: Thing) -> i32 { self.stock()[t as usize] }
    /// Into the pack, then the crates at hand. What fits nowhere is lost.
    pub fn give(&mut self, t: Thing, n: i32) { self.give_id(t as u8, n); }
    fn give_id(&mut self, t: u8, n: i32) -> i32 {
        let mut left = self.pack.add(t, n);
        if left > 0 && !self.swimming { left = self.to_crates(self.on_land(), t, left); }
        if left > 0 && self.full_told <= 0.0 { self.full_told = 6.0; self.event("deny", format!("No room for {left} {}", ABOUT[t as usize].0)); }
        left
    }
    pub(super) fn give_all(&mut self, c: &Cost) { for (t, n) in c.iter().enumerate() { if *n > 0 { self.give_id(t as u8, *n); } } }
    pub(super) fn to_crates(&mut self, land: bool, t: u8, mut n: i32) -> i32 {
        // Crates that already hold some come first.
        for first in [true, false] { for (_, tile) in self.tiles.iter_mut().filter(|(k, t)| (k.2 >= LAND) == land && t.item != Item::DrillRig) { if let Some(b) = &mut tile.bag { if n > 0 && b.0.iter().any(|s| s.0 == t && s.1 > 0) == first { n = b.add(t, n); } } } }
        n
    }
    fn bag(&mut self, side: usize) -> Option<&mut Bag> { if side == 0 { Some(&mut self.pack) } else { self.tiles.get_mut(&self.chest?)?.bag.as_mut() } }
    /// Moves up to `n` from one slot to another. Sides: 0 the pack, 1 the open crate. Unlike things change places.
    pub fn shift(&mut self, side: usize, i: usize, to: usize, j: usize, n: i32) {
        let Some(from) = self.bag(side).and_then(|b| b.0.get(i).copied()).filter(|s| s.1 > 0) else { return };
        let Some(there) = self.bag(to).and_then(|b| b.0.get(j).copied()) else { return };
        if (side, i) == (to, j) || n <= 0 { return; }
        let most = ABOUT[from.0 as usize].1;
        if there.1 == 0 || there.0 == from.0 {
            let k = n.min(from.1).min((most - there.1).max(if there.1 == 0 { from.1 } else { 0 }));
            self.bag(side).unwrap().0[i].1 -= k;
            self.bag(to).unwrap().0[j] = (from.0, there.1 + k);
        } else if n >= from.1 {
            self.bag(side).unwrap().0[i] = there;
            self.bag(to).unwrap().0[j] = from;
        }
    }
    /// Sends a whole slot to the other side.
    pub fn send(&mut self, side: usize, i: usize) {
        if self.chest.is_none() { return; }
        let Some(s) = self.bag(side).and_then(|b| b.0.get(i).copied()).filter(|s| s.1 > 0) else { return };
        let left = self.bag(1 - side.min(1)).map_or(s.1, |b| b.add(s.0, s.1));
        self.bag(side).unwrap().0[i].1 = left;
        if left == s.1 { self.event("deny", "No room there"); }
    }
    /// Puts away everything the open crate already holds some of. With no crate open, every crate is tried.
    pub fn stow(&mut self) {
        let land = self.on_land();
        if self.swimming || !self.tiles.iter().any(|(k, t)| (k.2 >= LAND) == land && t.bag.is_some()) { self.event("deny", "No crate within reach"); return; }
        let one = self.chest;
        let mut moved = 0;
        for k in 0..self.pack.0.len() {
            let (t, n) = self.pack.0[k];
            if n == 0 || matches!(t, 16..=25) { continue; }
            let mut left = n;
            for (key, tile) in self.tiles.iter_mut().filter(|t| t.1.item != Item::DrillRig || one == Some(*t.0)) { if one.is_some_and(|o| o != *key) || (key.2 >= LAND) != land { continue; } if let Some(b) = &mut tile.bag { if left > 0 && b.0.iter().any(|s| s.0 == t && s.1 > 0) { left = b.add(t, left); } } }
            self.pack.0[k].1 = left;
            moved += n - left;
        }
        if moved > 0 { self.event("build", format!("Put away {moved} things")); } else { self.event("deny", "Nothing here matches what is in the crates"); }
    }
    pub fn tidy(&mut self, side: usize) { if let Some(b) = self.bag(side) { let n = b.0.len(); b.sort(); b.resize(n); } }
    pub fn toss(&mut self, side: usize, i: usize, n: i32) { if let Some(s) = self.bag(side).and_then(|b| b.0.get_mut(i)) { s.1 -= n.clamp(0, s.1); } self.event("plop", ""); }
    /// Eats, drinks, dresses a wound or loads a dart.
    pub fn use_slot(&mut self, side: usize, i: usize) {
        let Some((t, _)) = self.bag(side).and_then(|b| b.0.get(i).copied()).filter(|s| s.1 > 0) else { return };
        // Food, water, health.
        let (f, w, v, say) = match t as usize {
            16 => (22.0, 0.0, 0.0, "eat"), 17 => (0.0, 32.0, 0.0, "drink"), 18 => (12.0, 0.0, -8.0, "eat"), 19 => (45.0, 0.0, 4.0, "eat"), 20 => (60.0, 30.0, 12.0, "eat"), 21 => (0.0, 0.0, 45.0, "eat"),
            32 => { if self.set_keg() { self.bag(side).unwrap().0[i].1 -= 1; } return; }
            33 => { if self.blow_shell() { self.bag(side).unwrap().0[i].1 -= 1; } return; }
            22..=24 => { self.ammo = t - 22; self.event("feed", format!("Loaded {}s", ABOUT[t as usize].0)); return; }
            _ => return,
        };
        if (f == 0.0 || self.food >= 98.0) && (w == 0.0 || self.water >= 98.0) && (v <= 0.0 || self.vigor >= 98.0) { self.event("deny", "You do not need it now"); return; }
        self.food = (self.food + f).min(100.0);
        self.water = (self.water + w).min(100.0);
        self.vigor = (self.vigor + v).min(100.0);
        self.bag(side).unwrap().0[i].1 -= 1;
        self.event(say, if v < 0.0 { "Raw meat sits badly. Grill it first." } else { "" });
    }

    // ---- making ----------------------------------------------------------------
    /// Bits of the stations within reach: 1 bench, 2 kiln, 4 galley, 8 a fire to grill over.
    pub fn near_stations(&self) -> u8 {
        if self.swimming { return 0; }
        let me = self.pos.xz();
        self.tiles.iter().filter(|(k, _)| self.beside(k.2) && self.spot(k.0, k.1, k.2).distance(me) < 4.4).fold(0, |b, (_, t)| b | match t.item.station() { Some(At::Bench) => 1, Some(At::Kiln) => 2, Some(At::Galley) => 4, _ => if t.item.hearth() { 8 } else { 0 } })
    }
    /// Why a recipe cannot be made now, or an empty string.
    pub fn cannot(&self, n: usize) -> &'static str {
        let Some(r) = RECIPES.get(n) else { return "Unknown" };
        let near = self.near_stations();
        if let Out::Kit(k, t) = r.out { if self.kit[k] >= t { return "Owned"; } if self.kit[k] + 1 < t { return "Make the simpler one first"; } }
        match r.at { At::Bench if near & 1 == 0 => return "Stand by a workbench", At::Kiln if near & 2 == 0 => return "Stand by a kiln", At::Galley if near & 4 == 0 && !(near & 8 != 0 && matches!(r.out, Out::Things(Thing::Grilled, _))) => return "Stand by a galley", _ => {} }
        if !self.afford(&r.cost) { return "Not enough material"; }
        ""
    }
    pub fn craft(&mut self, n: usize) {
        let why = self.cannot(n);
        if !why.is_empty() { self.event("deny", why); return; }
        let r = &RECIPES[n];
        self.pay(&r.cost);
        match r.out {
            Out::Things(t, k) => { self.give(t, k); self.event("make", ""); }
            Out::Kit(k, t) => {
                self.kit[k] = t;
                if k == PACK { self.pack.resize(SLOTS[t as usize]); }
                match k { LANCE => self.arm = LANCES, GLAIVE => self.arm = GLAIVES, CASTER => self.arm = CASTERS, _ => {} }
                self.event("heart", format!("{} made", KIT_NAMES[k][if START[k] == 1 { t as usize - 1 } else { t as usize - 1 }]));
            }
        }
    }

    // ---- machines ----------------------------------------------------------------
    /// Power made and power wanted.
    pub fn power(&self, land: bool) -> (f32, f32) {
        let gust = 1.0 + 0.5 * self.storm;
        self.tiles.iter().filter(|(k, _)| (k.2 >= LAND) == land).map(|(_, t)| t.item.power()).fold((0.0, 0.0), |a, p| if p > 0.0 { (a.0 + p * gust, a.1) } else { (a.0, a.1 - p) })
    }
    pub(super) fn step_machines(&mut self, dt: f32) {
        self.full_told -= dt;
        let flows = [false, true].map(|land| { let (made, want) = self.power(land); if want > 0.0 { (made / want).min(1.0) } else { 1.0 } });
        [self.flow, self.flow_land] = flows;
        let mut hauls = vec![];
        let fed = if self.tiles.values().any(|t| t.item == Item::Smelter) { [false, true].map(|land| self.melts(land).is_some()) } else { [false; 2] };
        for (k, t) in self.tiles.iter_mut() {
            let flow = flows[(k.2 >= LAND) as usize];
            match t.item {
                Item::Condenser => t.grow = (t.grow + dt / 9.0 * flow).min(8.0),
                Item::Hothouse => t.grow = (t.grow + dt / 34.0 * flow).min(6.0),
                Item::ArcLamp => t.grow = flow,
                Item::Dredge => { t.grow = (t.grow + dt / 20.0 * flow).min(1.0); if t.grow >= 1.0 { hauls.push(*k); } }
                Item::DrillRig if k.2 >= LAND => { t.grow = (t.grow + dt / 14.0 * flow).min(1.0); if t.grow >= 1.0 { hauls.push(*k); } }
                Item::Smelter => { t.grow = if fed[(k.2 >= LAND) as usize] { (t.grow + dt / 12.0).min(1.0) } else { 0.0 }; if t.grow >= 1.0 { hauls.push(*k); } }
                _ => {}
            }
        }
        for k in hauls {
            match self.tiles[&k].item { Item::DrillRig => { self.bore(k); continue; } Item::Smelter => { self.melt(k); continue; } _ => {} }
            if !self.tiles.iter().any(|(k, t)| k.2 < LAND && t.bag.is_some()) { continue; }
            let (t, n) = match self.rng.f() { r if r < 0.26 => (Thing::Copper, 2), r if r < 0.48 => (Thing::Shell, 2), r if r < 0.66 => (Thing::Slate, 1), r if r < 0.84 => (Thing::Glass, 1), r if r < 0.94 => (Thing::Kelp, 2), _ => (Thing::Ember, 1) };
            if self.to_crates(false, t as u8, n) < n { self.tiles.get_mut(&k).unwrap().grow = 0.0; }
        }
        self.watch_chest();
    }
    pub(super) fn watch_chest(&mut self) {
        if let Some(k) = self.chest {
            if !self.at_hand(k.2) || self.spot(k.0, k.1, k.2).distance(self.pos.xz()) > 3.6 || !self.tiles.get(&k).is_some_and(|t| t.bag.is_some()) { self.chest = None; }
        }
    }

    // ---- weapons ------------------------------------------------------------------
    pub fn next_arm(&mut self) {
        let has = |w: &World, a: usize| match a { GLAIVES => w.kit[GLAIVE] > 0, CASTERS => w.kit[CASTER] > 0, _ => true };
        for k in 1..=3 { let a = (self.arm + k) % 3; if has(self, a) { if a != self.arm { self.arm = a; self.wind_up = 0.0; self.event("draw", ""); } return; } }
    }
    fn might(&self) -> f32 {
        match self.arm {
            GLAIVES => [0.0, 1.0, 1.8][self.kit[GLAIVE] as usize % 3],
            CASTERS => 1.1,
            _ => [1.0, 1.0, 1.5, 2.2][self.kit[LANCE] as usize % 4] * if self.extras & 4 != 0 { 2.0 } else { 1.0 },
        }
    }
    /// How much a bite is softened.
    pub(super) fn wound(&mut self, bite: f32) { if self.rules.danger == 0 { return; } self.vigor -= bite * [1.0, 0.67, 0.42][self.kit[VEST] as usize % 3] * if self.rules.danger > 1 { 1.5 } else { 1.0 }; self.hurt = 1.0; self.event("hurt", ""); }
    pub(super) fn step_arms(&mut self, dt: f32, i: &Input) {
        let press = i.action && !self.prev.action;
        self.tired -= dt;
        match self.arm {
            GLAIVES => if press && self.tired <= 0.0 {
                self.tired = 0.62;
                self.swing = 1.0;
                self.event("sweep", "");
                let (m, far) = (self.might(), self.kit[GLAIVE] > 1);
                self.strike(m, 3.5, 0.05, true, if far { 1.6 } else { 0.8 }, 0.0);
            },
            CASTERS => if press && self.tired <= 0.0 { self.shoot(); },
            _ => {
                if press && self.swing < 0.15 {
                    self.swing = 1.0;
                    self.event("swing", "");
                    let m = self.might();
                    self.strike(m, 3.0, 0.6, false, 0.5, 0.0);
                }
                if i.action { self.wind_up = (self.wind_up + dt * 1.1).min(1.0); }
                else {
                    if self.wind_up > 0.42 {
                        // The lunge carries the keeper with it.
                        self.swing = 1.0;
                        self.event("lunge", "");
                        let f = self.look().xz().normalize_or_zero();
                        if self.grounded && !self.helm { self.vel.x += f.x * 7.0; self.vel.z += f.y * 7.0; }
                        let m = self.might() * (1.0 + 1.6 * self.wind_up);
                        self.strike(m, 4.2, 0.6, false, 1.4, if self.kit[LANCE] > 2 { 2.5 } else { 0.0 });
                    }
                    self.wind_up = 0.0;
                }
            }
        }
    }
    /// Hits what stands in front: the nearest thing, or everything in the swing.
    fn strike(&mut self, hit: f32, reach: f32, arc: f32, all: bool, push: f32, stun: f32) {
        let (e, d) = (self.eye() + Vec3::Y * DECK_Y, self.look());
        let mut struck = false;
        if self.near_ship(self.eye() + d * reach.min(2.6), 0.5) { self.hit_ship(hit); struck = true; if !all { return; } }
        for n in (0..self.rays.len()).rev() {
            let r = &self.rays[n];
            let v = r.pos - e;
            let near = v.length();
            if near < reach + 1.4 && (v / near).dot(d) > arc && r.state != RayState::Flee { self.rays[n].stun = self.rays[n].stun.max(stun); self.hit_ray(n, hit); struck = true; if !all { return; } }
        }
        let Some(isle) = &self.isle else { return };
        let flat = d.xz().normalize_or_zero();
        let mut near: Vec<(f32, usize)> = isle.beasts.iter().enumerate().filter(|(_, b)| b.act != Act::Buried).filter_map(|(n, b)| {
            let v = isle.out(b.pos) - e.xz();
            let l = v.length() - b.kind.girth();
            let high = isle.stand(b) - e.y;
            (l < reach && high.abs() < 3.4 && v.normalize_or_zero().dot(flat) > arc).then_some((l, n))
        }).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !all { near.truncate(1); }
        // From the back, so taking one out leaves the rest where they are.
        let mut order: Vec<usize> = near.into_iter().map(|x| x.1).collect();
        order.sort_by(|a, b| b.cmp(a));
        for n in order { self.hit_beast(n, hit, push, stun, 0.0); struck = true; }
        if !struck && self.tool == 1 { self.wind_up = self.wind_up.max(0.0); }
    }
    pub(super) fn hit_beast(&mut self, n: usize, hit: f32, push: f32, stun: f32, burn: f32) {
        let me = self.pos.xz();
        let Some(isle) = &mut self.isle else { return };
        let l = isle.to(me);
        let Some(b) = isle.beasts.get_mut(n) else { return };
        b.hp -= hit;
        b.flash = 1.0;
        b.stun = b.stun.max(stun);
        b.burn = b.burn.max(burn);
        b.push = (b.pos - l).normalize_or_zero() * push * 6.0 / (0.6 + b.kind.girth());
        b.struck();
        let (dead, kind, pos) = (b.hp <= 0.0, b.kind, b.pos);
        // Its own kind notice.
        if kind.herds() { for o in isle.beasts.iter_mut().filter(|o| o.kind == kind && o.pos.distance(pos) < 14.0) { o.struck(); } }
        if !dead { self.event("hit", ""); return; }
        let mut b = isle.beasts.swap_remove(n);
        b.act = Act::Rest(0.0);
        isle.fallen.push((b, 0.0));
        let loot = kind.loot();
        self.give_all(&some(loot));
        let say: Vec<String> = loot.iter().map(|(t, n)| format!("+{n} {}{}", ABOUT[*t as usize].0, if *t == Thing::Pod && *n > 1 { "s" } else { "" })).collect();
        self.event("loot", say.join("  "));
    }
    pub(super) fn hit_ray(&mut self, n: usize, hit: f32) {
        let r = &mut self.rays[n];
        r.hp -= hit;
        r.flash = 1.0;
        let pos = r.pos;
        if r.hp > 0.0 { self.event("hit", ""); return; }
        r.state = RayState::Flee;
        r.timer = 7.0;
        (r.burn, r.stun) = (0.0, 0.0);
        self.repelled += 1;
        self.salvage.push(Salvage { kind: Kind::Capsule, pos: vec3(pos.x, 0.0, pos.z), rot: 0.0, held: false, by: 0, stack: None });
        self.give(Thing::Ember, 1);
        self.give(Thing::Hide, 1);
        self.event("repel", "Veilray driven off  +1 ember  +1 hide");
    }
    /// The dart that will be shot next: the loaded kind, or whatever is left.
    pub fn loaded(&self) -> Option<u8> { [self.ammo, 0, 1, 2].into_iter().find(|k| self.pack.has([Thing::Dart, Thing::EmberDart, Thing::BellDart][*k as usize % 3]) > 0) }
    fn shoot(&mut self) {
        self.tired = if self.kit[CASTER] > 1 { 0.55 } else { 0.85 };
        for k in 0..self.kit[CASTER].max(1) {
            let Some(kind) = self.loaded() else { if k == 0 { self.event("deny", "No darts. Make some in your pack."); } return };
            self.pack.take(Thing::Dart as u8 + kind, 1);
            let d = (self.look() + Quat::from_rotation_y(self.yaw) * Vec3::X * (k as f32 * 2.0 - 1.0) * 0.012 * (self.kit[CASTER] - 1) as f32).normalize();
            let from = self.eye() + Vec3::Y * (DECK_Y - 0.12) + d * 0.5;
            self.shots_out.push(Shot { pos: from, vel: d * DART_SPEED * if self.swimming { 0.6 } else { 1.0 }, kind, left: 1.6 });
        }
        self.swing = 0.6;
        self.event("dart", "");
    }
    pub(super) fn step_shots(&mut self, dt: f32) {
        // Wounds that go on after the blow.
        for n in (0..self.rays.len()).rev() {
            let r = &mut self.rays[n];
            r.stun -= dt;
            if r.burn > 0.0 { r.burn -= dt; r.hp -= dt * 0.5; if r.hp <= 0.0 && r.state != RayState::Flee { self.hit_ray(n, 0.0); } }
        }
        let burnt: Vec<usize> = self.isle.iter_mut().flat_map(|i| i.beasts.iter_mut().enumerate()).filter_map(|(n, b)| { b.stun -= dt; if b.burn > 0.0 { b.burn -= dt; b.hp -= dt * 0.5; } (b.hp <= 0.0).then_some(n) }).collect();
        for n in burnt.into_iter().rev() { self.hit_beast(n, 0.0, 0.0, 0.0, 0.0); }
        let mut shots = std::mem::take(&mut self.shots_out);
        shots.retain_mut(|s| {
            s.left -= dt;
            if s.pos.y < 0.0 { s.vel *= 1.0 - dt * 1.2; }
            s.vel.y -= 5.0 * dt;
            let step = s.vel * dt;
            let (a, l) = (s.pos, step.length().max(1e-4));
            s.pos += step;
            // Distance from a point to this stretch of the flight.
            let miss = |c: Vec3| { let t = ((c - a).dot(step) / (l * l)).clamp(0.0, 1.0); (a + step * t).distance(c) };
            let (hit, burn, stun) = match s.kind { 1 => (1.1, 4.0, 0.0), 2 => (0.8, 0.0, 4.0), _ => (1.2, 0.0, 0.0) };
            if let Some(n) = self.rays.iter().position(|r| r.state != RayState::Flee && miss(r.pos) < 1.7) {
                (self.rays[n].burn, self.rays[n].stun) = (self.rays[n].burn.max(burn), self.rays[n].stun.max(stun));
                self.hit_ray(n, hit);
                return false;
            }
            if self.near_ship(s.pos, 0.7) { self.hit_ship(hit); return false; }
            let Some(isle) = &self.isle else { return s.left > 0.0 };
            let at = isle.beasts.iter().position(|b| { let o = isle.out(b.pos); b.act != Act::Buried && miss(vec3(o.x, isle.stand(b) + 0.35 + b.kind.girth() * 0.5, o.y)) < 0.45 + b.kind.girth() * 0.8 });
            if let Some(n) = at { self.hit_beast(n, hit, 0.4, stun, burn); return false; }
            s.left > 0.0 && !isle.solid(isle.to(s.pos.xz()).extend(s.pos.y).xzy())
        });
        self.shots_out = shots;
    }

    // ---- the cutter -----------------------------------------------------------------
    /// The tree, rock or vein in front that the cutter would bite into.
    pub fn cuttable(&self) -> Option<usize> {
        let isle = self.isle.as_ref()?;
        let (l, f, y) = (isle.to(self.pos.xz()), self.look().xz().normalize_or_zero(), self.pos.y + DECK_Y);
        isle.props.iter().enumerate().filter(|(_, p)| p.hp > 0 && p.kind.cut().is_some()).filter_map(|(n, p)| {
            let v = isle.out(p.pos.xz()) - self.pos.xz();
            let d = l.distance(p.pos.xz()) - p.kind.radius() * p.scale;
            (d < 2.3 && (p.pos.y - y).abs() < 4.0 && (v.normalize_or_zero().dot(f) > 0.55) && (isle.dug.bites.is_empty() || !isle.worked(p.pos.xz()) || self.clear(self.eye(), isle.out(p.pos.xz()).extend(p.pos.y - DECK_Y + 0.5).xzy()))).then_some((d, n))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    pub(super) fn step_cutter(&mut self, press: bool, held: bool) {
        if !(press || held) || self.tired > 0.0 { return; }
        self.tired = 0.48;
        self.swing = 1.0;
        match self.cuttable() { Some(n) => self.harvest(n), None => { self.event("swing", ""); if press { self.strike(0.6, 2.6, 0.6, false, 0.2, 0.0); } } }
    }
}
