//! The falling star: each move of the pointer leaves a streak that is gone in under half a second.
//! The pointer is too fast to follow with the eye; this shows where it went.
mod paint;

pub(crate) use paint::{Canvas, NOTHING};

use crate::machine::{sheet::Sheet, Point};
use paint::Streak;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(14);

#[derive(Clone)]
pub struct Star {
    moves: mpsc::Sender<(Point, Point)>,
    on: Arc<AtomicBool>,
}

impl Star {
    pub fn start(on: bool) -> Star {
        let (moves, coming) = mpsc::channel();
        std::thread::spawn(move || fall(coming));
        Star { moves, on: Arc::new(AtomicBool::new(on)) }
    }
    pub fn show(&self, on: bool) {
        self.on.store(on, SeqCst)
    }
    pub fn moved(&self, from: Point, to: Point) {
        // A nudge is not worth a star.
        if self.on.load(SeqCst) && (to.x - from.x).abs() + (to.y - from.y).abs() > 40 {
            let _ = self.moves.send((from, to));
        }
    }
}

fn fall(coming: mpsc::Receiver<(Point, Point)>) {
    let Some(mut sheet) = Sheet::new() else { return };
    let mut streaks: Vec<Streak> = vec![];
    loop {
        if streaks.is_empty() {
            sheet.hide();
            match coming.recv_timeout(Duration::from_millis(100)) {
                Ok((from, to)) => streaks.push(Streak::new(from, to)),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    sheet.answer_system();
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
        streaks.extend(coming.try_iter().map(|(from, to)| Streak::new(from, to)));
        let start = Instant::now();
        sheet.draw(|canvas: &mut Canvas| streaks.iter().for_each(|s| s.paint(canvas)));
        streaks.retain(Streak::alive);
        std::thread::sleep(FRAME.saturating_sub(start.elapsed()))
    }
}
