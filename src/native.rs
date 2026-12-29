//! The Android side: Java owns the window, this owns the game. The page above the picture sends
//! calls as a name and a JSON list; drawing happens on the GL thread.
use crate::{game::Game, human, lan::{Finder, Lan, News}, mesh, render::Renderer, world::Input};
use serde_json::{json, Value};
use glow::HasContext;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

struct App {
    game: Game,
    quality: i32,
    /// What the page last said, and presses not yet seen by a step.
    raw: Input,
    tap: Input,
    /// The world runs while the page keeps asking for steps.
    alive: Option<Instant>,
    last: Instant,
    density: f32,
    view: (i32, i32),
    scale: f32,
    times: Vec<f32>,
    hold: i32,
    body: Option<human::Mesh>,
    detail: u8,
    params: Vec<f32>,
    /// The world was swapped, so what the renderer kept of the old one is wrong.
    stale: bool,
    err: String,
    /// A context waiting for its renderer, and the plain frames it has shown.
    fresh: Option<glow::Context>,
    shown: u32,
    /// Friends on the Wi-Fi: the line to them, and the search for open rafts.
    lan: Option<Lan>,
    find: Option<Finder>,
    sent: Instant,
}
// GL objects are only touched on the GL thread; the lock keeps the rest apart.
unsafe impl Send for App {}
static APP: Mutex<Option<App>> = Mutex::new(None);
/// Calls that need no answer wait here, so the page never waits for a frame to finish drawing.
static QUEUE: Mutex<Vec<(String, Vec<Value>)>> = Mutex::new(Vec::new());
/// The newest body asked for, and whether the sculptor is running.
static WANT: Mutex<(Option<(Vec<f32>, u8)>, bool)> = Mutex::new((None, false));
static WAKE: Condvar = Condvar::new();
/// Built once, away from the GL thread: Android shows nothing until that thread has drawn.
static MODELS: OnceLock<Vec<mesh::Mb>> = OnceLock::new();

fn with<T>(f: impl FnOnce(&mut App) -> T) -> T {
    let mut g = APP.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| App {
        game: Game::bare(1), quality: 1, raw: Input::default(), tap: Input::default(), alive: None, last: Instant::now(), density: 2.0, view: (16, 16),
        scale: 0.0, times: vec![], hold: 0, body: None, detail: 0, params: human::DEFAULT.to_vec(), stale: false, err: String::new(), fresh: None, shown: 0, lan: None, find: None, sent: Instant::now(),
    }))
}
/// Sculpts the character off to one side. While a slider moves, bodies in between are skipped.
fn dress(p: Vec<f32>, detail: u8) {
    let mut w = WANT.lock().unwrap_or_else(|e| e.into_inner());
    w.0 = Some((p, detail));
    WAKE.notify_one();
    if std::mem::replace(&mut w.1, true) { return; }
    std::thread::spawn(|| loop {
        let (p, d) = {
            let mut w = WANT.lock().unwrap_or_else(|e| e.into_inner());
            loop { if let Some(x) = w.0.take() { break x; } w = WAKE.wait(w).unwrap_or_else(|e| e.into_inner()); }
        };
        let m = human::build(&human::clean(&p), d);
        with(|a| a.body = Some(m));
    });
}
impl App {
    fn top(&self) -> f32 { ([1.35, 1.7, 2.2][self.quality as usize] / self.density).min(1.0) }
    fn fit(&mut self) {
        let s = if self.scale > 0.0 { self.scale } else { self.top() };
        let (w, h) = ((self.view.0 as f32 * s) as i32, (self.view.1 as f32 * s) as i32);
        if let Some(r) = self.game.renderer() { r.screen = Some(self.view); }
        if let Err(e) = self.game.resize(w, h) { self.err = e; }
    }
}

