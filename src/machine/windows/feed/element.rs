//! One control, the way Windows holds it.
use crate::feed::Kind;
use crate::machine::high;
use crate::machine::Rect;
use serde_json::Value;
use windows::core::Result;
use windows::Win32::Foundation::{E_ACCESSDENIED, HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_GETTEXT};

/// Here, or kept by the helper for a window that runs as administrator.
#[derive(Clone)]
pub(crate) enum Element {
    Here(IUIAutomationElement),
    Far(u64),
}
// Every thread here is in the same COM apartment, where these objects may be shared.
unsafe impl Send for Element {}
unsafe impl Sync for Element {}

/// Asks the helper about an element it keeps.
fn far(id: u64, op: &str) -> Value {
    high::element(id, op, 0.0).unwrap_or_default()
}

pub(super) fn kind(id: UIA_CONTROLTYPE_ID) -> Option<Kind> {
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

/// Text with plain line ends. Rich fields break lines with a lone return, and always end with one nobody typed.
pub(super) fn plain(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    text.strip_suffix('\r').unwrap_or(&text).replace('\r', "\n")
}

/// How long a window may take to say what it shows, in ms.
const ANSWER: u32 = 500;

/// What a window calls itself. Nothing if its program does not answer.
fn text_of(w: HWND) -> String {
    let (mut b, mut n) = ([0u16; 256], 0);
    let (size, to) = (WPARAM(b.len()), LPARAM(b.as_mut_ptr() as isize));
    let said = unsafe { SendMessageTimeoutW(w, WM_GETTEXT, size, to, SMTO_ABORTIFHUNG, ANSWER, Some(&mut n)) };
    String::from_utf16_lossy(&b[..if said.0 == 0 { 0 } else { n.min(b.len()) }])
}

impl Element {
    /// The element itself. The helper's have none here.
    pub(super) fn here(&self) -> Result<&IUIAutomationElement> {
        match self {
            Element::Here(el) => Ok(el),
            Element::Far(_) => Err(E_ACCESSDENIED.into()),
        }
    }
    /// The number the helper keeps it by.
    pub(in crate::machine) fn number(&self) -> Option<u64> {
        match self {
            Element::Far(id) => Some(*id),
            Element::Here(_) => None,
        }
    }
    fn its_value(&self) -> Result<IUIAutomationValuePattern> {
        unsafe { self.here()?.GetCurrentPatternAs(UIA_ValuePatternId) }
    }
    /// Where it is now, if anywhere.
    pub fn rect(&self) -> Option<Rect> {
        let r = match self {
            Element::Far(id) => high::rect(&far(*id, "rect"))?,
            Element::Here(el) => unsafe { el.CurrentBoundingRectangle() }.ok()?,
        };
        (r.right > r.left && r.bottom > r.top).then_some(r)
    }
    pub fn out_of_view(&self) -> bool {
        match self {
            Element::Far(id) => far(*id, "out_of_view").as_bool().unwrap_or(false),
            Element::Here(el) => unsafe { el.CurrentIsOffscreen() }.is_ok_and(|b| b.as_bool()),
        }
    }
    pub fn scroll_into_view(&self) -> bool {
        match self {
            Element::Far(id) => far(*id, "scroll_into_view").as_bool().unwrap_or(false),
            Element::Here(el) => unsafe {
                let p = el.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId);
                p.and_then(|p| p.ScrollIntoView()).is_ok()
            },
        }
    }
    pub fn has_keyboard(&self) -> bool {
        match self {
            Element::Far(id) => far(*id, "has_keyboard").as_bool().unwrap_or(false),
            Element::Here(el) => unsafe { el.CurrentHasKeyboardFocus() }.is_ok_and(|b| b.as_bool()),
        }
    }
    pub fn value(&self) -> String {
        if let Element::Far(id) = self {
            return far(*id, "value").as_str().unwrap_or_default().into();
        }
        let v = self.its_value().and_then(|p| unsafe { p.CurrentValue() }).unwrap_or_default();
        plain(&v.to_string())
    }
    pub fn writable(&self) -> bool {
        if let Element::Far(id) = self {
            return far(*id, "writable").as_bool().unwrap_or(true);
        }
        self.its_value().and_then(|p| unsafe { p.CurrentIsReadOnly() }).map_or(true, |r| !r.as_bool())
    }
    /// None if it is neither.
    pub fn is_on(&self) -> Option<bool> {
        let el = match self {
            Element::Far(id) => return far(*id, "is_on").as_bool(),
            Element::Here(el) => el,
        };
        let p = unsafe { el.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) }.ok()?;
        let state = unsafe { p.CurrentToggleState() }.ok()?;
        (state != ToggleState_Indeterminate).then_some(state == ToggleState_On)
    }
    /// What a list shows as chosen. Old ones only say it to whoever asks their window.
    pub fn chosen(&self) -> String {
        let el = match self {
            Element::Far(id) => return far(*id, "chosen").as_str().unwrap_or_default().into(),
            Element::Here(el) => el,
        };
        let own = unsafe { el.CurrentNativeWindowHandle() }.unwrap_or_default();
        if own.is_invalid() {
            return self.value();
        }
        text_of(own)
    }
    pub fn set_number(&self, v: f64) -> std::result::Result<(), String> {
        if let Element::Far(id) = self {
            return high::element(*id, "set_number", v).map(drop);
        }
        let p = unsafe {
            self.here().and_then(|el| el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId))
        };
        p.and_then(|p| unsafe { p.SetValue(v) }).map_err(|e| e.to_string())
    }
    pub(super) fn whole(&self) -> Result<IUIAutomationTextRange> {
        unsafe { self.here()?.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)?.DocumentRange() }
    }
    /// Every word in a page, in view or not.
    pub fn all_text(&self) -> String {
        if let Element::Far(id) = self {
            return far(*id, "all_text").as_str().unwrap_or_default().into();
        }
        self.whole().and_then(|r| unsafe { r.GetText(-1) }).unwrap_or_default().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{plain, text_of};
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WINDOW_EX_STYLE, WS_POPUP};

    #[test]
    fn a_window_that_does_not_answer_holds_nobody_up() {
        let ((tell, hear), (end, over)) = (channel(), channel::<()>());
        // Its thread never looks at its messages, like a program that hangs. It is never shown.
        let hung = std::thread::spawn(move || {
            let (class, name) = (w!("STATIC"), w!("Cities"));
            let made = unsafe {
                CreateWindowExW(WINDOW_EX_STYLE(0), class, name, WS_POPUP, 0, 0, 9, 9, None, None, None, None)
            };
            let made = made.unwrap();
            tell.send((made.0 as isize, text_of(made))).unwrap();
            let _ = over.recv();
        });
        let (window, own) = hear.recv().unwrap();
        let start = Instant::now();
        assert_eq!((own.as_str(), text_of(HWND(window as *mut _)).as_str()), ("Cities", ""));
        assert!(start.elapsed() < Duration::from_secs(2));
        drop(end);
        hung.join().unwrap();
    }

    #[test]
    fn line_ends_read_the_way_they_were_typed() {
        assert_eq!(plain("Back again é\r"), "Back again é");
        assert_eq!(plain("one\rtwo\r"), "one\ntwo");
        assert_eq!(plain("one\r\ntwo\r\n"), "one\ntwo\n");
        assert_eq!(plain("\r"), "");
        assert_eq!(plain("as it is"), "as it is");
    }
}
