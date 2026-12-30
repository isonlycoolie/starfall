//! The page of one plan: who does what, when, and what it may do alone. What is written there is a draft until it is
//! saved.
use super::home::{on_window, Home};
use super::over::Act;
use super::{AgentRow, Chosen, Page, PlanForm, RunRow};
use crate::schedule::{self, clock, time_of_day, Days, How, May, Plan, Run, Wall, When};
use slint::{ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};

/// In the order a week has here. The numbers count from Sunday.
const WEEK: [(usize, &str); 7] = [(1, "Mon"), (2, "Tue"), (3, "Wed"), (4, "Thu"), (5, "Fri"), (6, "Sat"), (0, "Sun")];
const EACH: [(i64, &str); 6] =
    [(5, "5 min"), (15, "15 min"), (30, "30 min"), (60, "1 hour"), (120, "2 hours"), (240, "4 hours")];
/// So many days ahead there are to choose from. Whoever means a later one tells starfall.
const AHEAD: i64 = 7;
/// So many of its last runs are shown.
const RUNS: usize = 5;
const DAY: i64 = 24 * 60;

/// The three ways of saying when, each as it was left.
#[derive(Clone, PartialEq)]
struct Times {
    kind: i32,
    day: i64,
    days: Days,
    at: Vec<i64>,
    each: i64,
}
#[derive(Default)]
pub struct PlanDraft {
    was: RefCell<Option<Plan>>,
    agent: Cell<u64>,
    times: RefCell<Option<Times>>,
    asks: Cell<bool>,
    may: Cell<May>,
    tried: Cell<bool>,
}

fn model<T: Clone + 'static>(all: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(all))
}

/// The time that is written, or what is wrong with it.
fn when(t: &Times, once: &str, from: &str, to: &str) -> Result<When, String> {
    let time = |s: &str| time_of_day(s).ok_or("Write a time like 9:30.".to_string());
    if t.kind > 0 && t.days.0 == 0 {
        return Err("Choose a day.".into());
    }
    match t.kind {
        0 => Ok(When::Once(Wall(t.day * DAY + time(once)?))),
        1 if t.at.is_empty() => Err("Add a time, like 9:30.".into()),
        1 => Ok(When::At(t.days, t.at.clone())),
        _ => Ok(When::Every { days: t.days, minutes: t.each, from: time(from)?, to: time(to)? }),
    }
}
fn day_name(day: i64, today: i64) -> String {
    match day - today {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        _ => Wall(day * DAY).name_of_day()[..3].into(),
    }
}
fn told(r: &Run, now: Wall) -> RunRow {
    let how = match r.how {
        How::Begun => "Did not finish",
        How::Done => "Done",
        How::Asks => "Needs your answer",
        How::Failed => "Failed",
        How::Skipped => "Not started",
        How::Stopped => "You stopped it",
        How::Missed => "The computer was off, locked or busy",
    };
    let said = r.said.lines().next().unwrap_or_default();
    let words = if said.is_empty() { how } else { said };
    let when = schedule::capital(&r.slot.near(now));
    let note = if said.is_empty() { when } else { format!("{when} · {how}") };
    RunRow { words: words.into(), note: note.into(), wrong: matches!(r.how, How::Asks | How::Failed) }
}

