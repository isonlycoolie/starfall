//! What the workers of one conversation share.
use super::consent::Consent;
use super::teach::Shown;
use super::worker::Worker;
use crate::brain::{Kind, Pool, Trouble};
use crate::hand::{person, Hand};
use crate::machine::desktop::{Program, Window};
use crate::schedule::{Wall, When};
use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What happens while a job runs, for whoever shows it.
pub enum Event {
    /// An action begins: the AI's own line, and the same in plain words.
    Step { worker: usize, line: String, words: String },
    /// Something the bridge noticed.
    Note { worker: usize, text: String },
    /// What the AI was told, and how long its first word took.
    Turn { worker: usize, told: String, thought: Duration, read: Duration },
    /// How far a long job is: steps done of all, and the one it is on.
    Plan { worker: usize, done: usize, total: usize, now: String },
    /// The person agreed that this is done at that time.
    Scheduled { when: When, job: String },
    /// And that this one is not done any more.
    Unscheduled { id: u64 },
    /// An agent at work by itself wants to look again then.
    Again { at: Wall },
    /// A mark on the screen, or none any more.
    Show(Option<Shown>),
    /// The board is to open, beside this window if there is one.
    Board { beside: Option<Window>, title: String },
    /// An agent keeps, changes or forgets a line about the person; and all it knows now.
    Learned { line: String, notes: Vec<String> },
}

/// What only the person can answer. There may be answers to press: the one that is advised stands last.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Question {
    pub text: String,
    pub answers: Vec<String>,
}

impl Question {
    pub fn new(text: impl Into<String>, answers: &[&str]) -> Question {
        Question { text: text.into(), answers: answers.iter().map(|a| a.to_string()).collect() }
    }
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Done(String),
    /// Only the person can go on from here. Their reply continues the same conversation.
    Asks(Question),
    Failed(Trouble),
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
    pub mail: Arc<Mail>,
    /// What the person agreed to. It counts for every worker.
    pub(super) consent: Mutex<Consent>,
}

/// What the person says while the work goes on.
#[derive(Default)]
pub struct Mail(Mutex<Vec<String>>);

impl Mail {
    pub fn put(&self, words: String) {
        self.0.lock().unwrap().push(words);
        person::interrupt(true)
    }
    pub fn take(&self) -> Vec<String> {
        let mut all = self.0.lock().unwrap();
        person::interrupt(false);
        std::mem::take(&mut *all)
    }
}

impl Team {
    pub fn new(
        hand: Hand,
        programs: Vec<Program>,
        pool: Arc<Pool>,
        mail: Arc<Mail>,
        tell: Box<dyn Fn(Event) + Send + Sync>,
    ) -> Team {
        let (theirs, owner) = Default::default();
        let (queue, helpers, bell, free, consent) = Default::default();
        Team {
            programs,
            pool,
            tell,
            hand: Mutex::new(Some(hand)),
            free,
            queue,
            theirs,
            owner,
            helpers,
            bell,
            mail,
            consent,
        }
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
    pub fn belongs_to(&self, w: Window, me: usize) -> bool {
        self.owner.lock().unwrap().get(&w) == Some(&me)
    }
    pub fn claim(&self, w: Window, me: usize) {
        if w != 0 {
            self.owner.lock().unwrap().entry(w).or_insert(me);
        }
    }
    pub fn has_owner(&self, w: Window) -> bool {
        self.owner.lock().unwrap().contains_key(&w)
    }

    /// Gives a job to another worker, with its own conversation and window.
    pub fn start_helper(self: &Arc<Team>, job: String) {
        let team = self.clone();
        let id = {
            let mut h = team.helpers.lock().unwrap();
            h.started += 1;
            h.started + 1
        };
        std::thread::spawn(move || {
            let start = Instant::now();
            let work = || match (team.pool.take(), Worker::new(id, team.clone())) {
                (Ok(mut brain), Ok(mut w)) => (w.run(&mut brain, &job), w.report),
                (Err(e), _) => (Outcome::Failed(e), Report::default()),
                (_, Err(e)) => (Outcome::Failed(e.into()), Report::default()),
            };
            // Someone waits for its answer, whatever happens to it.
            let broke = |_| (Outcome::Failed(Trouble::new(Kind::Crashed, "helper")), Report::default());
            let (outcome, report) = catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(broke);
            let said = match outcome {
                Outcome::Done(x) => x,
                Outcome::Asks(x) => format!("needs the person: {}", x.text),
                Outcome::Failed(x) => format!("could not: {x}"),
                Outcome::Stopped => "was stopped".into(),
            };
            team.owner.lock().unwrap().retain(|_, o| *o != id); // its windows are free again
            let mut h = team.helpers.lock().unwrap();
            h.answers.push(format!("WORKER on {job:?} says: {said} ({:.0} s)", start.elapsed().as_secs_f64()));
            h.report.by_hand += report.by_hand;
            h.report.actions += report.actions;
            h.report.workers += 1;
            team.bell.notify_all();
        });
    }
    /// Waits for `count` helpers and returns what they found.
    pub fn answers(&self, count: usize) -> String {
        let mut h = self.helpers.lock().unwrap();
        while h.answers.len() < count && !person::stopped() {
            h = self.bell.wait_timeout(h, Duration::from_millis(100)).unwrap().0
        }
        h.answers.drain(..).collect::<Vec<_>>().join("\n") + "\nAll workers have finished.\n"
    }
    /// What the helpers did since the last time this was asked.
    pub fn helpers_report(&self) -> Report {
        std::mem::take(&mut self.helpers.lock().unwrap().report)
    }
}
