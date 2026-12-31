//! The thread that does the work, so the window never waits.
use super::journal;
use crate::brain::{Choice, Kind, Pool, Trouble};
use crate::crew::{Event, Mail, Outcome, Report, Role, Session, Shown, RULES};
use crate::hand::{person, Hand};
use crate::machine::{desktop::Window, Point};
use crate::schedule::{Wall, When};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::Duration;

/// How long the pointer takes to cross the screen.
const GLIDE: Duration = Duration::from_millis(12);

enum Order {
    /// Its number, the words, what else the AI must know about them, and which of their agents does it.
    Ask(usize, String, String, Option<Role>),
    Ahead(String),
    /// Another conversation: what was asked and answered in it before.
    Turn(Vec<(String, String)>),
    /// Also if nothing about it changed: the person did something to make it work.
    Use(Choice, bool),
}

/// Each belongs to a question, by its number.
pub enum News {
    Begun(usize),
    Step(usize, String),
    /// starfall speaking for itself, such as while it waits for the person: shown even over a plan's step.
    Aside(usize, String),
    /// Of a long job: steps done, of how many, and the one it is on, in the AI's words for the person.
    Plan(usize, usize, usize, String),
    /// The agent keeps a line about the person; and all it knows now.
    Learned(usize, String, Vec<String>),
    /// The person agreed that this is done at that time.
    Scheduled(When, String),
    Unscheduled(u64),
    /// The agent at work by itself looks again then.
    Again(Wall),
    /// A mark on the screen, or none any more.
    Show(Option<Shown>),
    /// The board opens, beside this window if there is one.
    Board(Option<Window>),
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
    pub fn ask(&self, number: usize, words: String, about: &str, role: Option<Role>) {
        self.wanted.store(number, SeqCst);
        let _ = self.orders.send(Order::Ask(number, words, about.into(), role));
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
    /// Said too late for the job that ended: nobody has read it.
    pub fn left(&self) -> Vec<String> {
        self.mail.take()
    }
    /// Forgets the conversation.
    pub fn start_over(&self) {
        self.turn_to(vec![])
    }
    /// Goes on with one from before.
    pub fn turn_to(&self, past: Vec<(String, String)>) {
        let _ = self.orders.send(Order::Turn(past));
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
    role: Option<Role>,
    /// The AI does not know the past yet.
    fresh: bool,
}

/// Every step, note and turn goes into the log on its way to the person.
fn journal_of(e: Event) -> Event {
    journal::write(&match &e {
        Event::Step { worker, line, .. } => format!("{worker} do   {line}"),
        Event::Note { worker, text } => format!("{worker} note {text}"),
        Event::Turn { worker, told, thought, read } => {
            format!(
                "{worker} turn ai {:.1}s, looking {:.1}s, told: {}",
                thought.as_secs_f64(),
                read.as_secs_f64(),
                journal::told(told)
            )
        }
        Event::Plan { worker, done, total, now } => format!("{worker} plan {done}/{total} {now}"),
        Event::Scheduled { when, .. } => format!("1 set for {when}"),
        Event::Unscheduled { id } => format!("1 cancelled {id}"),
        Event::Again { at } => format!("1 looks again {at}"),
        Event::Board { title, .. } => format!("1 teaches {title}"),
        Event::Show(shown) => format!("1 shows {:?}", shown.as_ref().map(|s| s.how)),
        // What is known about the person stays out of the log.
        Event::Learned { notes, .. } => format!("1 keeps {} lines", notes.len()),
    });
    e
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
        let (tell, asked) = (self.tell.clone(), self.asked.clone());
        let steps = move |e: Event| match journal_of(e) {
            Event::Step { words, line, .. } if line.is_empty() => tell(News::Aside(asked.load(SeqCst), words)),
            Event::Step { words, .. } => tell(News::Step(asked.load(SeqCst), words)),
            Event::Plan { worker: 1, done, total, now } => tell(News::Plan(asked.load(SeqCst), done, total, now)),
            Event::Scheduled { when, job } => tell(News::Scheduled(when, job)),
            Event::Unscheduled { id } => tell(News::Unscheduled(id)),
            Event::Again { at } => tell(News::Again(at)),
            Event::Board { beside, .. } => tell(News::Board(beside)),
            Event::Show(shown) => tell(News::Show(shown)),
            Event::Learned { line, notes } => tell(News::Learned(asked.load(SeqCst), line, notes)),
            _ => {}
        };
        self.session = Some(Session::begin(self.pool.clone(), hand, self.mail.clone(), Box::new(steps))?);
        Ok(())
    }
    /// Ready before the first question, not because of it. What fails now is tried again when it is needed.
    fn prepare(&mut self) {
        self.session = None;
        self.fresh = true;
        let _ = safely(|| self.begin());
    }
    fn ask(&mut self, words: &str, about: &str) -> (Outcome, Report) {
        if self.session.is_none() {
            self.pool.look_again();
            self.fresh = true;
            if let Err(e) = self.begin() {
                return (Outcome::Failed(e), Report::default());
            }
        }
        journal::write(&format!("job  {}", journal::told(words)));
        let earlier = format!("{}{about}", if self.fresh { recall(&self.past) } else { String::new() });
        let Some(session) = &mut self.session else { return (Outcome::Stopped, Report::default()) };
        let ended = session.ask(words, &earlier, self.role.as_ref());
        let r = &ended.1;
        journal::write(&format!(
            "end  {:?} after {:.1}s, {} turns, {} actions",
            ended.0, r.seconds, r.turns, r.actions
        ));
        // What was done without the AI is still news to it.
        self.fresh &= ended.1.turns == 0;
        // An AI that is gone cannot go on; the next question starts a new conversation.
        if matches!(ended.0, Outcome::Failed(_)) {
            self.session = None
        }
        ended
    }
    /// Until there is nothing more to answer.
    fn answer(&mut self, words: String, mut about: &str) -> (Outcome, Report) {
        let (mut asking, mut again) = (words.clone(), true);
        let ended = loop {
            let ended = self.ask(&asking, about);
            // It ended while it waited for us, before anything was done. A new one is as good.
            let died = matches!(&ended.0, Outcome::Failed(t) if t.kind == Kind::Gone) && ended.1.actions == 0;
            if died && std::mem::take(&mut again) {
                continue;
            }
            // Said at the very moment it finished.
            let late = self.mail.take();
            if matches!(ended.0, Outcome::Failed(_)) {
                // For the next job, which begins when they are told of this.
                late.into_iter().for_each(|words| self.mail.put(words));
                break ended;
            }
            if late.is_empty() || matches!(ended.0, Outcome::Stopped) {
                break ended;
            }
            (asking, about) = (late.join("\n"), "")
        };
        let said = match &ended.0 {
            Outcome::Done(x) => x.clone(),
            Outcome::Asks(q) => q.text.clone(),
            Outcome::Failed(t) => t.sentence(),
            Outcome::Stopped => "(they stopped you)".into(),
        };
        self.past.push((words, said));
        ended
    }
    fn take(&mut self, order: Order) {
        match order {
            Order::Ask(number, ..) if number != self.wanted.load(SeqCst) => {}
            Order::Ask(number, words, about, role) => {
                self.role = role;
                self.asked.store(number, SeqCst);
                (self.tell)(News::Begun(number));
                let (outcome, report) = safely(|| self.answer(words, &about)).unwrap_or_else(|t| {
                    // Nothing of it is trusted any more. Dropping it lets go of the mouse.
                    let _ = safely(|| self.session = None);
                    person::acting(false);
                    (Outcome::Failed(t), Report::default())
                });
                (self.tell)(News::Ended(number, outcome, report))
            }
            Order::Ahead(words) => {
                if safely(|| self.session.iter_mut().for_each(|s| s.ahead(&words))).is_err() {
                    self.prepare()
                }
            }
            Order::Turn(past) => {
                self.past = past;
                self.prepare()
            }
            Order::Use(choice, again) => {
                if again || *self.pool.choice() != choice {
                    self.pool = Pool::new(choice, &RULES, 1);
                    self.prepare()
                }
            }
        }
    }
}

fn work(
    orders: mpsc::Receiver<Order>,
    choice: Choice,
    mail: Arc<Mail>,
    wanted: Arc<AtomicUsize>,
    tell: Tell,
    on_move: OnMove,
) {
    let pool = Pool::new(choice, &RULES, 1);
    let (asked, session, past, role) = Default::default();
    let mut work = Work { pool, mail, tell, on_move, asked, wanted, session, past, role, fresh: true };
    work.prepare();
    orders.iter().for_each(|order| work.take(order))
}
