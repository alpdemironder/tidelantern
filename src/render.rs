//! WebGL2 renderer.
use crate::mesh::{self, Id, LAYERS, STRIDE};
use crate::scene::*;
use crate::world::*;
use glam::*;
/// Cells along a side of one square of the land mesh. Every island is a whole number of them across.
const PART: usize = 40;
use glow::HasContext;
use std::collections::HashMap;

type Gl = glow::Context;
struct Prog { p: glow::Program, loc: HashMap<String, glow::UniformLocation> }
struct Mesh { vao: glow::VertexArray, inst: glow::Buffer, n: i32, extra: i32 }
struct Target { fbo: glow::Framebuffer, tex: glow::Texture, depth: Option<glow::Renderbuffer>, w: i32, h: i32 }

pub struct Renderer {
    /// Pixels of the screen itself when it differs from the size drawn at.
    pub screen: Option<(i32, i32)>,
    gl: Gl,
    progs: HashMap<&'static str, Prog>,
    meshes: Vec<Mesh>,
    pad: (glow::VertexArray, i32),
    water: (glow::VertexArray, i32),
    empty: glow::VertexArray,
    alb: glow::Texture,
    nrm: glow::Texture,
    shore: glow::Texture,
    shore_rev: u32,
    shadow: [(glow::Framebuffer, glow::Texture, i32); 2],
    hgt: glow::Texture,
    land: Option<(u32, glow::VertexArray, [glow::Buffer; 2], i32)>,
    land_v: Vec<f32>,
    /// Squares of the land mesh: first index, middle, radius around it, highest point.
    land_parts: Vec<(i32, Vec3, f32, f32)>,
    land_cut: u32,
    /// The height picture as it was last sent, and the ground where somebody dug, block by block.
    land_px: Vec<f32>,
    ground: std::collections::BTreeMap<(i16, i16), Ground>,
    /// Daylight round the camera: for which island, digging and corner it was made.
    cave: glow::Texture,
    cave_for: (u32, u32, IVec3),
    cave_on: bool,
    cave_px: Vec<u8>,
    /// How much of the sky gets to the camera, 0 to 1, and the same as eyes get used to it.
    pub open: f32,
    pub used: f32,
    humans: [Option<(glow::VertexArray, [glow::Buffer; 2], i32)>; 5],
    t: HashMap<&'static str, Target>,
    size: (i32, i32),
    pub quality: i32, // 0 low, 1 medium, 2 high
    pub drawn: usize,
}
fn words(v: &[u32]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) } }
struct Ground { vao: glow::VertexArray, buf: [glow::Buffer; 2], n: i32, version: u32, open: bool, mid: Vec3 }
/// Which picture the ground is drawn for.
#[derive(Clone, Copy, PartialEq)]
enum Pass { Shadow, Mirror, Main }
fn bytes(v: &[f32]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) } }

