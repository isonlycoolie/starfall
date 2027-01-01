//! Carrying out one action.
use super::{action::*, aim::Aim, consent::Risk, worker::*};
use crate::feed::{is_surface, middle, Control, Kind};
use crate::hand::held;
use crate::hand::person::{self, quiet};
use crate::machine::desktop::{self, frame, front, launch, open, pid, title, visible};
use crate::machine::keys::{for_the_system, named};
use crate::machine::{pointer::nudge, Point};
use std::time::{Duration, Instant};

impl Worker {
    pub(super) fn act(&mut self, a: &Action) -> Result<(), String> {
        if !matches!(a, Action::Pause(_) | Action::Exactly(_)) {
            self.rest_before(a);
            self.sure_of_last(a)?
        }
        use Action::{Exactly, Expect, Pause, Show, Wait};
        if !matches!(a, Show(Some(_)) | Pause(_) | Exactly(_) | Wait(..) | Expect(..)) {
            // What it was about may not be there any more.
            self.unmark()
        }
        match a {
            Action::Show(None) => return Ok(()),
            Action::Pause(ms) => return Ok(self.pause(*ms)),
            Action::Exactly(ms) => return Ok(self.exactly(*ms)),
            Action::Wait(words, _) | Action::Gone(words, _) if !worth_waiting_for(words) => {
                return Err(
                    "those are not words a program shows. Wait for words you expect, or pause with wait 500, then see"
                        .into(),
                )
            }
            Action::Wait(words, patient) => return self.wait(words, *patient),
            Action::Gone(words, patient) => return self.wait_gone(words, *patient),
            Action::Expect(t, value) => return self.expect(t, value.as_deref()),
            Action::Open(name) => {
                if let Some(out) = super::kept::listed(name) {
                    return Err(super::kept::refusal(&out));
                }
                self.before = None;
                let opened = self.open(name);
                self.acted = Instant::now();
                return opened;
            }
            Action::Use(name) => return self.use_window(name),
            Action::Press(t) => {
                if let Some(steps) = self.way(t) {
                    return self.go_through(steps);
                }
            }
            _ => {}
        }
        // Without a window, keys would land in whatever the person has in front. Only the system's own are safe.
        let system = matches!(a, Action::Key(k) if for_the_system(&k.to_lowercase()));
        if self.window == 0 && !system {
            return Err("you have no window yet: open a program or use an open window first".into());
        }
        self.hand()?;
        self.follow();
        self.bring_forward()?;
        self.before = self.eye.latest();
        let here = self.before.as_ref().filter(|r| r.window == self.window);
        let out = here.and_then(|r| super::kept::page_listed(&r.controls)).or_else(|| match a {
            Action::Type(text) | Action::Set(_, text) => super::kept::address_listed(text),
            _ => None,
        });
        if let Some(out) = out {
            return Err(super::kept::refusal(&out));
        }
        match a {
            Action::Type(text) => self.type_text(text)?,
            Action::Key(combo) => {
                self.ready_for_keys()?;
                self.typed.sent = combo.to_lowercase().contains("enter");
                let risk = if super::pay::presses(combo) { self.may_press_focused()? } else { None };
                self.hand()?.keys(combo)?;
                risk.into_iter().for_each(|r| self.team.consent.lock().unwrap().used(r))
            }
            Action::Drag(points) => self.drag(points)?,
            Action::Hold(names, ms) => {
                self.ready_for_keys()?;
                self.hand()?;
                let time = ms.map(Duration::from_millis);
                // From now each look shows the moments before it too.
                crate::sight::motion::follow(self.window, || !held::now().is_empty());
                for n in names {
                    if n == "mouse" {
                        held::hold_button(time)?
                    } else {
                        let k = named(n).ok_or(format!("there is no key {n:?}"))?;
                        held::hold_key(n, k, time)?
                    }
                }
            }
            Action::LetGo(names) => held::let_go(names),
            Action::Play(None) => super::fast::stop(),
            Action::Play(Some(code)) => {
                self.ready_for_keys()?;
                self.hand()?;
                super::fast::start(self.window, code)?
            }
            Action::Move(x, y) => {
                self.hand()?;
                // Pixels of the last picture are more of the screen when it was shrunk.
                let by = self.sight.as_ref().map_or(1.0, |s| s.shrunk);
                nudge((*x as f64 * by).round() as i32, (*y as f64 * by).round() as i32)?
            }
            Action::Scroll(lines) => {
                let (at, w) = (middle(frame(self.window)), self.window);
                self.hand()?.scroll(at, *lines, w)?
            }
            Action::ScrollTo(t, share) => self.scroll_to(t.as_ref(), *share)?,
            Action::Select(t, from, to) => self.select(t.as_ref(), from, to.as_deref())?,
            Action::Press(t) | Action::Double(t) | Action::Right(t) | Action::Hover(t) => {
                let aim = self.aim(t)?;
                if let (Target::Id(id), Aim::Control(c)) = (t, &aim) {
                    self.is_still(*id, c)?
                }
                let so = matches!(&aim, Aim::Control(c) if super::sure::is_so_already(c));
                self.sure.aimed = (!so).then(|| super::sure::Around::of(self.window));
                let was = self.on_menu.take();
                if let Aim::Control(c) = &aim {
                    self.on_menu = (c.kind == Kind::Menu).then_some((c.window, c.rect))
                }
                let risk = match a {
                    Action::Press(_) | Action::Double(_) => self.may_press(&aim)?,
                    _ => None,
                };
                match (a, was, aim) {
                    (Action::Press(_), Some((_, menu)), Aim::Control(c)) if c.kind == Kind::Menu => {
                        self.press_item(&c, &menu)?
                    }
                    (_, _, aim) => {
                        let (at, over) = match aim {
                            Aim::Control(c) => (self.spot(&c)?, c.window),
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
                }
                risk.into_iter().for_each(|r| self.team.consent.lock().unwrap().used(r))
            }
            Action::Show(Some(mark)) => self.show(mark)?,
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
        self.window = 0;
        self.hand()?;
        let (was, old, start, mut new) = (front(), visible(), Instant::now(), 0);
        launch(&program)?;
        until(2500, || {
            let fresh = |w: &desktop::Window| !old.contains(w) && !self.team.belongs_to_another(*w, self.id);
            new = open().into_iter().find(fresh).unwrap_or(0);
            // Or an old one that came forward, because the program only ever has one.
            let f = front();
            let came = f != was && f != 0 && !title(f).is_empty() && !person::active_within(1500);
            if new == 0 && start.elapsed() > Duration::from_millis(900) && came {
                new = f
            }
            new != 0 || person::stopped()
        });
        if new == 0 {
            // It only showed what was already there, or it is slow and the window is picked up when it comes.
            new = open().into_iter().find(|w| title(*w).to_lowercase().contains(&low)).unwrap_or(0)
        }
        if new == 0 {
            self.coming = Some(old);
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

    /// The button that is aimed at, by its name.
    fn may_press(&mut self, aim: &Aim) -> Result<Option<Risk>, String> {
        let button = |c: &&Control| matches!(c.kind, Kind::Button | Kind::Link | Kind::Menu);
        let name = match aim {
            Aim::Control(c) => Some(&**c).filter(button).map(|c| c.name.clone()),
            Aim::Point(p) => {
                let r = self.eye.latest().filter(|r| r.window == self.window);
                let there = |c: &&Control| {
                    let b = &c.rect;
                    !c.out_of_view && p.x >= b.left && p.x < b.right && p.y >= b.top && p.y < b.bottom
                };
                r.and_then(|r| r.controls.iter().filter(button).filter(there).last().map(|c| c.name.clone()))
            }
        };
        name.map_or(Ok(None), |n| self.may(&n))
    }

    /// Keys go to whatever the last press opened, so let it open first.
    fn ready_for_keys(&mut self) -> Result<(), String> {
        let (start, pid) = (Instant::now(), pid(self.window));
        let busy = |me: &Worker| me.acted.elapsed() < Duration::from_millis(25) || quiet(pid) < 35;
        while busy(self) && start.elapsed() < Duration::from_millis(400) {
            nap(3)
        }
        self.follow();
        self.bring_forward()
    }

    fn type_text(&mut self, text: &str) -> Result<(), String> {
        self.ready_for_keys()?;
        if !self.direct && !self.known.has_met(self.window) {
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

    fn drag(&mut self, points: &[Target]) -> Result<(), String> {
        let path: Vec<Point> = points.iter().map(|p| self.place(p)).collect::<Result<_, _>>()?;
        // Dragging from its edge resizes a drawing area instead of drawing on it. Say so at once.
        let holds = |c: &Control, p: &Point| {
            p.x >= c.rect.left - 8 && p.x <= c.rect.right + 8 && p.y >= c.rect.top - 8 && p.y <= c.rect.bottom + 8
        };
        let size = |c: &Control| c.rect_now().map(|r| (r.right - r.left, r.bottom - r.top)).unwrap_or_default();
        let surface = self.before.as_ref().zip(path.first()).and_then(|(r, p)| {
            let around = r.controls.iter().filter(|c| is_surface(c) && holds(c, p));
            around.min_by_key(|c| (c.rect.right - c.rect.left) as i64 * (c.rect.bottom - c.rect.top) as i64).cloned()
        });
        let was = surface.as_ref().map(size);
        let w = self.window;
        self.hand()?.drag(&path, w)?;
        nap(30);
        match (&surface, was) {
            (Some(c), Some(was)) if size(c) != was => {
                let now = size(c);
                let name = if c.name.is_empty() { c.kind.word() } else { c.name.clone() };
                Err(format!(
                    "that resized {name:?} from {}x{} to {}x{} instead of working inside it; undo if not meant, and start well inside its edges",
                    was.0, was.1, now.0, now.1
                ))
            }
            _ => Ok(()),
        }
    }
}

/// "zzzz" or "..." is no word any program shows: waiting for it only loses time.
fn worth_waiting_for(words: &str) -> bool {
    words.split('|').all(|w| {
        let w: Vec<char> = w.trim().to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
        !w.is_empty() && (w.len() < 3 || w.iter().any(|c| *c != w[0]))
    })
}

#[cfg(test)]
mod tests {
    use super::worth_waiting_for;

    #[test]
    fn nonsense_is_not_waited_for() {
        assert!(!worth_waiting_for("zzzz"));
        assert!(!worth_waiting_for("..."));
        assert!(!worth_waiting_for("zzzz|..."));
        assert!(worth_waiting_for("Blank document"));
        assert!(worth_waiting_for("OK"));
        assert!(!worth_waiting_for("zzzz|nothing"));
        assert!(worth_waiting_for("Saved|Done"));
    }
}
