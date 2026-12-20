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

