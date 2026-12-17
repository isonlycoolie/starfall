//! The thread that does the work, so the window never waits.
use crate::brain::{Choice, Pool};
use crate::crew::{Event, Mail, Outcome, Report, Session, RULES};
use crate::hand::Hand;
use crate::machine::Point;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::Duration;

/// How long the pointer takes to cross the screen.
const GLIDE: Duration = Duration::from_millis(12);

enum Order {
    Ask(usize, String),
    Ahead(String),
    StartOver,
    Use(Choice),
}

/// Each belongs to a question, by its number.
pub enum News {
    Step(usize, String),
    Ended(usize, Outcome, Report),
}

type Tell = Arc<dyn Fn(News) + Send + Sync>;
type OnMove = Arc<dyn Fn(Point, Point) + Send + Sync>;

#[derive(Clone)]
pub struct Engine {
    orders: mpsc::Sender<Order>,
    mail: Arc<Mail>,
}

impl Engine {
    pub fn start(choice: Choice, tell: Tell, on_move: OnMove) -> Engine {
        let (send, orders) = mpsc::channel();
        let mail = Arc::<Mail>::default();
        let theirs = mail.clone();
        std::thread::spawn(move || work(orders, choice, theirs, tell, on_move));
        Engine { orders: send, mail }
    }
    pub fn ask(&self, number: usize, words: String) {
        let _ = self.orders.send(Order::Ask(number, words));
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
        let _ = self.orders.send(Order::Use(choice));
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

fn work(orders: mpsc::Receiver<Order>, choice: Choice, mail: Arc<Mail>, tell: Tell, on_move: OnMove) {
    let mut pool = Pool::new(choice, &RULES, 1);
    let asked = Arc::new(AtomicUsize::new(0));
    let begin = |pool: &Arc<Pool>| {
        let mut hand = Hand::new(GLIDE);
        let on_move = on_move.clone();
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
