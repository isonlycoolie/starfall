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

    fn open(&mut self, name: &str) -> Result<(), String> {
        let (low, all) = (name.to_lowercase(), &self.team.programs);
        let exact = all.iter().find(|p| p.name.to_lowercase() == low);
        let program = exact.or_else(|| all.iter().find(|p| p.name.to_lowercase().contains(&low)));
        let program = program.ok_or(format!("no program called {name:?} is installed"))?.clone();
        self.window = front();
        self.hand()?;
        let (was, old, start, mut new) = (front(), visible(), Instant::now(), 0);
        launch(&program)?;
        until(2500, || {
            let fresh = |w: &desktop::Window| !old.contains(w) && !self.team.belongs_to_another(*w, self.id);
            new = open().into_iter().find(fresh).unwrap_or(0);
            // Or an old one that came forward, because the program only ever has one.
            let f = front();
            if new == 0 && start.elapsed() > Duration::from_millis(900) && f != was && f != 0 && !title(f).is_empty() {
                new = f
            }
            new != 0 || person::stopped()
        });
        if new == 0 {
            // It is slow. The window is picked up when it comes.
            self.coming = Some(old);
            self.window = front();
            return Ok(());
        }
        self.go_to(new)
    }

    fn use_window(&mut self, name: &str) -> Result<(), String> {
        let (low, all) = (name.to_lowercase(), open());
        let exact = all.iter().find(|w| title(**w).to_lowercase() == low);
        let found = exact.or_else(|| all.iter().find(|w| title(**w).to_lowercase().contains(&low)));
        let w = *found.ok_or(format!("no window called {name:?} is open"))?;
        self.before = None;
        self.go_to(w)
    }

    /// Keys go to whatever the last press opened, so let it open first.
    fn ready_for_keys(&mut self) {
        let (start, pid) = (Instant::now(), pid(self.window));
        let busy = |me: &Worker| me.acted.elapsed() < Duration::from_millis(25) || quiet(pid) < 35;
        while busy(self) && start.elapsed() < Duration::from_millis(400) {
            nap(3)
        }
        self.follow()
    }

    fn type_text(&mut self, text: &str) -> Result<(), String> {
        self.ready_for_keys();
        if !self.known.has_met(self.window) {
            // A program may have brought back something of the person's.
            let holds = |c: &Control| {
                let place = matches!(c.kind, Kind::Doc | Kind::Field) && c.focused && !c.out_of_view;
                place && c.rect.bottom - c.rect.top > 70 && !c.value.trim().is_empty() && c.writable()
            };
            if self.eye.since(self.window, self.acted).is_some_and(|r| r.controls.iter().any(holds)) {
                return Err("this window already holds something you have not seen; look at it first".into());
            }
        }
        self.typed.sent = text.ends_with('\n');
        self.typed.last = text.trim().to_lowercase();
        if !self.typed.sent || text.contains('\t') {
            // One piece is enough to prove it landed. Formulas turn into their results.
            let pieces = text.split(['\n', '\t']).map(|p| p.trim().to_lowercase());
            self.typed.unseen.extend(pieces.into_iter().find(|p| p.len() > 2 && !p.starts_with('=')))
        }
        let w = self.window;
        self.hand()?.type_text(text, w)
    }
}
