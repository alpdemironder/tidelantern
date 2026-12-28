//! What lives on an island and round it: how each kind sees, moves, fights and flees.
use super::*;
use Species::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species { Crab, Cinderback, Hopper, Stiltback, Mirehorn, Sailback, Glowslug, Sandmaw, Needlejaw }
pub const SPECIES: [Species; 9] = [Crab, Cinderback, Hopper, Stiltback, Mirehorn, Sailback, Glowslug, Sandmaw, Needlejaw];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Temper { Hunts, Shy, Calm, Charges, Ambush, Swims, Slow }
impl Species {
    /// Health, sight by day, sight by night, chasing speed, bite.
    pub fn stats(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Crab => (2.0, 6.5, 11.0, 2.6, 6.0), Cinderback => (4.0, 5.0, 7.5, 1.35, 11.0), Hopper => (1.0, 5.5, 5.5, 4.2, 0.0), Stiltback => (6.0, 0.0, 0.0, 1.5, 0.0),
            Mirehorn => (9.0, 0.0, 0.0, 2.4, 17.0), Sailback => (2.6, 8.0, 15.0, 4.3, 8.0), Glowslug => (1.5, 0.0, 0.0, 0.3, 0.0), Sandmaw => (5.0, 3.6, 4.2, 2.0, 15.0), Needlejaw => (2.4, 10.0, 13.0, 4.0, 9.0),
        }
    }
    fn temper(self) -> Temper { match self { Crab | Cinderback | Sailback => Temper::Hunts, Hopper => Temper::Shy, Stiltback => Temper::Calm, Mirehorn => Temper::Charges, Glowslug => Temper::Slow, Sandmaw => Temper::Ambush, Needlejaw => Temper::Swims } }
    /// Half its width, more or less.
    pub fn girth(self) -> f32 { match self { Crab => 0.35, Cinderback => 0.75, Hopper => 0.25, Stiltback => 0.6, Mirehorn => 1.0, Sailback => 0.45, Glowslug => 0.3, Sandmaw => 0.7, Needlejaw => 0.5 } }
    pub fn herds(self) -> bool { matches!(self, Sailback | Hopper | Mirehorn) }
    pub fn loot(self) -> &'static [(Thing, i32)] {
        use Thing::*;
        match self {
            Crab => &[(Carapace, 1), (Meat, 1)], Cinderback => &[(Carapace, 1), (Slate, 2), (Ember, 1)], Hopper => &[(Meat, 1)], Stiltback => &[(Hide, 2), (Meat, 2), (Kelp, 3)],
            Mirehorn => &[(Hide, 3), (Meat, 3)], Sailback => &[(Hide, 1), (Meat, 1)], Glowslug => &[(Gland, 2)], Sandmaw => &[(Carapace, 3), (Meat, 1)], Needlejaw => &[(Meat, 2), (Gland, 1)],
        }
    }
}
/// What an animal is about. The number is seconds left of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Roam, Graze(f32), Alert(f32), Chase, Ready(f32), Lunge(f32), Rest(f32), Flee(f32), Buried }
#[derive(Clone)]
pub struct Beast {
    pub kind: Species, pub pos: Vec2, pub yaw: f32, pub hp: f32, pub flash: f32, pub goal: Vec2, pub walk: f32,
    pub act: Act, pub stun: f32, pub burn: f32, pub push: Vec2,
    /// Height above the sea for swimmers.
    pub y: f32,
    /// Speed now, eased, for the gait.
    pub pace: f32,
    bitten: bool,
    /// How it holds itself, eased for the eye: the head from watchful (-1) to grazing (1), and the strike from drawn back (-1) to landed (1).
    pub head: f32, pub strike: f32,
    /// Its own number, so that no two move in step.
    pub seed: f32,
}
impl Beast {
    pub fn new(kind: Species, pos: Vec2, y: f32) -> Beast {
        let act = if kind == Sandmaw { Act::Buried } else { Act::Graze(1.0) };
        Beast { kind, pos, yaw: pos.x * 3.0, hp: kind.stats().0, flash: 0.0, goal: pos, walk: 0.0, act, stun: 0.0, burn: 0.0, push: Vec2::ZERO, y, pace: 0.0, bitten: false, head: 0.0, strike: 0.0, seed: (pos.x * 7.31 + pos.y * 3.77).rem_euclid(1.0) }
    }
    /// Steps get longer as it speeds up.
    pub fn stride(&self, len: f32) -> f32 { len / (1.0 + 0.35 * (self.pace - 1.0).max(0.0)) }
    pub fn pose(&mut self, dt: f32) {
        let charges = self.kind.temper() == Temper::Charges;
        let head = match self.act { Act::Graze(t) if t > 0.7 && !matches!(self.kind, Crab | Needlejaw) => if ((t + self.seed * 5.0) * 0.6).sin() > -0.4 { 1.0 } else { 0.0 }, Act::Alert(_) | Act::Chase if !charges => -1.0, _ => 0.0 };
        let strike = match self.act {
            Act::Ready(_) => -1.0,
            Act::Lunge(_) if charges && !self.bitten => -0.85,
            Act::Lunge(_) => 1.0,
            _ => 0.0,
        };
        let ease = |rate: f32| 1.0 - (-dt * rate).exp();
        self.head += (head - self.head) * ease(if head < 0.0 { 9.0 } else { 3.0 });
        // Slow to draw back, quick to strike.
        self.strike += (strike - self.strike) * ease(if strike > 0.5 { 26.0 } else if strike < 0.0 { 8.0 } else { 6.0 });
    }
    /// Somebody hit it, or one of its own.
    pub fn struck(&mut self) {
        let low = self.hp < self.kind.stats().0 * 0.3;
        self.act = match self.kind.temper() {
            Temper::Shy | Temper::Calm => Act::Flee(5.0),
            Temper::Charges => if matches!(self.act, Act::Lunge(_) | Act::Ready(_)) { self.act } else { Act::Ready(0.9) },
            Temper::Hunts if low && self.kind != Cinderback => Act::Flee(4.0),
            Temper::Slow => self.act,
            _ => if matches!(self.act, Act::Lunge(_) | Act::Ready(_) | Act::Rest(_)) { self.act } else { Act::Chase },
        };
    }
}
/// Somebody it might hunt, in island space; `h` is how high their feet are above the sea.
pub struct Prey { pub who: u8, pub at: Vec2, pub h: f32, pub ashore: bool, pub swims: bool }
impl Island {
    /// How high an animal stands above the sea.
    pub fn stand(&self, b: &Beast) -> f32 { if b.kind == Needlejaw { b.y } else { self.local(b.pos) } }
    /// Moves everything alive. Each minds whoever is nearest within its own element. Returns who was bitten, and how hard.
    pub fn step_beasts(&mut self, dt: f32, prey: &[Prey], night: bool, rng: &mut Rng) -> Vec<(u8, f32)> {
        let mut bites = vec![];
        let mut all = std::mem::take(&mut self.beasts);
        // A pack wakes together.
        let called: Vec<Vec2> = all.iter().filter(|b| b.kind == Sailback && matches!(b.act, Act::Chase | Act::Ready(_) | Act::Lunge(_))).map(|b| b.pos).collect();
        // Only one of a pack comes in at a time; the rest circle.
        let busy = all.iter().filter(|b| b.kind == Sailback && matches!(b.act, Act::Ready(_) | Act::Lunge(_))).count();
        for b in &mut all {
            b.flash = (b.flash - dt * 3.0).max(0.0);
            let (_, day, dark, fast, bite) = b.kind.stats();
            let temper = b.kind.temper();
            let wet = temper == Temper::Swims;
            let Some(p) = prey.iter().min_by(|x, y| { let far = |p: &Prey| p.at.distance(b.pos) + if if wet { p.swims } else { p.ashore } { 0.0 } else { 900.0 }; far(x).total_cmp(&far(y)) }) else { continue };
            let (l, h, ashore, swims) = (p.at, p.h, p.ashore, p.swims);
            let to = l - b.pos;
            let d = if wet { vec3(to.x, h + 0.9 - b.y, to.y).length() } else { to.length() };
            let there = if wet { swims } else { ashore };
            let sees = there && d < if night { dark } else { day };
            let gone = !there || d > dark.max(9.0) + 6.0;
            let tick = |t: f32, then: Act, now: fn(f32) -> Act| if t - dt > 0.0 { now(t - dt) } else { then };
            let near = 1.5 + b.kind.girth();
            if b.stun <= 0.0 {
                b.act = match b.act {
                    Act::Buried => if there && d < day { b.bitten = false; b.goal = l; Act::Lunge(0.35) } else { Act::Buried },
                    Act::Roam | Act::Graze(_) if sees && matches!(temper, Temper::Hunts | Temper::Swims | Temper::Ambush) => Act::Alert(0.55),
                    Act::Roam | Act::Graze(_) if sees && temper == Temper::Shy => Act::Flee(2.2),
                    Act::Roam | Act::Graze(_) if there && b.kind == Sailback && called.iter().any(|c| c.distance(b.pos) < 13.0) => Act::Alert(0.3),
                    Act::Roam => if b.pos.distance(b.goal) < 0.4 { Act::Graze(rng.range(1.5, 5.0)) } else { Act::Roam },
                    Act::Graze(t) => {
                        if t - dt > 0.0 { Act::Graze(t - dt) } else {
                            let far = if wet { 9.0 } else { 4.5 };
                            b.goal = b.pos + Vec2::from_angle(rng.range(0.0, 6.28)) * rng.range(1.5, far);
                            Act::Roam
                        }
                    }
                    Act::Alert(t) => tick(t, Act::Chase, Act::Alert),
                    Act::Chase if gone => if b.kind == Sandmaw { Act::Buried } else { Act::Graze(1.0) },
                    Act::Chase => if d < near && !(b.kind == Sailback && busy > 0) { Act::Ready(if b.kind == Cinderback { 0.7 } else { 0.42 }) } else { Act::Chase },
                    // It leans back first: that is the moment to step aside.
                    Act::Ready(t) => if t - dt > 0.0 { Act::Ready(t - dt) } else { b.bitten = false; b.goal = b.pos + to.normalize_or_zero() * if temper == Temper::Charges { 13.0 } else { 3.0 }; Act::Lunge(if temper == Temper::Charges { 1.4 } else { 0.34 }) },
                    Act::Lunge(t) => {
                        if !b.bitten && there && d < 0.85 + b.kind.girth() { b.bitten = true; bites.push((p.who, bite)); }
                        tick(t, Act::Rest(if temper == Temper::Charges { 1.6 } else { 0.9 }), Act::Lunge)
                    }
                    Act::Rest(t) => tick(t, if temper == Temper::Charges && !gone { Act::Ready(0.8) } else if gone { Act::Graze(1.0) } else { Act::Chase }, Act::Rest),
                    Act::Flee(t) => tick(t, Act::Graze(1.0), Act::Flee),
                };
            }
            let (goal, speed) = match b.act {
                Act::Roam => (b.goal, if wet { 1.2 } else { 0.75 }),
                Act::Chase if b.kind == Sailback && busy > 0 && d < 5.5 => (l - to.normalize_or(Vec2::X).rotate(Vec2::from_angle(if b.seed > 0.5 { 0.7 } else { -0.7 })) * 3.4, fast * 0.8),
                Act::Chase => (l, fast),
                Act::Lunge(_) => (b.goal, if temper == Temper::Charges { 8.0 } else { 6.5 }),
                Act::Flee(_) => (b.pos - to.normalize_or(Vec2::X) * 4.0 + vec2(-to.y, to.x).normalize_or_zero() * (b.pos.x * 7.0).sin() * 1.5, fast.max(1.0) * 1.15),
                // Quick ones spring back out of reach.
                Act::Rest(t) if b.kind == Sailback && t > 0.35 => (b.pos - to, 2.6),
                Act::Rest(_) if wet => (b.pos - to, 2.0),
                Act::Alert(_) | Act::Ready(_) | Act::Rest(_) => (l, 0.0),
                _ => (b.goal, 0.0),
            };
            // A charging bull still bends its path a little.
            if let Act::Lunge(t) = b.act { if temper == Temper::Charges && t > 0.7 && !b.bitten { let far = b.goal - b.pos; let turn = far.angle_to(to).clamp(-0.55 * dt, 0.55 * dt); if turn.is_finite() { b.goal = b.pos + far.rotate(Vec2::from_angle(turn)); } } }
            let v = goal - b.pos;
            let still = b.stun > 0.0 || matches!(b.act, Act::Buried);
            let speed = if still { 0.0 } else { speed };
            let ease = if matches!(b.act, Act::Lunge(_)) { 18.0 } else { 5.0 };
            b.pace += (speed - b.pace) * (1.0 - (-dt * ease).exp());
            b.push *= (-dt * 7.0).exp();
            let step = (v.normalize_or_zero() * b.pace.min(v.length() / dt.max(1e-3)) + b.push) * dt;
            let to = b.pos + step;
            let ok = if wet { self.local(to) < b.y - 0.5 && to.length() < self.half - 3.0 } else { let (a, z) = (self.local(to), self.local(b.pos)); a > 0.35 && (!self.has_deck(to) || self.has_deck(b.pos)) && (!self.housed(to) || self.housed(b.pos)) && (a - z).abs() < step.length() * 1.2 + 0.004 };
            if ok { b.walk += b.stride(step.length()); b.pos = to; } else if matches!(b.act, Act::Roam) { b.act = Act::Graze(0.6); } else if matches!(b.act, Act::Lunge(_)) { b.act = Act::Rest(1.0); }
            if wet {
                let want = match b.act { Act::Chase | Act::Lunge(_) => h + 0.8, _ => -3.6 + (b.pos.x * 0.9).sin() };
                let floor = self.local(b.pos) + 0.7;
                b.y += (want.min(-0.45).max(floor) - b.y) * (1.0 - (-dt * 1.6).exp());
            }
            if v.length() > 0.1 && !still && !matches!(b.act, Act::Graze(_)) {
                let face = if matches!(b.act, Act::Alert(_) | Act::Ready(_) | Act::Rest(_)) && !wet { l - b.pos } else { v };
                let want = (-face.x).atan2(-face.y);
                let e = (want - b.yaw + 9.4248).rem_euclid(6.28318) - 3.14159;
                b.yaw += e * (1.0 - (-dt * 6.0).exp());
            }
        }
        self.beasts = all;
        bites
    }
}
