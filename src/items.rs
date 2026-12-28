//! Everything that can be carried, the bags it goes in, and what can be made from it.
use serde::{Deserialize, Serialize};

pub const THINGS: usize = 34;
/// How many of each thing something takes, in the order of `Thing`.
pub type Cost = [i32; THINGS];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Thing {
    Copper, Shell, Kelp, Glass, Ember,
    Bellwood, Slate, Hide, Carapace,
    Plate, Cord, Cloth, Pane, Brick, Bellsteel, Cell,
    Pod, Flask, Meat, Grilled, Stew, Salve,
    Dart, EmberDart, BellDart, Gland,
    IronOre, Coal, MoonOre, Gem, Iron, Moonsilver, Charge, Homing,
}
use Thing::*;
/// Name, how many fit in one slot, and a line for the pack.
pub const ABOUT: [(&str, i32, &str); THINGS] = [
    ("copper", 40, "Drifts by as scrap. Veins hold more."), ("shell", 40, "Shell heaps at sea, tiles in ruins."), ("kelp", 40, "Floats past, and grows in reeds."), ("glass", 40, "Floats, and grows as crystals ashore."), ("ember", 40, "Grows on rock stacks and as blooms."),
    ("bellwood", 30, "Cut from trees with a cutter."), ("slate", 30, "Cut from boulders and spires with a cutter."), ("hide", 20, "From the larger animals."), ("carapace", 20, "From crabs and sandmaws."),
    ("plate", 20, "Copper pressed in a kiln."), ("cord", 30, "Kelp twisted by hand."), ("cloth", 20, "Woven at a workbench."), ("pane", 20, "Glass cast clear in a kiln."), ("brick", 30, "Shell and slate fired in a kiln."), ("bellsteel", 15, "Plate hardened with ember and bellwood."), ("glow cell", 10, "Holds light and gives it back."),
    ("pod", 20, "Food. Fills a little."), ("flask", 20, "Clean water."), ("raw meat", 20, "Grill it before eating."), ("grilled meat", 15, "Good food."), ("stew", 10, "Food, water and warmth."), ("salve", 10, "Heals wounds."),
    ("dart", 60, "For the caster."), ("ember dart", 40, "Sets what it hits on fire."), ("bell dart", 40, "Stuns what it hits."), ("glow gland", 20, "From animals that shine."),
    ("iron ore", 30, "Brown lumps in the rock. Melt it in a kiln."), ("coal", 40, "Black seams in the rock. Melts ore."), ("moonsilver ore", 30, "Pale lumps, deep down."), ("tide gem", 20, "Grows in the deepest rock."),
    ("iron bar", 20, "For mines, boats and better tools."), ("moonsilver bar", 20, "For gates and the finest tools."), ("blasting keg", 10, "Use it to set it down. Then stand well back."), ("homeward shell", 10, "Use it to go home to your base stone, from anywhere."),
];
pub const fn some(list: &[(Thing, i32)]) -> Cost {
    let mut c = [0; THINGS];
    let mut k = 0;
    while k < list.len() { c[list[k].0 as usize] += list[k].1; k += 1; }
    c
}
/// Copper, shell, kelp, glass, ember: what drifts by.
pub const fn raw(a: [i32; 5]) -> Cost { some(&[(Copper, a[0]), (Shell, a[1]), (Kelp, a[2]), (Glass, a[3]), (Ember, a[4])]) }
pub const FREE: Cost = [0; THINGS];

