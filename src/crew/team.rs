//! What the workers of one conversation share.
use super::worker::Worker;
use crate::brain::Pool;
use crate::desktop::{Program, Window};
use crate::hand::{person, Hand};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What happens while a job runs, for whoever shows it.
pub enum Event {
    /// An action begins, in the AI's words.
    Step { worker: usize, line: String },
    /// Something the bridge noticed.
    Note { worker: usize, text: String },
    /// What the AI was told, and how long its first word took.
    Turn { worker: usize, told: String, thought: Duration, read: Duration },
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Done(String),
    /// Only the person can go on from here. Their reply continues the same conversation.
    Asks(String),
    Failed(String),
    Stopped,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Report {
    pub seconds: f64,
    /// Spent waiting for the person to let go of the mouse. Not in `seconds`.
    pub polite: f64,
    pub actions: usize,
    /// What a person's hands would have needed.
    pub by_hand: f64,
    pub turns: usize,
    pub workers: usize,
}

#[derive(Default)]
struct Helpers {
    started: usize,
    answers: Vec<String>,
    report: Report,
}

pub struct Team {
    pub programs: Vec<Program>,
    pub pool: Arc<Pool>,
    pub tell: Box<dyn Fn(Event) + Send + Sync>,
    /// Empty while a worker holds it.
    hand: Mutex<Option<Hand>>,
    free: Condvar,
    /// Workers that want the hand right now.
    queue: AtomicUsize,
    /// Windows the person had open before the job.
    pub theirs: Mutex<HashSet<Window>>,
    /// Which worker each window belongs to.
    owner: Mutex<HashMap<Window, usize>>,
    helpers: Mutex<Helpers>,
    bell: Condvar,
}

impl Team {
    pub fn new(hand: Hand, programs: Vec<Program>, pool: Arc<Pool>, tell: Box<dyn Fn(Event) + Send + Sync>) -> Team {
        let (theirs, owner) = Default::default();
        let (queue, helpers, bell, free) = Default::default();
        Team { programs, pool, tell, hand: Mutex::new(Some(hand)), free, queue, theirs, owner, helpers, bell }
    }
    pub fn take_hand(&self) -> Hand {
        self.queue.fetch_add(1, SeqCst);
        let mut place = self.hand.lock().unwrap();
        let hand = loop {
            if let Some(h) = place.take() {
                break h;
            }
            place = self.free.wait(place).unwrap()
        };
        self.queue.fetch_sub(1, SeqCst);
        hand
    }
    pub fn give_back(&self, hand: Hand) {
        *self.hand.lock().unwrap() = Some(hand);
        self.free.notify_one()
    }
    pub fn someone_needs_the_hand(&self) -> bool {
        self.queue.load(SeqCst) > 0
    }
    /// Is this window another worker's?
    pub fn belongs_to_another(&self, w: Window, me: usize) -> bool {
        self.owner.lock().unwrap().get(&w).is_some_and(|o| *o != me)
    }
    pub fn claim(&self, w: Window, me: usize) {
        if w != 0 {
            self.owner.lock().unwrap().entry(w).or_insert(me);
        }
    }
    pub fn has_owner(&self, w: Window) -> bool {
        self.owner.lock().unwrap().contains_key(&w)
    }
}
