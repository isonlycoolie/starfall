//! One thing an agent does by itself, and how it went.
use crate::wall::Wall;
use crate::when::When;

/// So many runs back are kept.
const KEPT: usize = 30;
/// After so many that failed one after the other it rests until the person has looked.
const FAILS: usize = 3;

/// What it may do while nobody is there to say yes. Only the person gives this, never the AI. At first: nothing.
/// Money has limits of its own, for all agents.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct May {
    pub send: bool,
    pub delete: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// It works, or the computer went off in the middle.
    Begun,
    Done,
    /// It needs an answer that only the person has.
    Asks,
    Failed,
    /// The person said no, or did not answer.
    Skipped,
    /// They ended it in the middle.
    Stopped,
    /// The computer was off or busy for too long.
    Missed,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Run {
    /// The time it was for.
    pub slot: Wall,
    pub how: How,
    pub said: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Plan {
    pub id: u64,
    /// Which of the person's agents. 0 is starfall itself.
    pub agent: u64,
    pub job: String,
    pub when: When,
    pub on: bool,
    /// It waits for a yes before each run. Otherwise it only says that it begins.
    pub asks: bool,
    pub may: May,
    /// Up to here every time was taken or let go. It never goes back, so nothing is done twice.
    pub until: Wall,
    /// One more time, because the person said later or the agent wants to look again.
    pub again: Option<Wall>,
    /// The newest last.
    pub runs: Vec<Run>,
}

impl Plan {
    /// Times before `now` are not its business.
    pub fn new(agent: u64, job: &str, when: When, now: Wall) -> Plan {
        let (id, may, again, runs) = Default::default();
        Plan { id, agent, job: job.trim().into(), when, on: true, asks: false, may, until: now, again, runs }
    }
    /// When it works next.
    pub fn next(&self, now: Wall) -> Option<Wall> {
        let usual = self.when.next(now.max(self.until));
        [usual, self.again].into_iter().flatten().min().filter(|_| self.on)
    }
    /// The time that has come and was not taken yet. Of several only the last: they are not made up for.
    pub(crate) fn come(&self, now: Wall) -> Option<Wall> {
        let usual = self.when.last(now).filter(|t| *t > self.until);
        [usual, self.again.filter(|t| *t <= now)].into_iter().flatten().max().filter(|_| self.on)
    }
    pub(crate) fn take(&mut self, slot: Wall, how: How) {
        self.until = self.until.max(slot);
        self.again = self.again.filter(|t| *t > slot);
        self.runs.push(Run { slot, how, said: String::new() });
        let over = self.runs.len().saturating_sub(KEPT);
        self.runs.drain(..over);
        // What was for one time is over, unless it comes again.
        self.on = self.again.is_some() || self.when.next(self.until).is_some()
    }
    /// How the last run went. False if it rests now, because it only fails.
    pub fn ended(&mut self, how: How, said: &str) -> bool {
        if let Some(run) = self.runs.last_mut() {
            (run.how, run.said) = (how, said.into())
        }
        let rests = self.only_fails();
        self.on &= !rests;
        !rests
    }
    /// Until the person has looked.
    pub fn only_fails(&self) -> bool {
        self.runs.iter().rev().take_while(|r| r.how == How::Failed).count() >= FAILS
    }
}
