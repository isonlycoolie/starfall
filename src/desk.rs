//! The board both sides share: the AI writes on it, the window draws it, and the person answers on it.
use crate::history::now as seconds;
use starfall_board::player::{Happens, Player};
use starfall_board::{Exam, Kind, Sheet};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Whatever is not known to be right is asked of the AI.
const WAITS: &str = "a question waits for their answer: write end board, and go on when it is there";
/// Somebody who was away so long had their break already.
const AWAY: Duration = Duration::from_secs(6 * 60);

#[derive(Default)]
pub struct Desk {
    pub sheet: Sheet,
    pub player: Player,
    /// The window with it is there.
    pub open: bool,
    /// Something is to be marked on the page beside it. The pen waits until it is.
    pub page: Option<String>,
    /// A break, and when it is over.
    pub rest: Option<Instant>,
    /// It is over, and the AI has not heard of it.
    back: bool,
    /// Answered, and the AI has not heard of it.
    pub answered: Vec<usize>,
    /// Handed in, and the AI has not heard of it.
    handed_in: bool,
    /// The person is asked first, and nothing goes on before they answered.
    asks: bool,
    /// What they would answer right now, for each question.
    pub drafts: Vec<Vec<String>>,
    /// When the lesson began or went on after a break, and when something last happened.
    began: Option<Instant>,
    last: Option<Instant>,
    /// Lines that are not on the disk yet.
    pub unsaved: bool,
}

static DESK: Mutex<Option<Desk>> = Mutex::new(None);
static BELL: Condvar = Condvar::new();

type Held = MutexGuard<'static, Option<Desk>>;

fn hold() -> Held {
    DESK.lock().unwrap_or_else(|b| b.into_inner())
}
/// Do this with the board. Whoever waits for something on it looks again.
pub fn with<T>(act: impl FnOnce(&mut Desk) -> T) -> T {
    let done = act(hold().get_or_insert_default());
    BELL.notify_all();
    done
}
/// Looks at it again and again until this gives an answer, or `None` when `stop` says so.
pub fn wait<T>(mut look: impl FnMut(&mut Desk) -> Option<T>, stop: impl Fn() -> bool) -> Option<T> {
    let mut held = hold();
    loop {
        if let Some(found) = look(held.get_or_insert_default()) {
            return Some(found);
        }
        if stop() {
            return None;
        }
        held = BELL.wait_timeout(held, Duration::from_millis(60)).unwrap_or_else(|b| b.into_inner()).0
    }
}

impl Desk {
    /// One from before, as it was left.
    pub fn from(script: &[String]) -> Desk {
        let sheet = Sheet::from(script);
        let mut player = Player::default();
        player.skip(&sheet);
        let mut desk = Desk { sheet, player, ..Desk::default() };
        // Time went on while it was away. No exam waits for anybody.
        desk.look_at_clock();
        desk
    }
