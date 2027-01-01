//! Finding what an action is about.
use super::{
    action::{Action, Target},
    worker::*,
};
use crate::feed::{as_words, told_name, Control, Kind};
use crate::hand::person::{self, quiet};
use crate::machine::desktop::{family, frame, pid, Window};
use crate::machine::{pointer, Point, Rect};
use std::time::{Duration, Instant};

pub(super) enum Aim {
    Control(Box<Control>),
    Point(Point),
}

/// How far a control's name is from the one asked for. None if it does not begin with it.
fn distance(called: &str, name: &str) -> Option<(bool, bool)> {
    let (called_low, low) = (as_words(called), as_words(told_name(name)));
    called_low.starts_with(&low).then(|| (called != name, called_low != low))
}

/// The best control whose name begins with this: exact first, then in view.
pub(super) fn pick(all: &[Control], name: &str) -> Option<Control> {
    let usable = |c: &&Control| !c.kind.is_label() && !c.disabled;
    let mut found: Vec<_> = all.iter().filter(usable).filter_map(|c| Some((distance(&c.name, name)?, c))).collect();
    found.sort_by_key(|(far, c)| (*far, c.out_of_view));
    // Something out of view may have no place yet; it gets one when it is brought into view.
    found.into_iter().map(|(_, c)| c).find(|c| c.rect_now().is_some() || c.out_of_view).cloned()
}

/// Where the pointer turns on its way from a menu to an item: down first into one that opened below, and sideways
/// first into one beside it. What opened below lies under the middle of the menu.
fn corner(from: Point, to: Point, menu: &Rect, item: &Rect) -> Point {
    let middle = (menu.left + menu.right) / 2;
    let other_row = to.y < menu.top || to.y >= menu.bottom;
    if other_row && item.left <= middle && item.right > middle {
        Point { x: from.x, y: to.y }
    } else {
        Point { x: to.x, y: from.y }
    }
}

/// The dots only say that it will ask something more.
fn same_item(called: &str, name: &str) -> bool {
    let bare = |s: &str| as_words(s).trim_end_matches(['…', '.', ' ']).to_string();
    bare(called) == bare(name)
}

/// Where else a control can be pressed when something lies over its middle.
fn quarters(r: Rect) -> [Point; 4] {
    let (x, y) = ((r.right - r.left) / 4, (r.bottom - r.top) / 4);
    let at = |x, y| Point { x, y };
    [at(r.left + x, r.top + y), at(r.right - x, r.top + y), at(r.left + x, r.bottom - y), at(r.right - x, r.bottom - y)]
}

fn holds(r: &Rect, p: &Point) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// Is this spot of a control taken by another one in it, such as the cross on a tab? A press there does something else.
fn is_anothers(rect: &Rect, p: &Point, mut others: impl Iterator<Item = Rect>) -> bool {
    let within =
        |r: &Rect| r.left >= rect.left && r.right <= rect.right && r.top >= rect.top && r.bottom <= rect.bottom;
    others.any(|r| r != *rect && within(&r) && holds(&r, p))
}

/// "File > Export > PDF": the presses that lead there.
fn way(name: &str) -> Option<Vec<&str>> {
    let steps: Vec<&str> = name.split(" > ").map(str::trim).collect();
    (steps.len() > 1 && steps.iter().all(|s| !s.is_empty())).then_some(steps)
}

