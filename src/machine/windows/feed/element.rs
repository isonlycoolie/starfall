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

impl Element {
    fn its_value(&self) -> Result<IUIAutomationValuePattern> {
        unsafe { self.0.GetCurrentPatternAs(UIA_ValuePatternId) }
