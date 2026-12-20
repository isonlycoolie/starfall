//! Jobs that take long: the plan, going round in circles, and a fresh conversation when the old one is full.
use super::{action::Action, plan::Plan, team::*, track::*, worker::*};
use crate::brain::Brain;
use crate::feed::{cut, Kind, Known, Reading};
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};

/// After this many turns, or this many letters, a conversation is handed to a fresh one.
const FULL_TURNS: usize = 40;
const FULL_SIZE: usize = 300_000;
/// What the new conversation hears of the last one.
const RECENT: usize = 20;

const DECIDE: &str = "Do not ask about this. Unexpected windows and choices are normal: pick the usual, safe choice yourself and go on with the job. Ask only before money, sending something to people, deleting their own things, signing in or proving to be human, or for facts only they know. If it is one of those, ask again with the same words.\n";

/// The shape of a window, in one number. What is typed in fields is left out (the actions say that), and so is what
/// keeps moving by itself, except how far a progress bar is.
pub(super) fn screen_of(r: &Reading) -> u64 {
    let mut h = DefaultHasher::new();
    r.window.hash(&mut h);
    for c in &r.controls {
        (&c.key, &c.name, c.state).hash(&mut h);
        if c.kind == Kind::Progress {
            c.value.hash(&mut h)
        }
    }
    h.finish()
}

/// How full the conversation is.
#[derive(Default)]
pub(super) struct Room {
    pub turns: usize,
    pub size: usize,
}

impl Room {
    pub fn is_full(&self) -> bool {
        self.turns >= FULL_TURNS || self.size >= FULL_SIZE
    }
}

/// The job as a conversation that takes over has to hear it.
fn takeover(jobs: &[String], plan: &Plan, recent: &VecDeque<String>) -> String {
    let (first, later) = jobs.split_first().map_or(("", &[][..]), |(f, l)| (f.as_str(), l));
    let later: String = later.iter().map(|l| format!("THEY LATER SAID {}\n", cut(l, 400))).collect();
    let recent: Vec<String> = recent.iter().map(|l| cut(l, 160).to_string()).collect();
    let plan = if plan.is_empty() { String::new() } else { plan.whole() };
    format!(
        "{first}\nYOU TAKE OVER this job from an earlier conversation that was full. Go on from where it stands; do not begin again.\n{later}{plan}LAST DONE\n{}",
        recent.join("\n")
    )
}

impl Worker {
    /// A job begins: nothing of the last one counts.
    pub(in crate::crew) fn new_job(&mut self, job: &str) {
        (self.track, self.plan, self.asked_back, self.plan_checked) = Default::default();
        self.jobs = vec![job.into()];
        self.show_plan()
    }
    /// What they answered to a question belongs to the same job.
    pub(in crate::crew) fn reply(&mut self, words: &str) {
        self.jobs.push(words.into())
    }
    pub(super) fn show_plan(&self) {
        let now = self.plan.now().map(|(_, s)| s.to_string()).unwrap_or_default();
        (self.team.tell)(Event::Plan { worker: self.id, done: self.plan.done(), total: self.plan.total(), now })
    }
    /// Plan and step change only what starfall holds.
    pub(super) fn keep_plan(&mut self, a: &Action) -> Result<(), String> {
        match a {
            Action::Plan(steps) => self.plan.set(steps.clone()),
            Action::Step(n, None) => self.plan.tick(*n)?,
            Action::Step(n, Some(words)) => self.plan.change(*n, words.clone())?,
            _ => return Ok(()),
        }
        self.show_plan();
        Ok(())
    }
}
