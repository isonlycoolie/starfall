//! One conversation with the person, like a chat. What it knows ends with it.
use super::{team::*, worker::Worker};
use crate::brain::{Brain, Pool};
use crate::hand::{person, Hand};
use crate::machine::desktop::{programs, visible};
use std::sync::Arc;
use std::time::Instant;

pub struct Session {
    team: Arc<Team>,
    worker: Worker,
    brain: Box<dyn Brain>,
    /// The last thing said to the person was a question.
    asked: bool,
}

impl Session {
    pub fn begin(
        pool: Arc<Pool>,
        hand: Hand,
        mail: Arc<Mail>,
        tell: Box<dyn Fn(Event) + Send + Sync>,
    ) -> Result<Session, String> {
        let brain = pool.take()?;
        let team = Arc::new(Team::new(hand, programs(), pool, mail, tell));
        let worker = Worker::new(1, team.clone())?;
        Ok(Session { team, worker, brain, asked: false })
    }
    /// A job, or a reply to what the last one asked. `earlier` is what an AI that is new to it must know.
    pub fn ask(&mut self, text: &str, earlier: &str) -> (Outcome, Report) {
        person::clear_stop();
        let theirs = visible().into_iter().filter(|w| !self.team.has_owner(*w));
        *self.team.theirs.lock().unwrap() = theirs.collect();
        let (start, before) = (Instant::now(), self.worker.report);
        // A reply belongs to the one who asked.
        let simple = if self.asked {
            self.team.consent.lock().unwrap().answer(text);
            None
        } else {
            self.team.consent.lock().unwrap().begin(text);
            self.worker.directly(text)
        };
        let outcome = simple.unwrap_or_else(|| self.worker.run(&mut *self.brain, &format!("{text}{earlier}")));
        self.asked = matches!(outcome, Outcome::Asks(_));
        let (now, helped) = (self.worker.report, self.team.helpers_report());
        let polite = now.polite - before.polite;
        let report = Report {
            seconds: start.elapsed().as_secs_f64() - polite,
            polite,
            actions: now.actions - before.actions + helped.actions,
            by_hand: now.by_hand - before.by_hand + helped.by_hand,
            turns: now.turns - before.turns,
            workers: 1 + helped.workers,
        };
        (outcome, report)
    }
}
