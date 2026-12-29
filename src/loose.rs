//! Pieces set down freely: anywhere and at any turn, on decks, on the ground, on a table or against a wall.
//! Each has a level of its own in `tiles` or `edges`, so doors, crates and stations work as they do on the grid; `World::loose` says where it is.
use super::*;

/// Loose pieces on land have levels from here up; those on the raft go down from -1.
pub const LOOSE: i32 = 1000;
/// Most that either may have.
const MANY: usize = 400;
/// One turn of a loose piece: 15 degrees.
pub const TICK: f32 = std::f32::consts::PI / 36.0;
/// Pieces come to hand square to the player, to this near.
const SQUARE: f32 = std::f32::consts::PI / 12.0;
const REACH: f32 = 5.6;
/// East, up, south on the grid it belongs to (up from the lowest deck of the raft, or from the sea), and the way it faces.
pub type Pose = [f32; 4];
pub fn is_loose(l: i32) -> bool { !(0..LOOSE).contains(&l) }

/// The pieces that came with free placing, in the order of `Piece` and `Item`.
pub const DECOR: [Item; 49] = [
    Item::Stool, Item::Sofa, Item::Desk, Item::Bookcase, Item::Wardrobe, Item::Screen, Item::Rug, Item::Runner, Item::Fireplace, Item::Telescope,
    Item::Vase, Item::Candles, Item::TeaSet, Item::Globe, Item::MusicBox, Item::FishTank, Item::WindChime,
    Item::Painting, Item::Clock, Item::WallLamp, Item::Trophy, Item::WallShelf, Item::Mirror, Item::Ivy,
    Item::PottedTree, Item::Hedge, Item::StoneLamp, Item::Well, Item::Sundial, Item::Barrel, Item::Signpost, Item::Parasol, Item::FlagPole, Item::StringLights, Item::Brazier, Item::Bell, Item::Woodpile,
    Item::PitProp, Item::MineLamp, Item::Track, Item::Cart, Item::Winch, Item::DrillRig, Item::Smelter, Item::TideGate, Item::BaseStone, Item::Slipway, Item::Prow, Item::SternLamp,
];
/// How much room a thing takes: radius, half length to either side, height, how high its top is if things can stand on it, and whether it stops a walker.
#[derive(Clone, Copy)]
pub struct Bulk { pub r: f32, pub long: f32, pub tall: f32, pub top: f32, pub solid: bool }
impl Item {
    pub fn bulk(self) -> Bulk {
        use Item::*;
        let (r, long, tall, top) = match self {
            None | Ramp => (0.0, 0.0, 0.0, 0.0),
            Heart => (0.55, 0.0, 4.6, 0.0), Still => (0.42, 0.0, 1.1, 0.0), Planter => (0.45, 0.0, 0.8, 0.0), Lantern => (0.14, 0.0, 1.7, 0.0), Banner => (0.14, 0.0, 2.4, 0.0), Spinner => (0.14, 0.0, 2.2, 0.0),
            Flare => (0.40, 0.0, 2.1, 0.0), Nook => (0.34, 0.0, 1.0, 0.0), Locker => (0.42, 0.0, 1.8, 0.0), Helm => (0.30, 0.0, 1.5, 0.0), Sail => (0.16, 0.0, 6.4, 0.0), Engine => (0.50, 0.0, 1.4, 0.0),
            Bench => (0.50, 0.0, 1.1, 0.0), Kiln => (0.48, 0.0, 1.7, 0.0), Galley => (0.46, 0.0, 1.3, 0.0), Crate => (0.44, 0.0, 0.70, 0.70), Hold => (0.54, 0.0, 0.95, 0.95), Mill => (0.24, 0.0, 2.4, 0.0),
            Condenser => (0.42, 0.0, 1.6, 0.0), Hothouse => (0.52, 0.0, 1.5, 0.0), Dredge => (0.48, 0.0, 1.5, 0.0), ArcLamp => (0.22, 0.0, 2.2, 0.0), Table => (0.50, 0.0, 0.74, 0.74), Fern => (0.30, 0.0, 1.0, 0.0),
            Campfire => (0.40, 0.0, 0.6, 0.0), Bed => (0.55, 0.0, 0.7, 0.0), Garden => (0.62, 0.0, 0.6, 0.0), Chair => (0.26, 0.0, 1.0, 0.0), Shelf => (0.36, 0.0, 1.7, 0.0), LampPost => (0.16, 0.0, 2.6, 0.0),
            FlowerBed => (0.45, 0.0, 0.6, 0.0), Fountain => (0.68, 0.0, 1.3, 0.0), Statue => (0.40, 0.0, 2.6, 0.0), Hammock => (0.40, 0.45, 1.2, 0.0),
            Stool => (0.20, 0.0, 0.46, 0.46), Sofa => (0.36, 0.42, 0.85, 0.0), Desk => (0.30, 0.36, 0.78, 0.76), Bookcase => (0.18, 0.36, 2.05, 0.0), Wardrobe => (0.28, 0.26, 2.0, 0.0), Screen => (0.12, 0.62, 1.7, 0.0),
            Rug => (0.95, 0.0, 0.02, 0.0), Runner => (0.42, 0.55, 0.02, 0.0), Fireplace => (0.32, 0.36, 1.32, 1.24), Telescope => (0.28, 0.0, 1.5, 0.0),
            Vase => (0.13, 0.0, 0.7, 0.0), Candles => (0.12, 0.0, 0.3, 0.0), TeaSet => (0.16, 0.0, 0.2, 0.0), Globe => (0.16, 0.0, 0.42, 0.0), MusicBox => (0.14, 0.0, 0.28, 0.0), FishTank => (0.18, 0.18, 0.46, 0.0), WindChime => (0.16, 0.0, 2.0, 0.0),
            Painting => (0.05, 0.36, 0.62, 0.0), Clock => (0.06, 0.16, 0.44, 0.0), WallLamp => (0.12, 0.0, 0.44, 0.0), Trophy => (0.20, 0.10, 0.5, 0.0), WallShelf => (0.13, 0.28, 0.10, 0.03), Mirror => (0.04, 0.20, 0.9, 0.0), Ivy => (0.06, 0.40, 1.3, 0.0),
            PottedTree => (0.26, 0.0, 1.9, 0.0), Hedge => (0.26, 0.42, 1.0, 0.0), StoneLamp => (0.24, 0.0, 1.25, 0.0), Well => (0.56, 0.0, 2.1, 0.0), Sundial => (0.26, 0.0, 1.0, 0.0), Barrel => (0.28, 0.0, 0.84, 0.84),
            Signpost => (0.10, 0.0, 1.7, 0.0), Parasol => (0.10, 0.0, 2.3, 0.0), FlagPole => (0.10, 0.0, 4.4, 0.0), StringLights => (0.08, 1.12, 2.2, 0.0), Brazier => (0.26, 0.0, 0.9, 0.0), Bell => (0.20, 0.34, 1.8, 0.0), Woodpile => (0.26, 0.40, 0.75, 0.0),
            PitProp => (0.16, 0.0, 2.3, 0.0), MineLamp => (0.14, 0.0, 1.8, 0.0), Track => (0.40, 0.42, 0.12, 0.0), Cart => (0.34, 0.26, 0.95, 0.0), Winch => (1.30, 0.0, 3.6, 0.0), DrillRig => (0.80, 0.0, 3.0, 0.0), Smelter => (0.66, 0.0, 2.3, 0.0), TideGate => (0.22, 1.0, 2.45, 0.0), Slipway => (0.40, 0.34, 1.5, 0.0), Prow => (0.30, 0.50, 1.9, 0.0), SternLamp => (0.20, 0.0, 2.5, 0.0), BaseStone => (0.46, 0.0, 1.6, 0.0),
        };
        Bulk { r, long, tall, top, solid: r > 0.0 && !self.hung() && !self.dainty() && !matches!(self, Hammock | StringLights | PitProp | MineLamp | Winch | TideGate) }
    }
    /// Goes on a wall.
    pub fn hung(self) -> bool { matches!(self, Item::Painting | Item::Clock | Item::WallLamp | Item::Trophy | Item::WallShelf | Item::Mirror | Item::Ivy) }
    /// Small enough to stand on a table, or flat enough to walk over.
    pub fn dainty(self) -> bool { matches!(self, Item::Rug | Item::Runner | Item::Vase | Item::Candles | Item::TeaSet | Item::Globe | Item::MusicBox | Item::FishTank | Item::Track) }
    fn flat(self) -> bool { matches!(self, Item::Rug | Item::Runner | Item::Track) }
    /// Goes along the way it is seen rather than across it.
    fn along(self) -> bool { matches!(self, Item::PitProp | Item::Track | Item::Cart) }
    /// Stands in or on the ground of an island.
    fn earthly(self) -> bool { matches!(self, Item::Winch | Item::DrillRig) }
}
/// A wall beside which things stand, or on which they hang: its middle, the way it faces, half its length, foot and top, half its thickness, whether it takes a nail, and whether it was here before.
struct Face { m: Vec2, n: Vec2, half: f32, lo: f32, hi: f32, thick: f32, nail: bool, old: bool }
impl EdgeKind {
    /// Height as built, and half its thickness.
    fn tall(self) -> f32 { match self { EdgeKind::Rail | EdgeKind::Picket => 1.0, EdgeKind::Gate => 1.2, EdgeKind::HalfWall => 1.2, _ => 2.36 } }
    fn thick(self) -> f32 { match self { EdgeKind::StoneWall => 0.14, EdgeKind::Bulwark => 0.13, _ => 0.055 } }
    /// Something can be hung on it.
    fn hangs(self) -> bool { matches!(self, EdgeKind::Wall | EdgeKind::Porthole | EdgeKind::Bulwark | EdgeKind::Window | EdgeKind::StoneWall | EdgeKind::Lattice | EdgeKind::HalfWall) }
}
impl Piece {
    /// Can stand off the grid.
    pub fn free(self) -> bool {
        self.item().is_some_and(|i| !matches!(i, Item::Ramp | Item::Helm | Item::Sail | Item::Dredge)) || self.edge().is_some_and(EdgeKind::stands)
    }
    /// Never uses the grid.
    pub fn always_free(self) -> bool { self.item().is_some_and(|i| i.hung() || i.dainty() || i.along() || i.earthly()) }
}
/// Distance between two short segments given by middle, direction and half length.
fn gap(a: (Vec2, Vec2, f32), b: (Vec2, Vec2, f32)) -> f32 {
    let to = |p: Vec2, s: &(Vec2, Vec2, f32)| p.distance(s.0 + s.1 * (p - s.0).dot(s.1).clamp(-s.2, s.2));
    (-2..=2).flat_map(|k| { let k = k as f32 * 0.5; [to(a.0 + a.1 * a.2 * k, &b), to(b.0 + b.1 * b.2 * k, &a)] }).fold(f32::MAX, f32::min)
}
/// The way a yaw faces (z turned by it), and its left-to-right axis.
pub fn yaw_out(a: f32) -> Vec2 { spin(vec2(0.0, 1.0), a) }
pub fn yaw_side(a: f32) -> Vec2 { spin(vec2(1.0, 0.0), a) }

