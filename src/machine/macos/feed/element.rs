//! One control, the way a Mac holds it.
use super::words::is_frame;
use crate::machine::system::{ax::Ax, Rect};
use objc2_core_foundation::CFNumber;

#[derive(Clone)]
pub(crate) struct Element(pub Ax);

const MOST_STEPS: usize = 40;

/// What a box says that is only half ticked.
pub(super) const MIXED: &str = "2";

impl Element {
    /// Where it is now, if anywhere.
    pub fn rect(&self) -> Option<Rect> {
        self.0.rect().filter(|r| !r.is_empty())
    }
    /// Cut off by anything it lies in?
    pub fn out_of_view(&self) -> bool {
        let Some(rect) = self.rect() else { return true };
        let mut up = self.0.parent();
        for _ in 0..MOST_STEPS {
            let Some(e) = up else { break };
            let role = e.role();
            if is_frame(&role) && e.rect().is_some_and(|f| rect.common(&f).is_empty()) {
                return true;
            }
            if role == "AXWindow" {
                break;
            }
            up = e.parent()
        }
        false
    }
    pub fn scroll_into_view(&self) -> bool {
        self.0.perform("AXScrollToVisible")
    }
    pub fn has_keyboard(&self) -> bool {
        self.0.yes("AXFocused") == Some(true)
    }
    pub fn value(&self) -> String {
        let v = if self.0.text("AXSubrole") == "AXSecureTextField" { String::new() } else { self.0.text("AXValue") };
        v.replace("\r\n", "\n").replace('\r', "\n")
    }
    pub fn writable(&self) -> bool {
        self.0.can_set("AXValue")
    }
    /// None if it is neither.
    pub fn is_on(&self) -> Option<bool> {
        self.0.yes("AXValue").filter(|_| self.0.text("AXValue") != MIXED)
    }
    /// What a list shows as chosen.
    pub fn chosen(&self) -> String {
        self.value()
    }
    pub fn set_number(&self, v: f64) -> Result<(), String> {
        let set = self.0.set("AXValue", &CFNumber::new_f64(v));
        set.then_some(()).ok_or("it does not take a number".into())
    }
    /// Every word in a page, in view or not.
    pub fn all_text(&self) -> String {
        let whole = self.0.ask_about("AXTextMarkerRangeForUIElement", &self.0 .0);
        let said = whole.and_then(|r| self.0.ask_about("AXStringForTextMarkerRange", &r));
        said.and_then(|v| crate::machine::system::ax::text(&v)).unwrap_or_else(|| self.value())
    }
}
