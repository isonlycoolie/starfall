//! One control, the way the system holds it.
use super::Limits;
use crate::machine::{
    desktop::{frame, Window},
    feed::Element,
    Point, Rect,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Button,
    Field,
    Check,
    Radio,
    Combo,
    Link,
    Item,
    Menu,
    Tab,
    Tree,
    Doc,
    Text,
    Slider,
    Row,
    Image,
    Progress,
    Area,
}

impl Kind {
    pub fn word(self) -> String {
        format!("{self:?}").to_lowercase()
    }
    /// One thing to a person, whatever it is made of.
    pub(crate) fn is_single(self) -> bool {
        matches!(
            self,
            Kind::Button | Kind::Link | Kind::Check | Kind::Radio | Kind::Text | Kind::Image | Kind::Progress
        )
    }
    /// Only says something, cannot be used.
    pub fn is_label(self) -> bool {
        matches!(self, Kind::Text | Kind::Area | Kind::Doc | Kind::Progress)
    }
}

#[derive(Clone)]
pub struct Control {
    /// The system's own identity for it, kept for as long as it exists.
    pub key: Vec<i32>,
    pub kind: Kind,
    pub name: String,
    pub value: String,
    pub state: &'static str,
    /// There, but not to be used now.
    pub disabled: bool,
    pub shortcut: String,
    pub help: String,
    pub out_of_view: bool,
    pub focused: bool,
    pub rect: Rect,
    pub window: Window,
    pub(crate) el: Element,
}

pub fn middle(r: Rect) -> Point {
    Point { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }
}

impl Control {
    /// Where it is now, if anywhere.
    pub fn rect_now(&self) -> Option<Rect> {
        self.el.rect()
    }
    /// The point to press, after bringing it into view if needed.
    pub fn place(&self) -> Result<Point, String> {
        let w = frame(self.window);
        let inside = |p: &Point| p.x > w.left && p.x < w.right && p.y > w.top && p.y < w.bottom;
        let point = || self.rect_now().map(middle).filter(inside);
        let shown = || !self.el.out_of_view() && point().is_some();
        if !shown() && self.el.scroll_into_view() {
            // Things glide to a stop; aim only once they have.
            let (start, mut last) = (Instant::now(), None);
            while start.elapsed() < Duration::from_millis(1200) {
                std::thread::sleep(Duration::from_millis(35));
                let now = self.rect_now().map(|r| (r.left, r.top));
                if now.is_some() && now == last && shown() {
                    break;
                }
                last = now;
            }
        }
        point().ok_or("it is not on screen".into())
    }
    pub(crate) fn is_silent(&self) -> bool {
        self.name.is_empty() && self.value.is_empty()
    }
    pub fn value_now(&self) -> String {
        self.el.value()
    }
    /// Web pages and viewers hold text too, but typing cannot hurt them.
    pub fn writable(&self) -> bool {
        self.el.writable()
    }
}

/// What one look at a window gave.
pub struct Found {
    pub controls: Vec<Control>,
    /// It looks like a page that is still arriving.
    pub arriving: bool,
    /// Some of it did not answer: what is missing may still be there.
    pub partial: bool,
}

/// What is worth telling of a window.
pub(crate) fn worth_telling(found: Vec<Control>, limits: &Limits) -> Found {
    // Some tell their own buttons after the page, so what comes last says nothing about it.
    let page = |c: &&Control| c.kind == Kind::Doc && !c.out_of_view && c.rect.bottom - c.rect.top > 200;
    let arriving = limits.on_pages == 0 && found.iter().find(page).is_some_and(|c| !c.writable());
    let shown = |c: &Control| !(c.is_silent() && matches!(c.kind, Kind::Text | Kind::Area | Kind::Image));
    Found { controls: found.into_iter().filter(shown).collect(), arriving, partial: limits.partial }
}
