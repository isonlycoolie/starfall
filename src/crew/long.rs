//! Jobs that take long: the plan, going round in circles, and a fresh conversation when the old one is full.
use super::{action::Action, plan::Plan, role::Role, team::*, track::*, worker::*};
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
        (&c.key, &c.name, c.state, c.disabled).hash(&mut h);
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
        self.before_job = self.report.actions;
        self.taught = false;
        self.nothing_to_prove();
        self.begin_path(job);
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
    /// Questions about what is to be expected go back once.
    pub(super) fn sends_back(&mut self) -> Option<String> {
        (!std::mem::replace(&mut self.asked_back, true)).then(|| DECIDE.into())
    }
    /// A plan with steps left is not done, once.
    pub(super) fn steps_left(&mut self) -> Option<String> {
        let open = self.plan.open();
        if open.is_empty() || std::mem::replace(&mut self.plan_checked, true) {
            return None;
        }
        let list: Vec<String> = open.iter().map(|n| n.to_string()).collect();
        Some(format!(
            "Steps {} of your plan are not ticked. Do them, or write step N done for those already done, then done.\n",
            list.join(", ")
        ))
    }
    /// What the AI is told about the circle it is in, or how the job ends.
    pub(super) fn heading(&mut self, mark: Mark) -> Result<String, Outcome> {
        match self.track.turn(mark) {
            Course::Fine => Ok(String::new()),
            Course::Warn(why) => Ok(format!("GOING IN CIRCLES: {why}. Doing it again will not help. Try another way: another control, a shortcut, the menu, see, or go back a step.\n")),
            Course::Stuck(why) => Err(Outcome::Failed(format!("starfall stopped because the work went round in circles: {why}. Say what to do differently, or do that part yourself.").into())),
        }
    }
    /// The same AI, in a fresh conversation that hears where the job stands.
    pub(super) fn hand_over(&mut self, brain: &mut Box<dyn Brain>) -> Result<String, Outcome> {
        *brain = self.team.pool.take().map_err(Outcome::Failed)?;
        self.room = Room::default();
        // The new conversation knows no ids yet.
        (self.known, self.lent) = (Known::default(), Default::default());
        self.note("a fresh conversation takes over, since the last one was full".into());
        let role = self.role.as_ref().map(Role::told).unwrap_or_default();
        let job = takeover(&self.jobs, &self.plan, &self.recent) + role.as_str();
        let text = self.brief(&job, true);
        // Its window was met by the old conversation only, so all of it is told again.
        Ok(if self.window == 0 { text } else { text + &*self.state(None, false) })
    }
    pub(super) fn remember_done(&mut self, lines: &[String]) {
        self.recent.extend(lines.iter().cloned());
        let over = self.recent.len().saturating_sub(RECENT);
        self.recent.drain(..over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversation_that_takes_over_hears_the_job_the_plan_and_the_last_steps() {
        let mut plan = Plan::default();
        plan.set(vec!["Set the tempo".into(), "Add drums".into()]);
        plan.tick(1).unwrap();
        let jobs = ["a Bongo Flava beat".to_string(), "make it slower".to_string()];
        let recent = VecDeque::from(["press \"Play\"".to_string()]);
        let told = takeover(&jobs, &plan, &recent);
        assert!(told.starts_with("a Bongo Flava beat\nYOU TAKE OVER"));
        assert!(told.contains("THEY LATER SAID make it slower\n"));
        assert!(told.contains("[x] 1. Set the tempo\n[ ] 2. Add drums\n"));
        assert!(told.ends_with("LAST DONE\npress \"Play\""));
    }
    #[test]
    fn a_conversation_is_full_by_turns_or_by_size() {
        assert!(!Room { turns: FULL_TURNS - 1, size: FULL_SIZE - 1 }.is_full());
        assert!(Room { turns: FULL_TURNS, size: 0 }.is_full());
        assert!(Room { turns: 0, size: FULL_SIZE }.is_full());
    }
}
