//! Manipulator Lab. Only the browser host depends on Web APIs.
#[cfg(target_arch = "wasm32")]
mod browser;
pub mod demos;
#[cfg(target_arch = "wasm32")]
mod icons;
pub mod lab;
#[cfg(target_arch = "wasm32")]
mod lessons;
#[cfg(target_arch = "wasm32")]
mod render;
pub mod robot;
pub mod scene;
#[cfg(target_arch = "wasm32")]
mod ui;
