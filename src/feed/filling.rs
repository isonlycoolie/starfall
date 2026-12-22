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

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a window is waited for that shows so many things from each moment on.
    fn waited(big: bool, shows: &[(u64, usize)]) -> u64 {
        let (start, mut f) = (Instant::now(), Filling::default());
        let size = |at| shows.iter().rev().find(|s| s.0 <= at).unwrap().1;
        (0..200).map(|n| n * 50).find(|at| !f.more(1, size(*at), big, false, start + ms(*at))).unwrap()
    }

    #[test]
    fn a_frame_is_not_taken_for_the_whole_program() {
        // As a real one was seen to fill up.
        assert_eq!(waited(true, &[(0, 5), (2300, 9), (3100, 54)]), 3100);
        assert_eq!(waited(true, &[(0, 5)]), 2500, "a game never says more");
    }

    #[test]
    fn a_full_window_and_a_small_question_wait_no_longer_than_they_must() {
        assert_eq!(waited(true, &[(0, 60)]), 0);
        assert_eq!(waited(false, &[(0, 5)]), 1200);
        assert_eq!(waited(false, &[(0, 14)]), 0);
    }

    #[test]
    fn a_page_that_is_empty_is_waited_for_but_not_for_ever() {
        let (start, mut f) = (Instant::now(), Filling::default());
        assert!(f.more(1, 60, true, true, start));
        assert!(f.more(1, 60, true, true, start + ms(7900)));
        assert!(!f.more(1, 60, true, true, start + LONGEST));
        assert!(f.more(2, 60, true, true, start + LONGEST), "another window starts anew");
    }
}
