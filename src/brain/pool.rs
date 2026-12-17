//! Keeps AIs started and waiting, so nobody waits for one to start.
use super::{Brain, Choice};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

type Started = Result<Box<dyn Brain>, String>;

pub struct Pool {
    choice: Choice,
    rules: &'static str,
    ready: mpsc::Sender<Started>,
    waiting: Mutex<mpsc::Receiver<Started>>,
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
        std::thread::spawn(move || ready.send(choice.start(rules)));
    }
    /// A warm one, with the next already starting behind it.
    pub fn take(&self) -> Started {
        self.start_one();
        let first = self.waiting.lock().unwrap().recv_timeout(Duration::from_secs(30));
        first.unwrap_or_else(|_| Err("the AI took too long to start".into()))
    }
}
