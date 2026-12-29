//! The falling star: each move of the pointer leaves a streak that is gone in under half a second.
//! The pointer is too fast to follow with the eye; this shows where it went.
mod flight;
mod paint;

pub(super) use flight::{Flight, CLEARED, PRESS};
pub(crate) use paint::{Canvas, NOTHING};

use crate::machine::{sheet::Sheet, Point};
use paint::Streak;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(14);

/// Something light over everything else, for a moment.
enum Light {
    Streak(Streak),
    Flight(Flight),
}
impl Light {
    fn alive(&self) -> bool {
        match self {
            Light::Streak(s) => s.alive(),
            Light::Flight(f) => f.alive(),
        }
    }
    fn paint(&self, canvas: &mut Canvas) {
        match self {
            Light::Streak(s) => s.paint(canvas),
            Light::Flight(f) => f.paint(canvas),
        }
    }
}

#[derive(Clone)]
pub struct Star {
    lights: mpsc::Sender<Light>,
    on: Arc<AtomicBool>,
}

impl Star {
    pub fn start(on: bool, seen: fn()) -> Star {
        let (lights, coming) = mpsc::channel();
        std::thread::spawn(move || fall(coming, seen));
        Star { lights, on: Arc::new(AtomicBool::new(on)) }
    }
    pub fn show(&self, on: bool) {
        self.on.store(on, SeqCst)
    }
    pub fn moved(&self, from: Point, to: Point) {
        // A nudge is not worth a star.
        if self.on.load(SeqCst) && (to.x - from.x).abs() + (to.y - from.y).abs() > 40 {
            let _ = self.lights.send(Light::Streak(Streak::new(from, to)));
        }
    }
    /// The send button becomes the bubble, also for those who want no star.
    pub(super) fn send_off(&self, flight: Flight) {
        let _ = self.lights.send(Light::Flight(flight));
    }
}

/// `seen` is told when the first picture of a flight stands on the screen.
fn fall(coming: mpsc::Receiver<Light>, seen: fn()) {
    let Some(mut sheet) = Sheet::new() else { return };
    let mut lights: Vec<Light> = vec![];
    let mut leaving = false;
    loop {
        if lights.is_empty() {
            sheet.hide();
            match coming.recv_timeout(Duration::from_millis(100)) {
                Ok(light) => lights.push(light),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    sheet.answer_system();
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
        lights.extend(coming.try_iter());
        let start = Instant::now();
        sheet.draw(|canvas: &mut Canvas| lights.iter().for_each(|l| l.paint(canvas)));
        let flies = lights.iter().any(|l| matches!(l, Light::Flight(_)));
        if flies && !leaving {
            seen()
        }
        leaving = flies;
        lights.retain(Light::alive);
        std::thread::sleep(FRAME.saturating_sub(start.elapsed()))
    }
}
