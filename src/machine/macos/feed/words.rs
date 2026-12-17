//! From what a Mac calls things to what they are for a person.
use crate::feed::Kind;

pub fn kind(role: &str, subrole: &str) -> Option<Kind> {
    Some(match (role, subrole) {
        (_, "AXSwitch" | "AXToggle") => Kind::Check,
        (_, "AXTabButton") => Kind::Tab,
        ("AXButton" | "AXMenuButton" | "AXDisclosureTriangle" | "AXColorWell", _) => Kind::Button,
        ("AXTextField" | "AXTextArea" | "AXIncrementor" | "AXDateField" | "AXTimeField", _) => Kind::Field,
        ("AXCheckBox", _) => Kind::Check,
        ("AXRadioButton", _) => Kind::Radio,
        ("AXPopUpButton" | "AXComboBox", _) => Kind::Combo,
        ("AXLink", _) => Kind::Link,
        ("AXMenuItem" | "AXMenuBarItem", _) => Kind::Menu,
        ("AXRow", "AXOutlineRow") => Kind::Tree,
        ("AXRow", _) => Kind::Row,
        ("AXWebArea", _) => Kind::Doc,
        ("AXStaticText", _) => Kind::Text,
        ("AXImage", _) => Kind::Image,
        ("AXSlider", _) => Kind::Slider,
        ("AXProgressIndicator" | "AXLevelIndicator" | "AXBusyIndicator", _) => Kind::Progress,
        ("AXGroup" | "AXLayoutArea" | "AXLayoutItem" | "AXCanvas" | "AXUnknown" | "AXMatte", _) => Kind::Area,
        _ => return None,
    })
}

/// A list can be thousands of rows long. These say which of them are in view.
pub fn is_list(role: &str) -> bool {
    matches!(role, "AXTable" | "AXOutline" | "AXList" | "AXBrowser" | "AXGrid")
}

/// Says nothing a person would use.
pub fn is_nothing(role: &str) -> bool {
    matches!(role, "AXScrollBar" | "AXMenu" | "AXGrowArea" | "AXRuler" | "AXSplitter" | "AXColumn")
}

/// What is in it is cut off at its edges.
pub fn is_frame(role: &str) -> bool {
    matches!(role, "AXScrollArea" | "AXWebArea" | "AXWindow")
}

/// The round buttons of a window carry no name.
pub fn window_button(subrole: &str) -> Option<&'static str> {
    Some(match subrole {
        "AXCloseButton" => "Close",
        "AXMinimizeButton" => "Minimise",
        "AXZoomButton" | "AXFullScreenButton" => "Zoom",
        _ => return None,
    })
}
