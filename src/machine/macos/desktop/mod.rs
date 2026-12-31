//! What is on this machine: the windows on screen and the programs installed.
mod forward;
mod programs;
mod side;
mod windows;

pub use forward::bring_forward;
pub use programs::{launch, programs, Program};
pub use side::{put, put_back, Stood};
pub use windows::*;

/// What is said of a program that does not answer.
pub const FROZEN: &str = "this program is frozen: it does not answer";

/// The system already counts in the same points everywhere.
pub fn use_real_pixels() {}
