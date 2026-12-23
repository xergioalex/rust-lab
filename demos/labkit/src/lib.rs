//! What the website demos share: seeded randomness and the border with the
//! browser.

mod random;
pub mod wasm;

pub use random::SplitMix64;
pub use wasm::Simulation;
