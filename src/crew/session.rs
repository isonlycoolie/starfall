//! One conversation with the person, like a chat. What it knows ends with it.
use super::{role::Role, team::*, worker::Worker};
use crate::brain::{Brain, Pool};
use crate::hand::{person, Hand};
use crate::machine::desktop::{programs, visible};
use std::sync::Arc;
use std::time::Instant;

pub struct Session {
    team: Arc<Team>,
    worker: Worker,
    /// Taken only when it is needed: much can be done without one.
    brain: Option<Box<dyn Brain>>,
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
        let team = Arc::new(Team::new(hand, programs(), pool, mail, tell));
        let worker = Worker::new(1, team.clone())?;
        Ok(Session { team, worker, brain: None, asked: false })
    }
    /// What is being said, as far as it is known. An answer is waited for; "" if nothing came of it.
    pub fn ahead(&mut self, words: &str) {
        if words.is_empty() {
            self.worker.forget_early()
        } else if !self.asked {
            self.look_around();
            self.worker.ahead(words)
        }
    }
    /// Whose windows are whose, before anything new begins.
    fn look_around(&self) {
        person::clear_stop();
        // A program begun early may only now show its window. That one is not the person's.
        if self.worker.early.done.is_empty() {
            let theirs = visible().into_iter().filter(|w| !self.team.has_owner(*w));
            *self.team.theirs.lock().unwrap() = theirs.collect()
        }
    }
    fn think(&mut self, job: &str) -> Outcome {
        if self.brain.is_none() {
            match self.team.pool.take() {
                Ok(brain) => self.brain = Some(brain),
                Err(_) if person::gave_up() => return Outcome::Stopped,
                Err(e) => return Outcome::Failed(e),
            }
        }
        self.brain.as_mut().map_or(Outcome::Stopped, |b| self.worker.run(b, job))
    }
    /// A job, or a reply to what the last one asked. `earlier` is what an AI that is new to it must know, and `role`
    /// which of the person's agents does it.
    pub fn ask(&mut self, text: &str, earlier: &str, role: Option<&Role>) -> (Outcome, Report) {
        self.look_around();
        self.worker.work_as(role);
        let (start, before) = (Instant::now(), self.worker.report);
        // A reply belongs to the one who asked.
        let simple = if self.asked {
            self.team.consent.lock().unwrap().answer(text);
            self.worker.reply(text);
            None
        } else {
            let mut consent = self.team.consent.lock().unwrap();
            consent.begin(text, role.is_some_and(|r| r.asks));
            role.into_iter().for_each(|r| consent.works_as(r));
            drop(consent);
            self.worker.new_job(text);
            self.worker.directly(text)
        };
        if simple.is_none() && !self.asked {
            self.worker.walk_path()
        }
        let outcome = simple.unwrap_or_else(|| {
            let role = self.worker.introduce();
            self.think(&format!("{text}{earlier}{role}"))
        });
        self.asked = matches!(outcome, Outcome::Asks(_));
        // The administrator helper lasts for one job.
        if !self.asked {
            crate::machine::high::lower()
        }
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
