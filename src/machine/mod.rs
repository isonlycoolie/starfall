//! Everything that differs from one system to the next. Each system has a folder here that offers the same names,
//! and nothing outside of it asks which system this is.
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod system;

pub use system::*;

use std::time::{Duration, Instant};

/// Said by the alarm of the system: there is something to do, but nobody opened a window.
pub const WAKE: &str = "--wake";

/// Something the person has to allow in the system's settings, or not.
pub struct Permission {
    pub name: &'static str,
    pub why: &'static str,
    /// Nothing works without it.
    pub needed: bool,
    pub given: fn() -> bool,
    pub ask: fn(),
}

/// Asks again and again until it is so. False if it still is not after `ms`.
pub(crate) fn until(ms: u64, mut so: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    loop {
        if so() {
            return true;
        }
        if start.elapsed() > Duration::from_millis(ms) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
