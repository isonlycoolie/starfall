//! Listens for as long as the person wants, and tells what they say sentence by sentence.
//! All of it happens on this computer: no sound ever leaves it.
mod listen;
mod recogniser;
mod state;
mod sure;
mod turns;

pub use state::State;
pub use sure::{is_unsure, plain, Spoken};

use crate::brain::{Kind, Trouble};
use crate::machine::{mic, run::free_memory};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;

/// How many samples a second are heard.
pub const RATE: usize = 16_000;
/// 32 ms: what the recogniser looks at in one go.
pub const PIECE: usize = 512;

/// What the model takes, in MB, and a little more for everything else.
const MEMORY: u64 = 900;

/// The voice is read in and kept, so starting it needs no free memory.
pub fn is_ready() -> bool {
    listen::is_kept()
}

/// Everything that can be known without listening. The name of the microphone, if the voice can begin.
/// `loaded`: the model is in the memory already.
pub fn check(loaded: bool) -> Result<String, Trouble> {
    mic::available()?;
    if !recogniser::is_there() {
        return Err(Trouble::new(Kind::Voice, "files are missing"));
    }
    let about = mic::about();
    if about.muted {
        return Err(Trouble::new(Kind::Muted, ""));
    }
    let free = free_memory();
    if !loaded && free < MEMORY {
        return Err(Trouble::new(Kind::Memory, format!("{free} MB free")));
    }
    Ok(about.name.unwrap_or_else(|| "your microphone".into()))
}

pub enum Heard {
    /// The microphone is open.
    Open,
    /// What it is doing now.
    State(State),
    /// How loud they are, 0 to 1.
    Level(f32),
    /// Someone seems to speak, so whatever goes on should wait; or it was nothing, or they are done.
    Speaking(bool),
    /// The sentence so far. It may still change.
    Saying(Spoken),
    Said(Spoken),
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