/// Calls with no answer, as a JSON list of `[name, [arguments]]`.
pub fn send(batch: &str) {
    if let Ok(b) = serde_json::from_str::<Vec<(String, Vec<Value>)>>(batch) { QUEUE.lock().unwrap_or_else(|e| e.into_inner()).extend(b); }
}
/// A call with an answer, in JSON.
pub fn call(name: &str, args: &str) -> String {
    let v: Vec<Value> = serde_json::from_str(args).unwrap_or_default();
    with(|a| { a.drain(); a.run(name, &v) })
}
impl App {
    fn drain(&mut self) {
        let q = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
        for (n, v) in q { self.run(&n, &v); }
    }
    /// May run on any thread, so nothing here touches GL.
    fn run(&mut self, name: &str, v: &[Value]) -> String {
        let f = |i: usize| v.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let b = |i: usize| match v.get(i) { Some(Value::Bool(b)) => *b, Some(Value::Number(n)) => n.as_f64() != Some(0.0), _ => false };
        let t = |i: usize| v.get(i).and_then(Value::as_str).unwrap_or("");
        let a = self;
        let g = &mut a.game;
        match name {
            "set_me" => {
                a.params = v.first().and_then(Value::as_array).map(|p| p.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect()).unwrap_or_default();
                a.detail = f(1) as u8;
                g.wear(&a.params);
                dress(a.params.clone(), a.detail);
            }
            "ready" => return json!(if a.err.is_empty() { json!(g.renderer().is_some()) } else { json!(a.err) }).to_string(),
            "restart" => { a.lan = None; g.restart(v.first().and_then(Value::as_u64).unwrap_or(1) as u32); a.alive = None; a.stale = true; }
            "input" => {
                a.raw = Input { mx: f(0), mz: f(1), jump: b(2), action: b(3), interact: b(4), sprint: b(5) };
                a.tap.jump |= a.raw.jump;
                a.tap.action |= a.raw.action;
                a.tap.interact |= a.raw.interact;
            }
            "step" => a.alive = Some(Instant::now()),
            "look" => g.look(f(0), f(1)),
            "studio" => g.studio(b(0), b(1), f(2), f(3)),
            "shoulder" => g.shoulder(b(0)),
            "photo" => g.photo(b(0)),
            "aside" => g.aside(f(0)),
            "brief" => return g.brief(),
            "zoom" => g.zoom(f(0)),
            "set_tool" => g.set_tool(f(0) as usize),
            "set_piece" => g.set_piece(f(0) as usize),
            "set_glaze" => g.set_glaze(f(0) as u8),
            "set_fold" => g.set_fold(f(0) as u8),
            "rotate" => g.rotate(b(0)),
            "set_free" => g.set_free(b(0)),
            "set_taste" => g.set_taste(f(0), f(1), f(2)),
            "set_rules" => g.set_rules(f(0) as u8, f(1) as u8, f(2) as u8, b(3)),
            "rules" => return json!(g.rules()).to_string(),
            "lore" => return json!(g.lore()).to_string(),
            "lift" => g.lift(),
            "undo" => g.undo(),
            "pick" => g.pick(),
            "anchor" => g.anchor(),
            "set_mark" => g.set_mark(f(0) as i32, f(1) as i32),
            "trade" => g.trade(f(0) as usize),
            "ships" => return json!(g.ships()).to_string(),
            "order_boat" => g.order_boat(f(0) as i32, f(1) as i32),
            "roads" => return json!(g.roads()).to_string(),
            "base" => return json!(g.base()).to_string(),
            "travel" => g.travel(f(0) as i32, f(1) as i32),
            "tend_base" => g.tend_base(f(0) as i32),
            "name_base" => g.name_base(t(0)),
            "chart" => return json!(g.chart()).to_string(),
            "trades" => return json!(g.trades()).to_string(),
            "next_arm" => g.next_arm(),
            "craft" => g.craft(f(0) as usize),
            "shift" => g.shift(f(0) as usize, f(1) as usize, f(2) as usize, f(3) as usize, f(4) as i32),
            "send_slot" => g.send_slot(f(0) as usize, f(1) as usize),
            "stow" => g.stow(),
            "tidy" => g.tidy(f(0) as usize),
            "toss" => g.toss(f(0) as usize, f(1) as usize, f(2) as i32),
            "use_slot" => g.use_slot(f(0) as usize, f(1) as usize),
            "shut_chest" => g.shut_chest(),
            "pack" => return json!(g.pack()).to_string(),
            "book" => return json!(g.book()).to_string(),
            "lan_host" => {
                a.find = None;
                a.lan = None;
                return match Lan::host(t(0)) { Ok(l) => { g.host(t(0)); let r = json!({ "addr": l.addr }); a.lan = Some(l); r } Err(e) => json!({ "err": e.to_string() }) }.to_string();
            }
            "lan_join" => { a.find = None; a.lan = Some(Lan::join(t(0))); g.join(t(1), t(2), v.get(3).and_then(Value::as_u64).unwrap_or(1) as u32); a.stale = true; }
            "lan_find" => a.find = b(0).then(Finder::new),
            "lan_list" => return json!(a.find.as_ref().map_or(vec![], Finder::list)).to_string(),
            "lan_state" => return json!(a.lan.as_ref().map_or("lost", Lan::state)).to_string(),
            "leave" => { a.lan = None; g.leave(); a.stale = true; }
            "introduce" => g.introduce(t(0)),
            "say" => g.say(t(0)),
            "eat" => g.eat(),
            "drink" => g.drink(),
            "hud" => return json!(g.hud()).to_string(),
            "relief" => return json!(g.relief()).to_string(),
            "costs" => return json!(g.costs()).to_string(),
            "save" => return json!(g.save()).to_string(),
            "load" => { a.alive = None; a.stale = true; return json!(g.load(v.first().and_then(Value::as_str).unwrap_or(""))).to_string(); }
            "me_default" => return json!(g.me_default()).to_string(),
            _ => {}
        }
        String::new()
    }
}
pub fn set_quality(q: i32) { prepare(); with(|a| { a.quality = q.clamp(0, 2); a.scale = 0.0; }) }

