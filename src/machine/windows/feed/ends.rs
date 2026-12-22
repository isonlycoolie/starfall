//! Bringing something straight to how it should end up: a page to a share of its height, words in a text marked.
use super::{element::plain, Element, Reader};
use crate::feed::{middle, span, Control};
use crate::machine::desktop::{frame, hwnd, Window};
use crate::machine::{high, until};
use windows::core::BSTR;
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
    /// What closed menus hold. On Windows they hold nothing until they are opened.
    pub(crate) fn menus(&self, _: Window) -> Vec<Control> {
        vec![]
    }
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

impl Element {
    /// Marks these words, or all from the first to the last.
    pub fn select(&self, from: &str, to: Option<&str>) -> Result<(), String> {
        let el = match self {
            Element::Far(id) => return high::select(*id, from, to),
            Element::Here(el) => el,
        };
        span(&self.all_text(), from, to)?;
        self.mark(el, from, to).map_err(|_| "it does not let its text be marked: drag over it, or use keys".to_string())
    }
    fn mark(&self, el: &IUIAutomationElement, from: &str, to: Option<&str>) -> windows::core::Result<()> {
        unsafe {
            let find = |r: &IUIAutomationTextRange, words: &str| {
                let find = |words: &str| r.FindText(&BSTR::from(words), false, false);
                // Rich text ends its lines with a lone return.
                find(words).or_else(|_| find(&words.replace('\n', "\r")))
            };
            let whole = self.whole()?;
            let part = find(&whole, from)?;
            if let Some(to) = to {
                whole.MoveEndpointByRange(TextPatternRangeEndpoint_Start, &part, TextPatternRangeEndpoint_End)?;
                let last = find(&whole, to)?;
                part.MoveEndpointByRange(TextPatternRangeEndpoint_End, &last, TextPatternRangeEndpoint_End)?;
            }
            part.Select()?;
            let _ = part.ScrollIntoView(true);
            // Some say yes and mark nothing.
            let text: IUIAutomationTextPattern = el.GetCurrentPatternAs(UIA_TextPatternId)?;
            let said = |r: &IUIAutomationTextRange| r.GetText(-1).map(|t| plain(&t.to_string())).unwrap_or_default();
            let marked =
                || text.GetSelection().and_then(|all| all.GetElement(0)).is_ok_and(|r| said(&r) == said(&part));
            until(500, marked).then_some(()).ok_or(windows::Win32::Foundation::E_FAIL.into())
        }
    }
}
