//! Game simulation. No graphics in here, so it can be tested natively.
//! Everything here is in the raft's own frame: the raft sits at the origin with its bow towards -z.
//! `place` and `course` say where the raft is in the world and which way it points; the world moves and turns past it.
use crate::chart::{self, Cell, Place, Site};
use crate::island::*;
use crate::items::*;
use crate::util::*;
use glam::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[path = "keep.rs"]
mod keep;
#[path = "camp.rs"]
mod camp;
pub use camp::*;
#[path = "loose.rs"]
mod loose;
pub use loose::*;
#[path = "coop.rs"]
pub mod coop;
#[path = "miner.rs"]
mod miner;
pub use miner::{Chip, Keg, DROP, FUSE};
#[path = "lore.rs"]
pub mod lore;
#[path = "gates.rs"]
mod gates;
pub use gates::*;
#[path = "plots.rs"]
mod plots;
pub use plots::*;
#[path = "boats.rs"]
mod boats;
pub use boats::*;
use coop::Role;

/// Wind blows this way across the world. The same direction is written in common.glsl.
pub const WIND: Vec2 = vec2(0.80, 0.60);
/// An island is made when the raft comes this close, and seen well enough to chart.
const SIGHT: f32 = 215.0;
/// How far the Howl's storm reaches.
const HOWL: f32 = 330.0;
/// Radius of a whirlpool.
pub const POOL: f32 = 46.0;
const FUEL: f32 = 5.0;
/// What the Tollkeeper offers: what you give, pearls, what you get.
pub const TRADES: [(&str, Cost, i32); 10] = [
    ("1 pearl", raw([0, 0, 10, 0, 0]), 0), ("1 pearl", some(&[(Thing::Hide, 3)]), 0), ("1 pearl", raw([0, 0, 0, 5, 0]), 0),
    ("12 copper", FREE, 1), ("4 ember", FREE, 1), ("4 pods, 4 flasks", FREE, 1), ("Chart page: three new places", FREE, 2),
    ("Storm canvas: sails pull a third harder", FREE, 5), ("Iron keel: running aground does no harm", FREE, 4), ("Long lance: hits twice as hard", FREE, 6),
];
/// What a lit beacon gives, in the order of `RELICS`.
const BOONS: [&str; 5] = ["The Stair remembers: every place nearby is on your chart", "The cold is in your lungs: 45 more seconds of breath", "Old strength: chewed decks mend themselves", "A fair wind follows you, whichever way you steer", "Keeper's luck: every piece of salvage gives one more"];
const LIGHT: Cost = raw([4, 0, 0, 4, 4]);

pub const R: f32 = 1.25; // hex circumradius
pub const APO: f32 = R * 0.866_025_4;
pub const LEVEL_H: f32 = 2.6;
pub const DECK_Y: f32 = 0.42; // deck height above mean water
pub const EYE: f32 = 1.6;
pub const DRIFT: f32 = 1.1;
pub const DAY_LEN: f32 = 420.0;
pub const MAX_LEVEL: i32 = 4;
pub const GOALS: usize = 24;
pub const BREATH: f32 = 30.0;
pub const GLAZES: usize = 6;
/// Cost of each piece of dive gear.
const GEAR: [Cost; 4] = [raw([4, 0, 3, 2, 0]), raw([2, 0, 6, 0, 0]), raw([2, 0, 0, 4, 2]), some(&[(Thing::Bellsteel, 2), (Thing::Pane, 3), (Thing::Carapace, 4)])];
/// Where a new raft has its wheel.
const HELM: Key = (0, -1, 0);
const SWIM_Y: f32 = -DECK_Y - 1.05;
pub const DIRS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

pub type Key = (i32, i32, i32); // q, r, level
/// How this world is played. Whoever owns it can change it at any time.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Rules {
    /// 0 calm: nothing hunts and no veilray comes. 1 as it was made. 2 harsh: bites hurt more, and more come.
    pub danger: u8,
    /// 0 short days, 1 plain, 2 long.
    pub day: u8,
    /// 0 no hunger or thirst, 1 plain, 2 quicker.
    pub needs: u8,
    /// Every piece can be built, and costs nothing.
    pub gratis: bool,
}
impl Default for Rules { fn default() -> Self { Rules { danger: 1, day: 1, needs: 1, gratis: false } } }
pub type EdgeKey = (i32, i32, i32, u8);

pub fn center(q: i32, r: i32) -> Vec2 {
    vec2(1.5 * R * q as f32, 1.732_050_8 * R * (r as f32 + q as f32 * 0.5))
}
pub fn hex_at(p: Vec2) -> (i32, i32) {
    let q = p.x / (1.5 * R);
    let r = p.y / (1.732_050_8 * R) - q * 0.5;
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }
    (rq as i32, rr as i32)
}
pub fn dir_vec(k: usize) -> Vec2 {
    let a = (30.0 + 60.0 * k as f32).to_radians();
    vec2(a.cos(), a.sin())
}
/// Signed distance from p to the hexagon at c.
pub fn hex_sdf(p: Vec2, c: Vec2) -> f32 {
    (0..6).map(|k| (p - c).dot(dir_vec(k)) - APO).fold(f32::MIN, f32::max)
}
pub fn edge_key(q: i32, r: i32, l: i32, k: usize) -> EdgeKey {
    if k < 3 {
        (q, r, l, k as u8)
    } else {
        (q + DIRS[k].0, r + DIRS[k].1, l, k as u8 - 3)
    }
}
pub fn edge_mid(e: &EdgeKey) -> Vec2 {
    center(e.0, e.1) + dir_vec(e.3 as usize) * APO
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Item { None, Heart, Ramp, Still, Planter, Lantern, Hammock, Flare, Banner, Spinner, Nook, Locker, Helm, Sail, Engine, Bench, Kiln, Galley, Crate, Hold, Mill, Condenser, Hothouse, Dredge, ArcLamp, Table, Fern, Campfire, Bed, Garden, Chair, Shelf, LampPost, FlowerBed, Fountain, Statue,
    Stool, Sofa, Desk, Bookcase, Wardrobe, Screen, Rug, Runner, Fireplace, Telescope, Vase, Candles, TeaSet, Globe, MusicBox, FishTank, WindChime, Painting, Clock, WallLamp, Trophy, WallShelf, Mirror, Ivy, PottedTree, Hedge, StoneLamp, Well, Sundial, Barrel, Signpost, Parasol, FlagPole, StringLights, Brazier, Bell, Woodpile,
    PitProp, MineLamp, Track, Cart, Winch, DrillRig, Smelter, TideGate, BaseStone, Slipway, Prow, SternLamp }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EdgeKind { Wall, Porthole, Rail, HalfWall, Arch, Door, Lattice, Ladder, Net, Bulwark, Window, Steps, StoneWall, Picket, Gate }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Deck, Loft, Plating, Ramp, Ladder,
    Rail, HalfWall, Wall, Porthole, Lattice, Arch, Door,
    Canopy, Roof, Dome,
    Still, Planter, Lantern, Hammock, Net, Flare,
    Banner, Spinner, Nook, Glaze, Dismantle, Locker, Helm, Sail, Engine,
    Armour, Bulwark, Window, Bench, Kiln, Galley, Crate, Hold, Mill, Condenser, Hothouse, Dredge, ArcLamp, Table, Fern,
    Steps, StoneWall, Picket, Gate, Thatch, Steeple, Campfire, Bed, Garden, Chair, Shelf, LampPost, FlowerBed, Fountain, Statue,
    Stool, Sofa, Desk, Bookcase, Wardrobe, Screen, Rug, Runner, Fireplace, Telescope, Vase, Candles, TeaSet, Globe, MusicBox, FishTank, WindChime, Painting, Clock, WallLamp, Trophy, WallShelf, Mirror, Ivy, PottedTree, Hedge, StoneLamp, Well, Sundial, Barrel, Signpost, Parasol, FlagPole, StringLights, Brazier, Bell, Woodpile,
    PitProp, MineLamp, Track, Cart, Winch, DrillRig, Smelter, TideGate, BaseStone, Slipway, Prow, SternLamp,
    Cabin, Longhouse, Watchtower, Workshop, GardenHouse, Pier, Yard, CourtHall, GateCourt,
}
/// Everything the build menu needs: piece, menu group, pattern that unlocks it (0 = known), cost.
pub const PIECES: [(Piece, &str, u8, Cost); 118] = [
    (Piece::Deck, "Structure", 0, raw([1, 2, 1, 0, 0])),
    (Piece::Loft, "Structure", 0, raw([3, 2, 1, 0, 0])),
    (Piece::Ramp, "Structure", 0, raw([2, 3, 0, 0, 0])),
    (Piece::Ladder, "Structure", 0, raw([1, 0, 2, 0, 0])),
    (Piece::Plating, "Structure", 0, raw([4, 0, 0, 0, 0])),
    (Piece::Rail, "Walls", 0, raw([1, 0, 1, 0, 0])),
    (Piece::HalfWall, "Walls", 0, raw([1, 1, 0, 0, 0])),
    (Piece::Wall, "Walls", 0, raw([1, 0, 3, 0, 0])),
    (Piece::Porthole, "Walls", 0, raw([1, 2, 0, 1, 0])),
    (Piece::Door, "Walls", 0, raw([2, 0, 2, 0, 0])),
    (Piece::Arch, "Walls", 0, raw([2, 2, 0, 0, 0])),
    (Piece::Lattice, "Walls", 1, raw([1, 0, 0, 2, 0])),
    (Piece::Canopy, "Roofs", 0, raw([1, 0, 4, 0, 0])),
    (Piece::Roof, "Roofs", 0, raw([2, 4, 0, 0, 0])),
    (Piece::Dome, "Roofs", 1, raw([3, 0, 0, 5, 0])),
    (Piece::Still, "Stations", 0, raw([3, 0, 0, 2, 0])),
    (Piece::Planter, "Stations", 0, raw([0, 3, 3, 0, 0])),
    (Piece::Lantern, "Lights", 0, raw([2, 0, 0, 1, 1])),
    (Piece::Hammock, "Furniture", 0, raw([2, 0, 5, 0, 0])),
    (Piece::Locker, "Stations", 0, raw([3, 1, 2, 0, 0])),
    (Piece::Net, "Stations", 2, raw([2, 0, 4, 0, 0])),
    (Piece::Flare, "Stations", 2, raw([6, 0, 0, 3, 2])),
    (Piece::Nook, "Furniture", 0, raw([1, 2, 1, 0, 0])),
    (Piece::Banner, "Decor", 3, raw([1, 0, 3, 0, 0])),
    (Piece::Spinner, "Garden", 3, raw([3, 0, 1, 0, 0])),
    (Piece::Glaze, "Tools", 0, FREE),
    (Piece::Dismantle, "Tools", 0, FREE),
    (Piece::Helm, "Sailing", 0, raw([3, 1, 1, 0, 0])),
    (Piece::Sail, "Sailing", 0, raw([3, 0, 6, 0, 0])),
    (Piece::Engine, "Sailing", 0, raw([10, 2, 0, 4, 3])),
    (Piece::Armour, "Structure", 0, some(&[(Thing::Plate, 3), (Thing::Bellsteel, 1)])),
    (Piece::Bulwark, "Walls", 0, some(&[(Thing::Brick, 3), (Thing::Bellwood, 1)])),
    (Piece::Window, "Walls", 0, some(&[(Thing::Bellwood, 2), (Thing::Pane, 1)])),
    (Piece::Bench, "Stations", 0, raw([4, 3, 3, 0, 0])),
    (Piece::Kiln, "Stations", 0, some(&[(Thing::Copper, 4), (Thing::Shell, 6), (Thing::Slate, 6)])),
    (Piece::Galley, "Stations", 0, some(&[(Thing::Copper, 4), (Thing::Slate, 3), (Thing::Ember, 1)])),
    (Piece::Crate, "Storage", 0, raw([1, 0, 5, 0, 0])),
    (Piece::Hold, "Storage", 0, some(&[(Thing::Bellwood, 5), (Thing::Plate, 3), (Thing::Cord, 2)])),
    (Piece::Mill, "Machines", 0, some(&[(Thing::Plate, 4), (Thing::Cloth, 3), (Thing::Cord, 2)])),
    (Piece::Condenser, "Machines", 0, some(&[(Thing::Plate, 3), (Thing::Pane, 3)])),
    (Piece::Hothouse, "Machines", 0, some(&[(Thing::Pane, 4), (Thing::Bellwood, 3), (Thing::Cell, 1)])),
    (Piece::Dredge, "Machines", 0, some(&[(Thing::Bellsteel, 2), (Thing::Plate, 3), (Thing::Cord, 4)])),
    (Piece::ArcLamp, "Machines", 0, some(&[(Thing::Bellsteel, 1), (Thing::Cell, 2), (Thing::Pane, 1)])),
    (Piece::Table, "Furniture", 0, some(&[(Thing::Bellwood, 3)])),
    (Piece::Fern, "Decor", 0, some(&[(Thing::Brick, 2), (Thing::Kelp, 2)])),
    (Piece::Steps, "Structure", 0, some(&[(Thing::Bellwood, 2), (Thing::Copper, 1)])),
    (Piece::StoneWall, "Walls", 0, some(&[(Thing::Slate, 4)])),
    (Piece::Picket, "Walls", 0, some(&[(Thing::Bellwood, 1)])),
    (Piece::Gate, "Walls", 0, some(&[(Thing::Bellwood, 2), (Thing::Copper, 1)])),
    (Piece::Thatch, "Roofs", 0, some(&[(Thing::Kelp, 5), (Thing::Bellwood, 1)])),
    (Piece::Steeple, "Roofs", 0, some(&[(Thing::Slate, 5), (Thing::Copper, 2)])),
    (Piece::Campfire, "Lights", 0, some(&[(Thing::Slate, 3), (Thing::Bellwood, 2)])),
    (Piece::Bed, "Furniture", 0, some(&[(Thing::Bellwood, 4), (Thing::Cloth, 2)])),
    (Piece::Garden, "Stations", 0, some(&[(Thing::Bellwood, 3), (Thing::Kelp, 4)])),
    (Piece::Chair, "Furniture", 0, some(&[(Thing::Bellwood, 1), (Thing::Kelp, 1)])),
    (Piece::Shelf, "Storage", 0, some(&[(Thing::Bellwood, 3)])),
    (Piece::LampPost, "Lights", 0, some(&[(Thing::Slate, 2), (Thing::Copper, 2), (Thing::Glass, 1), (Thing::Ember, 1)])),
    (Piece::FlowerBed, "Garden", 0, some(&[(Thing::Slate, 1), (Thing::Kelp, 2)])),
    (Piece::Fountain, "Garden", 0, some(&[(Thing::Slate, 6), (Thing::Copper, 2)])),
    (Piece::Statue, "Garden", 0, some(&[(Thing::Slate, 8)])),
    (Piece::Stool, "Furniture", 0, some(&[(Thing::Bellwood, 1)])),
    (Piece::Sofa, "Furniture", 0, some(&[(Thing::Bellwood, 3), (Thing::Cloth, 2)])),
    (Piece::Desk, "Furniture", 0, some(&[(Thing::Bellwood, 4)])),
    (Piece::Bookcase, "Furniture", 0, some(&[(Thing::Bellwood, 4), (Thing::Hide, 1)])),
    (Piece::Wardrobe, "Furniture", 0, some(&[(Thing::Bellwood, 5), (Thing::Copper, 1)])),
    (Piece::Screen, "Furniture", 0, some(&[(Thing::Bellwood, 2), (Thing::Cloth, 1)])),
    (Piece::Rug, "Furniture", 0, some(&[(Thing::Cloth, 2)])),
    (Piece::Runner, "Furniture", 0, some(&[(Thing::Cloth, 1), (Thing::Kelp, 2)])),
    (Piece::Fireplace, "Lights", 0, some(&[(Thing::Slate, 8), (Thing::Ember, 1)])),
    (Piece::Telescope, "Furniture", 0, some(&[(Thing::Copper, 5), (Thing::Glass, 2), (Thing::Bellwood, 1)])),
    (Piece::Vase, "Decor", 0, some(&[(Thing::Shell, 2), (Thing::Kelp, 1)])),
    (Piece::Candles, "Lights", 0, some(&[(Thing::Shell, 1), (Thing::Ember, 1)])),
    (Piece::TeaSet, "Decor", 0, some(&[(Thing::Shell, 3)])),
    (Piece::Globe, "Decor", 0, some(&[(Thing::Copper, 2), (Thing::Glass, 1)])),
    (Piece::MusicBox, "Decor", 0, some(&[(Thing::Copper, 2), (Thing::Bellwood, 1)])),
    (Piece::FishTank, "Decor", 0, some(&[(Thing::Pane, 2), (Thing::Copper, 1)])),
    (Piece::WindChime, "Garden", 0, some(&[(Thing::Copper, 2), (Thing::Cord, 1)])),
    (Piece::Painting, "Decor", 0, some(&[(Thing::Bellwood, 1), (Thing::Cloth, 1)])),
    (Piece::Clock, "Decor", 0, some(&[(Thing::Copper, 3), (Thing::Glass, 1)])),
    (Piece::WallLamp, "Lights", 0, some(&[(Thing::Copper, 1), (Thing::Glass, 1), (Thing::Ember, 1)])),
    (Piece::Trophy, "Decor", 0, some(&[(Thing::Bellwood, 1), (Thing::Carapace, 1)])),
    (Piece::WallShelf, "Furniture", 0, some(&[(Thing::Bellwood, 1)])),
    (Piece::Mirror, "Furniture", 0, some(&[(Thing::Copper, 1), (Thing::Pane, 1)])),
    (Piece::Ivy, "Garden", 0, some(&[(Thing::Kelp, 3)])),
    (Piece::PottedTree, "Garden", 0, some(&[(Thing::Brick, 2), (Thing::Bellwood, 1), (Thing::Kelp, 1)])),
    (Piece::Hedge, "Garden", 0, some(&[(Thing::Kelp, 4), (Thing::Slate, 1)])),
    (Piece::StoneLamp, "Lights", 0, some(&[(Thing::Slate, 3), (Thing::Ember, 1)])),
    (Piece::Well, "Garden", 0, some(&[(Thing::Slate, 8), (Thing::Bellwood, 2), (Thing::Cord, 1)])),
    (Piece::Sundial, "Garden", 0, some(&[(Thing::Slate, 3), (Thing::Copper, 1)])),
    (Piece::Barrel, "Storage", 0, some(&[(Thing::Bellwood, 2), (Thing::Copper, 1)])),
    (Piece::Signpost, "Garden", 0, some(&[(Thing::Bellwood, 2)])),
    (Piece::Parasol, "Garden", 0, some(&[(Thing::Bellwood, 1), (Thing::Cloth, 2)])),
    (Piece::FlagPole, "Garden", 0, some(&[(Thing::Bellwood, 2), (Thing::Cloth, 1)])),
    (Piece::StringLights, "Lights", 0, some(&[(Thing::Bellwood, 1), (Thing::Cord, 1), (Thing::Glass, 2)])),
    (Piece::Brazier, "Lights", 0, some(&[(Thing::Copper, 3), (Thing::Ember, 1)])),
    (Piece::Bell, "Garden", 0, some(&[(Thing::Copper, 6), (Thing::Bellwood, 2)])),
    (Piece::Woodpile, "Garden", 0, some(&[(Thing::Bellwood, 4)])),
    (Piece::PitProp, "Mining", 0, some(&[(Thing::Bellwood, 2)])),
    (Piece::MineLamp, "Mining", 0, some(&[(Thing::Copper, 1), (Thing::Glass, 1), (Thing::Coal, 1)])),
    (Piece::Track, "Mining", 0, some(&[(Thing::Copper, 1), (Thing::Bellwood, 1)])),
    (Piece::Cart, "Mining", 0, some(&[(Thing::Iron, 2), (Thing::Bellwood, 2)])),
    (Piece::Winch, "Mining", 0, some(&[(Thing::Bellwood, 6), (Thing::Cord, 4), (Thing::Iron, 2)])),
    (Piece::DrillRig, "Mining", 0, some(&[(Thing::Iron, 4), (Thing::Plate, 3), (Thing::Cell, 1)])),
    (Piece::Smelter, "Mining", 0, some(&[(Thing::Brick, 8), (Thing::Copper, 4)])),
    (Piece::TideGate, "Home", 0, some(&[(Thing::Slate, 12), (Thing::Bellsteel, 2), (Thing::Gem, 1), (Thing::Copper, 6)])),
    (Piece::BaseStone, "Home", 0, some(&[(Thing::Slate, 8), (Thing::Copper, 4), (Thing::Ember, 2)])),
    (Piece::Slipway, "Sailing", 0, some(&[(Thing::Bellwood, 4), (Thing::Copper, 6), (Thing::Cord, 2)])),
    (Piece::Prow, "Sailing", 0, some(&[(Thing::Bellwood, 5), (Thing::Copper, 3)])),
    (Piece::SternLamp, "Sailing", 0, some(&[(Thing::Copper, 4), (Thing::Glass, 3), (Thing::Ember, 1)])),
    (Piece::Cabin, "Home", 0, FREE), (Piece::Longhouse, "Home", 0, FREE), (Piece::Watchtower, "Home", 0, FREE), (Piece::Workshop, "Home", 0, FREE), (Piece::GardenHouse, "Home", 0, FREE),
    (Piece::Pier, "Home", 0, FREE), (Piece::Yard, "Home", 0, FREE), (Piece::CourtHall, "Home", 0, FREE), (Piece::GateCourt, "Home", 0, FREE),
];
impl Piece {
    fn index(self) -> usize { PIECES.iter().position(|p| p.0 == self).unwrap() }
    pub fn cost(self) -> Cost { PIECES[self.index()].3 }
    pub fn lock(self) -> u8 { PIECES[self.index()].2 }
    pub fn edge(self) -> Option<EdgeKind> {
        Some(match self {
            Piece::Rail => EdgeKind::Rail, Piece::Wall => EdgeKind::Wall, Piece::Porthole => EdgeKind::Porthole, Piece::HalfWall => EdgeKind::HalfWall,
            Piece::Arch => EdgeKind::Arch, Piece::Door => EdgeKind::Door, Piece::Lattice => EdgeKind::Lattice, Piece::Ladder => EdgeKind::Ladder, Piece::Net => EdgeKind::Net, Piece::Bulwark => EdgeKind::Bulwark, Piece::Window => EdgeKind::Window, Piece::Steps => EdgeKind::Steps, Piece::StoneWall => EdgeKind::StoneWall, Piece::Picket => EdgeKind::Picket, Piece::Gate => EdgeKind::Gate,
            _ => return None,
        })
    }
    pub fn item(self) -> Option<Item> {
        Some(match self {
            Piece::Ramp => Item::Ramp, Piece::Still => Item::Still, Piece::Planter => Item::Planter, Piece::Lantern => Item::Lantern, Piece::Hammock => Item::Hammock,
            Piece::Flare => Item::Flare, Piece::Banner => Item::Banner, Piece::Spinner => Item::Spinner, Piece::Nook => Item::Nook, Piece::Locker => Item::Locker, Piece::Helm => Item::Helm, Piece::Sail => Item::Sail, Piece::Engine => Item::Engine,
            Piece::Bench => Item::Bench, Piece::Kiln => Item::Kiln, Piece::Galley => Item::Galley, Piece::Crate => Item::Crate, Piece::Hold => Item::Hold, Piece::Mill => Item::Mill, Piece::Condenser => Item::Condenser,
            Piece::Hothouse => Item::Hothouse, Piece::Dredge => Item::Dredge, Piece::ArcLamp => Item::ArcLamp, Piece::Table => Item::Table, Piece::Fern => Item::Fern,
            Piece::Campfire => Item::Campfire, Piece::Bed => Item::Bed, Piece::Garden => Item::Garden, Piece::Chair => Item::Chair, Piece::Shelf => Item::Shelf, Piece::LampPost => Item::LampPost, Piece::FlowerBed => Item::FlowerBed, Piece::Fountain => Item::Fountain, Piece::Statue => Item::Statue,
            _ => return (self as usize).checked_sub(Piece::Stool as usize).and_then(|n| DECOR.get(n)).copied(),
        })
    }
    pub fn roof(self) -> Option<u8> { match self { Piece::Canopy => Some(0), Piece::Dome => Some(1), Piece::Roof => Some(2), Piece::Thatch => Some(3), Piece::Steeple => Some(4), _ => None } }
    /// Pieces that keep placing while the button is held.
    fn repeats(self) -> bool { self.edge().is_some_and(|e| !matches!(e, EdgeKind::Net | EdgeKind::Door | EdgeKind::Gate | EdgeKind::Steps)) || self.roof().is_some() || matches!(self, Piece::Deck | Piece::Loft | Piece::Plating | Piece::Armour | Piece::Glaze) }
}
fn piece_where(f: impl Fn(Piece) -> bool) -> Piece { PIECES.iter().map(|p| p.0).find(|p| f(*p)).unwrap() }
fn item_piece(i: Item) -> Piece { piece_where(|p| p.item() == Some(i)) }
fn edge_piece(e: EdgeKind) -> Piece { piece_where(|p| p.edge() == Some(e)) }
fn roof_piece(r: u8) -> Piece { piece_where(|p| p.roof() == Some(r)) }
impl EdgeKind {
    fn stands(self) -> bool { !matches!(self, EdgeKind::Ladder | EdgeKind::Net | EdgeKind::Steps) }
    /// Opens and shuts.
    pub fn swings(self) -> bool { matches!(self, EdgeKind::Door | EdgeKind::Gate) }
    /// Height that stops a walker, if any.
    fn height(self, open: bool) -> f32 { match self { EdgeKind::Rail | EdgeKind::Picket => 1.0, EdgeKind::HalfWall => 1.2, EdgeKind::Arch | EdgeKind::Net | EdgeKind::Steps => 0.0, EdgeKind::Door | EdgeKind::Gate if open => 0.0, EdgeKind::Gate => 1.1, _ => 2.4 } }
}
/// Repair costs for the great lantern in the middle of the raft.
pub const HEART: [Cost; 3] = [raw([6, 0, 2, 3, 0]), raw([10, 8, 0, 5, 2]), raw([16, 10, 0, 8, 5])];

