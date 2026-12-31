//! For what words cannot tell: a seat plan, a map, a chart. Never the feed, only when the AI asks, and only of the
//! window it works in. A picture goes to the person's own AI and is not kept.
pub(crate) mod motion;
pub(crate) mod ripple;
pub(crate) mod sheet;
pub(crate) mod shrink;

use crate::feed::Control;
use crate::machine::desktop::{frame, Window};
use crate::machine::{capture, Point, Rect};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

static ALLOWED: AtomicBool = AtomicBool::new(true);
/// The person decides whether pictures may be taken at all.
pub fn allow(on: bool) {
    ALLOWED.store(on, SeqCst)
}

/// An AI shrinks anything larger itself, and then its spots would no longer be ours.
const LONGEST: f64 = 1400.0;
const MOST: f64 = 1_100_000.0;
/// Around a small part, so it can be told where it belongs.
const MARGIN: i32 = 40;

/// Colours row by row, three bytes each.
pub(crate) struct Picture {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

/// A part of a window as it was seen, and how to get from a spot in it back to the screen.
pub struct Sight {
    pub png: String,
    pub width: i32,
    pub height: i32,
    window: Window,
    /// From the corner of what was asked for to the corner of the picture.
    shift: Point,
    of: Option<Control>,
    pub(crate) shrunk: f64,
    /// What the next one is compared with.
    pixels: Option<Picture>,
}

fn corner(window: Window, of: &Option<Control>) -> Option<Point> {
    let r = of.as_ref().map_or(Some(frame(window)), Control::rect_now)?;
    Some(Point { x: r.left, y: r.top })
}

/// How many pixels of a window one pixel of its picture stands for.
pub(crate) fn shrinks(w: f64, h: f64) -> f64 {
    (w.max(h) / LONGEST).max((w * h / MOST).sqrt()).max(1.0)
}

/// Of a picture to watch: at most 640 pixels wide.
pub(crate) fn watch_scale(window: Window) -> f64 {
    let r = frame(window);
    ((r.right - r.left) as f64 / 640.0).max(1.0)
}

/// Of a picture of the whole window as `see` would take it now.
pub(crate) fn picture_scale(window: Window) -> f64 {
    let r = frame(window);
    shrinks((r.right - r.left) as f64, (r.bottom - r.top) as f64)
}

/// The whole window as one small picture to watch, at most 640 pixels wide. Like any picture, only if the person allows
/// them; it stays on this computer.
pub(crate) fn frame_of(window: Window) -> Result<Picture, String> {
    frame_at(window, watch_scale(window))
}

/// The whole window, one pixel of the picture for `by` of the window.
pub(crate) fn frame_at(window: Window, by: f64) -> Result<Picture, String> {
    if !ALLOWED.load(SeqCst) {
        return Err("the person does not want pictures taken, so nothing can be watched".into());
    }
    capture::small(window, frame(window), by)
}

impl Sight {
    /// A picture made here of a part of `window` starting `shift` from its corner, so its spots can be pressed.
    pub(crate) fn placed(mut self, window: Window, shift: Point) -> Sight {
        (self.window, self.shift) = (window, shift);
        self
    }
}

impl Picture {
    pub(crate) fn smaller(self, by: f64) -> Picture {
        shrink::shrink(self, by)
    }
    /// The part from (left, top) of so many pixels, as far as there is one.
    pub(crate) fn part(&self, left: i32, top: i32, width: i32, height: i32) -> Picture {
        let (left, top) = (left.clamp(0, self.width - 1), top.clamp(0, self.height - 1));
        let (width, height) = (width.min(self.width - left).max(1), height.min(self.height - top).max(1));
        let mut pixels = Vec::with_capacity((width * height * 3) as usize);
        for y in top..top + height {
            let from = ((y * self.width + left) * 3) as usize;
            pixels.extend_from_slice(&self.pixels[from..from + (width * 3) as usize]);
        }
        Picture { width, height, pixels }
    }
}

impl Sight {
    /// `part` is on the screen; nothing means the whole window. `of` is the control it belongs to, if any.
    pub fn of(window: Window, part: Option<Rect>, of: Option<Control>) -> Result<Sight, String> {
        if !ALLOWED.load(SeqCst) {
            return Err("the person does not want pictures taken; go on with words, or ask them".into());
        }
        let edge = frame(window);
        let r = part.unwrap_or(edge);
        let r = Rect {
            left: (r.left - MARGIN).max(edge.left),
            top: (r.top - MARGIN).max(edge.top),
            right: (r.right + MARGIN).min(edge.right),
            bottom: (r.bottom + MARGIN).min(edge.bottom),
        };
        if r.right - r.left < 8 || r.bottom - r.top < 8 {
            return Err("that part is not in view".into());
        }
        let full = capture::capture(window, r)?;
        if full.pixels.chunks_exact(3).all(|p| p == &full.pixels[..3]) {
            return Err("this window does not let itself be seen".into());
        }
        let shrunk = shrinks(full.width as f64, full.height as f64);
        let small = shrink::shrink(full, shrunk);
        let from = corner(window, &of).ok_or("that part is gone")?;
        Ok(Sight {
            png: STANDARD.encode(shrink::png(&small)?),
            width: small.width,
            height: small.height,
            window,
            shift: Point { x: r.left - from.x, y: r.top - from.y },
            of,
            shrunk,
            pixels: Some(small),
        })
    }
    /// Where it differs from one taken before of the same place, in its own pixels. `None` if they do not compare.
    pub(crate) fn changes(&self, before: &Sight) -> Option<Vec<ripple::Wave>> {
        let same = self.window == before.window
            && (self.shift.x, self.shift.y) == (before.shift.x, before.shift.y)
            && self.shrunk == before.shrunk
            && self.of.as_ref().map(|c| &c.key) == before.of.as_ref().map(|c| &c.key);
        same.then_some(())?;
        ripple::ripple(before.pixels.as_ref()?, self.pixels.as_ref()?)
    }
    pub fn bytes(&self) -> Vec<u8> {
        STANDARD.decode(&self.png).unwrap_or_default()
    }
    /// Where a spot in the picture is on the screen now, even if the part has moved since.
    pub fn spot(&self, window: Window, (x, y): (i32, i32)) -> Result<Point, String> {
        if window != self.window {
            return Err("the last picture was of another window; see this one first".into());
        }
        if x < 0 || y < 0 || x > self.width || y > self.height {
            return Err(format!("the last picture is only {}x{}", self.width, self.height));
        }
        let from = corner(window, &self.of).ok_or("what the picture showed is gone; see again")?;
        let real = |v: i32| ((v as f64 + 0.5) * self.shrunk) as i32;
        Ok(Point { x: from.x + self.shift.x + real(x), y: from.y + self.shift.y + real(y) })
    }
}
