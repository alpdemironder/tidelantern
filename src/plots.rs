//! Whole buildings set down in one go. A plan is a list of plain pieces on the hexes in front of the builder;
//! its first hex is the porch at which one looks, and the rest lies beyond it.
use super::*;
use std::sync::OnceLock;

/// One piece of a plan: hex and floor counted from the porch, and the side or half side it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part { pub piece: Piece, pub q: i32, pub r: i32, pub l: i32, pub turn: u8 }
pub const PLOTS: [Piece; 9] = [Piece::Cabin, Piece::Longhouse, Piece::Watchtower, Piece::Workshop, Piece::GardenHouse, Piece::Pier, Piece::Yard, Piece::CourtHall, Piece::GateCourt];

type Hex = (i32, i32);
fn flower(c: Hex) -> Vec<Hex> { std::iter::once(c).chain(DIRS.iter().map(|d| (c.0 + d.0, c.1 + d.1))).collect() }
fn far(a: Hex, b: Hex) -> i32 { let (q, r) = (a.0 - b.0, a.1 - b.1); q.abs().max(r.abs()).max((q + r).abs()) }
fn disc(c: Hex, from: i32, to: i32) -> Vec<Hex> { (-to..=to).flat_map(|q| (-to..=to).map(move |r| (c.0 + q, c.1 + r))).filter(|h| (from..=to).contains(&far(*h, c))).collect() }

