//! Bringing something straight to how it should end up: a page to a share of its height, words in a text marked.
use super::Reader;
use crate::feed::{middle, Control};
use crate::machine::desktop::{frame, hwnd, Window};
use crate::machine::{high, until};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

const MOST_STEPS: usize = 40;

/// How a thing scrolls up and down, if it does.
fn scrolls(el: &IUIAutomationElement) -> Option<IUIAutomationScrollPattern> {
    unsafe {
        let p: IUIAutomationScrollPattern = el.GetCurrentPatternAs(UIA_ScrollPatternId).ok()?;
        p.CurrentVerticallyScrollable().ok()?.as_bool().then_some(p)
    }
}

impl Reader {
    /// Scrolls what holds this control, or what lies in the middle of the window, to so many hundredths of all there
    /// is. False if it cannot be done.
    pub(crate) fn scroll_to(&self, w: Window, c: Option<&Control>, share: f64) -> bool {
        if high::through(w) {
            return high::scroll_to(w, c, share);
        }
        let from = match c {
            Some(c) => c.el.here().ok().cloned(),
            None => unsafe { self.uia.ElementFromPoint(middle(frame(w))) }.ok(),
        };
        let found = from.and_then(|el| self.around(el)).or_else(|| if c.is_none() { self.largest(w) } else { None });
        let Some(p) = found else { return false };
        let now = || unsafe { p.CurrentVerticalScrollPercent() }.unwrap_or(-1.0);
        let was = now();
        // Some lists only stop at whole rows, so moving at all counts too.
        unsafe { p.SetScrollPercent(UIA_ScrollPatternNoScroll, share) }.is_ok()
            && (until(800, || (now() - share).abs() < 3.0) || now() != was)
    }
    fn around(&self, mut el: IUIAutomationElement) -> Option<IUIAutomationScrollPattern> {
        let up = unsafe { self.uia.ControlViewWalker() }.ok()?;
        for _ in 0..MOST_STEPS {
            if let Some(p) = scrolls(&el) {
                return Some(p);
            }
            el = unsafe { up.GetParentElement(&el) }.ok()?
        }
        None
    }
    fn largest(&self, w: Window) -> Option<IUIAutomationScrollPattern> {
        unsafe {
            let can = VARIANT::from(true);
            let can = self.uia.CreatePropertyCondition(UIA_ScrollVerticallyScrollablePropertyId, &can).ok()?;
            let all = self.uia.ElementFromHandle(hwnd(w)).ok()?.FindAll(TreeScope_Descendants, &can).ok()?;
            let size = |e: &IUIAutomationElement| {
                let r = e.CurrentBoundingRectangle().unwrap_or_default();
                (r.right - r.left) as i64 * (r.bottom - r.top) as i64
            };
            (0..all.Length().ok()?).filter_map(|i| all.GetElement(i).ok()).max_by_key(size).and_then(|e| scrolls(&e))
        }
    }
}
