//! The thread that does the work, so the window never waits.
use crate::brain::{Choice, Kind, Pool, Trouble};
use crate::crew::{Event, Mail, Outcome, Report, Session, RULES};
use crate::hand::{person, Hand};
use crate::machine::Point;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::Duration;

/// How long the pointer takes to cross the screen.
const GLIDE: Duration = Duration::from_millis(12);

enum Order {
    Ask(usize, String),
    Ahead(String),
    StartOver,
    /// Also if nothing about it changed: the person did something to make it work.
    Use(Choice, bool),
}

/// Each belongs to a question, by its number.
pub enum News {
    Begun(usize),
    Step(usize, String),
    Ended(usize, Outcome, Report),
}

type Tell = Arc<dyn Fn(News) + Send + Sync>;
type OnMove = Arc<dyn Fn(Point, Point) + Send + Sync>;

#[derive(Clone)]
pub struct Engine {
    orders: mpsc::Sender<Order>,
    mail: Arc<Mail>,
    /// The only question that still counts.
    wanted: Arc<AtomicUsize>,
}

impl Engine {
    pub fn start(choice: Choice, tell: Tell, on_move: OnMove) -> Engine {
        let (send, orders) = mpsc::channel();
        let mail = Arc::<Mail>::default();
        let (theirs, wanted) = (mail.clone(), Arc::<AtomicUsize>::default());
        let counts = wanted.clone();
        std::thread::spawn(move || work(orders, choice, theirs, counts, tell, on_move));
        Engine { orders: send, mail, wanted }
    }
    pub fn ask(&self, number: usize, words: String) {
        self.wanted.store(number, SeqCst);
        let _ = self.orders.send(Order::Ask(number, words));
    }
    /// They do not want it any more, also if it has not begun.
    pub fn forget(&self) {
        self.wanted.store(0, SeqCst)
    }
    /// What is being said right now. What is safe may begin before the sentence is over.
    pub fn ahead(&self, words: String) {
        let _ = self.orders.send(Order::Ahead(words));
    }
    /// Something more while it is still working.
    pub fn add(&self, words: String) {
        self.mail.put(words)
    }
    /// Forgets the conversation.
    pub fn start_over(&self) {
        let _ = self.orders.send(Order::StartOver);
    }
    pub fn choose(&self, choice: Choice) {
        let _ = self.orders.send(Order::Use(choice, false));
    }
    /// Starts the AI again, after the person did something to make it work.
    pub fn renew(&self, choice: Choice) {
        let _ = self.orders.send(Order::Use(choice, true));
    }
}

/// A new AI in the middle of a conversation is told how it went so far.
fn recall(past: &[(String, String)]) -> String {
    if past.is_empty() {
        return String::new();
    }
    let line = |(asked, said): &(String, String)| format!("they: {asked}\nyou: {said}\n");
    let recent = &past[past.len().saturating_sub(12)..];
    format!("\nEARLIER IN THIS CONVERSATION\n{}", recent.iter().map(line).collect::<String>())
}

/// What does the work, for as long as nothing in it breaks.
struct Work {
    pool: Arc<Pool>,
    mail: Arc<Mail>,
    tell: Tell,
    on_move: OnMove,
    asked: Arc<AtomicUsize>,
    wanted: Arc<AtomicUsize>,
    session: Option<Session>,
    past: Vec<(String, String)>,
    /// The AI does not know the past yet.
    fresh: bool,
}

/// Whatever breaks inside of it ends only what was asked, not starfall.
fn safely<T>(act: impl FnOnce() -> T) -> Result<T, Trouble> {
    catch_unwind(AssertUnwindSafe(act)).map_err(|e| {
        let words = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string()));
        Trouble::new(Kind::Crashed, words.unwrap_or_default())
    })
}

impl Work {
    fn begin(&mut self) -> Result<(), Trouble> {
        let mut hand = Hand::new(GLIDE)?;
        let on_move = self.on_move.clone();
        hand.on_move = Some(Box::new(move |from, to| on_move(from, to)));
        let (tell, asked) = (tell.clone(), asked.clone());
        let steps = move |e: Event| {
            if let Event::Step { words, .. } = e {
                tell(News::Step(asked.load(SeqCst), words))
            }
        };
        Session::begin(pool.clone(), hand, mail.clone(), Box::new(steps))
    };
    // Ready before the first question, not because of it.
    let mut session = Some(begin(&pool));
    let (mut past, mut fresh) = (vec![], true);
    for order in orders {
        match order {
            Order::Ask(number, words) => {
                asked.store(number, SeqCst);
                let mut current = session.take().filter(Result::is_ok).unwrap_or_else(|| begin(&pool));
                let mut asking = words.clone();
                let (outcome, report) = loop {
                    let earlier = if fresh { recall(&past) } else { String::new() };
                    let ended = match &mut current {
                        Ok(s) => s.ask(&asking, &earlier),
                        Err(e) => (Outcome::Failed(e.clone()), Report::default()),
                    };
                    // What was done without the AI is still news to it.
                    fresh &= ended.1.turns == 0;
                    // Said at the very moment it finished.
                    let late = mail.take();
                    if late.is_empty() || matches!(ended.0, Outcome::Stopped | Outcome::Failed(_)) {
                        break ended;
                    }
                    asking = late.join("\n")
                };
                let said = match &outcome {
                    Outcome::Done(x) | Outcome::Asks(x) | Outcome::Failed(x) => x.clone(),
                    Outcome::Stopped => "(they stopped you)".into(),
                };
                past.push((words, said));
                // An AI that is gone cannot go on; the next question starts a new conversation.
                let usable = !matches!(outcome, Outcome::Failed(_));
                fresh |= !usable;
                session = usable.then_some(current);
                tell(News::Ended(number, outcome, report));
            }
            Order::Ahead(words) => {
                if let Some(Ok(s)) = &mut session {
                    s.ahead(&words)
                }
            }
            Order::StartOver => {
                (past, fresh) = (vec![], true);
                drop(session.take());
                session = Some(begin(&pool))
            }
            Order::Use(choice) => {
                if *pool.choice() != choice {
                    drop(session.take());
                    fresh = true;
                    pool = Pool::new(choice, &RULES, 1);
                    session = Some(begin(&pool))
                }
            }
        }
    }
}