/// Kept apart so that floors go down first and roofs last.
#[derive(Default)]
struct Draft { floors: Vec<Part>, sides: Vec<Part>, things: Vec<Part>, tops: Vec<Part> }
impl Draft {
    fn floor(&mut self, cells: &[Hex], l: i32) { for (q, r) in cells { self.floors.push(Part { piece: if l == 0 { Piece::Deck } else { Piece::Loft }, q: *q, r: *r, l, turn: 0 }); } }
    fn side(&mut self, piece: Piece, (q, r): Hex, l: i32, k: u8) { self.sides.push(Part { piece, q, r, l, turn: k }); }
    /// Puts something down with its front to a side.
    fn put(&mut self, piece: Piece, (q, r): Hex, l: i32, k: u8) { self.things.push(Part { piece, q, r, l, turn: k * 2 }); }
    fn top(&mut self, piece: Piece, cells: &[Hex], l: i32) { for (q, r) in cells { self.tops.push(Part { piece, q: *q, r: *r, l, turn: 0 }); } }
    /// Walls round the outside, two kinds by turns, where nothing has been put yet.
    fn round(&mut self, cells: &[Hex], l: i32, a: Piece, b: Piece, every: usize) {
        let mut n = 0;
        for c in cells { for k in 0..6 {
            let o = (c.0 + DIRS[k].0, c.1 + DIRS[k].1);
            if cells.contains(&o) || self.sides.iter().any(|p| p.l == l && edge_key(p.q, p.r, l, p.turn as usize) == edge_key(c.0, c.1, l, k)) { continue; }
            self.side(if n % every == every - 1 { b } else { a }, *c, l, k as u8);
            n += 1;
        }}
    }
    /// A porch before the door, with steps down to the ground.
    fn porch(&mut self, door: Piece) {
        self.floor(&[(0, 0)], 0);
        self.side(Piece::Steps, (0, 0), 0, 1);
        self.side(door, (0, 0), 0, 4);
        for k in [2, 0] { self.side(Piece::Rail, (0, 0), 0, k); }
    }
    fn done(self) -> Vec<Part> { [self.floors, self.sides, self.things, self.tops].concat() }
}
fn draw(p: Piece) -> Vec<Part> {
    use Piece::*;
    let mut d = Draft::default();
    let small = [(0, -1), (0, -2), (1, -2), (-1, -1)];
    match p {
        Cabin => {
            d.porch(Door);
            d.floor(&small, 0);
            d.round(&small, 0, Wall, Window, 3);
            d.put(Bed, (0, -2), 0, 1);
            d.put(Shelf, (1, -2), 0, 3);
            d.put(Table, (-1, -1), 0, 0);
            d.top(Roof, &small, 0);
        }
        Longhouse => {
            let hall = [(0, -1), (0, -2), (0, -3), (0, -4), (1, -2), (1, -3), (1, -4), (1, -5)];
            d.porch(Door);
            d.floor(&hall, 0);
            d.round(&hall, 0, Wall, Window, 2);
            d.put(Campfire, (0, -2), 0, 0);
            d.put(Bed, (0, -4), 0, 1);
            d.put(Bed, (1, -5), 0, 1);
            d.put(Table, (1, -3), 0, 0);
            d.put(Chair, (0, -3), 0, 0);
            d.put(Shelf, (1, -4), 0, 3);
            d.put(Bookcase, (1, -2), 0, 3);
            d.top(Thatch, &hall, 0);
        }
        Watchtower => {
            d.porch(Door);
            d.floor(&small, 0);
            // Up through a hole at one side, then through one at the other.
            d.side(Ladder, (1, -2), 0, 3);
            d.round(&small, 0, StoneWall, StoneWall, 2);
            d.put(Barrel, (-1, -1), 0, 0);
            let mid = [(0, -1), (0, -2), (-1, -1)];
            d.floor(&mid, 1);
            d.side(Ladder, (-1, -1), 1, 5);
            d.side(Rail, (0, -1), 1, 5);
            d.side(Arch, (0, -2), 1, 0);
            d.round(&mid, 1, Wall, Window, 2);
            d.put(Desk, (0, -1), 1, 4);
            let high = [(0, -1), (0, -2)];
            d.floor(&high, 2);
            d.side(Arch, (0, -2), 2, 2);
            d.round(&high, 2, Rail, Rail, 2);
            d.put(Telescope, (0, -1), 2, 1);
            d.put(Lantern, (0, -2), 2, 0);
            d.top(Steeple, &high, 2);
        }
        Workshop => {
            let room = flower((0, -2));
            d.porch(Arch);
            d.floor(&room, 0);
            d.round(&room, 0, StoneWall, Window, 3);
            d.put(Bench, (0, -3), 0, 1);
            d.put(Kiln, (1, -3), 0, 2);
            d.put(Galley, (-1, -2), 0, 0);
            d.put(Shelf, (1, -2), 0, 3);
            d.put(Crate, (-1, -1), 0, 5);
            d.top(Roof, &room, 0);
        }
        GardenHouse => {
            let room = flower((0, -2));
            d.porch(Door);
            d.floor(&room, 0);
            d.round(&room, 0, Window, Window, 2);
            for c in [(0, -3), (1, -3), (-1, -2)] { d.put(Garden, c, 0, 1); }
            d.put(Still, (1, -2), 0, 3);
            d.put(Planter, (-1, -1), 0, 0);
            d.put(Well, (0, -2), 0, 1);
            d.top(Canopy, &DIRS.map(|k| (k.0, k.1 - 2)), 0);
        }
        Pier => {
            let mut way: Vec<Hex> = (0..7).map(|n| (0, -n)).collect();
            way.extend([(1, -6), (-1, -5)]);
            d.floor(&way, 0);
            for n in [2, 4] { d.side(Rail, (0, -n), 0, 0); d.side(Rail, (0, -n), 0, 2); d.side(Rail, (0, -n), 0, 3); d.side(Rail, (0, -n), 0, 5); }
            d.side(Steps, (0, 0), 0, 1);
            d.put(Signpost, (0, -1), 0, 1);
            d.put(LampPost, (0, -3), 0, 1);
            d.put(Barrel, (1, -6), 0, 1);
            d.put(LampPost, (-1, -5), 0, 1);
        }
        Yard => {
            let ring = disc((0, -2), 2, 2);
            d.floor(&ring, 0);
            d.side(Gate, (0, 0), 0, 1);
            // The inside stays open to the ground.
            for c in &ring { for k in 0..6 { let o = (c.0 + DIRS[k].0, c.1 + DIRS[k].1); if far(o, (0, -2)) == 3 && !(*c == (0, 0) && k == 1) { d.side(StoneWall, *c, 0, k as u8); } } }
            for c in [(2, -4), (-2, 0), (2, -2), (-2, -2)] { d.put(LampPost, c, 0, 1); }
            d.put(Campfire, (0, -4), 0, 1);
        }
        CourtHall => {
            let (c, all) = ((0, -3), disc((0, -3), 0, 2));
            let ring = disc(c, 2, 2);
            d.porch(Door);
            d.floor(&all, 0);
            d.round(&all, 0, StoneWall, Window, 3);
            d.put(Fountain, c, 0, 1);
            d.put(Ramp, (0, -4), 0, 4);
            for (p, h, k) in [(Bench, (2, -5), 3), (Kiln, (2, -4), 3), (Shelf, (2, -3), 3), (Hold, (1, -2), 4), (Galley, (-1, -1), 5), (Table, (-2, -1), 0), (Fireplace, (-2, -2), 0), (Bookcase, (-2, -3), 0), (Crate, (-1, -4), 1)] { d.put(p, h, 0, k); }
            for h in [(1, -4), (-1, -2)] { d.put(PottedTree, h, 0, 1); }
            d.floor(&ring, 1);
            // Railings round the court, but not where the ramp comes up.
            for h in &ring { for k in 0..6 { let o = (h.0 + DIRS[k].0, h.1 + DIRS[k].1); if far(o, c) == 1 && *h != (0, -5) { d.side(Rail, *h, 1, k as u8); } } }
            for h in &ring { for k in 0..6 { let o = (h.0 + DIRS[k].0, h.1 + DIRS[k].1); if far(o, c) == 3 { d.side(if k % 2 == 0 { Window } else { Wall }, *h, 1, k as u8); } } }
            for (p, h, k) in [(Bed, (2, -5), 3), (Bed, (2, -4), 3), (Bed, (2, -3), 3), (Wardrobe, (1, -2), 4), (Sofa, (0, -1), 4), (Desk, (-1, -1), 4), (Bed, (-2, -1), 0), (Globe, (-2, -3), 0)] { d.put(p, h, 1, k); }
            d.top(Roof, &ring, 1);
        }
        GateCourt => {
            let room = flower((0, -1));
            d.floor(&room, 0);
            d.side(Steps, (0, 0), 0, 1);
            d.round(&room, 0, HalfWall, HalfWall, 2);
            d.put(TideGate, (0, -1), 0, 5);
            for h in [(1, -2), (-1, -1)] { d.put(Brazier, h, 0, 1); }
            for h in [(1, -1), (-1, 0)] { d.put(StoneLamp, h, 0, 1); }
        }
        _ => {}
    }
    d.done()
}
impl Piece {
    /// What a whole building is made of. Nothing for plain pieces.
    pub fn plan(self) -> Option<&'static [Part]> {
        static ALL: OnceLock<Vec<Vec<Part>>> = OnceLock::new();
        let n = PLOTS.iter().position(|p| *p == self)?;
        Some(&ALL.get_or_init(|| PLOTS.iter().map(|p| draw(*p)).collect())[n])
    }
}
impl Part {
    /// Turned by sixths about the porch.
    fn spun(mut self, n: usize) -> Part {
        for _ in 0..n % 6 { (self.q, self.r) = (-self.r, self.q + self.r); }
        self.turn = if self.piece.edge().is_some() { (self.turn + n as u8) % 6 } else { (self.turn + 2 * n as u8) % 12 };
        self
    }
    fn target(&self) -> Target { if self.piece.edge().is_some() { Target::Edge(edge_key(self.q, self.r, self.l, self.turn as usize)) } else { Target::Tile((self.q, self.r, self.l)) } }
    fn paves(&self) -> bool { matches!(self.piece, Piece::Deck | Piece::Loft) }
}

