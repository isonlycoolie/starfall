//! Agents that begin by themselves: a look at the clock, a word to the person, and then the work.
use super::home::{on_window, Home, Run as Who};
use super::plan::PlanDraft;
use super::{Line, Message, Page, PlanRow, Telling};
use crate::brain::{Kind, Trouble};
use crate::feed::cut;
use crate::hand::person;
use crate::history::title;
use crate::machine::alarm;
use crate::schedule::{self, Due, How, May, Plan, Schedule, Wall, When};
use slint::{ModelRc, VecModel};
use std::cell::{Cell, OnceCell, RefCell};
use std::time::{Duration, Instant};

const LOOK: Duration = Duration::from_secs(1);
/// Time to say no, before it begins.
const SAID: Duration = Duration::from_secs(10);
/// Nobody is there to say yes.
const ASKED: Duration = Duration::from_secs(300);
/// Someone at the computer still means to go on with what they stopped.
const STAYS: u64 = 10 * 60 * 1000;
/// In minutes.
const LATER: i64 = 30;
pub const NOT_NOW: &str = "You said not now";
/// More of a name does not fit beside the answers.
const NAME: usize = 14;
/// What is kept of an answer.
const LETTERS: usize = 300;

/// One that is about to begin. The person sees it and can say no.
struct Turn {
    due: Due,
    asks: bool,
    who: Who,
    /// Since the answers are there to press.
    since: Option<Instant>,
}

#[derive(Default)]
pub struct Plans {
    /// Opened only once there is something in it.
    kept: OnceCell<RefCell<Schedule>>,
    looked: Cell<Option<Instant>>,
    turn: RefCell<Option<Turn>>,
    /// The one that works now, or 0.
    running: Cell<u64>,
    /// Nobody has said anything to it since it began.
    alone: Cell<bool>,
    pub draft: PlanDraft,
    /// Where one came from.
    pub from: Cell<Option<Page>>,
}

/// How the last run went, if that is worth a word. True if it needs the person.
pub fn went(p: &Plan, now: Wall) -> Option<(String, bool)> {
    let last = p.runs.last()?;
    let at = last.slot.near(now);
    Some(match last.how {
        _ if p.only_fails() && !p.on => ("Rests, it failed 3 times".into(), true),
        How::Asks => (format!("Needs your answer, {at}"), true),
        How::Failed => (format!("Failed {at}"), true),
        How::Missed => (format!("Missed {at}"), false),
        _ => return None,
    })
}
/// What needs the person stands alone: beside the times it would be cut off.
fn note(p: &Plan, now: Wall) -> (String, bool) {
    let when = schedule::words(&p.when);
    let next = p.next(now).filter(|_| p.on && !matches!(p.when, When::Once(_)));
    let more = match (went(p, now), next) {
        (Some((went, true)), _) => return (went, true),
        (_, Some(next)) => format!("next {}", next.near(now)),
        (Some((went, _)), _) => went,
        _ => return (when, false),
    };
    (format!("{when} · {more}"), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::{Book, Days};

    #[test]
    fn a_row_says_what_matters_most() {
        let day = 24 * 60;
        let mut book = Book::default();
        let id = book.add(Plan::new(0, "Read the orders", When::At(Days::ALL, vec![570]), Wall(day)));
        let now = Wall(day + 600);
        let of = |b: &Book| note(b.get(id).unwrap(), now);
        assert_eq!(of(&book), ("Every day at 09:30 · next tomorrow 09:30".into(), false));
        assert!(book.take(Due { id, slot: Wall(day + 570) }));
        book.get_mut(id).unwrap().ended(How::Asks, "Which sheet?");
        assert_eq!(of(&book), ("Needs your answer, today 09:30".into(), true));
        book.get_mut(id).unwrap().on = false;
        book.get_mut(id).unwrap().ended(How::Done, "");
        assert_eq!(of(&book), ("Every day at 09:30".into(), false));
    }
}
