//! Reads a window, with one question for each control in it.
use super::element::Element;
use super::words::{is_frame, is_list, is_nothing, kind};
use crate::feed::{middle, worth_telling, Control, Kind};
use crate::machine::desktop::{element, family, frame, pid, Window};
use crate::machine::system::{ax::*, Point, Rect};
use crate::machine::{hooks, until};
use objc2_application_services::AXUIElement;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFString, CFType, Type};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{LazyLock, Mutex};

pub struct Reader;

/// More than this is not a window any more but a list of everything.
const MOST: usize = 6000;
/// Of a longer list only what is in view is read.
const LONG: usize = 100;

const ROLE: usize = 0;
const SUBROLE: usize = 1;
const TITLE: usize = 2;
const DESCRIPTION: usize = 3;
const VALUE: usize = 4;
const PLACE: usize = 5;
const SIZE: usize = 6;
const ENABLED: usize = 7;
const FOCUSED: usize = 8;
const SELECTED: usize = 9;
const EXPANDED: usize = 10;
const HELP: usize = 11;
const CHILDREN: usize = 12;
const HINT: usize = 13;
const ADDRESS: usize = 14;
const LABEL: usize = 15;
static WANTED: LazyLock<Names> = LazyLock::new(|| {
    Names::new(&[
        "AXRole",
        "AXSubrole",
        "AXTitle",
        "AXDescription",
        "AXValue",
        "AXPosition",
        "AXSize",
        "AXEnabled",
        "AXFocused",
        "AXSelected",
        "AXExpanded",
        "AXHelp",
        "AXChildren",
        "AXPlaceholderValue",
        "AXURL",
        "AXTitleUIElement",
    ])
});

/// Where a walk is: which window, what of it is in view, and whether it is inside a page.
#[derive(Clone, Copy)]
struct Walk {
    window: Window,
    view: Rect,
    in_page: bool,
}

impl Reader {
    pub fn new() -> Result<Reader, String> {
        if !allowed() {
            return Err("starfall is not allowed to use this Mac yet. Open System Settings, Privacy & Security, Accessibility, and turn starfall on".into());
        }
        if !hooks::are_set() {
            return Err("it cannot notice your hand, so it will not drive. Start starfall again".into());
        }
        Ax::everything();
        Ok(Reader)
    }
    /// Everything in a window, and whether it looks like a page that is still arriving.
    pub fn read(&self, w: Window) -> Result<(Vec<Control>, bool), String> {
        wake(pid(w));
        let (mut found, root) = (vec![], root(w).ok_or("it does not say what is in it")?);
        let walk = Walk { window: w, view: frame(w), in_page: false };
        if root.role() != "AXMenu" {
            menu_bar(pid(w), &mut found)
        }
        root.children().into_iter().for_each(|e| visit(e, walk, &mut found));
        Ok(worth_telling(found))
    }
    /// Only what carries exactly this name.
    pub fn read_named(&self, w: Window, name: &str) -> Result<Vec<Control>, String> {
        Ok(self.read(w)?.0.into_iter().filter(|c| c.name == name).collect())
    }
    /// Something on a page that carries these words and can be used.
    pub(crate) fn usable_at(&self, page: &Control, words: &str) -> Option<Control> {
        let (one, most) = (CFString::from_str(words), CFNumber::new_i32(8));
        let keys = ["AXDirection", "AXResultsLimit", "AXSearchText", "AXSearchKey"].map(CFString::from_static_str);
        let (on, any) = (CFString::from_static_str("AXDirectionNext"), CFString::from_static_str("AXAnyTypeSearchKey"));
        let values: [&CFType; 4] = [&on, &most, &one, &any];
        let question = CFDictionary::from_slices(&keys.each_ref().map(|k| &**k), &values);