/// A row of slots, each empty (count 0) or holding one kind of thing.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Bag(pub Vec<(u8, i32)>);
impl Bag {
    pub fn new(n: usize) -> Bag { Bag(vec![(0, 0); n]) }
    pub fn has(&self, t: Thing) -> i32 { self.0.iter().filter(|s| s.0 == t as u8).map(|s| s.1).sum() }
    pub fn count(&self, into: &mut Cost) { for s in &self.0 { if let Some(n) = into.get_mut(s.0 as usize) { *n += s.1; } } }
    pub fn empty(&self) -> bool { self.0.iter().all(|s| s.1 == 0) }
    /// Puts things in, topping up stacks first. Returns how many did not fit.
    pub fn add(&mut self, t: u8, mut n: i32) -> i32 {
        let most = ABOUT[t as usize].1;
        for fresh in [false, true] {
            for s in &mut self.0 {
                if n <= 0 { return 0; }
                if fresh && s.1 == 0 { *s = (t, 0); }
                if s.0 != t || !fresh && s.1 == 0 { continue; }
                let k = n.min(most - s.1).max(0);
                s.1 += k;
                n -= k;
            }
        }
        n
    }
    /// Takes up to `n`, smallest stacks first. Returns how many came out.
    pub fn take(&mut self, t: u8, n: i32) -> i32 {
        let mut left = n;
        while left > 0 {
            let Some(s) = self.0.iter_mut().filter(|s| s.0 == t && s.1 > 0).min_by_key(|s| s.1) else { break };
            let k = left.min(s.1);
            s.1 -= k;
            left -= k;
        }
        n - left
    }
    /// Gathers loose stacks and lines them up by kind.
    pub fn sort(&mut self) {
        let mut all = FREE;
        self.count(&mut all);
        let n = self.0.len();
        self.0 = vec![(0, 0); n];
        for (t, k) in all.into_iter().enumerate() {
            let mut left = self.add(t as u8, k);
            while left > 0 { let k = left.min(ABOUT[t].1); self.0.push((t as u8, k)); left -= k; }
        }
    }
    /// Grows or shrinks to `n` slots, never dropping a full one.
    pub fn resize(&mut self, n: usize) {
        while self.0.len() > n { match self.0.iter().rposition(|s| s.1 == 0) { Some(k) => { self.0.remove(k); } None => break } }
        while self.0.len() < n { self.0.push((0, 0)); }
    }
}

