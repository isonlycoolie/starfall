//! Windows of programs that run as administrator, such as installers, and the screen on which Windows asks the person
//! to allow one. Only the person can answer that screen; after their yes starfall goes on by itself.
use super::{team::Event, worker::*};
use crate::hand::person;
use crate::machine::desktop::{front, title};
use crate::machine::high;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Instant;

static ALLOWED: AtomicBool = AtomicBool::new(true);

/// The person's choice in settings: may starfall ask Windows to reach windows that run as administrator?
pub fn allow_admin(on: bool) {
    ALLOWED.store(on, SeqCst)
}

const PROMPT: &str = "Windows is asking you. Press Yes to go on";
const UNANSWERED: &str = "Windows showed a screen of its own, which only the person can answer (allowing a program to run as administrator, or the lock screen), and nothing that runs as administrator came after it. If you started an installer or another program that needs administrator, the person did not allow it or did not answer: do not start it again. Ask them.\n";
const LIFT: &str = "Press Yes on the Windows prompt so starfall can use this window";
/// How long the person may take to answer Windows.
const ANSWER_MS: u64 = 180_000;

impl Worker {
    fn tell_person(&self, words: &str) {
        (self.team.tell)(Event::Step { worker: self.id, line: format!("({words})"), words: words.into() })
    }
    /// While Windows asks the person on its own screen, nothing can be read or pressed: wait for their answer.
    /// True if it waited and something came after; what to tell the AI if nothing did.
    pub(super) fn let_them_answer(&mut self) -> Result<bool, String> {
        if !high::asking() {
            return Ok(false);
        }
        self.release();
        self.tell_person(PROMPT);
        let start = Instant::now();
        until(ANSWER_MS, || !high::asking() || person::gave_up());
        self.report.polite += start.elapsed().as_secs_f64();
        self.acted = Instant::now();
        // What came forward after their yes is what our action started, such as an installer.
        let theirs = self.team.theirs.lock().unwrap().clone();
        until(15_000, || high::is_high(front()) || person::stopped());
        if high::asking() || !high::is_high(front()) {
            return Err(UNANSWERED.into());
        }
        let f = front();
        if !theirs.contains(&f) && !self.team.belongs_to_another(f, self.id) {
            self.window = f;
            self.team.claim(f, self.id)
        }
        Ok(true)
    }
    /// A window that runs as administrator is reached through the helper, after the person's yes. What to tell the
    /// AI if it cannot be.
    pub(super) fn reach_high(&mut self) -> Option<String> {
        let w = self.window;
        if w == 0 || !high::is_high(w) || high::running() {
            return None;
        }
        let name = title(w);
        if !ALLOWED.load(SeqCst) {
            return Some(format!("{name:?} runs as administrator, and the person turned off administrator windows in starfall's settings. Ask them to do this part themselves, or to turn that on.\n"));
        }
        self.release();
        self.tell_person(LIFT);
        let start = Instant::now();
        let lifted = high::lift();
        self.report.polite += start.elapsed().as_secs_f64();
        self.acted = Instant::now();
        self.before = None;
        match lifted {
            Ok(()) => None,
            Err(why) if why == high::NO => Some(format!("{name:?} runs as administrator, and the person did not allow starfall to use it. Ask them to finish it themselves, then go on.\n")),
            Err(why) => Some(format!("{name:?} runs as administrator, and starfall could not reach it: {why}. Ask the person to finish it.\n")),
        }
    }
}
