//! Knowing when work goes round in circles. There is no limit to how long a job may take, only to going nowhere.
use std::collections::VecDeque;

/// How far back a repeat is looked for.
const MEMORY: usize = 12;
/// The same actions bringing back the same window this often is a circle.
const SAME: usize = 3;
/// Turns in a row in which nothing on screen changed and no step was finished.
const STILL: usize = 8;

/// What one turn came to.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Mark {
    /// The lines that were carried out.
    pub acts: String,
    /// What the window held afterwards.
    pub screen: u64,
    pub failed: Option<String>,
    /// A step of the plan was finished in it.
    pub ticked: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum Course {
    Fine,
    /// The AI is told once, so it can try another way.
    Warn(String),
    /// It was told and still goes round.
    Stuck(String),
}

#[derive(Default)]
pub(super) struct Track {
    marks: VecDeque<Mark>,
    /// Screens it has already been to, so coming back is not news.
    seen: Vec<u64>,
    still: usize,
    warned: bool,
}

impl Track {
    pub fn turn(&mut self, mark: Mark) -> Course {
        let new_screen = !self.seen.contains(&mark.screen);
        if new_screen {
            self.seen.push(mark.screen)
        }
        let changed = self.marks.back().is_none_or(|m| m.screen != mark.screen);
        // Writing something new is getting somewhere, even where the window keeps its shape.
        let new_acts = !mark.acts.is_empty() && !self.marks.iter().any(|m| m.acts == mark.acts);
        self.still = if changed || mark.ticked || new_acts { 0 } else { self.still + 1 };
        let repeats = |m: &&Mark| !mark.acts.is_empty() && m.acts == mark.acts && m.screen == mark.screen;
        let same = 1 + self.marks.iter().filter(repeats).count();
        // A wait that fails while a long export moves on is not a dead end.
        let failing = mark.failed.is_some()
            && self.marks.iter().rev().take(SAME - 1).all(|m| m.failed == mark.failed && m.screen == mark.screen);
        let why = if same >= SAME {
            Some(format!("you did the same thing {same} times and the window came back the same each time"))
        } else if failing && self.marks.len() >= SAME - 1 {
            Some(format!("the same thing failed {SAME} times in a row: {}", mark.failed.clone().unwrap_or_default()))
        } else if self.still >= STILL {
            Some(format!("nothing changed on screen for {STILL} turns"))
        } else {
            None
        };
        // Getting somewhere new is a new chance.
        if (new_screen && same == 1) || mark.ticked {
            self.warned = false
        }
        self.marks.push_back(mark);
        if self.marks.len() > MEMORY {
            self.marks.pop_front();
        }
        match why {
            None => Course::Fine,
            Some(why) if self.warned => Course::Stuck(why),
            Some(why) => {
                self.warned = true;
                self.still = 0;
                Course::Warn(why)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(acts: &str, screen: u64) -> Mark {
        Mark { acts: acts.into(), screen, ..Mark::default() }
    }

    #[test]
    fn a_long_job_that_gets_somewhere_never_stops() {
        let mut t = Track::default();
        for n in 0..500 {
            assert_eq!(t.turn(mark(&format!("press {n}"), n)), Course::Fine);
        }
    }
    #[test]
    fn the_same_press_to_the_same_window_warns_then_stops() {
        let mut t = Track::default();
        assert_eq!(t.turn(mark("press \"OK\"", 1)), Course::Fine);
        assert_eq!(t.turn(mark("press \"OK\"", 1)), Course::Fine);
        assert!(matches!(t.turn(mark("press \"OK\"", 1)), Course::Warn(_)));
        assert!(matches!(t.turn(mark("press \"OK\"", 1)), Course::Stuck(_)));
    }
    #[test]
    fn going_back_and_forth_is_a_circle_too() {
        let mut t = Track::default();
        let all: Vec<Course> = (0..6).map(|n| t.turn(mark(["press 1", "press 2"][n % 2], n as u64 % 2))).collect();
        assert!(matches!(all[4], Course::Warn(_)));
        assert!(matches!(all[5], Course::Stuck(_)));
    }
    #[test]
    fn a_new_way_after_the_warning_is_a_new_chance() {
        let mut t = Track::default();
        (0..3).for_each(|_| drop(t.turn(mark("press 1", 1))));
        assert_eq!(t.turn(mark("key \"enter\"", 2)), Course::Fine);
        assert_eq!(t.turn(mark("press 3", 3)), Course::Fine);
    }
    #[test]
    fn the_same_failure_three_times_is_a_dead_end() {
        let mut t = Track::default();
        let failed =
            |n: u64, screen| Mark { failed: Some("wait: did not appear".into()), ..mark(&format!("wait {n}"), screen) };
        assert_eq!(t.turn(failed(1, 5)), Course::Fine);
        assert_eq!(t.turn(failed(2, 5)), Course::Fine);
        assert!(matches!(t.turn(failed(3, 5)), Course::Warn(_)));
        // The same wait failing while the window moves on, such as an export, is fine.
        let mut t = Track::default();
        assert!((0..9).all(|n| t.turn(failed(n, n)) == Course::Fine));
    }
    #[test]
    fn writing_more_and_more_into_the_same_window_is_progress() {
        let mut t = Track::default();
        assert!((0..40).all(|n| t.turn(mark(&format!("type \"part {n}\""), 7)) == Course::Fine));
    }
    #[test]
    fn looking_without_change_for_long_warns_unless_steps_are_ticked() {
        let mut t = Track::default();
        let all: Vec<Course> = (0..=STILL).map(|_| t.turn(mark("", 7))).collect();
        assert!(matches!(all[STILL], Course::Warn(_)));
        let mut t = Track::default();
        assert!((0..=STILL * 2).all(|_| t.turn(Mark { ticked: true, ..mark("", 7) }) == Course::Fine));
    }
}