impl Worker {
    /// The presses a name stands for, unless something is called exactly that.
    pub(super) fn way(&self, t: &Target) -> Option<Vec<String>> {
        let Target::Name(name) = t else { return None };
        let steps = way(name)?;
        (!self.shows(name)).then(|| steps.into_iter().map(String::from).collect())
    }
    /// Is something here called this?
    pub(super) fn shows(&self, name: &str) -> bool {
        self.eye.latest().filter(|r| r.window == self.window).is_some_and(|r| pick(&r.controls, name).is_some())
    }
    /// Presses one after the other. In a menu that opened, only what is in it counts: a toolbar behind it can have a
    /// "font size" where the menu has a "Font".
    pub(super) fn go_through(&mut self, steps: Vec<String>) -> Result<(), String> {
        let there = self.eye.latest().filter(|r| r.window == self.window);
        let before: Vec<_> = there.iter().flat_map(|r| &r.controls).map(|c| (c.name.clone(), c.rect)).collect();
        let mut pressed = self.walk(&steps, &before);
        // Right after a menu closed, the system can swallow a press, or take it as closing the one that opens.
        for _ in 0..2 {
            if pressed.is_ok() || !self.unopened || person::stopped() {
                break;
            }
            pressed = self.walk(&steps, &before)
        }
        pressed?;
        // That the menu closed is not yet what came of it.
        self.before = there;
        Ok(())
    }
    /// `unopened` says afterwards whether it ended because no menu was there. Nothing was chosen then.
    fn walk(&mut self, steps: &[String], before: &[(String, Rect)]) -> Result<(), String> {
        (self.on_menu, self.unopened) = (None, false);
        for step in steps {
            self.behind = self.on_menu.map(|(w, _)| (w, before.to_vec()));
            let pressed = self.act(&Action::Press(Target::Name(step.clone())));
            self.behind = None;
            pressed?
        }
        Ok(())
    }
    /// An item of the menu that is open, as soon as it is there. One that opened in a window of its own is new even if
    /// the same one was still fading out before.
    fn item(&mut self, name: &str, menu: Window, behind: &[(String, Rect)]) -> Result<Control, String> {
        let (mut found, mut all, start) = (None, vec![], Instant::now());
        self.unopened = false;
        until(2500, || {
            self.follow();
            let Some(r) = self.eye.since(self.window, self.acted) else { return person::stopped() };
            let is_new = |c: &&Control| c.window != menu || !behind.iter().any(|(n, r)| *n == c.name && *r == c.rect);
            all = r.controls.iter().filter(|c| c.kind == Kind::Menu).filter(is_new).cloned().collect();
            found = all.iter().find(|c| same_item(&c.name, name) && !c.disabled).cloned();
            self.unopened = all.is_empty() && start.elapsed() > Duration::from_millis(900);
            found.is_some() || self.unopened || person::stopped()
        });
        found.or_else(|| pick(&all, name)).ok_or(format!("nothing called {name:?} is in that menu"))
    }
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
    pub(super) fn point(&self, (x, y): (i32, i32)) -> Point {
        let f = frame(self.window);
        Point { x: f.left + x, y: f.top + y }
    }
    /// From the state we hold, or as soon as it appears.
    fn named(&mut self, name: &str) -> Result<Control, String> {
        if let Some((menu, behind)) = self.behind.take() {
            return self.item(name, menu, &behind);
        }
        let held = self.eye.latest().filter(|r| r.window == self.window);
        if let Some(r) = held {
            if let Some(c) = pick(&r.controls, name).or_else(|| pick(&self.reader.on_page(&r, name), name)) {
                return Ok(c);
            }
        }
        // A pause before it is time to look for it.
        let start = self.patient.take().unwrap_or_else(Instant::now).max(Instant::now());
        while start.elapsed() < Duration::from_secs(4) && !person::stopped() {
            // The program has finished and it is not there.
            if start.elapsed() > Duration::from_millis(1500) && quiet(pid(self.window)) > 1000 {
                break;
            }
            self.follow();
            let heard = person::changes(pid(self.window));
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
            nap(5);
            person::await_change(pid(self.window), heard, 10);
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

    /// Presses an item after `menu` was pressed, without touching any other menu on the way: that one would open
    /// instead, and its item would get the press.
    pub(super) fn press_item(&mut self, c: &Control, menu: &Rect) -> Result<(), String> {
        let (from, to) = (pointer::at(), self.spot(c)?);
        let there = self.hand()?.hover_by(Some(corner(from, to, menu, &c.rect)), to, c.window);
        // Another one may have opened after all.
        let other = self.reader.covering(c, to).filter(|name| *name != c.name);
        if there.is_err() || other.is_some() || !c.rect_now().is_some_and(|r| holds(&r, &to)) {
            self.unopened = true;
            return there.and(Err(format!("{:?} is not under the pointer any more", c.name)));
        }
        self.hand()?.click(to, c.window)
    }

    /// Where to press it, once nothing else lies over it.
    pub(super) fn spot(&self, c: &Control) -> Result<Point, String> {
        let at = c.place()?;
        let mut over = None;
        // A menu inside a menu takes its time to open, and is told of before it is there.
        until(if c.kind == Kind::Menu { 2500 } else { 500 }, || {
            // The menu it opened is called the same.
            over = self.reader.covering(c, at).filter(|name| c.kind != Kind::Menu || *name != c.name);
            over.is_none() || person::stopped()
        });
        let Some(name) = over else { return c.place() };
        self.beside(c).ok_or(format!("{name:?} lies over it"))
    }
    /// A part of it that nothing lies over.
    fn beside(&self, c: &Control) -> Option<Point> {
        let r = self.eye.latest().filter(|r| r.window == self.window)?;
        let (rect, window) = (c.rect_now()?, frame(c.window));
        let others = || r.controls.iter().filter(|c| !c.kind.is_label()).map(|c| c.rect);
        let free = |p: &Point| holds(&window, p) && !is_anothers(&rect, p, others());
        quarters(rect).into_iter().filter(free).find(|p| self.reader.covering(c, *p).is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_fits_as_it_was_told() {
        assert_eq!(distance("Save", "Save"), Some((false, false)));
        assert_eq!(distance("Save\u{a0}as", "save as"), Some((true, false)));
        assert_eq!(distance("Save as", "Save"), Some((true, true)));
        assert_eq!(distance("Do not save", "Save"), None);
        let long = "a very long name ".repeat(10);
        assert!(distance(&long, &crate::feed::cut(&long, 110)).is_some());
    }

    #[test]
    fn the_pointer_touches_no_other_menu_on_its_way() {
        let turn = |menu: [i32; 4], item: [i32; 4]| {
            let rect = |[left, top, right, bottom]: [i32; 4]| Rect { left, top, right, bottom };
            let middle = |r: &Rect| Point { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
            let (menu, item) = (rect(menu), rect(item));
            let at = corner(middle(&menu), middle(&item), &menu, &item);
            (at.x, at.y)
        };
        // Notepad: View, with Help right beside it, then Zoom, then Zoom In.
        assert_eq!(turn([204, 109, 243, 128], [207, 131, 351, 153]), (223, 142));
        assert_eq!(turn([207, 131, 351, 153], [351, 131, 618, 153]), (484, 142));
        // A Mac: Edit, then Find, then Find Next, whose menu lies a little over the one before.
        assert_eq!(turn([159, 0, 203, 24], [155, 327, 389, 349]), (181, 338));
        assert_eq!(turn([155, 327, 389, 349], [384, 371, 605, 393]), (494, 338));
    }

    #[test]
    fn an_item_of_a_menu_is_called_exactly_that() {
        assert!(same_item("Save As…", "save as") && same_item("Export", "Export..."));
        assert!(!same_item("font size", "Font") && !same_item("TextEdit", "Text"));
    }

    #[test]
    fn a_way_through_menus_is_one_name() {
        assert_eq!(way("File > Export > PDF"), Some(vec!["File", "Export", "PDF"]));
        assert_eq!(way("Next >"), None);
        assert_eq!(way("a>b"), None);
    }

    #[test]
    fn other_places_are_inside_and_not_on_something_else() {
        let tab = Rect { left: 100, top: 10, right: 300, bottom: 50 };
        let cross = Rect { left: 240, top: 15, right: 260, bottom: 45 };
        let places = quarters(tab);
        assert!(places.iter().all(|p| holds(&tab, p)));
        let free = places.iter().filter(|p| !is_anothers(&tab, p, [tab, cross].into_iter())).count();
        assert_eq!(free, 2, "the cross takes the two on the right");
    }
}
