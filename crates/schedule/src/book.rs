//! All plans together: what is due, what was missed, and when the computer has to wake us next.
use crate::plan::{How, Plan};
use crate::wall::{Wall, DAY};

/// While one works, the system is to look after it this many minutes later: if everything went off meanwhile, that is
/// what starts starfall again.
pub const GUARD: i64 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Due {
    pub id: u64,
    pub slot: Wall,
}

/// What a look at the clock found.
#[derive(Default, PartialEq, Debug)]
pub struct Look {
    /// The one that waits longest first. There is one pointer, so they work one after the other.
    pub due: Vec<Due>,
    /// Too late now. They are written down already.
    pub missed: Vec<Due>,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Book {
    pub all: Vec<Plan>,
}

impl Book {
    pub fn add(&mut self, mut plan: Plan) -> u64 {
        plan.id = self.all.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let id = plan.id;
        self.all.push(plan);
        id
    }
    pub fn get(&self, id: u64) -> Option<&Plan> {
        self.all.iter().find(|p| p.id == id)
    }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Plan> {
        self.all.iter_mut().find(|p| p.id == id)
    }
    /// An agent that is gone does nothing any more.
    pub fn forget_agent(&mut self, agent: u64) {
        self.all.retain(|p| p.agent != agent)
    }
    /// `busy`: something else is being done right now, so whoever is due stands in line.
    pub fn look(&mut self, now: Wall, busy: bool) -> Look {
        let mut found = Look::default();
        for p in &mut self.all {
            // The clock was wrong once and is right again: it must not sleep until then.
            if p.until.0 > now.0 + DAY {
                p.until = now
            }
            let Some(slot) = p.come(now) else { continue };
            let due = Due { id: p.id, slot };
            let late = p.late(slot, now) > p.when.patience();
            if busy && !late {
                p.waited = Some(now)
            }
            if late {
                p.take(slot, How::Missed);
                found.missed.push(due)
            } else {
                found.due.push(due)
            }
        }
        found.due.sort_by_key(|d| (d.slot, d.id));
        found
    }
    /// Its time is taken. Write the book down before the work begins: if the computer goes off in the middle, a
    /// trade is not made twice. False if it was taken already.
    pub fn take(&mut self, due: Due) -> bool {
        self.settle(due, How::Begun)
    }
    /// The person did not want it this time.
    pub fn skip(&mut self, due: Due) -> bool {
        self.settle(due, How::Skipped)
    }
    /// Not now, but at this time. It is no run.
    pub fn later(&mut self, due: Due, to: Wall) {
        if !self.skip(due) {
            return;
        }
        if let Some(p) = self.get_mut(due.id) {
            p.runs.pop();
            (p.again, p.on) = (Some(to), true)
        }
    }
    /// starfall has just started: whatever was at work then was cut off. True if there was something.
    pub fn recover(&mut self, now: Wall) -> bool {
        self.all.iter_mut().filter(|p| p.runs.last().is_some_and(|r| r.how == How::Begun)).fold(false, |any, p| {
            let cut = p.cut_off(now);
            any || cut
        })
    }
    /// The step the one at work is on, so that it can go on from there. False if nothing changed.
    pub fn reached(&mut self, id: u64, step: &str) -> bool {
        let run = self.get_mut(id).and_then(|p| p.runs.last_mut()).filter(|r| r.how == How::Begun && r.said != step);
        run.map(|r| r.said = step.into()).is_some()
    }
    /// An agent at work wants to look at the same thing again. False if it may not.
    pub fn look_again(&mut self, id: u64, at: Wall) -> bool {
        self.get_mut(id).is_some_and(|p| p.look_again(at))
    }
    /// What was for one time and went well does not stay in the list.
    pub fn forget_what_is_over(&mut self) {
        self.all.retain(|p| !p.is_over())
    }
    fn settle(&mut self, due: Due, how: How) -> bool {
        let Some(p) = self.get_mut(due.id) else { return false };
        let waits = p.come(due.slot) == Some(due.slot);
        if waits {
            p.take(due.slot, how)
        }
        waits
    }
    /// The one time the system has to wake us for. It is set anew after every change and every run.
    pub fn alarm(&self, now: Wall) -> Option<Wall> {
        let works = self.all.iter().any(|p| p.runs.last().is_some_and(|r| r.how == How::Begun));
        let guard = works.then_some(Wall(now.0 + GUARD));
        self.all.iter().filter_map(|p| p.next(now)).chain(guard).min()
    }
}
