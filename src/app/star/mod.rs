//! The falling star: each move of the pointer leaves a streak that is gone in under half a second.
//! The pointer is too fast to follow with the eye; this shows where it went.
mod flight;
mod mark;
mod paint;

pub(super) use flight::{Flight, CLEARED, PRESS};
pub(crate) use paint::{Canvas, NOTHING};

use crate::crew::Shown;
use crate::machine::{sheet::Sheet, Point};
use mark::Mark;
use paint::Streak;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(14);

/// Something light over everything else, for a moment.
enum Light {
    Streak(Streak),
    Flight(Flight),
    Mark(Mark),
}
/// What the thread that draws is told.
enum Word {
    Light(Light),
    Mark(Shown, f32, bool),
    Unmark,
}
impl Light {
    fn alive(&self) -> bool {
        match self {
            Light::Streak(s) => s.alive(),
            Light::Flight(f) => f.alive(),
            Light::Mark(m) => m.alive(),
        }
    }
    /// It stands there and does not change.
    fn rests(&self) -> bool {
        matches!(self, Light::Mark(m) if m.rests())
    }
    fn paint(&self, canvas: &mut Canvas) {
        match self {
            Light::Streak(s) => s.paint(canvas),
            Light::Flight(f) => f.paint(canvas),
            Light::Mark(m) => m.paint(canvas),
        }
    }
}

#[derive(Clone)]
pub struct Star {
    words: mpsc::Sender<Word>,
    on: Arc<AtomicBool>,
}

impl Star {
    pub fn start(on: bool, seen: fn()) -> Star {
        let (words, coming) = mpsc::channel();
        std::thread::spawn(move || fall(coming, seen));
        Star { words, on: Arc::new(AtomicBool::new(on)) }
    }
    pub fn show(&self, on: bool) {
        self.on.store(on, SeqCst)
    }
    pub fn moved(&self, from: Point, to: Point) {
        // A nudge is not worth a star.
        if self.on.load(SeqCst) && (to.x - from.x).abs() + (to.y - from.y).abs() > 40 {
            let _ = self.words.send(Word::Light(Light::Streak(Streak::new(from, to))));
        }
    }
    /// The send button becomes the bubble, also for those who want no star.
    pub(super) fn send_off(&self, flight: Flight) {
        let _ = self.words.send(Word::Light(Light::Flight(flight)));
    }
    /// It stays until it is taken away. `unit`: so many pixels of the sheet are one of the interface. Whoever wants
    /// everything `calm` sees it whole at once.
    pub(super) fn mark(&self, shown: Shown, unit: f32, calm: bool) {
        let _ = self.words.send(Word::Mark(shown, unit, calm));
    }
    pub(super) fn unmark(&self) {
        let _ = self.words.send(Word::Unmark);
    }
}

/// Until there is something new. None if nobody can say anything any more.
fn wait(coming: &mpsc::Receiver<Word>, sheet: &Sheet) -> Option<Word> {
    loop {
        match coming.recv_timeout(Duration::from_millis(100)) {
            Ok(word) => return Some(word),
            Err(mpsc::RecvTimeoutError::Timeout) => sheet.answer_system(),
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}
fn hear(word: Word, lights: &mut Vec<Light>) {
    let marks_go = |lights: &mut Vec<Light>| {
        for l in lights {
            if let Light::Mark(m) = l {
                m.go()
            }
        }
    };
    match word {
        Word::Light(light) => lights.push(light),
        Word::Mark(shown, unit, calm) => {
            if shown.alone {
                marks_go(lights)
            }
            lights.push(Light::Mark(Mark::new(&shown, unit, calm)))
        }
        Word::Unmark => marks_go(lights),
    }
}

/// `seen` is told when the first picture of a flight stands on the screen.
fn fall(coming: mpsc::Receiver<Word>, seen: fn()) {
    let Some(mut sheet) = Sheet::new() else { return };
    let mut lights: Vec<Light> = vec![];
    let (mut leaving, mut rest) = (false, true);
    loop {
        if lights.is_empty() {
            sheet.hide()
        }
        // What stands still is drawn once.
        if rest {
            let Some(word) = wait(&coming, &sheet) else { return };
            hear(word, &mut lights)
        }
        coming.try_iter().for_each(|word| hear(word, &mut lights));
        let start = Instant::now();
        rest = lights.iter().all(Light::rests);
        sheet.draw(|canvas: &mut Canvas| lights.iter().for_each(|l| l.paint(canvas)));
        let flies = lights.iter().any(|l| matches!(l, Light::Flight(_)));
        if flies && !leaving {
            seen()
        }
        leaving = flies;
        lights.retain(Light::alive);
        rest |= lights.is_empty();
        if !rest {
            std::thread::sleep(FRAME.saturating_sub(start.elapsed()))
        }
    }
}