#[derive(Clone, Serialize, Deserialize)]
pub struct Tile {
    pub hp: f32,
    pub item: Item,
    pub rot: u8,
    pub grow: f32, // still: sips stored, planter: growth 0..1
    pub canopy: bool,
    #[serde(default)]
    pub roof: u8,
    #[serde(default)]
    pub glaze: u8,
    #[serde(default)]
    pub plated: bool,
    /// Bellsteel armour over the plating.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub steel: bool,
    /// What a crate holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bag: Option<Bag>,
    /// How many lengths a shaft goes down; below zero while its lift is wanted at the top.
    #[serde(default, skip_serializing_if = "level")]
    pub deep: i8,
}
fn level(n: &i8) -> bool { *n == 0 }
impl Item {
    /// Slots of a store.
    pub fn slots(self) -> usize { match self { Item::Crate => 12, Item::Hold => 30, Item::Shelf => 8, Item::Barrel => 6, Item::Cart => 14, Item::DrillRig => 6, _ => 0 } }
    /// Power it makes (above 0) or needs (below).
    pub fn power(self) -> f32 { match self { Item::Mill => 3.0, Item::Condenser | Item::Hothouse | Item::ArcLamp => -1.0, Item::Dredge | Item::DrillRig => -2.0, _ => 0.0 } }
    fn station(self) -> Option<At> { match self { Item::Bench => Some(At::Bench), Item::Kiln | Item::Smelter => Some(At::Kiln), Item::Galley => Some(At::Galley), _ => None } }
    /// Stands the same whichever way it is turned, or always faces the bow.
    fn fixed(self) -> bool { matches!(self, Item::None | Item::Heart | Item::Helm | Item::Sail | Item::Mill | Item::Spinner | Item::ArcLamp | Item::Fern) }
    /// Burns, so animals keep away and meat can be cooked on it.
    pub fn hearth(self) -> bool { matches!(self, Item::Campfire | Item::Fireplace) }
    /// What a light keeps at bay round it.
    fn wards(self) -> f32 { match self { Item::Campfire => 7.0, Item::LampPost | Item::SternLamp => 5.5, Item::Lantern => 4.5, Item::ArcLamp => 9.0, Item::Fireplace | Item::Brazier | Item::StoneLamp => 5.5, Item::StringLights | Item::WallLamp | Item::MineLamp => 4.0, _ => 0.0 } }
    /// Machines and things that only make sense afloat.
    fn seagoing(self) -> bool { matches!(self, Item::Helm | Item::Sail | Item::Engine | Item::Dredge | Item::Flare) }
}
impl Tile {
    pub fn full(&self) -> f32 { if self.steel { 600.0 } else if self.plated { 260.0 } else { 100.0 } }
    pub(crate) fn new(item: Item) -> Self {
        Tile { hp: 100.0, item, rot: 0, grow: 0.0, canopy: false, roof: 0, glaze: 0, plated: false, steel: false, deep: 0, bag: (item.slots() > 0).then(|| Bag::new(item.slots())) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Copper, Shell, Kelp, Glass, Capsule, Ember }
#[derive(Clone)]
pub struct Salvage {
    pub kind: Kind,
    pub pos: Vec3,
    pub rot: f32,
    pub held: bool,
    /// Whose tether has it.
    pub by: u8,
    pub stack: Option<u32>,
}
#[derive(Clone)]
pub struct Stack {
    pub id: u32,
    pub pos: Vec2,
    pub rot: f32,
    pub scale: f32,
    pub variant: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RayState { Circle, Approach, Bite, Hunt, Flee }
#[derive(Clone)]
pub struct Veilray {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: f32,
    pub state: RayState,
    /// Seconds it still burns, and seconds it is stunned for.
    pub burn: f32,
    pub stun: f32,
    pub timer: f32,
    pub orbit: f32,
    pub target: Option<(i32, i32)>,
    pub flash: f32,
    /// Lean into a turn.
    pub roll: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tether { Idle, Charging(f32), Flying, Reeling }

#[derive(Clone, Default)]
pub struct Input {
    pub mx: f32,
    pub mz: f32,
    pub jump: bool,
    pub action: bool,
    pub interact: bool,
    pub sprint: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Event { pub kind: std::borrow::Cow<'static, str>, pub text: String }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target { Tile(Key), Edge(EdgeKey) }
#[derive(Clone, Copy)]
pub struct Ghost { pub target: Target, pub piece: Piece, pub rot: u8, pub ok: bool, pub why: &'static str,
    /// Middle of the hex or edge at floor height, in the frame of the raft.
    pub at: Vec3,
    /// For a piece off the grid: where it goes.
    pub pose: Option<Pose> }
#[derive(Clone, Copy, PartialEq)]
enum Focus { Tile(Key), Door(EdgeKey), Prop(usize) }
/// A flare bolt in flight, for drawing.
#[derive(Clone)]
pub struct Bolt { pub from: Vec3, pub to: Vec3, pub t: f32 }
/// A dart in the air. `kind` counts from the plain one: ember, bell.
#[derive(Clone)]
pub struct Shot { pub pos: Vec3, pub vel: Vec3, pub kind: u8, pub left: f32 }
pub const LANCES: usize = 0;
pub const GLAIVES: usize = 1;
pub const CASTERS: usize = 2;

#[derive(Serialize, Deserialize)]
struct Save {
    tiles: Vec<(Key, Tile)>,
    edges: Vec<(EdgeKey, EdgeKind)>,
    #[serde(default)]
    inv: Vec<i32>,
    #[serde(default)]
    pods: i32,
    #[serde(default)]
    flasks: i32,
    #[serde(default)]
    pack: Bag,
    #[serde(default)]
    kit: Vec<u8>,
    vitals: [f32; 3],
    heart: usize,
    time: f32,
    quest: usize,
    repelled: u32,
    #[serde(default)]
    glazes: Vec<(EdgeKey, u8)>,
    #[serde(default)]
    patterns: u8,
    #[serde(default)]
    isles: u32,
    #[serde(default)]
    ver: u8,
    #[serde(default)]
    gear: u8,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    place: [f32; 2],
    #[serde(default)]
    course: f32,
    /// Cell and how well it is known: 1 told of, 2 seen, 3 visited.
    #[serde(default)]
    known: Vec<(Cell, u8)>,
    #[serde(default)]
    lit: Vec<Cell>,
    #[serde(default)]
    pearls: i32,
    #[serde(default)]
    extras: u8,
    /// What has been taken from each island, and on which day it was last touched.
    #[serde(default)]
    taken: Vec<(Cell, f32, Vec<u16>)>,
    #[serde(default)]
    mark: Option<Cell>,
    #[serde(default)]
    crowned: bool,
    /// Friends who have been aboard, and what they carried.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    crew: Vec<(String, coop::Stowed)>,
    /// What has been built on land.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    camps: Vec<(Cell, Camp)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    loose: Vec<(i32, Pose)>,
    /// Strokes dug into each island.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    mined: Vec<(Cell, String)>,
    /// Pages found, a bit for each, and which of them lay on which reading stand.
    #[serde(default)]
    pages: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stands: Vec<(Cell, u16, [u8; 2])>,
    #[serde(default)]
    rules: Rules,
    /// Old gates that are awake, the bases, and which of them is the main one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    woken: Vec<Cell>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bases: Vec<(Cell, Base)>,
    #[serde(default)]
    home: Option<Cell>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    boats: Vec<boats::Laid>,
}

pub struct World {
    pub tiles: BTreeMap<Key, Tile>,
    pub edges: BTreeMap<EdgeKey, EdgeKind>,
    pub rev: u32, // bumped when the raft changes
    pub pos: Vec3, // feet, raft space
    pub vel: Vec3,
    pub eye_y: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub swimming: bool,
    pub grounded: bool,
    pub bob: f32,
    pub vigor: f32,
    pub water: f32,
    pub food: f32,
    /// What the keeper carries, and the tier of each tool and piece of gear.
    pub pack: Bag,
    pub kit: [u8; KIT],
    /// The crate that stands open.
    pub chest: Option<Key>,
    /// Weapon in hand: lance, glaive or caster. How far a lunge is wound up, and which dart is loaded.
    pub arm: usize,
    pub wind_up: f32,
    pub ammo: u8,
    pub shots_out: Vec<Shot>,
    /// 1 when every machine has the power it wants: aboard, and in the camp.
    pub flow: f32,
    pub flow_land: f32,
    /// Where the camp on the island in sight has its grid; its decks are in `tiles` from level `LAND` up.
    pub camp: Option<Ground>,
    pub camps: BTreeMap<Cell, Camp>,
    /// Pieces that stand off the grid, by the level each has to itself.
    pub loose: BTreeMap<i32, Pose>,
    /// Pieces go where the player points, not on the grid.
    pub free: bool,
    tired: f32,
    /// Blows of the pick that have not yet broken anything.
    blows: u8,
    /// Bits of rock in the air, and kegs with a lit fuse.
    pub chips: Vec<Chip>,
    pub kegs: Vec<Keg>,
    /// What has been dug on islands out of sight.
    mined: BTreeMap<Cell, String>,
    /// Pages found, a bit for each, and which of them lay on which reading stand.
    pub pages: u64,
    stands: lore::Read,
    pub rules: Rules,
    /// Old gates that are awake, the bases, and which of them is the main one.
    pub woken: BTreeSet<Cell>,
    pub bases: BTreeMap<Cell, Base>,
    pub home: Option<Cell>,
    /// The toll road has been called; and journeys made since the game was started.
    pub road: Option<Road>,
    pub trips: u32,
    /// How far the raft stands to the side in the picture behind the menu.
    pub aside: f32,
    /// How wide the player sees, how much the view sways when walking, and how far one press turns a loose piece: only for this player.
    pub wide: f32,
    pub sway: f32,
    pub notch: u8,
    /// The old house one is at.
    visiting: Option<u16>,
    pub moves: crate::pose::Moves,
    faced: f32,
    crushed: f32,
    /// Sunken vaults cut open since the game was started.
    vaults: u32,
    full_told: f32,
    pub tool: usize, // 0 tether, 1 weapon, 2 builder, 3 cutter, 4 pick
    pub piece: usize,
    pub turn: u8,
    pub tether: Tether,
    pub head: Vec3,
    pub head_vel: Vec3,
    pub swing: f32,
    pub salvage: Vec<Salvage>,
    pub stacks: Vec<Stack>,
    pub rays: Vec<Veilray>,
    pub clock: f32, // free running seconds
    pub time: f32,  // days since the start
    pub heart: usize,
    pub quest: usize,
    pub repelled: u32,
    pub events: Vec<Event>,
    pub hurt: f32,
    pub glazes: BTreeMap<EdgeKey, u8>,
    pub open: BTreeSet<EdgeKey>, // doors
    pub glaze: u8,
    pub fold: u8, // rotational symmetry while building: 1, 2, 3 or 6
    pub patterns: u8, // bit per pattern stone read
    pub isle: Option<Island>,
    pub isles: u32,
    /// Seed of the chart, where the raft is in the world, and its heading (a yaw: 0 is north, -z).
    pub seed: u32,
    pub place: Vec2,
    pub course: f32,
    /// At the wheel, how far it is turned (-1 to 1), and how much sail is set (0 to 1).
    pub helm: bool,
    pub rudder: f32,
    pub sail: f32,
    pub known: BTreeMap<Cell, u8>,
    pub lit: BTreeSet<Cell>,
    pub pearls: i32,
    /// Bought from the Tollkeeper: 1 storm canvas, 2 iron keel, 4 long lance.
    pub extras: u8,
    pub mark: Option<Cell>,
    /// The Mother Lens burns.
    pub crowned: bool,
    /// Nearest whirlpool, in the world.
    pub pool: Option<Vec2>,
    /// A back as long as a street, passing alongside: place in the raft's frame, heading there, seconds left.
    pub giant: Option<(Vec3, f32, f32)>,
    taken: BTreeMap<Cell, (f32, Vec<u16>)>,
    giant_in: f32,
    bump: f32,
    pub trading: bool,
    pub ashore: bool,
    /// The boat one sits in (0 for none), and the seat; the first seat steers.
    pub boat: u8,
    pub seat: u8,
    pub boats: Vec<Boat>,
    /// Another ship in sight, and seconds until the next.
    pub passer: Option<Passer>,
    passer_in: f32,
    far_told: f32,
    cold_told: f32,
    pub anchored: bool,
    pub speed: f32,   // current drift speed
    pub breath: f32,
    /// Dive gear made so far: air tank, fins, lamp.
    pub gear: u8,
    pub storm: f32,
    pub flash: f32, // lightning
    pub bolts: Vec<Bolt>,
    pub sprint: f32,
    undo: Vec<Vec<(Target, Piece)>>,
    storm_timer: f32,
    storming: bool,
    repeat: f32,
    stride: f32,
    near_told: bool,
    /// Tests set an island by hand; the chart then keeps out.
    fixed: bool,
    pub rng: Rng,
    spawn: f32,
    stack_spawn: f32,
    ray_spawn: f32,
    /// Veilrays still to come tonight.
    visits: u32,
    next_id: u32,
    prev: Input,
    moved: f32,
    shots: u32,
    /// Whose turn it is to act: 0 is the keeper this raft belongs to, others are friends aboard.
    pub who: u8,
    pub net: coop::Net,
}

impl World {
    pub fn new(seed: u32) -> Self {
        let mut w = World {
            tiles: BTreeMap::new(), edges: BTreeMap::new(), rev: 1,
            woken: BTreeSet::new(), bases: BTreeMap::new(), home: None, road: None, trips: 0, aside: 0.0,
            pos: vec3(0.0, 0.0, -0.92), vel: Vec3::ZERO, eye_y: EYE, yaw: 0.0, pitch: -0.05,
            swimming: false, grounded: true, bob: 0.0,
            vigor: 100.0, water: 80.0, food: 80.0, pack: Bag::new(SLOTS[0]), kit: START, chest: None, arm: 0, wind_up: 0.0, ammo: 0, shots_out: vec![], flow: 1.0, flow_land: 1.0, camp: None, camps: BTreeMap::new(), loose: BTreeMap::new(), free: false, tired: 0.0, blows: 0, chips: vec![], kegs: vec![], mined: BTreeMap::new(), pages: 0, stands: BTreeMap::new(), rules: Rules::default(), wide: 1.0, sway: 1.0, notch: 3, visiting: None, moves: Default::default(), faced: 0.0, crushed: 0.0, vaults: 0, full_told: 0.0,
            tool: 0, piece: 0, turn: 0, tether: Tether::Idle, head: Vec3::ZERO, head_vel: Vec3::ZERO, swing: 0.0,
            salvage: vec![], stacks: vec![], rays: vec![], clock: 0.0, time: 0.30, heart: 0, quest: 0, repelled: 0,
            events: vec![], hurt: 0.0,
            glazes: BTreeMap::new(), open: BTreeSet::new(), glaze: 0, fold: 1, patterns: 0, isle: None, isles: 0,
            seed: seed.max(1), place: Vec2::ZERO, course: 0.0, helm: false, rudder: 0.0, sail: 0.0, known: BTreeMap::new(), lit: BTreeSet::new(), pearls: 0, extras: 0, mark: None, crowned: false, pool: None, giant: None, taken: BTreeMap::new(), giant_in: 150.0, bump: 0.0, trading: false,
            ashore: false, boat: 0, seat: 0, boats: vec![], passer: None, passer_in: 240.0, far_told: 0.0, cold_told: 0.0,
            anchored: false, speed: DRIFT, breath: BREATH, gear: 0, storm: 0.0, flash: 0.0, bolts: vec![], sprint: 0.0, undo: vec![],
            storm_timer: 190.0, storming: false, repeat: 0.0, stride: 0.0, near_told: false, fixed: false, rng: Rng(seed.max(1)), spawn: 0.0, stack_spawn: 35.0, ray_spawn: 0.0, visits: 0,
            next_id: 1, prev: Input::default(), moved: 0.0, shots: 0, who: 0, net: Default::default(),
        };
        for (t, n) in [(Thing::Copper, 4), (Thing::Shell, 5), (Thing::Kelp, 3), (Thing::Glass, 1), (Thing::Pod, 2), (Thing::Flask, 2)] { w.pack.add(t as u8, n); }
        w.tiles.insert((0, 0, 0), Tile::new(Item::Heart));
        for d in DIRS {
            w.tiles.insert((d.0, d.1, 0), Tile::new(Item::None));
        }
        w.tiles.insert(HELM, Tile::new(Item::Helm));
        w.tiles.insert((1, 0, 0), Tile::new(Item::Sail));
        w.first_chart();
        for i in 0..16 {
            w.spawn_salvage(-48.0 + i as f32 * 4.0);
        }
        w.spawn_stack(-62.0, -1.0);
        w.spawn_stack(-26.0, -1.0);
        w.step_isle(0.0);
        w
    }

    // ---- time -------------------------------------------------------------
    pub fn day_t(&self) -> f32 { self.time.fract() }
    /// Seconds in a day.
    pub fn day_len(&self) -> f32 { DAY_LEN * [0.55, 1.0, 2.0][self.rules.day as usize % 3] }
    /// 0 by day, 1 deep at night.
    pub fn night(&self) -> f32 {
        let t = self.day_t();
        smooth(0.70, 0.78, t) + 1.0 - smooth(0.08, 0.16, t).max(if t > 0.5 { 1.0 } else { 0.0 })
    }

    // ---- spawning -----------------------------------------------------------
    fn extent(&self) -> f32 {
        self.tiles.keys().filter(|k| (0..LAND).contains(&k.2)).map(|k| center(k.0, k.1).length()).fold(0.0, f32::max)
    }
    fn spawn_salvage(&mut self, z: f32) {
        let roll = self.rng.f();
        let kind = match roll {
            r if r < 0.27 => Kind::Copper,
            r if r < 0.54 => Kind::Shell,
            r if r < 0.79 => Kind::Kelp,
            r if r < 0.92 => Kind::Glass,
            _ => Kind::Capsule,
        };
        let w = 11.0 + self.extent();
        let x = self.rng.range(-w, w);
        let rot = self.rng.range(0.0, 6.28);
        self.salvage.push(Salvage { kind, pos: vec3(x, 0.0, z), rot, held: false, by: 0, stack: None });
    }
    /// Test hook: makes the nth biome's island abeam, with its nearest beach about 13 m off.
    /// Test hook: this island and no other.
    pub fn hold_isle(&mut self, i: Island) { self.drop_isle(); (self.fixed, self.near_told) = (true, true); self.isle = Some(i); }
    pub fn spawn_isle(&mut self, z: f32) {
        let side = if self.isles % 2 == 0 { 1.0 } else { -1.0 };
        let all: Vec<Biome> = BIOMES.into_iter().chain(RELICS).chain([Biome::Moorage, Biome::Howl, Biome::Bluehole]).chain(BIG).collect();
        let biome = all[self.isles as usize % all.len()];
        let mut isle = Island::new(self.next_id, self.seed ^ self.isles.wrapping_mul(7717), biome, Vec2::ZERO);
        self.next_id += 1;
        if RELICS.contains(&biome) { isle.props[0].kind = PropKind::Beacon; }
        let mut reach: f32 = 0.0;
        let far = biome.half() as i32 - 2;
        for z in -30..=30 { for x in 0..far { if isle.local(vec2(-side * x as f32, z as f32)) > 0.0 { reach = reach.max(x as f32); } } }
        (self.place, self.course) = (Vec2::ZERO, 0.0);
        isle.at = vec2(side * (self.extent() + 13.0 + reach), z);
        isle.pos = isle.at;
        isle.cell = (900 + self.isles as i32, 900);
        self.isles += 1;
        self.drop_isle();
        self.near_told = false;
        self.fixed = true;
        self.stacks.clear();
        self.salvage.retain(|s| s.stack.is_none());
        self.isle = Some(isle);
    }

    // ---- the world ------------------------------------------------------------
    /// Which way the bow points in the world.
    pub fn bow(&self) -> Vec2 { spin(vec2(0.0, -1.0), self.course) }
    /// From the raft's frame to the world and back.
    /// What the small map shows, in metres east and south of the player; the page draws it.
    pub fn around_me(&self) -> serde_json::Value {
        let me = self.pos.xz();
        let rel = |p: Vec2| { let v = spin(p - me, self.course); [(v.x * 10.0).round() / 10.0, (v.y * 10.0).round() / 10.0] };
        let near = |p: Vec2, far: f32| p.distance(me) < far;
        // One dot a hex, however many floors stand on it.
        let floor = |land: bool| -> Vec<[f32; 2]> { self.tiles.keys().filter(|k| !is_loose(k.2) && (k.2 >= LAND) == land && !self.tiles.contains_key(&(k.0, k.1, k.2 - 1))).map(|k| rel(self.spot(k.0, k.1, k.2))).collect() };
        let isle = self.isle.as_ref();
        // Whatever hides stays hidden.
        let beasts: Vec<_> = isle.map_or(vec![], |i| i.beasts.iter().filter(|b| b.act != crate::island::Act::Buried && (b.kind == crate::island::Species::Needlejaw) == self.swimming).map(|b| (i.out(b.pos), matches!(b.act, crate::island::Act::Chase | crate::island::Act::Ready(_) | crate::island::Act::Lunge(_)))).filter(|b| near(b.0, 40.0)).map(|b| (rel(b.0), b.1)).collect());
        let sight = isle.and_then(|i| i.props.iter().find(|p| match p.kind { PropKind::Stone | PropKind::Trader | PropKind::Needle => true, PropKind::Beacon => !self.lit.contains(&i.cell), _ => false }).map(|p| rel(i.out(p.pos.xz()))));
        // Old houses stand out from afar; those not read yet more so.
        let homes: Vec<_> = isle.map_or(vec![], |i| i.houses.iter().map(|h| (rel(i.out(h.at.xz())), !self.stands.contains_key(&(i.cell, h.id)))).collect());
        serde_json::json!({
            "isle": isle.map(|i| (i.id, rel(i.pos))), "homes": homes, "gate": isle.and_then(|i| Some((rel(i.out(i.old_ring()?.pos.xz())), self.woken.contains(&i.cell)))), "stone": self.stone().map(|k| rel(self.spot(k.0, k.1, k.2))), "raft": floor(false), "camp": floor(true), "beasts": beasts, "sight": sight,
            "crew": self.net.mates.iter().map(|m| rel(m.shown.pos.xz())).collect::<Vec<_>>(),
            "rays": self.rays.iter().filter(|r| r.state != RayState::Flee && near(r.pos.xz(), 90.0)).map(|r| rel(r.pos.xz())).collect::<Vec<_>>(),
            "rocks": self.stacks.iter().filter(|s| near(s.pos, 200.0)).map(|s| (rel(s.pos), s.scale)).collect::<Vec<_>>(),
            "pool": self.pool.map(|p| rel(self.from_world(p))),
            // Boats, the one sat in marked; and a ship, which shows for what it is only once it has shown itself.
            "boats": self.boats.iter().map(|b| (rel(self.lies(b).0), self.lies(b).1 + self.course, b.id == self.boat)).collect::<Vec<_>>(),
            "ship": self.passer.as_ref().map(|s| (rel(self.from_world(s.at)), s.yaw, match s.sort { Sort::Derelict => 0, Sort::Pilgrims => 1, Sort::Wreckers => if s.told { 2 } else { 3 } })),
        })
    }
    pub fn to_world(&self, p: Vec2) -> Vec2 { self.place + spin(p, self.course) }
    pub fn from_world(&self, p: Vec2) -> Vec2 { spin(p - self.place, -self.course) }
    fn first_chart(&mut self) {
        self.known.insert((0, 0), 1);
        for (c, b) in chart::landmarks(self.seed) { if matches!(b, Biome::Moorage | Biome::Highmeadow) { self.known.insert(c, 1); } }
        if let Some(c) = chart::mainland(self.seed) { self.known.insert(c, 1); }
    }
    /// Puts the nearest unknown places on the chart, one of the old ones first. Returns how many.
    fn reveal(&mut self, n: usize) -> usize {
        let mut left = n;
        let mut old: Vec<Site> = chart::landmarks(self.seed).into_iter().filter(|l| l.1 != Biome::Howl && !self.known.contains_key(&l.0)).filter_map(|l| chart::site(self.seed, l.0)).collect();
        old.sort_by(|a, b| a.at.distance(self.place).total_cmp(&b.at.distance(self.place)));
        let more = chart::around(self.seed, self.place, 4);
        for s in old.into_iter().take(1).chain(more) {
            if left == 0 { break; }
            if self.known.contains_key(&s.cell) || matches!(s.what, Place::Isle(Biome::Howl)) { continue; }
            self.known.insert(s.cell, 1);
            left -= 1;
        }
        n - left
    }
    /// Lit beacons among the five old places.
    pub fn beacons(&self) -> usize { self.lit.len() }
    /// Lights to be seen from afar: where, and whether it is a lit beacon or the Howl.
    pub fn pillars(&self) -> Vec<(Vec2, bool)> {
        chart::landmarks(self.seed).into_iter().filter_map(|(c, b)| {
            let lit = self.lit.contains(&c) || b == Biome::Howl && self.crowned;
            (lit || b == Biome::Howl && self.known.contains_key(&c)).then(|| chart::site(self.seed, c).map(|s| (s.at, lit))).flatten()
        }).chain(self.bases.iter().filter(|(c, b)| b.level >= 5 && self.has_stone(**c)).filter_map(|(c, _)| Some((chart::site(self.seed, *c)?.at, true)))).collect()
    }
    fn boon(&self, b: Biome) -> bool { chart::landmarks(self.seed).iter().any(|l| l.1 == b && self.lit.contains(&l.0)) }
    /// Every charted place, nearest first, with how well it is known.
    pub fn charted(&self) -> Vec<(Site, u8)> {
        let mut v: Vec<(Site, u8)> = self.known.iter().filter_map(|(c, k)| Some((chart::site(self.seed, *c)?, *k))).collect();
        v.sort_by(|a, b| a.0.at.distance(self.place).total_cmp(&b.0.at.distance(self.place)));
        v
    }
    /// Marks a charted place to steer for, or clears the mark.
    pub fn set_mark(&mut self, c: Cell) { self.mark = if self.mark == Some(c) || !self.known.contains_key(&c) { None } else { Some(c) }; }
    /// How well the wind fills the sails on this course, 0.4 to 1.
    pub fn draw_of_wind(&self) -> f32 {
        if self.boon(Biome::Ring) { return 1.0; }
        0.40 + 0.60 * smooth(-0.95, 0.15, self.bow().dot(WIND))
    }
    fn count(&self, i: Item) -> f32 { self.tiles.values().filter(|t| t.item == i).count() as f32 }
    /// Speed the raft settles at with what is set now.
    fn pace(&self) -> f32 {
        if self.sail < 0.0 { return -0.8; }
        // Nobody aboard: the sails go slack, so a swimmer can catch up.
        if self.deserted() { return DRIFT * 0.6; }
        let fired = self.tiles.values().filter(|t| t.item == Item::Engine && t.grow > 0.0).count() as f32;
        let cloth = self.count(Item::Sail) * self.draw_of_wind() * if self.extras & 1 != 0 { 1.35 } else { 1.0 } * (1.0 + self.storm * 0.25);
        let push = (cloth + fired * 1.8) * self.sail;
        let load = 0.55 + self.decks() as f32 * 0.012;
        (DRIFT * 0.8 + 7.2 * push / (push + load)) * if self.learned(4) { 1.1 } else { 1.0 }
    }
    /// How deep the raft sits in rock or sand at a place and heading; 0 when it floats free.
    fn grounding(&self, place: Vec2, course: f32) -> (f32, Vec2) {
        let (mut worst, mut at) = (0.0f32, Vec2::ZERO);
        let isle = self.isle.as_ref().filter(|i| i.at.distance(place) < i.half + self.extent() + 3.0);
        let turned = |c: Vec2| self.from_world(place + spin(c, course));
        for k in self.tiles.keys().filter(|k| k.2 == 0) {
            let c = center(k.0, k.1);
            if let Some(i) = isle {
                let l = place + spin(c, course) - i.at;
                let deep = (0..6).map(|n| i.local(l + dir_vec(n) * APO)).fold(i.local(l), f32::max);
                if deep + 0.5 > worst { worst = deep + 0.5; at = c; }
                for c2 in &i.piers { let into = R * 1.9 - c2.distance(l); if into > worst { worst = into; at = c; } }
                for p in i.props.iter().filter(|p| p.kind.rise() > 0.0 && p.pos.y + p.kind.rise() * p.scale > -0.3 && p.pos.xz().distance(l) < 12.0) {
                    let feet: [Vec2; 2] = if p.kind == PropKind::Rib { let e = Vec2::from_angle(-p.rot) * 6.6 * p.scale; [e, -e] } else { [Vec2::ZERO; 2] };
                    for f in feet {
                        let r = p.kind.radius().max(0.8) * p.scale + R * 0.9;
                        let into = r - (p.pos.xz() + f).distance(l);
                        if into > worst { worst = into; at = c; }
                    }
                }
            }
            for s in &self.stacks {
                let into = 3.7 * s.scale + R * 0.9 - s.pos.distance(turned(c));
                if into > worst { worst = into; at = c; }
            }
        }
        (worst, at)
    }
    /// Rudder, sails, engines, current, and whatever is in the way.
    fn step_course(&mut self, dt: f32, input: &Input) {
        let wheel = self.wheel(input);
        let helm = wheel.is_some();
        let steer = wheel.map_or(0.0, |w| w.x);
        self.rudder += (steer - self.rudder) * (1.0 - (-dt * 3.0).exp());
        if let Some(input) = wheel.map(|w| Input { mz: w.y, ..Default::default() }) {
            if input.mz > 0.35 { if self.sail < 0.0 { self.sail = 0.0; } self.sail = (self.sail + dt * 0.55).min(1.0); }
            else if input.mz < -0.35 { self.sail = if self.sail > 0.0 { (self.sail - dt * 0.8).max(0.0) } else { -1.0 }; }
            else if self.sail < 0.0 { self.sail = 0.0; }
            if self.sail > 0.3 && self.anchored && self.anyone_out() { self.sail = 0.0; if self.bump <= 0.0 { self.bump = 4.0; self.event("deny", "Somebody is still off the raft"); } }
            if self.sail > 0.3 && self.anchored { self.anchored = false; self.event("anchor", "Anchor up"); }
        } else if self.sail < 0.0 { self.sail = 0.0; }
        let want = if self.anchored { 0.0 } else { self.pace() };
        self.speed += (want - self.speed) * (1.0 - (-dt * if self.anchored { 1.4 } else { 0.55 }).exp());
        for t in self.tiles.values_mut().filter(|t| t.item == Item::Engine && t.grow > 0.0) {
            if self.sail > 0.05 && !self.anchored { t.grow = (t.grow - dt / 90.0 * self.sail).max(0.0); }
        }
        let heavy = 1.0 / (1.0 + self.decks() as f32 * 0.006);
        let mut turn = if self.anchored { 0.0 } else { -self.rudder * (0.20 + 0.30 * (self.speed.abs() / 4.5).min(1.0)) * heavy * if self.speed < -0.2 { -1.0 } else { 1.0 } };
        let mut flow = Vec2::ZERO;
        self.pool = chart::around(self.seed, self.place, 1).into_iter().find(|s| s.what == Place::Gyre && s.at.distance(self.place) < SIGHT).map(|s| s.at).filter(|_| !self.fixed);
        if let Some(c) = self.pool {
            let v = c - self.place;
            let d = v.length();
            if d < POOL && !self.anchored {
                let k = 1.0 - d / POOL;
                let n = v / d.max(0.1);
                flow = n * (0.7 + 2.0 * k) * smooth(0.5, 6.0, d) + vec2(-n.y, n.x) * 5.0 * k * smooth(0.0, 9.0, d);
                turn += k * k * 1.1;
                if d < 11.0 { self.wear_hull(dt * 9.0); }
            }
        }
        // Try the whole move, then turning alone, then nothing.
        let step = (self.bow() * self.speed + flow) * dt;
        let (now, _) = self.grounding(self.place, self.course);
        let (mut to, mut head) = (self.place + step, self.course + turn * dt);
        let (then, _) = self.grounding(to, head);
        let ahead = self.bow() * if self.speed < 0.0 { -1.0 } else { 1.0 };
        // It slides along what it meets, if there is a way round.
        let glance = (then > now.max(0.0)).then(|| (0..12).map(|k| Vec2::from_angle(k as f32 * 0.5236) * (step.length() * 0.7).max(dt * 0.35)).map(|v| (v, self.grounding(self.place + v, self.course).0))
            .filter(|v| v.1 <= now.max(0.0)).max_by(|a, b| (a.0.dot(ahead)).total_cmp(&b.0.dot(ahead)))).flatten().map(|v| v.0);
        if let Some(v) = glance.filter(|v| v.normalize().dot(ahead) > 0.25) {
            if self.bump <= 0.0 && self.speed.abs() > 0.8 { self.event("scrape", ""); self.bump = 2.5; }
            self.speed *= 1.0 - (dt * 0.9).min(0.5);
            to = self.place + v;
            if self.grounding(to, head).0 > now.max(0.0) { head = self.course; }
        } else if then > now.max(0.0) {
            if self.bump <= 0.0 && self.speed.abs() > 0.5 {
                let at = self.grounding(to, head).1;
                let hard = self.speed.abs() > 2.6 && self.extras & 2 == 0;
                if hard { if let Some(t) = self.tiles.iter_mut().find(|(k, _)| k.2 == 0 && center(k.0, k.1) == at) { t.1.hp = (t.1.hp - 9.0 * self.speed.abs()).max(4.0); } }
                self.event(if hard { "crash" } else { "scrape" }, if helm { if hard { "Aground! Hold S to back off" } else { "Aground. Hold S to back off" } } else { "" });
                self.bump = 2.5;
            }
            // With nobody at the wheel it settles where it touched.
            if !helm && !self.anchored { self.anchored = true; self.event("anchor", "The raft touched bottom. Anchor down."); }
            self.sail = self.sail.min(0.0);
            self.speed = -self.speed * 0.25;
            to = self.place + glance.unwrap_or(Vec2::ZERO);
            if self.grounding(to, head).0 > now.max(0.0) { head = self.course; }
        }
        self.bump -= dt;
        let (old, was) = (self.place, self.course);
        self.place = to;
        self.course = (head + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.slide(old, was);
    }
    /// Everything that is not on the raft slides and turns past it.
    fn slide(&mut self, old: Vec2, was: f32) {
        let da = (self.course - was + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let slide = spin(self.place - old, -was);
        let go = |p: Vec2| spin(p - slide, -da);
        let go3 = |p: Vec3| { let q = go(p.xz()); vec3(q.x, p.y, q.y) };
        for s in &mut self.stacks { s.pos = go(s.pos); s.rot -= da; }
        for s in self.salvage.iter_mut().filter(|s| !s.held) { s.pos = go3(s.pos); }
        for r in &mut self.rays { let q = spin(r.pos.xz(), -da); r.pos = vec3(q.x, r.pos.y, q.y); r.yaw -= da; }
        if let Some(g) = &mut self.giant { g.0 = go3(g.0); g.1 -= da; }
        if self.ashore || self.swimming {
            // The current takes a swimmer along with the raft for the better part.
            self.pos = if self.ashore { go3(self.pos) } else { let q = spin(self.pos.xz() - slide * 0.55, -da); vec3(q.x, self.pos.y, q.y) };
            self.yaw -= da;
            let v = spin(self.vel.xz(), -da);
            (self.vel.x, self.vel.z) = (v.x, v.y);
        }
        if let Some(i) = &mut self.isle { i.rot = self.course; i.pos = spin(i.at - self.place, -self.course); }
    }
    /// Wears the outermost deck, but never sinks it below a last scrap.
    fn wear_hull(&mut self, by: f32) {
        self.hurt = self.hurt.max(0.25);
        if let Some((_, t)) = self.tiles.iter_mut().filter(|(k, t)| k.2 == 0 && t.item != Item::Heart).max_by(|a, b| a.1.hp.total_cmp(&b.1.hp)) { t.hp = (t.hp - by).max(4.0); }
    }
    /// Makes the nearest island when it comes into sight and drops the one left behind.
    fn step_world(&mut self, dt: f32) {
        if self.fixed { return; }
        let near = chart::around(self.seed, self.place, 1);
        // Distances to the shore of a plain island; great ones reach further out.
        let here = self.place;
        let gap = |s: &Site| s.at.distance(here) - s.wide();
        let best = near.iter().filter(|s| matches!(s.what, Place::Isle(_))).min_by(|a, b| gap(a).total_cmp(&gap(b)));
        let have = self.isle.as_ref().map(|i| (i.cell, i.at.distance(self.place) - i.half + 60.0));
        let swap = match (have, best) {
            (Some((c, d)), Some(b)) => c != b.cell && d > 150.0 && gap(b) < d - 12.0 || d > SIGHT + 25.0,
            (Some((_, d)), None) => d > SIGHT + 25.0,
            (None, _) => false,
        };
        if swap && !self.ashore && !self.net.folk.iter().any(|f| f.ashore) { self.drop_isle(); self.trading = false; }
        if self.isle.is_none() {
            if let Some(s) = best.filter(|s| gap(s) < SIGHT).copied() { self.make_isle(s); }
        }
        for s in &near {
            let near_by = s.at.distance(self.place) - s.wide() < SIGHT * 0.9;
            let k = self.known.entry(s.cell).or_insert(0);
            if *k < 2 && near_by {
                *k = 2;
                if let Place::Isle(b) = s.what { if let Some(t) = b.title() { self.event("sight", t); } } else { self.event("sight", "A whirlpool. Give it room."); }
            }
        }
        self.known.retain(|_, k| *k > 0);
        if self.mark.and_then(|c| chart::site(self.seed, c)).is_some_and(|s| s.at.distance(self.place) < 62.0 + s.wide()) { self.mark = None; }
        // Now and then something very large keeps the raft company.
        self.giant_in -= dt;
        if self.giant_in <= 0.0 && self.giant.is_none() {
            self.giant_in = self.rng.range(320.0, 560.0);
            let side = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
            if self.isle.as_ref().is_none_or(|i| i.pos.length() > i.half + 70.0) {
                self.giant = Some((vec3(side * (self.extent() + 27.0), -9.0, 24.0), 0.0, 75.0));
                self.event("giant", "Something vast is surfacing beside you");
            } else { self.giant_in = 40.0; }
        }
        let ext = self.extent();
        if let Some((p, yaw, left)) = &mut self.giant {
            *left -= dt;
            let up = if *left > 9.0 { -0.9 } else { -11.0 };
            p.y += (up - p.y) * (1.0 - (-dt * 0.28).exp());
            // Keeps abreast and well clear.
            let want = vec2(p.x.signum() * (ext + 26.0), -6.0);
            let v = want - p.xz();
            let pace = (self.speed + v.y * -0.06).clamp(0.5, 8.0);
            p.z -= pace * dt;
            p.x += v.x.clamp(-1.0, 1.0) * dt;
            *yaw += (0.0 - *yaw) * (1.0 - (-dt * 0.4).exp());
            if *left <= 0.0 { self.giant = None; }
        }
    }
    fn make_isle(&mut self, s: Site) {
        let Place::Isle(b) = s.what else { return };
        let mut i = Island::new(self.next_id, s.seed, b, s.at);
        self.next_id += 1;
        i.cell = s.cell;
        if s.gated() { i.raise_ring(s.seed); }
        if s.relic() { i.props[0].kind = PropKind::Beacon; }
        i.found = self.known.get(&s.cell) == Some(&3);
        i.dived = i.found;
        // Plants and driftings come back after some days; stones and beacons do not.
        if let Some((day, ids)) = self.taken.get_mut(&s.cell) {
            if self.time - *day > 4.0 { ids.retain(|n| *n == 0 || *n >= 60_000); }
            // A chest that was opened stays, open.
            for p in i.props.iter_mut().filter(|p| p.kind == PropKind::Coffer && ids.contains(&p.id)) { p.hp = 0; }
            i.props.retain(|p| p.kind == PropKind::Coffer || !ids.contains(&p.id));
        }
        i.rot = self.course;
        i.pos = spin(i.at - self.place, -self.course);
        if let Some(s) = self.mined.get(&s.cell) { i.dig_all(&crate::island::dig::read(s)); }
        self.near_told = false;
        self.salvage.retain(|s| s.held || s.stack.is_some() || i.height(s.pos.xz()) < -0.6);
        let gone: Vec<u32> = self.stacks.iter().filter(|s| s.pos.distance(i.pos) < i.half + 12.0).map(|s| s.id).collect();
        self.stacks.retain(|s| !gone.contains(&s.id));
        self.salvage.retain(|s| s.stack.is_none_or(|n| !gone.contains(&n)));
        self.isle = Some(i);
        self.pitch_camp();
        self.yield_houses();
        self.yield_ring();
    }
    fn light_beacon(&mut self) {
        let Some(i) = &self.isle else { return };
        let (cell, biome) = (i.cell, i.biome);
        if self.lit.contains(&cell) { return; }
        if !self.afford(&LIGHT) { self.event("deny", "The beacon needs 4 copper, 4 glass and 4 ember"); return; }
        self.pay(&LIGHT);
        self.lit.insert(cell);
        self.pearls += 3;
        let n = RELICS.iter().position(|b| *b == biome).unwrap_or(0);
        self.event("win", format!("Beacon {} of 5. {}", self.beacons().min(5), BOONS[n]));
        if biome == Biome::Stair { for s in chart::around(self.seed, self.place, 2) { if !matches!(s.what, Place::Isle(Biome::Howl)) { self.known.entry(s.cell).or_insert(1); } } }
        self.breath = self.max_breath();
        if self.beacons() >= 5 { for (c, b) in chart::landmarks(self.seed) { if b == Biome::Howl { self.known.entry(c).or_insert(1); self.mark = Some(c); } } }
        else { self.lay_course(); }
        if self.beacons() < 5 && chart::landmarks(self.seed).iter().all(|l| !RELICS.contains(&l.1) || !self.known.contains_key(&l.0) || self.lit.contains(&l.0)) { self.reveal(1); self.lay_course(); }
    }
    /// Marks the nearest old place whose beacon is still dark.
    fn lay_course(&mut self) { self.mark = self.charted().into_iter().find(|(s, _)| s.relic() && !self.lit.contains(&s.cell)).map(|(s, _)| s.cell); }
    fn kindle(&mut self) {
        if self.crowned { return; }
        if self.beacons() < 5 { let n = 5 - self.beacons(); self.event("deny", format!("It is cold. {n} beacon{} still dark.", if n == 1 { " is" } else { "s are" })); return; }
        self.crowned = true;
        self.pearls += 12;
        self.event("win", "The Mother Lens burns. The Howl falls quiet, and the sea is yours.");
    }
    /// Buys from the Tollkeeper.
    pub fn trade(&mut self, n: usize) {
        let Some((_, give, pearls)) = TRADES.get(n) else { return };
        if !self.trading { return; }
        let bit = match n { 7 => 1, 8 => 2, 9 => 4, _ => 0 };
        if bit != 0 && self.extras & bit != 0 { self.event("deny", "You already have it"); return; }
        if !self.afford(give) || self.pearls < *pearls { self.event("deny", if *pearls > 0 { "Not enough pearls" } else { "Not enough to give" }); return; }
        if n == 6 && self.reveal(3) == 0 { self.event("deny", "No blank pages left here. Sail further."); return; }
        self.pay(give);
        self.pearls -= pearls;
        match n { 0..=2 => self.pearls += 1 + self.learned(2) as i32, 3 => self.give(Thing::Copper, 12), 4 => self.give(Thing::Ember, 4), 5 => { self.give(Thing::Pod, 4); self.give(Thing::Flask, 4); } _ => self.extras |= bit }
        self.event(if n < 7 { "loot" } else { "heart" }, TRADES[n].0);
    }
    fn spawn_stack(&mut self, z: f32, side: f32) {
        let id = self.next_id;
        self.next_id += 1;
        let scale = self.rng.range(0.8, 1.35);
        let x = side * (self.extent() + self.rng.range(15.0, 22.0));
        let rot = self.rng.range(0.0, 6.28);
        let variant = (id % 2) as u8;
        self.stacks.push(Stack { id, pos: vec2(x, z), rot, scale, variant });
        // Embers grow on the side facing the raft.
        for i in 0..3 {
            let a = (i as f32 - 1.0) * 0.8;
            let off = vec2(-side * a.cos(), a.sin()) * 4.3 * scale;
            let y = self.rng.range(0.9, 2.2);
            self.salvage.push(Salvage { kind: Kind::Ember, pos: vec3(x + off.x, y, z + off.y), rot: a, held: false, by: 0, stack: Some(id) });
        }
    }
    pub fn spawn_ray(&mut self) {
        let a = self.rng.range(0.0, 6.28);
        self.rays.push(Veilray {
            pos: vec3(a.cos() * 42.0, -2.2, a.sin() * 42.0), yaw: a.cos().atan2(a.sin()), pitch: 0.0, roll: 0.0, hp: 3.0, burn: 0.0, stun: 0.0,
            state: RayState::Circle, timer: self.rng.range(14.0, 20.0), orbit: if self.rng.f() < 0.5 { 1.0 } else { -1.0 }, target: None, flash: 0.0,
        });
    }

    // ---- raft geometry -----------------------------------------------------
    fn surface(&self, k: &Key, t: &Tile, p: Vec2) -> f32 {
        let y = self.floor_y(k.2);
        if t.item == Item::Ramp {
            let f = (self.on_grid(p, k.2) - center(k.0, k.1)).dot(dir_vec(t.rot as usize % 6)) / (2.0 * APO) + 0.5;
            y + f.clamp(0.0, 1.0) * LEVEL_H
        } else {
            y
        }
    }
    /// Highest floor at a place that is not above `max_y`, on the raft or in the camp.
    fn floor_in(&self, land: bool, p: Vec2, max_y: f32) -> Option<f32> {
        if land && self.camp.is_none() { return None; }
        let base = if land { LAND } else { 0 };
        let g = self.on_grid(p, base);
        let (q, r) = hex_at(g);
        let deck = (base..=top_of(base)).filter_map(|l| self.tiles.get(&(q, r, l)).map(|t| self.surface(&(q, r, l), t, p)));
        // Steps lead down from an outer edge.
        let steps = self.edges.iter().filter(|(e, k)| **k == EdgeKind::Steps && (e.2 >= LAND) == land && center(e.0, e.1).distance_squared(g) < 25.0).filter_map(|(e, _)| {
            let n = self.steps_out(e);
            let v = g - edge_mid(e);
            let d = v.dot(n);
            (d > -0.1 && d < STEPS && v.perp_dot(n).abs() < 0.56).then(|| self.floor_y(e.2) - d.max(0.0) * STEEP)
        });
        deck.chain(steps).filter(|y| *y <= max_y).reduce(f32::max)
    }
    fn floor_at(&self, p: Vec2, max_y: f32) -> Option<f32> {
        match (self.floor_in(false, p, max_y), self.floor_in(true, p, max_y)) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) }
    }
    /// Ground height in raft space.
    pub fn ground(&self, p: Vec2) -> f32 { self.isle.as_ref().map_or(-20.0, |i| i.height(p)) - DECK_Y }
    /// Puts the player down where there is room to walk, near the lantern and looking over the bow if possible.
    pub fn put_down(&mut self) {
        let free = |p: Vec2| self.floor_in(false, p, 0.3).is_some_and(|f| f.abs() < 0.1) && self.blocked(p, 0.0).distance(p) < 0.01;
        let best = self.tiles.keys().filter(|k| k.2 == 0).flat_map(|k| { let c = center(k.0, k.1); [c, c + vec2(0.45, 0.0), c - vec2(0.45, 0.0), c + vec2(0.0, 0.45), c - vec2(0.0, 0.45)] }).filter(|p| free(*p))
            .map(|p| {
                let room: f32 = (0..8).map(|k| { let d = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 8.0); (1..=5).take_while(|n| free(p + d * *n as f32 * 0.3)).count() as f32 * if k == 6 { 3.0 } else { 1.0 } }).sum();
                (room - p.length() * 2.0, p)
            }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1);
        let p = best.unwrap_or(vec2(0.0, -0.92));
        (self.pos, self.vel, self.eye_y) = (vec3(p.x, 0.0, p.y), Vec3::ZERO, EYE);
    }
    fn blocked(&self, p: Vec2, y: f32) -> Vec2 {
        const PR: f32 = 0.30;
        let mut p = p;
        let head = y + 1.7;
        for (e, kind) in &self.edges {
            let m = self.edge_at(e);
            if m.distance_squared(p) > 4.0 { continue; }
            let base = self.floor_y(e.2);
            let high = kind.height(self.open.contains(e));
            let top = base + high;
            if high == 0.0 || y + 0.35 > top || head < base { continue; }
            let n = self.edge_out(e);
            let along = vec2(-n.y, n.x);
            let d = p - m;
            let near = m + along * d.dot(along).clamp(-R * 0.5, R * 0.5);
            let v = p - near;
            let l = v.length();
            if l < PR {
                p = near + if l > 1e-4 { v / l } else { n } * PR;
            }
        }
        for (k, t) in &self.tiles {
            let base = self.floor_y(k.2);
            if y > base + 1.1 || head < base { continue; }
            let b = t.item.bulk();
            if !b.solid { continue; }
            let (c, along, long) = self.line(k, t);
            let c = if long > 0.0 { c + along * (p - c).dot(along).clamp(-long, long) } else { c };
            let v = p - c;
            let l = v.length();
            if l < b.r + PR {
                p = c + if l > 1e-4 { v / l } else { Vec2::X } * (b.r + PR);
            }
        }
        if let Some(isle) = &self.isle {
            let l = isle.to(p);
            if l.length() < isle.half {
                for (c, r, base) in isle.solids() {
                    let v = l - c;
                    let d = v.length();
                    if d < r + PR && y + DECK_Y > base - 2.0 && (y + DECK_Y < base + 2.2 || base > isle.land(c) - 1.0) { p = isle.out(c + if d > 1e-4 { v / d } else { Vec2::X } * (r + PR)); }
                }
            }
            p = self.walled(p, y);
            // Slopes over about 50 degrees are too steep to walk up. In dug ground there are steps instead.
            let from = self.pos.xz();
            let cut = |q: Vec2| self.worked(q) && self.foot(q, y + miner::STEP) < self.ground_before(q) - 0.03;
            let steep = |to: Vec2| { let h = self.ground(to); h > y - 0.05 && h - self.ground(from) > to.distance(from) * 1.25 + 0.002 && !cut(from) && !cut(to) };
            if !self.swimming { p = self.unstick(p, y); }
            if !self.swimming && steep(p) {
                let (a, b) = (vec2(p.x, from.y), vec2(from.x, p.y));
                p = if !steep(a) { a } else if !steep(b) { b } else { from };
            }
        }
        // Sides of a ramp cannot be entered from below.
        for k in self.column(p) {
            if let Some(t) = self.tiles.get(&k) {
                if t.item == Item::Ramp {
                    let s = self.surface(&k, t, p);
                    if s > y + 0.6 && y > self.floor_y(k.2) - 0.4 {
                        return self.pos.xz();
                    }
                }
            }
        }
        p
    }
    pub fn eye(&self) -> Vec3 { vec3(self.pos.x, self.eye_y, self.pos.z) }
    pub fn look(&self) -> Vec3 { yaw_pitch_dir(self.yaw, self.pitch) }
    pub fn level(&self) -> i32 { if self.on_land() { return LAND + ((self.pos.y + 0.6 - self.floor_y(LAND)) / LEVEL_H).floor().clamp(0.0, (top_of(LAND) - LAND) as f32) as i32; } ((self.pos.y + 0.6) / LEVEL_H).floor().clamp(0.0, MAX_LEVEL as f32) as i32 }

    // ---- building ----------------------------------------------------------
    pub fn afford(&self, c: &Cost) -> bool { let s = self.stock(); (0..THINGS).all(|i| s[i] >= c[i]) }
    /// Pays from the pack first, then from the crates at hand.
    fn pay(&mut self, c: &Cost) {
        for i in 0..THINGS {
            let mut left = c[i] - self.pack.take(i as u8, c[i]);
            let ashore = self.on_land();
            for (_, t) in self.tiles.iter_mut().filter(|(k, _)| (k.2 >= LAND) == ashore) { if left <= 0 { break; } if let Some(b) = &mut t.bag { left -= b.take(i as u8, left); } }
        }
    }

    fn aim(&self, l: i32) -> Option<Vec2> {
        let (e, d) = (self.eye(), self.look());
        let y = l as f32 * LEVEL_H;
        let dist = if d.y < -0.02 { ((y - e.y) / d.y).max(0.0) } else { 99.0 };
        let flat = d.xz().normalize_or_zero();
        let reach = (dist * d.xz().length()).min(4.6);
        if dist >= 99.0 && d.y > 0.6 { return None; }
        Some(e.xz() + flat * reach)
    }
    /// What a piece costs in this world.
    pub fn price(&self, p: Piece) -> Cost { if let Some(v) = p.plan() { self.plan_price(v) } else if self.rules.gratis { FREE } else { p.cost() } }
    pub fn known(&self, p: Piece) -> bool { self.rules.gratis || p.lock() == 0 || self.patterns >> (p.lock() - 1) & 1 == 1 }
    /// Why a piece cannot go there, or an empty string.
    fn check(&self, piece: Piece, target: Target) -> &'static str {
        const TAKEN: &str = "Something is already here";
        const CLEAR: &str = "Needs clear deck above";
        let land = match target { Target::Tile(k) => k.2, Target::Edge(e) => e.2 } >= LAND;
        let me = if land == self.on_land() { hex_at(self.on_grid(self.pos.xz(), if land { LAND } else { 0 })) } else { (999, 999) };
        let poor = if !self.known(piece) { "Find its pattern stone on an island" } else if self.afford(&self.price(piece)) { "" } else { "Not enough salvage" };
        match target {
            Target::Edge(e) => {
                if piece == Piece::Dismantle || piece == Piece::Glaze { return ""; }
                let k = e.3 as usize;
                let sides = [self.tiles.contains_key(&(e.0, e.1, e.2)), self.tiles.contains_key(&(e.0 + DIRS[k].0, e.1 + DIRS[k].1, e.2))];
                if !sides[0] && !sides[1] { return "Needs a deck beside it"; }
                if let Some(old) = self.edges.get(&e) {
                    // One wall may take another's place.
                    let swap = piece.edge().is_some_and(|k| k != *old && k.stands() && old.stands());
                    return if swap { poor } else { TAKEN };
                }
                if piece == Piece::Net && (e.2 != 0 || sides[0] && sides[1]) { return "Nets hang over open water"; }
                if piece == Piece::Steps && sides[0] && sides[1] { return "Steps lead down from an outer edge"; }
                poor
            }
            Target::Tile(k) => {
                let here = self.tiles.get(&k);
                let above = self.tiles.contains_key(&(k.0, k.1, k.2 + 1));
                if matches!(piece, Piece::Deck | Piece::Loft) {
                    if here.is_some() { return TAKEN; }
                    if k.2 > top_of(k.2) { return "Too high"; }
                    if land { if let Some(why) = self.ground_check(k, piece) { return if why.is_empty() { poor } else { why }; } }
                    if k.2 == 0 {
                        if !DIRS.iter().any(|d| self.tiles.contains_key(&(k.0 + d.0, k.1 + d.1, 0))) { return "Must touch the raft"; }
                        if self.ground(center(k.0, k.1)) + DECK_Y > -0.6 { return "Too shallow here"; }
                        return poor;
                    }
                    return match self.tiles.get(&(k.0, k.1, k.2 - 1)) {
                        None => "Needs deck below",
                        Some(t) if t.item == Item::Ramp || t.canopy || matches!(t.item, Item::Heart | Item::Spinner | Item::Sail | Item::Mill | Item::Fountain | Item::Statue) => CLEAR,
                        _ => poor,
                    };
                }
                let Some(t) = here else { return "Needs a deck" };
                if piece == Piece::Glaze { return ""; }
                if piece == Piece::Plating { return if t.plated { TAKEN } else { poor }; }
                if piece == Piece::Armour { return if t.steel { TAKEN } else if !t.plated { "Needs plating first" } else { poor }; }
                if piece.roof().is_some() {
                    return if t.canopy || above { TAKEN } else if matches!(t.item, Item::Ramp | Item::Heart | Item::Spinner | Item::Sail | Item::Mill) { CLEAR } else { poor };
                }
                if piece == Piece::Dismantle {
                    let bare = t.item == Item::None && !t.canopy && !t.plated;
                    return if t.item == Item::Heart { "The great lantern stays" } else if t.item == Item::Winch && t.grow > 0.1 { "Bring the lift up first" } else if t.bag.as_ref().is_some_and(|b| !b.empty()) { "Empty it first" } else if bare && above { "It holds up the loft" } else if bare && me == (k.0, k.1) { "You are standing on it" } else { "" };
                }
                if t.item != Item::None { TAKEN }
                else if land && piece.item().is_some_and(Item::seagoing) { "This belongs on the raft" }
                else if piece == Piece::BaseStone && !land { "Bases stand on land" }
                else if piece == Piece::BaseStone && self.stone().is_some() { "This island has its stone" }
                else if piece == Piece::Ramp && (k.2 >= top_of(k.2) || above || t.canopy) { CLEAR }
                else if matches!(piece, Piece::Spinner | Piece::Sail | Piece::Mill) && (above || t.canopy) { CLEAR }
                else if me == (k.0, k.1) && !matches!(piece, Piece::Lantern | Piece::Banner | Piece::Hammock | Piece::LampPost) { "Step off this deck first" }
                else { poor }
            }
        }
    }
    fn nearest_side(v: Vec2) -> usize { (0..6).max_by(|a, b| dir_vec(*a).dot(v).total_cmp(&dir_vec(*b).dot(v))).unwrap() }
    /// What the player is pointing at for a piece, before symmetry.
    fn point(&self, piece: Piece) -> Option<Target> {
        if self.swimming { return None; }
        if matches!(piece, Piece::Dismantle | Piece::Glaze) { if let Some(t) = self.loose_hit() { return Some(t); } }
        if self.on_land() { return self.point_ashore(piece); }
        let l = self.level();
        let p = self.aim(l)?;
        let (q, r) = hex_at(p);
        let here = self.tiles.get(&(q, r, l));
        if piece.edge().is_some() {
            here?;
            return Some(Target::Edge(edge_key(q, r, l, Self::nearest_side(p - center(q, r)))));
        }
        match piece {
            Piece::Deck => {
                // Nearest free cell that would hold.
                let mut best: Option<(f32, Key)> = None;
                for dq in -2..=2 { for dr in -2..=2 {
                    let k = (q + dq, r + dr, l);
                    let near = DIRS.iter().any(|d| self.tiles.contains_key(&(k.0 + d.0, k.1 + d.1, l)));
                    if !near || !matches!(self.check(piece, Target::Tile(k)), "" | "Not enough salvage") { continue; }
                    let d = center(k.0, k.1).distance(p);
                    if best.is_none_or(|b| d < b.0) { best = Some((d, k)); }
                }}
                best.filter(|b| b.0 < 2.6).map(|b| Target::Tile(b.1))
            }
            Piece::Loft => { here?; Some(Target::Tile((q, r, l + 1))) }
            Piece::Dismantle | Piece::Glaze => {
                here?;
                let v = p - center(q, r);
                let k = Self::nearest_side(v);
                let e = edge_key(q, r, l, k);
                Some(if v.dot(dir_vec(k)) > APO - 0.45 && self.edges.contains_key(&e) { Target::Edge(e) } else { Target::Tile((q, r, l)) })
            }
            _ => { here?; Some(Target::Tile((q, r, l))) }
        }
    }
    /// Every spot the current piece would go, including its turns around the great lantern.
    pub fn ghosts(&self) -> Vec<Ghost> {
        if self.tool != 2 || self.boat != 0 { return vec![]; }
        let piece = PIECES[self.piece].0;
        if let Some(p) = piece.plan() { return self.plan_ghosts(p); }
        if self.freely() { return self.free_ghosts(piece); }
        let Some(mut target) = self.point(piece) else { return vec![] };
        let land = match target { Target::Tile(k) => k.2, Target::Edge(e) => e.2 } >= LAND;
        // Steps of 30 degrees; walls and ramps only fit the six sides.
        let six = piece.edge().is_some() || piece == Piece::Ramp;
        let mut a = 2 * Self::nearest_side(self.grid_dir(self.look().xz().normalize_or_zero(), land)) as u8 + if six { self.turn & !1 } else { self.turn };
        if let (Target::Edge(e), true) = (target, self.turn > 1 && !matches!(piece, Piece::Dismantle | Piece::Glaze)) {
            // The wall moves round the hex it belongs to.
            let k = self.aimed_hex(e);
            target = Target::Edge(edge_key(k.0, k.1, e.2, (k.2 + self.turn as usize / 2) % 6));
        }
        let mut out: Vec<Ghost> = vec![];
        let fold = if piece == Piece::Dismantle { 1 } else { self.fold.max(1) };
        // Copies go round the great lantern, or round the first deck of a camp.
        let (mq, mr) = if land { self.camp.map_or(match target { Target::Tile(k) => (k.0, k.1), Target::Edge(e) => (e.0, e.1) }, |c| c.mid) } else { (0, 0) };
        for _ in 0..fold {
            if !out.iter().any(|g| g.target == target) {
                let why = self.check(piece, target);
                out.push(Ghost { target, piece, rot: rot_from(a), ok: why.is_empty(), why, at: self.ghost_at(target), pose: None });
            }
            for _ in 0..6 / fold {
                a += 2;
                target = match target {
                    Target::Tile(k) => { let (q, r) = (k.0 - mq, k.1 - mr); Target::Tile((mq - r, mr + q + r, k.2)) }
                    Target::Edge(e) => { let (q, r) = (e.0 - mq, e.1 - mr); Target::Edge(edge_key(mq - r, mr + q + r, e.2, (e.3 as usize + 1) % 6)) }
                };
            }
        }
        out
    }
    pub fn ghost(&self) -> Option<Ghost> { self.ghosts().first().copied() }
    /// Copies the piece, glaze and turn of whatever is in view.
    pub fn pick(&mut self) {
        self.tool = 2;
        let Some(seen) = self.in_view() else { return };
        self.hold(seen);
        self.event("build", "");
    }
    fn remove_tile(&mut self, k: Key) {
        let mut spill = FREE;
        for l in k.2..=top_of(k.2) {
            if let Some(Tile { bag: Some(b), .. }) = self.tiles.remove(&(k.0, k.1, l)) { b.count(&mut spill); }
            for s in 0..6 {
                self.open.remove(&edge_key(k.0, k.1, l, s));
                let n = (k.0 + DIRS[s].0, k.1 + DIRS[s].1, l);
                if !self.tiles.contains_key(&n) { self.edges.remove(&edge_key(k.0, k.1, l, s)); }
            }
        }
        self.rev += 1;
        self.give_all(&spill);
        self.drop_loose();
    }
    /// Takes one piece away and returns it. None if it is no longer there.
    fn take(&mut self, target: Target, want: Option<Piece>) -> Option<Piece> {
        let found = match target {
            Target::Edge(e) => {
                let p = edge_piece(*self.edges.get(&e)?);
                if want.is_some_and(|w| w != p) { return None; }
                self.edges.remove(&e);
                self.glazes.remove(&e);
                self.open.remove(&e);
                p
            }
            Target::Tile(k) => {
                let above = self.tiles.contains_key(&(k.0, k.1, k.2 + 1));
                let me = (k.2 >= LAND) == self.on_land() && hex_at(self.on_grid(self.pos.xz(), k.2)) == (k.0, k.1);
                let base = !self.tiles.contains_key(&(k.0, k.1, k.2 - 1));
                let t = self.tiles.get_mut(&k)?;
                let p = if t.item != Item::None { if t.item == Item::Heart { return None; } item_piece(t.item) }
                    else if t.canopy { roof_piece(t.roof) } else if t.steel { Piece::Armour } else if t.plated { Piece::Plating } else if !base { Piece::Loft } else { Piece::Deck };
                if t.bag.as_ref().is_some_and(|b| !b.empty()) { return None; }
                let same = want.is_none_or(|w| w == p || (w == Piece::Deck && p == Piece::Loft));
                if !same { return None; }
                // The pearl comes out of the crown again.
                if t.item == Item::TideGate && t.grow >= 1.0 && !self.rules.gratis { self.pearls += 1; }
                if is_loose(k.2) { self.tiles.remove(&k); }
                else if t.item != Item::None { t.item = Item::None; t.grow = 0.0; t.bag = None; }
                else if t.canopy { t.canopy = false; }
                else if t.steel { t.steel = false; t.hp = t.hp.min(260.0); }
                else if t.plated { t.plated = false; t.hp = t.hp.min(100.0); }
                else if above || me { return None; }
                else { self.remove_tile(k); }
                p
            }
        };
        self.rev += 1;
        self.loose.remove(&match target { Target::Tile(k) => k.2, Target::Edge(e) => e.2 });
        if let Target::Tile(k) = target { if (LAND..LOOSE).contains(&k.2) { self.settle(); } }
        self.drop_loose();
        Some(found)
    }
    pub fn undo(&mut self) {
        let Some(step) = self.undo.pop() else { self.event("deny", "Nothing to undo"); return };
        let mut n = 0;
        for (t, p) in step.into_iter().rev() {
            if self.take(t, Some(p)).is_some() {
                self.give_all(&self.price(p));
                n += 1;
            }
        }
        if n > 0 { self.event("break", "Undone, salvage returned"); } else { self.event("deny", "That piece has changed since"); }
    }
    pub fn place(&mut self) {
        let gs = self.ghosts();
        let Some(first) = gs.first() else { return };
        if !first.ok {
            self.event("deny", first.why);
            return;
        }
        let piece = PIECES[self.piece].0;
        self.swing = 1.0;
        if let Some(p) = piece.plan() { self.raise(p); return; }
        if first.pose.is_some() { self.place_free(piece, gs); return; }
        if piece == Piece::Dismantle {
            if let Some(b) = self.take(first.target, None) {
                let part = if self.kit[MALLET] > 1 { 1 } else { 2 };
                self.give_all(&self.price(b).map(|n| (n + part - 1) / part));
                self.event("break", "");
            }
            return;
        }
        let mut done = vec![];
        for g in gs {
            // Paying for one copy can leave the next one short.
            if !self.check(piece, g.target).is_empty() { continue; }
            self.pay(&self.price(piece));
            match g.target {
                Target::Edge(e) => {
                    if let Some(k) = piece.edge() { self.open.remove(&e); if let Some(old) = self.edges.insert(e, k) { self.give_all(&self.price(edge_piece(old))); } }
                    self.glazes.insert(e, self.glaze);
                }
                Target::Tile(k) => {
                    let glaze = self.glaze;
                    if matches!(piece, Piece::Deck | Piece::Loft) {
                        if k.2 >= LAND { self.break_ground(k); }
                        self.tiles.insert(k, Tile { glaze, ..Tile::new(Item::None) });
                        if k.2 >= LAND { self.step_up(k); }
                    } else {
                        let t = self.tiles.get_mut(&k).unwrap();
                        if let Some(r) = piece.roof() { t.canopy = true; t.roof = r; }
                        else if piece == Piece::Plating { t.plated = true; t.hp = 260.0; }
                        else if piece == Piece::Armour { t.steel = true; t.hp = 600.0; }
                        else if piece == Piece::Glaze { t.glaze = glaze; }
                        else { t.item = piece.item().unwrap(); t.rot = g.rot; t.grow = 0.0; t.bag = (t.item.slots() > 0).then(|| Bag::new(t.item.slots())); }
                    }
                }
            }
            done.push((g.target, piece));
        }
        if done.is_empty() { return; }
        let done_on_land = done.iter().any(|d| matches!(d.0, Target::Tile(k) if (LAND..LOOSE).contains(&k.2)));
        if piece != Piece::Glaze {
            self.undo.push(done);
            if self.undo.len() > 30 { self.undo.remove(0); }
        }
        self.rev += 1;
        if done_on_land { self.settle(); }
        self.drop_loose();
        self.event("build", "");
    }

    // ---- interaction --------------------------------------------------------
    fn focus(&self) -> Option<Focus> {
        if self.boat != 0 { return None; }
        let k = self.thing_at_hand()?;
        // A boat looked at comes before what merely stands near; only something right in the line of sight is in its way.
        let Some(far) = self.boat_in_view() else { return Some(k) };
        let v = match k {
            Focus::Tile(t) => self.spot(t.0, t.1, t.2),
            Focus::Door(e) => self.edge_at(&e),
            Focus::Prop(n) => { let i = self.isle.as_ref()?; i.out(i.props[n].pos.xz()) }
        } - self.pos.xz();
        (v.length() < far && v.normalize_or_zero().dot(self.look().xz().normalize_or_zero()) > 0.93).then_some(k)
    }
    fn thing_at_hand(&self) -> Option<Focus> {
        let (me, look) = (self.pos.xz(), self.look());
        let f = look.xz().normalize_or_zero();
        if let Some(isle) = &self.isle {
            let eye = self.eye() + Vec3::Y * DECK_Y;
            let hit = isle.props.iter().enumerate().filter(|(_, p)| p.kind.label().is_some() && p.hp > 0)
                .filter(|(_, p)| p.kind != PropKind::Beacon || !self.lit.contains(&isle.cell))
                .map(|(n, p)| { let o = isle.out(p.pos.xz()); let wide = (p.kind.radius() - 0.6).max(0.0); let v = vec3(o.x, p.pos.y + 0.4, o.y) - eye; (n, v * (1.0 - wide / v.length().max(wide + 0.1))) })
                .filter(|(_, v)| v.length() < 3.1 && v.xz().normalize_or_zero().dot(f) > 0.5)
                .filter(|(n, v)| { let q = isle.props[*n].pos.xz(); !isle.worked(q) && isle.house_at(q).is_none() || self.clear(self.eye(), self.eye() + *v) })
                .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
            if let Some((n, _)) = hit { return Some(Focus::Prop(n)); }
        }
        if self.swimming || self.boat != 0 { return None; }
        let door = self.edges.iter().filter(|(e, k)| k.swings() && self.beside(e.2)).map(|(e, _)| (self.edge_at(e) - me, *e))
            .filter(|(v, _)| v.length() < 1.7 && v.normalize_or_zero().dot(f) > 0.5).min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        let tile = self.tiles.iter()
            .filter(|(k, t)| matches!(t.item, Item::Slipway | Item::Fireplace | Item::Barrel | Item::Well | Item::Telescope | Item::MusicBox | Item::Bell | Item::Bookcase | Item::Wardrobe | Item::Campfire | Item::Bed | Item::Garden | Item::Shelf | Item::Heart | Item::Still | Item::Planter | Item::Hammock | Item::Locker | Item::Helm | Item::Engine | Item::Bench | Item::Kiln | Item::Galley | Item::Crate | Item::Hold | Item::Mill | Item::Condenser | Item::Hothouse | Item::Dredge | Item::ArcLamp | Item::Cart | Item::DrillRig | Item::Smelter | Item::TideGate | Item::BaseStone) && self.beside(k.2) || self.by_shaft(k, t))
            .map(|(k, t)| (self.spot(k.0, k.1, k.2) - me, *k, if t.item == Item::Winch { 1.3 } else { 0.6 }))
            .filter(|(v, _, r)| v.length() < 2.3 && (v.normalize_or_zero().dot(f) > 0.55 || v.length() < *r))
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        match (door, tile) {
            (Some(d), Some(t)) if t.0.length() < d.0.length() => Some(Focus::Tile(t.1)),
            (Some(d), _) => Some(Focus::Door(d.1)),
            (None, t) => t.map(|t| Focus::Tile(t.1)),
        }
    }
    fn hurt_tile(&self) -> Option<Key> {
        if self.tool != 2 || self.ashore || self.swimming || self.boat != 0 { return None; }
        let l = self.level();
        let (q, r) = hex_at(self.aim(l)?);
        self.tiles.get(&(q, r, l)).filter(|t| t.hp < t.full() - 1.0).map(|_| (q, r, l))
    }
    /// (label, cost shown beside it, enabled)
    pub fn prompt(&self) -> Option<(String, Cost, bool)> {
        if self.helm { return Some(("Let go of the wheel".into(), FREE, true)); }
        if let Some(p) = self.ship_prompt() { return Some(p); }
        if self.hurt_tile().is_some() {
            return Some(("Mend deck".into(), some(&[(Thing::Copper, 1)]), self.count_of(Thing::Copper) > 0));
        }
        let k = match self.focus().map_or_else(|| Err(self.boat_prompt()), Ok) {
            Err(p) => return p,
            Ok(f) => f,
        };
        let k = match k {
            Focus::Prop(n) if self.isle.as_ref()?.props[n].kind == PropKind::Beacon => return Some(("Light the beacon".into(), LIGHT, self.afford(&LIGHT))),
            Focus::Prop(n) if self.isle.as_ref()?.props[n].kind == PropKind::TideGate => return Some(self.ring_prompt(self.woken.contains(&self.isle.as_ref()?.cell))),
            Focus::Prop(n) => return Some((self.isle.as_ref()?.props[n].kind.label()?.into(), FREE, true)),
            Focus::Door(e) => return Some((format!("{} {}", if self.open.contains(&e) { "Close" } else { "Open" }, if self.edges.get(&e) == Some(&EdgeKind::Gate) { "gate" } else { "door" }), FREE, true)),
            Focus::Tile(k) => k,
        };
        let t = &self.tiles[&k];
        let flow = self.flow_at(k.2);
        Some(match t.item {
            Item::Heart if self.heart < 3 => {
                let c = HEART[self.heart];
                (["Mend the lantern base", "Raise the lantern tower", "Light the great lens"][self.heart].into(), c, self.afford(&c))
            }
            Item::Locker if self.gear < 4 => { let c = GEAR[self.gear as usize]; (["Make an air tank", "Make fins", "Make a dive lamp", "Make a deep collar"][self.gear as usize].into(), c, self.afford(&c)) }
            Item::TideGate => return Some(self.ring_prompt(t.grow >= 1.0)),
            Item::Slipway => ("Order boats".into(), FREE, true),
            Item::BaseStone => (match self.base() { Some((_, _, b)) if self.gift_ready() => format!("Tend {} (a gift lies here)", b.name), Some((_, _, b)) => format!("Tend {}", b.name), None => "Tend the stone".into() }, FREE, true),
            Item::Helm => ("Take the wheel".into(), FREE, true),
            Item::Bench => ("Craft at the workbench".into(), FREE, true),
            Item::Kiln => ("Fire the kiln".into(), FREE, true),
            Item::Galley => ("Cook".into(), FREE, true),
            Item::Campfire | Item::Fireplace => ("Cook over the fire".into(), FREE, true),
            Item::Telescope => if t.grow < 1.0 { ("Search the horizon".into(), FREE, true) } else { ("Nothing new to see today".into(), FREE, false) },
            Item::MusicBox => ("Wind it up".into(), FREE, true),
            Item::Bell => ("Ring the bell".into(), FREE, true),
            Item::Bookcase => ("Read the journal".into(), FREE, true),
            Item::Wardrobe => ("Change clothes".into(), FREE, true),
            Item::Well => (if self.water < 90.0 { "Drink from the well" } else { "Fill a flask" }.into(), FREE, true),
            Item::Winch => return Some(self.lift_prompt(k, t)),
            Item::DrillRig if flow < 0.05 && t.bag.as_ref().is_some_and(Bag::empty) => ("Needs power from a windmill".into(), FREE, false),
            Item::Smelter => (if t.grow > 0.0 { format!("Melting ore, {}%. Fire the kiln", (t.grow * 100.0) as i32) } else { "Fire the kiln".into() }, FREE, true),
            Item::Crate | Item::Hold | Item::Shelf | Item::Barrel | Item::Cart | Item::DrillRig => { let b = t.bag.as_ref()?; (format!("Open ({} of {} slots used)", b.0.iter().filter(|s| s.1 > 0).count(), b.0.len()), FREE, true) }
            Item::Mill => { let (a, b) = self.power(k.2 >= LAND); (format!("Power: {a:.0} made, {b:.0} used"), FREE, false) }
            Item::Dredge => (if flow < 0.05 { "Needs power from a windmill".into() } else if t.grow >= 1.0 { "The dredge needs a crate with room".into() } else { format!("Dredging, {}%", (t.grow * 100.0) as i32) }, FREE, false),
            Item::ArcLamp => (if t.grow < 0.5 { "Needs power from a windmill" } else { "Keeps veilrays well away" }.into(), FREE, false),
            Item::Condenser | Item::Hothouse if t.grow < 1.0 => (if flow < 0.05 { "Needs power from a windmill".into() } else { format!("Working, {}%", (t.grow * 100.0) as i32) }, FREE, false),
            Item::Condenser => (format!("{} ({} left)", if self.water < 90.0 { "Drink" } else { "Fill a flask" }, t.grow as i32), FREE, true),
            Item::Hothouse => (format!("Pick {} pods", t.grow as i32), FREE, true),
            Item::Engine => (format!("Feed the engine ({} of 5)", t.grow.ceil() as i32), some(&[(Thing::Ember, 1)]), self.count_of(Thing::Ember) > 0 && t.grow <= FUEL - 1.0),
            Item::Still if t.grow >= 1.0 => (format!("{} ({} left)", if self.water < 90.0 { "Drink" } else { "Fill a flask" }, t.grow as i32), FREE, true),
            Item::Still => (format!("Condensing water, {}%", (t.grow * 100.0) as i32), FREE, false),
            Item::Planter if t.grow >= 1.0 => (if self.food < 80.0 { "Eat glowfruit" } else { "Pick 2 pods" }.into(), FREE, true),
            Item::Garden if t.grow >= 1.0 => ("Pick 4 pods".into(), FREE, true),
            Item::Hammock | Item::Bed => if self.night() > 0.5 { ("Sleep until dawn".into(), FREE, true) } else { ("Rest here at night".into(), FREE, false) },
            Item::Planter | Item::Garden => (format!("Growing, {}%", (t.grow * 100.0) as i32), FREE, false),
            _ => return None,
        })
    }
    fn interact(&mut self) {
        if self.helm { self.helm = false; return; }
        if self.meet() { return; }
        if let Some(k) = self.hurt_tile() {
            if self.count_of(Thing::Copper) > 0 {
                self.pay(&some(&[(Thing::Copper, 1)]));
                let by = if self.kit[MALLET] > 1 { 120.0 } else { 60.0 };
                let t = self.tiles.get_mut(&k).unwrap();
                t.hp = (t.hp + by).min(t.full());
                self.swing = 1.0;
                self.event("build", "");
            } else {
                self.event("deny", "Mending needs 1 copper");
            }
            return;
        }
        let k = match self.focus() {
            None => { self.step_in_or_out(); return; }
            Some(Focus::Prop(n)) => return self.harvest(n),
            Some(Focus::Door(e)) => {
                if !self.open.remove(&e) { self.open.insert(e); }
                self.event("door", "");
                return;
            }
            Some(Focus::Tile(k)) => k,
        };
        let item = self.tiles[&k].item;
        match item {
            Item::Helm if self.net.folk.iter().any(|f| f.helm && f.who != self.who) => self.event("deny", "Somebody is steering"),
            Item::Helm => {
                // Step up behind it, facing the bow.
                let c = center(k.0, k.1);
                self.pos = vec3(c.x, k.2 as f32 * LEVEL_H, c.y + 0.86);
                self.vel = Vec3::ZERO;
                (self.yaw, self.pitch) = (0.0, -0.04);
                self.helm = true;
                self.event("helm", "");
            }
            Item::Engine => {
                if self.tiles[&k].grow > FUEL - 1.0 { self.event("deny", "The firebox is full"); }
                else if self.count_of(Thing::Ember) < 1 { self.event("deny", "The engine burns ember"); }
                else { self.tiles.get_mut(&k).unwrap().grow += 1.0; self.pay(&some(&[(Thing::Ember, 1)])); self.event("feed", ""); }
            }
            Item::Heart if self.heart < 3 => {
                let c = HEART[self.heart];
                if self.afford(&c) {
                    self.pay(&c);
                    self.heart += 1;
                    self.rev += 1;
                    if self.heart == 3 {
                        self.event("win", "The Tidelantern burns again");
                    } else {
                        self.event("heart", "The lantern grows brighter");
                    }
                } else {
                    self.event("deny", "Not enough salvage");
                }
            }
            Item::Locker if self.gear < 4 => {
                let c = GEAR[self.gear as usize];
                if self.afford(&c) {
                    self.pay(&c);
                    self.event("heart", ["Air tank made: 75 seconds below", "Fins made: swim much faster", "Dive lamp made: it lights itself underwater", "Deep collar made: two minutes of air, and the deep no longer crushes"][self.gear as usize]);
                    self.gear += 1;
                } else { self.event("deny", "Not enough salvage"); }
            }
            Item::Hammock | Item::Bed if self.night() > 0.5 => {
                if self.rays.iter().any(|r| r.state == RayState::Bite) {
                    self.event("deny", "Not while the deck is being chewed");
                    return;
                }
                self.time = if self.day_t() > 0.5 { self.time.floor() + 1.13 } else { self.time.floor() + 0.13 };
                self.vigor = (self.vigor + if item == Item::Bed { 70.0 } else { 35.0 }).min(100.0);
                self.water = (self.water - 14.0).max(5.0);
                self.food = (self.food - 12.0).max(5.0);
                for r in &mut self.rays { r.state = RayState::Flee; r.timer = 5.0; }
                self.event("sleep", "You slept until dawn");
            }
            Item::Bench | Item::Kiln | Item::Smelter | Item::Galley => self.event("craft", match item { Item::Bench => "1", Item::Kiln | Item::Smelter => "2", _ => "3" }),
            Item::Campfire | Item::Fireplace => self.event("craft", "3"),
            Item::Telescope => {
                let t = self.tiles.get_mut(&k).unwrap();
                if t.grow >= 1.0 { return; }
                t.grow = 1.99;
                if self.reveal(1) > 0 { self.event("chart", "You make out a new place, far off"); } else { self.event("chart", "Only open sea"); }
            }
            Item::MusicBox => { self.tiles.get_mut(&k).unwrap().grow = 1.0; self.event("tune", ""); }
            Item::Bell => { self.tiles.get_mut(&k).unwrap().grow = 1.0; self.event("bell", ""); }
            Item::Bookcase => self.event("journal", ""),
            Item::TideGate => if self.tiles[&k].grow >= 1.0 { self.event("gate", ""); } else { self.wake_ring(Some(k)); },
            Item::BaseStone => self.event("base", ""),
            Item::Slipway => self.event("slip", ""),
            Item::Wardrobe => self.event("dress", ""),
            Item::Well => if self.water < 90.0 { self.water = 100.0; self.event("drink", ""); } else { self.give(Thing::Flask, 1); self.event("loot", "+1 flask"); },
            Item::Garden => { let t = self.tiles.get_mut(&k).unwrap(); if t.grow >= 1.0 { t.grow = 0.0; self.give(Thing::Pod, 4); self.event("loot", "+4 pods"); } }
            Item::Crate | Item::Hold | Item::Shelf | Item::Barrel | Item::Cart | Item::DrillRig => { self.chest = Some(k); self.event("crate", ""); }
            Item::Winch => self.use_lift(k),
            Item::Hothouse => { let t = self.tiles.get_mut(&k).unwrap(); let n = t.grow as i32; if n > 0 { t.grow -= n as f32; self.give(Thing::Pod, n); self.event("loot", format!("+{n} pods")); } }
            Item::Still | Item::Planter | Item::Condenser => {
                let t = self.tiles.get_mut(&k).unwrap();
                if t.grow >= 1.0 {
                    t.grow -= 1.0;
                    if item != Item::Planter && self.water >= 90.0 { self.give(Thing::Flask, 1); self.event("loot", "+1 flask"); }
                    else if item == Item::Planter && self.food >= 80.0 { self.tiles.get_mut(&k).unwrap().grow = 0.0; self.give(Thing::Pod, 2); self.event("loot", "+2 pods"); }
                    else if item != Item::Planter {
                        self.water = (self.water + 32.0).min(100.0);
                        self.event("drink", "");
                    } else {
                        t.grow = 0.0;
                        self.food = (self.food + 40.0).min(100.0);
                        self.event("eat", "");
                    }
                }
            }
            _ => {}
        }
    }
    fn harvest(&mut self, n: usize) {
        let day = self.time;
        let isle = self.isle.as_mut().unwrap();
        match isle.props[n].kind {
            PropKind::Beacon => return self.light_beacon(),
            PropKind::TideGate => { let c = isle.cell; if self.woken.contains(&c) { self.event("gate", ""); } else { self.wake_ring(None); } return; }
            PropKind::Needle => return self.kindle(),
            PropKind::Trader => { self.trading = true; return self.event("trade", ""); }
            PropKind::Lectern => { let id = isle.props[n].id; return self.read_desk(id); }
            _ => {}
        }
        let (cell, p) = (isle.cell, &mut isle.props[n]);
        // One blow finishes these.
        if matches!(p.kind, PropKind::Bloom | PropKind::Clam | PropKind::Lampweed) { p.hp = 1; }
        if p.hp <= 1 { let e = self.taken.entry(cell).or_insert((day, vec![])); e.0 = day; e.1.push(p.id); }
        p.hp -= 1;
        p.shake = 1.0;
        self.swing = 1.0;
        let bonus = (self.rng.f() < 0.4) as i32;
        let (i, name, amount) = match p.kind {
            PropKind::Vein => (Thing::Copper, "copper", 2 + bonus),
            PropKind::Tiles => (Thing::Shell, "shell", 2 + bonus),
            PropKind::Reeds => (Thing::Kelp, "kelp", 2 + bonus),
            PropKind::GlassNode => (Thing::Glass, "glass", 1 + bonus),
            PropKind::Bloom => { p.hp = 0; (Thing::Ember, "ember", 1) }
            PropKind::Kelp => (Thing::Kelp, "kelp", 3 + bonus),
            PropKind::Clam => { p.hp = 0; self.pearls += 1; (Thing::Glass, "glass and a pearl", 1) }
            PropKind::Lampweed => { p.hp = 0; self.give(Thing::Pod, 1); self.event("chip", "+1 pod"); return; }
            PropKind::BellTree | PropKind::FanTree | PropKind::RimeTree => (Thing::Bellwood, "bellwood", 2 + bonus),
            PropKind::Boulder | PropKind::Spire | PropKind::SaltSpire | PropKind::Column => (Thing::Slate, "slate", 2 + bonus),
            PropKind::Smoker => { self.give(Thing::Copper, 2); (Thing::Ember, "ember  +2 copper", 1) }
            PropKind::Vault => {
                if p.hp > 0 { self.event("hit", ""); return; }
                self.pearls += 4;
                self.vaults += 1;
                self.give_all(&some(&[(Thing::Cell, 2), (Thing::Bellsteel, 2), (Thing::Pane, 3), (Thing::Cloth, 2)]));
                self.event("treasure", "The vault opens  +4 pearls  +2 glow cells  +2 bellsteel  +3 panes  +2 cloth");
                return;
            }
            PropKind::Puffcap => (Thing::Kelp, "kelp", 3 + bonus),
            PropKind::Chest => { self.collect(Kind::Capsule); return; }
            PropKind::Coffer => { let id = p.id; return self.open_coffer(id); }
            PropKind::Stone => { self.read_stone(); return; }
            _ => return,
        };
        let amount = if self.tool == 3 { (amount + 1) * if self.kit[CUTTER] > 1 { 2 } else { 1 } } else { amount };
        self.give(i, amount);
        self.event("chip", format!("+{amount} {name}"));
    }
    pub fn test_harvest(&mut self) { if self.isle.is_some() { self.harvest(0); } }
    fn read_stone(&mut self) {
        const P: [&str; 3] = ["Pattern learned: glasswork. Dome and lattice", "Pattern learned: tidecraft. Net and flare tower", "Pattern learned: windcraft. Banner and spinner"];
        match (0..3).find(|b| self.patterns >> b & 1 == 0) {
            Some(b) => { self.patterns |= 1 << b; self.event("heart", P[b]); }
            None => { self.give(Thing::Ember, 3); self.event("heart", "The stone gives up its light  +3 ember"); }
        }
        let n = self.reveal(2);
        if n > 0 { self.event("chart", if n == 1 { "One new place on your chart" } else { "Two new places on your chart" }); }
    }
    /// Drops or weighs the anchor.
    pub fn anchor(&mut self) {
        if self.boat != 0 { self.event("deny", "The raft waits at anchor. Your boat stays where you leave it."); return; }
        if self.anchored && self.anyone_out() { self.event("deny", "Get back aboard before raising the anchor"); return; }
        self.anchored = !self.anchored;
        self.event("anchor", if self.anchored { "Anchor down" } else { "Anchor up" });
        if self.anchored { self.sail = 0.0; }
    }
    pub fn max_breath(&self) -> f32 { (if self.gear >= 4 { 120.0 } else if self.gear >= 1 { 75.0 } else { BREATH }) + if self.boon(Biome::Shelf) { 45.0 } else { 0.0 } }
    pub fn eat(&mut self) {
        if self.count_of(Thing::Pod) > 0 && self.food < 98.0 {
            self.pay(&some(&[(Thing::Pod, 1)]));
            self.food = (self.food + 22.0).min(100.0);
            self.event("eat", "");
        }
    }
    pub fn drink(&mut self) {
        if self.count_of(Thing::Flask) > 0 && self.water < 98.0 {
            self.pay(&some(&[(Thing::Flask, 1)]));
            self.water = (self.water + 32.0).min(100.0);
            self.event("drink", "");
        }
    }
    fn collect(&mut self, kind: Kind) {
        const N: [&str; 5] = ["copper", "shell", "kelp", "glass", "ember"];
        let mut gain = [0i32; 5];
        let (mut pod, mut flask) = (0, 0);
        match kind {
            Kind::Copper => gain[0] = 2 + (self.rng.f() < 0.4) as i32,
            Kind::Shell => gain[1] = 2 + (self.rng.f() < 0.5) as i32,
            Kind::Kelp => {
                gain[2] = 2 + (self.rng.f() < 0.5) as i32;
                pod = (self.rng.f() < 0.45) as i32;
            }
            Kind::Glass => gain[3] = 2,
            Kind::Ember => gain[4] = 1,
            Kind::Capsule => {
                gain = [2, 2, 1, 1, (self.rng.f() < 0.5) as i32];
                flask = 1;
                pod = 1;
            }
        }
        if self.boon(Biome::Shoals) { if let Some(g) = gain.iter_mut().find(|g| **g > 0) { *g += 1; } }
        let mut parts = vec![];
        for i in 0..5 {
            if gain[i] > 0 { parts.push(format!("+{} {}", gain[i], N[i])); }
        }
        let mut all = raw(gain);
        (all[Thing::Pod as usize], all[Thing::Flask as usize]) = (pod, flask);
        self.give_all(&all);
        if pod > 0 { parts.push(format!("+{pod} pod")); }
        if flask > 0 { parts.push(format!("+{flask} flask")); }
        self.event(if kind == Kind::Capsule { "treasure" } else { "loot" }, parts.join("  "));
    }

    // ---- step ----------------------------------------------------------------
    pub fn step(&mut self, dt: f32, input: &Input) {
        if self.net.role == Role::Guest { return self.step_guest(dt, input); }
        self.clock += dt;
        self.muster();
        self.step_road(dt);
        self.mind_stone();
        let before = self.night();
        self.time += dt / self.day_len();
        if before < 0.5 && self.night() >= 0.5 { self.nightfall(); }
        if before >= 0.5 && self.night() < 0.5 {
            self.visits = 0;
            for r in &mut self.rays { if r.state != RayState::Flee { r.state = RayState::Flee; r.timer = 9.0; } }
        }
        if before >= 0.5 && self.night() < 0.5 { self.event("dawn", "Dawn. You made it through."); }
        self.swing = (self.swing - dt * 2.6).max(0.0);
        self.hurt = (self.hurt - dt * 1.4).max(0.0);
        if self.helm && (input.jump || self.swimming || self.ashore || !self.tiles.values().any(|t| t.item == Item::Helm)) { self.helm = false; }
        self.step_course(dt, input);
        self.step_weather(dt);
        self.step_isle(dt);
        let hands = Input { mx: 0.0, mz: 0.0, jump: false, sprint: false, ..input.clone() };
        if self.boat == 0 { self.step_player(dt, if self.helm { &hands } else { input }); }
        self.step_boats(dt, input);
        self.ride(dt);
        self.step_tool(dt, input);
        if input.interact && !self.prev.interact { self.interact(); }
        self.step_sea(dt);
        self.touch();
        self.step_rays(dt);
        self.step_vitals(dt);
        self.step_stations(dt);
        self.step_machines(dt);
        self.step_lifts(dt);
        self.step_kegs(dt);
        self.step_chips(dt);
        self.step_shots(dt);
        let (mend, day) = (self.boon(Biome::Ribs), self.day_len());
        let lush = if self.base().is_some_and(|b| b.2.level >= 5) { 2.0 } else { 1.0 };
        for (k, t) in &mut self.tiles {
            let lush = if k.2 >= LAND { lush } else { 1.0 };
            if mend { let full = t.full(); t.hp = (t.hp + dt * 0.8).min(full.max(t.hp)); }
            match t.item {
                Item::Still => t.grow = (t.grow + dt / 28.0).min(3.0),
                Item::Planter => t.grow = (t.grow + lush * dt / 80.0).min(1.0),
                Item::Garden => t.grow = (t.grow + lush * dt / 150.0).min(1.0),
                // A day until there is something new to see; the bell swings out; the music box runs down.
                Item::Telescope => t.grow = (t.grow - dt / day).max(0.0),
                Item::Bell => t.grow = (t.grow - dt / 5.0).max(0.0),
                Item::MusicBox => t.grow = (t.grow - dt / 16.0).max(0.0),
                _ => {}
            }
        }
        self.step_quest();
        self.prev = input.clone();
        self.step_mates(dt);
    }
    fn step_weather(&mut self, dt: f32) {
        self.storm_timer -= dt;
        if self.storm_timer <= 0.0 {
            self.storming = !self.storming;
            self.storm_timer = if self.storming { self.rng.range(70.0, 110.0) } else { self.rng.range(200.0, 340.0) };
            if self.storming { self.event("storm", "A storm is rolling in"); }
        }
        let eye = (!self.crowned && !self.fixed).then(|| chart::landmarks(self.seed).into_iter().find(|l| l.1 == Biome::Howl).and_then(|l| chart::site(self.seed, l.0))).flatten();
        let howl = eye.map_or(0.0, |s| smooth(HOWL, HOWL * 0.55, s.at.distance(self.place)));
        let want = if self.storming { 1.0f32 } else { 0.0 }.max(howl);
        self.storm += (want - self.storm) * (1.0 - (-dt * 0.16).exp());
        self.flash = (self.flash - dt * 2.8).max(0.0);
        if self.storm > 0.6 && self.rng.f() < dt * 0.09 {
            self.flash = 1.0;
            self.event("thunder", "");
        }
    }
    fn step_isle(&mut self, dt: f32) {
        let me = self.pos.xz();
        let night = self.night() > 0.5;
        self.step_world(dt);
        let hearth = self.hearth_ring().map(|h| (h.0, h.1));
        if self.isle.is_none() { self.land(); }
        let Some(isle) = &mut self.isle else { return };
        let (off, isle_near) = (isle.pos.length(), isle.half + 2.0);
        // Nothing hunts within the light of a fire.
        let fires: Vec<(Vec2, f32)> = self.tiles.iter().filter(|(k, t)| k.2 >= LAND && t.item.wards() > 0.0).map(|(k, t)| (self.loose.get(&k.2).map_or_else(|| center(k.0, k.1), |o| vec2(o[0], o[2])), t.item.wards())).chain(hearth).collect();
        let bold = |p: Vec2| fires.iter().all(|f| f.0.distance(p) > f.1);
        // Nor down a mine.
        let open = |p: Vec3| { let l = isle.to(p.xz()); bold(l) && p.y + DECK_Y > isle.height(p.xz()) - 1.2 };
        let calm = self.rules.danger == 0;
        let mut prey = vec![Prey { who: self.who, at: isle.to(me), h: self.pos.y + DECK_Y, ashore: self.ashore && open(self.pos) && !calm, swims: self.swimming && !calm }];
        prey.extend(self.net.folk.iter().filter(|f| f.who != self.who).map(|f| Prey { who: f.who, at: isle.to(f.pos.xz()), h: f.pos.y + DECK_Y, ashore: f.ashore && open(f.pos) && !calm, swims: f.swims && !calm }));
        let bites = isle.step_beasts(dt, &prey, night, &mut self.rng);
        isle.step_poses(dt);
        for p in &mut isle.props { p.shake = (p.shake - dt * 3.0).max(0.0); }
        isle.props.retain(|p| p.hp > 0 || p.shake > 0.0 || p.kind == PropKind::Coffer);
        for (who, b) in bites { if who == self.who { self.wound(b); } else { self.net.hits.push((who, b)); } }
        self.land();
        if !self.near_told && off < isle_near {
            self.near_told = true;
            if !self.anchored { self.event("near", "Land close by. Drop anchor to go ashore."); }
        }
    }
    /// Setting foot on an island, and walking away from the Tollkeeper.
    fn land(&mut self) {
        let me = self.pos.xz();
        let by_pilgrims = self.passer.is_some_and(|s| s.sort == Sort::Pilgrims && self.from_world(s.at).distance(me) < 24.0);
        let Some(isle) = &mut self.isle else { self.trading &= by_pilgrims; return };
        let (name, cell) = (isle.name.clone(), isle.cell);
        let first = self.ashore && !isle.found;
        if first { isle.found = true; }
        let (big, vast) = (isle.biome.big(), isle.biome.vast());
        if first { self.known.insert(cell, 3); self.event("land", name); if vast { self.event("sight", "A mainland. It takes a while to walk across, and there is room for a whole town."); } else if big { self.event("sight", "Plenty of level ground. Open Build to make a camp here."); } }
        if self.trading && by_pilgrims { return; }
        if self.trading && !self.isle.as_ref().is_some_and(|i| i.props.iter().any(|p| p.kind == PropKind::Trader && p.pos.xz().distance(i.to(me)) < 5.0)) { self.trading = false; }
    }
    fn step_stations(&mut self, dt: f32) {
        for b in &mut self.bolts { b.t += dt * 2.2; }
        self.bolts.retain(|b| b.t < 1.0);
        // Nets scoop up whatever drifts into them.
        let nets: Vec<Vec2> = self.edges.iter().filter(|(e, k)| **k == EdgeKind::Net && e.2 == 0).map(|(e, _)| edge_mid(e)).collect();
        if let Some(n) = self.salvage.iter().position(|s| !s.held && s.stack.is_none() && nets.iter().any(|m| m.distance(s.pos.xz()) < 1.9)) {
            let s = self.salvage.remove(n);
            self.collect(s.kind);
        }
        // Flare towers fire on rays by themselves. `grow` is their reload.
        let mut shots = vec![];
        for (k, t) in self.tiles.iter_mut().filter(|(k, t)| t.item == Item::Flare && k.2 < LAND) {
            t.grow = (t.grow + dt / 7.0).min(1.0);
            if t.grow < 1.0 { continue; }
            let c = self.loose.get(&k.2).map_or_else(|| center(k.0, k.1), |o| vec2(o[0], o[2]));
            let y = self.loose.get(&k.2).map_or(k.2 as f32 * LEVEL_H, |o| o[1]);
            let hit = self.rays.iter().position(|r| matches!(r.state, RayState::Bite | RayState::Approach | RayState::Hunt) && r.pos.xz().distance(c) < 13.0);
            if let Some(n) = hit {
                t.grow = 0.0;
                shots.push((n, vec3(c.x, y + 1.7 + DECK_Y, c.y)));
            }
        }
        for (n, from) in shots {
            if self.rays[n].hp <= 0.0 { continue; }
            self.bolts.push(Bolt { from, to: self.rays[n].pos, t: 0.0 });
            self.event("flare", "");
            self.hit_ray(n, 1.0);
        }
    }
    fn step_player(&mut self, dt: f32, i: &Input) {
        let (s, c) = self.yaw.sin_cos();
        let mut wish = vec2(i.mx * c - i.mz * s, -i.mx * s - i.mz * c);
        if wish.length() > 1.0 { wish = wish.normalize(); }
        self.sprint += ((i.sprint && wish.length() > 0.5) as i32 as f32 - self.sprint) * (1.0 - (-dt * 6.0).exp());
        let speed = if self.swimming { (2.7 + 1.1 * self.sprint) * if self.gear >= 2 { 1.45 } else { 1.0 } * if self.kit[SLED] > 0 && self.pos.y < SWIM_Y - 0.3 { 1.7 } else { 1.0 } } else { 3.9 + 2.3 * self.sprint };
        let k = 1.0 - (-dt * if self.grounded { 12.0 } else { 4.0 }).exp();
        let diving = self.swimming && i.mz > 0.1 && (self.pitch < -0.35 || self.pos.y < SWIM_Y - 0.3);
        let flat = if diving { wish * self.pitch.cos() } else { wish };
        let h = self.vel.xz().lerp(flat * speed, k);
        self.vel.x = h.x;
        self.vel.z = h.y;
        let from = self.pos.xz();
        let mut to = self.blocked(from + h * dt, self.pos.y);
        // Head on into a post or a wheel: goes round it. A wall gives no way forward to either side, so it still stops one.
        let ahead = h.normalize_or_zero();
        if !self.swimming && wish.length() > 0.3 && (to - from).dot(ahead) < h.length() * dt * 0.35 {
            let turn = |v: Vec2, a: f32| Vec2::from_angle(a).rotate(v);
            let way = [0.6f32, -0.6, 1.0, -1.0, 1.3, -1.3].into_iter().map(|a| { let t = self.blocked(from + turn(ahead, a) * 0.35, self.pos.y); (a, (t - from).dot(ahead), t) })
                .filter(|(_, d, t)| *d > 0.05 && (self.ashore || self.floor_at(*t, self.pos.y + 0.55).is_some())).max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((a, ..)) = way { to = self.blocked(from + turn(h, a) * dt, self.pos.y); }
        }
        // Only a swimmer at the surface can haul out onto the deck.
        let step = if self.swimming && self.pos.y > SWIM_Y - 0.35 { 2.2 } else { 0.55 };
        self.moved += to.distance(from);
        if self.grounded {
            self.bob += to.distance(from) * 2.2;
            self.stride += to.distance(from);
            if self.stride > 1.5 { self.stride = 0.0; self.event(if self.ashore && self.floor_in(true, to, self.pos.y + 0.2).is_none_or(|f| f < self.pos.y - 0.3) { "foot_sand" } else { "foot_deck" }, ""); }
        }
        self.pos.x = to.x;
        self.pos.z = to.y;
        let swim_y = SWIM_Y;
        let worked = self.worked(to);
        let ground = if worked { self.foot(to, self.pos.y + miner::STEP) } else { self.platform(to, self.pos.y + miner::STEP).map_or(self.ground(to), |f| f.max(self.ground(to))) };
        let ground = self.storey(to, self.pos.y + miner::STEP).map_or(ground, |f| f.max(ground));
        let deck = self.floor_at(to, self.pos.y + step);
        let land = (ground > swim_y + 0.02 || !self.swimming).then_some(ground).filter(|g| *g <= self.pos.y + 0.8);
        let floor = match (deck, land) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) };
        if self.swimming {
            let up = if i.jump { 2.4 } else if diving && self.pitch < -0.15 { self.pitch.sin() * speed * i.mz } else if self.pos.y < swim_y { 0.9 + self.pitch.max(0.0) * 2.0 } else { 0.0 };
            self.vel.y += (up - self.vel.y) * (1.0 - (-dt * 5.0).exp());
        } else {
            self.vel.y -= 13.0 * dt;
        }
        // Ladders: walk into one to climb.
        for (e, _) in self.edges.iter().filter(|(_, k)| **k == EdgeKind::Ladder) {
            let base = self.floor_y(e.2);
            let v = self.edge_at(e) - to;
            if v.length() < 0.62 && wish.dot(v.normalize_or_zero()) > 0.35 && self.pos.y > base - 0.3 && self.pos.y < base + LEVEL_H + 0.05 {
                self.vel.y = 2.7;
                self.grounded = false;
            }
        }
        if i.jump && self.grounded {
            self.vel.y = 4.9;
            self.grounded = false;
            self.event("step", "");
        }
        self.pos.y += self.vel.y * dt;
        // Bump the head on a loft.
        for k in self.column(to) {
            if k.2 == 0 { continue; }
            let under = self.floor_y(k.2) - 0.18;
            if self.vel.y > 0.0 && self.tiles.contains_key(&k) && self.pos.y < under && self.pos.y + 1.7 > under {
                self.pos.y = under - 1.7;
                self.vel.y = 0.0;
            }
        }
        if self.vel.y > 0.0 { if let Some(r) = self.over(to, self.pos.y + 0.6).filter(|r| self.pos.y + 1.7 > *r) { self.pos.y = self.pos.y.min(r - 1.7).max(self.pos.y - 0.2); self.vel.y = 0.0; } }
        let was_swim = self.swimming;
        let stick = self.grounded && self.vel.y <= 0.0;
        self.grounded = false;
        if let Some(f) = floor {
            if self.pos.y <= f || (stick && self.pos.y - f < 0.35 + 0.2 * self.ashore as i32 as f32) {
                self.pos.y = f;
                self.vel.y = 0.0;
                self.grounded = true;
                self.swimming = false;
            }
        }
        // Wading out past chest height turns into swimming.
        if (self.pos.y < swim_y - 0.04 || (self.swimming && !self.grounded)) && !self.dry(to) {
            self.grounded = false;
            self.swimming = true;
            if self.pos.y >= swim_y { self.pos.y = swim_y; self.vel.y = self.vel.y.min(0.0); }
            let bottom = if self.isle.as_ref().is_some_and(|i| i.pos.distance(self.pos.xz()) < i.half * 0.96) { ground } else { DEEP - 1.0 };
            if self.pos.y < bottom { self.pos.y = bottom; self.vel.y = self.vel.y.max(0.0); }
            let near = self.isle.as_ref().is_some_and(|i| i.pos.distance(self.pos.xz()) < i.half + 4.0);
            let far = self.extent() + 16.0;
            // A boat at hand is as good as the raft.
            let near = near || self.boats.iter().any(|b| self.lies(b).0.distance(self.pos.xz()) < 14.0);
            if !near && self.pos.xz().length() > far {
                let p = self.pos.xz().normalize() * far;
                self.pos.x = p.x;
                self.pos.z = p.y;
            }
        }
        self.ashore = self.grounded && self.floor_in(false, to, self.pos.y + 0.1).is_none_or(|f| f < self.pos.y - 0.3);
        if self.ashore {
            self.moor();
        }
        self.step_breath(dt);
        if self.swimming != was_swim { self.event("splash", ""); }
        let v = self.vel;
        let turn = (self.yaw - self.faced + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.faced = self.yaw;
        self.moves.step(dt, vec3(v.z * s - v.x * c, v.y, -v.x * s - v.z * c), self.grounded, self.swimming, turn / dt.max(1e-3), self.pitch);
        let want = self.pos.y + EYE;
        self.eye_y += (want - self.eye_y) * (1.0 - (-dt * 16.0).exp());
    }
    fn step_breath(&mut self, dt: f32) {
        if self.swimming && self.pos.y + EYE < -DECK_Y - 0.1 {
            self.breath -= dt;
            let me = self.pos;
            let (mut air, mut deep) = (false, None);
            if let Some(isle) = &mut self.isle {
                let l = isle.to(me.xz());
                air = isle.props.iter().any(|p| matches!(p.kind, PropKind::AirVent | PropKind::Bell) && p.pos.xz().distance(l) < 1.7 && me.y + DECK_Y < p.pos.y + if p.kind == PropKind::Bell { 4.0 } else { 40.0 });
                if !isle.dived && me.y < -4.0 && l.length() < isle.half - 2.0 { isle.dived = true; deep = Some(isle.deep.name()); }
            }
            if air { self.breath = (self.breath + dt * 22.0).min(self.max_breath()); }
            if let Some(d) = deep { self.event("deep", d); }
            if self.pos.y + EYE + DECK_Y < CRUSH && self.gear < 4 {
                if self.crushed <= 0.0 { self.event("bite", "The deep is crushing you. A deep collar would hold it off."); self.crushed = 8.0; }
                self.breath -= dt * 3.0;
                self.vigor -= dt * 3.5;
                self.hurt = self.hurt.max(0.35);
            }
            self.crushed -= dt;
            if self.breath <= 0.0 { self.vigor -= dt * 14.0; self.hurt = self.hurt.max(0.6); }
        } else { self.breath = (self.breath + dt * 12.0).min(self.max_breath()); }
        self.breath = self.breath.max(0.0);
    }
    fn step_tool(&mut self, dt: f32, i: &Input) {
        let press = i.action && !self.prev.action;
        if self.tool != 1 { self.wind_up = 0.0; }
        if self.tool != 0 && self.tether != Tether::Idle {
            self.drop_tether();
        }
        match self.tool {
            0 => self.step_tether(dt, i.action, press),
            1 => self.step_arms(dt, i),
            3 => { self.tired -= dt; self.step_cutter(press, i.action); }
            4 => { self.tired -= dt; self.step_pick(press, i.action); }
            2 => {
                self.repeat -= dt;
                if press {
                    self.repeat = 0.42;
                    self.place();
                } else if i.action && self.repeat <= 0.0 && PIECES[self.piece].0.repeats() && !self.freely() && self.ghost().is_some_and(|g| g.ok) {
                    self.repeat = 0.16;
                    self.place();
                }
            }
            _ => {}
        }
    }
    fn drop_tether(&mut self) {
        for s in &mut self.salvage { if s.by == self.who { s.held = false; } }
        self.tether = Tether::Idle;
    }
    fn step_tether(&mut self, dt: f32, down: bool, press: bool) {
        let hand = self.eye() + vec3(0.0, DECK_Y - 0.25, 0.0);
        match self.tether {
            Tether::Idle => if press && !self.swimming { self.tether = Tether::Charging(0.0); },
            Tether::Charging(c) => {
                if down {
                    self.tether = Tether::Charging((c + dt * 1.1).min(1.0));
                } else {
                    self.head = hand + self.look() * 0.6;
                    self.head_vel = self.look() * (10.0 + 17.0 * c) * [1.0, 1.0, 1.22, 1.42][self.kit[TETHER] as usize % 4] + Vec3::Y * 2.2;
                    self.tether = Tether::Flying;
                    self.shots += 1;
                    self.event("throw", "");
                }
            }
            Tether::Flying => {
                self.head_vel.y -= 11.0 * dt;
                self.head += self.head_vel * dt;
                if self.attract(1.5) || self.head.distance(hand) > [34.0, 34.0, 48.0, 62.0][self.kit[TETHER] as usize % 4] {
                    self.tether = Tether::Reeling;
                } else if self.head.y < 0.0 {
                    self.head.y = 0.0;
                    self.attract(2.2);
                    self.tether = Tether::Reeling;
                    self.event("plop", "");
                }
            }
            Tether::Reeling => {
                let v = hand - self.head;
                let l = v.length();
                self.head += v / l.max(0.01) * [10.0, 10.0, 15.0, 20.0][self.kit[TETHER] as usize % 4] * dt;
                if l > 3.0 { self.head.y = self.head.y.max(0.05).min(1.6); }
                self.attract(1.3);
                let head = self.head;
                for s in self.salvage.iter_mut().filter(|s| s.held && s.by == self.who) {
                    s.pos = s.pos.lerp(head - Vec3::Y * 0.1, 1.0 - (-dt * 14.0).exp());
                }
                if l < 1.3 {
                    let got: Vec<Kind> = self.salvage.iter().filter(|s| s.held && s.by == self.who).map(|s| s.kind).collect();
                    let who = self.who;
                    self.salvage.retain(|s| !(s.held && s.by == who));
                    self.tether = Tether::Idle;
                    for k in got { self.collect(k); }
                }
            }
        }
    }
    /// The magnet grabs up to three pieces near its head.
    fn attract(&mut self, reach: f32) -> bool {
        let (most, wide) = [(3, 1.0), (3, 1.0), (5, 1.25), (8, 1.9)][self.kit[TETHER] as usize % 4];
        let mut n = self.salvage.iter().filter(|s| s.held && s.by == self.who).count();
        let mut got = false;
        for s in &mut self.salvage {
            if n >= most { break; }
            if !s.held && s.pos.distance(self.head) < reach * wide + if s.stack.is_some() { 0.6 } else { 0.0 } {
                (s.held, s.by) = (true, self.who);
                s.stack = None;
                n += 1;
                got = true;
            }
        }
        if got { self.event("catch", ""); }
        got
    }
    fn step_sea(&mut self, dt: f32) {
        let flow = (self.speed / DRIFT).max(0.0);
        self.spawn -= dt * flow;
        if self.spawn <= 0.0 {
            self.spawn = self.rng.range(1.6, 3.4) * if self.isle.as_ref().is_some_and(|i| i.biome == Biome::Shoals) { 0.5 } else { 1.0 };
            self.spawn_salvage(-50.0);
        }
        self.stack_spawn -= dt * flow;
        if self.stack_spawn <= 0.0 {
            self.stack_spawn = self.rng.range(60.0, 130.0);
            // Keep to the side the island is not on.
            let side = match &self.isle { Some(i) if i.pos.x > 0.0 => -1.0, Some(_) => 1.0, None => if self.rng.f() < 0.5 { -1.0 } else { 1.0 } };
            let spot = vec2(side * 20.0, -115.0);
            if self.isle.as_ref().is_none_or(|i| i.pos.distance(spot) > i.half + 25.0) && self.pool.is_none() { self.spawn_stack(-115.0, side); }
        }
        self.stacks.retain(|s| s.pos.length() < 150.0);
        let live: Vec<u32> = self.stacks.iter().map(|s| s.id).collect();
        let decks: Vec<Vec2> = self.tiles.keys().filter(|k| k.2 == 0).map(|k| center(k.0, k.1)).collect();
        for s in self.salvage.iter_mut().filter(|s| !s.held) {
            if s.stack.is_some() { continue; }
            s.rot += dt * 0.12;
            s.pos.y += (0.0 - s.pos.y) * (1.0 - (-dt * 5.0).exp());
            // Slide around the raft instead of through it.
            for c in &decks {
                let v = s.pos.xz() - *c;
                let l = v.length();
                if l < R + 0.55 {
                    let n = if l > 0.01 { v / l } else { Vec2::X };
                    let side = if n.x.abs() < 0.2 { 0.4 * if s.rot.sin() > 0.0 { 1.0 } else { -1.0 } } else { 0.0 };
                    let p = *c + n * (R + 0.55);
                    s.pos.x = p.x + side * dt * 4.0;
                    s.pos.z = p.y;
                }
            }
        }
        if let Some(i) = &self.isle { self.salvage.retain(|s| s.held || s.stack.is_some() || i.height(s.pos.xz()) < -0.4); }
        self.salvage.retain(|s| match s.stack { Some(id) => live.contains(&id), None => s.held || s.pos.z < 34.0 && s.pos.length() < 75.0 });
    }
    /// Swimmers pick things up by touch.
    fn touch(&mut self) {
        if self.swimming {
            let p = self.pos.xz();
            if let Some(n) = self.salvage.iter().position(|s| !s.held && s.stack.is_none() && s.pos.xz().distance(p) < 1.4) {
                let s = self.salvage.remove(n);
                self.collect(s.kind);
            }
        }
    }
    pub fn warded(&self, p: Vec2) -> bool {
        self.tiles.iter().filter(|(k, _)| k.2 < LAND).any(|(k, t)| {
            let reach = match t.item { Item::Lantern | Item::LampPost | Item::SternLamp | Item::Campfire | Item::Fireplace | Item::Brazier | Item::StoneLamp | Item::StringLights | Item::WallLamp => 3.4, Item::ArcLamp if t.grow > 0.5 => 7.5, Item::Heart => [0.0, 1.0, 3.4, 5.6][self.heart], _ => return false };
            self.mid(k.0, k.1, k.2).distance(p) < reach * if self.learned(1) { 1.25 } else { 1.0 }
        })
    }
    fn pick_target(&mut self, from: Vec2) -> Option<(i32, i32)> {
        let mut c: Vec<(f32, (i32, i32))> = self.tiles.keys().filter(|k| k.2 == 0 && (k.0, k.1) != (0, 0))
            .filter(|k| DIRS.iter().any(|d| !self.tiles.contains_key(&(k.0 + d.0, k.1 + d.1, 0))))
            .map(|k| (center(k.0, k.1).distance(from), (k.0, k.1)))
            .filter(|x| !self.warded(center(x.1 .0, x.1 .1))).collect();
        c.sort_by(|a, b| a.0.total_cmp(&b.0));
        c.truncate(3);
        if c.is_empty() { None } else { let n = self.rng.idx(c.len()); Some(c[n].1) }
    }
    /// The first night is quiet, most nights bring one veilray, later ones two.
    fn nightfall(&mut self) {
        self.visits = match (self.rules.danger, self.time as u32) { (0, _) => 0, (d, 0) => (d > 1) as u32, (d, 1..=4) => d as u32, (d, _) => 1 + d as u32 };
        self.ray_spawn = self.rng.range(15.0, 45.0);
        self.event("night", if self.visits > 0 { "Night falls. A veilray may come, but it avoids lantern light." } else { "Night falls" });
    }
    fn step_rays(&mut self, dt: f32) {
        // One at a time, and never while the raft is left alone.
        let away = self.deserted();
        // By the Howl they come at any hour.
        if !self.crowned && self.isle.as_ref().is_some_and(|i| i.biome == Biome::Howl) && self.visits == 0 && self.rules.danger > 0 { self.visits = 1; self.ray_spawn = self.ray_spawn.max(40.0); }
        if self.visits > 0 && self.rays.is_empty() && !away {
            self.ray_spawn -= dt;
            if self.ray_spawn <= 0.0 {
                self.visits -= 1;
                self.ray_spawn = self.rng.range(70.0, 110.0);
                self.spawn_ray();
            }
        }
        let mut rays = std::mem::take(&mut self.rays);
        for r in &mut rays {
            r.flash = (r.flash - dt * 3.0).max(0.0);
            if r.stun > 0.0 { continue; }
            r.timer -= dt;
            // In a calm world they leave at once.
            if self.rules.danger == 0 && r.state != RayState::Flee { r.state = RayState::Flee; r.timer = 9.0; }
            let prey = self.swimmer(r.pos.xz());
            let player = prey.map_or(self.pos.xz(), |p| p.1);
            let (goal, depth, speed): (Vec2, f32, f32) = match r.state {
                RayState::Circle => {
                    if r.timer <= 0.0 {
                        r.target = if away { None } else { self.pick_target(r.pos.xz()) };
                        // Nothing in the dark to chew on: it moves on.
                        if r.target.is_some() { r.state = RayState::Approach; r.timer = 20.0; } else { r.state = RayState::Flee; r.timer = 9.0; }
                    }
                    if prey.is_some() && r.pos.xz().distance(player) < 9.0 { r.state = RayState::Hunt; r.timer = 2.5; }
                    let ahead = r.pos.z.atan2(r.pos.x) + 0.55 * r.orbit;
                    (vec2(ahead.cos(), ahead.sin()) * (self.extent() + 9.0), -0.45, 3.2)
                }
                RayState::Hunt => {
                    if prey.is_none() || r.pos.xz().distance(player) > 16.0 {
                        r.state = RayState::Circle;
                        r.timer = self.rng.range(8.0, 14.0);
                    } else if r.pos.xz().distance(player) < 2.0 && r.timer <= 0.0 {
                        // One bump, then it loses interest.
                        r.state = RayState::Flee;
                        r.timer = 9.0;
                        match prey { Some((who, _)) if who != self.who => self.net.hits.push((who, 10.0)), _ => self.wound(10.0) }
                    }
                    (player, -0.25, 3.6)
                }
                RayState::Approach => {
                    let t = r.target.filter(|t| self.tiles.contains_key(&(t.0, t.1, 0)) && !self.warded(center(t.0, t.1)));
                    match t {
                        None => { r.state = RayState::Circle; r.timer = 5.0; (r.pos.xz(), -0.4, 3.0) }
                        Some(t) => {
                            let c = center(t.0, t.1);
                            let out = self.outward(t);
                            let g = c + out * (APO + 1.35);
                            // Swing round the raft first when coming from the far side.
                            let via = if (r.pos.xz() - c).dot(out) < 0.5 { c + out * 8.0 + vec2(-out.y, out.x) * 5.0 } else { g };
                            if r.pos.xz().distance(g) < 0.5 {
                                r.state = RayState::Bite;
                                self.event("bite", "A veilray is chewing the deck");
                            }
                            (via, -0.1, 4.4)
                        }
                    }
                }
                RayState::Bite => {
                    let k = r.target.map(|t| (t.0, t.1, 0)).unwrap_or((99, 99, 0));
                    let ok = self.tiles.contains_key(&k) && !self.warded(center(k.0, k.1));
                    if ok {
                        let c = center(k.0, k.1);
                        let t = self.tiles.get_mut(&k).unwrap();
                        t.hp -= dt * 5.0;
                        if t.hp <= 0.0 {
                            self.remove_tile(k);
                            self.event("break", "You lost a deck tile");
                            r.state = RayState::Flee;
                            r.timer = 9.0;
                        }
                        let out = (r.pos.xz() - c).normalize_or_zero();
                        (c + out * (APO + 1.0), 0.32, 1.2)
                    } else {
                        r.state = RayState::Circle;
                        r.timer = 9.0;
                        (r.pos.xz(), -0.4, 2.0)
                    }
                }
                RayState::Flee => (r.pos.xz().normalize_or_zero() * 90.0, -3.4, 5.5),
            };
            let v = goal - r.pos.xz();
            let l = v.length();
            // In open water it can only swim forwards, so it turns in wide, leaning arcs.
            let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let ahead = -vec2(r.yaw.sin(), r.yaw.cos());
            let glide = l > 5.0 && r.state != RayState::Bite && r.state != RayState::Hunt;
            let mut lean = 0.0;
            let mv = if glide {
                let turn = wrap((-v.x).atan2(-v.y) - r.yaw).clamp(-0.9, 0.9);
                r.yaw += turn * dt;
                lean = turn * 0.45;
                // Backs off the deck before it swings away.
                if r.state == RayState::Flee && ahead.dot(v) < 0.0 { v / l * 2.2 } else { ahead * speed }
            } else if l > 0.05 { v / l * speed.min(l / dt.max(1e-3)) } else { Vec2::ZERO };
            r.roll += (lean - r.roll) * (1.0 - (-dt * 2.0).exp());
            r.pos.x += mv.x * dt;
            r.pos.z += mv.y * dt;
            r.pos.y += (depth - r.pos.y) * (1.0 - (-dt * 1.8).exp());
            let face = match (r.state, r.target) {
                (RayState::Bite, Some(t)) => center(t.0, t.1) - r.pos.xz(),
                (RayState::Hunt, _) => player - r.pos.xz(),
                _ => mv,
            };
            if !glide && face.length() > 0.05 {
                r.yaw += wrap((-face.x).atan2(-face.y) - r.yaw) * (1.0 - (-dt * 3.0).exp());
            }
            let p = if r.state == RayState::Bite { 0.28 } else { 0.0 };
            r.pitch += (p - r.pitch) * (1.0 - (-dt * 3.0).exp());
        }
        rays.retain(|r| !(r.state == RayState::Flee && r.timer <= 0.0));
        self.rays = rays;
    }
    fn outward(&self, t: (i32, i32)) -> Vec2 {
        let mut v = Vec2::ZERO;
        for k in 0..6 {
            if !self.tiles.contains_key(&(t.0 + DIRS[k].0, t.1 + DIRS[k].1, 0)) { v += dir_vec(k); }
        }
        // Pick an open side so the ray never sits inside a neighbour.
        let v = if v.length() < 0.2 { center(t.0, t.1).normalize_or_zero() } else { v.normalize() };
        (0..6).filter(|k| !self.tiles.contains_key(&(t.0 + DIRS[*k].0, t.1 + DIRS[*k].1, 0)))
            .map(dir_vec).max_by(|a, b| a.dot(v).total_cmp(&b.dot(v))).unwrap_or(v)
    }
    fn step_vitals(&mut self, dt: f32) {
        let dt_need = dt * if self.learned(0) { 0.8 } else { 1.0 } * [0.0, 1.0, 1.6][self.rules.needs as usize % 3] * if self.homely(2) { 0.0 } else { 1.0 };
        self.water = (self.water - dt_need * 0.24).max(0.0);
        self.food = (self.food - dt_need * 0.17).max(0.0);
        if self.water <= 0.0 { self.vigor -= dt * 1.6; }
        if self.food <= 0.0 { self.vigor -= dt * 1.1; }
        if self.water > 35.0 && self.food > 35.0 { self.vigor = (self.vigor + dt * if self.homely(2) { 2.7 } else if self.learned(5) && !self.ashore && !self.swimming { 1.8 } else { 0.9 }).min(100.0); }
        if self.vigor <= 0.0 && self.wake_at_stone() {
            self.chest = None;
            self.drop_tether();
            (self.vigor, self.water, self.food, self.breath) = (60.0, self.water.max(45.0), self.food.max(45.0), self.max_breath());
            self.event("down", "You blacked out and woke by your base stone. Nothing is lost.");
        }
        if self.vigor <= 0.0 {
            // Wash back aboard with a lighter pack.
            for s in &mut self.pack.0 { s.1 -= s.1 / 3; }
            self.chest = None;
            self.vigor = 60.0;
            self.water = self.water.max(45.0);
            self.food = self.food.max(45.0);
            self.pos = vec3(0.0, 0.0, -1.9);
            self.eye_y = EYE;
            self.vel = Vec3::ZERO;
            self.swimming = false;
            self.ashore = false;
            self.boat = 0;
            self.helm = false;
            self.breath = self.max_breath();
            self.drop_tether();
            for r in &mut self.rays { r.state = RayState::Flee; r.timer = 6.0; }
            self.event("down", "You blacked out and washed back aboard. A third of your salvage is gone.");
        }
    }
    pub fn quest_text(&self) -> &'static str {
        const Q: [&str; GOALS] = [
            "Hold and release to throw the tether at floating salvage",
            "Reel in 5 pieces of shell and 4 copper",
            "Switch to the mallet and add a deck tile",
            "Take the wheel and set the sail",
            "Build a still for fresh water",
            "Build a planter to grow glowfruit",
            "Build a workbench and make a cutter at it",
            "Mend the great lantern's base",
            "Steer to an island, drop anchor and swim ashore",
            "Cut bellwood from a tree and slate from a boulder",
            "Climb to the island's pattern stone",
            "Pull embers off the basalt stacks and build a lantern post",
            "Build a kiln and press copper into plate",
            "Raise the lantern tower",
            "Follow your chart to the Moorage and find the Tollkeeper",
            "Find an old gate on an island and set a pearl in it",
            "Wake a second gate, then take the toll road",
            "Set a base stone on an island (Build, Home)",
            "Build a windmill, and a machine for it to drive",
            "Light the great lens",
            "Dive and cut open a sunken vault",
            "Sail to one of the five old places and light its beacon",
            "Light all five beacons",
            "Sail into the Howl and kindle the Mother Lens",
        ];
        Q.get(self.quest).copied().unwrap_or("The Mother Lens burns. Every horizon is open, keeper.")
    }
    fn has(&self, i: Item) -> bool { self.tiles.values().any(|t| t.item == i) }
    fn step_quest(&mut self) {
        let done = match self.quest {
            0 => self.shots > 0,
            1 => self.count_of(Thing::Shell) >= 5 && self.count_of(Thing::Copper) >= 4 || self.tiles.len() > 7,
            2 => self.tiles.len() > 7,
            3 => self.helm && self.sail > 0.4,
            4 => self.has(Item::Still),
            5 => self.has(Item::Planter),
            6 => self.kit[CUTTER] > 0,
            7 => self.heart >= 1,
            8 => self.ashore,
            9 => self.count_of(Thing::Bellwood) > 0 && self.count_of(Thing::Slate) > 0,
            10 => self.patterns > 0,
            11 => self.has(Item::Lantern),
            12 => self.count_of(Thing::Plate) > 0,
            13 => self.heart >= 2,
            14 => self.trading,
            15 => !self.woken.is_empty() || self.trips > 0,
            16 => self.trips > 0,
            17 => self.home.is_some(),
            18 => self.has(Item::Mill) && self.tiles.values().any(|t| t.item.power() < 0.0),
            19 => self.heart >= 3,
            20 => self.vaults > 0 || self.beacons() >= 1,
            21 => self.beacons() >= 1,
            22 => self.beacons() >= 5,
            23 => self.crowned,
            _ => false,
        };
        if done {
            self.quest += 1;
            // There is always one of the old places to make for.
            if self.quest == 21 && !chart::landmarks(self.seed).iter().any(|l| RELICS.contains(&l.1) && self.known.contains_key(&l.0)) { self.reveal(1); }
            // Lay the course for goals that lie across the water.
            let goal = match self.quest { 14 => Some(vec![Biome::Moorage]), 21 | 22 => Some(RELICS.to_vec()), 23 => Some(vec![Biome::Howl]), _ => None };
            if let Some(b) = goal { if let Some((s, _)) = self.charted().into_iter().find(|(s, _)| matches!(s.what, Place::Isle(x) if b.contains(&x)) && !self.lit.contains(&s.cell)) { self.mark = Some(s.cell); } }
            let q = self.quest_text();
            self.event("quest", q);
        }
    }

    // ---- save ------------------------------------------------------------------
    pub fn save(&self) -> String {
        serde_json::to_string(&self.record()).unwrap_or_default()
    }
    fn record(&self) -> Save {
        Save {
            tiles: self.tiles.iter().filter(|(k, _)| k.2 < LAND).map(|(k, v)| (*k, v.clone())).collect(),
            edges: self.edges.iter().filter(|(k, _)| k.2 < LAND).map(|(k, v)| (*k, *v)).collect(),
            inv: vec![], pods: 0, flasks: 0, pack: self.pack.clone(), kit: self.kit.to_vec(),
            vitals: [self.vigor, self.water, self.food],
            heart: self.heart, time: self.time, quest: self.quest, repelled: self.repelled,
            glazes: self.glazes.iter().filter(|(k, _)| k.2 < LAND).map(|(k, v)| (*k, *v)).collect(), patterns: self.patterns, isles: self.isles, ver: 6, gear: self.gear,
            seed: self.seed, place: self.place.into(), course: self.course, known: self.known.iter().map(|(c, k)| (*c, *k)).collect(), lit: self.lit.iter().copied().collect(), pearls: self.pearls, extras: self.extras,
            taken: self.taken.iter().map(|(c, t)| (*c, t.0, t.1.clone())).collect(), mark: self.mark, crowned: self.crowned, crew: self.crew(), camps: self.all_camps(), loose: self.loose.range(..0).map(|(l, p)| (*l, *p)).collect(), mined: self.all_mined(), pages: self.pages, stands: self.stands.iter().map(|(k, p)| (k.0, k.1, *p)).collect(), rules: self.rules,
            woken: self.woken.iter().copied().collect(), bases: self.bases.iter().map(|(c, b)| (*c, b.clone())).collect(), home: self.home, boats: self.boats.iter().map(Boat::laid).collect(),
        }
    }
    pub fn load(&mut self, s: &str) -> bool {
        let Ok(s) = serde_json::from_str::<Save>(s) else { return false };
        self.net.known = s.crew.iter().take(coop::BUNKS).cloned().collect();
        if !s.tiles.iter().any(|(k, t)| *k == (0, 0, 0) && t.item == Item::Heart) || s.heart > 3 { return false; }
        let mut tiles: Vec<_> = s.tiles.into_iter().filter(|(k, _)| k.2 <= MAX_LEVEL + 1).collect();
        let mut edges: Vec<_> = s.edges.into_iter().filter(|(k, _)| k.2 <= MAX_LEVEL + 1).collect();
        self.loose = pair(s.loose, &mut tiles, &mut edges, false).into_iter().collect();
        (self.tiles, self.edges) = (tiles.into_iter().collect(), edges.into_iter().collect());
        // Engines used to face one way, whatever was asked.
        if s.ver < 4 { for t in self.tiles.values_mut().filter(|t| t.item == Item::Engine) { t.rot = 11; } }
        (self.camps, self.camp, self.isle) = (s.camps.into_iter().map(|(c, k)| (c, k.sound())).collect(), None, None);
        self.mined = s.mined.into_iter().filter(|m| m.1.len() <= crate::island::dig::MOST * 7).collect();
        self.pages = s.pages & ((1 << lore::PAGES.len()) - 1);
        self.rules = s.rules;
        self.woken = s.woken.into_iter().collect();
        self.bases = s.bases.into_iter().map(|(c, mut b)| { b.level = b.level.clamp(1, 5); b.name = coop::plain(&b.name, 20); (c, b) }).collect();
        self.home = s.home;
        self.boats = s.boats.iter().take(FLEET).enumerate().filter_map(|(n, l)| Boat::from(n, l)).collect();
        (self.boat, self.passer) = (0, None);
        self.stands = s.stands.into_iter().map(|(c, n, p)| ((c, n), p.map(|x| x.min(lore::PAGES.len() as u8 - 1)))).collect();
        self.kegs.clear();
        self.kit = START;
        for (k, t) in s.kit.iter().enumerate().take(KIT) { self.kit[k] = (*t).clamp(START[k], 3); }
        if s.ver < 3 {
            // Before there were slots, everything was a plain count.
            self.pack = Bag::default();
            let mut all = FREE;
            for (k, n) in s.inv.iter().enumerate().take(5) { all[k] = *n; }
            (all[Thing::Pod as usize], all[Thing::Flask as usize]) = (s.pods, s.flasks);
            for (k, n) in all.into_iter().enumerate() { let mut n = n.min(999); while n > 0 { let k2 = n.min(ABOUT[k].1); self.pack.0.push((k as u8, k2)); n -= k2; } }
        } else { self.pack = s.pack; }
        self.pack.0.retain(|x| (x.0 as usize) < THINGS && x.1 >= 0);
        self.pack.resize(SLOTS[self.kit[PACK] as usize % 3]);
        for t in self.tiles.values_mut() { t.sound(); }
        (self.chest, self.arm, self.ammo) = (None, 0, 0);
        self.shots_out.clear();
        [self.vigor, self.water, self.food] = s.vitals;
        (self.heart, self.time, self.quest, self.repelled) = (s.heart, s.time, s.quest, s.repelled);
        // Version 0 saves had no island goals.
        if s.ver == 0 && self.quest >= 6 { self.quest += 2; }
        self.glazes = s.glazes.into_iter().collect();
        self.patterns = s.patterns;
        self.gear = s.gear.min(4);
        self.isles = s.isles;
        if s.ver < 2 {
            // Saves from before there was a wheel: goals moved, and the raft gets one if there is room.
            self.quest = [0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 12, 13].get(self.quest).copied().unwrap_or(13);
            for item in [Item::Helm, Item::Sail] {
                let free = DIRS.iter().map(|d| (d.0, d.1, 0)).chain(self.tiles.keys().copied().filter(|k| k.2 == 0).collect::<Vec<_>>())
                    .filter(|k| *k != (0, -1, 0) || item == Item::Helm).max_by_key(|k| (self.tiles.get(k).is_some_and(|t| t.item == Item::None && !t.canopy) && !self.tiles.contains_key(&(k.0, k.1, 1)), *k == HELM && item == Item::Helm));
                if let Some(t) = free.and_then(|k| self.tiles.get_mut(&k)).filter(|t| t.item == Item::None && !t.canopy) { t.item = item; }
            }
        } else {
            (self.seed, self.place, self.course) = (s.seed.max(1), s.place.into(), s.course);
            (self.lit, self.pearls, self.extras, self.mark, self.crowned) = (s.lit.into_iter().collect(), s.pearls, s.extras, s.mark, s.crowned);
            self.known = s.known.into_iter().collect();
            self.taken = s.taken.into_iter().map(|(c, d, v)| (c, (d, v))).collect();
        }
        if !self.place.is_finite() || !self.course.is_finite() { (self.place, self.course) = (Vec2::ZERO, 0.0); }
        if s.ver < 2 { self.known.clear(); self.first_chart(); if self.quest >= 13 { self.reveal(1); } }
        if s.ver < 3 { self.quest = [0, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 19, 20].get(self.quest).copied().unwrap_or(GOALS); }
        if s.ver < 4 {
            // Great islands rose where some plain ones were.
            let seed = self.seed;
            for (c, _) in chart::landmarks(seed).into_iter().filter(|l| l.1.big()) { self.known.entry(c).or_insert(1); }
            self.taken.retain(|c, _| !chart::site(seed, *c).is_some_and(|s| s.big()));
        }
        // Gates and bases came in the middle of the goals; whatever else is done already is passed over at once.
        if s.ver < 6 && self.quest > 15 { self.quest = 15; }
        // So did the mainlands. A raft that drifted where one stands now waits off its coast.
        if s.ver < 6 {
            if let Some(c) = chart::mainland(self.seed) { self.known.entry(c).or_insert(1); }
            if let Some(s) = chart::around(self.seed, self.place, 1).into_iter().find(|s| matches!(s.what, Place::Isle(b) if b.vast() && s.at.distance(self.place) < b.half() + 12.0)) {
                self.place = s.at + (self.place - s.at).normalize_or(Vec2::Y) * (Biome::Heartland.half() + 14.0);
            }
        }
        self.breath = self.max_breath();
        self.undo.clear();
        self.open.clear();
        self.stacks.clear();
        self.salvage.retain(|s| s.stack.is_none());
        (self.anchored, self.ashore, self.swimming, self.helm, self.sail, self.speed) = (false, false, false, false, 0.0, 0.0);
        self.step_world(0.0);
        // Wait at anchor where land is close.
        self.anchored = self.isle.as_ref().is_some_and(|i| i.pos.length() < i.half + 15.0);
        self.float_free();
        // Deck (0,1) may be gone, so find somewhere to stand.
        self.put_down();
        self.rev += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn run(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as i32 { w.step(DT, i); } }
    fn world() -> World { World::new(7) }
    /// Open sea with the raft at rest, so only the thing under test moves.
    fn calm() -> World { let mut w = world(); w.isle = None; w.fixed = true; w.stacks.clear(); w.salvage.clear(); w }
    fn bare() -> World { let mut w = calm(); for t in w.tiles.values_mut() { if t.item != Item::Heart { t.item = Item::None; } } w }

    impl World {
        /// Exactly these raw materials in the pack, whatever its size.
        fn put(&mut self, n: [i32; 5]) { for (k, n) in n.into_iter().enumerate() { self.pack.0.retain(|s| s.0 != k as u8); self.pack.0.push((k as u8, n)); } self.pack.resize(40); }
        fn raws(&self) -> [i32; 5] { std::array::from_fn(|k| self.stock()[k]) }
        pub fn rich(&mut self) { for (k, a) in ABOUT.iter().enumerate() { self.pack.0.push((k as u8, 9 * a.1)); } }
    }
    #[test]
    fn hex_round_trip() {
        for q in -5..5 { for r in -5..5 {
            assert_eq!(hex_at(center(q, r)), (q, r));
            for k in 0..6 {
                assert!((center(q, r) + dir_vec(k) * 2.0 * APO).distance(center(q + DIRS[k].0, r + DIRS[k].1)) < 1e-3);
                let n = (q + DIRS[k].0, r + DIRS[k].1);
                assert_eq!(edge_key(q, r, 0, k), edge_key(n.0, n.1, 0, (k + 3) % 6));
            }
        }}
    }
    #[test]
    fn tether_brings_salvage_home() {
        let mut w = world();
        w.salvage.clear();
        w.put([0; 5]);
        w.pitch = 0.0;
        w.salvage.push(Salvage { kind: Kind::Glass, pos: vec3(0.0, 0.0, -14.0), rot: 0.0, held: false, by: 0, stack: None });
        // Keep it on the line of fire while it drifts.
        for n in 0..600 {
            w.step(DT, &Input { action: n < 25, ..Default::default() });
            if w.raws()[3] > 0 { return; }
        }
        panic!("nothing caught, head {:?}", w.head);
    }
    #[test]
    fn walk_off_swim_and_climb_back() {
        let mut w = world();
        w.pos.z = 1.9;
        run(&mut w, 2.0, &Input { mz: -1.0, ..Default::default() });
        assert!(w.swimming, "pos {:?}", w.pos);
        for _ in 0..14 { run(&mut w, 0.5, &Input { mz: 1.0, ..Default::default() }); if !w.swimming { break; } }
        assert!(!w.swimming && w.grounded, "pos {:?}", w.pos);
    }
    #[test]
    fn build_ramp_and_climb_to_loft() {
        let mut w = bare();
        w.put([99; 5]);
        w.tiles.insert((0, -2, 0), Tile::new(Item::None));
        w.tiles.insert((0, -3, 0), Tile::new(Item::None));
        w.tiles.insert((0, -3, 1), Tile::new(Item::None));
        let t = w.tiles.get_mut(&(0, -2, 0)).unwrap();
        t.item = Item::Ramp;
        t.rot = 4;
        let c = center(0, -1);
        w.pos = vec3(c.x, 0.0, c.y + 0.6);
        run(&mut w, 1.5, &Input { mz: 1.0, ..Default::default() });
        assert!((w.pos.y - LEVEL_H).abs() < 0.05, "pos {:?}", w.pos);
        assert_eq!(w.level(), 1);
    }
    #[test]
    fn placing_pays_and_blocks() {
        let mut w = world();
        w.tool = 2;
        w.pos = vec3(0.0, 0.0, 2.4);
        w.yaw = std::f32::consts::PI;
        w.pitch = -0.5;
        w.put([1, 2, 1, 0, 0]);
        w.piece = 0;
        w.place();
        assert_eq!(w.tiles.len(), 8);
        assert_eq!(w.raws(), [0; 5]);
        w.place();
        assert_eq!(w.tiles.len(), 8, "no salvage, no deck");
        for (n, _) in PIECES.iter().enumerate() {
            w.put([99; 5]);
            w.piece = n;
            w.place();
        }
    }
    #[test]
    fn walls_stop_the_player() {
        let mut w = world();
        w.edges.insert(edge_key(0, 1, 0, 1), EdgeKind::Wall);
        w.pos = vec3(0.0, 0.0, 2.2);
        run(&mut w, 1.0, &Input { mz: -1.0, ..Default::default() });
        assert!(w.pos.z < center(0, 1).y + APO, "went through: {:?}", w.pos);
    }
    #[test]
    fn rays_eat_decks_unless_lit_or_fought() {
        let mut w = world();
        w.spawn_ray();
        w.rays[0].timer = 0.0;
        let still = Input::default();
        run(&mut w, 45.0, &still);
        assert!(w.tiles.len() < 7 , "ray never bit: {:?}", w.rays[0].pos);
        let mut w = world();
        w.heart = 3;
        run(&mut w, 200.0, &still);
        assert_eq!(w.tiles.len(), 7);
        assert!(w.tiles.values().all(|t| t.hp >= 100.0));
    }
    #[test]
    fn veilrays_are_rare() {
        let mut w = world();
        let (mut came, mut before, mut most) = (vec![0; 7], 0, 0);
        while w.time < 7.0 {
            w.vigor = 100.0; w.water = 100.0; w.food = 100.0;
            w.step(DT, &Input::default());
            let n = w.rays.len();
            if n > before { came[w.time as usize % 7] += 1; assert!(w.night() > 0.4, "came by day at {}", w.time); }
            most = most.max(n);
            before = n;
        }
        println!("per day {came:?}, tiles left {}", w.tiles.len());
        assert_eq!(most, 1);
        assert_eq!(came[0], 0);
        let all: i32 = came.iter().sum();
        assert!((2..=10).contains(&all), "{came:?}");
    }
    #[test]
    fn lance_repels_a_biting_ray() {
        let mut w = world();
        w.spawn_ray();
        w.rays[0].timer = 0.0;
        w.tool = 1;
        for n in 0..60 * 60 {
            let r = w.rays.first().map(|r| (r.pos, r.state));
            if let Some((p, RayState::Bite)) = r {
                let c = center(w.rays[0].target.unwrap().0, w.rays[0].target.unwrap().1);
                w.pos = vec3(c.x, 0.0, c.y);
                let v = p - (w.eye() + Vec3::Y * DECK_Y);
                w.yaw = (-v.x).atan2(-v.z);
                w.pitch = v.y.atan2(v.xz().length());
            }
            w.step(DT, &Input { action: n % 40 < 3, ..Default::default() });
            if w.repelled == 1 { return; }
        }
        panic!("ray never repelled");
    }
    #[test]
    fn save_round_trip_and_bad_data() {
        let mut w = world();
        w.put([9, 8, 7, 6, 5]);
        w.edges.insert(edge_key(0, 1, 0, 1), EdgeKind::Porthole);
        let s = w.save();
        let mut b = world();
        assert!(b.load(&s));
        assert_eq!((b.raws(), b.edges.len()), (w.raws(), 1));
        assert!(!b.load("{}") && !b.load("junk"));
    }
    /// Holds a course for a point in the world.
    fn steer(w: &World, to: Vec2) -> Input {
        let v = w.from_world(to);
        let off = v.x.atan2(-v.y);
        Input { mx: (off * 3.0).clamp(-1.0, 1.0), mz: if off.abs() < 1.2 { 1.0 } else { 0.0 }, ..Default::default() }
    }
    fn take_wheel(w: &mut World) {
        let c = center(HELM.0, HELM.1);
        w.pos = vec3(c.x, 0.0, c.y + 1.4);
        w.yaw = 0.0;
        w.interact();
        assert!(w.helm, "no wheel in reach");
    }
    #[test]
    fn the_wheel_turns_the_raft_and_the_sail_drives_it() {
        let mut w = calm();
        run(&mut w, 8.0, &Input::default());
        let drift = w.speed;
        take_wheel(&mut w);
        run(&mut w, 12.0, &Input { mz: 1.0, ..Default::default() });
        assert!(w.sail > 0.99 && w.speed > drift * 2.5, "speed {} from {drift}", w.speed);
        assert!(w.place.y < -20.0 && w.place.x.abs() < 0.1, "bow is north: {}", w.place);
        // Right turns east, and what lies ahead swings to port.
        let mark = w.to_world(vec2(0.0, -200.0));
        let c = w.course;
        run(&mut w, 3.0, &Input { mx: 1.0, ..Default::default() });
        assert!(w.course < c - 0.5 && w.bow().x > 0.4, "course {}", w.course);
        assert!(w.from_world(mark).x < -40.0);
        assert!(w.helm && w.pos.x.abs() < 0.1, "still at the wheel: {:?}", w.pos);
        w.interact();
        let c = w.course;
        run(&mut w, 1.0, &Input::default());
        let c2 = w.course;
        run(&mut w, 5.0, &Input::default());
        assert!(!w.helm && (w.course - c2).abs() < 0.05 && (c2 - c).abs() < 0.3 && w.speed > 2.0, "holds its course");
    }
    #[test]
    fn swimmers_can_catch_a_raft_under_sail() {
        let mut w = calm();
        take_wheel(&mut w);
        run(&mut w, 15.0, &Input { mz: 1.0, ..Default::default() });
        w.interact();
        w.pos = vec3(0.0, SWIM_Y, 12.0);
        w.swimming = true;
        w.grounded = false;
        w.yaw = 0.0;
        for _ in 0..60 * 25 { w.step(DT, &Input { mz: 1.0, ..Default::default() }); if !w.swimming { return; } }
        panic!("left behind at {:?}, speed {}", w.pos, w.speed);
    }
    #[test]
    fn engines_burn_ember_and_beat_the_wind() {
        let mut w = calm();
        w.course = WIND.x.atan2(WIND.y); // dead into the wind
        assert!(w.bow().dot(WIND) < -0.99);
        (w.sail, w.helm) = (1.0, false);
        run(&mut w, 15.0, &Input::default());
        let slow = w.speed;
        w.tiles.get_mut(&(-1, 0, 0)).unwrap().item = Item::Engine;
        w.put([0, 0, 0, 0, 2]);
        w.pos = vec3(center(-1, 0).x + 1.3, 0.0, center(-1, 0).y);
        w.yaw = std::f32::consts::FRAC_PI_2;
        w.interact();
        w.sail = 1.0;
        assert_eq!(w.raws()[4], 1);
        run(&mut w, 15.0, &Input::default());
        assert!(w.speed > slow * 1.2, "{} vs {slow}", w.speed);
        run(&mut w, 90.0, &Input::default());
        assert!(w.tiles[&(-1, 0, 0)].grow == 0.0);
    }
    #[test]
    fn land_and_ruins_stop_the_raft_and_it_can_back_off() {
        for n in 0..14u32 {
            let mut w = calm();
            w.isles = n;
            w.spawn_isle(0.0);
            let (at, name) = (w.isle.as_ref().unwrap().at, w.isle.as_ref().unwrap().name.clone());
            w.place = at + vec2(3.0, 75.0);
            w.isle.as_mut().unwrap().beasts.clear();
            take_wheel(&mut w);
            for _ in 0..60 * 60 { w.step(DT, &Input { mz: 1.0, ..Default::default() }); assert!(w.grounding(w.place, w.course).0 < 0.02, "{name}: went into it at {}", w.place - at); }
            let stuck = w.place;
            assert!(w.tiles.values().all(|t| t.hp > 3.0));
            run(&mut w, 6.0, &Input { mz: -1.0, ..Default::default() });
            assert!(w.place.distance(stuck) > 1.5, "{name}: cannot back off from {}", stuck - at);
        }
    }
    #[test]
    fn a_whole_voyage() {
        let mut w = world();
        w.quest = 21;
        w.heart = 3;
        w.put([99; 5]);
        let old: Vec<Cell> = chart::landmarks(w.seed).into_iter().filter(|l| RELICS.contains(&l.1)).map(|l| l.0).collect();
        let howl = chart::landmarks(w.seed).into_iter().find(|l| l.1 == Biome::Howl).unwrap().0;
        let mut took = vec![];
        for c in old.into_iter().chain([howl]) {
            let s = chart::site(w.seed, c).unwrap();
            let t0 = w.clock;
            // Sail there, round whatever lies between.
            while s.at.distance(w.place) > 90.0 + s.wide() {
                if !w.helm { w.anchored = false; take_wheel(&mut w); }
                (w.vigor, w.water, w.food) = (100.0, 100.0, 100.0);
                w.rays.clear();
                let mut to = s.at;
                let shut = |i: &Site| i.at.distance(w.place) - i.wide();
                if let Some(i) = chart::around(w.seed, w.place, 1).into_iter().filter(|i| i.cell != c && matches!(i.what, Place::Isle(_))).min_by(|a, b| shut(a).total_cmp(&shut(b))) { let v = i.at - w.place; let l = v.length(); if l < 130.0 + i.wide() && v.dot(s.at - w.place) > 0.0 { to = w.place + vec2(-v.y, v.x) / l * 60.0 + v / l * (l - 100.0 - i.wide()); } }
                let mut i = steer(&w, to);
                if w.bump > 0.0 { i.mz = -1.0; }
                w.step(DT, &i);
                assert!(w.clock - t0 < 2400.0, "lost on the way to {c:?} at {} from {}, isle {:?}, speed {}, course {}, anchored {}, tiles {:?}", w.place, s.at, w.isle.as_ref().map(|i| (i.cell, i.at, i.biome)), w.speed, w.course, w.anchored, w.tiles.values().map(|t| t.item).collect::<Vec<_>>());
            }
            took.push((w.clock - t0) as i32);
            let i = w.isle.as_ref().expect("no island there");
            assert_eq!(i.cell, c);
            let p = i.props[0].clone();
            assert_eq!(p.kind, if c == howl { PropKind::Needle } else { PropKind::Beacon });
            assert!(w.known[&c] >= 2);
            let before = w.crowned;
            w.helm = false;
            let n = 0;
            w.harvest(n);
            if c == howl { assert!(!before && w.crowned); } else { assert!(w.lit.contains(&c)); }
            let mut b = World::new(3);
            assert!(b.load(&w.save()));
            assert_eq!((b.place, &b.lit, &b.known, b.seed, b.crowned), (w.place, &w.lit, &w.known, w.seed, w.crowned));
        }
        println!("seconds between places: {took:?}");
        run(&mut w, 1.0, &Input::default());
        assert_eq!(w.quest, GOALS);
        assert!(w.max_breath() > 70.0 && w.draw_of_wind() == 1.0);
    }
    #[test]
    fn tollkeeper_trades() {
        let mut w = calm();
        w.isles = 12;
        w.spawn_isle(0.0);
        assert_eq!(w.isle.as_ref().unwrap().biome, Biome::Moorage);
        w.trade(0);
        assert_eq!(w.pearls, 0, "nobody to trade with");
        w.trading = true;
        w.put([0, 0, 10, 5, 0]);
        w.give(Thing::Hide, 3);
        for n in 0..3 { w.trade(n); }
        assert_eq!((w.pearls, w.raws()), (3, [0; 5]));
        let known = w.known.len();
        w.trade(6);
        assert_eq!((w.known.len(), w.pearls), (known + 3, 1));
        w.trade(7);
        assert_eq!((w.extras, w.pearls), (0, 1));
        w.pearls = 9;
        w.trade(7);
        w.trade(7);
        assert_eq!((w.extras, w.pearls), (1, 4));
    }
    #[test]
    fn harvested_islands_stay_harvested() {
        let mut w = world();
        w.isle.as_mut().unwrap().cell = (0, 0);
        let n = w.isle.as_ref().unwrap().props.iter().position(|p| p.kind == PropKind::Bloom).unwrap();
        let id = w.isle.as_ref().unwrap().props[n].id;
        w.harvest(n);
        let mut b = world();
        assert!(b.load(&w.save()));
        assert!(b.isle.as_ref().unwrap().props.iter().all(|p| p.id != id));
        w.time += 9.0;
        assert!(b.load(&w.save()));
        assert!(b.isle.as_ref().unwrap().props.iter().any(|p| p.id == id), "grows back");
    }
    #[test]
    fn whirlpools_pull_and_can_be_left() {
        let mut w = world();
        let s = (0..400i32).filter_map(|n| chart::site(w.seed, (n % 20 - 10, n / 20 - 10))).find(|s| s.what == Place::Gyre).unwrap();
        w.place = s.at + vec2(0.0, 30.0);
        w.isle = None;
        run(&mut w, 30.0, &Input::default());
        assert!(w.pool.is_some() && w.place.distance(s.at) < 14.0, "{}", w.place.distance(s.at));
        take_wheel(&mut w);
        for _ in 0..60 * 60 { let mut i = steer(&w, s.at + (w.place - s.at).normalize_or(Vec2::X) * 200.0); i.mz = 1.0; w.step(DT, &i); }
        assert!(w.place.distance(s.at) > POOL, "never got out: {}", w.place.distance(s.at));
    }
    #[test]
    fn long_idle_run_stays_sane() {
        let mut w = world();
        for _ in 0..40 {
            run(&mut w, 30.0, &Input { mx: 0.3, mz: 0.7, jump: true, ..Default::default() });
            w.yaw += 1.3;
            assert!(w.pos.is_finite() && w.salvage.len() < 120 && w.stacks.len() < 12);
            assert!((0.0..=1.0).contains(&w.night()));
        }
    }
    #[test]
    fn every_world_has_its_rules() {
        let night = |danger: u8| { let mut w = World::new(5); w.set_rules(Rules { danger, ..Rules::default() }); w.time = 3.2; w.nightfall(); w.visits };
        assert_eq!([night(0), night(1), night(2)], [0, 1, 2]);
        // A calm world: no harm, no hunger, long days, and everything can be built for nothing.
        let mut w = World::new(5);
        let calm = Rules { danger: 0, day: 2, needs: 0, gratis: true };
        w.set_rules(calm);
        let (v, water, food, t) = (w.vigor, w.water, w.food, w.time);
        w.wound(50.0);
        for _ in 0..600 { w.step(1.0 / 60.0, &Input::default()); }
        assert_eq!((w.vigor, w.water, w.food), (v, water, food));
        assert!((w.time - t - 10.0 / (DAY_LEN * 2.0)).abs() < 1e-4);
        assert!(PIECES.iter().all(|p| w.known(p.0) && w.price(p.0) == FREE));
        let had = w.stock();
        w.tool = 2;
        w.piece = Piece::Deck.index();
        let n = w.tiles.len();
        w.pitch = -0.45;
        w.place();
        assert!(w.tiles.len() > n && w.stock() == had, "a deck for nothing");
        w.undo();
        assert_eq!((w.tiles.len(), w.stock()), (n, had), "and nothing comes back for it");
        // The rules go with the save, and a save from before there were any plays as it always did.
        let mut v = World::new(1);
        assert!(v.load(&w.save()) && v.rules == calm);
        let old = w.save().replace("\"rules\":", "\"other\":");
        assert!(v.load(&old) && v.rules == Rules::default());
        // Numbers out of range do no harm.
        w.set_rules(Rules { danger: 9, day: 9, needs: 9, gratis: false });
        assert_eq!(w.rules, Rules { danger: 2, day: 2, needs: 2, gratis: false });
    }
    #[test]
    fn repair_whole_lantern() {
        let mut w = world();
        w.put([99; 5]);
        for _ in 0..3 {
            w.pos = vec3(0.0, 0.0, 1.5);
            w.yaw = 0.0;
            w.step(DT, &Input { interact: true, ..Default::default() });
            w.step(DT, &Input::default());
        }
        assert_eq!(w.heart, 3);
    }
    /// Puts the player in the shallows on the raft side of the island.
    fn at_beach(w: &mut World) {
        w.isles = 0;
        w.spawn_isle(0.0);
        let c = w.isle.as_ref().unwrap().pos;
        let mut x = 5.0;
        while w.isle.as_ref().unwrap().height(vec2(x, 0.0)) < -2.5 { x += 0.25; }
        assert!(x < c.x);
        w.pos = vec3(x, SWIM_Y, 0.0);
        w.swimming = true;
        w.grounded = false;
    }
    #[test]
    fn swim_ashore_drops_anchor() {
        let mut w = world();
        at_beach(&mut w);
        w.yaw = -std::f32::consts::FRAC_PI_2;
        w.isle.as_mut().unwrap().beasts.clear();
        run(&mut w, 9.0, &Input { mz: 1.0, ..Default::default() });
        assert!(w.ashore && w.anchored && w.isle.as_ref().unwrap().found, "pos {:?} ground {}", w.pos, w.ground(w.pos.xz()));
        let (z, p) = (w.isle.as_ref().unwrap().pos.y, w.pos);
        run(&mut w, 20.0, &Input::default());
        let i = w.isle.as_ref().unwrap();
        assert!(((i.pos.y - z) - (w.pos.z - p.z)).abs() < 0.3, "slid along the island");
        assert!(w.speed < 0.01);
        w.anchor();
        assert!(w.anchored, "cannot leave without the player");
    }
    #[test]
    fn gear_and_air_vents_keep_a_diver_down() {
        let mut w = world();
        w.put([20; 5]);
        w.tiles.get_mut(&(1, 0, 0)).unwrap().item = Item::Locker;
        w.pos = vec3(center(1, 0).x, w.pos.y, center(1, 0).y);
        for g in 1..=3 { w.interact(); assert_eq!(w.gear, g); }
        assert_eq!(w.max_breath(), 75.0);
        let mut b = world();
        assert!(b.load(&w.save()) && b.gear == 3);
        w.spawn_isle(0.0);
        w.anchored = true;
        w.speed = 0.0;
        let i = w.isle.as_ref().unwrap();
        let v = i.props.iter().find(|p| p.kind == PropKind::AirVent).unwrap().pos;
        w.pos = vec3(v.x + i.pos.x, v.y + 0.5, v.z + i.pos.y);
        w.swimming = true;
        w.breath = 5.0;
        // Every point over the sea bed can be swum to, and the bed stops you.
        let far = w.isle.as_ref().unwrap().pos + vec2(54.0, 0.0);
        let keep = w.pos;
        w.pos = vec3(far.x, w.ground(far) - 3.0, far.y);
        w.step(0.05, &Input::default());
        assert!((w.pos.x - far.x).abs() < 0.5 && w.pos.y >= w.ground(far) - 0.3, "{:?} vs {far}", w.pos);
        w.pos = keep;
        w.step(0.05, &Input::default());
        assert!(w.breath > 5.4, "breath {}", w.breath);
        assert!(w.isle.as_ref().unwrap().dived);
    }
    #[test]
    fn dive_costs_breath_and_surfaces_again() {
        let mut w = world();
        w.pos = vec3(9.0, SWIM_Y, 0.0);
        w.swimming = true;
        w.grounded = false;
        w.pitch = -1.0;
        run(&mut w, 3.0, &Input { mz: 1.0, ..Default::default() });
        assert!(w.pos.y < SWIM_Y - 2.0 && w.breath < BREATH, "y {}", w.pos.y);
        run(&mut w, 8.0, &Input { jump: true, ..Default::default() });
        assert!((w.pos.y - SWIM_Y).abs() < 0.1 && w.breath > BREATH - 1.0, "y {} breath {}", w.pos.y, w.breath);
    }
    #[test]
    fn stone_unlocks_patterns() {
        let mut w = world();
        assert!(!w.known(Piece::Dome));
        let i = w.isle.as_ref().unwrap();
        let s = i.props[0].pos;
        w.pos = vec3(s.x + i.pos.x, s.y - DECK_Y, s.z + i.pos.y + 1.5);
        w.eye_y = w.pos.y + EYE;
        w.interact();
        assert!(w.known(Piece::Dome) && w.known(Piece::Lattice) && !w.known(Piece::Net));
    }
    #[test]
    fn symmetry_builds_six_and_undo_takes_them_back() {
        let mut w = world();
        w.tool = 2;
        w.pos = vec3(0.0, 0.0, 2.4);
        w.yaw = std::f32::consts::PI;
        w.pitch = -0.5;
        w.put([99; 5]);
        w.fold = 6;
        w.place();
        assert_eq!(w.tiles.len(), 13);
        w.undo();
        assert_eq!((w.tiles.len(), w.raws()), (7, [99; 5]));
        w.put([2, 4, 2, 0, 0]);
        w.place();
        assert_eq!((w.tiles.len(), w.raws()), (9, [0; 5]), "stops when the salvage runs out");
        for f in [1, 2, 3] { w.fold = f; assert!(w.ghosts().len() <= f as usize); }
    }
    #[test]
    fn every_piece_places_picks_and_undoes() {
        for n in 0..PIECES.len() {
            let mut w = world();
            w.patterns = 7;
            w.tool = 2;
            w.rich();
            let had = w.stock();
            if PIECES[n].0 == Piece::Armour { for t in w.tiles.values_mut() { t.plated = true; } }
            w.pos = vec3(0.0, 0.0, 1.0);
            w.yaw = std::f32::consts::PI;
            w.pitch = -0.75;
            w.glaze = 3;
            w.piece = n;
            let p = PIECES[n].0;
            // Pictures have a test of their own: they need a wall.
            if p == Piece::Dismantle || p == Piece::BaseStone || p.item().is_some_and(Item::hung) { continue; }
            w.place();
            assert!(w.events.iter().any(|e| e.kind == "build"), "{p:?}: {:?}", w.events);
            if p == Piece::Glaze { continue; }
            w.undo();
            // Whole buildings can take more than a full pack holds again.
            if p.plan().is_none() { assert_eq!(w.stock(), had, "{p:?}"); }
            assert_eq!((w.tiles.len(), w.edges.len()), (7, 0), "{p:?}");
        }
    }
    #[test]
    fn ladder_reaches_the_loft() {
        let mut w = world();
        w.edges.insert(edge_key(0, 1, 0, 1), EdgeKind::Ladder);
        w.tiles.insert((0, 2, 0), Tile::new(Item::None));
        w.tiles.insert((0, 2, 1), Tile::new(Item::None));
        w.pos = vec3(0.0, 0.0, 2.2);
        run(&mut w, 1.5, &Input { mz: -1.0, ..Default::default() });
        assert!((w.pos.y - LEVEL_H).abs() < 0.05, "{:?}", w.pos);
    }
    #[test]
    fn doors_net_and_flare_work() {
        let mut w = world();
        let e = edge_key(0, 1, 0, 1);
        w.edges.insert(e, EdgeKind::Door);
        w.pos = vec3(0.0, 0.0, 2.3);
        w.yaw = std::f32::consts::PI;
        w.interact();
        assert!(w.open.contains(&e));
        run(&mut w, 0.6, &Input { mz: 1.0, ..Default::default() });
        assert!(w.pos.z > center(0, 1).y + APO);
        let mut w = world();
        w.edges.insert(edge_key(0, -1, 0, 4), EdgeKind::Net);
        w.put([0; 5]);
        w.salvage.clear();
        w.salvage.push(Salvage { kind: Kind::Glass, pos: vec3(0.0, 0.0, -8.0), rot: 0.0, held: false, by: 0, stack: None });
        run(&mut w, 8.0, &Input::default());
        assert!(w.raws()[3] >= 2, "net missed");
        let mut w = world();
        for k in [(1, 0), (-1, 0)] { w.tiles.get_mut(&(k.0, k.1, 0)).unwrap().item = Item::Flare; }
        w.spawn_ray();
        w.rays[0].timer = 0.0;
        run(&mut w, 60.0, &Input::default());
        assert!(w.repelled >= 1, "flares never drove it off");
    }
    #[test]
    fn old_saves_still_load() {
        let old = r#"{"tiles":[[[0,0,0],{"hp":100.0,"item":"Heart","rot":0,"grow":0.0,"canopy":false}],[[0,1,0],{"hp":100.0,"item":"Lantern","rot":0,"grow":0.0,"canopy":true}]],"edges":[[[0,1,0,1],"Wall"]],"inv":[1,2,3,4,5],"pods":2,"flasks":2,"vitals":[100.0,79.6,79.7],"heart":1,"time":0.3,"quest":7,"repelled":0}"#;
        let mut w = world();
        assert!(w.load(old));
        assert_eq!((w.quest, w.edges.len(), w.tiles.len()), (13, 1, 2));
    }
    #[test]
    fn hammock_skips_the_night() {
        let mut w = world();
        w.time = 0.85;
        w.tiles.get_mut(&(0, -1, 0)).unwrap().item = Item::Hammock;
        w.pos = vec3(0.0, 0.0, -1.0);
        w.interact();
        assert!(w.night() < 0.5 && w.time > 1.0, "{} {}", w.time, w.night());
    }
    #[test]
    fn crates_and_crafting() {
        let mut w = bare();
        w.put([12, 12, 12, 12, 12]);
        for (n, i) in [Item::Bench, Item::Kiln, Item::Crate].into_iter().enumerate() { let k = DIRS[n]; w.tiles.insert((k.0, k.1, 0), Tile::new(i)); }
        let find = |o: Out| RECIPES.iter().position(|r| r.out == o).unwrap();
        w.pos = vec3(30.0, 0.0, 0.0);
        assert_eq!(w.cannot(find(Out::Kit(CUTTER, 1))), "Stand by a workbench");
        w.pos = vec3(0.0, 0.0, 0.9);
        w.craft(find(Out::Things(Thing::Cord, 2)));
        w.craft(find(Out::Kit(CUTTER, 1)));
        assert_eq!((w.kit[CUTTER], w.count_of(Thing::Copper)), (1, 8));
        assert_eq!(w.cannot(find(Out::Kit(CUTTER, 1))), "Owned");
        assert_eq!(w.cannot(find(Out::Kit(TETHER, 3))), "Make the simpler one first");
        // Open the crate, move a stack over, spend from it, and find it again in a save.
        w.chest = Some((DIRS[2].0, DIRS[2].1, 0));
        let slot = w.pack.0.iter().position(|s| *s == (0, 8)).unwrap();
        w.send(0, slot);
        assert_eq!((w.pack.has(Thing::Copper), w.count_of(Thing::Copper)), (0, 8));
        w.craft(find(Out::Things(Thing::Plate, 2)));
        assert_eq!((w.count_of(Thing::Copper), w.pack.has(Thing::Plate)), (5, 2));
        w.shift(1, 0, 0, w.pack.0.iter().position(|s| s.1 == 0).unwrap(), 2);
        assert_eq!((w.pack.has(Thing::Copper), w.count_of(Thing::Copper)), (2, 5));
        w.stow();
        assert_eq!(w.pack.has(Thing::Copper), 0);
        let k = w.chest.unwrap();
        assert!(w.take(Target::Tile(k), None).is_none(), "a full crate stays");
        let mut b = world();
        assert!(b.load(&w.save()));
        assert_eq!((b.kit, b.stock()), (w.kit, w.stock()));
        w.ashore = true;
        assert_eq!(w.count_of(Thing::Copper), 0, "crates are out of reach ashore");
        // A crate lost to a ray spills back into the pack.
        w.ashore = false;
        w.remove_tile(k);
        assert_eq!(w.pack.has(Thing::Copper), 5);
    }
    #[test]
    fn walls_change_places_and_pay_back() {
        let mut w = bare();
        w.rich();
        w.tool = 2;
        w.pos = vec3(0.0, 0.0, 1.0);
        (w.yaw, w.pitch) = (std::f32::consts::PI, -0.75);
        let had = w.stock();
        for p in [Piece::Rail, Piece::Bulwark, Piece::Window] { w.piece = p.index(); w.place(); assert_eq!(w.edges.len(), 1); }
        let c = Piece::Window.cost();
        assert_eq!(w.stock(), std::array::from_fn(|k| had[k] - c[k]));
        w.piece = Piece::Ladder.index();
        w.place();
        assert_eq!(*w.edges.values().next().unwrap(), EdgeKind::Window);
    }
    #[test]
    fn machines_need_wind() {
        let mut w = bare();
        w.pack = Bag::new(16);
        for (n, i) in [Item::Condenser, Item::Dredge, Item::Crate, Item::Hothouse, Item::ArcLamp].into_iter().enumerate() { w.tiles.insert((DIRS[n].0, DIRS[n].1, 0), Tile::new(i)); }
        run(&mut w, 30.0, &Input::default());
        assert!(w.tiles[&(1, 0, 0)].grow == 0.0 && !w.warded(center(DIRS[3].0, DIRS[3].1)));
        w.tiles.insert((DIRS[5].0, DIRS[5].1, 0), Tile::new(Item::Mill));
        assert_eq!(w.power(false), (3.0, 5.0));
        run(&mut w, 60.0, &Input::default());
        assert!(w.tiles[&(1, 0, 0)].grow >= 3.0 && w.warded(center(DIRS[3].0, DIRS[3].1)));
        assert!(!w.tiles[&(DIRS[2].0, DIRS[2].1, 0)].bag.as_ref().unwrap().empty(), "the dredge fills the crate");
    }
    /// An island abeam with one animal four metres ahead of the player.
    fn hunt(kind: Species) -> World {
        let mut w = world();
        w.spawn_isle(0.0);
        let i = w.isle.as_mut().unwrap();
        i.props.clear();
        i.beasts.clear();
        // Flat ground, so nothing gets in the way.
        for h in &mut i.h { *h = 1.0; }
        i.beasts.push(Beast::new(kind, vec2(0.0, -4.0), 1.0));
        let o = i.pos;
        w.pos = vec3(o.x, w.ground(o), o.y);
        w.ashore = true;
        w.grounded = true;
        (w.yaw, w.pitch, w.time, w.vigor) = (0.0, -0.1, 0.3, 100.0);
        w
    }
    #[test]
    fn hunters_wind_up_before_they_bite() {
        for kind in [Species::Crab, Species::Sailback, Species::Sandmaw, Species::Mirehorn] {
            let mut w = hunt(kind);
            if kind == Species::Mirehorn { run(&mut w, 3.0, &Input::default()); assert_eq!(w.vigor, 100.0, "it minds its own business"); w.hit_beast(0, 0.1, 0.0, 0.0, 0.0); }
            let mut warned = kind == Species::Sandmaw;
            if warned { w.isle.as_mut().unwrap().beasts[0].pos.y = -3.0; }
            for _ in 0..900 { w.step(DT, &Input::default()); warned |= matches!(w.isle.as_ref().unwrap().beasts[0].act, Act::Ready(_)); if w.vigor < 99.0 { break; } }
            assert!(w.vigor < 99.0 && warned, "{kind:?} {} {:?}", w.vigor, w.isle.as_ref().unwrap().beasts[0].act);
        }
    }
    #[test]
    fn weapons_differ() {
        // Seconds to bring down a mirehorn that stands still.
        let fell = |arm: usize, tier: u8, hold: usize| {
            let mut w = hunt(Species::Mirehorn);
            w.kit[LANCE] = if arm == LANCES { tier } else { 1 };
            w.kit[GLAIVE] = tier;
            w.kit[CASTER] = tier;
            w.pack.add(Thing::Dart as u8, 60);
            (w.tool, w.arm) = (1, arm);
            for n in 0..6000 {
                let Some(b) = w.isle.as_mut().unwrap().beasts.first_mut() else { return n as f32 * DT };
                (b.stun, b.pos) = (9.0, vec2(0.0, -3.0));
                let o = w.isle.as_ref().unwrap().pos;
                (w.pos.x, w.pos.z) = (o.x, o.y);
                w.step(DT, &Input { action: n % (hold + 8) < hold, ..Default::default() });
            }
            panic!("{arm} {tier}");
        };
        let t = [fell(0, 1, 4), fell(0, 3, 4), fell(0, 1, 50), fell(1, 1, 4), fell(1, 2, 4), fell(2, 1, 4), fell(2, 2, 4)];
        println!("seconds: {t:?}");
        assert!(t[1] < t[0] * 0.6 && t[4] < t[3] && t[6] < t[5] * 0.6);
    }
    #[test]
    fn darts_burn_and_stun() {
        let mut w = hunt(Species::Stiltback);
        w.isle.as_mut().unwrap().beasts[0].pos = vec2(0.0, -14.0);
        w.kit[CASTER] = 1;
        (w.tool, w.arm, w.ammo) = (1, CASTERS, 1);
        w.pack.add(Thing::EmberDart as u8, 1);
        w.pack.add(Thing::BellDart as u8, 1);
        let shoot = |w: &mut World| { run(w, 1.0, &Input::default()); run(w, 0.1, &Input { action: true, ..Default::default() }); run(w, 0.8, &Input::default()); };
        w.pitch = 0.0;
        shoot(&mut w);
        let b = w.isle.as_ref().unwrap().beasts[0].clone();
        assert!(b.hp < 5.0 && b.burn > 0.0, "{} {}", b.hp, b.burn);
        assert_eq!((w.pack.has(Thing::EmberDart), w.loaded()), (0, Some(2)));
        w.isle.as_mut().unwrap().beasts[0].pos = vec2(0.0, -10.0);
        shoot(&mut w);
        assert!(w.isle.as_ref().unwrap().beasts[0].stun > 0.0);
        assert_eq!(w.loaded(), None);
    }
    #[test]
    fn the_blue_hole_goes_deep() {
        let mut w = calm();
        let i = Island::new(1, 9, Biome::Bluehole, Vec2::ZERO);
        assert!(i.local(Vec2::ZERO) < -28.0 && i.local(vec2(0.0, 28.0)) > 1.0, "{} {}", i.local(Vec2::ZERO), i.local(vec2(0.0, 28.0)));
        assert!(i.props.iter().any(|p| p.kind == PropKind::Vault) && i.beasts.iter().any(|b| b.kind == Species::Needlejaw));
        w.isle = Some(i);
        w.tiles.clear();
        w.isle.as_mut().unwrap().beasts.clear();
        w.pos = vec3(0.0, -24.0, 1.0);
        w.swimming = true;
        w.anchored = true;
        w.speed = 0.0;
        w.grounded = false;
        w.gear = 3;
        w.step(DT, &Input::default());
        let v = w.vigor;
        run(&mut w, 0.5, &Input::default());
        assert!(w.vigor < v - 1.0, "the deep crushes");
        w.gear = 4;
        w.pos = vec3(0.0, -29.0, 1.6);
        run(&mut w, 0.1, &Input::default());
        let v = w.vigor;
        (w.yaw, w.pitch, w.tool, w.kit[CUTTER]) = (0.0, -0.8, 3, 1);
        for _ in 0..400 { w.pos = vec3(0.0, -28.0, 1.6); w.step(DT, &Input { action: true, ..Default::default() }); }
        assert!(w.vigor >= v - 0.1 && w.vaults == 1 && w.pearls >= 4, "{} {} {}", w.vigor, w.vaults, w.pearls);
    }
}

#[cfg(test)]
mod walking {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    /// From where the game puts somebody down, a push of the stick any way must get them off the spot.
    #[test]
    fn nobody_starts_stuck() {
        let far = |w: &World, mx: f32, mz: f32| { let mut w = World::new(w.seed); w.rules.danger = 0; w.put_down(); let a = w.pos.xz(); let mut most = 0.0f32; for _ in 0..90 { w.step(DT, &Input { mx, mz, ..Input::default() }); w.salvage.clear(); w.rays.clear(); most = most.max(w.pos.xz().distance(a)); } most };
        let w = World::new(7);
        for (x, z) in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0), (0.7, 0.7), (-0.7, 0.7)] { let d = far(&w, x, z); println!("ok: {x} {z}: {d:.2} m"); assert!(d > 1.2, "{x} {z}: {d}"); }
    }
    /// Head on into the wheel or the lantern one goes round; straight into a wall one stops.
    #[test]
    fn round_things_are_walked_around_and_walls_are_not() {
        let push = Input { mz: 1.0, ..Input::default() };
        let mut w = World::new(7);
        w.isle = None; w.fixed = true; w.stacks.clear();
        (w.pos, w.yaw) = (vec3(0.0, 0.0, -0.92), 0.0);
        for _ in 0..90 { w.step(DT, &push); w.salvage.clear(); }
        println!("ok: past the wheel to {}", w.pos);
        assert!(w.pos.z < -1.9);
        for t in w.tiles.values_mut() { if t.item != Item::Heart { t.item = Item::None; } }
        let e = edge_key(0, 1, 0, 1);
        w.edges.insert(e, EdgeKind::Wall);
        let (m, n) = (w.edge_at(&e), w.edge_out(&e));
        let at = m - n * 0.6;
        (w.pos, w.yaw, w.vel, w.swimming) = (vec3(at.x, 0.0, at.y), (-n.x).atan2(-n.y), Vec3::ZERO, false);
        for _ in 0..90 { w.step(DT, &push); w.salvage.clear(); }
        println!("ok: wall holds, slid {:.2}", w.pos.xz().distance(at));
        assert!(w.pos.xz().distance(at) < 0.5);
    }
    /// Whatever stands in the middle of an old raft, a loaded game leaves room to walk.
    #[test]
    fn a_loaded_raft_leaves_room_to_walk() {
        let mut w = World::new(7);
        for s in 0..6 { w.edges.insert(edge_key(0, 0, 0, s), EdgeKind::Wall); }
        let s = w.save();
        let mut w = World::new(9);
        assert!(w.load(&s));
        println!("ok: put down at {}", w.pos);
        assert!(w.pos.xz().length() > 1.0 && w.floor_at(w.pos.xz(), 0.5).is_some());
        assert!(w.blocked(w.pos.xz(), 0.0).distance(w.pos.xz()) < 0.01);
    }
}
