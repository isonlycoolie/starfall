//! Bringing something straight to how it should end up: a page to a share of its height, words in a text marked.
use super::{Element, Reader};
use crate::feed::{middle, span, Control};
use crate::machine::desktop::{frame, pid, Window};
use crate::machine::system::{
    ax::{area, Ax},
    Rect,
};
use crate::machine::until;
use objc2_application_services::{AXValue, AXValueType};
use objc2_core_foundation::{CFNumber, CFRange};
use std::ptr::NonNull;

const MOST_STEPS: usize = 40;

/// The bar that says how far down the thing around this one is.
fn bar(from: Ax) -> Option<Ax> {
    let mut step = Some(from);
    for _ in 0..MOST_STEPS {
        let e = step?;
        if let Some(bar) = e.one("AXVerticalScrollBar") {
            return Some(bar);
        }
        step = e.parent()
    }
    None
}

impl Reader {
    /// Scrolls what holds this control, or what lies in the middle of the window, to so many hundredths of all there
    /// is. False if it cannot be done.
    pub(crate) fn scroll_to(&self, w: Window, c: Option<&Control>, share: f64) -> bool {
        let from = c.map(|c| c.el.0.clone()).or_else(|| Ax::program(pid(w)).at(middle(frame(w))));
        let Some(bar) = from.and_then(bar) else { return false };
        let now = || bar.text("AXValue").parse::<f64>().map_or(-1.0, |v| v * 100.0);
        let was = now();
        // Some lists only stop at whole rows, so moving at all counts too.
        bar.set("AXValue", &CFNumber::new_f64(share / 100.0))
            && (until(800, || (now() - share).abs() < 3.0) || now() != was)
    }
}

impl Element {
    /// Where these words stand on the screen. Empty if nobody can say.
    pub fn place_of(&self, words: &str) -> Vec<Rect> {
        let text = self.0.text("AXValue");
        let Ok(part) = span(&text, words, None) else { return vec![] };
        let mut range = CFRange { location: part.start as isize, length: part.len() as isize };
        let range = unsafe { AXValue::new(AXValueType::CFRange, NonNull::from(&mut range).cast()) };
        let shown = range.and_then(|r| self.0.ask_about("AXBoundsForRange", &r)).and_then(|v| area(&v));
        shown.filter(|r| !r.is_empty()).into_iter().collect()
    }
    /// Marks these words, or all from the first to the last.
    pub fn select(&self, from: &str, to: Option<&str>) -> Result<(), String> {
        // Counted in the text as the program holds it, whatever its line ends are.
        let text = self.0.text("AXValue");
        let part = span(if text.is_empty() { self.all_text() } else { text.clone() }.as_str(), from, to)?;
        let mut range = CFRange { location: part.start as isize, length: part.len() as isize };
        let range = unsafe { AXValue::new(AXValueType::CFRange, NonNull::from(&mut range).cast()) };
        let words: Vec<u16> = text.encode_utf16().skip(part.start).take(part.len()).collect();
        let marked = || self.0.text("AXSelectedText") == String::from_utf16_lossy(&words);
        let done =
            !text.is_empty() && range.is_some_and(|r| self.0.set("AXSelectedTextRange", &r)) && until(500, marked);
        done.then_some(()).ok_or("it does not let its text be marked: drag over it, or use keys".into())
    }
}
