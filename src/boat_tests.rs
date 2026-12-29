use super::*;
use crate::world::coop::tests::Party;
const DT: f32 = 1.0 / 60.0;
fn go(w: &mut World, secs: f32, i: &Input) { for _ in 0..(secs / DT) as usize { w.step(DT, i); w.salvage.clear(); w.rays.clear(); } }
fn still() -> Input { Input::default() }
fn push(mx: f32, mz: f32) -> Input { Input { mx, mz, ..still() } }
fn press(w: &mut World) { w.step(DT, &Input { interact: true, ..still() }); w.step(DT, &still()); }
/// Open water, a raft at rest, and a slipway at hand.
fn yard() -> World {
    let mut w = World::new(7);
    w.isle = None; w.fixed = true; w.stacks.clear(); w.salvage.clear(); w.anchored = true;
    w.rules.danger = 0;
    w.rich();
    w.tiles.insert((0, 1, 0), Tile::new(Item::Slipway));
    let p = w.spot(0, 1, 0);
    w.pos = vec3(p.x, 0.0, p.y - 0.9);
    w
}
fn own(n: usize) -> World { let mut w = yard(); w.shipwright(0, n as i32); assert_eq!(w.boats.len(), 1, "{:?}", w.events.last().map(|e| &e.text)); w }
/// Stands beside the last boat and gets in.
fn aboard(n: usize) -> World {
    let mut w = own(n);
    let (at, _) = w.lies(&w.boats[0]);
    let k = w.tiles.keys().filter(|k| k.2 == 0).min_by(|a, b| center(a.0, a.1).distance(at).total_cmp(&center(b.0, b.1).distance(at))).copied().unwrap();
    let c = center(k.0, k.1);
    let p = c + (at - c).normalize() * 0.5;
    w.pos = vec3(p.x, 0.0, p.y);
    let v = at - p;
    (w.yaw, w.pitch) = ((-v.x).atan2(-v.y), -0.4);
    assert!(w.boat_at_hand().is_some(), "{at} {p}");
    press(&mut w);
    assert!(w.boat == w.boats[0].id && w.seat == 0);
    w
}
#[test]
fn every_boat_floats_and_steers() {
    for (n, m) in MAKES.iter().enumerate() {
        let mut w = aboard(n);
        w.pitch = 0.0;
        let from = w.boats[0].at;
        go(&mut w, 1.0, &still());
        assert!(w.boats[0].at.distance(from) < 1.0 && w.boats[0].berth.is_none());
        // Out to open water, then the wind behind.
        let b = &mut w.boats[0];
        (b.at, b.yaw, b.v, b.fuel) = (w.place + vec2(0.0, 60.0), (-WIND.x).atan2(-WIND.y), 0.0, 60.0);
        let (at, yaw) = (w.boats[0].at, w.boats[0].yaw);
        go(&mut w, 7.0, &push(0.0, 1.0));
        let b = w.boats[0];
        println!("ok: {} went {:.1} m, {:.1} m/s", m.name, b.at.distance(at), b.v);
        assert!((b.at - at).normalize().dot(ahead(yaw)) > 0.99 && b.v > m.pace * 0.85 && b.v < m.pace * 1.05);
        assert!(w.pos.xz().distance(w.from_world(b.at)) < 2.0 && !w.swimming && !w.ashore && w.pos.y > -DECK_Y - 0.01);
        // To the right turns right, and the view with it.
        let (y, view) = (b.yaw, w.yaw);
        go(&mut w, 1.0, &push(1.0, 1.0));
        assert!(wrap(w.boats[0].yaw - y) < -0.3 && (wrap(w.yaw - view) - wrap(w.boats[0].yaw - y)).abs() < 0.02);
        go(&mut w, 6.0, &push(0.0, -1.0));
        assert!(w.boats[0].v < -0.4, "backs");
    }
}
#[test]
fn wind_and_fire_drive_them() {
    let mut w = aboard(1);
    let b = &mut w.boats[0];
    (b.at, b.yaw) = (w.place + vec2(0.0, 60.0), WIND.x.atan2(WIND.y));
    go(&mut w, 9.0, &push(0.0, 1.0));
    assert!((1.2..4.0).contains(&w.boats[0].v), "against the wind {}", w.boats[0].v);
    let mut w = aboard(2);
    w.pack = Bag::new(16);
    w.boats[0].at = w.place + vec2(0.0, 60.0);
    w.boats[0].fuel = 1.0;
    go(&mut w, 6.0, &push(0.0, 1.0));
    assert!(w.boats[0].v < 1.6 && w.events.iter().any(|e| e.text.contains("cold")));
    w.give(Thing::Coal, 2);
    go(&mut w, 6.0, &push(0.0, 1.0));
    assert!(w.boats[0].v > 8.0 && w.pack.has(Thing::Coal) == 1);
}
#[test]
fn a_pod_dives_and_its_crew_breathes() {
    let mut w = aboard(3);
    w.boats[0].at = w.place + vec2(0.0, 40.0);
    w.pitch = -0.7;
    go(&mut w, 9.0, &push(0.0, 1.0));
    let deep = w.boats[0].y;
    assert!(deep < -8.0 && w.pos.y < deep + 1.0 && w.breath > w.max_breath() - 0.1 && w.vigor > 90.0, "{deep}");
    // Out into the water down there, and in again.
    w.step_in_or_out();
    assert!(w.swimming && w.boat == 0 && w.pos.y < -7.0);
    go(&mut w, 0.4, &still());
    assert!(w.breath < w.max_breath());
    let v = w.from_world(w.boats[0].at) - w.pos.xz();
    w.yaw = (-v.x).atan2(-v.y);
    w.step_in_or_out();
    assert!(w.boat != 0);
    go(&mut w, 12.0, &Input { jump: true, ..still() });
    assert!(w.boats[0].y > -0.05);
}
#[test]
fn hulls_stop_at_the_raft_and_at_the_shore() {
    for n in 0..4 {
        let mut w = aboard(n);
        w.boats[0].fuel = 90.0;
        for a in 0..8 {
            let d = Vec2::from_angle(a as f32 * 0.785);
            let b = &mut w.boats[0];
            (b.at, b.yaw, b.v) = (w.place + d * 18.0, d.x.atan2(d.y), 0.0);
            go(&mut w, 7.0, &push(0.3, 1.0));
            let at = w.from_world(w.boats[0].at);
            let near = w.tiles.keys().map(|k| hex_sdf(at, center(k.0, k.1))).fold(99.0, f32::min);
            assert!(near > MAKES[n].beam * 0.6, "{:?} runs {near} into the raft", MAKES[n].hull);
        }
    }
    // Round real islands, driven at the beach from many sides.
    for seed in [7u32, 21, 40] {
        let mut w = World::new(seed);
        w.rules.danger = 0;
        w.rich();
        let s = chart::around(seed, Vec2::ZERO, 3).into_iter().find(|s| matches!(s.what, Place::Isle(_))).unwrap();
        w.drop_isle();
        (w.place, w.course, w.anchored) = (s.at + vec2(0.0, s.wide() + 92.0), 0.0, true);
        go(&mut w, 0.1, &still());
        let half = w.isle.as_ref().expect("an island").half;
        w.boats.push(Boat { id: 1, hull: Hull::Skiff, at: s.at, yaw: 0.0, y: 0.0, v: 0.0, rudder: 0.0, fuel: 0.0, berth: None, goal: (Vec2::ZERO, 0.0, 0.0) });
        let mut landed = 0;
        for a in 0..10 {
            let d = Vec2::from_angle(a as f32 * TAU / 10.0);
            (w.boat, w.seat) = (1, 0);
            (w.boats[0].at, w.boats[0].yaw, w.boats[0].v) = (s.at + d * (half + 6.0), d.x.atan2(d.y), 0.0);
            go(&mut w, 30.0, &push(0.0, 1.0));
            let b = w.boats[0];
            let g = w.isle.as_ref().unwrap().local(b.at - s.at);
            assert!(g < 0.25, "seed {seed}: {g} m of land under the keel");
            w.yaw = wrap(b.yaw - w.course);
            w.step_in_or_out();
            assert_eq!(w.boat, 0);
            go(&mut w, 0.5, &still());
            landed += w.ashore as u32;
        }
        println!("ok: seed {seed} landed {landed} of 10");
        assert!(landed >= 5);
    }
}
#[test]
fn a_boat_is_tied_up_called_back_saved_and_broken_up() {
    let mut w = aboard(0);
    // Out and back in: it lies by the raft and goes with it.
    press(&mut w);
    assert!(w.boat == 0 && !w.swimming && w.boats[0].berth.is_some());
    go(&mut w, 0.5, &still());
    assert!(!w.swimming && !w.ashore, "stands on the raft");
    let lies = w.lies(&w.boats[0]);
    (w.place, w.course) = (vec2(400.0, -90.0), 1.0);
    go(&mut w, 0.1, &still());
    assert!(w.boats[0].at.distance(w.to_world(lies.0)) < 0.1);
    let mut l = World::new(3);
    assert!(l.load(&w.save()) && l.boats.len() == 1 && l.boats[0].berth.unwrap().0.distance(lies.0) < 0.01);
    // Left behind somewhere, it comes when it is called.
    w.boats[0].berth = None;
    w.boats[0].at = w.place + vec2(900.0, 0.0);
    assert!(l.load(&w.save()) && l.boats[0].at.distance(w.boats[0].at) < 0.1 && l.boats[0].berth.is_none());
    let p = w.spot(0, 1, 0);
    w.pos = vec3(p.x, 0.0, p.y - 0.9);
    w.shipwright(1, 1);
    assert!(w.boats[0].berth.is_some());
    for n in [1, 2, 3, 0] { w.shipwright(0, n); }
    println!("ok: {} boats lie by a small raft", w.boats.len());
    assert!(w.boats.len() >= 4);
    for a in 0..w.boats.len() { for b in 0..a { let (p, q) = (w.lies(&w.boats[a]).0, w.lies(&w.boats[b]).0); assert!(p.distance(q) > 1.0, "{p} {q}"); } }
    let (many, wood) = (w.boats.len(), w.count_of(Thing::Bellwood));
    w.pack.take(Thing::Bellwood as u8, 20);
    let _ = wood;
    let wood = w.count_of(Thing::Bellwood);
    w.shipwright(2, 1);
    assert!(w.boats.len() == many - 1 && w.count_of(Thing::Bellwood) == wood + 3);
}
#[test]
fn the_raft_waits_and_nobody_loses_it() {
    let mut w = aboard(1);
    w.anchored = false;
    w.sail = 1.0;
    go(&mut w, 0.2, &push(0.0, 1.0));
    assert!(w.anchored, "the last one off drops the anchor");
    w.boats[0].at = w.place + WIND * 215.0;
    w.boats[0].yaw = (-WIND.x).atan2(-WIND.y);
    go(&mut w, 8.0, &push(0.0, 1.0));
    assert!(w.boats[0].at.distance(w.place) < TETHER_SEA + 0.5 && w.events.iter().any(|e| e.text.contains("lose sight")));
    assert!(w.ghosts().is_empty() && !w.on_land());
    // Whoever blacks out in a boat wakes aboard.
    w.vigor = -1.0;
    go(&mut w, 0.1, &still());
    assert!(w.boat == 0 && w.pos.length() < 4.0);
}
#[test]
fn ships_are_hailed_boarded_and_driven_off() {
    let mut w = yard();
    w.fixed = false;
    w.place = vec2(700.0, 5000.0);
    let at = |w: &mut World, s: Sort, d: f32| { w.passer = Some(Passer { sort: s, at: w.place + vec2(d, 0.0), yaw: 0.0, v: 0.0, y: 0.0, calls: 0, hp: 5.0, flash: 0.0, left: 200.0, next: 1.0, told: false, goal: (Vec2::ZERO, 0.0) }); (w.yaw, w.pitch) = (-PI * 0.5, 0.0); };
    w.course = 0.0;
    // Three calls, then a knock.
    at(&mut w, Sort::Derelict, 14.0);
    for n in 0..3 { assert!(w.prompt().unwrap().0.starts_with("Call"), "{n}"); press(&mut w); }
    w.passer.as_mut().unwrap().at = w.place + vec2(w.pos.x + 1.7 + 3.0, 0.0);
    assert_eq!(w.prompt().unwrap().0, "Knock, and climb aboard");
    let pearls = w.pearls;
    w.pack = Bag::new(16);
    press(&mut w);
    assert!(w.pearls == pearls + 1 && w.pack.has(Thing::Gem) == 1);
    go(&mut w, 40.0, &still());
    assert!(w.passer.is_none(), "she sinks");
    // Boarding without a word wakes what sleeps there.
    w.rules.danger = 1;
    let x = w.pos.x + 4.7;
    at(&mut w, Sort::Derelict, x);
    let v = w.vigor;
    press(&mut w);
    assert!(w.vigor < v && w.pack.has(Thing::Gem) == 1);
    w.passer = None;
    // Pilgrims come alongside and trade.
    at(&mut w, Sort::Pilgrims, 70.0);
    go(&mut w, 45.0, &still());
    let s = w.passer.unwrap();
    println!("ok: pilgrims lie {:.1} m off", s.at.distance(w.place));
    assert!(s.at.distance(w.place) < 24.0);
    let v = w.from_world(s.at) - w.pos.xz();
    w.yaw = (-v.x).atan2(-v.y);
    assert_eq!(w.prompt().unwrap().0, "Trade with the pilgrims");
    press(&mut w);
    go(&mut w, 0.5, &still());
    assert!(w.trading);
    w.passer = None;
    go(&mut w, 0.1, &still());
    assert!(!w.trading);
    // Wreckers wait to be come upon, then shoot at the deck, and flee when hit.
    w.time = 3.9;
    at(&mut w, Sort::Wreckers, 90.0);
    go(&mut w, 6.0, &still());
    assert!(!w.passer.unwrap().told && w.hail().is_none());
    w.passer.as_mut().unwrap().at = w.place + vec2(48.0, 0.0);
    go(&mut w, 25.0, &still());
    let s = w.passer.unwrap();
    assert!(s.told && w.tiles.values().any(|t| t.hp < t.full()) && w.tiles.values().all(|t| t.hp > 3.9));
    assert!(s.at.distance(w.place) > w.extent() + 5.0);
    let pearls = w.pearls;
    for _ in 0..5 {
        let c = w.from_world(w.passer.unwrap().at);
        w.shots_out.push(Shot { pos: vec3(c.x, 1.2, c.y - 6.0), vel: vec3(0.0, 2.0, 30.0), kind: 0, left: 2.0 });
        w.step(DT, &still());
        for _ in 0..30 { w.step(DT, &still()); }
    }
    assert!(w.pearls == pearls + 1 && w.passer.unwrap().left < 0.0);
    go(&mut w, 45.0, &still());
    assert!(w.passer.is_none());
}
#[test]
fn ships_turn_up_now_and_then() {
    let mut w = World::new(11);
    w.quest = 9;
    let (mut seen, mut kinds) = (0, vec![]);
    let mut had = false;
    for n in 0..(60 * 60 * 40) {
        w.step(DT, &still());
        if n % 600 == 0 { w.rays.clear(); (w.vigor, w.water, w.food) = (100.0, 100.0, 100.0); }
        if w.passer.is_some() && !had { seen += 1; kinds.push(w.passer.unwrap().sort); }
        had = w.passer.is_some();
    }
    println!("ok: {seen} ships in forty minutes: {kinds:?}");
    assert!((2..=7).contains(&seen));
}
#[test]
fn friends_share_a_boat() {
    let mut p = Party::new(2);
    p.host.isle = None; p.host.fixed = true; p.host.stacks.clear(); p.host.anchored = true;
    p.host.rules.danger = 0;
    let b = Boat { id: 1, hull: Hull::Skiff, at: Vec2::ZERO, yaw: 0.0, y: 0.0, v: 0.0, rudder: 0.0, fuel: 0.0, berth: None, goal: (Vec2::ZERO, 0.0, 0.0) };
    let berth = p.host.find_berth(&b, vec2(4.0, 0.0)).unwrap();
    p.host.boats.push(Boat { berth: Some(berth), ..b });
    p.run(0.5, &still(), &[]);
    assert!(p.guests[0].boats.len() == 1 && p.guests[0].lies(&p.guests[0].boats[0]).0.distance(berth.0) < 0.05);
    for g in &mut p.guests {
        let k = berth.0 - berth.0.normalize() * 1.6;
        (g.pos, g.yaw, g.pitch) = (vec3(k.x, 0.0, k.y), (-berth.0.x).atan2(-berth.0.y), -0.2);
    }
    p.run(0.4, &still(), &[]);
    assert!(p.guests[0].boat_at_hand().is_some());
    let e = Input { interact: true, ..still() };
    p.run(0.15, &still(), &[e.clone(), still()]);
    p.run(0.5, &still(), &[]);
    p.run(0.15, &still(), &[still(), e.clone()]);
    p.run(0.6, &still(), &[]);
    assert_eq!((p.guests[0].boat, p.guests[0].seat, p.guests[1].boat, p.guests[1].seat), (1, 0, 1, 1));
    let from = p.host.boats[0].at;
    p.run(6.0, &still(), &[push(0.0, 1.0), still()]);
    let at = p.host.boats[0].at;
    println!("ok: rowed {:.1} m", at.distance(from));
    assert!(at.distance(from) > 8.0);
    for g in &p.guests { assert!(g.boats[0].at.distance(at) < 1.0, "{} {at}", g.boats[0].at); assert!(g.pos.xz().distance(g.from_world(at)) < 2.2); }
    assert!(p.host.boats[0].v > 2.0 && !p.host.deserted());
    // The first gets out into the water; the second takes over.
    p.run(0.15, &still(), &[e, still()]);
    p.run(0.5, &still(), &[]);
    assert!(p.guests[0].boat == 0 && p.guests[0].swimming);
    assert_eq!((p.guests[1].boat, p.guests[1].seat), (1, 0));
    p.host.passer = Some(Passer { sort: Sort::Pilgrims, at: p.host.place + vec2(30.0, 0.0), yaw: 0.4, v: 0.0, y: 0.0, calls: 0, hp: 5.0, flash: 0.0, left: 90.0, next: 1.0, told: false, goal: (Vec2::ZERO, 0.0) });
    p.run(1.0, &still(), &[]);
    let (a, b) = (p.host.passer.unwrap(), p.guests[1].passer.unwrap());
    assert!(a.at.distance(b.at) < 1.0 && b.sort == Sort::Pilgrims);
    // An order for a boat, from a guest.
    p.host.passer = None;
    p.host.tiles.insert((0, 1, 0), Tile::new(Item::Slipway));
    p.host.rules.gratis = true;
    p.host.net.stir();
    let c = center(0, 1);
    p.guests[0].boat = 0;
    let k = p.host.net.mates.iter().position(|m| m.body.swimming).unwrap();
    let who = p.host.net.mates[k].body.who;
    p.host.for_mate(who, |w| { (w.pos, w.swimming, w.grounded) = (vec3(c.x, 0.0, c.y - 0.9), false, true); });
    p.run(1.0, &still(), &[]);
    assert!(p.guests[0].slipway().is_some());
    p.guests[0].act(coop::Act::Ship, [0, 1, 0, 0, 0]);
    p.run(1.0, &still(), &[]);
    assert!(p.host.boats.len() == 2 && p.guests[0].boats.len() == 2 && p.guests[1].boats.len() == 2);
}

