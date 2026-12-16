//! The thread that does the work, so the window never waits.
use crate::brain::{Choice, Pool};
use crate::crew::{Event, Outcome, Report, Session, RULES};
use crate::hand::Hand;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::Duration;
use windows::Win32::Foundation::POINT;

/// How long the pointer takes to cross the screen.
const GLIDE: Duration = Duration::from_millis(12);

enum Order {
    Ask(usize, String),
    StartOver,
    Use(Choice),
}

/// Each belongs to a question, by its number.
pub enum News {
    Step(usize, String),
    Ended(usize, Outcome, Report),
}

type Tell = Arc<dyn Fn(News) + Send + Sync>;
type OnMove = Arc<dyn Fn(POINT, POINT) + Send + Sync>;

#[derive(Clone)]
pub struct Engine(mpsc::Sender<Order>);

impl Engine {
    pub fn start(choice: Choice, tell: Tell, on_move: OnMove) -> Engine {
        let (send, orders) = mpsc::channel();
        std::thread::spawn(move || work(orders, choice, tell, on_move));
        Engine(send)
    }
    pub fn ask(&self, number: usize, words: String) {
        let _ = self.0.send(Order::Ask(number, words));
    }
    /// Forgets the conversation.
    pub fn start_over(&self) {
        let _ = self.0.send(Order::StartOver);
    }
    pub fn choose(&self, choice: Choice) {
        let _ = self.0.send(Order::Use(choice));
    }
}

fn work(orders: mpsc::Receiver<Order>, choice: Choice, tell: Tell, on_move: OnMove) {
    let mut pool = Pool::new(choice, RULES, 1);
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
        Session::begin(pool.clone(), hand, Box::new(steps))
    };
    // Ready before the first question, not because of it.
    let mut session = Some(begin(&pool));
    for order in orders {
        match order {
            Order::Ask(number, words) => {
                asked.store(number, SeqCst);
                let mut current = session.take().filter(Result::is_ok).unwrap_or_else(|| begin(&pool));
                let (outcome, report) = match &mut current {
                    Ok(s) => s.ask(&words),
                    Err(e) => (Outcome::Failed(e.clone()), Report::default()),
                };
                // An AI that is gone cannot go on; the next question starts a new conversation.
                let usable = !matches!(outcome, Outcome::Failed(_));
                session = usable.then_some(current);
                tell(News::Ended(number, outcome, report));
            }
            Order::StartOver => {
                drop(session.take());
                session = Some(begin(&pool))
            }
            Order::Use(choice) => {
                if *pool.choice() != choice {
                    drop(session.take());
                    pool = Pool::new(choice, RULES, 1);
                    session = Some(begin(&pool))
                }
            }
        }
    }
}
