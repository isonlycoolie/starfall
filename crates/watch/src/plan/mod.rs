//! The watch plan: the small model of what is watched, written once by the AI, carried out every frame here.
pub mod parse;
pub mod read;
mod rule;
pub mod rules;

pub use read::parse;
