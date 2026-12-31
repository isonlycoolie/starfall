//! Marks on the person's screen, when they asked to be shown something.
use super::home::Home;
use super::Still;
use crate::crew::Shown;
use crate::hand::person;
use crate::machine::desktop::{frame, front, Window};
use crate::machine::{own_window as window, Rect};
use slint::ComponentHandle;
use std::cell::Cell;
use std::time::{Duration, Instant};

/// After the last word about it they still look at it for a while.
const STAYS: Duration = Duration::from_secs(30);
/// How often we look whether they still lie on what they mean.
const LOOKS: Duration = Duration::from_millis(150);

#[derive(Default)]
pub struct Showing {
    there: Cell<bool>,
    /// Nothing more is coming, so the marks go once the person goes on.
    ended: Cell<Option<Instant>>,
    /// The window they are on, where it stood, and when we last looked.
    on: Cell<Option<(Window, Rect, Instant)>>,
}

impl Home {
    pub fn show_mark(&self, shown: Option<Shown>) {
        let Some(shown) = shown else { return self.wipe_marks() };
        let (_, unit) = window::spot(self.app.window(), 0.0, 0.0);
        self.showing.there.set(true);
        self.showing.ended.set(None);
        self.showing.on.set(Some((shown.on.0, shown.on.1, Instant::now())));
        self.star.mark(shown, unit, self.app.global::<Still>().get_on())
    }
    pub fn wipe_marks(&self) {
        if self.showing.there.replace(false) {
            self.star.unmark()
        }
        self.showing.ended.set(None)
    }
    pub fn marks_end(&self) {
        if self.showing.there.get() {
            self.showing.ended.set(Some(Instant::now()))
        }
    }
    /// What lies under them moves with the first press or scroll, or another window comes over it, and then they would
    /// point at nothing.
    pub fn watch_marks(&self) {
        if !self.showing.there.get() {
            return;
        }
        if let Some((w, at, _)) = self.showing.on.get().filter(|on| on.2.elapsed() > LOOKS) {
            if front() != w || frame(w) != at {
                return self.wipe_marks();
            }
            self.showing.on.set(Some((w, at, Instant::now())))
        }
        let Some(since) = self.showing.ended.get().map(|t| t.elapsed()) else { return };
        if since > STAYS || person::pressed_within(since.as_millis() as u64) {
            self.wipe_marks()
        }
    }
}
