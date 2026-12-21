//! The hand: one real pointer and one real keyboard, sent through the system's own input queue.
//! Every program sees what it sees from a person: the pointer arrives, hovers, presses, and keys follow.
pub mod held;
mod keyboard;
pub mod person;
mod pointer;

use crate::machine::Point;
use std::time::Duration;

/// Why an action stopped half way: not a failure, only the person's turn.
pub const TAKEN: &str = "the person is using the mouse or keyboard";

pub struct Hand {
    glide: Duration,
    /// Told where each move began and ended.
    pub on_move: Option<Box<dyn Fn(Point, Point) + Send>>,
}

impl Hand {
    /// Takes hold of the pointer. `glide` is how long a move across the screen lasts.
    pub fn new(glide: Duration) -> Result<Hand, String> {
        person::watch()?;
        Ok(Hand { glide, on_move: None })
    }
}
