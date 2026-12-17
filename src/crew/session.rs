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
        Ok(Session { team, worker, brain })
    }
    /// A job, or a reply to what the last one asked.
    pub fn ask(&mut self, text: &str) -> (Outcome, Report) {
        person::clear_stop();
        let before = visible().into_iter().filter(|w| !self.team.has_owner(*w));
        *self.team.theirs.lock().unwrap() = before.collect();
        let (start, earlier) = (Instant::now(), self.worker.report);
        let outcome = self.worker.run(&mut *self.brain, text);
        let (now, helped) = (self.worker.report, self.team.helpers_report());
        let polite = now.polite - earlier.polite;
        let report = Report {
            seconds: start.elapsed().as_secs_f64() - polite,
            polite,
            actions: now.actions - earlier.actions + helped.actions,
            by_hand: now.by_hand - earlier.by_hand + helped.by_hand,
            turns: now.turns - earlier.turns,
            workers: 1 + helped.workers,
        };
        (outcome, report)
    }
}
