//! One control, the way the system holds it.
use crate::desktop::{frame, Window};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::Accessibility::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Button,
    Field,
    Check,
    Radio,
    Combo,
    Link,
    Item,
    Menu,
    Tab,
    Tree,
    Doc,
    Text,
    Slider,
    Row,
    Image,
    Progress,
    Area,
}

impl Kind {
    pub(super) fn of(id: UIA_CONTROLTYPE_ID) -> Option<Kind> {
        Some(match id {
            UIA_ButtonControlTypeId | UIA_SplitButtonControlTypeId => Kind::Button,
            UIA_EditControlTypeId | UIA_SpinnerControlTypeId => Kind::Field,
            UIA_CheckBoxControlTypeId => Kind::Check,
            UIA_RadioButtonControlTypeId => Kind::Radio,
            UIA_ComboBoxControlTypeId => Kind::Combo,
            UIA_HyperlinkControlTypeId => Kind::Link,
            UIA_ListItemControlTypeId => Kind::Item,
            UIA_MenuItemControlTypeId => Kind::Menu,
            UIA_TabItemControlTypeId => Kind::Tab,
            UIA_TreeItemControlTypeId => Kind::Tree,
            UIA_DocumentControlTypeId => Kind::Doc,
            UIA_TextControlTypeId => Kind::Text,
            UIA_SliderControlTypeId => Kind::Slider,
            UIA_DataItemControlTypeId => Kind::Row,
            UIA_ImageControlTypeId => Kind::Image,
            UIA_ProgressBarControlTypeId => Kind::Progress,
            UIA_CustomControlTypeId | UIA_PaneControlTypeId | UIA_GroupControlTypeId => Kind::Area,
            _ => return None,
        })
    }
    pub fn word(self) -> String {
        format!("{self:?}").to_lowercase()
    }
    /// One thing to a person, whatever it is made of.
    pub(super) fn is_single(self) -> bool {
        matches!(
            self,
            Kind::Button | Kind::Link | Kind::Check | Kind::Radio | Kind::Text | Kind::Image | Kind::Progress
        )
    }
    /// Only says something, cannot be used.
    pub fn is_label(self) -> bool {
        matches!(self, Kind::Text | Kind::Area | Kind::Doc | Kind::Progress)
    }
}

#[derive(Clone)]
pub struct Control {
    /// Windows' own identity for it, kept for as long as it exists.
    pub key: Vec<i32>,
    pub kind: Kind,
    pub name: String,
    pub value: String,
    pub state: &'static str,
    pub shortcut: String,
    pub help: String,
    pub out_of_view: bool,
    pub focused: bool,
    pub rect: RECT,
    pub window: Window,
    pub(crate) el: IUIAutomationElement,
}
// Every thread here is in the same COM apartment, where these objects may be shared.
unsafe impl Send for Control {}
unsafe impl Sync for Control {}

pub fn middle(r: RECT) -> POINT {
    POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }
}

impl Control {
    /// Where it is now, if anywhere.
    pub fn rect_now(&self) -> Option<RECT> {
        let r = unsafe { self.el.CurrentBoundingRectangle() }.ok()?;
        (r.right > r.left && r.bottom > r.top).then_some(r)
    }
    /// The point to press, after bringing it into view if needed.
    pub fn place(&self) -> Result<POINT, String> {
        let w = frame(self.window);
        let inside = |p: &POINT| p.x > w.left && p.x < w.right && p.y > w.top && p.y < w.bottom;
        let point = || self.rect_now().map(middle).filter(inside);
        let shown = || !unsafe { self.el.CurrentIsOffscreen() }.is_ok_and(|b| b.as_bool()) && point().is_some();
        if !shown() && self.scroll_into_view() {
            // Things glide to a stop; aim only once they have.
            let (start, mut last) = (Instant::now(), None);
            while start.elapsed() < Duration::from_millis(1200) {
                std::thread::sleep(Duration::from_millis(35));
                let now = self.rect_now().map(|r| (r.left, r.top));
                if now.is_some() && now == last && shown() {
                    break;
                }
                last = now;
            }
        }
        point().ok_or("it is not on screen".into())
    }
    fn scroll_into_view(&self) -> bool {
        unsafe {
            let p = self.el.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId);
            p.and_then(|p| p.ScrollIntoView()).is_ok()
        }
    }
    pub fn value_now(&self) -> String {
        let p = unsafe { self.el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) };
        let v = p.and_then(|p| unsafe { p.CurrentValue() }).unwrap_or_default();
        v.to_string().replace("\r\n", "\n")
    }
    /// Web pages and viewers hold text too, but typing cannot hurt them.
    pub fn writable(&self) -> bool {
        let p = unsafe { self.el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) };
        p.and_then(|p| unsafe { p.CurrentIsReadOnly() }).map_or(true, |r| !r.as_bool())
    }
}
