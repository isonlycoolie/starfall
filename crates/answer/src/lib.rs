//! What an AI writes, as a person reads it: paragraphs, points and bold words instead of the marks for them.
mod parts;
mod tidy;

pub use parts::{parts, plain, Kind, Part};
pub use tidy::tidy;
