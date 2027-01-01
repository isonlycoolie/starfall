//! A way that is known: what a job took the last time, done again without asking the AI at each step. It goes on only
//! as long as every window says exactly what it said then. From the first difference on the AI decides again, and it
//! always has the last word on what came of it. Kept in memory until starfall ends, never written down.
use super::{action::Action, action::Target, aim::pick, consent::risk_of, team::Event, words::in_words, worker::*};
use crate::feed::Reading;
use crate::hand::person;
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;

/// So many jobs are remembered.
const KEPT: usize = 20;

/// One turn of the AI: what it saw, and what it did then.
#[derive(Clone, Default, Debug, PartialEq)]
pub(super) struct Stage {
    /// Nothing if it had no window yet.
    sees: Option<u64>,
    acts: Vec<(String, Action)>,
}

/// The way of the job that is being done.
#[derive(Default)]
pub(super) struct Path {
    job: String,
    stages: Vec<Stage>,
    /// What the AI was last told its window says.
    pub told: Option<u64>,
    /// The steps of this turn. None once one of them cannot be done again.
    now: Option<Vec<(String, Action)>>,
    /// Nothing more is added to it.
    over: bool,
}

static WAYS: Mutex<VecDeque<(String, Vec<Stage>)>> = Mutex::new(VecDeque::new());

fn ways<T>(with: impl FnOnce(&mut VecDeque<(String, Vec<Stage>)>) -> T) -> T {
    with(&mut WAYS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Everything a window says, in one number: names, values and states, but not what the system calls them.
pub(super) fn says(r: &Reading) -> u64 {
    let mut h = DefaultHasher::new();
    r.controls.iter().for_each(|c| (c.kind.word(), &c.name, &c.value, c.state, c.disabled).hash(&mut h));
    h.finish()
}

/// Words that came from the person themselves mean the same the next time.
fn theirs(job: &str, words: &str) -> bool {
    job.to_lowercase().contains(words.trim().to_lowercase().as_str())
}

/// A name that can be pressed again without thinking: it risks nothing, and a number in it (a date, a price, a count)
/// is one they gave.
fn lasts(job: &str, name: &str) -> bool {
    risk_of(name).is_none() && (!name.contains(|c: char| c.is_ascii_digit()) || theirs(job, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_means_the_same_again_is_kept() {
        let job = "Open the report and write Hello Asha on page 3";
        assert!(theirs(job, "hello asha\n") && !theirs(job, "Hello Juma"));
        assert!(lasts(job, "Insert") && lasts(job, "page 3"));
        assert!(!lasts(job, "18 February"), "a date the AI chose");
        assert!(!lasts(job, "Send") && !lasts(job, "Delete"), "the AI decides on these each time");
    }
}
