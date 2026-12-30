//! One thing an agent does by itself, and how it went.
use crate::wall::Wall;
use crate::when::When;

/// So many runs back are kept.
const KEPT: usize = 30;
/// After so many that failed one after the other it rests until the person has looked.
const FAILS: usize = 3;
/// So many looks in a row an agent may set for itself. Then it waits for a time the person set.
const LOOKS: u8 = 10;

/// What it may do while nobody is there to say yes. Only the person gives this, never the AI. At first: nothing.
/// Money has limits of its own, for all agents.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct May {
    pub send: bool,
    pub delete: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// It works.
    Begun,
    /// The computer or starfall went off in the middle.
    Cut,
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
    /// What came of it. While it works: the step it is on.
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
    /// So many looks it set for itself since the last time the person set.
    pub looks: u8,
    /// When it last stood in line behind other work. That is not its fault, so the time does not count as late.
    pub(crate) waited: Option<Wall>,
    /// The newest last.
    pub runs: Vec<Run>,
}

impl Plan {
    /// Times before `now` are not its business.
    pub fn new(agent: u64, job: &str, when: When, now: Wall) -> Plan {
        let (id, may, again, looks, waited, runs) = Default::default();
        let job = job.trim().into();
        Plan { id, agent, job, when, on: true, asks: false, may, until: now, again, looks, waited, runs }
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
        if self.again != Some(slot) {
            self.looks = 0
        }
        self.waited = None;
        self.until = self.until.max(slot);
        self.again = self.again.filter(|t| *t > slot);
        self.runs.push(Run { slot, how, said: String::new() });
        let over = self.runs.len().saturating_sub(KEPT);
        self.runs.drain(..over);
        // What was for one time is over, unless it comes again.
        self.on = self.again.is_some() || self.when.next(self.until).is_some()
    }
    /// How late it is, without the time it stood in line.
    pub(crate) fn late(&self, slot: Wall, now: Wall) -> i64 {
        now.0 - self.waited.map_or(slot, |w| w.max(slot)).0
    }
    /// What is for one time is off once it has begun. Anything else that is off was switched off by the person.
    fn is_wanted(&self) -> bool {
        self.on || matches!(self.when, When::Once(_))
    }
    /// It wants to look again at this time. False if it did so often enough by itself.
    pub(crate) fn look_again(&mut self, at: Wall) -> bool {
        let may = self.may_look_again();
        if may {
            (self.again, self.on) = (Some(at), true);
            self.looks += 1
        }
        may
    }
    pub fn may_look_again(&self) -> bool {
        self.looks < LOOKS && self.is_wanted()
    }
    /// It was at work when everything went off. Once, and only while it is not too late, it goes on by itself.
    pub(crate) fn cut_off(&mut self, now: Wall) -> bool {
        let before = self.runs.iter().rev().nth(1).is_some_and(|r| r.how == How::Cut);
        let Some(run) = self.runs.last_mut().filter(|r| r.how == How::Begun) else { return false };
        run.how = How::Cut;
        // What comes often comes again soon anyway.
        let often = matches!(self.when, When::Every { .. });
        if !before && !often && now.0 - run.slot.0 <= self.when.patience() && self.is_wanted() {
            (self.again, self.on) = (Some(now), true)
        }
        true
    }
    /// The run before this one was cut off: the step it was on, if it said one.
    pub fn after_cut(&self) -> Option<&str> {
        self.runs.iter().rev().nth(1).filter(|r| r.how == How::Cut).map(|r| r.said.as_str())
    }
    /// It was for one time, and nothing about it needs the person any more.
    pub(crate) fn is_over(&self) -> bool {
        let well = |r: &Run| matches!(r.how, How::Done | How::Skipped | How::Stopped);
        matches!(self.when, When::Once(_)) && !self.on && self.runs.last().is_some_and(well)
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
