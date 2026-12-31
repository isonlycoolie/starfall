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
                    None => kept = vec![Moment { at, picture, waves: vec![] }],
                    Some(waves) if !waves.is_empty() => kept.push(Moment { at, picture, waves }),
                    _ => {}
                },
                _ => {}
            }
            if kept.len() > KEPT {
                let mut i = 0;
                kept.retain(|_| {
                    i += 1;
                    i % 2 == 1
                });
                // What a thinned one is told to have changed is seen from the one that is now before it.
                for i in 1..kept.len() {
                    let waves = ripple(&kept[i - 1].picture, &kept[i].picture).unwrap_or_default();
                    kept[i].waves = waves
                }
                gap = f64::max(gap * 2.0, 2.0 / RATE)
            }
            std::thread::sleep(Duration::from_secs_f64(1.0 / RATE).saturating_sub(began.elapsed()));
        }
        let from = within.map_or((0, 0), |w| (w.left.max(0), w.top.max(0)));
        self.show_stream(kept, looks, start.elapsed().as_secs_f64(), from)
    }

    fn show_stream(&mut self, kept: Vec<Moment>, looks: usize, took: f64, from: (i32, i32)) -> String {
        let Some(first) = kept.first() else { return "Nothing was streamed.\n".into() };
        let (wide, high) = (first.picture.width, first.picture.height);
        let all = kept.iter().flat_map(|m| m.waves.iter().copied()).reduce(|a, b| a.with(&b));
        let Some(all) = all else {
            return format!("STREAM: nothing changed in {took:.1} s, looked at {looks} times. No picture is sent.\n");
        };
        let (left, top) = ((all.left - AROUND).max(0), (all.top - AROUND).max(0));
        let (width, height) = ((all.right + AROUND).min(wide) - left, (all.bottom + AROUND).min(high) - top);
        let sizes: Vec<i64> = kept.iter().map(|m| m.waves.iter().map(Wave::size).sum()).collect();
        // Now first, where its spots count from, then each moment before.
        let chosen: Vec<usize> = telling(&sizes, SHOWN).into_iter().rev().collect();
        let row = if width > height * 2 { 2 } else { 3 }.min(chosen.len());
        let rows = chosen.len().div_ceil(row);
        let more = crate::sight::shrinks((width * row as i32) as f64, (height * rows as i32) as f64);
        let small = |i: &usize| kept[*i].picture.part(left, top, width, height).smaller(more);
        let cells: Vec<Picture> = chosen.iter().map(small).collect();
        let real = |v: i32, from: i32| ((v + from) as f64 * SCALE) as i32;
        let shift = Point { x: real(left, from.0), y: real(top, from.1) };
        let cell = (cells[0].width, cells[0].height);
        let shown = match sheet::grid(&cells.iter().collect::<Vec<_>>(), cell, row, SCALE * more) {
            Ok(s) => s.placed(self.window, shift),
            Err(e) => return format!("No picture: {e}.\n"),
        };
        let times: Vec<String> = chosen.iter().map(|i| format!("{:.1}", kept[*i].at)).collect();
        let mut told = String::new();
        for m in kept.iter().skip(1).rev().take(TOLD).rev() {
            let b = |w: &Wave| {
                let (l, t) = (real(w.left, from.0), real(w.top, from.1));
                format!("{l},{t}-{},{}", real(w.right, from.0), real(w.bottom, from.1))
            };
            told += &format!("{:.1}s {}\n", m.at, m.waves.iter().map(b).collect::<Vec<_>>().join(" "))
        }
        (self.sight, self.unsent) = (Some(shown), true);
        format!(
            "STREAM of {took:.1} s, looked at {looks} times: one picture with {} moments, {row} in a row, the newest \
             first (top left), taken at {} s. Only the part that changed is shown. press @x,y counts in the first, from \
             its top left.\nWHERE IT CHANGED, in the window's pixels:\n{told}",
            cells.len(),
            times.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::telling;

    #[test]
    fn more_is_shown_of_where_more_happened() {
        assert_eq!(telling(&[0, 5, 5], 6), vec![0, 1, 2]);
        let mut sizes = vec![1; 30];
        sizes[10..14].fill(1000);
        let at = telling(&sizes, 6);
        assert_eq!((at.len(), at[0], at[5]), (6, 0, 29));
        assert!(at[1..5].iter().all(|i| (10..14).contains(i)), "{at:?}");
    }
}
