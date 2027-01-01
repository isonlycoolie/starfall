//! A way that is known: what a job took the last time, done again without asking the AI at each step. It goes on only
//! as long as every window says exactly what it said then. From the first difference on the AI decides again, and it
//! always has the last word on what came of it. Kept in memory until starfall ends, never written down.
use super::{action::Action, action::Target, aim::pick, consent::risk_of, team::Event, words::in_words, worker::*};
use crate::feed::Reading;
use crate::hand::person;
use crate::machine::desktop::pid;
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::time::Instant;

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
    // Only in the trials: what it said, to see what differs.
    if let Some(mut f) = std::env::var("STARFALL_SAYS")
        .ok()
        .and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok())
    {
        use std::io::Write;
        let _ = writeln!(f, "== {}", h.finish());
        r.controls.iter().filter(|c| !c.name.contains("ntry ")).for_each(|c| {
            let _ = writeln!(
                f,
                "{} {:?} {:?} {} {}",
                c.kind.word(),
                c.name,
                c.value.chars().take(60).collect::<String>(),
                c.state,
                c.disabled
            );
        });
    }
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

impl Worker {
    /// The same step for another time, or nothing if it only made sense now.
    fn again(&self, a: &Action) -> Option<Action> {
        let job = &self.path.job;
        let named = |t: &Target| -> Option<Target> {
            let name = match t {
                Target::Name(n) => n.clone(),
                Target::Id(id) => {
                    let (c, r) = (self.known.get(*id)?, self.eye.latest()?);
                    // Only if the name leads to this one and no other.
                    pick(&r.controls, &c.name).filter(|found| found.key == c.key && !c.name.is_empty())?.name
                }
                _ => return None,
            };
            lasts(job, &name).then_some(Target::Name(name))
        };
        Some(match a {
            Action::Press(t) => Action::Press(named(t)?),
            Action::Double(t) => Action::Double(named(t)?),
            Action::Right(t) => Action::Right(named(t)?),
            Action::Hover(t) => Action::Hover(named(t)?),
            Action::Check(t, on) => Action::Check(named(t)?, *on),
            Action::Pick(t, option) if lasts(job, option) => Action::Pick(named(t)?, option.clone()),
            Action::Set(t, text) if theirs(job, text) => Action::Set(named(t)?, text.clone()),
            Action::Expect(t, value) => Action::Expect(named(t)?, value.clone()),
            Action::Type(text) if theirs(job, text) => a.clone(),
            Action::Key(combo) if !combo.to_lowercase().contains("del") => a.clone(),
            Action::Open(_) | Action::Use(_) | Action::Scroll(_) | Action::ScrollTo(None, _) => a.clone(),
            Action::Pause(_) | Action::Exactly(_) | Action::Wait(..) | Action::Gone(..) => a.clone(),
            _ => return None,
        })
    }

    /// Only a job that begins with nothing open of its own begins the same way the next time.
    pub(super) fn begin_path(&mut self, job: &str) {
        let role = self.role.as_ref().map(|r| r.told()).unwrap_or_default();
        let over = self.window != 0 || self.id != 1;
        self.path = Path { job: format!("{}\n{role}", job.trim()), now: Some(vec![]), over, ..Path::default() }
    }
    /// What is about to be done. To be asked before it is, while its window still is as the AI saw it.
    pub(super) fn step_of_path(&self, line: &str, a: &Action) -> Option<(String, Action)> {
        if self.path.over {
            return None;
        }
        self.again(a).map(|a| (line.to_string(), a))
    }
    pub(super) fn add_step(&mut self, step: Option<(String, Action)>) {
        match (step, self.path.now.as_mut()) {
            (Some(s), Some(now)) => now.push(s),
            _ => self.path.now = None,
        }
    }
    /// A turn is over. `plainly`: all of it held, and the AI goes on by what its window says and nothing else.
    pub(super) fn end_stage(&mut self, plainly: bool) {
        let path = &mut self.path;
        let acts = path.now.replace(vec![]);
        match acts.filter(|_| !path.over) {
            Some(acts) => path.stages.push(Stage { sees: path.told, acts }),
            None => path.over = true,
        }
        path.over |= !plainly
    }
    /// The job is done: this is how. One that took a single turn cannot get shorter.
    pub(super) fn keep_path(&mut self) {
        let path = std::mem::take(&mut self.path);
        if path.stages.iter().filter(|s| !s.acts.is_empty()).count() > 1 {
            ways(|all| {
                all.retain(|(job, _)| *job != path.job);
                all.push_back((path.job, path.stages));
                if all.len() > KEPT {
                    all.pop_front();
                }
            })
        }
    }

    /// Goes the way the same job took before, as far as everything is as it was. The AI hears what was done.
    pub(in crate::crew) fn walk_path(&mut self) {
        if self.path.over {
            return;
        }
        let Some(stages) = ways(|all| all.iter().find(|(job, _)| *job == self.path.job).map(|(_, s)| s.clone())) else {
            return;
        };
        let (mut done, mut stopped) = (vec![], false);
        'all: for stage in &stages {
            if !self.comes_to(stage.sees) {
                stopped = true;
                break;
            }
            for (line, a) in &stage.acts {
                let words = in_words(a, &self.known);
                (self.team.tell)(Event::Step { worker: self.id, line: line.clone(), words });
                if person::stopped() || self.perform(line, a).is_err() {
                    // Whatever held it up, a question too, comes up again when the AI gets there.
                    (self.needs_yes, stopped) = (None, true);
                    break 'all;
                }
                done.push(line.clone())
            }
        }
        self.release();
        (self.spare, self.patient) = (None, None);
        self.note(format!(
            "a known way: {} steps done, {}",
            done.len(),
            if stopped { "then it differed" } else { "all of it" }
        ));
        if !done.is_empty() {
            self.meanwhile += &format!(
                "ALREADY DONE without you, as the last time they asked for exactly this:\n{}\nLook at what came of it, and go on from there.\n",
                done.join("\n")
            )
        }
        // Another way will be found now, and that one is kept.
        if stopped {
            ways(|all| all.retain(|(job, _)| *job != self.path.job))
        }
        self.path.over = true
    }
    /// Does its window say what it said then? It is waited for as long as it was the last time, and no longer than it
    /// takes to come.
    fn comes_to(&mut self, sees: Option<u64>) -> bool {
        let Some(wanted) = sees else { return self.window == 0 };
        if self.window == 0 && self.coming.is_some() {
            until(8000, || {
                self.follow();
                self.window != 0 || person::stopped()
            });
        }
        // If it looks as it did before, nobody can tell whether it has reacted yet.
        let same = self.before.as_ref().is_some_and(|b| b.window == self.window && says(b) == wanted);
        if same {
            self.rest()
        }
        let end = self.spare.take().map_or_else(Instant::now, |s| s.until);
        while !same && self.window != 0 && Instant::now() < end && !person::stopped() {
            let heard = person::changes(pid(self.window));
            let Some(r) = self.eye.since(self.window, Instant::now()) else { return false };
            if !r.partial && says(&r) == wanted {
                return self.all_landed(&r);
            }
            nap((r.took.as_millis() as u64 / 2).clamp(5, 60));
            person::await_change(pid(self.window), heard, 100);
            self.follow()
        }
        self.window != 0 && self.settled().is_some_and(|r| says(&r) == wanted && self.all_landed(&r))
    }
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
