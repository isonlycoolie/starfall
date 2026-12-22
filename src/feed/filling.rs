//! Whether a window nobody has read before has shown all it will. Many programs open an empty frame first, and say what
//! is in it seconds later.
use super::Reading;
use crate::machine::desktop::{frame, Window};
use std::time::{Duration, Instant};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// A big window with fewer things than this holds little more than its frame.
const FEW: usize = 16;
/// Even a small question has about so many.
const LEAST: usize = 12;
/// A frame counts as all there is once nothing came for this long.
const CALM: Duration = ms(2500);
/// The longest anybody waits for a page, or for a frame that fills up bit by bit.
const LONGEST: Duration = ms(8000);

#[derive(Default)]
pub struct Filling(Option<Seen>);

struct Seen {
    window: Window,
    size: usize,
    first: Instant,
    /// When things last came or went.
    moved: Instant,
}

fn is_big(w: Window) -> bool {
    let f = frame(w);
    f.right - f.left >= 700 && f.bottom - f.top >= 450
}

impl Filling {
    /// Is more to come, by all that is known? Ask it with each new reading.
    pub fn goes_on(&mut self, r: &Reading) -> bool {
        self.more(r.window, r.controls.len(), is_big(r.window), r.arriving, Instant::now())
    }
    fn more(&mut self, window: Window, size: usize, big: bool, arriving: bool, now: Instant) -> bool {
        let seen = match &mut self.0 {
            Some(s) if s.window == window => s,
            other => other.insert(Seen { window, size, first: now, moved: now }),
        };
        if size.abs_diff(seen.size) > 2 {
            (seen.size, seen.moved) = (size, now)
        }
        let (open, calm) = (now.duration_since(seen.first), now.duration_since(seen.moved));
        match (arriving, big) {
            (true, _) => open < LONGEST,
            (_, true) if size < FEW => calm < CALM && open < LONGEST,
            _ => size < LEAST && open < ms(1200),
        }
    }
}

impl Reading {
    /// Next to nothing for a window of this size: it is still loading, or drawn as one picture.
    pub fn is_bare(&self) -> bool {
        self.arriving || (self.controls.len() < FEW && is_big(self.window))
    }
}
