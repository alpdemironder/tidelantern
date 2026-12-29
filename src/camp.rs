//! Building on land. An island's camp uses the raft's own pieces on its own hex grid, fixed to the island.
//! While the island is in sight its decks lie in `World::tiles` with the raft's, on levels from `LAND` up; otherwise in `World::camps`.
use super::*;

/// Levels from here on are on land: `LAND` is the lowest floor of a camp.
pub const LAND: i32 = 50;
/// Floors above the lowest one.
const STOREYS: i32 = 10;
/// The first deck lies this many floors up, so that others can go lower.
pub(super) const FIRST: i32 = 3;
/// How far steps reach out from their edge, and how fast they fall.
pub const STEPS: f32 = 2.4;
pub const STEEP: f32 = 0.9;
/// How deep a deck may be dug in, and how high it may stand on posts.
const DUG: f32 = 1.6;
const POSTS: f32 = 7.0;

/// Top level of the raft or of a camp, whichever a level belongs to.
pub fn top_of(l: i32) -> i32 { if is_loose(l) { l } else if l >= LAND { LAND + STOREYS } else { MAX_LEVEL } }
/// Turns are counted in steps of 30 degrees; `Tile::rot` keeps the six sides first and the half steps after them.
pub fn rot_from(a: u8) -> u8 { let a = a % 12; if a % 2 == 0 { a / 2 } else { a / 2 + 6 } }
pub fn steps_of(rot: u8) -> u8 { let r = rot % 12; if r < 6 { r * 2 } else { (r - 6) * 2 + 1 } }

/// Where a camp's grid lies: height of level `LAND` above the sea, and the hex copies turn about.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Ground { pub y0: f32, pub mid: (i32, i32) }
#[derive(Clone, Serialize, Deserialize)]
pub struct Camp {
    /// None where only loose pieces stand.
    #[serde(default)]
    pub ground: Option<Ground>,
    /// When it was last looked after, in days.
    pub seen: f32,
    pub tiles: Vec<(Key, Tile)>,
    pub edges: Vec<(EdgeKey, EdgeKind)>,
    #[serde(default)]
    pub glazes: Vec<(EdgeKey, u8)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loose: Vec<(i32, Pose)>,
}
impl Camp {
    /// Drops what cannot be right in a damaged save.
    pub fn sound(mut self) -> Camp {
        let ok = |q: i32, r: i32, l: i32| q.abs() < 90 && r.abs() < 90 && ((LAND..=top_of(LAND) + 1).contains(&l) || l >= LOOSE);
        self.tiles.retain(|(k, _)| ok(k.0, k.1, k.2));
        self.edges.retain(|(e, _)| ok(e.0, e.1, e.2) && e.3 < 3);
        self.loose = pair(std::mem::take(&mut self.loose), &mut self.tiles, &mut self.edges, true);
        self.tiles.truncate(3000);
        self.edges.truncate(6000);
        for (_, t) in &mut self.tiles { t.sound(); }
        self.ground = self.ground.filter(|g| g.y0.is_finite());
        self
    }
}
impl Tile {
    pub fn sound(&mut self) {
        self.rot %= 12;
        if self.item.slots() == 0 { self.bag = None; } else { let n = self.item.slots(); let b = self.bag.get_or_insert_with(Bag::default); b.0.retain(|x| (x.0 as usize) < THINGS && x.1 >= 0); b.resize(n); }
    }
}

