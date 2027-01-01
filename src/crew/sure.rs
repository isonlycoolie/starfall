//! Nothing is done blindly. Of every press it is known whether anything came of it before the next step builds on it;
//! what cannot be taken back is pressed only in a window the AI has seen as it is; and a job is done only once something
//! proved it, or the AI has looked.
use super::{action::Action, action::Target, calm::takes_keys, consent::risk_of, worker::*};
use crate::feed::{as_words, Control, Kind, Reading};
use crate::hand::person;
use crate::machine::desktop::{exists, pid, title, Window};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The next step waits so long for anything to come of a press. Mostly it comes at once.
const ANSWERS: Duration = Duration::from_millis(900);
/// Someone who waits for words goes on waiting so long though nothing at all came of the press before.
const DEAD: Duration = Duration::from_secs(4);

#[derive(Default)]
pub(super) struct Sure {
    pressed: Option<Pressed>,
    /// The last thing done that nothing has proved yet.
    unproved: Option<String>,
    /// So many steps since the AI was last told what its window shows.
    steps: usize,
    /// The person agreed to these steps beforehand, as they stand.
    pub agreed: bool,
    /// What its window was called before the press that is being made, and if that only asks for what is so already.
    pub aimed: Option<(String, bool)>,
}

/// A press nobody has seen anything come of, and its window as it was.
struct Pressed {
    line: String,
    at: Instant,
    window: Window,
    title: String,
    was: Arc<Reading>,
}

impl Pressed {
    fn nothing_came(&self) -> String {
        format!("nothing came of {}: the window says exactly what it said before", self.line)
    }
    /// A window that says nothing at all may well have changed.
    fn can_tell(&self) -> bool {
        !self.was.is_bare()
    }
}

/// Names that change by themselves, such as "Messages (3)" or a time, are still the same thing.
fn still_called(was: &str, is: &str) -> bool {
    let letters = |s: &str| as_words(s).chars().filter(|c| c.is_alphabetic()).collect::<String>();
    let (was, is) = (letters(was), letters(is));
    was == is || (!was.is_empty() && !is.is_empty() && (was.starts_with(&is) || is.starts_with(&was)))
}

/// The same for what cannot be taken back: there a number may be what it costs or who gets it.
fn still_exactly(was: &str, is: &str) -> bool {
    let numbers = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    still_called(was, is) && numbers(was) == numbers(is)
}

/// Does it say anything it did not say before? That the button which was pressed has the keyboard now is no answer: a
/// dead one takes it too. A place to write in that has it is one.
fn says_more(was: &Reading, now: &Reading) -> bool {
    let same = |(a, b): (&Control, &Control)| {
        (&a.key, &a.name, &a.value, a.state, a.disabled) == (&b.key, &b.name, &b.value, b.state, b.disabled)
    };
    let writes = |r: &Reading| r.controls.iter().find(takes_keys).map(|c| c.key.clone());
    was.controls.len() != now.controls.len()
        || !was.controls.iter().zip(&now.controls).all(same)
        || (writes(now).is_some() && writes(now) != writes(was))
}

/// Pressing it again changes nothing, and that is no mistake.
pub(super) fn is_so_already(c: &Control) -> bool {
    c.state == "selected" || (c.focused && matches!(c.kind, Kind::Field | Kind::Combo | Kind::Doc))
}