impl World {
    // ---- where loose pieces are -------------------------------------------------
    /// Middle of a hex or a loose piece on the grid it belongs to.
    pub fn mid(&self, q: i32, r: i32, l: i32) -> Vec2 { self.loose.get(&l).map_or_else(|| center(q, r), |p| vec2(p[0], p[2])) }
    /// Which way something on a tile faces, on its own grid.
    pub fn facing(&self, k: &Key, t: &Tile) -> f32 { self.loose.get(&k.2).map_or_else(|| -(30.0 + 30.0 * steps_of(t.rot) as f32).to_radians(), |p| p[3]) }
    /// From a direction on a level's grid to the raft's frame.
    pub(super) fn off_dir(&self, d: Vec2, l: i32) -> Vec2 { if l < LAND { d } else { self.isle.as_ref().map_or(d, |i| spin(d, -i.rot)) } }
    /// The segment along which a thing stands in the raft's frame.
    pub(super) fn line(&self, k: &Key, t: &Tile) -> (Vec2, Vec2, f32) { (self.spot(k.0, k.1, k.2), self.off_dir(yaw_side(self.facing(k, t)), k.2), t.item.bulk().long) }
    /// Something is built on this island.
    pub fn settled(&self) -> bool { self.camp.is_some() || self.loose.range(LOOSE..).next().is_some() }
    fn loose_piece(&self, l: i32) -> Option<Piece> { self.tiles.get(&(0, 0, l)).map(|t| item_piece(t.item)).or_else(|| self.edges.get(&(0, 0, l, 0)).map(|e| edge_piece(*e))) }

