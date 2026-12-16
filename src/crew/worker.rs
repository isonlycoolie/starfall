//! One worker: its own conversation, its own window, its own eyes.
use super::{action::Action, pace::by_hand, team::*};
use crate::brain::Brain;
use crate::desktop::{front, open, program_of, title, Window};
use crate::feed::{cut, Known, Reader, Reading, Watch};
use crate::hand::{person, Hand, TAKEN};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MOST_TURNS: usize = 30;

pub struct Worker {
    pub(super) id: usize,
    pub(super) team: Arc<Team>,
    pub(super) reader: Reader,
    pub(super) eye: Watch,
    pub(super) known: Known,
    pub(super) window: Window,
    pub(super) holding: Option<Hand>,
    /// When the last action ended, and the window as it was before it.
    pub(super) acted: Instant,
    pub(super) before: Option<Arc<Reading>>,
    pub(super) typed: Typed,
    /// Windows there were when a program was asked for that has not shown one yet.
    pub(super) coming: Option<Vec<Window>>,
    helpers: usize,
    pub report: Report,
}

#[derive(Default)]
pub(super) struct Typed {
    pub last: String,
    /// It ended with Enter, so something should come of it.
    pub sent: bool,
    /// Typed since the last reading, and not yet seen in any control.
    pub unseen: Vec<String>,
}

/// What came of one reply of the AI.
#[derive(Default)]
struct Turn {
    heard: String,
    end: Option<Action>,
    failed: Option<String>,
}

pub(super) fn nap(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms))
}

/// Waits for something to be so, up to `ms`.
pub(super) fn until(ms: u64, mut so: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    loop {
        if so() {
            return true;
        }
        if start.elapsed() > Duration::from_millis(ms) {
            return false;
        }
        nap(1)
    }
}

impl Worker {
    pub fn new(id: usize, team: Arc<Team>) -> Result<Worker, String> {
        let reader = Reader::new().map_err(|e| format!("Windows will not describe its controls: {e}"))?;
        Ok(Worker {
            id,
            team,
            reader,
            eye: Watch::start(),
            known: Known::default(),
            window: 0,
            holding: None,
            acted: Instant::now(),
            before: None,
            typed: Typed::default(),
            coming: None,
            helpers: 0,
            report: Report::default(),
        })
    }
    pub(super) fn note(&self, text: String) {
        (self.team.tell)(Event::Note { worker: self.id, text })
    }

    /// Does one action, giving way to the person as often as they need.
    fn perform(&mut self, line: &str, a: &Action) -> Result<(), String> {
        if let Action::Also(job) = a {
            if self.id != 1 {
                return Err("only the first worker can start others".into());
            }
            self.helpers += 1;
            self.team.start_helper(job.clone());
            return Ok(());
        }
        self.report.by_hand += by_hand(a);
        self.report.actions += 1;
        for _ in 0..5 {
            match self.act(a) {
                Err(e) if e == TAKEN && !person::stopped() && !matches!(a, Action::Drag(_)) => {
                    self.note(format!("{line}: waiting while you use the mouse"));
                    self.release()
                }
                done => return done,
            }
        }
        Err(TAKEN.into())
    }
}

impl Turn {
    /// Runs each line the moment it is complete.
    fn hear(&mut self, words: &str, w: &mut Worker) {
        self.heard += words;
        while let Some(end) = self.heard.find('\n') {
            let line: String = self.heard.drain(..=end).collect();
            self.line(line.trim(), w)
        }
    }
    fn line(&mut self, line: &str, w: &mut Worker) {
        // An answer may run over several lines.
        if let Some(Action::Done(x) | Action::Ask(x)) = &mut self.end {
            *x = format!("{x}\n{}", line.trim_end_matches('"')).trim_end().to_string();
            return;
        }
        if line.is_empty() || line.starts_with("```") || self.end.is_some() || self.failed.is_some() {
            return;
        }
        let result = match Action::read(line) {
            Ok(None) => return,
            Ok(Some(a)) => {
                (w.team.tell)(Event::Step { worker: w.id, line: line.into() });
                if a.ends_turn() {
                    self.end = Some(a);
                    return;
                }
                w.perform(line, &a)
            }
            Err(e) => Err(e),
        };
        if let Err(e) = result {
            w.note(format!("stopped: {e}"));
            self.failed = Some(format!("{line}: {e}"))
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.release()
    }
}
