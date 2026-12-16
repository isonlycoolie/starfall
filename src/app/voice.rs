//! Speaking instead of writing, with the voice typing that comes with Windows.
use crate::hand::press;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_LWIN};

/// Silence this long means the person has said it.
const PAUSE: Duration = Duration::from_millis(1600);

pub struct Voice {
    heard: String,
    last: Instant,
}

fn toggle() {
    let _ = press(&[VK_LWIN, VIRTUAL_KEY(b'H' as u16)]);
}

impl Voice {
    pub fn start(already: &str) -> Voice {
        toggle();
        Voice { heard: already.into(), last: Instant::now() }
    }
    /// Give it what the field holds now. True once they have finished speaking.
    pub fn finished(&mut self, now: &str) -> bool {
        if now != self.heard {
            self.heard = now.into();
            self.last = Instant::now();
        }
        !now.trim().is_empty() && self.last.elapsed() > PAUSE
    }
    pub fn stop(self) {
        toggle()
    }
}