/// Things worn or held for good, each with a tier. 0 is not owned.
pub const KIT: usize = 11;
pub const TETHER: usize = 0;
pub const LANCE: usize = 1;
pub const MALLET: usize = 2;
pub const CUTTER: usize = 3;
pub const GLAIVE: usize = 4;
pub const CASTER: usize = 5;
pub const PACK: usize = 6;
pub const LAMP: usize = 7;
pub const VEST: usize = 8;
pub const SLED: usize = 9;
pub const PICK: usize = 10;
pub const START: [u8; KIT] = [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
pub const KIT_NAMES: [[&str; 3]; KIT] = [
    ["Tether", "Long tether", "Lodestone tether"], ["Lance", "Barbed lance", "Storm lance"], ["Mallet", "Bell hammer", ""], ["Copper cutter", "Bellsteel cutter", ""],
    ["Ray glaive", "Storm glaive", ""], ["Dart caster", "Twin caster", ""], ["Satchel", "Deep pack", ""], ["Hand lamp", "", ""], ["Hide vest", "Carapace vest", ""], ["Tow sled", "", ""], ["Copper pick", "Iron pick", "Ember drill"],
];
pub const SLOTS: [usize; 3] = [16, 24, 32];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out { Things(Thing, i32), Kit(usize, u8) }
/// Where something is made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At { Hand, Bench, Kiln, Galley }
pub struct Recipe { pub group: &'static str, pub out: Out, pub cost: Cost, pub at: At, pub about: &'static str }
const fn r(group: &'static str, out: Out, at: At, about: &'static str, cost: &[(Thing, i32)]) -> Recipe { Recipe { group, out, cost: some(cost), at, about } }
pub const RECIPES: [Recipe; 39] = [
    r("Materials", Out::Things(Cord, 2), At::Hand, "", &[(Kelp, 3)]),
    r("Materials", Out::Things(Cloth, 2), At::Bench, "", &[(Kelp, 4), (Cord, 1)]),
    r("Materials", Out::Things(Plate, 2), At::Kiln, "", &[(Copper, 3)]),
    r("Materials", Out::Things(Pane, 2), At::Kiln, "", &[(Glass, 3)]),
    r("Materials", Out::Things(Brick, 3), At::Kiln, "", &[(Shell, 2), (Slate, 2)]),
    r("Materials", Out::Things(Bellsteel, 1), At::Kiln, "", &[(Plate, 2), (Bellwood, 1), (Ember, 1)]),
    r("Materials", Out::Things(Cell, 1), At::Kiln, "", &[(Pane, 1), (Ember, 2)]),
    r("Materials", Out::Things(Cell, 2), At::Bench, "", &[(Pane, 1), (Gland, 2)]),
    r("Tools", Out::Kit(CUTTER, 1), At::Bench, "Cuts trees for bellwood and rock for slate. Tool 4.", &[(Copper, 4), (Cord, 2), (Shell, 2)]),
    r("Tools", Out::Kit(CUTTER, 2), At::Bench, "Twice the yield from everything you cut.", &[(Bellsteel, 3), (Bellwood, 2), (Cord, 2)]),
    r("Tools", Out::Kit(TETHER, 2), At::Bench, "Reaches 48 m, holds 5 pieces, reels faster.", &[(Copper, 6), (Cord, 4), (Glass, 2)]),
    r("Tools", Out::Kit(TETHER, 3), At::Bench, "Reaches 62 m and pulls in 8 pieces from all around.", &[(Bellsteel, 3), (Cell, 2), (Cord, 4)]),
    r("Tools", Out::Kit(MALLET, 2), At::Bench, "Gives back everything when you take a piece down, and mends twice as much.", &[(Plate, 3), (Bellwood, 2), (Cord, 1)]),
    r("Tools", Out::Kit(LAMP, 1), At::Bench, "Lights itself at night, ashore and aboard.", &[(Glass, 2), (Ember, 2), (Copper, 2)]),
    r("Weapons", Out::Kit(LANCE, 2), At::Bench, "Half again as strong. Hold to wind up a lunge.", &[(Carapace, 3), (Copper, 4), (Cord, 2)]),
    r("Weapons", Out::Kit(LANCE, 3), At::Bench, "Twice as strong, and its lunge stuns.", &[(Bellsteel, 3), (Cell, 1), (Carapace, 2)]),
    r("Weapons", Out::Kit(GLAIVE, 1), At::Bench, "Wide swings that hit everything in front of you.", &[(Plate, 4), (Bellwood, 3), (Hide, 1)]),
    r("Weapons", Out::Kit(GLAIVE, 2), At::Bench, "Stronger, and throws animals back.", &[(Bellsteel, 4), (Cell, 2), (Hide, 2)]),
    r("Weapons", Out::Kit(CASTER, 1), At::Bench, "Shoots darts as far as you can see an animal.", &[(Bellwood, 4), (Cord, 4), (Copper, 4)]),
    r("Weapons", Out::Kit(CASTER, 2), At::Bench, "Two darts at once, and faster.", &[(Bellsteel, 3), (Cell, 2), (Cord, 2)]),
    r("Weapons", Out::Things(Dart, 8), At::Hand, "", &[(Copper, 1), (Shell, 1)]),
    r("Weapons", Out::Things(EmberDart, 5), At::Bench, "", &[(Dart, 5), (Ember, 1)]),
    r("Weapons", Out::Things(BellDart, 5), At::Bench, "", &[(Dart, 5), (Gland, 1)]),
    r("Gear", Out::Kit(PACK, 1), At::Bench, "24 slots instead of 16.", &[(Cloth, 3), (Cord, 3)]),
    r("Gear", Out::Kit(PACK, 2), At::Bench, "32 slots.", &[(Hide, 4), (Cloth, 4), (Bellsteel, 1)]),
    r("Gear", Out::Kit(VEST, 1), At::Bench, "Bites hurt a third less.", &[(Hide, 4), (Cord, 3)]),
    r("Gear", Out::Kit(VEST, 2), At::Bench, "Bites hurt less than half as much.", &[(Carapace, 6), (Plate, 4), (Hide, 2)]),
    r("Gear", Out::Kit(SLED, 1), At::Bench, "Pulls you along under water, nearly twice as fast.", &[(Plate, 4), (Cell, 2), (Pane, 2)]),
    r("Food", Out::Things(Salve, 1), At::Hand, "", &[(Kelp, 2), (Pod, 1)]),
    r("Food", Out::Things(Grilled, 1), At::Galley, "", &[(Meat, 1)]),
    r("Food", Out::Things(Stew, 2), At::Galley, "", &[(Meat, 1), (Pod, 2), (Flask, 1)]),
    r("Food", Out::Things(Flask, 1), At::Galley, "Boiled from glass and sea water.", &[(Glass, 1), (Kelp, 1)]),
    r("Materials", Out::Things(Iron, 1), At::Kiln, "", &[(IronOre, 2), (Coal, 1)]),
    r("Materials", Out::Things(Moonsilver, 1), At::Kiln, "", &[(MoonOre, 2), (Coal, 1)]),
    r("Tools", Out::Kit(PICK, 1), At::Bench, "Digs into the ground of any island. Tool 5.", &[(Copper, 5), (Cord, 2), (Shell, 2)]),
    r("Tools", Out::Kit(PICK, 2), At::Bench, "Goes through rock in one stroke, and gets more ore out of it.", &[(Iron, 4), (Cord, 2), (Bellwood, 2)]),
    r("Tools", Out::Kit(PICK, 3), At::Bench, "Digs for as long as you hold it.", &[(Moonsilver, 3), (Bellsteel, 2), (Cell, 2), (Gem, 1)]),
    r("Tools", Out::Things(Charge, 2), At::Bench, "Blows a cave into the rock. Set it down and stand back.", &[(Coal, 3), (Ember, 2), (Cloth, 1)]),
    r("Tools", Out::Things(Homing, 1), At::Bench, "Takes you home to your base stone, once.", &[(Gem, 1), (Glass, 2), (Ember, 1)]),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bags_stack_sort_and_overflow() {
        let mut b = Bag::new(3);
        assert_eq!(b.add(Copper as u8, 100), 0);
        assert_eq!(b.0, vec![(0, 40), (0, 40), (0, 20)]);
        assert_eq!(b.add(Shell as u8, 1), 1, "full");
        assert_eq!(b.add(Copper as u8, 30), 10);
        assert_eq!(b.take(Copper as u8, 45), 45);
        assert_eq!(b.add(Shell as u8, 5), 0);
        assert_eq!((b.has(Copper), b.has(Shell)), (75, 5));
        b.sort();
        assert_eq!(b.0, vec![(0, 40), (0, 35), (1, 5)]);
        b.resize(1);
        assert_eq!(b.0.len(), 3, "nothing is dropped");
        b.resize(5);
        assert_eq!(b.0.len(), 5);
    }
    #[test]
    fn everything_can_be_made_from_what_can_be_found() {
        let mut have = [false; THINGS];
        for t in [Copper, Shell, Kelp, Glass, Ember, Slate, Bellwood, Hide, Carapace, Pod, Flask, Meat, Gland, IronOre, Coal, MoonOre, Gem] { have[t as usize] = true; }
        let mut kit = START;
        for _ in 0..12 { for r in &RECIPES {
            if !r.cost.iter().enumerate().all(|(k, n)| *n == 0 || have[k]) { continue; }
            match r.out { Out::Things(t, _) => have[t as usize] = true, Out::Kit(k, t) if kit[k] + 1 == t => kit[k] = t, _ => {} }
        } }
        assert!(have.iter().all(|h| *h), "{have:?}");
        for k in 0..KIT { assert_eq!(kit[k] as usize, KIT_NAMES[k].iter().filter(|n| !n.is_empty()).count(), "{k}"); }
    }
}