/// Starts building the models, once.
pub fn prepare() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(|| { let _ = MODELS.set(mesh::models()); }); });
}
/// A new GL context: everything on the graphics card has to be made again, in a coming frame.
pub fn surface_created(gl: glow::Context) {
    prepare();
    with(|a| { a.game.set_renderer(None); a.fresh = Some(gl); a.shown = 0; });
}
/// Uploads everything once the models are ready. Until then the screen is a plain colour under the menu.
fn start() {
    let Some((gl, q)) = with(|a| {
        let gl = a.fresh.take()?;
        unsafe { gl.clear_color(0.047, 0.165, 0.188, 1.0); gl.clear(glow::COLOR_BUFFER_BIT); }
        a.shown += 1;
        // A few plain frames first, so the menu is on screen before the shaders compile.
        if MODELS.get().is_none() || a.shown < 4 { a.fresh = Some(gl); return None; }
        Some((gl, a.quality))
    }) else { return };
    let Some(models) = MODELS.get() else { return };
    let r = Renderer::new(gl, q, models);
    with(|a| {
        match r { Ok(r) => { a.err.clear(); a.game.set_renderer(Some(r)); if a.view.0 > 16 { a.fit(); } } Err(e) => a.err = e }
        dress(a.params.clone(), a.detail);
    });
}
pub fn surface_changed(w: i32, h: i32, density: f32) { with(|a| { a.view = (w.max(16), h.max(16)); a.density = density.max(0.5); a.scale = a.scale.min(a.top()); a.fit(); }) }

pub fn frame() {
    start();
    with(|a| {
        a.drain();
        let now = Instant::now();
        if let Some(l) = &a.lan {
            for n in l.news() { match n { News::Said(p, m) => a.game.net_in(&p, &m), News::Gone(p) => a.game.net_gone(&p) } }
            let since = now.duration_since(a.sent).as_secs_f32();
            if since >= 0.09 { l.send(&a.game.net_out(since)); a.sent = now; }
        }
        let dt = now.duration_since(a.last).as_secs_f32();
        a.last = now;
        if a.game.renderer().is_none() || !a.err.is_empty() { return; }
        if std::mem::take(&mut a.stale) { if let Some(r) = a.game.renderer() { r.forget(); } }
        if let Some(m) = a.body.take() { if let Some(r) = a.game.renderer() { r.set_human(0, &m); } }
        if a.alive.is_some_and(|t| now.duration_since(t) < Duration::from_millis(1500)) {
            // A press shorter than a frame still counts once.
            let (r, t) = (&a.raw, &a.tap);
            a.game.input(r.mx, r.mz, r.jump || t.jump, r.action || t.action, r.interact || t.interact, r.sprint);
            a.game.step(dt.min(0.2));
            if a.game.stepped() { a.tap = Input::default(); }
        }
        a.game.draw();
        // Trade resolution for frame rate when the phone struggles.
        if dt < 0.3 { a.times.push(dt); }
        if a.times.len() >= 45 {
            a.times.sort_by(f32::total_cmp);
            let m = a.times[22];
            a.times.clear();
            let (top, s) = (a.top(), if a.scale > 0.0 { a.scale } else { a.top() });
            if m > 0.025 && s > top * 0.45 { a.scale = (s * 0.85).max(top * 0.45); a.hold = 20; a.fit(); }
            else if m < 0.0175 && s < top { a.hold -= 1; if a.hold < 0 { a.scale = (s * 1.08).min(top); a.hold = 12; a.fit(); } }
        }
    })
}

#[cfg(target_os = "android")]
mod jni_side {
    use jni::{objects::{JClass, JString}, sys::{jfloat, jint, jstring}, JNIEnv};
    use std::ffi::{c_char, c_void, CString};
    #[link(name = "EGL")]
    extern "C" { fn eglGetProcAddress(name: *const c_char) -> *const c_void; }

    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_call<'a>(mut env: JNIEnv<'a>, _: JClass<'a>, name: JString<'a>, args: JString<'a>) -> jstring {
        let n: String = env.get_string(&name).map(Into::into).unwrap_or_default();
        let a: String = env.get_string(&args).map(Into::into).unwrap_or_default();
        env.new_string(super::call(&n, &a)).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
    }
    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_send<'a>(mut env: JNIEnv<'a>, _: JClass<'a>, batch: JString<'a>) {
        if let Ok(s) = env.get_string(&batch) { super::send(&String::from(s)) }
    }
    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_quality(_: JNIEnv, _: JClass, q: jint) { super::set_quality(q) }
    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_created(_: JNIEnv, _: JClass) {
        let gl = unsafe { glow::Context::from_loader_function(|s| { let c = CString::new(s).unwrap_or_default(); eglGetProcAddress(c.as_ptr()) }) };
        super::surface_created(gl)
    }
    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_changed(_: JNIEnv, _: JClass, w: jint, h: jint, density: jfloat) { super::surface_changed(w, h, density) }
    #[no_mangle]
    pub extern "system" fn Java_app_tidelantern_Native_frame(_: JNIEnv, _: JClass) { super::frame() }
}
