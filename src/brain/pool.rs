//! Keeps AIs started and waiting, so nobody waits for one to start.
use super::trouble::{Kind, Trouble};
use super::{program, wait, Brain, Choice, Plan};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

type Started = Result<Box<dyn Brain>, Trouble>;

/// A failure older than this says nothing about now: they may have signed in, or be online again.
const FRESH: Duration = Duration::from_secs(5);
/// It may have to try more than one copy, and more than one account.
const MOST: Duration = Duration::from_secs(150);

pub struct Pool {
    choice: Choice,
    rules: &'static str,
    ready: mpsc::Sender<(Started, Instant)>,
    waiting: Mutex<mpsc::Receiver<(Started, Instant)>>,
}

impl Pool {
    pub fn new(choice: Choice, rules: &'static str, spare: usize) -> Arc<Pool> {
        let (ready, waiting) = mpsc::channel();
        let pool = Arc::new(Pool { choice, rules, ready, waiting: Mutex::new(waiting) });
        (0..spare).for_each(|_| pool.start_one());
        pool
    }
    pub fn choice(&self) -> &Choice {
        &self.choice
    }
    fn start_one(&self) {
        let (choice, rules, ready) = (self.choice.clone(), self.rules, self.ready.clone());
        std::thread::spawn(move || {
            let started = choice.start(rules);
            let _ = ready.send((started, Instant::now()));
        });
    }
    /// A warm one, with the next already starting behind it.
    pub fn take(&self) -> Started {
        self.start_one();
        let waiting = self.waiting.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            match wait::next(&waiting, MOST, true) {
                Ok((Err(_), when)) if when.elapsed() > FRESH => self.start_one(),
                // One can end while it waits for its turn: closed by the system, or replaced by a newer version.
                Ok((mut started, _)) => {
                    if !started.as_mut().is_ok_and(|brain| brain.ended()) {
                        return started;
                    }
                    self.start_one()
                }
                Err(_) => return Err(Trouble { plan: Some(self.choice.plan), ..Trouble::new(Kind::Slow, "start") }),
            }
        }
    }
    /// After the person did something about it, what was known before does not count.
    pub fn look_again(&self) {
        if self.choice.plan != Plan::Api {
            program::look_again(self.choice.plan)
        }
    }
}