impl Renderer {
    fn compile(gl: &Gl, name: &str, vs: &str, fs: &str) -> Result<Prog, String> {
        unsafe {
            let p = gl.create_program()?;
            for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, src);
                gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) { return Err(format!("{name}: {}", gl.get_shader_info_log(s))); }
                gl.attach_shader(p, s);
            }
            gl.link_program(p);
            if !gl.get_program_link_status(p) { return Err(format!("{name}: {}", gl.get_program_info_log(p))); }
            let mut loc = HashMap::new();
            for i in 0..gl.get_active_uniforms(p) {
                if let Some(u) = gl.get_active_uniform(p, i) {
                    if let Some(l) = gl.get_uniform_location(p, &u.name) { loc.insert(u.name.trim_end_matches("[0]").to_string(), l); }
                }
            }
            Ok(Prog { p, loc })
        }
    }
    pub fn new(gl: Gl, quality: i32, models: &[mesh::Mb]) -> Result<Self, String> {
        unsafe {
            const C: &str = include_str!("shaders/common.glsl");
            const L: &str = include_str!("shaders/lit.glsl");
            const I: &str = include_str!("shaders/isle.glsl");
            let full = format!("{C}{}", include_str!("shaders/full.vert"));
            let mv = format!("{C}{}", include_str!("shaders/mesh.vert").replace("//BEASTS", include_str!("shaders/beasts.glsl")));
            let mf = format!("{C}{L}{}", include_str!("shaders/mesh.frag"));
            let mut progs = HashMap::new();
            let mut add = |n: &'static str, v: &str, f: String| -> Result<(), String> { progs.insert(n, Self::compile(&gl, n, v, &f)?); Ok(()) };
            add("mesh", &mv, mf.clone())?;
            add("depth", &mv, format!("{C}{}", include_str!("shaders/depth.frag")))?;
            add("pads", &format!("{C}{I}{}", include_str!("shaders/pads.vert")), mf)?;
            add("motes", &format!("{C}{}", include_str!("shaders/motes.vert")), format!("{C}{}", include_str!("shaders/motes.frag")))?;
            add("sky", &full, format!("{C}{}", include_str!("shaders/sky.frag")))?;
            add("water", &format!("{C}{}", include_str!("shaders/water.vert")), format!("{C}{L}{I}{}", include_str!("shaders/water.frag")))?;
            add("vol", &full, format!("{C}{L}{}", include_str!("shaders/vol.frag")))?;
            let tv = format!("{C}{I}{}", include_str!("shaders/terrain.vert"));
            add("land", &tv, format!("{C}{L}{I}{}", include_str!("shaders/terrain.frag")))?;
            let hv = format!("{C}{}", include_str!("shaders/human.vert"));
            add("human", &hv, format!("{C}{L}{}", include_str!("shaders/human.frag")))?;
            add("humandepth", &hv, format!("{C}{}", include_str!("shaders/depth.frag")))?;
            add("landdepth", &tv, format!("{C}{}", include_str!("shaders/depth.frag")))?;
            add("grass", &format!("{C}{I}{}", include_str!("shaders/grass.vert")), format!("{C}{L}{}", include_str!("shaders/grass.frag")))?;
            add("fall", &format!("{C}{}", include_str!("shaders/fall.vert")), format!("{C}{}", include_str!("shaders/fall.frag")))?;
            add("rain", &format!("{C}{}", include_str!("shaders/rain.vert")), format!("{C}{}", include_str!("shaders/rain.frag")))?;
            add("ao", &full, format!("{C}{}", include_str!("shaders/ao.frag")))?;
            add("blur", &full, format!("{C}{}", include_str!("shaders/blur.frag")))?;
            add("grade", &full, format!("{C}{}", include_str!("shaders/grade.frag")))?;
            add("fxaa", &full, format!("{C}{}", include_str!("shaders/fxaa.frag")))?;
            add("texgen", &full, format!("{C}{}", include_str!("shaders/texgen.frag")))?;

            let vao = |m: &mesh::Mb| -> Result<glow::VertexArray, String> {
                let v = gl.create_vertex_array()?;
                gl.bind_vertex_array(Some(v));
                let vb = gl.create_buffer()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&m.v), glow::STATIC_DRAW);
                let ib = gl.create_buffer()?;
                gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
                let raw = std::slice::from_raw_parts(m.i.as_ptr() as *const u8, m.i.len() * 4);
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, raw, glow::STATIC_DRAW);
                let mut off = 0;
                for (k, n) in [3, 3, 2, 3, 3].iter().enumerate() {
                    gl.enable_vertex_attrib_array(k as u32);
                    gl.vertex_attrib_pointer_f32(k as u32, *n, glow::FLOAT, false, STRIDE as i32 * 4, off);
                    off += n * 4;
                }
                Ok(v)
            };
            let mut meshes = vec![];
            for m in models {
                let v = vao(m)?;
                let inst = gl.create_buffer()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(inst));
                for k in 0..5 {
                    let a = 5 + k as u32;
                    gl.enable_vertex_attrib_array(a);
                    gl.vertex_attrib_pointer_f32(a, 4, glow::FLOAT, false, INST as i32 * 4, k * 16);
                    gl.vertex_attrib_divisor(a, 1);
                }
                meshes.push(Mesh { vao: v, inst, n: (m.i.len() - m.extra.len()) as i32, extra: m.extra.len() as i32 });
            }
            let pm = mesh::build(Id::Pad);
            let pad = (vao(&pm)?, pm.i.len() as i32);
            // Radial water grid, fine near the camera.
            let mut wm = mesh::Mb::new();
            let (rings, seg) = (if quality == 0 { 70 } else { 110 }, if quality == 0 { 80 } else { 128 });
            for r in 0..=rings {
                let f = r as f32 / rings as f32;
                let rad = 0.3 * r as f32 * 0.5 + f.powi(5) * 700.0;
                for s in 0..seg {
                    let a = s as f32 / seg as f32 * std::f32::consts::TAU;
                    wm.v.extend([a.cos() * rad, 0.0, a.sin() * rad]);
                    wm.v.extend([0.0; STRIDE - 3]);
                }
            }
            for r in 0..rings { for s in 0..seg {
                let (a, b) = (r * seg + s, r * seg + (s + 1) % seg);
                wm.i.extend([a, a + seg, b + seg, a, b + seg, b].map(|x| x as u32));
            }}
            let water = (vao(&wm)?, wm.i.len() as i32);
            let empty = gl.create_vertex_array()?;

            // Shadow map with hardware comparison.
            let cascade = |sz: i32| -> Result<(glow::Framebuffer, glow::Texture, i32), String> {
            let stex = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(stex));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::DEPTH_COMPONENT24 as i32, sz, sz, 0, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, glow::PixelUnpackData::Slice(None));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE), (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE), (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            let sf = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(sf));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(stex), 0);
            Ok((sf, stex, sz))
            };
            let shadow = [cascade([1024, 1536, 2048][quality as usize])?, cascade([768, 1024, 2048][quality as usize])?];

            let shore = gl.create_texture()?;
            // Daylight under the ground. (`tex_image_3d` mixes up its numbers on the web, so this one is stored first and filled later.)
            let cave = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + 10);
            gl.bind_texture(glow::TEXTURE_3D, Some(cave));
            gl.tex_storage_3d(glow::TEXTURE_3D, 1, glow::RG8, crate::island::dig::LIT[0] as i32, crate::island::dig::LIT[2] as i32, crate::island::dig::LIT[1] as i32);
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_R, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_3D, k, v as i32); }
            gl.active_texture(glow::TEXTURE0);
            let mut r = Renderer { progs, meshes, pad, water, empty, alb: gl.create_texture()?, nrm: gl.create_texture()?, shore, shore_rev: 0, shadow, hgt: gl.create_texture()?, screen: None, land: None, land_v: vec![], land_parts: vec![], land_cut: 0, land_px: vec![], ground: Default::default(), cave, cave_for: (0, 0, IVec3::ZERO), cave_on: false, cave_px: vec![], open: 1.0, used: 1.0, humans: Default::default(), t: HashMap::new(), size: (0, 0), quality, drawn: 0, gl };
            r.make_textures()?;
            Ok(r)
        }
    }
    fn f(&self, p: &str, n: &str, v: &[f32]) {
        let pr = &self.progs[p];
        let Some(l) = pr.loc.get(n) else { return };
        unsafe {
            match v.len() {
                1 => self.gl.uniform_1_f32(Some(l), v[0]),
                2 => self.gl.uniform_2_f32(Some(l), v[0], v[1]),
                3 => self.gl.uniform_3_f32(Some(l), v[0], v[1], v[2]),
                4 => self.gl.uniform_4_f32(Some(l), v[0], v[1], v[2], v[3]),
                16 => self.gl.uniform_matrix_4_f32_slice(Some(l), false, v),
                _ => {}
            }
        }
    }
    fn iu(&self, p: &str, n: &str, v: i32) { if let Some(l) = self.progs[p].loc.get(n) { unsafe { self.gl.uniform_1_i32(Some(l), v) } } }
    fn tex(&self, p: &str, n: &str, unit: u32, kind: u32, t: glow::Texture) {
        if !self.progs[p].loc.contains_key(n) { return; }
        unsafe { self.gl.active_texture(glow::TEXTURE0 + unit); self.gl.bind_texture(kind, Some(t)); }
        self.iu(p, n, unit as i32);
    }
    fn full(&self) { unsafe { self.gl.bind_vertex_array(Some(self.empty)); self.gl.draw_arrays(glow::TRIANGLES, 0, 3); } }

    fn make_textures(&mut self) -> Result<(), String> {
        let gl = &self.gl;
        let sz = if self.quality == 0 { 512 } else { 1024 };
        unsafe {
            let aniso = gl.supported_extensions().contains("EXT_texture_filter_anisotropic");
            let levels = (sz as f32).log2() as i32 + 1;
            for t in [self.alb, self.nrm] {
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
                gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, levels, glow::RGBA8, sz, sz, LAYERS);
                gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                if aniso { gl.tex_parameter_f32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAX_ANISOTROPY_EXT, 4.0); }
            }
            let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.viewport(0, 0, sz, sz);
            gl.disable(glow::DEPTH_TEST);
            gl.use_program(Some(self.progs["texgen"].p));
            for l in 0..LAYERS {
                gl.framebuffer_texture_layer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, Some(self.alb), 0, l);
                gl.framebuffer_texture_layer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT1, Some(self.nrm), 0, l);
                gl.draw_buffers(&[glow::COLOR_ATTACHMENT0, glow::COLOR_ATTACHMENT1]);
                self.iu("texgen", "uMat", l);
                self.full();
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.delete_framebuffer(fb);
            for t in [self.alb, self.nrm] { gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t)); gl.generate_mipmap(glow::TEXTURE_2D_ARRAY); }
        }
        Ok(())
    }
    fn target(&self, w: i32, h: i32, hdr: bool, depth: bool) -> Result<Target, String> {
        let gl = &self.gl;
        let (w, h) = (w.max(1), h.max(1));
        unsafe {
            let tex = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            let (i, t) = if hdr { (glow::RGBA16F, glow::HALF_FLOAT) } else { (glow::RGBA8, glow::UNSIGNED_BYTE) };
            gl.tex_image_2d(glow::TEXTURE_2D, 0, i as i32, w, h, 0, glow::RGBA, t, glow::PixelUnpackData::Slice(None));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            let depth = if depth {
                let r = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, w, h);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(r));
                Some(r)
            } else { None };
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE { return Err("This device cannot draw to HDR textures".into()); }
            Ok(Target { fbo, tex, depth, w, h })
        }
    }
    pub fn resize(&mut self, w: i32, h: i32) -> Result<(), String> {
        if (w, h) == self.size { return Ok(()); }
        self.size = (w, h);
        for (_, t) in self.t.drain() { unsafe { self.gl.delete_framebuffer(t.fbo); self.gl.delete_texture(t.tex); if let Some(d) = t.depth { self.gl.delete_renderbuffer(d); } } }
        let rd = if self.quality == 2 { 1 } else { 2 };
        for (n, d, hdr, dep) in [("hdr", 1, true, true), ("refl", rd, true, true), ("vol", 2, true, false), ("ao", 2, false, false), ("a0", 4, true, false), ("a1", 4, true, false), ("b0", 12, true, false), ("b1", 12, true, false), ("ldr", 1, false, false)] {
            let t = self.target(w / d, h / d, hdr, dep)?;
            self.t.insert(n, t);
        }
        Ok(())
    }
    /// Drops what was cached from the last world.
    pub fn forget(&mut self) {
        self.shore_rev = u32::MAX;
        if let Some((_, v, b, _)) = self.land.take() { unsafe { self.gl.delete_vertex_array(v); for x in b { self.gl.delete_buffer(x); } } }
    }
    fn bind(&self, n: &str) { let t = &self.t[n]; unsafe { self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.fbo)); self.gl.viewport(0, 0, t.w, t.h); } }

    /// Distance-to-raft texture. Foam and the glowpad field both read it.
    fn update_shore(&mut self, w: &World) {
        if self.shore_rev == w.rev { return; }
        self.shore_rev = w.rev;
        const N: usize = 96;
        let cs: Vec<Vec2> = w.tiles.keys().filter(|k| k.2 == 0).map(|k| center(k.0, k.1)).collect();
        let mut px = vec![255u8; N * N];
        for y in 0..N { for x in 0..N {
            let p = (vec2(x as f32 + 0.5, y as f32 + 0.5) / N as f32 - 0.5) * 48.0;
            let d = cs.iter().map(|c| hex_sdf(p, *c)).fold(4.0, f32::min).max(0.0);
            px[y * N + x] = (d / 4.0 * 255.0) as u8;
        }}
        let gl = &self.gl;
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.shore));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::R8 as i32, N as i32, N as i32, 0, glow::RED, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px)));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
        }
    }
    /// Uploads somebody's body: 0 is the player, the rest are friends.
    pub fn set_human(&mut self, slot: usize, m: &crate::human::Mesh) {
        let gl = &self.gl;
        unsafe {
            if let Some((v, b, _)) = self.humans[slot].take() { gl.delete_vertex_array(v); for x in b { gl.delete_buffer(x); } }
            let (Ok(vao), Ok(vb), Ok(ib)) = (gl.create_vertex_array(), gl.create_buffer(), gl.create_buffer()) else { return };
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&m.v), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, std::slice::from_raw_parts(m.i.as_ptr() as *const u8, m.i.len() * 4), glow::STATIC_DRAW);
            for (k, n, o) in [(0, 3, 0), (1, 3, 3), (2, 3, 6), (3, 2, 9), (4, 3, 11)] { gl.enable_vertex_attrib_array(k); gl.vertex_attrib_pointer_f32(k, n, glow::FLOAT, false, crate::human::FLOATS as i32 * 4, o * 4); }
            gl.bind_vertex_array(None);
            self.humans[slot] = Some((vao, [vb, ib], m.i.len() as i32));
        }
    }
    fn draw_human(&self, p: &'static str, s: &Scene) {
        for h in &s.humans { self.draw_one(p, h); }
    }
    fn draw_one(&self, p: &'static str, h: &crate::scene::Body) {
        let Some((v, _, n)) = &self.humans[h.slot.min(4)] else { return };
        self.f(p, "uModel", &h.model.to_cols_array());
        self.f(p, "uGait", &h.gait.to_array());
        if let Some(l) = self.progs[p].loc.get("uB") { let b: Vec<f32> = h.bones.iter().flat_map(|m| m.to_cols_array()).collect(); unsafe { self.gl.uniform_matrix_4_f32_slice(Some(l), false, &b); } }
        self.f(p, "uSkin", &h.skin.to_array());
        self.f(p, "uWear", &h.wear.to_array());
        unsafe { self.gl.bind_vertex_array(Some(*v)); self.gl.draw_elements(glow::TRIANGLES, *n, glow::UNSIGNED_INT, 0); }
    }
    /// Builds the terrain mesh and height texture when a new island comes up. `cam` is where the eyes are.
    fn update_land(&mut self, w: &World, cam: Vec3) {
        use crate::island::CELL;
        let id = w.isle.as_ref().map(|i| i.id);
        if self.land.as_ref().map(|l| l.0) != id {
            let gl = &self.gl;
            if let Some((_, v, b, _)) = self.land.take() { unsafe { gl.delete_vertex_array(v); for x in b { gl.delete_buffer(x); } } }
            for (_, g) in std::mem::take(&mut self.ground) { unsafe { gl.delete_vertex_array(g.vao); for x in g.buf { gl.delete_buffer(x); } } }
            let Some(isle) = &w.isle else { return };
            let (nn, half) = (isle.n, isle.half);
            let mut v = Vec::with_capacity(nn * nn * 6);
            let mut ix: Vec<u32> = Vec::with_capacity(nn * nn * 6);
            for y in 0..nn { for x in 0..nn {
                let p = vec2(x as f32, y as f32) * CELL - half;
                let n = isle.lie(p.clamp(Vec2::splat(1.5 - half), Vec2::splat(half - 1.5)));
                v.extend([p.x, isle.old_ground()[y * nn + x], p.y, n.x, n.y, n.z]);
            }}
            // Square by square, so that what is out of view need not be drawn.
            self.land_parts.clear();
            let across = (nn - 1) / PART;
            for part in 0..across * across {
                let (px, py) = (part % across * PART, part / across * PART);
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for y in py..=py + PART { for x in px..=px + PART { let h = isle.old_ground()[y * nn + x]; lo = lo.min(h); hi = hi.max(h); } }
                let side = PART as f32 * CELL;
                let mid = vec3((px as f32 + PART as f32 * 0.5) * CELL - half, (lo + hi) * 0.5, (py as f32 + PART as f32 * 0.5) * CELL - half);
                self.land_parts.push((ix.len() as i32, mid, vec3(side, hi - lo, side).length() * 0.5 + 1.0, hi));
                for y in py..py + PART { for x in px..px + PART { let a = (y * nn + x) as u32; let n = nn as u32; ix.extend([a, a + n, a + n + 1, a, a + n + 1, a + 1]); } }
            }
            unsafe {
                let (Ok(vao), Ok(vb), Ok(ib)) = (gl.create_vertex_array(), gl.create_buffer(), gl.create_buffer()) else { return };
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&v), glow::STATIC_DRAW);
                gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, words(&ix), glow::STATIC_DRAW);
                for k in 0..2 { gl.enable_vertex_attrib_array(k); gl.vertex_attrib_pointer_f32(k, 3, glow::FLOAT, false, 24, k as i32 * 12); }
                gl.bind_vertex_array(None);
                self.land = Some((isle.id, vao, [vb, ib], ix.len() as i32));
            }
            self.land_v = v;
            self.land_cut = isle.cut;
            self.land_px.clear();
            self.send_heights(isle);
        }
        let Some(isle) = &w.isle else { return };
        if isle.cut != self.land_cut { self.dig(isle); }
        self.update_ground(isle, cam - (isle.at - w.place).extend(0.0).xzy());
    }
    /// Heights for the shaders: 1 more in the second channel where nothing grows, 2 more where digging went into dry land.
    fn send_heights(&mut self, isle: &crate::island::Island) {
        use crate::island::CELL;
        let nn = isle.n;
        let mut px: Vec<f32> = isle.h.iter().zip(isle.old_ground()).flat_map(|(h, old)| [*h, if *h < *old - 0.05 { 1.0 } else { 0.0 }]).collect();
        for b in &isle.dug.bites {
            let (c, r) = (b.at(), b.radius() + 1.0);
            let g = |v: f32| (((v + isle.half) / CELL).max(0.0) as usize).min(nn - 1);
            for y in g(c.z - r)..=g(c.z + r) { for x in g(c.x - r)..=g(c.x + r) {
                let k = (y * nn + x) * 2 + 1;
                if px[k] < 1.5 && isle.old_ground()[y * nn + x] > 0.25 && (vec2(x as f32, y as f32) * CELL - isle.half).distance(c.xz()) < r { px[k] += 2.0; }
            }}
        }
        for h in &isle.houses {
            let (c, r) = (h.at.xz(), h.reach + 0.5);
            let g = |v: f32| (((v + isle.half) / CELL).max(0.0) as usize).min(nn - 1);
            for y in g(c.y - r)..=g(c.y + r) { for x in g(c.x - r)..=g(c.x + r) { let k = (y * nn + x) * 2 + 1; if px[k] % 2.0 < 0.5 && isle.housed(vec2(x as f32, y as f32) * CELL - isle.half) { px[k] += 1.0; } }}
        }
        for (c, _) in &isle.decks {
            let g = ((*c + isle.half) / CELL).round();
            for dy in -2..=2i32 { for dx in -2..=2i32 {
                let (x, y) = (g.x as i32 + dx, g.y as i32 + dy);
                if x < 0 || y < 0 || x >= nn as i32 || y >= nn as i32 || hex_sdf(vec2(x as f32, y as f32) * CELL - isle.half, *c) > 0.22 { continue; }
                let k = (y as usize * nn + x as usize) * 2 + 1;
                if px[k] % 2.0 < 0.5 { px[k] += 1.0; }
            }}
        }
        let gl = &self.gl;
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.hgt));
            if self.land_px.len() == px.len() {
                // Only the part that changed.
                let (mut a, mut b) = ((nn, nn), (0, 0));
                for i in 0..nn * nn { if px[i * 2] != self.land_px[i * 2] || px[i * 2 + 1] != self.land_px[i * 2 + 1] { let (x, y) = (i % nn, i / nn); a = (a.0.min(x), a.1.min(y)); b = (b.0.max(x + 1), b.1.max(y + 1)); } }
                if b.0 > a.0 {
                    let part: Vec<f32> = (a.1..b.1).flat_map(|y| px[(y * nn + a.0) * 2..(y * nn + b.0) * 2].iter().copied()).collect();
                    gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, a.0 as i32, a.1 as i32, (b.0 - a.0) as i32, (b.1 - a.1) as i32, glow::RG, glow::FLOAT, glow::PixelUnpackData::Slice(Some(bytes(&part))));
                }
            } else {
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RG32F as i32, nn as i32, nn as i32, 0, glow::RG, glow::FLOAT, glow::PixelUnpackData::Slice(Some(bytes(&px))));
                for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
            }
        }
        self.land_px = px;
    }
    /// Somebody built or dug on the island: only the points that moved, and their neighbours, are worked out again.
    fn dig(&mut self, isle: &crate::island::Island) {
        use crate::island::CELL;
        let nn = isle.n;
        let old = isle.old_ground();
        let moved: Vec<usize> = (0..nn * nn).filter(|i| self.land_v[i * 6 + 1] != old[*i]).collect();
        for i in &moved {
            let (x, y) = (i % nn, i / nn);
            for (a, b) in [(x, y), (x.saturating_sub(1), y), (x + 1, y), (x, y.saturating_sub(1)), (x, y + 1)] {
                if a >= nn || b >= nn { continue; }
                let k = b * nn + a;
                let n = isle.lie((vec2(a as f32, b as f32) * CELL - isle.half).clamp(Vec2::splat(1.5 - isle.half), Vec2::splat(isle.half - 1.5)));
                self.land_v[k * 6 + 1] = old[k];
                self.land_v[k * 6 + 3..k * 6 + 6].copy_from_slice(&n.to_array());
            }
        }
        if let (false, Some((_, _, b, _))) = (moved.is_empty(), &self.land) { unsafe { self.gl.bind_vertex_array(None); self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(b[0])); self.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&self.land_v), glow::STATIC_DRAW); } }
        self.land_cut = isle.cut;
        self.send_heights(isle);
    }
    /// Meshes blocks of dug ground that changed, close ones at once and the rest a few at a time, and the daylight in them.
    fn update_ground(&mut self, isle: &crate::island::Island, cam: Vec3) {
        use crate::island::dig::*;
        let mid = |b: &(i16, i16)| (vec2(b.0 as f32, b.1 as f32) + 0.5) * BLOCK - isle.half;
        let mut late: Vec<(f32, (i16, i16), u32)> = isle.dug.blocks.iter().filter(|(b, v)| self.ground.get(b).is_none_or(|g| g.version != **v)).map(|(b, v)| (mid(b).distance(cam.xz()), *b, *v)).collect();
        late.sort_by(|a, b| a.0.total_cmp(&b.0));
        let gl = &self.gl;
        for (k, (d, b, version)) in late.into_iter().enumerate() {
            if k >= 6 || k >= 2 && d > 11.0 { break; }
            let s = isle.shell(b);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for p in s.v.chunks(SHELL) { lo = lo.min(p[1]); hi = hi.max(p[1]); }
            let holes: Vec<(usize, usize)> = (0..ACROSS * ACROSS).map(|i| (b.0.max(0) as usize * ACROSS + i % ACROSS, b.1.max(0) as usize * ACROSS + i / ACROSS)).filter(|c| isle.holed(c.0, c.1)).collect();
            unsafe {
                let g = match self.ground.get_mut(&b) {
                    Some(g) => g,
                    None => {
                        let (Ok(vao), Ok(vb), Ok(ib)) = (gl.create_vertex_array(), gl.create_buffer(), gl.create_buffer()) else { return };
                        gl.bind_vertex_array(Some(vao));
                        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
                        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
                        for (k, n, at) in [(0, 3, 0), (1, 3, 12), (2, 2, 24)] { gl.enable_vertex_attrib_array(k); gl.vertex_attrib_pointer_f32(k, n, glow::FLOAT, false, SHELL as i32 * 4, at); }
                        self.ground.entry(b).or_insert(Ground { vao, buf: [vb, ib], n: 0, version: 0, open: false, mid: Vec3::ZERO })
                    }
                };
                gl.bind_vertex_array(Some(g.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(g.buf[0]));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&s.v), glow::DYNAMIC_DRAW);
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, words(&s.i), glow::DYNAMIC_DRAW);
                gl.bind_vertex_array(None);
                (g.n, g.version, g.open, g.mid) = (s.i.len() as i32, version, !holes.is_empty(), mid(&b).extend((lo + hi) * 0.5).xzy());
                // The block has the ground in these cells now.
                if let Some((_, v, buf, _)) = &self.land {
                    gl.bind_vertex_array(Some(*v));
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buf[1]));
                    for (x, y) in holes { gl.buffer_sub_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, ({ let across = (isle.n - 1) / PART; (y / PART * across + x / PART) * PART * PART + y % PART * PART + x % PART } * 24) as i32, &[0u8; 24]); }
                    gl.bind_vertex_array(None);
                }
            }
        }
        // Daylight, in a box that follows the eyes in steps.
        let half = vec3(LIT[0] as f32, LIT[1] as f32, LIT[2] as f32) * 0.5;
        let corner = (((cam + 2.0) / 4.0).floor() * 4.0 - half).as_ivec3();
        if self.cave_for != (isle.id, isle.cut, corner) {
            self.cave_for = (isle.id, isle.cut, corner);
            let px = isle.daylight(corner);
            self.cave_on = px.is_some();
            if let Some(px) = px {
                unsafe {
                    gl.active_texture(glow::TEXTURE0 + 10);
                    gl.bind_texture(glow::TEXTURE_3D, Some(self.cave));
                    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
                    gl.tex_sub_image_3d(glow::TEXTURE_3D, 0, 0, 0, 0, LIT[0] as i32, LIT[2] as i32, LIT[1] as i32, glow::RG, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px)));
                }
                self.cave_px = px;
            }
        }
        self.open = 1.0;
        if self.cave_on { let c = (cam - corner.as_vec3()).floor().clamp(Vec3::ZERO, half * 2.0 - 1.0); self.open = self.cave_px[((c.y as usize * LIT[2] + c.z as usize) * LIT[0] + c.x as usize) * 2] as f32 / 255.0; }
    }
    fn draw_land(&self, w: &World, s: &Scene, pass: Pass) {
        let Some((_, v, ..)) = &self.land else { return };
        unsafe {
            self.gl.vertex_attrib_2_f32(2, 0.0, 0.0);
            self.gl.bind_vertex_array(Some(*v));
            let at = w.isle.as_ref().map_or(Vec3::ZERO, |i| (i.at - w.place).extend(0.0).xzy());
            let back = s.view.inverse();
            let (fwd, right) = (-back.z_axis.truncate(), back.x_axis.truncate());
            // Edges of the picture, a little widened: the sides of the view hold however far one looks up or down.
            let (sin, cos) = ((s.fov * 0.5).tan() * (self.size.0 as f32 / self.size.1 as f32) * 1.04).atan().sin_cos();
            // Neighbouring squares go out in one call.
            let mut run: Option<(i32, i32)> = None;
            let send = |r: Option<(i32, i32)>| if let Some((a, n)) = r { self.gl.draw_elements(glow::TRIANGLES, n, glow::UNSIGNED_INT, a * 4); };
            for (first, mid, r, hi) in &self.land_parts {
                let to = *mid + at - s.cam;
                let far = !s.under && s.cam.y > 0.5 && *hi < -9.0;
                // The mirror looks up from below the sea, but the same way round.
                let out = pass == Pass::Shadow && to.xz().length() > 150.0 + r
                    || pass != Pass::Shadow && (to.dot(fwd) < -r - if pass == Pass::Mirror { 2.0 * s.cam.y.abs() } else { 0.0 } || pass == Pass::Main && to.dot(right).abs() * cos - to.dot(fwd) * sin > *r)
                    || pass == Pass::Mirror && *hi < 0.0;
                if far || out { continue; }
                let n = (PART * PART * 6) as i32;
                run = match run { Some((a, m)) if a + m == *first => Some((a, m + n)), old => { send(old); Some((*first, n)) } };
            }
            send(run);
            for g in self.ground.values() {
                let to = g.mid + at - s.cam;
                let d = to.xz().length();
                // Galleries can only be seen from close by, and never by the sun.
                if g.n == 0 || !g.open && (pass != Pass::Main || d > 38.0) || pass == Pass::Main && to.dot(fwd) < -7.0 || pass != Pass::Main && d > 70.0 { continue; }
                self.gl.bind_vertex_array(Some(g.vao));
                self.gl.draw_elements(glow::TRIANGLES, g.n, glow::UNSIGNED_INT, 0);
            }
        }
    }
    fn isle_uniform(&self, p: &'static str, w: &World) {
        let v = w.isle.as_ref().map_or([0.0; 4], |i| [i.at.x - w.place.x, i.at.y - w.place.y, i.half, i.biome as i32 as f32]);
        self.f(p, "uIsle", &v);
        self.tex(p, "uHgt", 8, glow::TEXTURE_2D, self.hgt);
        let c = self.cave_for.2.as_vec3();
        self.f(p, "uCaveAt", &[c.x + v[0], c.y, c.z + v[1], (self.cave_on && w.isle.is_some()) as i32 as f32]);
        self.tex(p, "uCave", 10, glow::TEXTURE_3D, self.cave);
    }
    fn upload(&self, b: &Batch) {
        for (m, v) in self.meshes.iter().zip(&b.0) {
            if v.is_empty() { continue; }
            unsafe { self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.inst)); self.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::DYNAMIC_DRAW); }
        }
    }
    /// `close` adds the fine detail to the instances near the player. `deep` includes what lives below the surface, `local` leaves out what is further than 38 m.
    fn draw(&self, b: &Batch, close: bool, deep: bool, local: bool) {
        for ((((m, v), near), id), mid) in self.meshes.iter().zip(&b.0).zip(&b.1).zip(mesh::ALL).zip(&b.3) {
            let count = if local { *mid } else { (v.len() / INST) as i32 };
            if count == 0 || !deep && matches!(id, Id::Fish | Id::KelpTree | Id::Clam | Id::AirVent | Id::Bubble | Id::Wreck | Id::Jelly | Id::Eel | Id::Plateback | Id::CoralA | Id::CoralB | Id::Smoker | Id::Sponge | Id::SeaFan | Id::Anemone | Id::Vault | Id::DiveBell | Id::Squid | Id::Needlejaw) { continue; }
            unsafe { self.gl.bind_vertex_array(Some(m.vao)); self.gl.draw_elements_instanced(glow::TRIANGLES, m.n, glow::UNSIGNED_INT, 0, count); if close && m.extra > 0 && *near > 0 { self.gl.draw_elements_instanced(glow::TRIANGLES, m.extra, glow::UNSIGNED_INT, m.n * 4, *near); } }
        }
    }
    /// Uniforms that every pass shares.
    fn common(&self, p: &'static str, s: &Scene, w: &World, cam: Vec3, vp: Mat4, sm: [Mat4; 2]) {
        unsafe { self.gl.use_program(Some(self.progs[p].p)); }
        let l = &s.pal;
        for (n, v) in [("uSunDir", l.sun_dir), ("uSunCol", l.sun), ("uSkyTop", l.top), ("uSkyHor", l.hor), ("uGlow", l.glow), ("uCam", cam)] { self.f(p, n, &v.to_array()); }
        self.f(p, "uNight", &[l.night]);
        self.f(p, "uBias", &[if s.focus.is_some_and(|f| f.1 < 0.5) { 0.0022 } else if s.focus.is_some() { 0.007 } else { 0.03 }]);
        self.f(p, "uTime", &[w.clock]);
        self.f(p, "uDrift", &[-w.place.x, 0.0, -w.place.y]);
        let (s1, c1) = w.course.sin_cos();
        self.f(p, "uTurn", &[c1, s1]);
        self.f(p, "uPool", &w.pool.map_or([0.0; 3], |c| [c.x - w.place.x, c.y - w.place.y, 1.0]));
        self.f(p, "uStorm", &[w.storm]);
        self.f(p, "uFlash", &[w.flash * w.flash]);
        self.f(p, "uUnder", &[s.under as i32 as f32]);
        self.isle_uniform(p, w);
        self.f(p, "uVP", &vp.to_cols_array());
        self.f(p, "uShadowM", &sm[0].to_cols_array());
        self.f(p, "uShadowMB", &sm[1].to_cols_array());
        self.tex(p, "uAlb", 0, glow::TEXTURE_2D_ARRAY, self.alb);
        self.tex(p, "uNrm", 1, glow::TEXTURE_2D_ARRAY, self.nrm);
        self.tex(p, "uShadow", 2, glow::TEXTURE_2D, self.shadow[0].1);
        self.tex(p, "uShadowB", 9, glow::TEXTURE_2D, self.shadow[1].1);
        self.tex(p, "uShore", 3, glow::TEXTURE_2D, self.shore);
        if let Some(loc) = self.progs[p].loc.get("uLP") {
            let (mut a, mut c) = (vec![], vec![]);
            for x in &s.lights { a.extend(x.pos.extend(x.range).to_array()); c.extend(x.col.to_array()); }
            if !a.is_empty() { unsafe {
                self.gl.uniform_4_f32_slice(Some(loc), &a);
                if let Some(l2) = self.progs[p].loc.get("uLC") { self.gl.uniform_3_f32_slice(Some(l2), &c); }
            }}
            self.iu(p, "uLN", s.lights.len() as i32);
        }
    }
    /// Picture of the ghost batch alone on a clear background, as RGBA bytes, bottom row first. Used to make the build menu's pictures.
    pub fn icon(&mut self, w: &World, s: &Scene, eye: Vec3, at: Vec3, half: f32, n: i32) -> Result<Vec<u8>, String> {
        let t = self.target(n, n, true, true)?;
        let vp = Mat4::orthographic_rh_gl(-half, half, -half, half, 0.1, 60.0) * Mat4::look_at_rh(eye, at, Vec3::Y);
        let aside = Mat4::from_translation(vec3(9.0, 9.0, 0.0)) * Mat4::from_scale(Vec3::splat(1e-4));
        let mut px = vec![0u8; (n * n * 16) as usize];
        self.upload(&s.ghost);
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.fbo));
            gl.viewport(0, 0, n, n);
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            self.common("mesh", s, w, eye, vp, [aside; 2]);
            self.f("mesh", "uClip", &[0.0]);
            self.f("mesh", "uGhost", &[0.0]);
            self.draw(&s.ghost, true, true, false);
            gl.read_pixels(0, 0, n, n, glow::RGBA, glow::FLOAT, glow::PixelPackData::Slice(Some(&mut px)));
            gl.delete_framebuffer(t.fbo);
            gl.delete_texture(t.tex);
        }
        let tone = |x: f32| { let x = x * 0.62; ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0).powf(1.0 / 2.2) };
        Ok(px.chunks_exact(16).flat_map(|c| {
            let f = |k: usize| f32::from_le_bytes([c[k], c[k + 1], c[k + 2], c[k + 3]]);
            [(tone(f(0)) * 255.0) as u8, (tone(f(4)) * 255.0) as u8, (tone(f(8)) * 255.0) as u8, if f(12) > 0.0 { 255 } else { 0 }]
        }).collect())
    }
    pub fn frame(&mut self, w: &World, s: &Scene) {
        self.update_shore(w);
        self.update_land(w, s.cam);
        if w.isle.is_none() { self.open = 1.0; }
        self.used += (self.open - self.used) * 0.035;
        let gl = &self.gl;
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let proj = Mat4::perspective_rh_gl(s.fov, aspect, 0.06, 900.0);
        let vp = proj * s.view;
        // Two texel-snapped sun cameras: a sharp one near the player and a wide one.
        let lv = Mat4::look_to_rh(Vec3::ZERO, -s.pal.sun_dir, Vec3::Y);
        let fwd = -s.view.inverse().z_axis.truncate();
        let sun_cam = |c: Vec3, e: f32, deep: f32, res: i32| {
            let lc = lv.transform_point3(c);
            let tx = 2.0 * e / res as f32;
            let (cx, cy) = ((lc.x / tx).round() * tx, (lc.y / tx).round() * tx);
            Mat4::orthographic_rh_gl(cx - e, cx + e, cy - e, cy + e, -lc.z - deep, -lc.z + deep) * lv
        };
        let c = if s.outside { vec3(0.0, 1.0, 0.0) } else { s.cam + vec3(fwd.x, -0.1, fwd.z) * 9.0 };
        let far = s.cam + vec3(fwd.x, 0.0, fwd.z) * 34.0;
        let near = match s.focus { Some((c, e)) => sun_cam(c, e, 20.0, self.shadow[0].2), None => sun_cam(c, 16.0, 45.0, self.shadow[0].2) };
        let sm = [near, sun_cam(far, 58.0, 110.0, self.shadow[1].2)];
        self.upload(&s.main);
        unsafe {
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            // 1. Shadows. Unbind the map first: it may still sit on a sampler unit.
            for u in [2, 9] { gl.active_texture(glow::TEXTURE0 + u); gl.bind_texture(glow::TEXTURE_2D, None); }
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.6, 3.0);
            for (k, sh) in self.shadow.iter().enumerate() {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(sh.0));
                gl.viewport(0, 0, sh.2, sh.2);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                gl.use_program(Some(self.progs["depth"].p));
                self.f("depth", "uTime", &[w.clock]);
                self.f("depth", "uDrift", &[-w.place.x, 0.0, -w.place.y]);
                self.f("depth", "uVP", &sm[k].to_cols_array());
                self.draw(&s.main, false, s.under && k == 0, k == 0 && !s.outside);
                gl.use_program(Some(self.progs["humandepth"].p));
                self.f("humandepth", "uVP", &sm[k].to_cols_array());
                self.draw_human("humandepth", s);
                gl.use_program(Some(self.progs["landdepth"].p));
                self.isle_uniform("landdepth", w);
                self.f("landdepth", "uVP", &sm[k].to_cols_array());
                self.draw_land(w, s, Pass::Shadow);
            }
            gl.disable(glow::POLYGON_OFFSET_FILL);

            // 2. Planar reflection: the same scene mirrored in the water plane.
            let mirror = Mat4::from_scale(vec3(1.0, -1.0, 1.0));
            let rvp = proj * s.view * mirror;
            let rcam = vec3(s.cam.x, -s.cam.y, s.cam.z);
            self.bind("refl");
            gl.clear(glow::DEPTH_BUFFER_BIT);
            self.common("mesh", s, w, rcam, rvp, sm);
            self.f("mesh", "uClip", &[1.0]);
            self.f("mesh", "uGhost", &[0.0]);
            if !s.under {
                self.draw(&s.main, false, false, false);
                self.common("human", s, w, rcam, rvp, sm);
                self.f("human", "uClip", &[1.0]);
                self.draw_human("human", s);
                self.common("land", s, w, rcam, rvp, sm);
                self.f("land", "uClip", &[1.0]);
                self.draw_land(w, s, Pass::Mirror);
                self.sky(s, w, rcam, rvp, sm);
            }

            // 3. Main view.
            self.bind("hdr");
            gl.clear(glow::DEPTH_BUFFER_BIT);
            self.common("mesh", s, w, s.cam, vp, sm);
            self.f("mesh", "uClip", &[0.0]);
            self.draw(&s.main, true, true, false);
            if s.humans.iter().any(|h| h.seen) {
                self.common("human", s, w, s.cam, vp, sm);
                self.f("human", "uClip", &[0.0]);
                for h in s.humans.iter().filter(|h| h.seen) { self.draw_one("human", h); }
            }
            self.common("land", s, w, s.cam, vp, sm);
            self.f("land", "uClip", &[0.0]);
            self.draw_land(w, s, Pass::Main);
            if w.isle.as_ref().is_some_and(|i| (i.at - w.place).distance(s.cam.xz()) < 66.0) && !s.under {
                self.common("grass", s, w, s.cam, vp, sm);
                gl.bind_vertex_array(Some(self.empty));
                // Cell size, cells across and blades per tuft, from close to far.
                let rings: [(f32, i32, f32); 3] = match self.quality { 0 => [(0.115, 90, 4.0), (0.24, 140, 6.0), (0.70, 120, 7.0)], 1 => [(0.080, 150, 4.0), (0.19, 200, 6.0), (0.52, 170, 7.0)], _ => [(0.062, 230, 4.0), (0.155, 280, 6.0), (0.44, 230, 7.0)] };
                let mut inner = 0.0;
                for (cell, side, blades) in rings {
                    let outer = cell * side as f32 * 0.5;
                    self.f("grass", "uRing", &[cell, inner, outer, blades]);
                    self.iu("grass", "uSide", side);
                    gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 8, side * side);
                    inner = outer;
                }
            }
            self.common("pads", s, w, s.cam, vp, sm);
            self.f("pads", "uClip", &[0.0]);
            let side = [30, 40, 52][self.quality as usize];
            self.iu("pads", "uSide", side);
            gl.bind_vertex_array(Some(self.pad.0));
            gl.draw_elements_instanced(glow::TRIANGLES, self.pad.1, glow::UNSIGNED_INT, 0, side * side);
            self.common("water", s, w, s.cam, vp, sm);
            self.tex("water", "uRefl", 4, glow::TEXTURE_2D, self.t["refl"].tex);
            self.f("water", "uSpeed", &[w.speed]);
            self.f("water", "uRes", &[self.size.0 as f32, self.size.1 as f32]);
            let mut st: Vec<f32> = w.stacks.iter().take(4).map(|k| (crate::util::spin(k.pos, w.course), k)).flat_map(|(p, k)| [p.x, p.y, 4.1 * k.scale, 0.0]).collect();
            while st.len() < 16 { st.extend([9999.0, 9999.0, 0.0, 0.0]); }
            if let Some(l) = self.progs["water"].loc.get("uStacks") { gl.uniform_4_f32_slice(Some(l), &st); }
            gl.bind_vertex_array(Some(self.water.0));
            gl.draw_elements(glow::TRIANGLES, self.water.1, glow::UNSIGNED_INT, 0);
            self.sky(s, w, s.cam, vp, sm);
            // Held tools use a thin slice of the depth range so they never poke into walls.
            self.upload(&s.held);
            self.common("mesh", s, w, s.cam, vp, sm);
            gl.depth_range_f32(0.0, 0.02);
            self.draw(&s.held, true, true, false);
            gl.depth_range_f32(0.0, 1.0);
            // Blended extras keep the distance stored in alpha.
            gl.enable(glow::BLEND);
            gl.color_mask(true, true, true, false);
            gl.depth_mask(false);
            gl.blend_func(glow::ONE, glow::ONE);
            self.common("motes", s, w, s.cam, vp, sm);
            let inv = s.view.inverse();
            self.f("motes", "uRight", &inv.x_axis.truncate().to_array());
            self.f("motes", "uUp", &inv.y_axis.truncate().to_array());
            gl.bind_vertex_array(Some(self.empty));
            if self.open > 0.4 { gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, [250, 450, 700][self.quality as usize]); }
            let kind = w.isle.as_ref().map_or(0, |i| match i.biome as i32 { 4 | 13 => 4, 5 | 8 => 5, _ => 3 });
            if kind > 0 && s.mood > 0.02 && !s.under && !s.cover && self.open > 0.5 {
                self.common("fall", s, w, s.cam, vp, sm);
                self.f("fall", "uRight", &inv.x_axis.truncate().to_array());
                self.f("fall", "uUp", &inv.y_axis.truncate().to_array());
                self.f("fall", "uAmt", &[s.mood]);
                self.iu("fall", "uKind", kind);
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, [500, 1200, 2200][self.quality as usize] / if kind == 5 { 1 } else { 3 });
            }
            if w.storm > 0.03 && !s.under && self.open > 0.35 {
                self.common("rain", s, w, s.cam, vp, sm);
                self.f("rain", "uRight", &inv.x_axis.truncate().to_array());
                self.f("rain", "uCover", &[s.cover as i32 as f32]);
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, [900, 2200, 4500][self.quality as usize]);
            }
            if s.films.0.iter().any(|v| !v.is_empty()) {
                gl.blend_func(glow::ONE, glow::ONE);
                self.upload(&s.films);
                self.common("mesh", s, w, s.cam, vp, sm);
                self.f("mesh", "uGhost", &[2.0]);
                self.draw(&s.films, false, true, false);
            }
            if s.ghost.0.iter().any(|v| !v.is_empty()) {
                gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                self.upload(&s.ghost);
                self.common("mesh", s, w, s.cam, vp, sm);
                self.f("mesh", "uGhost", &[1.0]);
                let k = 1.0 / s.pal.expo;
                self.f("mesh", "uGhostCol", &(if s.ghost_ok { vec3(0.25, 0.75, 1.0) } else { vec3(1.0, 0.30, 0.22) } * k).to_array());
                self.draw(&s.ghost, true, true, false);
            }
            gl.color_mask(true, true, true, true);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);

            // 4. Volumetric light at half size.
            self.bind("vol");
            self.common("vol", s, w, s.cam, vp, sm);
            self.f("vol", "uInvVP", &vp.inverse().to_cols_array());
            self.tex("vol", "uHdr", 4, glow::TEXTURE_2D, self.t["hdr"].tex);
            self.iu("vol", "uSteps", [12, 20, 32][self.quality as usize]);
            let (bp, bd) = s.beam.unwrap_or((Vec3::ZERO, Vec3::X));
            self.f("vol", "uBeamPos", &bp.to_array());
            self.f("vol", "uBeam", &[bd.x, bd.y, bd.z, if s.beam.is_some() { 0.25 + s.pal.night } else { 0.0 }]);
            self.full();

            if self.quality > 0 {
                self.bind("ao");
                self.common("ao", s, w, s.cam, vp, sm);
                self.f("ao", "uInvVP", &vp.inverse().to_cols_array());
                self.tex("ao", "uHdr", 4, glow::TEXTURE_2D, self.t["hdr"].tex);
                self.iu("ao", "uSteps", [0, 9, 16][self.quality as usize]);
                self.full();
            }

            // 5. Bloom at two sizes.
            gl.use_program(Some(self.progs["blur"].p));
            for (src, dst, dir, th) in [("hdr", "a0", (1.0, 0.0), 1.1 / s.pal.expo), ("a0", "a1", (0.0, 1.0), 0.0), ("a1", "b0", (1.0, 0.0), 0.0), ("b0", "b1", (0.0, 1.0), 0.0)] {
                self.bind(dst);
                let t = &self.t[dst];
                self.tex("blur", "uTex", 4, glow::TEXTURE_2D, self.t[src].tex);
                self.f("blur", "uDir", &[dir.0 / t.w as f32, dir.1 / t.h as f32]);
                self.f("blur", "uThresh", &[th]);
                self.full();
            }
            // 6. Tone mapping and colour grading.
            self.bind("ldr");
            gl.use_program(Some(self.progs["grade"].p));
            for (k, (n, t)) in [("uHdr", "hdr"), ("uVol", "vol"), ("uBloomA", "a1"), ("uBloomB", "b1"), ("uAO", "ao")].iter().enumerate() { self.tex("grade", n, 4 + k as u32, glow::TEXTURE_2D, self.t[t].tex); }
            for (n, v) in [("uLift", s.pal.lift), ("uGamma", s.pal.gamma), ("uGain", s.pal.gain)] { self.f("grade", n, &v.to_array()); }
            self.f("grade", "uAOon", &[(self.quality > 0 && s.focus.is_none()) as i32 as f32]);
            self.f("grade", "uUnder", &[s.under as i32 as f32]);
            self.f("grade", "uSat", &[s.pal.sat]);
            self.f("grade", "uExpo", &[s.pal.expo * (1.0 + 0.9 * (1.0 - self.used))]);
            self.f("grade", "uHurt", &[w.hurt.max(0.6 * (1.0 - w.vigor / 25.0).clamp(0.0, 1.0))]);
            self.f("grade", "uTime", &[w.clock]);
            self.full();
            // 7. Antialias to the canvas.
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let (sw, sh) = self.screen.unwrap_or(self.size);
            gl.viewport(0, 0, sw, sh);
            gl.use_program(Some(self.progs["fxaa"].p));
            self.tex("fxaa", "uTex", 4, glow::TEXTURE_2D, self.t["ldr"].tex);
            self.full();
            // Leave no render target bound for sampling.
            for u in 4..9 { gl.active_texture(glow::TEXTURE0 + u); gl.bind_texture(glow::TEXTURE_2D, None); }
        }
        self.drawn = s.main.0.iter().map(|v| v.len() / INST).sum();
    }
    fn sky(&self, s: &Scene, w: &World, cam: Vec3, vp: Mat4, sm: [Mat4; 2]) {
        self.common("sky", s, w, cam, vp, sm);
        self.f("sky", "uInvVP", &vp.inverse().to_cols_array());
        let mut pill: Vec<f32> = vec![];
        for (at, lit) in w.pillars() {
            let v = at - w.place;
            let d = v.length().max(1.0);
            let k = crate::util::smooth(2600.0, 1400.0, d) * crate::util::smooth(20.0, 90.0, d);
            if k > 0.0 && pill.len() < 24 { let n = v / d; pill.extend([n.x, n.y, (2.2 / d).max(0.0045), if lit { k } else { -k }]); }
        }
        pill.resize(24, 0.0);
        if let Some(l) = self.progs["sky"].loc.get("uPillar") { unsafe { self.gl.uniform_4_f32_slice(Some(l), &pill); } }
        self.full();
    }
    pub fn gl_error(&self) -> u32 { unsafe { self.gl.get_error() } }
}
