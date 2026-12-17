//! Listens for as long as the person wants, and tells what they say sentence by sentence.
//! All of it happens on this computer: no sound ever leaves it.
mod listen;
mod recogniser;
mod turns;

use crate::brain::{Kind, Trouble};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;

/// How many samples a second are heard.
pub const RATE: usize = 16_000;
/// 32 ms: what the recogniser looks at in one go.
pub const PIECE: usize = 512;

pub enum Heard {
    /// It listens from now on.
    Ready,
    /// How loud they are, 0 to 1.
    Level(f32),
    /// Someone seems to speak, so whatever goes on should wait; or it was nothing, or they are done.
    Speaking(bool),
    /// The sentence so far. It may still change.
    Saying(String),
    Said(String),
    /// It cannot go on.
    Failed(Trouble),
}

/// Listens until it is dropped.
pub struct Voice(Arc<AtomicBool>);

impl Voice {
    pub fn start(tell: impl Fn(Heard) + Send + 'static) -> Voice {
        let on = Arc::new(AtomicBool::new(true));
        let theirs = on.clone();
        std::thread::spawn(move || {
            let ended = catch_unwind(AssertUnwindSafe(|| listen::listen(&theirs, &tell)));
            if let Err(e) = ended.unwrap_or_else(|_| Err(Trouble::new(Kind::Voice, "it broke"))) {
                tell(Heard::Failed(e))
            }
        });
        Voice(on)
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.0.store(false, SeqCst)
    }
}
