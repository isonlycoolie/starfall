//! Finding what an action is about.
use super::{action::Target, worker::*};
use crate::desktop::{family, frame, pid, Window};
use crate::feed::{Control, Kind};
use crate::hand::person::{self, quiet};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;

pub(super) enum Aim {
    Control(Box<Control>),
    Point(POINT),
}

/// The best control whose name begins with this: exact first, then in view.
fn pick(all: &[Control], name: &str) -> Option<Control> {
    let low = name.to_lowercase();
    let usable = |c: &&Control| !c.kind.is_label() && c.state != "disabled";
    let mut found: Vec<&Control> =
        all.iter().filter(usable).filter(|c| c.name.to_lowercase().starts_with(&low)).collect();
    found.sort_by_key(|c| (c.name != name, c.name.to_lowercase() != low, c.out_of_view));
    // Something out of view may have no place yet; it gets one when it is brought into view.
    found.into_iter().find(|c| c.rect_now().is_some() || c.out_of_view).cloned()
}

impl Worker {
    pub(super) fn aim(&mut self, t: &Target) -> Result<Aim, String> {
        match t {
            Target::Name(name) => self.named(name).map(|c| Aim::Control(Box::new(c))),
            Target::At(..) | Target::Seen(..) => self.place(t).map(Aim::Point),
            Target::Id(id) => {
                let c = self.known.get(*id).ok_or(format!("{id} is gone"))?;
                Ok(Aim::Control(Box::new(c.clone())))
            }
        }
    }
    pub(super) fn control(&mut self, t: &Target) -> Result<Control, String> {
        match self.aim(t)? {
            Aim::Control(c) => Ok(*c),
            Aim::Point(_) => Err("this needs a name or an id, not a point".into()),
        }
    }
    /// From the window's corner to the screen.
    pub(super) fn point(&self, (x, y): (i32, i32)) -> POINT {
        let f = frame(self.window);
        POINT { x: f.left + x, y: f.top + y }
    }
    /// From the state we hold, or as soon as it appears.
    fn named(&mut self, name: &str) -> Result<Control, String> {
        let held = self.eye.latest().filter(|r| r.window == self.window);
        if let Some(r) = held {
            if let Some(c) = pick(&r.controls, name).or_else(|| pick(&self.reader.on_page(&r, name), name)) {
                return Ok(c);
            }
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(4) && !person::stopped() {
            // The program has finished and it is not there.
            if start.elapsed() > Duration::from_millis(1500) && quiet(pid(self.window)) > 1000 {
                break;
            }
            self.follow();
            let quick = |w: Window| self.reader.read_named(w, name).ok().and_then(|v| pick(&v, name));
            if let Some(c) = family(self.window).into_iter().find_map(quick) {
                return Ok(c);
            }
            if let Some(c) = self
                .eye
                .since(self.window, self.acted)
                .and_then(|r| pick(&r.controls, name).or_else(|| pick(&self.reader.on_page(&r, name), name)))
            {
                return Ok(c);
            }
            nap(15)
        }
        // Last, anything that only mentions it.
        let low = name.to_lowercase();
        let mentions = |c: &&Control| {
            low.len() > 3
                && !matches!(c.kind, Kind::Text | Kind::Area | Kind::Doc)
                && c.name.to_lowercase().contains(&low)
        };
        let found = self.eye.latest().and_then(|r| r.controls.iter().find(mentions).cloned());
        found.ok_or(format!("nothing called {name:?} appeared"))
    }

    /// Where to press it, once nothing else lies over it.
    pub(super) fn spot(&self, c: &Control) -> Result<POINT, String> {
        let at = c.place()?;
        let mut over = None;
        until(500, || {
            over = self.reader.covering(c, at);
            over.is_none() || person::stopped()
        });
        match over {
            None => c.place(),
            Some(name) => Err(format!("{name:?} lies over it")),
        }
    }
}