impl World {
    /// The pieces of a building as they would stand before the player, the grid a new camp would get, and why it cannot stand there.
    fn lay_out(&self, plan: &[Part]) -> Option<(Vec<Part>, Option<Ground>, &'static str)> {
        if self.swimming { return None; }
        let land = self.on_land();
        let (at, floor) = if land { let (p, hit) = self.land_aim()?; (p, hit.map(|k| k.2)) } else { let l = self.level(); (self.aim(l)?, Some(l)) };
        let (q, r) = hex_at(at);
        // The porch turns to whoever is looking.
        let back = Self::nearest_side(-self.grid_dir(self.look().xz().normalize_or_zero(), land));
        let n = (back + 5 + self.turn as usize / 2) % 6;
        let laid = |l0: i32| -> Vec<Part> { plan.iter().map(|p| { let mut p = p.spun(n); p.q += q; p.r += r; p.l += l0; p }).collect() };
        if !land {
            let l0 = floor.unwrap();
            let v: Vec<Part> = laid(l0).into_iter().filter(|p| p.piece != Piece::Steps).collect();
            let why = self.fits(&v, l0, None);
            return Some((v, None, why));
        }
        let i = self.isle.as_ref()?;
        let base: Vec<Vec2> = laid(LAND).iter().filter(|p| p.paves() && p.l == LAND).map(|p| center(p.q, p.r)).collect();
        let hi = base.iter().map(|c| i.bed(*c).1).fold(f32::MIN, f32::max);
        let g = self.camp.unwrap_or(Ground { y0: (hi + 0.07).max(0.5) - FIRST as f32 * LEVEL_H, mid: (q, r) });
        let near = |l: i32| (g.y0 + (l - LAND) as f32 * LEVEL_H - hi).abs();
        let mut all: Vec<i32> = (LAND..=top_of(LAND)).collect();
        all.sort_by(|a, b| near(*a).total_cmp(&near(*b)));
        all.truncate(3);
        let mut tries: Vec<(Vec<Part>, &'static str)> = floor.into_iter().chain(all).map(|l| { let v = laid(l); let why = self.fits(&v, l, Some(g)); (v, why) }).collect();
        let best = tries.iter().position(|t| matches!(t.1, "" | "Not enough salvage")).unwrap_or(0);
        let (mut v, why) = tries.swap_remove(best);
        // No steps where a deck lies before the porch already.
        v.retain(|p| p.piece != Piece::Steps || !self.tiles.contains_key(&(p.q + DIRS[p.turn as usize].0, p.r + DIRS[p.turn as usize].1, p.l)));
        Some((v, self.camp.is_none().then_some(g), why))
    }
    /// A bare deck that is there already will do.
    fn paved(&self, p: &Part) -> bool { p.paves() && self.tiles.get(&(p.q, p.r, p.l)).is_some_and(|t| t.item == Item::None && !t.canopy) }
    fn fits(&self, v: &[Part], l0: i32, g: Option<Ground>) -> &'static str {
        const TAKEN: &str = "Something is already here";
        let me = hex_at(self.on_grid(self.pos.xz(), l0));
        let mut touches = false;
        for p in v {
            let k = (p.q, p.r, p.l);
            if !self.known(p.piece) { return "Find its pattern stone on an island"; }
            if p.l > top_of(l0) { return "Too high"; }
            if p.piece.edge().is_some() { if let Target::Edge(e) = p.target() { if self.edges.contains_key(&e) { return TAKEN; } } continue; }
            if !p.paves() { continue; }
            if self.tiles.contains_key(&(k.0, k.1, k.2 + 1)) || self.tiles.contains_key(&k) && !self.paved(p) { return TAKEN; }
            if p.l != l0 { continue; }
            if (p.q, p.r) == me { return "Step back a little"; }
            if self.paved(p) { touches = true; continue; }
            if let Some(g) = g {
                let why = self.bed_check(g, k, true);
                if !why.is_empty() { return why; }
            } else {
                if l0 != 0 { return "Needs deck below"; }
                touches |= DIRS.iter().any(|d| self.tiles.contains_key(&(k.0 + d.0, k.1 + d.1, 0)));
                if self.ground(center(k.0, k.1)) + DECK_Y > -0.6 { return "Too shallow here"; }
            }
        }
        if g.is_none() && !touches { return "Must touch the raft"; }
        let mut sum = FREE;
        for p in v.iter().filter(|p| !self.paved(p)) { for (a, b) in sum.iter_mut().zip(self.price(p.piece)) { *a += b; } }
        if self.afford(&sum) { "" } else { "Not enough salvage" }
    }
    pub(super) fn plan_ghosts(&self, plan: &[Part]) -> Vec<Ghost> {
        let Some((v, g, why)) = self.lay_out(plan) else { return vec![] };
        v.iter().map(|p| {
            let target = p.target();
            let mut at = self.ghost_at(target);
            if let Some(g) = g { at.y = g.y0 + (p.l - LAND) as f32 * LEVEL_H - DECK_Y; }
            Ghost { target, piece: p.piece, rot: rot_from(p.turn), ok: why.is_empty(), why, at, pose: None }
        }).collect()
    }
    /// Raises the whole building at once.
    pub(super) fn raise(&mut self, plan: &[Part]) {
        let Some((v, g, why)) = self.lay_out(plan) else { return };
        if !why.is_empty() { self.event("deny", why); return; }
        let todo: Vec<Part> = v.into_iter().filter(|p| !self.paved(p)).collect();
        if g.is_some() { self.camp = g; }
        let glaze = self.glaze;
        for p in &todo {
            self.pay(&self.price(p.piece));
            let k = (p.q, p.r, p.l);
            match p.target() {
                Target::Edge(e) => { self.open.remove(&e); self.edges.insert(e, p.piece.edge().unwrap()); self.glazes.insert(e, glaze); }
                Target::Tile(_) if p.paves() => { self.tiles.insert(k, Tile { glaze, ..Tile::new(Item::None) }); }
                Target::Tile(_) => if let Some(t) = self.tiles.get_mut(&k) {
                    if let Some(r) = p.piece.roof() { (t.canopy, t.roof) = (true, r); }
                    else if let Some(i) = p.piece.item() { (t.item, t.rot, t.grow) = (i, rot_from(p.turn), 0.0); t.bag = (i.slots() > 0).then(|| Bag::new(i.slots())); }
                },
            }
        }
        // Things come down before the roof over them.
        let (roofs, rest): (Vec<Part>, Vec<Part>) = todo.iter().copied().partition(|p| p.piece.roof().is_some());
        let at = rest.iter().position(|p| !p.paves() && p.piece.edge().is_none()).unwrap_or(rest.len());
        self.undo.push(rest[..at].iter().chain(&roofs).chain(&rest[at..]).map(|p| (p.target(), p.piece)).collect());
        if self.undo.len() > 30 { self.undo.remove(0); }
        self.rev += 1;
        self.settle();
        self.drop_loose();
        self.event("build", "");
        self.event("heart", format!("{} raised", self.plan_name()));
    }
    fn plan_name(&self) -> &'static str { match PIECES[self.piece].0 { Piece::Cabin => "Cabin", Piece::Longhouse => "Longhouse", Piece::Watchtower => "Watchtower", Piece::Workshop => "Workshop", Piece::GardenHouse => "Garden house", Piece::Pier => "Pier", Piece::Yard => "Walled yard", Piece::CourtHall => "Courtyard hall", _ => "Gate court" } }
    /// What a whole building costs.
    pub(super) fn plan_price(&self, plan: &[Part]) -> Cost {
        let mut sum = FREE;
        if !self.rules.gratis { for p in plan { for (a, b) in sum.iter_mut().zip(p.piece.cost()) { *a += b; } } }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::camp::tests::settler;
    const DT: f32 = 1.0 / 60.0;
    #[test]
    fn plans_hold_together() {
        for p in PLOTS {
            let v = p.plan().unwrap();
            let has = |q: i32, r: i32, l: i32| v.iter().any(|p| p.paves() && (p.q, p.r, p.l) == (q, r, l));
            let mut seen = BTreeSet::new();
            for x in v {
                let slot = match x.target() { Target::Tile(k) => (k.0, k.1, k.2, if x.paves() { 10 } else if x.piece.roof().is_some() { 11 } else { 12 }), Target::Edge(e) => e };
                assert!(seen.insert(slot), "{p:?}: two things in one place, {x:?}");
                assert!(has(x.q, x.r, x.l), "{p:?}: nothing under {x:?}");
                assert!(x.l == 0 || !x.paves() || has(x.q, x.r, x.l - 1), "{p:?}: {x:?} hangs in the air");
                assert_eq!(x.piece.lock(), 0);
                if x.piece == Piece::Ramp || x.piece.roof().is_some() { assert!(!has(x.q, x.r, x.l + 1), "{p:?} {x:?}"); }
            }
            assert!(has(0, 0, 0));
            println!("{p:?}: {} pieces", v.len());
        }
    }
    #[test]
    fn a_building_goes_up_and_comes_down() {
        for p in PLOTS {
            let mut w = settler(Biome::Highmeadow);
            w.rules.gratis = true;
            w.piece = PIECES.iter().position(|x| x.0 == p).unwrap();
            let isle = w.isle.as_ref().unwrap();
            let half = isle.half;
            // Look for a place with room, the way a player would.
            let mut ok = false;
            'look: for a in -14..=14 { for b in -14..=14 { for t in 0..3 {
                let l = vec2(a as f32, b as f32) * 5.0;
                let i = w.isle.as_ref().unwrap();
                if l.length() > half - 10.0 || i.land(l) < 0.8 { continue; }
                let o = i.out(l);
                (w.pos, w.yaw, w.pitch) = (vec3(o.x, w.ground(o), o.y), t as f32 * 2.1, -0.35);
                w.eye_y = w.pos.y + EYE;
                if w.ghost().is_some_and(|g| g.ok) { ok = true; break 'look; }
            }}}
            assert!(ok, "{p:?} fits nowhere");
            let (tiles, had) = (w.tiles.len(), w.stock());
            let laid = w.ghosts();
            w.place();
            assert!(w.tiles.len() > tiles + 4, "{p:?} {:?}", w.events);
            for g in &laid { match g.target { Target::Tile(k) => assert!(w.tiles.contains_key(&k)), Target::Edge(e) => assert!(w.edges.contains_key(&e)) } }
            assert_eq!(w.edges.len(), laid.iter().filter(|g| matches!(g.target, Target::Edge(_))).count());
            // Up the steps and through the door.
            if !matches!(p, Piece::Pier | Piece::Yard | Piece::GateCourt) {
                let (Target::Tile(porch), Some(door)) = (laid[0].target, laid.iter().find(|g| matches!(g.piece, Piece::Door | Piece::Arch))) else { panic!() };
                let Target::Edge(e) = door.target else { panic!() };
                w.open.insert(e);
                let (a, m) = (w.spot(porch.0, porch.1, porch.2), w.edge_at(&e));
                let d = (m - a).normalize();
                let s = a - d * 3.6;
                w.pos = vec3(s.x, w.ground(s).max(w.floor_y(porch.2) - 2.6), s.y);
                w.yaw = (-d.x).atan2(-d.y);
                w.tool = 0;
                let floor = w.floor_y(porch.2);
                for _ in 0..240 { w.step(DT, &Input { mz: 1.0, ..Default::default() }); if (w.pos.xz() - m).dot(d) > 0.7 { break; } }
                assert!((w.pos.xz() - m).dot(d) > 0.6 && (w.pos.y - floor).abs() < 0.3, "{p:?}: stuck at {:?}, floor {floor}, ground {}", w.pos, w.ground(s));
            }
            w.pos = { let i = w.isle.as_ref().unwrap(); let o = i.out(Vec2::ZERO); vec3(o.x, 30.0, o.y) };
            w.undo();
            println!("ok: {p:?} tiles {tiles} now {} edges {} stock same {} {:?}", w.tiles.len(), w.edges.len(), w.stock() == had, w.events.iter().map(|e| e.text.to_string()).collect::<Vec<_>>());
            assert_eq!((w.tiles.len(), w.edges.len()), (tiles, 0), "{p:?}");
        }
    }
    #[test]
    fn a_cabin_floats_too() {
        let mut w = World::new(7);
        w.isle = None; w.fixed = true; w.stacks.clear(); w.salvage.clear();
        w.rich();
        for _ in 0..3 { w.rich(); }
        (w.tool, w.piece) = (2, PIECES.iter().position(|x| x.0 == Piece::Cabin).unwrap());
        (w.pos, w.pitch) = (vec3(0.0, 0.0, 2.0), -0.45);
        w.yaw = std::f32::consts::PI;
        w.eye_y = EYE;
        let had = w.decks();
        let g = w.ghost().unwrap();
        if g.why == "Not enough salvage" { w.rules.gratis = true; }
        assert!(w.ghost().unwrap().ok, "{}", g.why);
        w.place();
        assert!(w.decks() >= had + 4 && w.tiles.values().any(|t| t.item == Item::Bed));
    }
    #[test]
    fn the_tower_can_be_climbed() {
        let mut w = World::new(7);
        w.isle = None; w.fixed = true; w.stacks.clear(); w.salvage.clear();
        w.rules.gratis = true;
        for p in Piece::Watchtower.plan().unwrap() {
            let k = (p.q, p.r + 9, p.l);
            match p.piece {
                _ if p.paves() => { w.tiles.insert(k, Tile::new(Item::None)); }
                x if x.edge().is_some() => { w.edges.insert(edge_key(k.0, k.1, k.2, p.turn as usize), x.edge().unwrap()); }
                _ => {}
            }
        }
        // To the first ladder, up, across, to the second, up.
        let c = |q: i32, r: i32| center(q, r + 9);
        let at = c(1, -2);
        w.pos = vec3(at.x, 0.0, at.y);
        let go = |w: &mut World, to: Vec2| for _ in 0..200 { let v = to - w.pos.xz(); if v.length() < 0.25 { break; } w.yaw = (-v.x).atan2(-v.y); w.step(DT, &Input { mz: 1.0, ..Default::default() }); };
        go(&mut w, c(0, -2));
        assert!((w.pos.y - LEVEL_H).abs() < 0.2, "first floor: {:?}", w.pos);
        go(&mut w, c(0, -1));
        go(&mut w, c(-1, -1));
        go(&mut w, c(-1 + DIRS[5].0, -1 + DIRS[5].1));
        assert!((w.pos.y - 2.0 * LEVEL_H).abs() < 0.2, "top: {:?}", w.pos);
    }
}
