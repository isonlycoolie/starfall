//! Looking at a picture, when words were not enough.
use super::{action::*, worker::*};
use crate::feed::{Control, Kind};
use crate::machine::desktop::frame;
use crate::machine::{Point, Rect};
use crate::sight::{self, motion, sheet, Sight};

impl Worker {
    /// Takes the picture and says how to act on it.
    pub(super) fn see(&mut self, part: &Part) -> String {
        let held = crate::hand::held::now();
        if !held.is_empty() && *part == Part::Whole {
            return self.see_motion(&held);
        }
        match self.take_picture(part) {
            Ok(s) => {
                let text = format!(
                    "PICTURE of {}, {}x{} pixels. press @x,y presses a spot in it, counted in its pixels from its top left.\n",
                    if *part == Part::Whole { "the whole window" } else { "that part and a little around it" },
                    s.width,
                    s.height
                );
                (self.sight, self.unsent) = (Some(s), true);
                if held.is_empty() {
                    text
                } else {
                    format!("{text}Held down now: {held}.\n")
                }
            }
            Err(e) => format!("No picture: {e}.\n"),
        }
    }

    /// While something is held: the last moments of the whole window side by side, so what moves shows.
    fn see_motion(&mut self, held: &str) -> String {
        let moments = match motion::moments(self.window) {
            Ok(m) => m,
            Err(e) => return format!("No picture: {e}.\n"),
        };
        let cell = (moments[0].width, moments[0].height);
        let shrunk = sight::watch_scale(self.window);
        match sheet::grid(&moments.iter().collect::<Vec<_>>(), cell, 2, shrunk) {
            Ok(s) => {
                let n = moments.len();
                (self.sight, self.unsent) = (Some(s), true);
                format!(
                    "MOTION: {n} moments of the whole window {} s apart, left to right then down, the last is now: what \
                     grew or moved between them is coming that way, that fast. Not for pressing: see a part to press.\n\
                     Held down now: {held}.\n",
                    motion::EVERY.as_secs_f64()
                )
            }
            Err(e) => format!("No picture: {e}.\n"),
        }
    }

    fn take_picture(&mut self, part: &Part) -> Result<Sight, String> {
        // What is only painted announces no change, so give it the time a person would.
        nap(200u64.saturating_sub(self.acted.elapsed().as_millis() as u64));
        let (area, of) = match part {
            Part::Whole => (None, None),
            Part::Box(a, b) => {
                let (a, b) = (self.place(a)?, self.place(b)?);
                let area = Rect { left: a.x.min(b.x), top: a.y.min(b.y), right: a.x.max(b.x), bottom: a.y.max(b.y) };
                (Some(area), None)
            }
            Part::Of(t) => {
                let c = self.anything(t)?;
                if c.out_of_view {
                    let _ = c.place(); // brings it into view
                    nap(150)
                }
                // Words alone are only the heading of what is meant.
                let c = Some(c).filter(|c| c.kind != Kind::Text);
                (c.as_ref().and_then(Control::rect_now), c)
            }
        };
        Sight::of(self.window, area, of)
    }

    /// A point of the window or of the last picture, on the screen.
    pub(super) fn place(&self, t: &Target) -> Result<Point, String> {
        match t {
            Target::At(x, y) => Ok(self.point((*x, *y))),
            Target::Seen(x, y) => {
                let sight = self.sight.as_ref().ok_or("there is no picture yet: see first")?;
                let p = sight.spot(self.window, (*x, *y))?;
                let f = frame(self.window);
                let inside = p.x >= f.left && p.x < f.right && p.y >= f.top && p.y < f.bottom;
                inside.then_some(p).ok_or("that spot is out of view now: scroll back or see again".into())
            }
            _ => Err("this needs a point: x,y or @x,y".into()),
        }
    }

    /// Whatever goes by this name, not only what can be used: an image, an area. The largest, when there are several.
    fn anything(&self, t: &Target) -> Result<Control, String> {
        let Target::Name(name) = t else {
            let Target::Id(id) = t else { return Err("see takes a name, an id or two corners".into()) };
            return self.known.get(*id).cloned().ok_or(format!("{id} is gone"));
        };
        let (low, r) = (name.to_lowercase(), self.eye.latest().ok_or("nothing has been read yet")?);
        let size = |c: &&Control| (c.rect.right - c.rect.left) as i64 * (c.rect.bottom - c.rect.top) as i64;
        let named = r.controls.iter().filter(|c| c.name.to_lowercase().contains(&low));
        named.max_by_key(size).cloned().ok_or(format!("nothing is called {name:?}; see alone shows the whole window"))
    }
}
