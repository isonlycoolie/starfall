//! Moving, pressing, dragging and scrolling.
use super::{person::still_ours, Hand};
use crate::machine::desktop::Window;
use crate::machine::pointer::{at, hold, press, put, reaches, wheel, Button};
use crate::machine::{until, Point};
use std::time::{Duration, Instant};

/// Travels there in `time`, giving way the moment the person touches the mouse.
/// The left button, held down by a drag. Dropped, it lets go, so no button stays down after starfall is done.
struct Held;
impl Drop for Held {
    fn drop(&mut self) {
        let _ = hold(false);
    }
}

fn travel(from: Point, to: Point, time: Duration, ease: impl Fn(f64) -> f64) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < time {
        let k = ease(start.elapsed().as_secs_f64() / time.as_secs_f64());
        let part = |a: i32, b: i32| a + ((b - a) as f64 * k) as i32;
        put(Point { x: part(from.x, to.x), y: part(from.y, to.y) })?;
        std::thread::sleep(Duration::from_millis(1));
        still_ours()?;
    }
    put(to)
}

impl Hand {
    /// Goes there and makes sure the right window is underneath.
    pub fn hover(&mut self, to: Point, top: Window) -> Result<(), String> {
        self.hover_by(None, to, top)
    }
    /// The same, round a corner. In a menu that is open, the straight way can touch the menu next to it, which then
    /// opens instead.
    pub fn hover_by(&mut self, corner: Option<Point>, to: Point, top: Window) -> Result<(), String> {
        still_ours()?;
        let from = at();
        if let Some(tell) = &self.on_move {
            tell(from, to)
        }
        let slowing = |t: f64| 1.0 - (1.0 - t).powi(3);
        match corner {
            Some(corner) => {
                travel(from, corner, self.glide / 2, slowing)?;
                travel(corner, to, self.glide / 2, slowing)?
            }
            None => travel(from, to, self.glide, slowing)?,
        }
        // A menu can be told of while it still fades in: until then, what is behind it would get the press.
        if !until(600, || reaches(to, top) || still_ours().is_err()) {
            return Err("another window is covering it".into());
        }
        still_ours()
    }
    pub fn click(&mut self, to: Point, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        press(Button::Left)
    }
    pub fn right(&mut self, to: Point, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        press(Button::Right)
    }
    pub fn scroll(&mut self, to: Point, lines: i32, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        wheel(lines)
    }
    /// Holds the button and moves through the points. Programs that draw look at the pointer once
    /// per frame, so each leg lasts a few frames.
    pub fn drag(&mut self, points: &[Point], top: Window) -> Result<(), String> {
        let [first, _, ..] = points else { return Err("a drag needs two points".into()) };
        self.hover(*first, top)?;
        hold(true)?;
        // Let go however this ends: stopped half way, refused, or a panic on the way.
        let held = Held;
        std::thread::sleep(Duration::from_millis(12));
        let moved = points.windows(2).try_for_each(|leg| {
            let far = ((leg[1].x - leg[0].x) as f64).hypot((leg[1].y - leg[0].y) as f64);
            travel(leg[0], leg[1], Duration::from_secs_f64((far / 12000.0).clamp(0.008, 0.06)), |t| t)
        });
        std::thread::sleep(Duration::from_millis(12));
        std::mem::forget(held);
        hold(false)?;
        moved
    }
}
