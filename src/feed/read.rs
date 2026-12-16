//! Reads a window in one round trip.
use super::{Control, Kind};
use crate::desktop::{hwnd, Window};
use windows::core::{Result, BSTR};
use windows::Win32::System::{Com::*, Ole::*, Variant::VARIANT};
use windows::Win32::UI::Accessibility::*;

pub struct Reader {
    pub(crate) uia: IUIAutomation,
    wanted: IUIAutomationCacheRequest,
}

const PROPERTIES: [UIA_PROPERTY_ID; 15] = [
    UIA_NamePropertyId,
    UIA_ControlTypePropertyId,
    UIA_IsEnabledPropertyId,
    UIA_IsOffscreenPropertyId,
    UIA_IsPasswordPropertyId,
    UIA_ValueValuePropertyId,
    UIA_ToggleToggleStatePropertyId,
    UIA_SelectionItemIsSelectedPropertyId,
    UIA_BoundingRectanglePropertyId,
    UIA_RuntimeIdPropertyId,
    UIA_AcceleratorKeyPropertyId,
    UIA_HelpTextPropertyId,
    UIA_HasKeyboardFocusPropertyId,
    UIA_ExpandCollapseExpandCollapseStatePropertyId,
    UIA_RangeValueValuePropertyId,
];
const PATTERNS: [UIA_PATTERN_ID; 5] = [
    UIA_RangeValuePatternId,
    UIA_ValuePatternId,
    UIA_TogglePatternId,
    UIA_SelectionItemPatternId,
    UIA_ExpandCollapsePatternId,
];
