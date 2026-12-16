//! Waiting for a program: until it settles, or until something in particular comes.
use super::worker::*;
use crate::desktop::{pid, title};
use crate::feed::{alternatives, Control, Kind, Reading};
use crate::hand::person::{self, quiet};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

impl Worker {
    /// The window once it has finished reacting to what we did. None if it cannot be read.
    pub(super) fn settled(&mut self) -> Option<Arc<Reading>> {
        let start = Instant::now();
        let mut last = self.before.as_ref().filter(|r| r.window == self.window).map(|r| r.controls.len());
        // A window never seen before may still be filling up.
        let calm = if last.is_some() { 40 } else { 100 };
        let mut from = self.acted + ms(30);
        std::thread::sleep(from.saturating_duration_since(Instant::now()));
        loop {
            self.follow();
            while quiet(pid(self.window)) < calm && start.elapsed() < ms(1200) {
                nap(4)
            }
            let r = self.eye.since(self.window, from)?;
            let steady = r.still_true() || last.is_some_and(|n| n.abs_diff(r.controls.len()) <= 2);
            // A new window shows its frame first and its content a moment later.
            let empty = last.is_none() && !self.known.has_met(r.window) && r.controls.len() < 12;
            let arriving = r.arriving || (empty && start.elapsed() < ms(1200));
            let longest = if r.arriving { ms(5000) } else { ms(1800) };
            if (steady && !arriving) || start.elapsed() > longest || person::stopped() {
                return Some(r);
            }
            last = (!empty).then_some(r.controls.len());
            nap(30);
            from = Instant::now()
        }
    }
}
