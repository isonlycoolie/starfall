//! The hand: one real pointer and one real keyboard, sent through Windows' own input queue.
//! Every program sees what it sees from a person: the pointer arrives, hovers, presses, and keys follow.
mod keyboard;
pub mod person;
mod pointer;

pub use keyboard::press;

use std::time::Duration;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};

/// Why an action stopped half way: not a failure, only the person's turn.
pub const TAKEN: &str = "the person is using the mouse or keyboard";

pub struct Hand {
    glide: Duration,
    /// Told where each move began and ended.
    pub on_move: Option<Box<dyn Fn(POINT, POINT) + Send>>,
}

impl Hand {
    /// Takes hold of the pointer. `glide` is how long a move across the screen lasts.
    pub fn new(glide: Duration) -> Hand {
        person::watch();
        Hand { glide, on_move: None }
    }
}

fn send(events: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(events, size_of::<INPUT>() as i32) } as usize;
    if sent == events.len() {
        Ok(())
    } else {
        Err("Windows refused the input (is that window running as administrator?)".into())
    }
}
