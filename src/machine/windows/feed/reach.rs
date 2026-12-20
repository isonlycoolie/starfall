//! Is a control really what lies under a point, or is something over it?
use super::{Element, Reader};
use crate::feed::Control;
use crate::machine::high;
use crate::machine::Point;
use windows::core::Result;
use windows::Win32::UI::Accessibility::*;

const MOST_STEPS: usize = 40;

impl Reader {
    /// The name of whatever covers the control at this point. None if it can be pressed there.
    pub fn covering(&self, c: &Control, at: Point) -> Option<String> {
        let el = match &c.el {
            Element::Far(id) => return high::covering(c, *id, at),
            Element::Here(el) => el,
        };
        let there = unsafe { self.uia.ElementFromPoint(at) }.ok()?;
        // A part of it, or a whole it is part of, is still it: many programs only answer for one of the two.
        if self.is_within(&there, el).unwrap_or(true) || self.is_within(el, &there).unwrap_or(true) {
            return None;
        }
        Some(unsafe { there.CurrentName() }.unwrap_or_default().to_string())
    }
    fn is_within(&self, part: &IUIAutomationElement, whole: &IUIAutomationElement) -> Result<bool> {
        unsafe {
            let up = self.uia.ControlViewWalker()?;
            let mut step = part.clone();
            for _ in 0..MOST_STEPS {
                if self.uia.CompareElements(&step, whole)?.as_bool() {
                    return Ok(true);
                }
                match up.GetParentElement(&step) {
                    Ok(parent) => step = parent,
                    Err(_) => break,
                }
            }
            Ok(false)
        }
    }
}