impl World {
    // ---- where things are -------------------------------------------------------
    pub fn decks(&self) -> usize { self.tiles.keys().filter(|k| (0..LAND).contains(&k.2)).count() }
    /// The player is on an island, or in the air above one.
    pub fn on_land(&self) -> bool {
        if self.swimming || self.boat != 0 { return false; }
        if self.ashore { return true; }
        let (q, r) = hex_at(self.pos.xz());
        self.isle.is_some() && !self.grounded && !(0..=MAX_LEVEL).any(|l| self.tiles.contains_key(&(q, r, l))) && self.ground(self.pos.xz()) > -DECK_Y - 1.0
    }
    /// From the raft's frame to the grid a level belongs to.
    pub fn on_grid(&self, p: Vec2, l: i32) -> Vec2 { if l < LAND { p } else { self.isle.as_ref().map_or(p, |i| i.to(p)) } }
    pub fn off_grid(&self, p: Vec2, l: i32) -> Vec2 { if l < LAND { p } else { self.isle.as_ref().map_or(p, |i| i.out(p)) } }
    pub(super) fn grid_dir(&self, d: Vec2, land: bool) -> Vec2 { if land { self.isle.as_ref().map_or(d, |i| spin(d, i.rot)) } else { d } }
    /// Middle of a hex in the raft's frame.
    pub fn spot(&self, q: i32, r: i32, l: i32) -> Vec2 { self.off_grid(self.mid(q, r, l), l) }
    /// Height of a floor in the raft's frame.
    pub fn floor_y(&self, l: i32) -> f32 { if is_loose(l) { self.loose.get(&l).map_or(-900.0, |p| p[1] - if l < 0 { 0.0 } else { DECK_Y }) } else if l < LAND { l as f32 * LEVEL_H } else { self.camp.map_or(-900.0, |c| c.y0) + (l - LAND) as f32 * LEVEL_H - DECK_Y } }
    pub(super) fn edge_at(&self, e: &EdgeKey) -> Vec2 { self.off_grid(self.loose.get(&e.2).map_or_else(|| edge_mid(e), |p| vec2(p[0], p[2])), e.2) }
    pub(super) fn edge_out(&self, e: &EdgeKey) -> Vec2 { self.off_dir(self.loose.get(&e.2).map_or_else(|| dir_vec(e.3 as usize), |p| yaw_out(p[3])), e.2) }
    /// Which way steps lead from their edge, on their own grid: away from the deck.
    pub fn steps_out(&self, e: &EdgeKey) -> Vec2 { let d = dir_vec(e.3 as usize); if self.tiles.contains_key(&(e.0, e.1, e.2)) { d } else { -d } }
    /// Every hex over a place: of the raft, and of the camp.
    pub(super) fn column(&self, p: Vec2) -> Vec<Key> {
        let (q, r) = hex_at(p);
        let mut v: Vec<Key> = (0..=MAX_LEVEL).map(|l| (q, r, l)).collect();
        if self.camp.is_some() { let (q, r) = hex_at(self.on_grid(p, LAND)); v.extend((LAND..=top_of(LAND)).map(|l| (q, r, l))); }
        v
    }
    /// The player stands on this floor, or on ground about as high.
    pub(super) fn beside(&self, l: i32) -> bool { (l >= LAND) == self.on_land() && (self.floor_y(l) - self.pos.y).abs() < 1.3 }
    /// Crates and stations on this level are the ones at hand.
    pub fn at_hand(&self, l: i32) -> bool { !self.swimming && (l >= LAND) == self.on_land() }
    pub fn flow_at(&self, l: i32) -> f32 { if l >= LAND { self.flow_land } else { self.flow } }

