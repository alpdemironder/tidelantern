#![recursion_limit = "256"]
pub mod chart;
pub mod craft;
pub mod game;
pub mod human;
pub mod island;
pub mod items;
pub mod mesh;
pub mod more;
pub mod pose;
pub mod nature;
pub mod render;
pub mod scene;
pub mod util;
pub mod world;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;
