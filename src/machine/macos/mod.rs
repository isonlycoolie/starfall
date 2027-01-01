//! macOS. Places are in the system's points from the top left corner of the main screen, for windows, controls and
//! the pointer alike.
pub(crate) mod alarm;
mod ax;
pub(crate) mod capture;
pub(crate) mod clipboard;
pub(crate) mod clock;
pub mod desktop;
pub mod feed;
pub mod high;
pub(crate) mod hooks;
pub(crate) mod keys;
pub(crate) mod library;
pub(crate) mod locate;
mod main_thread;
pub(crate) mod mic;
pub(crate) mod own_window;
pub(crate) mod permissions;
pub(crate) mod pointer;
pub(crate) mod replace;
pub(crate) mod run;
pub(crate) mod secret;
pub(crate) mod sheet;
pub(crate) mod shortcut;
pub(crate) mod sound;

use objc2_core_foundation::{CGPoint, CGRect};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl From<CGRect> for Rect {
    fn from(r: CGRect) -> Rect {
        let (left, top) = (r.origin.x, r.origin.y);
        let whole = |v: f64| v.round() as i32;
        Rect {
            left: whole(left),
            top: whole(top),
            right: whole(left + r.size.width),
            bottom: whole(top + r.size.height),
        }
    }
}
impl From<Point> for CGPoint {
    fn from(p: Point) -> CGPoint {
        CGPoint { x: p.x as f64, y: p.y as f64 }
    }
}

impl Rect {
    fn holds(&self, p: Point) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }
    /// What both have in common. Empty if they do not touch.
    fn common(&self, o: &Rect) -> Rect {
        let (left, top) = (self.left.max(o.left), self.top.max(o.top));
        Rect { left, top, right: self.right.min(o.right).max(left), bottom: self.bottom.min(o.bottom).max(top) }
    }
    fn is_empty(&self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
}

pub const NAME: &str = "macOS";
/// Every Mac can draw. A question of the system's, like the one for the keychain, may stop the window for long.
pub const DRIVERS_FAIL: bool = false;
/// What the AI has to know about this system besides the rules.
pub const RULES: &str = include_str!("rules.txt");
