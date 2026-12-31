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
    pub fn is_empty(&self) -> bool {
        self.sheet.script.is_empty()
    }
    /// A lesson begins here, or goes on.
    pub fn begin(&mut self) {
        self.open = true;
        let now = Instant::now();
        if self.last.is_none_or(|l| now - l > AWAY) {
            self.began = Some(now)
        }
        self.last = Some(now)
    }
    /// Minutes since they last had a break.
    pub fn minutes(&self) -> u64 {
        self.began.map_or(0, |b| b.elapsed().as_secs() / 60)
    }

    /// A line of the AI.
    pub fn write(&mut self, line: &str) -> Result<(), String> {
        let line = line.trim();
        self.last = Some(Instant::now());
        if line.starts_with(starfall_board::OWN) {
            return Err("a line cannot begin with =".into());
        }
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        if verb == "grade" {
            return self.grade(rest);
        }
        let asks = matches!(verb, "choose" | "fill" | "write");
        if self.asks && !asks && !matches!(verb, "" | "say") {
            return Err(WAITS.into());
        }
        if self.exam().is_some_and(|e| e.began.is_some()) {
            return Err("the exam is on: nothing is written on the board before they hand it in".into());
        }
        self.sheet.add(line)?;
        self.player.haste = 1.0;
        self.asks |= asks && self.exam().is_none();
        self.unsaved = true;
        Ok(())
    }
    /// What the AI thinks of an answer in their own words: its number, the points and why.
    fn grade(&mut self, rest: &str) -> Result<(), String> {
        const HOW: &str = "grade needs the number of the question and the points, such as grade 3 2.5 \"why\"";
        let mut words = rest.splitn(3, ' ');
        let id = words.next().and_then(|w| w.trim_start_matches('Q').parse::<usize>().ok()).ok_or(HOW)?;
        let got = words.next().and_then(|w| w.parse::<f32>().ok()).ok_or(HOW)?;
        let q = id.checked_sub(1).and_then(|i| self.sheet.questions.get(i)).ok_or(format!("there is no Q{id}"))?;
        if q.got.is_some() || q.answer.is_none() {
            return Err(format!("Q{id} has its points already, or no answer"));
        }
        self.own(&format!("=got {} {got} {}", id - 1, words.next().unwrap_or("\"\"")))
    }
    fn own(&mut self, line: &str) -> Result<(), String> {
        self.sheet.add(line)?;
        self.unsaved = true;
        Ok(())
    }

    /// The exam that is not over yet.
    pub fn exam(&self) -> Option<&Exam> {
        self.sheet.exam.as_ref().filter(|e| !e.closed)
    }
    /// Seconds they still have for it.
    pub fn time_left(&self) -> Option<u64> {
        self.exam().and_then(Exam::ends).map(|e| e.saturating_sub(seconds()))
    }
    pub fn start_exam(&mut self) {
        if self.exam().is_some_and(|e| e.began.is_none()) {
            let _ = self.own(&format!("=begin \"{}\"", seconds()));
            // Nobody waits for a paper to be written.
            (self.player.held, self.player.haste) = (false, 9.0)
        }
    }
    /// All of it counts as it stands. There is no more time after the time.
    pub fn hand_in(&mut self) {
        let Some(e) = self.exam().filter(|e| e.began.is_some()).cloned() else { return };
        for id in e.from..e.to {
            let said = self.draft(id).to_vec();
            if said.iter().any(|s| !s.trim().is_empty()) {
                let _ = self.own(&answer(id, &said));
            }
        }
        let _ = self.own("=close");
        self.player.haste = 3.0;
        self.handed_in = true
    }
    /// The time of the exam, and of a break, ends by itself.
    pub fn look_at_clock(&mut self) {
        if self.time_left() == Some(0) {
            self.hand_in()
        }
        if self.rest.is_some_and(|r| r <= Instant::now()) {
            self.end_rest()
        }
    }
    pub fn end_rest(&mut self) {
        if self.rest.take().is_some() {
            (self.player.held, self.back, self.began) = (false, true, Some(Instant::now()))
        }
    }

    pub fn draft(&self, id: usize) -> &[String] {
        self.drafts.get(id).map_or(&[], |d| d)
    }
    pub fn set_draft(&mut self, id: usize, said: Vec<String>) {
        if self.drafts.len() <= id {
            self.drafts.resize(id + 1, vec![])
        }
        self.drafts[id] = said
    }
    /// It can be answered now: it is written, and nobody has done so.
    pub fn is_open(&self, id: usize) -> bool {
        let Some(q) = self.sheet.questions.get(id) else { return false };
        let exam = self.sheet.exam.as_ref().filter(|e| (e.from..e.to).contains(&id));
        q.answer.is_none() && exam.is_none_or(|e| e.began.is_some() && !e.closed)
    }
    /// The answer to a question of a lesson.
    pub fn answer(&mut self, id: usize, said: Vec<String>) {
        if self.is_open(id) && self.exam().is_none() && said.iter().any(|s| !s.trim().is_empty()) {
            self.last = Some(Instant::now());
            let _ = self.own(&answer(id, &said));
            self.answered.push(id);
            self.asks = self.sheet.questions.iter().any(|q| q.answer.is_none());
        }
    }
    /// They said something else instead, so the lesson may go on without an answer.
    pub fn no_answer_needed(&mut self) {
        self.asks = false
    }

    /// The pen goes on. What the window has to do is handed to it, and a break and a page are kept here.
    pub fn advance(&mut self, ms: f32) -> Vec<Happens> {
        let mut all = vec![];
        self.player.advance(&self.sheet, ms, &mut |h| all.push(h));
        for h in &all {
            match h {
                Happens::Page(w) => self.page = Some(w.clone()),
                Happens::Rest(m) => self.rest = Some(Instant::now() + Duration::from_secs_f32(m * 60.0)),
                _ => {}
            }
        }
        all
    }
    /// The pen lies still, and there is nothing left that the AI meant to draw.
    pub fn rests(&self) -> bool {
        self.player.idle(&self.sheet) && !self.player.held && self.rest.is_none()
    }
