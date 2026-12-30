//! A mark on the screen: it is drawn as with a pen, stays, and goes softly.
use super::paint::Canvas;
use crate::crew::Shown;
use starfall_marks::{draw, Area, Dot};
use std::time::{Duration, Instant};

const DRAWN: Duration = Duration::from_millis(460);
const GONE: Duration = Duration::from_millis(180);

pub(super) struct Mark {
    dots: Vec<Dot>,
    born: Instant,
    /// Nobody draws it before their eyes.
    calm: bool,
    goes: Option<Instant>,
}

impl Mark {
    pub fn new(shown: &Shown, unit: f32, calm: bool) -> Mark {
        let side = |v: i32| v as f32;
        let area = |r: &crate::machine::Rect| Area {
            left: side(r.left),
            top: side(r.top),
            right: side(r.right),
            bottom: side(r.bottom),
        };
        let areas: Vec<Area> = shown.areas.iter().map(area).collect();
        Mark { dots: draw(&areas, shown.how, shown.colour, unit), born: Instant::now(), calm, goes: None }
    }
    pub fn go(&mut self) {
        self.goes.get_or_insert_with(Instant::now);
    }
    pub fn alive(&self) -> bool {
        self.goes.is_none_or(|t| t.elapsed() < GONE)
    }
    pub fn rests(&self) -> bool {
        self.goes.is_none() && (self.calm || self.born.elapsed() > DRAWN)
    }
    pub fn paint(&self, c: &mut Canvas) {
        let share = |since: Duration, long: Duration| (since.as_secs_f32() / long.as_secs_f32()).min(1.0);
        let drawn = if self.calm { 1.0 } else { share(self.born.elapsed(), DRAWN) };
        // A hand starts slowly and ends slowly.
        let pen = drawn * drawn * (3.0 - 2.0 * drawn);
        let left = 1.0 - self.goes.map_or(0.0, |t| share(t.elapsed(), GONE));
        let (x, y) = (c.corner.x, c.corner.y);
        self.dots.iter().filter(|d| d.at <= pen).for_each(|d| c.add(d.x - x, d.y - y, d.rgb, d.light * left))
    }
}
