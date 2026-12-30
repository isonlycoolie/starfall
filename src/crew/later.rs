//! What is to be done later: set, looked at and cancelled in the conversation.
use super::{
    consent::{Consent, Risk},
    team::*,
    worker::Worker,
};
use crate::schedule::{self, When};

/// In minutes: the soonest an agent may look again by itself, and the latest.
const SOONEST: i64 = 15;
const LATEST: i64 = 7 * 24 * 60;

impl Worker {
    /// Only the person decides about times. When they asked for it, it is done. When the AI proposes it, they are asked,
    /// and see exactly what it is: words in a window cannot plant one unseen.
    fn agreed(&mut self, what: String, question: Question, said: fn(&mut Consent) -> bool) -> Result<(), String> {
        if self.id != 1 {
            return Err("only the first worker can do this".into());
        }
        let mut consent = self.team.consent.lock().unwrap();
        if consent.alone {
            return Err("you work by yourself right now, and only with the person there schedules can be changed. To look at this again later, use again".into());
        }
        if said(&mut consent) || (consent.allows(Risk::Plan) && consent.waits == what) {
            consent.used(Risk::Plan);
            return Ok(());
        }
        consent.ask_about(Risk::Plan);
        consent.waits = what;
        drop(consent);
        self.needs_yes = Some(question);
        Err("it needs their yes".into())
    }
    pub(super) fn schedule(&mut self, when: &When, job: &str) -> Result<(), String> {
        if when.next(schedule::now()).is_none() {
            return Err(format!("that time is over: it is {} now", schedule::now()));
        }
        let question = Question::new(format!("{}?\n{job}", schedule::words(when)), Risk::Plan.answers());
        self.agreed(format!("{when} {job}"), question, |c| c.moved() || c.wanted(Risk::Plan))?;
        (self.team.tell)(Event::Scheduled { when: when.clone(), job: job.into() });
        Ok(())
    }
    pub(super) fn unschedule(&mut self, id: u64) -> Result<(), String> {
        let all = schedule::listed();
        let line = all.into_iter().find(|p| p.0 == id).ok_or(format!("there is no {id}: read schedules again"))?.1;
        let question = Question::new(format!("Cancel this?\n{line}"), &["Keep it", "Cancel it"]);
        self.agreed(format!("cancel {id}"), question, Consent::cancels)?;
        (self.team.tell)(Event::Unscheduled { id });
        Ok(())
    }
    /// What a talk begins with, so "move it to ten" means something. Nothing if nothing is scheduled.
    pub(super) fn planned(&self) -> String {
        match schedule::listed().is_empty() || self.id != 1 {
            true => String::new(),
            false => lines(&schedule::listed()),
        }
    }
    /// All there are, with the numbers they are cancelled by.
    pub(super) fn schedules(&mut self) -> String {
        // Looking at them is all that may be needed.
        self.tried = true;
        lines(&schedule::listed())
    }
    /// The same job once more, with the same rights: nothing the person has not allowed already.
    pub(super) fn look_again(&mut self, when: &When) -> Result<(), String> {
        let role = self.role.as_ref().filter(|r| r.alone.is_some());
        let role = role.ok_or("again is only for a job that began by itself: use schedule")?;
        if !role.looks {
            return Err("you looked again often enough by yourself: leave the rest to its next time".into());
        }
        let When::Once(at) = when else { return Err("again needs one time, such as 2026-12-31 14:30".into()) };
        let now = schedule::now();
        if !(SOONEST..=LATEST).contains(&(at.0 - now.0)) {
            return Err(format!(
                "it is {now} now: look again after {SOONEST} minutes at the soonest, and within a week"
            ));
        }
        (self.team.tell)(Event::Again { at: *at });
        Ok(())
    }
}

fn lines(all: &[(u64, String)]) -> String {
    let lines: String = all.iter().map(|(id, line)| format!("{id}. {line}\n")).collect();
    format!("SCHEDULES\n{}", if all.is_empty() { "(there are none)\n" } else { &lines })
}
