//! A thread that only keeps the newest reading of one window, so nobody waits for one that could already exist.
use super::{Control, Reader};
use crate::desktop::{family, pid, Window};
use crate::hand::person::quiet;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// One reading of a window and everything that popped out of it.
pub struct Reading {
    pub at: Instant,
    pub window: Window,
    pub controls: Vec<Control>,
    /// A page with nothing in it yet.
    pub arriving: bool,
    pub popups: usize,
    pub took: Duration,
}

impl Reading {
    /// Windows has announced no change since this was read.
    pub fn still_true(&self) -> bool {
        quiet(pid(self.window)) as u128 >= self.at.elapsed().as_millis()
    }
}

struct Eye {
    window: Window,
    wanted_at: Instant,
    newest: Option<Arc<Reading>>,
    over: bool,
}