    // ---- choosing a spot ----------------------------------------------------------
    /// The grid the camp has, or would have if it began on this hex.
    fn ground_for(&self, q: i32, r: i32) -> Ground {
        self.camp.unwrap_or_else(|| {
            let hi = self.isle.as_ref().map_or(0.0, |i| i.bed(center(q, r)).1);
            Ground { y0: (hi + 0.07).max(0.5) - FIRST as f32 * LEVEL_H, mid: (q, r) }
        })
    }
    pub(super) fn ghost_at(&self, t: Target) -> Vec3 {
        let (c, q, r, l) = match t { Target::Tile(k) => (center(k.0, k.1), k.0, k.1, k.2), Target::Edge(e) => (edge_mid(&e), e.0, e.1, e.2) };
        let p = self.off_grid(c, l);
        let y = if l < LAND { self.floor_y(l) } else { self.ground_for(q, r).y0 + (l - LAND) as f32 * LEVEL_H - DECK_Y };
        vec3(p.x, y, p.y)
    }
    /// The floor a deck on bare ground would take: level with its neighbours where the ground allows.
    fn land_level(&self, q: i32, r: i32) -> i32 {
        let (Some(i), Some(g)) = (&self.isle, self.camp) else { return LAND + FIRST };
        let (lo, hi) = i.bed(center(q, r));
        let floor = |l: i32| g.y0 + (l - LAND) as f32 * LEVEL_H;
        DIRS.iter().flat_map(|d| (LAND..=top_of(LAND)).map(move |l| (q + d.0, r + d.1, l))).filter(|k| self.tiles.contains_key(k)).map(|k| k.2)
            .filter(|l| hi <= floor(*l) + DUG && floor(*l) - lo <= POSTS).min_by(|a, b| (floor(*a) - hi).abs().total_cmp(&(floor(*b) - hi).abs()))
            .unwrap_or_else(|| (LAND..=top_of(LAND)).find(|l| floor(*l) >= (hi - 0.5).max(0.45)).unwrap_or(top_of(LAND) + 1))
    }
    /// Why a deck cannot stand there on the ground; an empty string if it can, nothing if it would rest on another deck.
    pub(super) fn ground_check(&self, k: Key, piece: Piece) -> Option<&'static str> {
        if self.tiles.contains_key(&(k.0, k.1, k.2 - 1)) { return None; }
        if piece == Piece::Loft { return Some("Needs deck below"); }
        Some(self.bed_check(self.ground_for(k.0, k.1), k, false))
    }
    /// Why a deck cannot stand on the ground of a given grid. A whole building clears trees and stones out of its way.
    pub(super) fn bed_check(&self, g: Ground, k: Key, clears: bool) -> &'static str {
        let Some(i) = &self.isle else { return "Needs an island" };
        let c = center(k.0, k.1);
        let (lo, hi) = i.bed(c);
        let floor = g.y0 + (k.2 - LAND) as f32 * LEVEL_H;
        let raft = self.tiles.keys().any(|t| t.2 == 0 && self.spot(t.0, t.1, 0).distance(i.out(c)) < 2.0 * R);
        if (LAND..=top_of(LAND)).any(|l| l != k.2 && (l - k.2).abs() < 2 && self.tiles.contains_key(&(k.0, k.1, l))) { "Something is already here" }
            else if hi < -3.5 { "Too deep here" }
            else if hi > floor + DUG { "The ground is too steep here" }
            else if floor - lo > POSTS { "Too far above the ground" }
            else if floor < 0.4 { "Too close to the water" }
            else if raft { "Too close to the raft" }
            else if i.house_at(c).is_some() || i.houses.iter().any(|h| h.at.xz().distance(c) < h.reach + 1.2) { "An old house stands here" }
            else if if clears { i.props.iter().any(|p| (p.id == 0 || matches!(p.kind, PropKind::TideGate | PropKind::Tower | PropKind::Chest)) && p.hp > 0 && p.pos.xz().distance(c) < 1.8 + if p.kind == PropKind::TideGate { 2.4 } else { p.kind.radius() }) } else { i.cluttered(c) } { "Clear this spot first" }
            else { "" }
    }
    /// Where the player looks on land: the place on the camp's grid, and the deck there, if it is one.
    pub(super) fn land_aim(&self) -> Option<(Vec2, Option<Key>)> {
        let (e, d) = (self.eye(), self.look());
        let flat = d.xz().length();
        let mut was = e.y;
        for n in 1..110 {
            let t = n as f32 * 0.08;
            if flat * t > 5.0 { break; }
            let p = e + d * t;
            let g = self.on_grid(p.xz(), LAND);
            if self.camp.is_some() {
                let (q, r) = hex_at(g);
                let hit = (LAND..=top_of(LAND)).map(|l| (q, r, l)).find(|k| self.tiles.get(k).is_some_and(|t| { let y = self.surface(k, t, p.xz()); was >= y && p.y < y }));
                if hit.is_some() { return Some((g, hit)); }
            }
            if p.y <= self.ground(p.xz()) { return Some((g, None)); }
            was = p.y;
        }
        if d.y > 0.6 { return None; }
        // Looking out: a little way ahead, on the floor the player stands on.
        let p = e.xz() + d.xz().normalize_or_zero() * 4.4;
        let g = self.on_grid(p, LAND);
        let (q, r) = hex_at(g);
        let near = (LAND..=top_of(LAND)).map(|l| (q, r, l)).filter(|k| self.tiles.contains_key(k)).min_by(|a, b| (self.floor_y(a.2) - self.pos.y).abs().total_cmp(&(self.floor_y(b.2) - self.pos.y).abs()));
        Some((g, near.filter(|k| (self.floor_y(k.2) - self.pos.y).abs() < 1.5)))
    }
    pub(super) fn point_ashore(&self, piece: Piece) -> Option<Target> {
        let (p, hit) = self.land_aim()?;
        let (q, r) = hex_at(p);
        if piece == Piece::Deck {
            let plain = |l: i32| (q, r, l);
            // On an existing floor the nearest free place beside it is meant.
            let l = hit.map(|k| k.2).or_else(|| { let l = self.land_level(q, r); self.tiles.contains_key(&plain(l)).then_some(l) });
            let Some(l) = l else { return Some(Target::Tile(plain(self.land_level(q, r)))) };
            let mut best: Option<(f32, Key)> = None;
            for dq in -2..=2i32 { for dr in -2..=2i32 {
                let (a, b) = (q + dq, r + dr);
                if !DIRS.iter().any(|d| self.tiles.contains_key(&(a + d.0, b + d.1, l))) { continue; }
                let k = (a, b, self.land_level(a, b));
                if !matches!(self.check(piece, Target::Tile(k)), "" | "Not enough salvage") { continue; }
                let d = center(a, b).distance(p);
                if best.is_none_or(|x| d < x.0) { best = Some((d, k)); }
            }}
            return best.filter(|b| b.0 < 2.6).map(|b| Target::Tile(b.1));
        }
        let k = match hit { Some(k) => k, None if matches!(piece, Piece::Dismantle | Piece::Glaze) => return None, None => (q, r, self.land_level(q, r)) };
        let v = p - center(k.0, k.1);
        let side = Self::nearest_side(v);
        let e = edge_key(k.0, k.1, k.2, side);
        Some(match piece {
            _ if piece.edge().is_some() => Target::Edge(e),
            Piece::Loft if hit.is_some() => Target::Tile((k.0, k.1, k.2 + 1)),
            Piece::Dismantle | Piece::Glaze if v.dot(dir_vec(side)) > APO - 0.45 && self.edges.contains_key(&e) => Target::Edge(e),
            _ => Target::Tile(k),
        })
    }
    /// The hex a wall is being put round, and which of its sides the wall is on.
    pub(super) fn aimed_hex(&self, e: EdgeKey) -> (i32, i32, usize) {
        let k = e.3 as usize;
        let (a, b) = ((e.0, e.1, k), (e.0 + DIRS[k].0, e.1 + DIRS[k].1, k + 3));
        let p = if e.2 >= LAND { self.land_aim().map(|x| x.0) } else { self.aim(e.2) }.unwrap_or(center(a.0, a.1));
        if center(a.0, a.1).distance(p) <= center(b.0, b.1).distance(p) { a } else { b }
    }

    // ---- turning --------------------------------------------------------------------
    /// The thing in view that a turn would apply to, while building: only when the piece in hand has no place there.
    pub fn turnable(&self) -> Option<Target> {
        let p = PIECES[self.piece].0;
        if self.tool != 2 { return None; }
        let turns = p.edge().is_some() || p.item().is_some_and(|i| !i.fixed());
        if turns && self.ghost().is_some_and(|g| g.ok || g.why == "Not enough salvage") { return None; }
        let t = self.point(Piece::Dismantle)?;
        match t {
            Target::Edge(e) => is_loose(e.2),
            Target::Tile(k) if is_loose(k.2) => self.tiles.get(&k).is_some_and(|t| !t.item.hung()),
            Target::Tile(k) => p.edge().is_none() && self.tiles.get(&k).is_some_and(|t| !t.item.fixed()),
        }.then_some(t)
    }
    /// Turns what already stands there.
    pub fn turn_placed(&mut self, back: bool, notch: u8) {
        let Some(t) = self.turnable() else { return };
        let l = match t { Target::Tile(k) => k.2, Target::Edge(e) => e.2 };
        if let Some(o) = self.loose.get_mut(&l) { let by = TICK * notch.clamp(1, 18) as f32; o[3] = (o[3] + if back { -by } else { by }) % std::f32::consts::TAU; }
        else if let Target::Tile(k) = t {
            let t = self.tiles.get_mut(&k).unwrap();
            let by = if t.item == Item::Ramp { 2 } else { 1 };
            t.rot = rot_from(steps_of(t.rot) + if back { 12 - by } else { by });
        }
        self.rev += 1;
        self.event("turn", "");
    }
    /// Turns the piece in hand.
    pub fn turn_piece(&mut self, back: bool) {
        if self.freely() { let by = self.notch.clamp(1, 18); self.turn = (self.turn + if back { 72 - by } else { by }) % 72; return; }
        let p = PIECES[self.piece].0;
        let by = if p.edge().is_some() || p == Piece::Ramp || p.plan().is_some() { 2 } else { 1 };
        self.turn = (self.turn + if back { 12 - by } else { by }) % 12;
    }

    // ---- keeping a camp ---------------------------------------------------------------
    /// Before the first deck goes down.
    pub(super) fn break_ground(&mut self, k: Key) { if self.camp.is_none() { self.camp = Some(self.ground_for(k.0, k.1)); } }
    /// After decks came or went: digs the ground, clears it, and keeps the builder on top.
    pub(super) fn settle(&mut self) {
        let base: Vec<(Vec2, f32)> = self.tiles.keys().filter(|k| (LAND..LOOSE).contains(&k.2) && !self.tiles.contains_key(&(k.0, k.1, k.2 - 1))).map(|k| (center(k.0, k.1), self.floor_y(k.2) + DECK_Y)).collect();
        if base.is_empty() {
            self.camp = None;
            self.edges.retain(|e, _| !(LAND..LOOSE).contains(&e.2));
            self.glazes.retain(|e, _| !(LAND..LOOSE).contains(&e.2));
        }
        if let Some(i) = &mut self.isle { i.carve(base); i.clear_built(); }
    }
    /// Whoever builds the floor they stand on comes up with it.
    pub(super) fn step_up(&mut self, k: Key) {
        let f = self.floor_y(k.2);
        if self.on_land() && hex_at(self.on_grid(self.pos.xz(), LAND)) == (k.0, k.1) && self.pos.y < f && f - self.pos.y < 2.2 { self.pos.y = f; }
    }
    fn pack_camp(&self) -> Option<(Cell, Camp)> {
        let i = self.isle.as_ref().filter(|_| self.settled())?;
        Some((i.cell, Camp {
            ground: self.camp, seen: self.time, loose: self.loose.range(LOOSE..).map(|(l, p)| (*l, *p)).collect(),
            tiles: self.tiles.iter().filter(|(k, _)| k.2 >= LAND).map(|(k, t)| (*k, t.clone())).collect(),
            edges: self.edges.iter().filter(|(k, _)| k.2 >= LAND).map(|(k, t)| (*k, *t)).collect(),
            glazes: self.glazes.iter().filter(|(k, _)| k.2 >= LAND).map(|(k, t)| (*k, *t)).collect(),
        }))
    }
    pub(super) fn all_camps(&self) -> Vec<(Cell, Camp)> { self.pack_camp().into_iter().chain(self.camps.iter().map(|(c, k)| (*c, k.clone()))).collect() }
    /// Cells of the chart where something has been built.
    pub fn camp_cells(&self) -> Vec<Cell> { self.isle.as_ref().filter(|_| self.settled()).map(|i| i.cell).into_iter().chain(self.camps.keys().copied()).collect() }
    /// Leaves the island in sight behind, camp and all.
    pub fn drop_isle(&mut self) {
        if let Some(i) = self.isle.as_ref().filter(|i| !i.strokes().is_empty()) { self.mined.insert(i.cell, crate::island::dig::written(i.strokes())); }
        self.kegs.clear();
        self.chips.clear();
        if let Some((c, k)) = self.pack_camp() {
            self.camps.insert(c, k);
            self.camp = None;
            self.loose.retain(|l, _| *l < LAND);
            self.tiles.retain(|k, _| k.2 < LAND);
            self.edges.retain(|k, _| k.2 < LAND);
            self.glazes.retain(|k, _| k.2 < LAND);
            self.open.retain(|k| k.2 < LAND);
            self.undo.clear();
            if self.chest.is_some_and(|k| k.2 >= LAND) { self.chest = None; }
            self.rev += 1;
        }
        self.isle = None;
    }
    /// Sets up the camp of the island that has just come up. Water and crops went on without anyone there.
    pub(super) fn pitch_camp(&mut self) {
        let Some(c) = self.isle.as_ref().and_then(|i| self.camps.remove(&i.cell)) else { return };
        let secs = if self.net.role == Role::Guest { 0.0 } else { ((self.time - c.seen) * self.day_len()).clamp(0.0, 9000.0) };
        self.camp = c.ground;
        self.loose.extend(c.loose);
        for (k, mut t) in c.tiles {
            match t.item { Item::Still => t.grow = (t.grow + secs / 28.0).min(3.0), Item::Planter => t.grow = (t.grow + secs / 80.0).min(1.0), Item::Garden => t.grow = (t.grow + secs / 150.0).min(1.0), _ => {} }
            self.tiles.insert(k, t);
        }
        self.edges.extend(c.edges);
        self.glazes.extend(c.glazes);
        self.rev += 1;
        self.settle();
        self.drop_loose();
    }
    /// The levellest open ground of the island, on its own grid.
    pub fn level_spot(&self) -> Option<(i32, i32)> {
        let i = self.isle.as_ref()?;
        let mut best = (3.0, None);
        for q in -30..=30 { for r in -30..=30 {
            let c = center(q, r);
            if c.length() > i.half - 20.0 { continue; }
            let around: Vec<Vec2> = std::iter::once((q, r)).chain([1, 2].into_iter().flat_map(|n| DIRS.iter().map(move |d| (q + n * d.0, r + n * d.1)))).map(|k| center(k.0, k.1)).collect();
            if around.iter().any(|c| i.cluttered(*c) || i.bed(*c).0 < 0.8) { continue; }
            let (lo, hi) = around.iter().map(|c| i.bed(*c)).fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
            if hi - lo < best.0 { best = (hi - lo, Some((q, r))); }
        }}
        best.1
    }
    /// Test hook: a small homestead on the levellest ground. Gives its middle in the raft's frame.
    pub fn homestead(&mut self) -> Option<Vec3> {
        let (q, r) = self.level_spot()?;
        self.camp = Some(self.ground_for(q, r));
        let l = LAND + FIRST;
        let put = |w: &mut World, dq: i32, dr: i32, item: Item, rot: u8, roof: Option<u8>| { let mut t = Tile::new(item); t.rot = rot; if let Some(n) = roof { t.canopy = true; t.roof = n; } t.sound(); t.grow = 1.0; w.tiles.insert((q + dq, r + dr, l), t); };
        for (dq, dr, item, rot, roof) in [(0, 0, Item::Bed, 0, Some(3)), (1, 0, Item::Shelf, 3, Some(3)), (0, 1, Item::Bench, 4, Some(4)), (1, -1, Item::None, 0, None), (0, -1, Item::Campfire, 0, None), (-1, 0, Item::Table, 0, None), (-1, 1, Item::Garden, 0, None), (-1, -1, Item::Chair, 7, None),
            (-2, 0, Item::Fountain, 0, None), (-2, 1, Item::FlowerBed, 0, None), (1, -2, Item::LampPost, 0, None), (0, -2, Item::Chair, 1, None), (2, -2, Item::Statue, 5, None), (-1, 2, Item::Garden, 0, None), (-2, 2, Item::None, 0, None), (2, -1, Item::FlowerBed, 0, None)] { put(self, dq, dr, item, rot, roof); }
        let house = [(q, r), (q + 1, r), (q, r + 1)];
        let keys: Vec<Key> = self.tiles.keys().filter(|k| k.2 == l).copied().collect();
        for k in keys { for side in 0..6 {
            let n = (k.0 + DIRS[side].0, k.1 + DIRS[side].1);
            let (home, next) = (house.contains(&(k.0, k.1)), house.contains(&n));
            let open = !self.tiles.contains_key(&(n.0, n.1, l));
            let kind = if home && !next { if (k.0, k.1) == (q, r) && side == 4 { EdgeKind::Door } else if side % 2 == 1 { EdgeKind::Window } else { EdgeKind::StoneWall } }
                else if open && !home { if (k.0, k.1) == (q + 1, r - 2) && side == 4 { EdgeKind::Steps } else if (k.0, k.1) == (q - 2, r) && side == 3 { EdgeKind::Gate } else { EdgeKind::Picket } } else { continue };
            self.edges.entry(edge_key(k.0, k.1, l, side)).or_insert(kind);
        }}
        self.rev += 1;
        self.settle();
        let c = self.spot(q, r, l);
        Some(vec3(c.x, self.floor_y(l), c.y))
    }
    /// Pushes the raft off land that was not there when the game was saved.
    pub(super) fn float_free(&mut self) {
        let mut moved = false;
        for _ in 0..200 {
            let Some(at) = self.isle.as_ref().map(|i| i.at) else { break };
            if self.grounding(self.place, self.course).0 <= 0.6 { break; }
            self.place += (self.place - at).normalize_or(Vec2::Y) * 1.5;
            moved = true;
        }
        if moved { if let Some(i) = &mut self.isle { i.pos = spin(i.at - self.place, -self.course); } }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn run(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as u32 { w.step(DT, i); } }
    /// Stands on open ground of a great island with a full pack.
    pub fn settler(biome: Biome) -> World {
        let mut w = World::new(7);
        // A real place on the chart, so that friends find it too.
        let seed = w.seed;
        let site = (-9..=9).flat_map(|x| (-9..=9).map(move |y| (x, y))).filter_map(|c| chart::site(seed, c)).find(|s| matches!(s.what, Place::Isle(b) if b == biome)).unwrap();
        w.place = site.at + vec2(biome.half() + 12.0, 0.0);
        w.anchored = true;
        run(&mut w, 0.5, &Input::default());
        assert_eq!(w.isle.as_ref().unwrap().biome, biome);
        w.patterns = 7;
        w.rich();
        w.isle.as_mut().unwrap().beasts.clear();
        let k = w.level_spot().expect("level ground");
        let p = w.spot(k.0, k.1, LAND);
        w.pos = vec3(p.x, w.ground(p) + 0.01, p.y);
        w.ashore = true;
        w.grounded = true;
        w.tool = 2;
        w.pitch = -0.8;
        run(&mut w, 0.3, &Input::default());
        assert!(w.ashore && w.on_land());
        w
    }
    fn put(w: &mut World, p: Piece) -> Result<(), String> {
        w.piece = PIECES.iter().position(|x| x.0 == p).unwrap();
        w.events.clear();
        w.place();
        if w.events.iter().any(|e| e.kind == "build") { Ok(()) } else { Err(format!("{p:?}: {:?} {:?}", w.events, w.ghost().map(|g| (g.why, g.at)))) }
    }
    fn land_decks(w: &World) -> usize { w.tiles.keys().filter(|k| k.2 >= LAND).count() }

    #[test]
    fn a_house_rises_on_every_great_island() {
        for biome in BIG {
            let mut w = settler(biome);
            let raft = w.decks();
            put(&mut w, Piece::Deck).unwrap();
            assert_eq!((land_decks(&w), w.decks()), (1, raft));
            let c = w.camp.unwrap();
            // The ground gives way under the deck.
            let i = w.isle.as_ref().unwrap();
            assert!(i.local(center(c.mid.0, c.mid.1)) <= w.floor_y(LAND + 3) + DECK_Y - 0.1);
            // More decks grow round it.
            for k in 0..8 { w.yaw = k as f32 * 0.8; let _ = put(&mut w, Piece::Deck); }
            assert!(land_decks(&w) >= 5, "{biome:?}: {}", land_decks(&w));
            // Onto the first deck, and a wall, a gate and a roof there.
            let s = w.spot(c.mid.0, c.mid.1, LAND);
            w.pos = vec3(s.x, w.floor_y(LAND + 3), s.y);
            w.pitch = -0.9;
            run(&mut w, 0.4, &Input::default());
            assert!((w.pos.y - w.floor_y(LAND + 3)).abs() < 0.05 && w.on_land() && w.ashore, "{} {}", w.pos.y, w.floor_y(LAND + 3));
            for (n, p) in [Piece::Wall, Piece::Gate, Piece::StoneWall, Piece::Picket].into_iter().enumerate() { w.yaw = n as f32 * 1.0472; w.pitch = -1.0; put(&mut w, p).unwrap(); }
            assert_eq!(w.edges.keys().filter(|e| e.2 >= LAND).count(), 4);
        }
    }
    #[test]
    fn the_small_map_shows_what_lies_around() {
        let mut w = settler(Biome::Highmeadow);
        put(&mut w, Piece::Deck).unwrap();
        w.course = 0.7;
        let m = w.around_me();
        assert_eq!((m["camp"].as_array().unwrap().len(), m["raft"].as_array().unwrap().len()), (1, w.decks()));
        // North and east as on the chart, whichever way the raft lies.
        let at = |v: &serde_json::Value| vec2(v[0].as_f64().unwrap() as f32, v[1].as_f64().unwrap() as f32);
        let want = w.isle.as_ref().unwrap().pos - w.pos.xz();
        assert!(at(&m["isle"][1]).distance(spin(want, 0.7)) < 0.2);
        let (half, n, cells) = w.isle.as_ref().unwrap().relief();
        assert_eq!((half, cells.len()), (120.0, n * n));
        for d in '0'..='4' { assert!(cells.contains(d), "no {d}"); }
    }
    #[test]
    fn walls_stop_and_steps_climb() {
        let mut w = settler(Biome::Highmeadow);
        put(&mut w, Piece::Deck).unwrap();
        let k = *w.tiles.keys().find(|k| k.2 >= LAND).unwrap();
        let f = w.floor_y(k.2);
        for side in 0..6 {
            let e = edge_key(k.0, k.1, k.2, side);
            for (kind, through) in [(EdgeKind::StoneWall, false), (EdgeKind::Steps, true)] {
                w.edges.clear();
                w.edges.insert(e, kind);
                let s = w.spot(k.0, k.1, k.2);
                w.pos = vec3(s.x, f, s.y);
                let out = w.edge_at(&e) - s;
                w.yaw = (-out.x).atan2(-out.y);
                run(&mut w, 1.2, &Input { mz: 1.0, ..Default::default() });
                assert_eq!(w.pos.xz().distance(s) > 1.5, through, "{kind:?} on side {side}: {}", w.pos.xz().distance(s));
            }
            // And back up again, from wherever the steps end.
            let s = w.spot(k.0, k.1, k.2);
            let out = (w.edge_at(&e) - s).normalize();
            let far = s + out * (APO + 1.2);
            w.pos = vec3(far.x, (f - 1.2 * STEEP).max(w.ground(far)) + 0.05, far.y);
            w.yaw = out.x.atan2(out.y);
            run(&mut w, 0.9, &Input { mz: 1.0, ..Default::default() });
            assert!((w.pos.y - f).abs() < 0.1 && w.pos.xz().distance(s) < 1.6, "side {side}: {} {f}", w.pos.y);
        }
    }
    #[test]
    fn camps_wait_and_are_saved() {
        let mut w = settler(Biome::Crescent);
        put(&mut w, Piece::Deck).unwrap();
        let k = *w.tiles.keys().find(|k| k.2 >= LAND).unwrap();
        w.tiles.insert((k.0, k.1, k.2 + 1), Tile::new(Item::Shelf));
        w.tiles.get_mut(&(k.0, k.1, k.2 + 1)).unwrap().sound();
        w.tiles.get_mut(&k).unwrap().item = Item::Garden;
        w.edges.insert(edge_key(k.0, k.1, k.2, 1), EdgeKind::Steps);
        w.glazes.insert(edge_key(k.0, k.1, k.2, 1), 2);
        let (camp, height) = (w.camp, w.isle.as_ref().unwrap().local(center(k.0, k.1)));
        let text = w.save();
        w.drop_isle();
        assert!(w.camp.is_none() && land_decks(&w) == 0 && w.edges.is_empty() && w.camps.len() == 1);
        w.time += 1.0;
        // The raft still lies beside it, so it comes up again by itself.
        run(&mut w, 0.1, &Input::default());
        assert_eq!((w.camp, land_decks(&w), w.edges.len(), w.glazes.len(), w.camps.len()), (camp, 2, 1, 1, 0));
        assert_eq!(w.isle.as_ref().unwrap().local(center(k.0, k.1)), height);
        assert!(w.tiles[&k].grow >= 1.0, "the garden grew meanwhile");
        // Out of a save, too.
        let mut v = World::new(1);
        assert!(v.load(&text));
        let all = v.all_camps();
        assert_eq!((all.len(), all[0].1.tiles.len(), all[0].1.edges.len(), all[0].1.glazes.len()), (1, 2, 1, 1));
        assert_eq!(all[0].1.ground, camp);
        assert_eq!(v.decks(), w.decks());
    }
    #[test]
    fn taking_the_last_deck_ends_the_camp() {
        let mut w = settler(Biome::Highmeadow);
        let was = w.isle.as_ref().unwrap().h.clone();
        let had = w.stock();
        put(&mut w, Piece::Deck).unwrap();
        put(&mut w, Piece::Campfire).unwrap();
        assert!(w.near_stations() & 8 != 0, "the fire is at hand");
        assert_ne!(w.isle.as_ref().unwrap().h, was);
        w.undo();
        w.undo();
        assert!(w.camp.is_none() && land_decks(&w) == 0);
        assert_eq!(w.isle.as_ref().unwrap().h, was, "the ground is as it was");
        assert_eq!(w.stock(), had);
    }
    #[test]
    fn pieces_turn_in_the_hand_and_where_they_stand() {
        for on_land in [false, true] {
            let mut w = if on_land { settler(Biome::Highmeadow) } else { let mut w = World::new(7); w.rich(); w.tool = 2; w.pos = vec3(0.0, 0.0, 1.0); w.yaw = std::f32::consts::PI; w.pitch = -0.75; w };
            if on_land { put(&mut w, Piece::Deck).unwrap(); }
            // Twelve ways for a chair, all different, and back to the first.
            w.piece = PIECES.iter().position(|x| x.0 == Piece::Chair).unwrap();
            let mut seen = vec![];
            for _ in 0..12 { seen.push(w.ghost().unwrap().rot); w.turn_piece(false); }
            assert_eq!(w.ghost().unwrap().rot, seen[0]);
            seen.sort(); seen.dedup();
            assert_eq!(seen.len(), 12);
            // Walls go round all six sides of one hex.
            w.piece = PIECES.iter().position(|x| x.0 == Piece::Wall).unwrap();
            let mut sides = std::collections::BTreeSet::new();
            for _ in 0..6 { if let Target::Edge(e) = w.ghost().unwrap().target { sides.insert(e); } w.turn_piece(false); }
            assert_eq!(sides.len(), 6, "{sides:?}");
            // What stands there turns too.
            put(&mut w, Piece::Chair).unwrap();
            let k = w.turnable().expect("the chair can be turned");
            let Target::Tile(k) = k else { panic!() };
            let rot = w.tiles[&k].rot;
            w.turn_placed(false, 3);
            assert_eq!(steps_of(w.tiles[&k].rot), (steps_of(rot) + 1) % 12);
            w.turn_placed(true, 3);
            assert_eq!(w.tiles[&k].rot, rot);
        }
        for a in 0..12 { assert_eq!(steps_of(rot_from(a)), a); }
    }
}
