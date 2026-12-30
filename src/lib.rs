//! Manipulator Lab. Only the browser host depends on Web APIs.
#[cfg(any(target_arch = "wasm32", test))]
mod assessment;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod certificate;
#[cfg(target_arch = "wasm32")]
mod course;
pub mod demos;
#[cfg(target_arch = "wasm32")]
mod icons;
pub mod lab;
#[cfg(target_arch = "wasm32")]
mod lessons;
#[cfg(any(target_arch = "wasm32", test))]
mod progress;
#[cfg(target_arch = "wasm32")]
mod render;
#[cfg(any(target_arch = "wasm32", test))]
mod roadmap;
pub mod robot;
pub mod scene;
#[cfg(target_arch = "wasm32")]
mod ui;