    /// Walls near a place of the raft's frame: what has been built, and the stones of an old house.
    fn faces(&self, land: bool, at: Vec2) -> Vec<Face> {
        let mut all: Vec<Face> = self.edges.iter().filter(|(k, v)| (k.2 >= LAND) == land && v.stands()).map(|(k, v)| (k, v, self.edge_at(k))).filter(|e| e.2.distance_squared(at) < 60.0)
            .map(|(k, v, m)| { let lo = self.floor_y(k.2); Face { m, n: self.edge_out(k), half: R * 0.5, lo, hi: lo + v.tall(), thick: v.thick(), nail: v.hangs(), old: false } }).collect();
        if let (Some(i), true) = (&self.isle, land) {
            let l = i.to(at);
            for h in i.houses.iter().filter(|h| h.near(l)) {
                all.extend(h.walls.iter().filter(|w| w.a.distance_squared(w.b) > 0.1).map(|w| {
                    let (a, b, up) = (i.out(h.from(w.a)), i.out(h.from(w.b)), h.at.y - DECK_Y);
                    Face { m: (a + b) * 0.5, n: (b - a).perp().normalize(), half: a.distance(b) * 0.5, lo: w.lo + up, hi: w.hi + up, thick: w.r, nail: w.nail, old: true }
                }));
            }
        }
        all
    }

