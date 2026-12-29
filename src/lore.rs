//! What the people before left written down, and how it is found.
use super::*;
use crate::island::plans::Kind as Old;

pub struct Chapter { pub name: &'static str, pub by: &'static str, pub lies: &'static str, pub perk: &'static str }
pub const CHAPTERS: [Chapter; 6] = [
    Chapter { name: "The Long Tide", by: "Written in the cottages", lies: "Cottages, mills and glasshouses", perk: "You know how to live on little: hunger and thirst come a fifth slower" },
    Chapter { name: "Keepers of the Light", by: "Ilse Vane, keeper of the Quiet Ring", lies: "Bell houses and watchtowers", perk: "Your lanterns keep veilrays a quarter further away" },
    Chapter { name: "The Toll Road", by: "Bram Oyle, tollkeeper", lies: "Toll houses", perk: "The Tollkeeper gives you two pearls where others get one" },
    Chapter { name: "Under the Hill", by: "Corrin Hale, foreman", lies: "Old mines and smelting houses", perk: "Every lump of ore gives one more" },
    Chapter { name: "The Barge Folk", by: "Maud Tarn, captain of barges", lies: "Boat sheds", perk: "Everything you sail runs a tenth faster" },
    Chapter { name: "The Mother Lens", by: "Oda Quill, last keeper of the Lens", lies: "Archives and lens houses", perk: "Aboard your raft you heal twice as fast" },
];
/// Pages in a chapter.
pub const LEAVES: usize = 6;
/// Title and words of each page, chapter after chapter.
pub const PAGES: [(&str, &str); 36] = [
    // The Long Tide
    ("Notches on the doorpost", "Mother cuts a notch in the post for me every birthday, and one for the sea at the bottom step. This year we both grew. I grew two fingers. The sea grew four. She says it is only a high spring. She said that last year too, and then she carried the flour upstairs.\n\nWren, eight years old"),
    ("The miller's account", "Ground for the lower village: nothing. The lower village has moved in with the upper. Ground for the upper: double.\n\nI have stopped keeping the tides by the moon, for they no longer listen to her. The water comes up when the great light burns high, and eases when it is trimmed. I told the toll house so. They told me to grind flour."),
    ("Seed list", "Saved: pods, reeds, lampweed, two kinds of bean. Not saved: the orchard. Salt gets in by the roots.\n\nWhat grows in a box of earth on a float does well, and glowfruit does best of all. It asks for a little rain and a lamp beside it. If we must live on the water, we shall not starve there."),
    ("Wren's second book", "I drew the sea and the great light on one sheet, every day for a year. They make two lines that go up and down together, like a road and its hedge. When the Mother Lens was shut for cleaning, the water fell and we found our gate again.\n\nI showed it to the tollkeeper. He gave me a biscuit. Now I shall show it to somebody who does not give biscuits."),
    ("Left on the table", "We have gone up to the bell house with the others. The door is not locked. There is no sense in locking it against water.\n\nIf you come by boat, tie up to the chimney. There is tea in the blue tin. The floorboards are good and straight, and you may have them. Build something that floats."),
    ("A letter, never sent", "Wren has gone with the lens-keeper to count things. I said she was too young. She said the sea had not asked how old anybody was.\n\nThis morning I cut her notch where I think she will be next year. If she comes home taller, I will cut it again. If the house is gone by then, the post will float."),
    // Keepers of the Light
    ("The keeper's rule", "Trim the lamp at dusk. Wind the bell at dusk. Count your people in, and ring for those you cannot count.\n\nA light says where the rock is. A bell says where the door is. In fog you want both. And never sleep with the lamp low, for the rays come up into the dark as moths come up to a flame, and they are hungrier."),
    ("Of the veilrays", "There were never many when I was young. One or two in a summer, far out, like kites somebody had let go of. They cannot bear a lantern. I have seen one fold up like a wet sheet at the edge of the light.\n\nThey are born in deep water, and every year there is more of it. I do not think it is the rays that have gone wrong."),
    ("An order from the council", "To all keepers. From the new moon the Mother Lens will burn a third brighter, so that ships may sail the outer road by night. The five old beacons will be lit from her, and their own hearts put away in store.\n\nKeepers who object may do so in writing.\n\nBelow, in another hand: I object. I. Vane"),
    ("Watch log", "First hour, clear. Second hour, clear. Third hour, the Mother Lens so bright that I read this book by her from forty miles off. Fourth hour, water on the bottom stair. It was not there at the second.\n\nI sent the boy down to see whether he had spilt something. He came back wet to the knee."),
    ("Names for the wall", "When a boat does not come home we ring until the tide turns, and then we cut the name into the wall. I have cut eleven this year.\n\nI asked Oda Quill what all her light was for, if I must still cut names. She did not answer at once. That is why I trust her."),
    ("The last ringing", "Oda came tonight, with a girl and a book of numbers. When she has done what she must, I will put out my own lamp with my own hand, so that the storm has nothing here to follow. We shall ring until the rope wears through.\n\nWhoever comes after us: light the five first. Never again one light to do the work of six."),
    // The Toll Road
    ("Rates of passage", "Through any gate, for a raft or a barge with everybody aboard: one pearl. For livestock: one pearl. For wind, rain and bad temper: nothing.\n\nThe road will have you there before the kettle boils. Kindly stand on your own deck, or right before the ring. The road takes both, and leaves the swimmer."),
    ("How a gate is woken", "Stand the ring in good ground, where it can see the water. Set a pearl in its crown and strike it once. If it hums, stand back. If another answers, the road between them is open.\n\nA gate that nobody uses falls asleep. I am told it is not the pearl it wants, but the company."),
    ("Bram Oyle's daybook", "Forty rafts today. My grandfather rowed this road in nine days, with a goat. They come through, they pay, they complain that it is damp.\n\nI asked the gatewright what drives it. The Mother Lens, he said. And what drives the Mother Lens? He had to go and see about a hinge."),
    ("To the council of the road", "Every new gate draws on the Lens, and every year she is turned up to feed them. The harbour steps are under. I have moved the toll house uphill twice.\n\nI would not complain of the work. But there will be no third time, gentlemen, because there is no more hill."),
    ("A girl with a chart", "A girl called Wren showed me two lines on a sheet of paper. I gave her a biscuit and sent her home.\n\nThen I sat and looked at my takings by the month, and the harbour marks by the month, and saw that I had been drawing her picture myself for years, with money in it. I have kept the tolls of a flood."),
    ("Closed until further notice", "Tonight I shut the road. The gates are not broken, only asleep, and will wake for a keeper who asks them one at a time.\n\nI shall stay at the Moorage and trade in small things. Somebody ought to be there when people come by again. If you read this, and have a pearl to spare, bring it. I will put the kettle on."),
    // Under the Hill
    ("Rules of the shaft", "A prop at every third pace. No flame near a keg. Nobody goes down alone, and nobody comes up alone either, whatever words were had at the bottom.\n\nIf the lamp burns low, leave. If the lamp goes out, you should have left."),
    ("What the hill is made of", "Copper near the grass, and coal under that. Iron where the rock turns red. Deeper down comes moonsilver, which looks like nothing at all until you breathe on it.\n\nLowest of all lie the gems, in pockets no bigger than a cupboard. They are warm. I do not tell the new hands that until they have held one."),
    ("The order book", "The Lens wants forty ribs of moonsilver and a crown of cut gems by midsummer. That is twice last year's order, and last year's was twice the one before.\n\nWe have come to the bottom of the old maps. I asked what we do when there is no more hill. They have sent me a longer rope."),
    ("The wet gallery", "Salt water came in at the ninth gallery, and not from above. I tasted it, and so did the pony, and neither of us liked it.\n\nThe sea lies under this island and pushes, like a cat under a blanket. In nineteen years I never saw a tide come up through a floor."),
    ("Warm stones", "Set two gems beside a dish of water, light the lamp behind them, and the water climbs the side of the dish. We all stood and watched it.\n\nNobody had anything to say, until Pell asked how many we had sent them, then. I keep the books. I knew the number. I said I would have to look it up."),
    ("Picks down", "No more stones for the Lens, whatever they pay. Oda Quill came down here herself and asked us, and we gave her our word.\n\nThe galleries are open to anybody with a small need and an honest pick. Take what you will use. Leave the props in. If you find my good lamp on the seventh landing, it is yours. You will have earned it."),
    // The Barge Folk
    ("Barge law", "A rope thrown is a rope caught. Share water first, news second and opinions last.\n\nIf you find a hull adrift, call three times before you board her, and then knock. What is adrift belongs to whoever needs it, except the cat."),
    ("How to build on water", "Start with one deck and a good float. Add the next when the first has stopped surprising you. Give a deck six sides, for the sea comes from all of them.\n\nNever nail what you can lash. A nailed raft breaks. A lashed raft shrugs."),
    ("The night of two moons", "We saw the Lens lit to her full from two hundred miles away. She rose like a second moon, and the sea went to her. I have no better word for it.\n\nEvery barge in the fleet swung on her anchor and pointed the same way, like dogs that have heard a gate."),
    ("Of wreckers", "There are crews now that follow the drowned villages and take the doors off with the people still behind them. They hang out a lamp where there is no harbour.\n\nIf a light moves that ought to stand, or stands that ought to move, go about. An honest lamp has somebody singing near it."),
    ("The Shoals", "Ninety barges lie on the Shoals, and I put them there. Filled with stone and sunk in a row, to break the swell before it reached the last of the low villages. It held for one winter, and that was long enough to bring everyone away.\n\nPeople call it a graveyard. I call it the best wall I ever built."),
    ("One raft more", "Quill asked me for a raft without a crew. Seven decks, one sail, and room in the middle for a lantern's heart. I said nobody launches a raft with no one aboard. She said there would be someone.\n\nSo we built her on the slip at the Shoals, and when the last beacon went dark we pushed her off, and stood there like fools, waving."),
    // The Mother Lens
    ("On the making of the Lens", "She was built small. One flame and one ring of glass, to hold one storm away from one harbour, and she did it well.\n\nThat is the trouble with a thing that works. Somebody always asks what it would do if it were bigger."),
    ("What the light holds down", "The Howl is not weather. It is everything the Lens has ever pushed away, all in one place. While she burns it lies flat beneath her, like a dog under a table. Burn her brighter, and it must lie flatter.\n\nI have put my ear to the floor of the lamp room. It is breathing."),
    ("A girl with a book", "She walked in past four clerks, laid two lines in front of me and said, Is it you? I said it was the moon. She said she had checked the moon.\n\nWe worked at it that night and the next, and on the third morning I went out and was sick over the rail. It is us. The light lifts the sea."),
    ("What could be done", "Dim her, and the Howl gets up. Burn her, and the water does. But a load that sinks one boat can be shared among six. If the five old beacons burned again, each from a heart of its own, she need only burn low, and the storm would have no one place to gather.\n\nThe five would have to be lit first. It would take years. We have a hill and a half."),
    ("The night I put out the light", "The council would not, and so I did. I used a bucket, in the end. It made such a small noise. Then the wind turned round and came in, and I shut the door on it and ran.\n\nNo village has drowned since. And every ship at sea that night was left in the dark. Both of these are mine. I write them down so that nobody else is blamed."),
    ("To the keeper", "I am old now, and Oda is gone. I set the pattern stones wherever I could land, so that hands we never met could build what we knew. The sea has stopped rising. I measured it.\n\nIf you have come this far on a raft with a lantern in it, then it worked, and you are the someone. Light the five. Then go in to her, and light her low. I would have liked to see it.\n\nCut a notch for me. Wren"),
];
/// What lies in the chests of the old houses.
const HOARDS: [(&[(Thing, i32)], i32); 7] = [
    (&[(Thing::Bellsteel, 2), (Thing::Cloth, 2)], 1), (&[(Thing::Cell, 1), (Thing::Pane, 3)], 1), (&[(Thing::Iron, 3), (Thing::Coal, 4)], 1), (&[(Thing::Ember, 5), (Thing::Cord, 3)], 1),
    (&[(Thing::Plate, 4), (Thing::Pane, 2)], 1), (&[(Thing::Moonsilver, 1), (Thing::Charge, 2)], 1), (&[(Thing::Pod, 4), (Thing::Flask, 4)], 2),
];

