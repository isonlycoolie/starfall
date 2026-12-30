//! Showing the person something on their own screen: a mark on it, a word about it, and time to do it themselves.
use super::action::{Mark, Part, Target};
use super::{aim::Aim, long::screen_of, team::*, worker::*};
use crate::feed::{Kind, Reading};
use crate::hand::person;
use crate::machine::desktop::{exists, frame, front, Window};
use crate::machine::Rect;
use starfall_marks::{Colour, How};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

/// How long they may take for one step before the AI hears that nothing happened.
const PATIENCE: Duration = Duration::from_secs(180);
/// Their hands rest this long when a step is done.
const RESTS: u64 = 900;
/// And this long when all that changed is what is written: they may still be writing.
const WRITTEN: u64 = 2200;
/// Around a point that is nothing by itself.
const SPOT: i32 = 22;

/// A mark over everything on the screen.
#[derive(Clone, Debug)]
pub struct Shown {
    /// The thing, or each line of a text.
    pub areas: Vec<Rect>,
    pub how: How,
    pub colour: Colour,
    /// Those before it are over.
    pub alone: bool,
    /// The window it is on, and where that stood.
    pub on: (Window, Rect),
}

/// Time to look there and to read this.
fn reading(words: &str) -> u64 {
    (900 + 260 * words.split_whitespace().count() as u64).clamp(1800, 9000)
}
/// The shape of a window, and what is written in it.
fn seen(r: &Reading) -> (u64, u64) {
    let mut h = DefaultHasher::new();
    r.controls.iter().filter(|c| c.kind != Kind::Progress).for_each(|c| c.value.hash(&mut h));
    (screen_of(r), h.finish())
}
fn common(a: &Rect, b: &Rect) -> Option<Rect> {
    let r = Rect {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    };
    (r.left < r.right && r.top < r.bottom).then_some(r)
}

impl Worker {
    pub(super) fn show(&mut self, m: &Mark) -> Result<(), String> {
        // Nobody can look at what lies behind something else.
        self.hand()?;
        let (areas, is_text) = self.areas(&m.on)?;
        let window = frame(self.window);
        let areas: Vec<Rect> = areas.iter().filter_map(|a| common(a, &window)).collect();
        if areas.is_empty() {
            return Err("it is out of view: scroll there first, then show it".into());
        }
        let how = m.how.unwrap_or(if is_text { How::Highlight } else { How::Box });
        let marker = if how == How::Highlight { Colour::Yellow } else { Colour::Blue };
        let (colour, on) = (m.colour.unwrap_or(marker), (front(), frame(front())));
        let shown = Shown { areas, how, colour, alone: !m.words.is_empty(), on };
        // They look now, and may move their mouse while they do.
        self.release();
        self.marked = true;
        (self.team.tell)(Event::Show(Some(shown)));
        if m.words.is_empty() {
            return Ok(nap(450));
        }
        self.say(&m.words);
        until(reading(&m.words), person::stopped);
        Ok(())
    }
    pub(super) fn unmark(&mut self) {
        if std::mem::take(&mut self.marked) {
            (self.team.tell)(Event::Show(None))
        }
    }
    /// An empty line is starfall speaking to them, whatever step of a plan it is on.
    fn say(&self, words: &str) {
        (self.team.tell)(Event::Step { worker: self.id, line: String::new(), words: words.into() })
    }

    /// Where it is on the screen, and whether it is words in a text.
    fn areas(&mut self, on: &Part) -> Result<(Vec<Rect>, bool), String> {
        let t = match on {
            Part::Whole => return Ok((vec![frame(self.window)], false)),
            Part::Box(a, b) => {
                let (a, b) = (self.place(a)?, self.place(b)?);
                let r = Rect { left: a.x.min(b.x), top: a.y.min(b.y), right: a.x.max(b.x), bottom: a.y.max(b.y) };
                return Ok((vec![r], false));
            }
            Part::Of(t) => t,
        };
        // Words that no control is called by stand in a text, or are one.
        if let Target::Name(words) = t {
            // It may have come to this window a moment ago, and not have read it yet.
            if self.eye.latest().is_none_or(|r| r.window != self.window) {
                self.eye.since(self.window, self.acted);
            }
            if !self.shows(words) {
                let lines = self.holding(words).map(|c| c.el.place_of(words)).unwrap_or_default();
                if !lines.is_empty() {
                    return Ok((lines, true));
                }
                let r = self.eye.latest().filter(|r| r.window == self.window);
                let found = r.and_then(|r| r.controls.iter().find(|c| c.name.contains(words)).cloned());
                if let Some(r) = found.and_then(|c| c.rect_now()) {
                    return Ok((vec![r], true));
                }
            }
        }
        match self.aim(t)? {
            Aim::Point(p) => {
                let (left, top) = (p.x - SPOT, p.y - SPOT);
                Ok((vec![Rect { left, top, right: p.x + SPOT, bottom: p.y + SPOT }], false))
            }
            Aim::Control(c) => {
                // It may have to be scrolled to first.
                let _ = c.place();
                Ok((vec![c.rect_now().ok_or("it has no place on the screen")?], false))
            }
        }
    }

