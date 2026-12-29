//! One running game: rules, camera and picture, behind the calls the page makes.
//! The browser reaches it through wasm-bindgen, the Android app through `native`.
use crate::{chart, human, island::PropKind, items::*, render::Renderer, scene, world::{coop::{Act, Role}, *}};
use glam::{vec3, Vec3Swizzles};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct Game { w: World, r: Option<Renderer>, input: Input, orbit: Option<glam::Vec3>, studio: Option<(glam::Vec4, glam::Vec2)>, shoulder: bool, me: human::Params, acc: f32, moved: bool, size: (i32, i32),
    /// The player's own world, kept safe while they visit a friend's.
    home: Option<World>,
    /// Friends' characters as last built, and where their name tags go.
    crew: Vec<(u8, human::Params)>, looks: Vec<String>, tags: Vec<(u8, glam::Vec3, f32)>,
    house_seen: String,
    /// How wide this player sees, how much walking sways the view, and how far one press turns a loose piece.
    taste: (f32, f32, u8) }

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new(ctx: web_sys::WebGl2RenderingContext, seed: u32, quality: i32) -> Result<Game, String> {
        console_error_panic_hook::set_once();
        let mut g = Game::bare(seed);
        g.r = Some(Renderer::new(glow::Context::from_webgl2_context(ctx), quality.clamp(0, 2), &crate::mesh::models())?);
        Ok(g)
    }
}
impl Game {
    /// A game with nothing to draw on yet.
    pub fn bare(seed: u32) -> Game {
        let mut w = World::new(crate::util::Rng(seed | 1).next());
        w.put_down();
        Game { w, r: None, input: Input::default(), orbit: None, studio: None, shoulder: false, me: human::DEFAULT, acc: 0.0, moved: false, size: (1, 1), home: None, crew: vec![], looks: vec![String::new(); 5], house_seen: String::new(), taste: (1.0, 1.0, 3), tags: vec![] }
    }
    /// Starts a new world on the same screen. The renderer must then `forget` the old one.
    pub fn restart(&mut self, seed: u32) { self.home = None; self.w = World::new(crate::util::Rng(seed | 1).next()); self.w.put_down(); self.acc = 0.0; self.orbit = None; self.studio = None; self.input = Input::default(); }
    pub fn set_renderer(&mut self, r: Option<Renderer>) { self.r = r; self.looks = vec![String::new(); 5]; }
    pub fn wear(&mut self, p: &[f32]) { self.me = human::clean(p); self.show_me(); }
    fn show_me(&mut self) { if self.w.net.role != Role::Solo { let (n, l) = (self.w.net.name.clone(), human::pack(&self.me)); if l != self.w.net.look { self.w.introduce(&n, &l); } } }
    /// Sculpts friends who are new or have changed clothes, at most one a frame.
    fn dress_crew(&mut self) {
        let fine = cfg!(target_arch = "wasm32") as u8;
        self.crew.retain(|c| self.w.net.mates.iter().any(|m| m.body.who == c.0));
        let Some((who, look)) = self.w.net.mates.iter().map(|m| (m.body.who, if m.look.is_empty() { "-" } else { &m.look })).find(|m| self.looks[(m.0 as usize + 1).min(4)] != m.1).map(|m| (m.0, m.1.to_string())) else { return };
        let p = human::unpack(&look);
        if let Some(r) = &mut self.r { r.set_human((who as usize + 1).min(4), &human::build(&p, fine)); }
        self.crew.retain(|c| c.0 != who);
        self.crew.push((who, p));
        self.looks[(who as usize + 1).min(4)] = look;
    }
    /// Whether the last call to `step` moved the world.
    pub fn stepped(&self) -> bool { self.moved }
    pub fn renderer(&mut self) -> Option<&mut Renderer> { self.r.as_mut() }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl Game {
        pub fn resize(&mut self, w: i32, h: i32) -> Result<(), String> {
            self.size = (w.max(16), h.max(16));
            self.r.as_mut().map_or(Ok(()), |r| r.resize(self.size.0, self.size.1))
        }
        pub fn input(&mut self, mx: f32, mz: f32, jump: bool, action: bool, interact: bool, sprint: bool) {
            self.input = Input { mx, mz, jump, action, interact, sprint };
        }
        pub fn look(&mut self, dx: f32, dy: f32) {
            if let Some((s, _)) = &mut self.studio {
                s.x += dx;
                s.y = (s.y + dy).clamp(-0.6, 0.35);
            } else if let Some(o) = &mut self.orbit {
                o.x += dx;
                o.y = (o.y + dy).clamp(-1.2, 0.05);
            } else {
                self.w.yaw += dx;
                self.w.pitch = (self.w.pitch + dy).clamp(-1.45, 1.45);
            }
        }
        /// Fixed steps keep the simulation the same at any frame rate.
        pub fn step(&mut self, dt: f32) {
            const DT: f32 = 1.0 / 60.0;
            self.acc = (self.acc + dt).min(0.25);
        self.moved = self.acc >= DT;
            while self.acc >= DT {
                self.acc -= DT;
                self.w.step(DT, &self.input);
                self.w.step_houses();
            }
        }
        pub fn draw(&mut self) {
            (self.w.wide, self.w.sway, self.w.notch) = self.taste;
            let view = match (self.studio, self.orbit) { (Some((at, shift)), _) => scene::Cam::Studio { at, shift }, (_, Some(o)) => scene::Cam::Orbit(o), _ => if self.shoulder { scene::Cam::Shoulder } else { scene::Cam::Eyes } };
            self.dress_crew();
            let s = scene::build(&self.w, view, &self.me, &self.crew, self.size.0 as f32 / self.size.1 as f32);
            self.tags.clone_from(&s.tags);
            if let Some(r) = &mut self.r { r.frame(&self.w, &s); }
        }
        /// Rebuilds the player's body. Detail 0 to 2; 2 is slowest and meant for close-ups.
        pub fn set_me(&mut self, p: &[f32], detail: u8) { self.me = human::clean(p); self.show_me(); if let Some(r) = &mut self.r { r.set_human(0, &human::build(&self.me, detail)); } }
        pub fn me_default(&self) -> Vec<f32> { human::DEFAULT.to_vec() }
        /// Character screen on or off. `face` frames the head, otherwise the whole figure.
        pub fn studio(&mut self, on: bool, face: bool, sx: f32, sy: f32) {
            let turn = self.studio.map_or(0.35, |s| s.0.x);
            self.studio = on.then(|| (if face { glam::vec4(turn, -0.02, 1.15, 1.595) } else { glam::vec4(turn, -0.06, 5.3, 0.92) }, glam::vec2(sx, sy)));
        }
        pub fn shoulder(&mut self, on: bool) { self.shoulder = on; }
        pub fn photo(&mut self, on: bool) { self.orbit = on.then(|| vec3(self.w.yaw + self.w.course + 0.5, -0.22, 13.0)); }
        pub fn aside(&mut self, x: f32) { self.w.aside = x.clamp(-0.8, 0.8); }
        /// What the menu tells about this world.
        pub fn brief(&self) -> String {
            let w = &self.w;
            serde_json::json!({ "day": w.time as i32 + 1, "night": w.night() > 0.5, "at": w.isle.as_ref().map(|i| i.name.clone()), "q": w.quest, "quest": w.quest_text(), "tiles": w.decks(), "pearls": w.pearls, "lit": w.beacons() }).to_string()
        }
        pub fn zoom(&mut self, d: f32) { if let Some((s, _)) = &mut self.studio { s.z = (s.z * (1.0 + d)).clamp(0.7, 12.0); } else if let Some(o) = &mut self.orbit { o.z = (o.z * (1.0 + d)).clamp(5.0, 30.0); } }
        pub fn set_tool(&mut self, t: usize) { self.w.tool = if t == 3 && self.w.kit[CUTTER] == 0 || t == 4 && self.w.kit[PICK] == 0 { 0 } else { t.min(4) }; }
        pub fn next_arm(&mut self) { self.w.next_arm(); }
        /// The pack, the open crate, the tools, and why each recipe cannot be made now.
        pub fn pack(&self) -> String {
            let w = &self.w;
            let chest = w.chest.and_then(|k| w.tiles.get(&k)).and_then(|t| Some((format!("{:?}", t.item), t.bag.as_ref()?.0.clone())));
            let (made, used) = w.power(w.on_land());
            serde_json::json!({ "pack": w.pack.0, "chest": chest, "kit": w.kit, "gear": w.gear, "stock": w.stock().to_vec(), "why": (0..RECIPES.len()).map(|n| w.cannot(n)).collect::<Vec<_>>(), "ammo": w.ammo, "power": [made, used], "near": w.near_stations() }).to_string()
        }
        /// Names and recipes, which never change.
        pub fn book(&self) -> String {
            let r: Vec<_> = RECIPES.iter().map(|r| { let (kind, a, b) = match r.out { Out::Things(t, n) => (0, t as usize, n), Out::Kit(k, t) => (1, k, t as i32) }; serde_json::json!({ "g": r.group, "out": [kind, a, b], "cost": r.cost.to_vec(), "at": r.at as u8, "about": r.about }) }).collect();
            serde_json::json!({ "things": &ABOUT[..], "kit": KIT_NAMES, "start": START, "recipes": r }).to_string()
        }
        pub fn craft(&mut self, n: usize) { self.w.act(Act::Craft, [n as i32, 0, 0, 0, 0]); }
        pub fn shift(&mut self, side: usize, i: usize, to: usize, j: usize, n: i32) { self.w.act(Act::Shift, [side as i32, i as i32, to as i32, j as i32, n]); }
        pub fn send_slot(&mut self, side: usize, i: usize) { self.w.act(Act::Send, [side as i32, i as i32, 0, 0, 0]); }
        pub fn stow(&mut self) { self.w.act(Act::Stow, [0; 5]); }
        pub fn tidy(&mut self, side: usize) { self.w.act(Act::Tidy, [side as i32, 0, 0, 0, 0]); }
        pub fn toss(&mut self, side: usize, i: usize, n: i32) { self.w.act(Act::Toss, [side as i32, i as i32, n, 0, 0]); }
        pub fn use_slot(&mut self, side: usize, i: usize) { self.w.act(Act::Use, [side as i32, i as i32, 0, 0, 0]); }
        pub fn shut_chest(&mut self) { self.w.act(Act::Shut, [0; 5]); }
        /// Test hook: freeze the body in a pose.
        pub fn test_pose(&mut self, v: &[f32]) { let m = &mut self.w.moves; for (a, b) in [&mut m.run, &mut m.phase, &mut m.side, &mut m.air, &mut m.rise, &mut m.swim, &mut m.stroke, &mut m.go, &mut m.tilt].into_iter().zip(v) { *a = *b; } if let Some(s) = v.get(9) { self.w.swing = *s; } }
        /// Test hook: plenty of everything.
        pub fn test_stock(&mut self) { for (t, a) in ABOUT.iter().enumerate() { self.w.pack.0.push((t as u8, a.1)); } }
        pub fn test_kit(&mut self, kit: &[u8]) { for (k, t) in kit.iter().enumerate().take(KIT) { self.w.kit[k] = *t; } }
        pub fn set_piece(&mut self, p: usize) { self.w.piece = p.min(PIECES.len() - 1); self.w.turn = 0; }
        /// Turns the piece in hand, or what stands where the player looks if there is something.
        pub fn rotate(&mut self, back: bool) { if self.w.turnable().is_some() { self.w.act(Act::Turn, [back as i32, self.w.notch as i32, 0, 0, 0]); } else { self.w.turn_piece(back); } }
        /// Pieces go where the player points, not on the grid.
        pub fn set_free(&mut self, on: bool) { self.w.set_free(on); }
        /// How this player likes it: how wide they see, how much walking sways the view, degrees that one press turns a loose piece.
        pub fn set_taste(&mut self, wide: f32, sway: f32, degrees: f32) { self.taste = (wide.clamp(0.7, 1.4), sway.clamp(0.0, 1.0), (degrees / 5.0).round().clamp(1.0, 18.0) as u8); (self.w.wide, self.w.sway, self.w.notch) = self.taste; }
        /// How this world is played. Friends cannot change it.
        pub fn set_rules(&mut self, danger: u8, day: u8, needs: u8, gratis: bool) { self.w.set_rules(Rules { danger, day, needs, gratis }); }
        /// Danger, length of days, hunger, and whether building is free.
        pub fn rules(&self) -> Vec<u8> { let r = self.w.rules; vec![r.danger, r.day, r.needs, r.gratis as u8] }
        /// The journal: chapters, and the pages that have been found.
        pub fn lore(&self) -> String {
            use crate::world::lore::*;
            serde_json::to_string(&CHAPTERS.iter().enumerate().map(|(c, k)| serde_json::json!({ "name": k.name, "by": k.by, "lies": k.lies, "perk": k.perk, "pages": (0..LEAVES).map(|n| { let p = c * LEAVES + n; self.w.page_known(p).then_some(PAGES[p]) }).collect::<Vec<_>>() })).collect::<Vec<_>>()).unwrap_or_default()
        }
        /// Takes up what is in view, to set it down elsewhere. A guest's own hand takes it at once.
        pub fn lift(&mut self) {
            let seen = if self.w.net.role == Role::Guest { self.w.in_view().filter(|s| s.1 != Piece::Deck) } else { None };
            self.w.act(Act::Lift, [0; 5]);
            if let Some(s) = seen { self.w.hold(s); }
        }
        pub fn undo(&mut self) { self.w.act(Act::Undo, [0; 5]); }
        pub fn pick(&mut self) { self.w.pick(); }
        pub fn anchor(&mut self) { self.w.act(Act::Anchor, [0; 5]); }
        pub fn set_glaze(&mut self, g: u8) { self.w.glaze = g % GLAZES as u8; }
        pub fn set_fold(&mut self, f: u8) { self.w.fold = if matches!(f, 2 | 3 | 6) { f } else { 1 }; }
        pub fn eat(&mut self) { self.w.act(Act::Eat, [0; 5]); }
        pub fn drink(&mut self) { self.w.act(Act::Drink, [0; 5]); }
        pub fn save(&self) -> String { self.home.as_ref().unwrap_or(&self.w).save() }
        /// Opens this raft to friends.
        pub fn host(&mut self, name: &str) { self.leave(); let l = human::pack(&self.me); self.w.host(name, &l); }
        /// Goes to a friend's raft. This player's own world waits until `leave`.
        pub fn join(&mut self, name: &str, uid: &str, token: u32) {
            self.leave();
            let w = World::visit(name, &human::pack(&self.me), uid, token);
            self.home = Some(std::mem::replace(&mut self.w, w));
            self.fresh();
        }
        pub fn leave(&mut self) { self.w.close(); if let Some(h) = self.home.take() { self.w = h; self.fresh(); } }
        /// What to send now; `since` is the time since the last call. See `coop`.
        pub fn net_out(&mut self, since: f32) -> String { self.w.outgoing(since) }
        pub fn net_in(&mut self, peer: &str, message: &str) { self.w.hear(peer, message); }
        pub fn net_gone(&mut self, peer: &str) { self.w.gone(peer); }
        pub fn introduce(&mut self, name: &str) { let l = human::pack(&self.me); self.w.introduce(name, &l); }
        pub fn say(&mut self, text: &str) { self.w.say(text); }
        /// Swaps in a saved world. Everything drifting, biting or half done in the old one goes with it. A bad save changes nothing.
        pub fn load(&mut self, s: &str) -> bool {
            let mut w = World::new(crate::util::Rng(self.w.clock.to_bits() ^ 0x5bd1 | 1).next());
            if !w.load(s) { return false; }
            self.home = None;
            (w.tool, w.piece, w.glaze, w.fold, w.free) = (self.w.tool, self.w.piece, self.w.glaze, self.w.fold, self.w.free);
            self.w = w;
            self.acc = 0.0;
            self.input = Input::default();
            if let Some(r) = &mut self.r { r.forget(); }
            true
        }
        fn fresh(&mut self) { self.acc = 0.0; self.input = Input::default(); if let Some(r) = &mut self.r { r.forget(); } }
        /// Test hook: a veilray that attacks at once.
        pub fn summon(&mut self) { self.w.spawn_ray(); if let Some(r) = self.w.rays.last_mut() { r.timer = 0.0; } }
        /// Picture of one build piece, `n` pixels square; web/pieces.js turns these into the menu's picture sheet.
        pub fn piece_icon(&mut self, i: usize, n: i32) -> Vec<u8> {
            let (p, at) = (PIECES[i].0, vec3(0.0, 30.0, 0.0));
            let mut s = scene::build(&self.w, scene::Cam::Orbit(vec3(0.0, -0.3, 13.0)), &self.me, &[], 1.0);
            s.ghost = scene::piece_batch(p, glam::Mat4::from_translation(at));
            s.pal.sun_dir = vec3(-0.35, 0.75, 0.62).normalize();
            let size = p.item().map(|i| i.bulk());
            let hung = p.item().is_some_and(|i| i.hung());
            let dir = if hung { vec3(0.42, 0.22, 1.0) } else if p.edge().is_some() { vec3(0.50, 0.30, 1.0) } else { vec3(0.62, 0.62, 1.0) }.normalize();
            // Close enough to fill the picture, whatever its size.
            let (rise, wide) = if p == Piece::Sail { (2.4, 6.4) } else if let Some(b) = size.filter(|_| p as usize >= Piece::Stool as usize) { (if hung { 0.0 } else { b.tall * 0.5 }, (b.tall.max((b.r + b.long) * 2.0) * 1.7).clamp(0.6, 7.5)) } else { (1.2, 3.4) };
            let mut mid = at + vec3(0.0, rise, 0.0);
            // A whole building: all of it.
            let (mut lo, mut hi) = (glam::Vec3::MAX, glam::Vec3::MIN);
            if p.plan().is_some() {
                for v in s.ghost.0.iter().flat_map(|v| v.chunks(scene::INST)) { let q = vec3(v[3], v[7], v[11]); lo = lo.min(q - vec3(1.4, 0.2, 1.4)); hi = hi.max(q + vec3(1.4, 2.6, 1.4)); }
                mid = (lo + hi) * 0.5;
            }
            let wide = if p.plan().is_some() { (hi - lo).length() * 1.02 } else { wide };
            let dir = if p.plan().is_some() { vec3(0.55, 0.50, 1.0).normalize() } else { dir };
            self.r.as_mut().and_then(|r| r.icon(&self.w, &s, mid + dir * 20.0, mid, wide, n).ok()).unwrap_or_default()
        }
    /// Test hook: the strokes that came with the island in sight, as kind, x, y, z.
    pub fn test_bites(&self) -> Vec<f32> { self.w.isle.as_ref().map_or(vec![], |i| i.dug.bites.iter().flat_map(|b| { let p = b.at(); [b.kind() as f32, p.x, b.span().0, p.z] }).collect()) }
    /// Test hook: stands the player at a place of the island in sight, `y` above the sea, looking along a yaw of the island's.
    pub fn test_down(&mut self, x: f32, y: f32, z: f32, yaw: f32, pitch: f32) {
        let Some(i) = &self.w.isle else { return };
        let (p, rot) = (i.out(glam::vec2(x, z)), i.rot);
        self.w.pos = vec3(p.x, 0.0, p.y);
        self.w.pos.y = self.w.foot(p, y - DECK_Y + 0.5);
        (self.w.eye_y, self.w.yaw, self.w.pitch, self.w.ashore, self.w.swimming, self.w.grounded) = (self.w.pos.y + EYE, yaw - rot, pitch, true, false, true);
    }
    /// Test hook: an island with an old house of a kind (the `n`th found), the player at `x`, `z` of the house's own frame, `y` over its floor (in the air, with a sixth number), looking along a yaw of its own.
    pub fn test_house(&mut self, k: usize, n: usize, at: Vec<f32>) -> String {
        use crate::island::{plans::KINDS, *};
        let kind = KINDS[k % KINDS.len()];
        let name = format!("{kind:?} {n}");
        if self.house_seen != name {
            let all = BIOMES.into_iter().chain(RELICS).chain([Biome::Moorage]).chain(BIG).filter(|b| Island::homes_of(*b).contains(&kind));
            let found = all.flat_map(|b| (1..12u32).map(move |s| (b, s * 97))).filter_map(|(b, s)| { let i = Island::new(77, s, b, glam::Vec2::ZERO); i.houses.iter().any(|h| h.kind == kind).then_some(i) }).nth(n);
            let Some(mut i) = found else { return "none".into() };
            i.at = glam::vec2(i.half + 30.0, 0.0);
            i.pos = i.at;
            i.beasts.clear();
            (self.w.place, self.w.course, self.w.anchored) = (glam::Vec2::ZERO, 0.0, true);
            self.w.hold_isle(i);
            self.house_seen = name;
        }
        let i = self.w.isle.as_ref().unwrap();
        let h = i.houses.iter().find(|h| h.kind == kind).unwrap();
        // One number: in front of its book (0) or its chest (1), looking at it.
        let at = if at.len() == 1 {
            let (d, t) = if at[0] > 0.5 { h.chest.unwrap_or(h.desk) } else { h.desk };
            let q = d.xz() + crate::util::spin(glam::vec2(0.0, 0.85), t);
            vec![q.x, d.y, q.y, t, -0.55]
        } else { at };
        let (p, turn, y) = (i.out(h.from(glam::vec2(at[0], at[2]))), h.rot, h.at.y + at[1]);
        let say = format!("{:?} floor {:.1} land {:.1}", i.biome, h.at.y, i.land(i.to(p)));
        self.w.pos = vec3(p.x, 0.0, p.y);
        self.w.pos.y = if at.len() > 5 { y - DECK_Y } else { self.w.foot(p, y - DECK_Y + 0.4) };
        (self.w.eye_y, self.w.yaw, self.w.pitch, self.w.ashore, self.w.swimming, self.w.grounded) = (self.w.pos.y + EYE, at[3] + turn, at[4], true, false, true);
        say
    }
    /// Test hook: puts the first veilray in front of the camera, tipped to show its back or its belly.
    pub fn test_ray(&mut self, belly: bool) {
        self.w.spawn_ray();
        let (at, yaw) = (self.w.eye() + self.w.look() * 5.0, self.w.yaw);
        if let Some(r) = self.w.rays.first_mut() { r.pos = at + vec3(0.0, DECK_Y, 0.0); r.yaw = yaw + 2.6; r.pitch = if belly { 1.1 } else { -0.7 }; }
    }
        /// Test hooks for reaching places quickly.
        pub fn test_goto(&mut self, x: f32, z: f32) {
            if let Some(i) = &mut self.w.isle { i.at.y = 0.0; i.pos.y = 0.0; }
            self.w.pos = vec3(x, self.w.ground(glam::vec2(x, z)).max(-DECK_Y - 1.05), z);
            self.w.eye_y = self.w.pos.y + EYE;
            self.w.swimming = false;
        }
        pub fn test_isle(&mut self, n: u32) -> Vec<f32> {
            self.w.isles = n;
            self.w.spawn_isle(0.0);
            let i = self.w.isle.as_ref().unwrap();
            let s = i.props[0].pos;
            vec![i.pos.x, i.pos.y, s.x + i.pos.x, s.z + i.pos.y]
        }
        /// Test hook: one animal, held in a pose, seen from its side: kind, strike, head, pace, metres walked, turn, distance, seconds dead.
        pub fn test_beast(&mut self, k: usize, v: &[f32]) {
            use crate::island::*;
            let Some(i) = &mut self.w.isle else { return };
            for h in &mut i.h { *h = 0.42; }
            i.props.clear();
            let mut b = Beast::new(SPECIES[k % 9], glam::vec2(0.0, 0.0), 1.6);
            (b.strike, b.head, b.pace, b.walk, b.yaw, b.act, b.seed) = (v[0], v[1], v[2], v[3], v[4], Act::Roam, 0.4);
            i.beasts.clear();
            i.fallen.clear();
            if v[6] > 0.0 { i.fallen.push((b, v[6])); } else { i.beasts.push(b); }
            let up = if k == 3 || k == 4 { 0.7 } else { 0.0 };
            self.w.pos = vec3(i.pos.x, 0.42 - DECK_Y - 0.75 + up, i.pos.y - v[5]);
            self.w.eye_y = self.w.pos.y + EYE;
            self.w.ashore = true;
            (self.w.swimming, self.w.yaw, self.w.pitch) = (false, std::f32::consts::PI, -0.14);
        }
        /// Puts the player `back` metres from the nth prop or animal with this name, looking at it.
        pub fn test_see(&mut self, name: &str, n: usize, back: f32, up: f32) -> bool {
            let Some(i) = &self.w.isle else { return false };
            let spots: Vec<glam::Vec3> = i.props.iter().filter(|p| format!("{:?}", p.kind) == name).map(|p| p.pos)
                .chain(i.beasts.iter().filter(|b| format!("{:?}", b.kind) == name).map(|b| vec3(b.pos.x, i.local(b.pos), b.pos.y))).collect();
            let Some(t) = spots.get(n) else { return false };
            let o = vec3(i.pos.x, 0.0, i.pos.y); // set by test_isle, so the raft points north
            let out = if t.xz().length() > 1.0 { t.xz().normalize() } else { glam::vec2(0.6, 0.8) };
            let p = glam::vec2(t.x, t.z) + out.rotate(glam::vec2(0.5, 0.866)) * back;
            let wet = t.y < -1.0;
            let y = if wet { t.y.max(i.local(p)) + up } else { i.local(p).max(-DECK_Y - 1.0) };
            self.w.pos = o + vec3(p.x, y - DECK_Y, p.y);
            self.w.swimming = wet;
            self.w.ashore = !wet;
            self.w.eye_y = self.w.pos.y + EYE;
            let v = o + *t + vec3(0.0, 0.8, 0.0) - (self.w.pos + vec3(0.0, EYE + DECK_Y, 0.0));
            self.w.yaw = (-v.x).atan2(-v.z);
            self.w.pitch = (v.y / v.length()).asin();
            true
        }
        pub fn test_storm(&mut self, v: f32) { self.w.storm = v; }
        pub fn gl_error(&self) -> u32 { self.r.as_ref().map_or(0, |r| r.gl_error()) }
        /// Everything the HUD shows, as JSON. Also drains the event queue.
        pub fn hud(&mut self) -> String {
            let w = &mut self.w;
            let ev = std::mem::take(&mut w.events);
            let charge = if let Tether::Charging(c) = w.tether { c } else { 0.0 };
            let near = w.rays.iter().filter(|r| r.state != RayState::Flee).map(|r| r.pos.xz().distance(w.pos.xz())).fold(99.0, f32::min);
            // Clockwise angle from the view direction to a biting ray.
            let threat = w.rays.iter().find(|r| r.state == RayState::Bite).map(|r| {
                let v = r.pos.xz() - w.pos.xz();
                v.x.atan2(-v.y) + w.yaw
            });
            let bearing = |p: glam::Vec2| { let v = p - w.pos.xz(); (v.x.atan2(-v.y) + w.yaw, v.length()) };
            let isle = w.isle.as_ref().map(|i| { let b = bearing(i.pos); (i.name.clone(), format!("{:?}", i.biome), i.found || i.biome.title().is_some(), b.0, (b.1 - i.half + 60.0).max(0.0), i.props.iter().find_map(|p| Some((bearing(i.out(p.pos.xz())).0, match p.kind { PropKind::Stone => "Pattern stone", PropKind::Beacon if !w.lit.contains(&i.cell) => "Beacon", PropKind::Trader => "Tollkeeper", PropKind::Needle => "Mother Lens", _ => return None })))) });
            let home = bearing(glam::Vec2::ZERO);
            let mark = w.mark.and_then(|c| chart::site(w.seed, c)).map(|s| { let b = bearing(w.from_world(s.at)); (b.0, b.1, s.kind(), w.known.get(&s.cell).copied().unwrap_or(0)) });
            let wind = crate::util::spin(WIND, -w.course);
            let ghosts = w.ghosts();
            let ghost = ghosts.first();
            serde_json::json!({
                "vigor": w.vigor, "water": w.water, "food": w.food, "inv": w.stock().to_vec(), "pods": w.count_of(Thing::Pod), "flasks": w.count_of(Thing::Flask), "kit": w.kit, "arm": w.arm, "wind_up": w.wind_up, "ammo": w.loaded().map(|k| (k, w.pack.has([Thing::Dart, Thing::EmberDart, Thing::BellDart][k as usize]))), "chest": w.chest.is_some(), "near_st": w.near_stations(), "cut": if w.tool == 3 { w.cuttable().and_then(|n| w.isle.as_ref()?.props[n].kind.cut()) } else { None },
                "tool": w.tool, "piece": w.piece, "charge": charge, "prompt": w.prompt().map(|(a, c, ok)| (a, c.to_vec(), ok)), "quest": w.quest_text(), "q": w.quest,
                "day": w.time as i32 + 1, "t": w.day_t(), "night": w.night(), "heart": w.heart, "swim": w.swimming, "helm": w.helm, "sail": w.sail, "speed": w.speed, "wind": wind.x.atan2(-wind.y), "draw": w.draw_of_wind(), "pearls": w.pearls, "extras": w.extras, "lit": w.beacons(), "trading": w.trading, "mark": mark,
                "isle": isle, "home": home, "yaw": w.yaw + w.course, "ashore": w.ashore, "anchored": w.anchored, "breath": w.breath / w.max_breath(), "storm": w.storm, "gear": w.gear, "patterns": w.patterns, "glaze": w.glaze, "fold": w.fold, "gratis": w.rules.gratis, "free": w.free, "loose": w.freely(), "can_free": PIECES[w.piece].0.free() && !PIECES[w.piece].0.always_free(), "turn": w.turn, "copies": ghosts.iter().filter(|g| g.ok).count(), "under": w.swimming && w.pos.y + EYE < -DECK_Y, "deep": w.sunk(), "boat": w.riding().map(|b| { let wind = crate::util::spin(WIND, -b.yaw); serde_json::json!({ "kind": b.hull as u8, "first": w.seat == 0, "v": b.v, "fire": b.fuel / TANK, "wind": wind.x.atan2(-wind.y), "y": b.y }) }), "map": w.around_me(), "near": near, "threat": threat, "bite": w.rays.iter().any(|r| r.state == RayState::Bite), "turnable": w.turnable().is_some(), "why": ghost.map(|g| g.why).unwrap_or(""), "ev": ev,
                "role": match w.net.role { Role::Solo => 0, Role::Host => 1, Role::Guest => 2 }, "joined": w.joined(),
                "crew": w.net.mates.iter().map(|m| (m.body.who, &m.name, self.tags.iter().find(|t| t.0 == m.body.who).map(|t| [t.1.x, t.1.y, t.2]))).collect::<Vec<_>>(),
            }).to_string()
        }
        /// The island in sight for the small map, as JSON; asked for once an island.
        pub fn relief(&self) -> String { serde_json::json!(self.w.isle.as_ref().map(|i| (i.id, format!("{:?}", i.biome), i.relief()))).to_string() }
        /// The sea chart, as JSON: the raft, the wind, and every charted place.
        pub fn chart(&self) -> String {
            let w = &self.w;
            let camps = w.camp_cells();
            let roads = w.roads();
            let sites: Vec<_> = w.charted().into_iter().map(|(s, k)| serde_json::json!({ "c": s.cell, "at": [s.at.x, s.at.y], "kind": s.kind(), "k": k, "relic": s.relic(), "big": s.big(), "camp": camps.contains(&s.cell), "gate": roads.iter().any(|r| r.0 == s.cell), "base": w.bases.get(&s.cell).filter(|_| w.has_stone(s.cell)).map(|b| (b.name.clone(), b.level)), "main": w.home == Some(s.cell), "lit": w.lit.contains(&s.cell) })).collect();
            serde_json::json!({ "at": [w.place.x, w.place.y], "course": w.course, "wind": [WIND.x, WIND.y], "mark": w.mark, "crowned": w.crowned, "sites": sites }).to_string()
        }
        /// The toll road, as JSON: where the player stands, and every gate that is awake.
        pub fn roads(&self) -> String {
            let w = &self.w;
            let here = w.isle.as_ref().map(|i| i.cell);
            let list: Vec<_> = w.roads().into_iter().filter_map(|(c, built)| {
                let s = chart::site(w.seed, c)?;
                let base = w.bases.get(&c).filter(|_| w.has_stone(c));
                let name = base.map(|b| b.name.clone()).unwrap_or_else(|| match s.what { chart::Place::Isle(b) => crate::island::Island::name_of(s.seed, b), _ => String::new() });
                Some(serde_json::json!({ "c": c, "at": [s.at.x - w.place.x, s.at.y - w.place.y], "kind": s.kind(), "name": name, "built": built, "level": base.map_or(0, |b| b.level), "main": w.home == Some(c) && base.is_some(), "here": here == Some(c), "toll": w.toll(c), "why": w.no_road(c) }))
            }).collect();
            serde_json::json!({ "pearls": w.pearls, "hand": w.ring_at_hand(), "open": w.road.is_some(), "list": list }).to_string()
        }
        pub fn travel(&mut self, q: i32, r: i32) { self.w.act(Act::Road, [q, r, 0, 0, 0]); }
        /// The base on the island in sight, as JSON, or null.
        pub fn base(&self) -> String {
            let w = &self.w;
            let Some((_, c, b)) = w.base() else { return "null".into() };
            let (decks, kinds) = w.comforts();
            let rungs: Vec<_> = RUNGS.iter().map(|r| serde_json::json!({ "name": r.name, "perk": r.perk, "decks": r.decks, "kinds": r.kinds, "gate": r.gate, "cost": r.cost.to_vec(), "pearls": r.pearls, "reach": r.reach })).collect();
            serde_json::json!({ "name": b.name, "level": b.level, "main": w.home == Some(c), "rungs": rungs, "decks": decks, "kinds": kinds, "gate": w.ring().is_some(), "gift": w.gift_ready(), "why": w.cannot_raise(), "pearls": w.pearls, "stock": w.stock().to_vec(), "gratis": w.rules.gratis }).to_string()
        }
        /// 0 lets the base grow, 1 makes it the main one, 2 takes the morning's gift.
        pub fn tend_base(&mut self, what: i32) { self.w.act(Act::Base, [what, 0, 0, 0, 0]); }
        pub fn name_base(&mut self, name: &str) { self.w.act(Act::Name, letters(name)); }
        /// The slipway, as JSON: what can be built, and every boat with how far off it lies.
        pub fn ships(&self) -> String {
            let w = &self.w;
            let all: Vec<_> = MAKES.iter().enumerate().map(|(n, m)| serde_json::json!({ "name": m.name, "about": m.about, "cost": m.cost.to_vec(), "seats": m.seats.len(), "pace": m.pace, "why": w.cannot_launch(n) })).collect();
            let used = w.riders();
            let mine: Vec<_> = w.boats.iter().map(|b| serde_json::json!({ "id": b.id, "kind": b.hull as u8, "tied": b.berth.is_some(), "far": w.lies(b).0.length().round(), "used": used.iter().any(|r| r.1 == b.id) })).collect();
            serde_json::json!({ "at": w.slipway().is_some(), "all": all, "mine": mine, "most": FLEET, "stock": w.stock().to_vec(), "gratis": w.rules.gratis }).to_string()
        }
        /// 0 builds the nth kind of boat, 1 calls boat n back, 2 breaks it up.
        pub fn order_boat(&mut self, what: i32, n: i32) { self.w.act(Act::Ship, [what, n, 0, 0, 0]); }
        /// Test hook: open sea, one boat of a kind some way off the raft, the player in it, looking along a yaw of the boat's.
        pub fn test_boat(&mut self, n: usize, yaw: f32, pitch: f32, y: f32) -> bool { self.w.test_boat(n, yaw, pitch, y) }
        pub fn test_yard(&mut self) { self.w.test_yard(); }
        /// Test hook: another ship, `off` metres to the right of where the raft lies.
        pub fn test_ship(&mut self, n: usize, x: f32, z: f32, yaw: f32) { self.w.test_ship(n, x, z, yaw) }
        pub fn set_mark(&mut self, x: i32, y: i32) { self.w.act(Act::Mark, [x, y, 0, 0, 0]); }
        pub fn trades(&self) -> String { serde_json::to_string(&TRADES.iter().map(|t| (t.0, t.1.to_vec(), t.2)).collect::<Vec<_>>()).unwrap_or_default() }
        pub fn trade(&mut self, n: usize) { self.w.act(Act::Trade, [n as i32, 0, 0, 0, 0]); }
        /// Test hook: sails the raft at once to `off` metres south of the nth landmark (five old places by kind, then the Howl, the Moorage, a whirlpool).
        pub fn test_sail(&mut self, n: usize, off: f32) -> String {
            use crate::island::{Biome, RELICS};
            let want = match n { 0..=4 => chart::Place::Isle(RELICS[n]), 5 => chart::Place::Isle(Biome::Howl), 6 => chart::Place::Isle(Biome::Moorage), 8..=10 => chart::Place::Isle(crate::island::BIG[n - 8]), 11 | 12 => chart::Place::Isle(crate::island::VAST[n - 11]), _ => chart::Place::Gyre };
            let Some(s) = chart::around(self.w.seed, glam::Vec2::ZERO, 9).into_iter().find(|s| s.what == want) else { return String::new() };
            self.w.drop_isle();
            self.w.stacks.clear();
            self.w.place = s.at + glam::vec2(0.0, off);
            self.w.course = 0.0;
            self.w.helm = false;
            self.w.step(1.0 / 60.0, &Input::default());
            format!("{:?} at {}", s.what, s.at)
        }
        /// Test hook: a homestead on the nth great island, seen from `back` metres off at an angle.
        pub fn test_camp(&mut self, n: usize, back: f32, yaw: f32, up: f32) -> Vec<f32> {
            self.test_sail(8 + n % 3, 132.0);
            self.w.anchored = true;
            // At no distance: nothing built yet, standing on the spot.
            let spot = if back > 0.0 { self.w.homestead() } else { self.w.level_spot().map(|k| { let p = self.w.spot(k.0, k.1, crate::world::LAND); vec3(p.x, self.w.ground(p), p.y) }) };
            let Some(c) = spot else { return vec![] };
            let p = c + vec3(yaw.sin() * back, 0.0, yaw.cos() * back);
            self.w.ashore = true;
            self.w.swimming = false;
            self.w.pos = vec3(p.x, self.w.ground(p.xz()).max(c.y - 0.5) + up, p.z);
            self.w.eye_y = self.w.pos.y + EYE;
            self.w.yaw = yaw;
            self.w.pitch = if back > 0.0 { ((c.y + 1.2 - self.w.eye_y) / back).atan() } else { -0.7 };
            vec![p.x, self.w.pos.y, p.z, c.y]
        }
        /// Test hook: before the old ring of the nth of a few islands, `back` metres off at an angle; tells what stands there.
        pub fn test_ring(&mut self, n: usize, awake: bool, back: f32, yaw: f32, up: f32) -> String {
            if back > 0.0 { self.test_sail(n, 96.0); if self.w.isle.is_none() { self.test_sail(n, 132.0); } }
            self.w.anchored = true;
            let Some((c, i)) = self.w.isle.as_ref().map(|i| (i.cell, i)) else { return "no island".into() };
            let Some(r) = i.old_ring() else { return format!("no ring on {:?}", i.biome) };
            let b = back.abs();
            let l = r.pos.xz() + glam::vec2((r.rot + yaw).sin(), (r.rot + yaw).cos()) * b;
            let (p, at, g) = (i.out(l), i.out(r.pos.xz()), i.local(l));
            let v = at - p;
            (self.w.ashore, self.w.swimming) = (true, false);
            self.w.pos = vec3(p.x, g.max(0.0) - DECK_Y + up, p.y);
            self.w.eye_y = self.w.pos.y + EYE;
            self.w.yaw = (-v.x).atan2(-v.y);
            self.w.pitch = ((r.pos.y + 2.0 - DECK_Y - self.w.eye_y) / b).atan();
            if awake { self.w.woken.insert(c); }
            format!("{:?} {:?}", c, self.w.isle.as_ref().map(|i| i.name.clone()))
        }
        /// Test hook: a base stone of a level, and a gate that is awake, in the homestead just made.
        pub fn test_base(&mut self, level: u8) -> bool { self.w.test_base(level) }
        /// Test hook: stands on a mainland, a way along its water and beside it, looking round from `up` metres; tells the ground there.
        pub fn test_land(&mut self, n: usize, x: f32, z: f32, up: f32, yaw: f32, pitch: f32) -> Vec<f32> {
            if self.w.isle.as_ref().is_none_or(|i| i.biome != crate::island::VAST[n]) { self.test_sail(11 + n, 186.0); }
            self.w.anchored = true;
            let Some(i) = &self.w.isle else { return vec![] };
            let p = i.out(glam::vec2(x, z));
            let g = i.local(glam::vec2(x, z));
            (self.w.ashore, self.w.swimming) = (true, false);
            self.w.pos = vec3(p.x, g.max(0.0) - DECK_Y + up, p.y);
            self.w.eye_y = self.w.pos.y + EYE;
            (self.w.yaw, self.w.pitch) = (yaw, pitch);
            vec![g, i.props[0].pos.x, i.props[0].pos.y, i.props[0].pos.z]
        }
        pub fn test_set(&mut self, course: f32, sail: f32, time: f32) { self.w.course = course; self.w.sail = sail; self.w.time = time; }
        pub fn test_giant(&mut self) { self.w.giant = Some((vec3(27.0, -1.0, -10.0), 0.0, 70.0)); }
        pub fn test_light(&mut self) { self.test_stock(); self.w.test_harvest(); }
        /// Costs in build menu order.
        pub fn costs(&self) -> String {
            serde_json::to_string(&PIECES.iter().map(|p| (format!("{:?}", p.0), self.w.price(p.0).to_vec(), p.1, if self.w.rules.gratis { 0 } else { p.2 })).collect::<Vec<_>>()).unwrap_or_default()
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loading_leaves_the_old_world_behind() {
        let mut g = Game::bare(5);
        g.w.pack = Bag(vec![(0, 7), (1, 6)]);
        g.w.pack.resize(16);
        let kept = g.save();
        g.summon();
        for _ in 0..300 { g.step(0.05); }
        g.w.pack = Bag::new(16);
        let (tiles, time) = (g.w.tiles.len(), g.w.time);
        assert!(!g.load("{}") && g.w.time == time && g.w.tiles.len() == tiles, "a bad save must change nothing");
        assert!(g.load(&kept));
        assert_eq!((g.w.pack.has(Thing::Copper), g.w.rays.len()), (7, 0));
        assert_eq!(g.save(), kept);
    }
}