    // ---- looking --------------------------------------------------------------------
    /// Where the look first meets a wall: how far off, the place on its face, the way the face points, and whether things can hang there.
    fn wall_hit(&self) -> Option<(f32, Vec3, Vec2, bool)> {
        let (e, d, land) = (self.eye(), self.look(), self.on_land());
        self.faces(land, e.xz()).iter().filter(|f| f.nail || f.old).filter_map(|f| {
            let side = if (e.xz() - f.m).dot(f.n) > 0.0 { f.n } else { -f.n };
            let toward = d.xz().dot(side);
            if toward > -0.02 { return None; }
            let t = (f.m + side * f.thick - e.xz()).dot(side) / toward;
            let p = e + d * t;
            ((0.05..REACH).contains(&t) && (p.xz() - f.m).perp_dot(f.n).abs() < f.half + 0.03 && (f.lo + 0.05..f.hi).contains(&p.y)).then_some((t, p, side, f.nail))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// Tops that small things can stand on, near enough to reach: height, and the line and radius of it.
    fn tops(&self, land: bool) -> Vec<(f32, (Vec2, Vec2, f32), f32)> {
        let me = self.pos.xz();
        self.tiles.iter().filter(|(k, t)| (k.2 >= LAND) == land && t.item.bulk().top > 0.0).map(|(k, t)| { let b = t.item.bulk(); (self.floor_y(k.2) + b.top, self.line(k, t), b.r - 0.03) }).filter(|t| t.1 .0.distance_squared(me) < 60.0).collect()
    }
    /// The highest thing to stand on at a place that is not above `y`.
    fn rest(&self, p: Vec2, y: f32, land: bool) -> Option<f32> {
        let g = if land { let g = self.foot(p, y); Some(g).filter(|g| *g <= y && !(self.worked(p) && self.rock(p.extend(y).xzy()))) } else { None };
        match (self.floor_in(land, p, y), g) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) }
    }
    /// The spot in view, in the raft's frame, and the wall in the way if there is one.
    fn sight(&self, small: bool) -> Option<(Vec3, Option<Vec2>)> {
        let (e, d, land) = (self.eye(), self.look(), self.on_land());
        let wall = self.wall_hit();
        let (flat, limit) = (d.xz().length(), wall.map_or(REACH, |w| w.0));
        let mut best: Option<(f32, Vec3)> = None;
        if small && d.y < -0.01 {
            for (y, line, r) in self.tops(land) {
                let t = (y - e.y) / d.y;
                let p = e + d * t;
                if (0.05..limit).contains(&t) && gap((p.xz(), Vec2::X, 0.0), line) < r && best.is_none_or(|b| t < b.0) { best = Some((t, vec3(p.x, y, p.z))); }
            }
        }
        let mut was = e.y;
        for n in 1..115 {
            let t = n as f32 * 0.05;
            if t > limit || flat * t > 5.0 || best.is_some_and(|b| b.0 < t) { break; }
            let p = e + d * t;
            if land && self.rock(p) && self.worked(p.xz()) {
                // A wall of rock: the spot is at its foot.
                let q = e + d * (t - 0.05) - d.xz().normalize_or_zero().extend(0.0).xzy() * if flat > 0.2 { 0.25 } else { 0.0 };
                if let Some(f) = self.rest(q.xz(), q.y + 0.02, land) { best = Some((t, vec3(q.x, f, q.z))); }
                break;
            }
            if let Some(f) = self.rest(p.xz(), was + 0.01, land).filter(|f| p.y <= *f) { best = Some((t, vec3(p.x, f, p.z))); break; }
            was = p.y;
        }
        if let Some(b) = best { return Some((b.1, None)); }
        let (p, side) = match wall { Some(w) => (w.1.xz() + w.2 * 0.05, Some(w.2)), None if d.y < 0.6 => (e.xz() + d.xz().normalize_or_zero() * 3.2, None), _ => return None };
        self.rest(p, self.pos.y + 0.8, land).map(|y| (vec3(p.x, y, p.y), side))
    }
    /// Where the piece in hand would stand: place and yaw in the raft's frame, and what is wrong with it.
    fn stand(&self, piece: Piece) -> Option<(Vec3, f32, &'static str)> {
        let (d, land) = (self.look(), self.on_land());
        let turn = self.turn as f32 * TICK;
        let twist = if land { self.isle.as_ref().map_or(0.0, |i| i.rot) } else { 0.0 };
        // Facing the player, to the nearest turn on the grid.
        let to_me = (((-d.x).atan2(-d.z) + twist) / SQUARE).round() * SQUARE - twist + turn;
        if piece.item().is_some_and(Item::hung) {
            return Some(match self.wall_hit() {
                Some((_, p, n, nail)) => (p, n.x.atan2(n.y), if nail { "" } else { "Hang this on a whole wall" }),
                None => (self.eye() + d * 2.4, to_me, "Hang this on a wall"),
            });
        }
        let Some(b) = piece.item().map(Item::bulk) else {
            // A wall or a fence. Its end joins the end of one nearby.
            let (mut p, _) = self.sight(false)?;
            let side = yaw_side(to_me);
            let ends = |m: Vec2, s: Vec2| [m + s * R * 0.5, m - s * R * 0.5];
            let snap = self.edges.iter().filter(|(k, v)| (k.2 >= LAND) == land && v.stands() && (self.floor_y(k.2) - p.y).abs() < 1.0).flat_map(|(k, _)| { let n = self.edge_out(k); ends(self.edge_at(k), vec2(-n.y, n.x)) })
                .flat_map(|e| ends(p.xz(), side).map(|m| e - m)).filter(|v| v.length() < 0.38).min_by(|a, b| a.length().total_cmp(&b.length()));
            if let Some(v) = snap { (p.x, p.z) = (p.x + v.x, p.z + v.y); if let Some(y) = self.rest(p.xz(), p.y + 0.8, land) { p.y = y; } }
            return Some((p, to_me, ""));
        };
        let small = piece.item().is_some_and(|i| i.dainty() && !i.flat());
        let (mut p, mut wall) = self.sight(small)?;
        let mut yaw = to_me;
        if piece.item().is_some_and(Item::along) { yaw += std::f32::consts::FRAC_PI_2; }
        if piece == Piece::Track {
            // Goes on where another length ends, straight or a little round.
            let half = 0.625;
            let next = self.rails(land).flat_map(|(c, s, y)| [(c, s, y), (c, -s, y)]).filter_map(|(c, s, y)| {
                let end = c.xz() + s * half;
                let way = spin(s, turn);
                let m = end + way * half;
                let d = m.distance(p.xz());
                (d < 0.75 && (c.y - p.y).abs() < 1.0 && self.rails(land).all(|o| o.0.xz().distance(m) > 0.5 || (o.0.y - c.y).abs() > 1.0)).then_some((d, m, y + turn))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, m, y)) = next { (p.x, p.z) = (m.x, m.y); if let Some(f) = self.rest(m, p.y + 0.8, land) { p.y = f; } yaw = y; }
        } else if piece == Piece::Cart {
            // Stands on a track that is near.
            let on = self.rails(land).filter(|(c, ..)| (c.y - p.y).abs() < 1.0).map(|(c, s, y)| { let m = c.xz() + s * (p.xz() - c.xz()).dot(s).clamp(-0.6, 0.6); (m.distance(p.xz()), m, c.y, y) }).filter(|o| o.0 < 0.7).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, m, h, y)) = on { p = vec3(m.x, h, m.y); yaw = y; }
        }
        if !piece.always_free() {
            // Backs up against a wall or a rail close by.
            for f in self.faces(land, p.xz()) {
                if p.y > f.hi || p.y + b.tall < f.lo { continue; }
                let w = p.xz() - f.m;
                let n = if w.dot(f.n) >= 0.0 { f.n } else { -f.n };
                let need = b.r + f.thick + 0.02;
                if w.dot(n) < need && w.perp_dot(n).abs() < f.half + 0.1 {
                    let to = p.xz() + n * (need - w.dot(n));
                    (p.x, p.z) = (to.x, to.y);
                    wall = Some(n);
                }
            }
            if let Some(n) = wall { yaw = n.x.atan2(n.y) + turn; }
        }
        Some((p, yaw, ""))
    }
    /// Every length of track: its middle, which way it runs, and its yaw.
    pub(super) fn rails(&self, land: bool) -> impl Iterator<Item = (Vec3, Vec2, f32)> + '_ {
        let twist = if land { self.isle.as_ref().map_or(0.0, |i| i.rot) } else { 0.0 };
        self.tiles.iter().filter(move |(k, t)| t.item == Item::Track && (k.2 >= LAND) == land && is_loose(k.2)).map(move |(k, t)| { let (c, s, _) = self.line(k, t); (c.extend(self.floor_y(k.2)).xzy(), s, self.facing(k, t) - twist) })
    }
    /// Whether the piece in hand goes off the grid. Under the ground there is none.
    pub fn freely(&self) -> bool { let p = PIECES[self.piece].0; p.free() && (self.free || p.always_free() || self.below()) }
    pub fn set_free(&mut self, on: bool) {
        if self.free == on { return; }
        if !PIECES[self.piece].0.always_free() { self.turn = if on { self.turn * 6 % 72 } else { self.turn / 6 % 12 }; }
        self.free = on;
    }
    fn to_pose(&self, p: Vec3, yaw: f32, land: bool) -> Pose {
        match (&self.isle, land) { (Some(i), true) => { let l = i.to(p.xz()); [l.x, p.y + DECK_Y, l.y, yaw + i.rot] } _ => [p.x, p.y, p.z, yaw] }
    }
    pub(super) fn free_ghosts(&self, piece: Piece) -> Vec<Ghost> {
        if self.swimming { return vec![]; }
        let land = self.on_land();
        let Some((at, yaw, wrong)) = self.stand(piece) else { return vec![] };
        let first = self.to_pose(at, yaw, land);
        let hung = piece.item().is_some_and(Item::hung);
        let fold = if hung || land && self.camp.is_none() { 1 } else { self.fold.max(1) };
        let hub = self.camp.filter(|_| land).map_or(Vec2::ZERO, |c| center(c.mid.0, c.mid.1));
        let used = if land { self.loose.range(LOOSE..).count() } else { self.loose.range(..0).count() };
        let mut free = (0..).map(|n| if land { LOOSE + n } else { -1 - n }).filter(|l| !self.loose.contains_key(l));
        (0..fold).filter_map(|n| {
            let mut o = first;
            if n > 0 {
                let a = n as f32 * std::f32::consts::TAU / fold as f32;
                let v = hub + spin(vec2(o[0], o[2]) - hub, a);
                let y = self.rest(self.off_grid(v, if land { LAND } else { 0 }), at.y + 0.9, land).filter(|y| (y - at.y).abs() < 1.5)?;
                o = [v.x, y + first[1] - at.y, v.y, o[3] + a];
            }
            let l = free.next()?;
            let why = if !wrong.is_empty() { wrong } else if used + n as usize >= MANY { "Too many loose pieces here" } else { self.check_free(piece, &o, land) };
            let p = self.off_grid(vec2(o[0], o[2]), if land { LAND } else { 0 });
            Some(Ghost { piece, target: if piece.edge().is_some() { Target::Edge((0, 0, l, 0)) } else { Target::Tile((0, 0, l)) }, rot: 0, ok: why.is_empty(), why, at: vec3(p.x, o[1] - if land { DECK_Y } else { 0.0 }, p.y), pose: Some(o) })
        }).collect()
    }
    /// Why a piece cannot stand there, or an empty string.
    fn check_free(&self, piece: Piece, o: &Pose, land: bool) -> &'static str {
        const TAKEN: &str = "Something is already here";
        if !self.known(piece) { return "Find its pattern stone on an island"; }
        if land && piece.item().is_some_and(Item::seagoing) { return "This belongs on the raft"; }
        if piece == Piece::BaseStone { if !land { return "Bases stand on land"; } if self.stone().is_some() { return "This island has its stone"; } }
        let c = vec2(o[0], o[2]);
        let l = if land { LAND } else { 0 };
        let p = self.off_grid(c, l);
        let y = o[1] - if land { DECK_Y } else { 0.0 };
        let Some(b) = piece.item().map(Item::bulk) else {
            let n = self.off_dir(yaw_out(o[3]), l);
            let same = self.edges.keys().any(|k| (k.2 >= LAND) == land && (self.floor_y(k.2) - y).abs() < 1.0 && self.edge_at(k).distance(p) < 0.25 && self.edge_out(k).dot(n).abs() > 0.9);
            return if same { TAKEN } else if self.afford(&self.price(piece)) { "" } else { "Not enough salvage" };
        };
        let item = piece.item().unwrap_or(Item::None);
        if let (Some(i), true) = (&self.isle, land) {
            let on_ground = !item.hung() && (self.foot(p, y + 0.1) - y).abs() < 0.03;
            let cut = y < i.land(c) - DECK_Y - 0.05;
            if on_ground && o[1] < 0.12 && !i.dry(c) { return "Too close to the water"; }
            // The floor of an old house is as good as any.
            let boards = self.storey(p, y + 0.1).is_some_and(|f| (f - y).abs() < 0.03);
            if on_ground && !cut && !boards && b.r + b.long > 0.3 && i.normal(c).y < 0.72 { return "The ground is too steep here"; }
            if item.earthly() {
                if !on_ground || boards || !cut && i.has_deck(c) { return "This stands on the ground"; }
                let wide = if item == Item::Winch { 1.9 } else { 1.0 };
                if (0..8).any(|k| { let q = p + Vec2::from_angle(k as f32 * 0.785) * wide; (self.foot(q, y + 0.6) - y).abs() > 0.45 }) { return "Needs level ground"; }
                if item == Item::Winch { if let Some(why) = i.refuses(self.shaft_at(o, 1)) { return why; } }
            }
            if !item.flat() && i.solids().any(|(m, r, base)| m.distance(c) < r + b.r * 0.8 && o[1] > base - 2.0) { return "Clear this spot first"; }
        }
        if !item.flat() {
            let mine = (p, self.off_dir(yaw_side(o[3]), l), b.long);
            let (lo, hi) = if item.hung() { (y - b.tall * 0.5, y + b.tall * 0.5) } else { (y + 0.04, y + b.tall) };
            let hit = self.tiles.iter().filter(|(k, t)| (k.2 >= LAND) == land && t.item != Item::None && !t.item.flat()).any(|(k, t)| {
                let (a, f) = (t.item.bulk(), self.floor_y(k.2));
                let (l2, h2) = if t.item.hung() { (f - a.tall * 0.5, f + a.tall * 0.5) } else { (f, f + a.tall) };
                lo < h2 - 0.02 && hi > l2 + 0.02 && self.spot(k.0, k.1, k.2).distance_squared(p) < 9.0 && gap(mine, self.line(k, t)) < (a.r + b.r) * 0.82
            });
            if hit { return TAKEN; }
            if !item.hung() && self.faces(land, p).iter().any(|f| f.old && y < f.hi - 0.02 && y + b.tall > f.lo + 0.02 && gap(mine, (f.m, f.n.perp(), f.half)) < f.thick + b.r * 0.8) { return "A wall is in the way"; }
        }
        if self.afford(&self.price(piece)) { "" } else { "Not enough salvage" }
    }
    /// Sets down every ghost that can stand. True if any did.
    pub(super) fn place_free(&mut self, piece: Piece, ghosts: Vec<Ghost>) -> bool {
        let mut done = vec![];
        for g in ghosts {
            let Some(o) = g.pose else { continue };
            let l = match g.target { Target::Tile(k) => k.2, Target::Edge(e) => e.2 };
            if !g.ok || !self.check_free(piece, &o, l >= LAND).is_empty() { continue; }
            self.pay(&self.price(piece));
            self.loose.insert(l, o);
            match (piece.edge(), piece.item()) {
                (Some(k), _) => { self.edges.insert((0, 0, l, 0), k); self.glazes.insert((0, 0, l, 0), self.glaze); }
                (_, Some(i)) => { self.tiles.insert((0, 0, l), Tile { glaze: self.glaze, ..Tile::new(i) }); }
                _ => {}
            }
            done.push((g.target, piece));
        }
        if done.is_empty() { return false; }
        self.undo.push(done);
        if self.undo.len() > 30 { self.undo.remove(0); }
        self.rev += 1;
        self.event("build", "");
        true
    }

    // ---- what already stands -----------------------------------------------------------
    /// The loose piece in view.
    pub(super) fn loose_hit(&self) -> Option<Target> {
        let (e, d, land, me) = (self.eye(), self.look(), self.on_land(), self.pos.xz());
        let near: Vec<(Target, (Vec2, Vec2, f32), f32, f32, f32)> = self.loose.keys().filter(|l| (**l >= LAND) == land && self.spot(0, 0, **l).distance_squared(me) < 50.0).filter_map(|l| {
            let y = self.floor_y(*l);
            if let Some(t) = self.tiles.get(&(0, 0, *l)) {
                let b = t.item.bulk();
                let low = if t.item.hung() { y - b.tall * 0.5 } else { y - 0.04 };
                return Some((Target::Tile((0, 0, *l)), self.line(&(0, 0, *l), t), b.r.max(0.13), low, low + b.tall.max(0.10)));
            }
            let (k, n) = (self.edges.get(&(0, 0, *l, 0))?, self.edge_out(&(0, 0, *l, 0)));
            Some((Target::Edge((0, 0, *l, 0)), (self.spot(0, 0, *l), vec2(-n.y, n.x), R * 0.5), k.thick().max(0.08), y, y + k.tall()))
        }).collect();
        if near.is_empty() { return None; }
        (1..140).find_map(|n| {
            let p = e + d * (n as f32 * 0.04);
            near.iter().find(|x| p.y > x.3 && p.y < x.4 && gap((p.xz(), Vec2::X, 0.0), x.1) < x.2).map(|x| x.0)
        })
    }
    /// The piece in view, for copying or carrying: what it is, its colour, whether it stands off the grid.
    pub fn in_view(&self) -> Option<(Target, Piece, u8, bool)> {
        let t = self.point(Piece::Dismantle)?;
        Some(match t {
            Target::Edge(e) => (t, edge_piece(*self.edges.get(&e)?), self.glazes.get(&e).copied().unwrap_or(0), is_loose(e.2)),
            Target::Tile(k) => {
                let i = self.tiles.get(&k)?;
                if i.item == Item::Heart { return None; }
                (t, if i.item != Item::None { item_piece(i.item) } else if i.canopy { roof_piece(i.roof) } else { Piece::Deck }, i.glaze, is_loose(k.2))
            }
        })
    }
    /// Takes a piece into the hand.
    pub fn hold(&mut self, seen: (Target, Piece, u8, bool)) {
        (self.tool, self.piece, self.glaze, self.turn) = (2, seen.1.index(), seen.2, 0);
        if seen.3 && !seen.1.always_free() { self.free = true; }
    }
    /// Takes up the piece in view, to set it down somewhere else. Nothing is lost by it.
    pub fn lift(&mut self) {
        let Some(seen) = self.in_view().filter(|s| s.1 != Piece::Deck) else { return self.event("deny", "Look at a piece to move it") };
        let why = self.check(Piece::Dismantle, seen.0);
        if !why.is_empty() { return self.event("deny", why); }
        if self.take(seen.0, None).is_none() { return; }
        self.give_all(&self.price(seen.1));
        self.hold(seen);
        self.swing = 1.0;
        self.event("turn", "");
    }
    /// Lets loose pieces down that have lost what held them. What falls into the sea is handed back.
    pub(super) fn drop_loose(&mut self) {
        if self.loose.is_empty() { return; }
        let mut ids: Vec<(i32, f32)> = self.loose.iter().map(|(l, p)| (*l, p[1])).collect();
        ids.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut spill = FREE;
        for (l, _) in ids {
            let (land, p, y) = (l >= LAND, self.spot(0, 0, l), self.floor_y(l));
            let Some(piece) = self.loose_piece(l) else { self.loose.remove(&l); continue };
            // This one stands on the rim of its shaft.
            if piece == Piece::Winch { continue; }
            if piece.item().is_some_and(Item::hung) {
                let held = self.faces(land, p).iter().any(|f| f.nail && { let v = p - f.m; v.dot(f.n).abs() < 0.3 && v.perp_dot(f.n).abs() < f.half + 0.12 && (f.lo..f.hi).contains(&y) });
                if held { continue; }
            } else {
                let small = piece.item().is_some_and(|i| i.dainty() && !i.flat());
                let top = if small { self.tops_at(p, y + 0.15, land) } else { None };
                let near = if land && self.worked(p) { [1.9, 1.0, 0.3, 0.05].into_iter().find_map(|up| self.rest(p, y + up, land)) } else { self.rest(p, y + 1.9, land) };
                let f = match (near, top) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) };
                if let Some(f) = f { if (f - y).abs() > 0.02 { if let Some(o) = self.loose.get_mut(&l) { o[1] += f - y; } } continue; }
            }
            self.loose.remove(&l);
            if let Some(Tile { bag: Some(b), .. }) = self.tiles.remove(&(0, 0, l)) { b.count(&mut spill); }
            let e = (0, 0, l, 0);
            self.edges.remove(&e);
            self.glazes.remove(&e);
            self.open.remove(&e);
            for (s, c) in spill.iter_mut().zip(self.price(piece)) { *s += c; }
        }
        if spill != FREE { self.give_all(&spill); }
    }
    fn tops_at(&self, p: Vec2, y: f32, land: bool) -> Option<f32> {
        self.tiles.iter().filter(|(k, t)| (k.2 >= LAND) == land && t.item.bulk().top > 0.0).filter_map(|(k, t)| { let b = t.item.bulk(); let f = self.floor_y(k.2) + b.top; (f <= y && gap((p, Vec2::X, 0.0), self.line(k, t)) < b.r).then_some(f) }).reduce(f32::max)
    }
}
/// Keeps loose pieces and their places together when a save is read: neither without the other, and nothing out of bounds.
pub fn pair(loose: Vec<(i32, Pose)>, tiles: &mut Vec<(Key, Tile)>, edges: &mut Vec<(EdgeKey, EdgeKind)>, land: bool) -> Vec<(i32, Pose)> {
    let mut v: BTreeMap<i32, Pose> = loose.into_iter().filter(|(l, p)| is_loose(*l) && (*l >= LAND) == land && l.abs() < 100_000 && p.iter().all(|x| x.is_finite() && x.abs() < 400.0)).take(MANY).collect();
    tiles.retain(|(k, t)| !is_loose(k.2) || (k.0, k.1) == (0, 0) && v.contains_key(&k.2) && item_free(t.item));
    let held: BTreeSet<i32> = tiles.iter().map(|t| t.0 .2).collect();
    edges.retain(|(e, k)| !is_loose(e.2) || (e.0, e.1, e.3) == (0, 0, 0) && v.contains_key(&e.2) && !held.contains(&e.2) && k.stands());
    let fences: BTreeSet<i32> = edges.iter().map(|t| t.0 .2).collect();
    v.retain(|l, _| held.contains(l) || fences.contains(l));
    v.into_iter().collect()
}
fn item_free(i: Item) -> bool { !matches!(i, Item::None | Item::Heart) && item_piece(i).free() }

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn run(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as u32 { w.step(DT, i); } }
    fn hand(w: &mut World, p: Piece) { w.tool = 2; w.piece = p.index(); w.turn = 0; }
    /// A raft of three rings with nothing on it but its lantern, the player on it with a full pack.
    fn yard() -> World {
        let mut w = World::new(7);
        w.isle = None; w.fixed = true; w.stacks.clear(); w.salvage.clear();
        for q in -3..=3i32 { for r in -3..=3i32 { if (q + r).abs() <= 3 { w.tiles.entry((q, r, 0)).or_insert(Tile::new(Item::None)); } } }
        for t in w.tiles.values_mut() { if t.item != Item::Heart { t.item = Item::None; } }
        w.patterns = 7;
        w.rich();
        (w.pos, w.yaw, w.pitch) = (vec3(3.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2, -0.75);
        w
    }
    #[test]
    fn every_piece_knows_its_size() {
        assert_eq!(PIECES.len(), 60 + DECOR.len() + PLOTS.len());
        for (n, i) in DECOR.iter().enumerate() {
            assert_eq!(Piece::item(PIECES[60 + n].0), Some(*i), "{:?}", PIECES[60 + n].0);
            assert_eq!(*i as usize - Item::Stool as usize, n);
            assert!(PIECES[60 + n].0.free());
        }
        // The models fit the room given to them.
        for p in PIECES.iter().filter_map(|p| p.0.item()).filter(|i| *i as usize >= Item::Stool as usize) {
            let m = crate::mesh::build(crate::scene::item_id(p));
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for v in m.v.chunks(crate::mesh::STRIDE) { let q = vec3(v[0], v[1], v[2]); lo = lo.min(q); hi = hi.max(q); }
            let b = p.bulk();
            println!("{p:?}: {lo:.2} {hi:.2}  room r {} long {} tall {}", b.r, b.long, b.tall);
            assert!(m.v.len() > 200 && lo.y > if p.hung() { -b.tall * 0.65 - 0.12 } else { if p as usize >= Item::PitProp as usize { -0.5 } else { -0.03 } }, "{p:?} {lo}");
            assert!((hi.y - lo.y - b.tall).abs() < 0.30 + b.tall * 0.12, "{p:?} is {} tall, not {}", hi.y - lo.y, b.tall);
            assert!(hi.x.max(-lo.x) < b.r + b.long + 0.30 || matches!(p, Item::Parasol | Item::Signpost | Item::Winch | Item::DrillRig), "{p:?} is {} wide", hi.x);
        }
    }
    #[test]
    fn stands_where_it_is_put_and_turns_a_little() {
        let mut w = yard();
        w.free = true;
        hand(&mut w, Piece::Crate);
        let g = w.ghost().unwrap();
        assert!(g.ok && g.pose.is_some(), "{}", g.why);
        w.turn_piece(false);
        let o = w.ghost().unwrap().pose.unwrap();
        assert!((o[3] - g.pose.unwrap()[3] - TICK * 3.0).abs() < 1e-3);
        w.place();
        assert_eq!((w.loose.len(), w.decks()), (1, 37));
        let l = *w.loose.keys().next().unwrap();
        let c = w.spot(0, 0, l);
        assert!((c - w.pos.xz()).length() > 0.8 && w.tiles[&(0, 0, l)].item == Item::Crate);
        // It is in the way, it opens, and it cannot be put through another.
        assert!(!w.ghost().unwrap().ok);
        w.tool = 0;
        assert_eq!(w.prompt().map(|p| p.0.starts_with("Open")), Some(true), "{:?}", w.prompt());
        run(&mut w, 1.5, &Input { mz: 1.0, ..Default::default() });
        assert!(w.pos.xz().distance(w.spot(0, 0, l)) > 0.6, "walked through it");
        // Turned where it stands, copied, then moved without loss.
        println!("ok: walked round it to {}, swimming {}", w.pos, w.swimming);
        (w.pos, w.swimming, w.vel, w.eye_y) = (vec3(3.0, 0.0, 0.0), false, Vec3::ZERO, EYE);
        hand(&mut w, Piece::Dismantle);
        assert_eq!(w.turnable(), Some(Target::Tile((0, 0, l))));
        w.turn_placed(false, 3);
        assert!((w.loose[&l][3] - o[3] - TICK * 3.0).abs() < 1e-3);
        let had = w.stock();
        w.lift();
        assert!(w.loose.is_empty() && !w.tiles.contains_key(&(0, 0, l)) && w.free && PIECES[w.piece].0 == Piece::Crate);
        w.place();
        assert_eq!((w.loose.len(), w.stock()), (1, had));
        w.undo();
        assert!(w.loose.is_empty());
    }
    #[test]
    fn small_things_stand_on_tables_and_fall_with_them() {
        let mut w = yard();
        w.free = true;
        hand(&mut w, Piece::Table);
        w.place();
        assert_eq!(w.loose.len(), 1);
        hand(&mut w, Piece::Vase);
        w.free = false;
        // Look at the middle of the table top.
        let t = w.spot(0, 0, -1);
        let v = vec3(t.x, 0.74, t.y) - w.eye();
        (w.yaw, w.pitch) = ((-v.x).atan2(-v.z), (v.y / v.length()).asin());
        let g = w.ghost().unwrap();
        assert!(g.ok && (g.at.y - 0.74).abs() < 0.02, "{} {:?}", g.why, g.at);
        w.place();
        assert_eq!(w.loose.len(), 2);
        assert!(w.take(Target::Tile((0, 0, -1)), None) == Some(Piece::Table));
        assert_eq!(w.loose.len(), 1);
        assert!(w.loose[&-2][1].abs() < 0.03, "the vase hangs in the air at {:?}", w.loose[&-2]);
        // The deck goes, and the vase with it: its cost comes back.
        let k = { let p = w.spot(0, 0, -2); let (q, r) = hex_at(p); (q, r, 0) };
        let had = w.stock();
        w.remove_tile(k);
        assert!(w.loose.is_empty() && w.tiles.keys().all(|k| k.2 >= 0));
        assert_eq!(w.stock()[Thing::Shell as usize], had[Thing::Shell as usize] + 2);
    }
    #[test]
    fn pictures_need_a_wall() {
        let mut w = yard();
        hand(&mut w, Piece::Painting);
        w.pitch = -0.05;
        assert_eq!(w.ghost().map(|g| g.why), Some("Hang this on a wall"));
        // A wall set down freely in front of the player, then the picture on it.
        w.free = true;
        hand(&mut w, Piece::Wall);
        w.pitch = -0.75;
        w.place();
        assert_eq!(w.edges.len(), 1);
        w.pitch = -0.05;
        hand(&mut w, Piece::Painting);
        let g = w.ghost().unwrap();
        assert!(g.ok && (g.at.y - 1.5).abs() < 0.3, "{} {:?}", g.why, g.at);
        w.place();
        assert_eq!(w.loose.len(), 2);
        run(&mut w, 1.5, &Input { mz: 1.0, ..Default::default() });
        let wall = w.spot(0, 0, -1);
        assert!((w.pos.xz() - wall).dot(w.edge_out(&(0, 0, -1, 0))).abs() > 0.25, "walked through the wall");
        // Without the wall it has nowhere to be.
        let had = w.stock();
        w.take(Target::Edge((0, 0, -1, 0)), None);
        assert!(w.loose.is_empty());
        assert_eq!(w.stock()[Thing::Cloth as usize], had[Thing::Cloth as usize] + 1);
    }
    #[test]
    fn fences_join_end_to_end() {
        let mut w = yard();
        w.free = true;
        hand(&mut w, Piece::Picket);
        w.place();
        let a = w.loose[&-1];
        // A little to one side: near the free end, so it snaps to it.
        w.pos.z += R * 0.9;
        w.place();
        assert_eq!(w.loose.len(), 2, "{:?}", w.ghost().map(|g| g.why));
        let b = w.loose[&-2];
        assert!((vec2(a[0], a[2]).distance(vec2(b[0], b[2])) - R).abs() < 0.02, "{a:?} {b:?}");
        w.fold = 3;
        w.pos = vec3(4.0, 0.0, 0.0);
        hand(&mut w, Piece::Picket);
        w.place();
        assert_eq!(w.loose.len(), 5);
    }
    #[test]
    fn kept_in_saves_and_on_land() {
        let mut w = yard();
        w.free = true;
        for p in [Piece::Crate, Piece::Rug] { hand(&mut w, p); w.place(); w.pos.z += 1.3; }
        assert_eq!(w.loose.len(), 2);
        w.tiles.get_mut(&(0, 0, -1)).unwrap().bag.as_mut().unwrap().add(0, 5);
        let s = w.save();
        let mut v = World::new(9);
        assert!(v.load(&s));
        assert_eq!((v.loose.len(), v.save().split("\"loose\"").nth(1), v.tiles.len()), (2, s.split("\"loose\"").nth(1), w.tiles.len()));
        assert_eq!(v.tiles[&(0, 0, -1)].bag.as_ref().unwrap().has(Thing::Copper), 5);
        // A place without a piece, or the other way round, is dropped.
        let bad = w.save().replace("[-2,[", "[-7,[");
        assert!(v.load(&bad));
        assert_eq!(v.loose.len(), 1);
    }
    #[test]
    fn stands_on_open_ground_and_stays_there() {
        let mut w = crate::world::camp::tests::settler(Biome::Highmeadow);
        w.free = true;
        w.pitch = -0.7;
        assert!(w.camp.is_none());
        hand(&mut w, Piece::Bed);
        w.place();
        assert!(w.camp.is_none() && w.settled(), "{:?}", w.ghost().map(|g| g.why));
        let o = w.loose[&LOOSE];
        let ground = w.isle.as_ref().unwrap().local(vec2(o[0], o[2]));
        assert!((o[1] - ground).abs() < 0.05, "{o:?} {ground}");
        hand(&mut w, Piece::Vase);
        w.yaw += 1.0;
        w.place();
        hand(&mut w, Piece::Picket);
        w.yaw += 1.0;
        w.place();
        assert_eq!(w.loose.len(), 3);
        // Sail away and come back; then through a save.
        let (cell, at) = (w.isle.as_ref().unwrap().cell, w.place);
        w.drop_isle();
        assert!(w.loose.is_empty() && w.camps.len() == 1 && w.camp_cells() == [cell] && w.edges.keys().all(|e| e.2 < LAND));
        w.step_world(0.0);
        assert_eq!((w.loose.len(), w.loose[&LOOSE]), (3, o));
        let mut v = World::new(3);
        assert!(v.load(&w.save()));
        v.place = at;
        v.step_world(0.0);
        assert_eq!((v.loose.len(), v.loose[&LOOSE]), (3, o));
        // A deck laid over the bed lifts it to the new floor.
        let l = w.isle.as_ref().unwrap().out(vec2(o[0], o[2]));
        w.pos = vec3(l.x + 2.2, w.ground(l + vec2(2.2, 0.0)), l.y);
        let v2 = vec3(l.x, w.ground(l), l.y) - w.eye();
        (w.yaw, w.pitch, w.free) = ((-v2.x).atan2(-v2.z), (v2.y / v2.length()).asin(), false);
        hand(&mut w, Piece::Deck);
        w.place();
        if let Some(k) = w.tiles.keys().find(|k| (LAND..LOOSE).contains(&k.2)).copied() {
            if hex_at(vec2(o[0], o[2])) == (k.0, k.1) { assert!((w.floor_y(LOOSE) - w.floor_y(k.2)).abs() < 0.03, "{} {}", w.floor_y(LOOSE), w.floor_y(k.2)); }
        }
    }
}
