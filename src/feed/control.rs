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
    /// Only says something, cannot be used.
    pub fn is_label(self) -> bool {
        matches!(self, Kind::Text | Kind::Area | Kind::Doc | Kind::Progress)
    }
}
