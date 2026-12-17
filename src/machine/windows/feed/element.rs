//! One control, the way Windows holds it.
use crate::feed::Kind;
use crate::machine::Rect;
use windows::core::Result;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_GETTEXT};

#[derive(Clone)]
pub(crate) struct Element(pub IUIAutomationElement);
// Every thread here is in the same COM apartment, where these objects may be shared.
unsafe impl Send for Element {}
unsafe impl Sync for Element {}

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

impl Element {
    fn its_value(&self) -> Result<IUIAutomationValuePattern> {
        unsafe { self.0.GetCurrentPatternAs(UIA_ValuePatternId) }
    }
    /// Where it is now, if anywhere.
    pub fn rect(&self) -> Option<Rect> {
        let r = unsafe { self.0.CurrentBoundingRectangle() }.ok()?;
        (r.right > r.left && r.bottom > r.top).then_some(r)
    }
    pub fn out_of_view(&self) -> bool {
        unsafe { self.0.CurrentIsOffscreen() }.is_ok_and(|b| b.as_bool())
    }
    pub fn scroll_into_view(&self) -> bool {
        unsafe {
            let p = self.0.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId);
            p.and_then(|p| p.ScrollIntoView()).is_ok()
        }
    }
    pub fn has_keyboard(&self) -> bool {
        unsafe { self.0.CurrentHasKeyboardFocus() }.is_ok_and(|b| b.as_bool())
    }
    pub fn value(&self) -> String {
        let v = self.its_value().and_then(|p| unsafe { p.CurrentValue() }).unwrap_or_default();
        plain(&v.to_string())
    }
    pub fn writable(&self) -> bool {
        self.its_value().and_then(|p| unsafe { p.CurrentIsReadOnly() }).map_or(true, |r| !r.as_bool())
    }
    pub fn is_on(&self) -> Option<bool> {
        let p = unsafe { self.0.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) }.ok()?;
        unsafe { p.CurrentToggleState() }.ok().map(|s| s == ToggleState_On)
    }
    /// What a list shows as chosen. Old ones only say it to whoever asks their window.
    pub fn chosen(&self) -> String {
        let own = unsafe { self.0.CurrentNativeWindowHandle() }.unwrap_or_default();
        if own.is_invalid() {
            return self.value();
        }
        let mut b = [0u16; 256];
        let n = unsafe { SendMessageW(own, WM_GETTEXT, Some(WPARAM(256)), Some(LPARAM(b.as_mut_ptr() as isize))) };
        String::from_utf16_lossy(&b[..(n.0 as usize).min(256)])
    }
    pub fn set_number(&self, v: f64) -> std::result::Result<(), String> {
        let p = unsafe { self.0.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId) };
        p.and_then(|p| unsafe { p.SetValue(v) }).map_err(|e| e.to_string())
    }
    pub(super) fn whole(&self) -> Result<IUIAutomationTextRange> {
        unsafe { self.0.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)?.DocumentRange() }
    }
    /// Every word in a page, in view or not.
    pub fn all_text(&self) -> String {
        self.whole().and_then(|r| unsafe { r.GetText(-1) }).unwrap_or_default().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn line_ends_read_the_way_they_were_typed() {
        assert_eq!(plain("Back again é\r"), "Back again é");
        assert_eq!(plain("one\rtwo\r"), "one\ntwo");
        assert_eq!(plain("one\r\ntwo\r\n"), "one\ntwo\n");
        assert_eq!(plain("\r"), "");
        assert_eq!(plain("as it is"), "as it is");
    }
}