/// Goes round the way a player would: order at a slipway, walk to the boat, look at it, use, and drive off.
#[test]
fn a_boat_beside_a_slipway_can_be_entered_and_driven_off() {
    let mut worst = 99.0f32;
    for n in 0..4 { for slip in DIRS { for anchored in [true, false] {
        let mut w = yard();
        w.tiles.remove(&(0, 1, 0));
        let k = (slip.0, slip.1, 0);
        w.tiles.insert(k, Tile::new(Item::Slipway));
        w.anchored = anchored;
        let c = center(k.0, k.1);
        w.pos = vec3(c.x * 0.6, 0.0, c.y * 0.6);
        w.shipwright(0, n as i32);
        assert_eq!(w.boats.len(), 1);
        let (at, _) = w.lies(&w.boats[0]);
        // Every standing place along the deck beside it.
        let mut ways = 0;
        for a in 0..16 {
            let p = at + Vec2::from_angle(a as f32 * TAU / 16.0) * (MAKES[n].beam + 1.0);
            if w.floor_at(p, 0.5).is_none() || p.distance(c) < 0.5 { continue; }
            let v = at - p;
            (w.pos, w.yaw, w.pitch) = (vec3(p.x, 0.0, p.y), (-v.x).atan2(-v.y), -0.5);
            let says = w.prompt().map(|p| p.0).unwrap_or_default();
            assert_ne!(says, "Order boats", "{:?} at {slip:?}, from {p}", MAKES[n].hull);
            ways += (says.starts_with("Take the") || says.starts_with("Climb")) as u32;
        }
        assert!(ways > 0, "{:?} at {slip:?}", MAKES[n].hull);
        let p = at - at.normalize() * (MAKES[n].beam + 0.8);
        (w.pos, w.yaw, w.pitch) = (vec3(p.x, 0.0, p.y), (-at.x).atan2(-at.y), -0.5);
        press(&mut w);
        assert!(w.boat != 0, "{:?} at {slip:?}: {:?}", MAKES[n].hull, w.prompt().map(|p| p.0));
        // The anchor key does no harm out here.
        w.pitch = 0.0;
        w.anchor();
        let from = w.boats[0].at;
        go(&mut w, 10.0, &push(0.0, 1.0));
        worst = worst.min(w.boats[0].at.distance(from));
        assert!(w.boats[0].at.distance(from) > 8.0, "{:?} at {slip:?} went {}", MAKES[n].hull, w.boats[0].at.distance(from));
    } } }
    println!("ok: every boat got away, {worst:.1} m at least in ten seconds");
}
/// Boats ordered from a shore must be reachable and able to leave.
#[test]
fn a_boat_from_the_shore_gets_out_to_sea() {
    let mut stuck = vec![];
    for seed in [7u32, 21, 40] { for n in 0..4 { for side in 0..4 {
        let mut w = World::new(seed);
        w.rules.danger = 0;
        w.rich();
        let s = chart::around(seed, Vec2::ZERO, 3).into_iter().find(|s| matches!(s.what, Place::Isle(_))).unwrap();
        w.drop_isle();
        (w.place, w.course, w.anchored) = (s.at + vec2(0.0, s.wide() + 92.0), 0.0, true);
        go(&mut w, 0.1, &still());
        // Down from the middle to the waterline.
        let d = Vec2::from_angle(side as f32 * TAU / 4.0 + 0.3);
        let i = w.isle.as_ref().unwrap();
        let r = (0..400).map(|k| i.half - k as f32 * 0.4).find(|r| i.local(d * *r) > 0.4).unwrap();
        let near = w.from_world(s.at + d * r);
        let mut b = Boat { id: 1, hull: MAKES[n].hull, at: s.at, yaw: 0.0, y: 0.0, v: 0.0, rudder: 0.0, fuel: 90.0, berth: None, goal: (Vec2::ZERO, 0.0, 0.0) };
        assert!(w.lay(&mut b, Some((near, true))), "no water by the shore");
        w.boats.push(b);
        (w.boat, w.seat) = (1, 0);
        go(&mut w, 14.0, &push(0.0, 1.0));
        let off = w.boats[0].at.distance(b.at);
        if off < 8.0 { stuck.push((seed, MAKES[n].name, side, off)); }
    } } }
    println!("ok: {} of 48 stuck {stuck:?}", stuck.len());
    assert!(stuck.is_empty());
}
