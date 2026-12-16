//! Carrying out one action.
use super::{action::Action, aim::Aim, worker::*};
use crate::desktop::{self, frame, front, launch, open, pid, title, visible};
use crate::feed::{is_surface, middle, Control, Kind};
use crate::hand::person::{self, quiet};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;

impl Worker {
    pub(super) fn act(&mut self, a: &Action) -> Result<(), String> {
        match a {
            Action::Pause(ms) => return Ok(nap((*ms).min(3000))),
            Action::Wait(words) => return self.wait(words),
            Action::Expect(t, value) => return self.expect(t, value.as_deref()),
            Action::Open(name) => {
                self.before = None;
                let opened = self.open(name);
                self.acted = Instant::now();
                return opened;
            }
            Action::Use(name) => return self.use_window(name),
            _ => {}
        }
        self.hand()?;
        self.follow();
        self.before = self.eye.latest();
        match a {
            Action::Type(text) => self.type_text(text)?,
            Action::Key(combo) => {
                self.ready_for_keys();
                self.typed.sent = combo.to_lowercase().contains("enter");
                self.hand()?.keys(combo)?
            }
            Action::Drag(points) => self.drag(points)?,
            Action::Scroll(lines) => {
                let (at, w) = (middle(frame(self.window)), self.window);
                self.hand()?.scroll(at, *lines, w)?
            }
            Action::Press(t) | Action::Double(t) | Action::Right(t) | Action::Hover(t) => {
                let (at, over) = match self.aim(t)? {
                    Aim::Control(c) => (c.place()?, c.window),
                    Aim::Point(p) => (p, self.window),
                };
                let hand = self.hand()?;
                match a {
                    Action::Hover(_) => hand.hover(at, over)?,
                    Action::Right(_) => hand.right(at, over)?,
                    Action::Double(_) => hand.click(at, over).and_then(|_| hand.click(at, over))?,
                    _ => hand.click(at, over)?,
                }
            }
            Action::Set(t, text) => {
                let c = self.control(t)?;
                self.typed.last = text.trim().to_lowercase();
                self.typed.sent = text.ends_with('\n');
                self.set(&c, text)?
            }
            Action::Check(t, on) => {
                let c = self.control(t)?;
                self.check(&c, *on)?
            }
            Action::Pick(t, option) => {
                let c = self.control(t)?;
                self.pick(&c, option)?
            }
            _ => {}
        }
        self.acted = Instant::now();
        Ok(())
    }
}
