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
        for mut e in page.el.0.all_about("AXUIElementsForSearchPredicate", question.as_ref()) {
            // The words are inside the link or button, a few steps down.
            for _ in 0..5 {
                let walk = Walk { window: page.window, view: page.rect, in_page: true };
                let c = e.facts(&WANTED).and_then(|f| control(&e, &f, walk));
                if let Some(c) = c.filter(|c| !c.kind.is_label() && c.kind != Kind::Image) {
                    return Some(c);
                }
                e = e.parent()?
            }
        }
        None
    }
    /// Where a choice of an open list is. The list may open inside the control or in a window of its own.
    pub(crate) fn option_at(&self, c: &Control, option: &str) -> Option<Point> {
        let popped = family(c.window).into_iter().filter(|w| *w != c.window).filter_map(root);
        std::iter::once(c.el.0.clone()).chain(popped).find_map(|e| named(&e, option, 6)).map(|e| {
            if Element(e.clone()).scroll_into_view() {
                until(60, || false);
            }
            e.rect().filter(|r| !r.is_empty()).map(middle)
        })?
    }
}

/// Some programs describe their pages only once somebody asks for it.
fn wake(pid: u32) {
    static AWAKE: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
    if AWAKE.lock().unwrap().get_or_insert_default().insert(pid) {
        Ax::program(pid).set("AXManualAccessibility", CFBoolean::new(true));
    }
}

/// The window itself, or the menu in a window that only holds one.
fn root(w: Window) -> Option<Ax> {
    if let Some(e) = element(w) {
        return Some(e);
    }
    let mut e = Ax::program(pid(w)).at(middle(frame(w)))?;
    for _ in 0..6 {
        if matches!(e.role().as_str(), "AXMenu" | "AXList" | "AXTable" | "AXScrollArea") {
            return Some(e);
        }
        e = e.parent()?
    }
    None
}

fn named(from: &Ax, name: &str, depth: usize) -> Option<Ax> {
    let is_it = |e: &Ax| {
        let choice = matches!(e.role().as_str(), "AXMenuItem" | "AXStaticText" | "AXTextField" | "AXRow" | "AXCell");
        choice && ["AXTitle", "AXValue", "AXDescription"].iter().any(|n| e.text(n) == name)
    };
    let inside = from.children();
    let here = inside.iter().find(|e| is_it(e)).cloned();
    here.or_else(|| inside.iter().filter(|_| depth > 0).find_map(|e| named(e, name, depth - 1)))
}

/// The names in the menu bar. What is in an open menu comes with the window that menu is in.
fn menu_bar(pid: u32, found: &mut Vec<Control>) {
    let Some(bar) = Ax::program(pid).one("AXMenuBar") else { return };
    let walk = Walk { window: -(pid as isize), view: bar.rect().unwrap_or_default(), in_page: false };
    // The first one belongs to the system.
    for e in bar.children().into_iter().skip(1) {
        found.extend(e.facts(&WANTED).and_then(|f| control(&e, &f, walk)))
    }
}

/// Goes down one level at a time. A page can be thousands of controls long, so inside one only what is in view is
/// walked; the rest is there as text.
fn visit(e: Ax, walk: Walk, found: &mut Vec<Control>) {
    let Some(f) = e.facts(&WANTED).filter(|_| found.len() < MOST) else { return };
    let role = f.text(ROLE);
    if is_nothing(&role) {
        return;
    }
    let at = found.len();
    let c = control(&e, &f, walk);
    let whole = c.as_ref().is_some_and(|c| !c.name.is_empty() && c.kind.is_single());
    let out_of_view = f.rect(PLACE, SIZE).is_some_and(|r| !r.is_empty() && r.common(&walk.view).is_empty());
    let (row, page) = (matches!(role.as_str(), "AXRow"), role == "AXWebArea");
    let silent = c.as_ref().is_some_and(|c| c.name.is_empty());
    found.extend(c);
    if whole || (walk.in_page && out_of_view) {
        return;
    }
    let mut next = Walk { in_page: walk.in_page || page, ..walk };
    if let Some(r) = f.rect(PLACE, SIZE).filter(|_| is_frame(&role)) {
        next.view = walk.view.common(&r)
    }
    inside(&e, &f, &role).into_iter().for_each(|e| visit(e, next, found));
    if row && silent {
        name_row(at, found)
    }
}

fn inside(e: &Ax, f: &Facts, role: &str) -> Vec<Ax> {
    let many = f.get(CHILDREN).map(elements).unwrap_or_default();