/// Which reading stand has been read, and the pages that lay there.
pub(super) type Read = BTreeMap<(Cell, u16), [u8; 2]>;

impl World {
    pub fn page_known(&self, n: usize) -> bool { self.pages >> n & 1 == 1 }
    /// A chapter found to its last page.
    pub fn learned(&self, chapter: usize) -> bool { self.pages >> (chapter * LEAVES) & 63 == 63 }
    /// Reads the stand in front: two pages of its chapter, in order, and always the same ones here.
    pub(super) fn read_desk(&mut self, id: u16) {
        let Some(i) = &self.isle else { return };
        let (cell, want) = (i.cell, i.houses.iter().find(|h| h.id == id).map_or(Old::SmeltHouse.chapter(), |h| h.kind.chapter()));
        if let Some(p) = self.stands.get(&(cell, id)) { let p = *p; return self.event("page", format!("{} {}", p[0], p[1])); }
        // Its own chapter first, then whichever is still short of pages.
        let gap = |c: usize| (c * LEAVES..(c + 1) * LEAVES).filter(|n| !self.page_known(*n)).take(2).collect::<Vec<_>>();
        let mut two = gap(want);
        if two.is_empty() { two = (0..CHAPTERS.len()).map(gap).find(|v| !v.is_empty()).unwrap_or_else(|| vec![want * LEAVES + LEAVES - 1]); }
        let (a, b) = (two[0], *two.get(1).unwrap_or(&two[0]));
        let before: Vec<bool> = (0..CHAPTERS.len()).map(|c| self.learned(c)).collect();
        let new = two.iter().filter(|n| !self.page_known(**n)).count() as i32;
        for n in &two { self.pages |= 1 << n; }
        self.stands.insert((cell, id), [a as u8, b as u8]);
        self.pearls += new;
        self.event("page", format!("{a} {b}"));
        if new > 0 { self.event("loot", format!("+{new} pearl{}", if new == 1 { "" } else { "s" })); }
        if let Some(c) = (0..CHAPTERS.len()).find(|c| self.learned(*c) && !before[*c]) { self.event("win", format!("{} is complete. {}", CHAPTERS[c].name, CHAPTERS[c].perk)); }
    }
    /// Opens the chest of an old house. It is only filled once.
    pub(super) fn open_coffer(&mut self, id: u16) {
        let Some(i) = &self.isle else { return };
        let h = (i.cell.0.wrapping_mul(7919) ^ i.cell.1.wrapping_mul(104_729)).unsigned_abs() as usize + id as usize / 4 * 3;
        let (things, pearls) = HOARDS[h % HOARDS.len()];
        self.pearls += pearls;
        self.give_all(&some(things));
        let list: Vec<String> = things.iter().map(|(t, n)| format!("+{n} {}", ABOUT[*t as usize].0)).chain([format!("+{pearls} pearl{}", if pearls == 1 { "" } else { "s" })]).collect();
        self.event("treasure", format!("The chest opens  {}", list.join("  ")));
    }

