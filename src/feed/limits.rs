//! How far a window is walked. Some programs answer slowly, and some hold themselves inside themselves.
use std::time::{Duration, Instant};

/// No window a person uses goes deeper.
const DEEPEST: usize = 100;

pub(crate) struct Limits {
    until: Instant,
    left: usize,
    path: Vec<Vec<i32>>,
    /// So much was found inside pages.
    pub on_pages: usize,
    /// Something was left out, so what is missing may still be there.
    pub partial: bool,
}

impl Limits {
    pub fn new(longest: Duration, most: usize) -> Limits {
        Limits { until: Instant::now() + longest, left: most, path: vec![], on_pages: 0, partial: false }
    }
    /// One more control. False once it has been enough.
    pub fn count(&mut self) -> bool {
        let more = self.left > 0 && Instant::now() < self.until;
        self.left = self.left.saturating_sub(1);
        self.partial |= !more;
        more
    }
    /// Goes into a control, unless it is inside itself. `leave` it afterwards.
    pub fn enter(&mut self, key: &[i32]) -> bool {
        // What is in it was told where it was met first, so nothing is missing.
        if !key.is_empty() && self.path.iter().any(|k| k == key) {
            return false;
        }
        if self.path.len() >= DEEPEST {
            self.partial = true;
            return false;
        }
        self.path.push(key.to_vec());
        true
    }
    pub fn leave(&mut self) {
        self.path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn a_control_inside_itself_is_walked_once() {
        let mut l = Limits::new(LONG, 100);
        assert!(l.enter(&[1]) && l.enter(&[2]));
        assert!(!l.enter(&[1]));
        l.leave();
        assert!(l.enter(&[2]), "beside is not inside");
        assert!(!l.partial);
    }

    #[test]
    fn controls_without_an_identity_end_at_the_depth() {
        let mut l = Limits::new(LONG, 1000);
        let depth = (0..1000).take_while(|_| l.enter(&[])).count();
        assert_eq!((depth, l.partial), (DEEPEST, true));
    }

    #[test]
    fn enough_controls_or_enough_time_leaves_the_rest_unread() {
        let mut l = Limits::new(LONG, 2);
        assert!(l.count() && l.count() && !l.partial);
        assert!(!l.count() && l.partial);
        assert!(!Limits::new(Duration::ZERO, 2).count());
    }
}
