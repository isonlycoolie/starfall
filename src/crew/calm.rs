//! A pause is "at most so long": it ends as soon as the window has reacted and is calm again. How long calm has to last
//! is learned from each program while it is used, and forgotten when starfall ends. A line that proves itself, such as
//! a press on something that was not there before, needs no calm at all.
use super::{action::Action, action::Target, aim::pick, worker::*};
use crate::feed::{Control, Kind, Reading};
use crate::hand::{held, person};
use crate::machine::desktop::{pid, program_of};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The longest one pause may be, in ms, and the shortest that is worth cutting.
const MOST: u64 = 3000;
const WORTH: u64 = 120;
/// Nothing is calm before it was still for so long.
const LEAST: u64 = 150;
/// A program that is not known yet has to be still for half of what was asked, and at least for this.
const UNKNOWN: u64 = 400;
/// It is known after so many pauses, and so many of them are remembered.
const ENOUGH: usize = 3;
const KEPT: usize = 10;

/// A pause the AI asked for, not yet spent: what comes next decides how much of it is needed.
pub(super) struct Spare {
    from: Instant,
    until: Instant,
    asked: u64,
}

/// A pause that was cut before a look: the window as it was told, and until when something could still have come.
pub(super) struct Cut {
    told: Arc<Reading>,
    calm_from: Instant,
    until: Instant,
}

/// The longest stillness in each of the last pauses after which something still came.
#[derive(Default)]
struct Rhythm(VecDeque<u64>);

impl Rhythm {
    fn learn(&mut self, gap: u64) {
        self.0.push_back(gap);
        if self.0.len() > KEPT {
            self.0.pop_front();
        }
    }
    /// How long it has to be still before nothing more is to be expected.
    fn needs(&self, asked: u64) -> u64 {
        let longest = self.0.iter().max().map_or(0, |gap| gap * 5 / 4 + 100);
        let least = if self.0.len() < ENOUGH { UNKNOWN.max(asked / 2) } else { LEAST };
        longest.max(least).min(asked)
    }
}

static RHYTHMS: Mutex<Option<HashMap<String, Rhythm>>> = Mutex::new(None);

fn rhythm<T>(program: &str, with: impl FnOnce(&mut Rhythm) -> T) -> T {
    let mut all = RHYTHMS.lock().unwrap_or_else(|e| e.into_inner());
    with(all.get_or_insert_default().entry(program.into()).or_default())
}

/// A bar or a spinner that was not there before: it says itself that more is coming.
fn is_busy(r: &Reading, before: Option<&Reading>) -> bool {
    let was = |c: &Control| before.is_some_and(|b| b.controls.iter().any(|o| o.key == c.key));
    r.arriving || r.controls.iter().any(|c| c.kind == Kind::Progress && !c.out_of_view && !was(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_nobody_knows_gets_time() {
        let mut r = Rhythm::default();
        assert_eq!((r.needs(1500), r.needs(3000), r.needs(500), r.needs(300)), (750, 1500, 400, 300));
        (0..ENOUGH).for_each(|_| r.learn(0));
        assert_eq!((r.needs(1500), r.needs(120)), (LEAST, 120));
    }
    #[test]
    fn what_came_late_is_waited_for_from_then_on() {
        let mut r = Rhythm::default();
        (0..5).for_each(|_| r.learn(20));
        r.learn(600);
        assert_eq!((r.needs(3000), r.needs(700)), (850, 700));
        // And is forgotten when it does not come again.
        (0..KEPT).for_each(|_| r.learn(0));
        assert_eq!(r.needs(3000), LEAST);
    }
}
