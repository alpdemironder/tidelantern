use glam::*;
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn idx(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n - 1)
    }
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// (direction x, direction z, wave number, amplitude, angular speed). Mirrored in common.glsl.
pub const WAVES: [[f32; 5]; 4] = [
    [0.80, 0.60, 0.32, 0.130, 1.05],
    [-0.45, 0.89, 0.55, 0.075, 1.50],
    [0.20, -0.98, 0.95, 0.038, 2.10],
    [-0.95, -0.31, 1.60, 0.018, 3.00],
];
pub fn wave_height(x: f32, z: f32, t: f32) -> f32 {
    WAVES.iter().map(|w| w[3] * ((w[0] * x + w[1] * z) * w[2] - w[4] * t).sin()).sum()
}
pub fn yaw_pitch_dir(yaw: f32, pitch: f32) -> Vec3 {
    vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos())
}

/// Turns a flat vector by a yaw, the same way `Mat4::from_rotation_y` does.
pub fn spin(v: Vec2, a: f32) -> Vec2 { Vec2::from_angle(-a).rotate(v) }
