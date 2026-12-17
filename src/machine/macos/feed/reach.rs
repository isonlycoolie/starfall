//! Is a control really what lies under a point, or is something over it?
use super::Reader;
use crate::feed::{middle, Control};
use crate::machine::system::{ax::Ax, Point};

const MOST_STEPS: usize = 40;

fn is_within(part: &Ax, whole: &Ax) -> bool {
    let mut step = Some(part.clone());
    for _ in 0..MOST_STEPS {
        match step {
            Some(e) if e == *whole => return true,
            Some(e) => step = e.parent(),
            None => break,
        }
    }
    false
}

fn name(e: &Ax) -> String {
    let names = ["AXTitle", "AXDescription", "AXValue"].map(|n| e.text(n));
    names.into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| "something".into())
}

impl Reader {
    /// The name of whatever covers the control at this point. None if it can be pressed there.
    pub fn covering(&self, c: &Control, at: Point) -> Option<String> {
        let over = self.over(c, at)?;
        // Menus move while they open: what was aimed at may be somewhere else by now.
        let now = c.el.0.rect().map(middle).filter(|now| *now != at);
        now.map_or(Some(over), |now| self.over(c, now))
    }
    fn over(&self, c: &Control, at: Point) -> Option<String> {
        let us = std::process::id();
        // Our own mark lets clicks through while the hand works, but still answers for its place.
        let there = Ax::everything().at(at).filter(|e| e.pid() != us).or_else(|| Ax::program(c.el.0.pid()).at(at))?;
        if there.pid() != c.el.0.pid() {
            return Some(name(&there));
        }
        // A part of it, or a whole it is part of, is still it: many programs only answer for one of the two.
        (!is_within(&there, &c.el.0) && !is_within(&c.el.0, &there)).then(|| name(&there))
    }
}
