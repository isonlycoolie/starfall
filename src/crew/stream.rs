//! Stream: a few seconds of a window as one picture. It is looked at many times a second, only the moments where
//! something changed are kept, and only the part that changes is shown, so it costs the AI what one picture costs.
use super::{action::Part, worker::*};
use crate::hand::person;
use crate::machine::desktop::{exists, frame};
use crate::machine::Point;
use crate::sight::ripple::{ripple, Wave};
use crate::sight::{frame_at, sheet, Picture};
use std::time::{Duration, Instant};

/// One pixel kept for so many of the window.
const SCALE: f64 = 2.0;
const RATE: f64 = 15.0;
/// Seconds.
const LONGEST: f64 = 20.0;
/// More moments than this are thinned out, so the memory they take has an end.
const KEPT: usize = 24;
const SHOWN: usize = 6;
/// Lines about where it changed.
const TOLD: usize = 12;
/// Around what changes, so it can be told where it belongs. In pixels of a kept moment.
const AROUND: i32 = 24;

struct Moment {
    at: f64,
    picture: Picture,
    waves: Vec<Wave>,
}

/// Which moments to show: the first, the last, and between them more of those where more happened.
fn telling(sizes: &[i64], most: usize) -> Vec<usize> {
    if sizes.len() <= most {
        return (0..sizes.len()).collect();
    }
    let all: i64 = sizes.iter().skip(1).sum::<i64>().max(1);
    let (mut so_far, mut chosen) = (0, vec![0]);
    for (i, size) in sizes.iter().enumerate().skip(1) {
        so_far += size;
        if so_far * (most as i64 - 1) >= all * chosen.len() as i64 && chosen.len() < most - 1 {
            chosen.push(i)
        }
    }
    let last = sizes.len() - 1;
    if chosen.last() != Some(&last) {
        chosen.push(last)
    }
    chosen
}

impl Worker {
    pub(super) fn stream(&mut self, seconds: f64, part: &Part) -> String {
        if self.window == 0 {
            return "You have no window to look at. Open or use one first.\n".into();
        }
        let seconds = seconds.clamp(0.5, LONGEST);
        let within = match part {
            Part::Whole => None,
            Part::Box(a, b) => match (self.place(a), self.place(b)) {
                (Ok(a), Ok(b)) => {
                    let edge = frame(self.window);
                    let at = |v: i32, from: i32| ((v - from) as f64 / SCALE) as i32;
                    let (x, y) = ((at(a.x, edge.left), at(b.x, edge.left)), (at(a.y, edge.top), at(b.y, edge.top)));
                    Some(Wave { left: x.0.min(x.1), top: y.0.min(y.1), right: x.0.max(x.1), bottom: y.0.max(y.1) })
                }
                _ => return "Nothing was streamed: that part is not in view.\n".into(),
            },
            Part::Of(_) => return "stream takes the whole window or two corners.\n".into(),
        };
        let (start, mut kept, mut looks, mut gap): (_, Vec<Moment>, _, _) = (Instant::now(), vec![], 0, 0.0);
        while start.elapsed().as_secs_f64() < seconds && !person::stopped() && exists(self.window) {
            let began = Instant::now();
            let mut picture = match frame_at(self.window, SCALE) {
                Ok(p) => p,
                Err(e) => return format!("Nothing was streamed: {e}.\n"),
            };
            if let Some(w) = &within {
                picture = picture.part(w.left, w.top, w.right - w.left, w.bottom - w.top)
            }
            looks += 1;
            let at = start.elapsed().as_secs_f64();
            match kept.last() {
                None => kept.push(Moment { at, picture, waves: vec![] }),
                Some(last) if at - last.at >= gap => match ripple(&last.picture, &picture) {
                    // Another size: what was seen before does not compare any more.