    // ---- walls and floors ---------------------------------------------------------------
    /// The old house around a place, and that place on the island.
    fn housed(&self, p: Vec2) -> Option<(&House, Vec2)> { let i = self.isle.as_ref().filter(|i| !i.houses.is_empty())?; let l = i.to(p); Some((i.house_at(l)?, l)) }
    /// The highest floor of an old house at a place that is not above `y`.
    pub(super) fn storey(&self, p: Vec2, y: f32) -> Option<f32> { let (h, l) = self.housed(p)?; h.floor(l, y + DECK_Y).map(|f| f - DECK_Y) }
    /// Whatever is overhead: rock, or the floor above.
    pub(super) fn over(&self, p: Vec2, y: f32) -> Option<f32> {
        let up = self.housed(p).and_then(|(h, l)| h.ceiling(l, y + DECK_Y)).map(|c| c - DECK_Y);
        match (up, self.roof(p, y)) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// In the stones of an old house.
    pub fn stones(&self, p: Vec3) -> bool { self.housed(p.xz()).is_some_and(|(h, l)| h.solid(l.extend(p.y + DECK_Y).xzy())) }
    /// Keeps somebody with their feet at `y` out of old walls.
    pub(super) fn walled(&self, p: Vec2, y: f32) -> Vec2 { match self.housed(p) { Some((h, l)) => { let q = h.push(l, y + DECK_Y, 0.30); if q == l { p } else { self.isle.as_ref().unwrap().out(q) } } None => p } }
    /// Inside an old house, under its roof or what is left of it.
    pub fn indoors(&self) -> bool { self.housed(self.pos.xz()).is_some_and(|(h, l)| h.holds(l) && self.pos.y + DECK_Y > h.at.y - 0.4 && self.pos.y + DECK_Y < h.at.y + 5.0) }
    /// Tells what stands here, once each time one comes to it.
    pub fn step_houses(&mut self) {
        let now = self.housed(self.pos.xz()).map(|(h, _)| (h.id, h.kind.name()));
        if now.map(|n| n.0) != self.visiting { self.visiting = now.map(|n| n.0); if let Some((_, name)) = now { self.event("house", name); } }
    }
    /// Old houses give way where somebody has built or dug before they were there. What stands about loose was put into them since.
    pub(super) fn yield_houses(&mut self) {
        let Some(i) = &self.isle else { return };
        if i.houses.is_empty() { return; }
        let mut spots: Vec<(Vec2, f32)> = self.tiles.keys().filter(|k| (LAND..LOOSE).contains(&k.2)).map(|k| (center(k.0, k.1), R)).collect();
        if let Some(c) = self.camps.get(&i.cell) { spots.extend(c.tiles.iter().filter(|(k, _)| k.2 < LOOSE).map(|(k, _)| (center(k.0, k.1), R))); }
        spots.extend(i.strokes().iter().map(|b| (b.at().xz(), b.radius())));
        if spots.is_empty() { return; }
        self.isle.as_mut().unwrap().make_way(&|p, r| spots.iter().any(|(c, w)| c.distance(p) < r + w));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::{plans::KINDS, BIG, BIOMES};
    fn at_house(kind: Old) -> World {
        for b in BIOMES.into_iter().chain([Biome::Moorage]).chain(RELICS).chain(BIG).filter(|b| Island::homes_of(*b).contains(&kind)) { for s in 1..30 {
            let i = Island::new(1, s * 97, b, Vec2::ZERO);
            if !i.houses.iter().any(|h| h.kind == kind) { continue; }
            let mut w = World::new(4242);
            w.fixed = true;
            w.stacks.clear();
            w.salvage.clear();
            let mut i = i;
            i.beasts.clear();
            i.at = vec2(i.half + 25.0, 0.0);
            i.pos = i.at;
            w.isle = Some(i);
            w.anchored = true;
            w.events.clear();
            return w;
        }}
        panic!("no island has a {kind:?}");
    }
    /// Walks to a place on the island, straight on, with feet that start at height `y`.
    fn walk(w: &mut World, way: &[Vec2]) {
        for to in way {
            for _ in 0..60 * 8 {
                let d = w.isle.as_ref().unwrap().out(*to) - w.pos.xz();
                if d.length() < 0.12 { break; }
                w.yaw = (-d.x).atan2(-d.y);
                w.vigor = 100.0;
                w.step(1.0 / 60.0, &Input { mz: 1.0, ..Default::default() });
            }
        }
    }
    #[test]
    fn pages_are_well_made() {
        for (t, p) in PAGES { assert!(t.len() < 40 && (120..560).contains(&p.len()) && !p.contains("  ") && p.is_ascii(), "{t}: {}", p.len()); }
        let words: usize = PAGES.iter().map(|p| p.1.split_whitespace().count()).sum();
        println!("{words} words");
    }
    #[test]
    fn a_house_can_be_entered_and_read() {
        for kind in [Old::Cottage, Old::BellHouse, Old::Archive, Old::SmeltHouse, Old::TollHouse, Old::LensHouse, Old::Mill, Old::Glasshouse, Old::BoatShed] {
            let mut w = at_house(kind);
            let (id, door, before, desk) = { let i = w.isle.as_ref().unwrap(); let h = i.houses.iter().find(|h| h.kind == kind).unwrap(); let x = h.door(); (h.id, h.from(x), h.from(x + vec2(0.0, 2.4)), h.from(h.desk.0.xz())) };
            let start = w.isle.as_ref().unwrap().out(before);
            w.pos = start.extend(w.ground(start)).xzy();
            w.ashore = true;
            w.grounded = true;
            let inside = { let h = w.isle.as_ref().unwrap().houses.iter().find(|h| h.id == id).unwrap(); h.from(h.door() - vec2(0.0, 0.9)) };
            walk(&mut w, &[door, inside]);
            let floor = w.isle.as_ref().unwrap().houses.iter().find(|h| h.id == id).unwrap().at.y;
            assert!((w.pos.y + DECK_Y - floor).abs() < 0.05, "{kind:?}: feet at {} on a floor at {floor}", w.pos.y + DECK_Y);
            assert!(w.indoors(), "{kind:?}");
            // Its walls hold: whoever runs at them from the middle comes out only where there is a way out.
            let from = w.pos;
            for k in 0..12 {
                (w.pos, w.vel) = (from, Vec3::ZERO);
                let mut was = true;
                for _ in 0..70 {
                    w.yaw = k as f32 * 0.524;
                    w.step(1.0 / 60.0, &Input { mz: 1.0, ..Default::default() });
                    let i = w.isle.as_ref().unwrap();
                    let (l, h) = (i.to(w.pos.xz()), i.houses.iter().find(|h| h.id == id).unwrap());
                    let q = h.into(l);
                    assert!(!was || h.holds(l) || h.ways.iter().any(|w| w.distance(q) < 0.9), "{kind:?}: through the wall at {q}");
                    was = h.holds(l);
                }
            }
            w.pos = from;
            // Read the book.
            w.pos = { let i = w.isle.as_ref().unwrap(); let h = i.houses.iter().find(|h| h.id == id).unwrap(); let (d, t) = h.desk; let q = i.out(h.from(d.xz() + spin(vec2(0.0, 0.75), t))); q.extend(w.pos.y).xzy() };
            let d = w.isle.as_ref().unwrap().out(desk) - w.pos.xz();
            w.yaw = (-d.x).atan2(-d.y);
            w.step(1.0 / 60.0, &Input::default());
            assert_eq!(w.prompt().map(|p| p.0).as_deref(), Some("Read the book"), "{kind:?}");
            let pearls = w.pearls;
            w.step(1.0 / 60.0, &Input { interact: true, ..Default::default() });
            let first = kind.chapter() * LEAVES;
            assert!(w.page_known(first) && w.page_known(first + 1) && w.pearls == pearls + 2, "{kind:?}");
            assert!(w.events.iter().any(|e| e.kind == "page" && e.text == format!("{first} {}", first + 1)));
            // Reading it again gives the same pages and nothing more.
            w.events.clear();
            w.step(1.0 / 60.0, &Input::default());
            w.step(1.0 / 60.0, &Input { interact: true, ..Default::default() });
            assert!(w.pearls == pearls + 2 && w.pages.count_ones() == 2 && w.events.iter().any(|e| e.kind == "page"));
        }
    }
    #[test]
    fn a_tower_can_be_climbed() {
        let mut w = at_house(Old::Watchtower);
        let (id, way) = { let i = w.isle.as_ref().unwrap(); let h = i.houses.iter().find(|h| h.kind == Old::Watchtower).unwrap(); (h.id, h.climb()) };
        let start = { let i = w.isle.as_ref().unwrap(); let h = i.houses.iter().find(|h| h.id == id).unwrap(); i.out(h.from(h.door() + vec2(0.0, 2.4))) };
        w.pos = start.extend(w.ground(start)).xzy();
        (w.ashore, w.grounded) = (true, true);
        let way: Vec<Vec2> = { let i = w.isle.as_ref().unwrap(); let h = i.houses.iter().find(|h| h.id == id).unwrap(); std::iter::once(h.door()).chain(way).map(|q| h.from(q)).collect() };
        walk(&mut w, &way);
        let top = w.isle.as_ref().unwrap().houses.iter().find(|h| h.id == id).unwrap().at.y + 5.4;
        assert!((w.pos.y + DECK_Y - top).abs() < 0.1, "feet at {}, top at {top}", w.pos.y + DECK_Y);
        assert!(w.over(w.pos.xz(), w.pos.y + 0.6).is_none(), "open sky on top");
    }
    #[test]
    fn a_whole_chapter_teaches() {
        let mut w = at_house(Old::TollHouse);
        for n in 0..5 { w.isle.as_mut().unwrap().cell = (n, 7); w.read_desk(60_000 + n as u16 * 4); }
        assert_eq!(w.pages.count_ones(), 10, "two at a time, and on to the next chapter");
        let c = (0..6).filter(|c| w.learned(*c)).count();
        assert!(c >= 1 && w.events.iter().any(|e| e.kind == "win"));
        // It is kept in the save, stands too.
        let s = w.save();
        let mut b = World::new(1);
        assert!(b.load(&s));
        assert!(b.pages == w.pages && b.stands == w.stands);
        for n in 0..40 { b.isle = None; let mut i = Island::new(2, 5, Biome::Moorage, Vec2::ZERO); i.cell = (n, 9); b.isle = Some(i); b.read_desk(60_000); }
        assert_eq!(b.pages.count_ones(), 36, "all of them can be found");
    }
    #[test]
    fn houses_give_way_to_camps() {
        let mut w = at_house(Old::Cottage);
        let (at, n) = { let i = w.isle.as_ref().unwrap(); (i.houses[0].at.xz(), i.houses.len()) };
        w.yield_houses();
        assert_eq!(w.isle.as_ref().unwrap().houses.len(), n);
        // Furniture is welcome; a deck is not.
        w.loose.insert(LOOSE, [at.x, 3.0, at.y, 0.0]);
        w.yield_houses();
        assert_eq!(w.isle.as_ref().unwrap().houses.len(), n);
        let k = hex_at(at);
        w.tiles.insert((k.0, k.1, LAND), Tile::new(Item::None));
        w.yield_houses();
        let i = w.isle.as_ref().unwrap();
        assert!(i.houses.len() == n - 1 && i.house_at(at).is_none());
        assert_eq!(i.props.iter().filter(|p| p.kind == PropKind::Lectern && p.id < 60_100).count(), n - 1);
    }
    /// Stands the player at a place in a house, looking along one of its directions.
    fn stand_in(w: &mut World, kind: Old, at: Vec2, to: Vec2, pitch: f32) -> u16 {
        let i = w.isle.as_ref().unwrap();
        let h = i.houses.iter().find(|h| h.kind == kind).unwrap();
        let (p, d, id) = (i.out(h.from(at)), i.out(h.from(at + to)) - i.out(h.from(at)), h.id);
        w.pos = vec3(p.x, h.at.y - DECK_Y, p.y);
        (w.ashore, w.grounded, w.vel) = (true, true, Vec3::ZERO);
        (w.yaw, w.pitch) = ((-d.x).atan2(-d.y), pitch);
        w.eye_y = w.pos.y + EYE;
        id
    }
    #[test]
    fn an_old_house_can_be_furnished() {
        let mut w = at_house(Old::Cottage);
        w.rules.gratis = true;
        w.free = true;
        w.tool = 2;
        let floor = w.isle.as_ref().unwrap().houses.iter().find(|h| h.kind == Old::Cottage).unwrap().at.y;
        let hand = |w: &mut World, p: Piece| { w.piece = p.index(); w.turn = 0; };
        // Something on the floor: anywhere there is room, and never in the wall.
        let (mut stood, mut n) = (0, 0);
        for k in 0..24 {
            stand_in(&mut w, Old::Cottage, vec2(0.0, 0.6), Vec2::from_angle(k as f32 * 0.262), -0.75);
            hand(&mut w, Piece::Stool);
            let Some(g) = w.ghosts().pop() else { continue };
            if !g.ok { continue; }
            n += 1;
            assert!((g.at.y + DECK_Y - floor).abs() < 0.03, "stands on the boards: {} on {floor}", g.at.y + DECK_Y);
            let i = w.isle.as_ref().unwrap();
            assert!(i.houses.iter().any(|h| h.holds(i.to(g.at.xz()))) && !w.stones(g.at + Vec3::Y * 0.3), "stands inside, clear of the wall");
            if stood < 3 { let had = w.loose.len(); w.place(); stood += (w.loose.len() > had) as i32; }
        }
        assert!(n >= 6 && stood >= 2, "{n} places, {stood} stools");
        // Something on the wall.
        let mut hung = 0;
        for k in 0..24 {
            stand_in(&mut w, Old::Cottage, vec2(0.0, 0.0), Vec2::from_angle(k as f32 * 0.262), 0.0);
            hand(&mut w, Piece::Painting);
            let had = w.loose.len();
            if w.ghosts().first().is_some_and(|g| g.ok) { w.place(); }
            hung += w.loose.len() - had;
            if hung == 2 { break; }
        }
        assert_eq!(hung, 2, "pictures on an old wall");
        // All of it is still there when the island comes up again, and so is the house.
        let (had, houses) = (w.loose.clone(), w.isle.as_ref().unwrap().houses.len());
        w.drop_loose();
        w.yield_houses();
        assert_eq!((&w.loose, w.isle.as_ref().unwrap().houses.len()), (&had, houses));
        for _ in 0..120 { w.step(1.0 / 60.0, &Input::default()); }
        assert_eq!(w.loose, had);
        // No deck goes in here.
        w.free = false;
        stand_in(&mut w, Old::Cottage, vec2(0.0, 0.6), vec2(0.0, -1.0), -0.9);
        hand(&mut w, Piece::Deck);
        assert!(w.ghosts().iter().all(|g| !g.ok));
    }
    #[test]
    fn every_kind_comes_up() { for k in KINDS { at_house(k); } }
}
