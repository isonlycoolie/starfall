//! All plans together: what is due, what was missed, and when the computer has to wake us next.
use crate::plan::{How, Plan, Run};
use crate::wall::{Wall, DAY};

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
    pub fn look(&mut self, now: Wall) -> Look {
        let mut found = Look::default();
        for p in &mut self.all {
            // The clock was wrong once and is right again: it must not sleep until then.
            if p.until.0 > now.0 + DAY {
                p.until = now
            }
            let Some(slot) = p.come(now) else { continue };
            let due = Due { id: p.id, slot };
            if now.0 - slot.0 > p.when.patience() {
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
    /// The person wants it at once. Its times stay as they are.
    pub fn begin(&mut self, id: u64, now: Wall) {
        if let Some(p) = self.get_mut(id) {
            p.runs.push(Run { slot: now, how: How::Begun, said: String::new() })
        }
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
        self.all.iter().filter_map(|p| p.next(now)).min()
    }
}
