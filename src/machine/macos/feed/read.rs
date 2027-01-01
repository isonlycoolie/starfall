//! Reads a window, with one question for each control in it.
use super::element::{Element, MIXED};
use super::wake::{is_waking, wake};
use super::words::{is_frame, is_list, is_nothing, kind, window_button};
use crate::feed::{middle, worth_telling, Control, Found, Kind, Limits};
use crate::machine::desktop::{element, family, frame, pid, Window};
use crate::machine::system::{ax::*, Point, Rect};
use crate::machine::{hooks, keys, until};
use objc2_application_services::AXUIElement;
use objc2_core_foundation::{CFDictionary, CFNumber, CFString, CFType, Type};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;
use std::time::Duration;

pub struct Reader;

/// More than this is not a window any more but a list of everything.
const MOST: usize = 6000;
/// Nor is one that takes longer to say what is in it.
const LONGEST: Duration = Duration::from_secs(5);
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
const MARK: usize = 16;
const LETTER: usize = 17;
const HELD: usize = 18;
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
        "AXMenuItemMarkChar",
        "AXMenuItemCmdChar",
        "AXMenuItemCmdModifiers",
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
        if !(hooks::watch() && hooks::are_set()) {
            return Err("it cannot notice your hand, so it will not drive. Start starfall again".into());
        }
        Ax::be_patient();
        Ok(Reader)
    }
    /// Everything in a window.
    pub fn read(&self, w: Window) -> Result<Found, String> {
        wake(pid(w));
        let (mut found, root) = (vec![], root(w).ok_or("it does not say what is in it")?);
        let walk = Walk { window: w, view: frame(w), in_page: false };
        if root.role() != "AXMenu" {
            menu_bar(pid(w), &mut found)
        }
        let mut limits = Limits::new(LONGEST, 10 * MOST);
        root.children().into_iter().for_each(|e| visit(e, walk, &mut limits, &mut found));
        let waking = is_waking(pid(w), limits.on_pages > 0);
        let told = worth_telling(found, &limits);
        Ok(Found { arriving: told.arriving || waking, ..told })
    }
    /// What stands around a control: all in the part of the window that is `up` steps above it. None if it is gone, or if
    /// there are more than `most`.
    pub(crate) fn near(&self, c: &Control, up: usize, most: usize) -> Option<Vec<Control>> {
        let top = (0..up).try_fold(c.el.0.clone(), |e, _| e.parent())?;
        let walk = Walk { window: c.window, view: frame(c.window), in_page: true };
        let (mut found, mut limits) = (vec![], Limits::new(LONGEST, most));
        top.children().into_iter().for_each(|e| visit(e, walk, &mut limits, &mut found));
        (!limits.partial && !found.is_empty()).then_some(found)
    }
    /// Only what carries exactly this name.
    pub fn read_named(&self, w: Window, name: &str) -> Result<Vec<Control>, String> {
        Ok(self.read(w)?.controls.into_iter().filter(|c| c.name == name).collect())
    }
    /// What the closed menus of its program hold. The system knows it without opening them.
    pub(crate) fn menus(&self, w: Window) -> Vec<Control> {
        let (mut bar, mut found) = (vec![], vec![]);
        menu_bar(pid(w), &mut bar);
        let walk = Walk { window: w, view: Rect::default(), in_page: false };
        // Lists of fonts and services can be endless, and nobody waits long for a search.
        let mut limits = Limits::new(Duration::from_millis(1500), 1500);
        bar.iter().for_each(|c| below(&c.el.0, &c.name, walk, &mut limits, &mut found));
        found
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
            // A long menu reaches beyond its window, and jumps to what someone types.
            let popups: Vec<Window> = family(c.window).into_iter().filter(|w| *w != c.window).collect();
            let hidden = || !e.rect().is_some_and(|r| popups.iter().any(|w| frame(*w).holds(middle(r))));
            if e.role() == "AXMenuItem" && !popups.is_empty() && hidden() {
                let _ = option.encode_utf16().try_for_each(keys::write);
                until(300, || !hidden());
            }
            if Element(e.clone()).scroll_into_view() {
                until(60, || false);
            }
            e.rect().filter(|r| !r.is_empty()).map(middle)
        })?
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
    // A list of fonts has hundreds of choices: one question for each, not four.
    static SAID: LazyLock<Names> = LazyLock::new(|| Names::new(&["AXRole", "AXTitle", "AXValue", "AXDescription"]));
    let is_it = |e: &Ax| {
        let Some(f) = e.facts(&SAID) else { return false };
        let choice = matches!(f.text(0).as_str(), "AXMenuItem" | "AXStaticText" | "AXTextField" | "AXRow" | "AXCell");
        choice && (1..4).any(|i| f.text(i) == name)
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

/// What an item of a menu holds, open or not, each with the way to it as its name.
fn below(item: &Ax, way: &str, walk: Walk, limits: &mut Limits, found: &mut Vec<Control>) {
    for e in item.children().iter().filter(|e| e.role() == "AXMenu").flat_map(Ax::children) {
        if !limits.count() {
            return;
        }
        let Some(mut c) = e.facts(&WANTED).and_then(|f| control(&e, &f, walk)) else { continue };
        c.name = format!("{way} > {}", c.name);
        if limits.enter(&c.key) {
            below(&e, &c.name, walk, limits, found);
            limits.leave()
        }
        found.push(c)
    }
}

/// Goes down one level at a time. A page can be thousands of controls long, so inside one only what is in view is
/// walked; the rest is there as text.
fn visit(e: Ax, walk: Walk, limits: &mut Limits, found: &mut Vec<Control>) {
    // Most of what is walked is only there to hold something, and is not kept.
    limits.partial |= found.len() >= MOST;
    if found.len() >= MOST || !limits.count() {
        return;
    }
    let Some(f) = e.facts(&WANTED) else {
        // One that vanished meanwhile has no role any more.
        limits.partial |= !e.role().is_empty();
        return;
    };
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
    limits.on_pages += c.iter().filter(|c| walk.in_page && c.kind != Kind::Doc && !c.is_silent()).count();
    found.extend(c);
    if whole || (walk.in_page && out_of_view) || !limits.enter(&key(&e)) {
        return;
    }
    let mut next = Walk { in_page: walk.in_page || page, ..walk };
    if let Some(r) = f.rect(PLACE, SIZE).filter(|_| is_frame(&role)) {
        next.view = walk.view.common(&r)
    }
    inside(&e, &f, &role).into_iter().for_each(|e| visit(e, next, limits, found));
    limits.leave();
    if row && silent {
        name_row(at, found)
    }
}

fn inside(e: &Ax, f: &Facts, role: &str) -> Vec<Ax> {
    let many = f.get(CHILDREN).map(elements).unwrap_or_default();
    if is_list(role) && many.len() > LONG {
        let seen = ["AXVisibleRows", "AXVisibleChildren"].iter().map(|n| e.many(n)).find(|v| !v.is_empty());
        return seen.unwrap_or(many);
    }
    many
}

/// A row is called by the words in it. When there is nothing else in it, they need not be told again.
fn name_row(at: usize, found: &mut Vec<Control>) {
    let words = |c: &Control| if c.name.is_empty() { c.value.clone() } else { c.name.clone() };
    let said: Vec<String> = found[at + 1..].iter().map(words).filter(|w| !w.is_empty()).collect();
    let Some(row) = found.get_mut(at) else { return };
    row.name = said.join(" | ");
    if found[at + 1..].iter().all(|c| matches!(c.kind, Kind::Text | Kind::Area | Kind::Image)) {
        found.truncate(at + 1)
    }
}

fn control(e: &Ax, f: &Facts, walk: Walk) -> Option<Control> {
    let (role, subrole) = (f.text(ROLE), f.text(SUBROLE));
    let kind = kind(&role, &subrole)?;
    let rect = f.rect(PLACE, SIZE).unwrap_or_default();
    let out_of_view = rect.is_empty() || rect.common(&walk.view).is_empty();
    let mut value = match kind {
        // What is in a password field is never read.
        _ if subrole == "AXSecureTextField" => String::new(),
        Kind::Link | Kind::Doc => f.text(ADDRESS),
        Kind::Check | Kind::Radio | Kind::Tab | Kind::Menu | Kind::Image | Kind::Area => String::new(),
        _ => f.text(VALUE),
    };
    let label = || f.get(LABEL).and_then(|l| l.downcast_ref::<AXUIElement>()).map(|l| Ax(l.retain()).text("AXValue"));
    let names = [f.text(TITLE), f.text(DESCRIPTION)];
    let mut name = names.into_iter().find(|n| !n.is_empty()).or_else(label).unwrap_or_default();
    if kind == Kind::Text && !value.is_empty() {
        name = std::mem::take(&mut value)
    }
    if name.is_empty() {
        name = f.text(HINT)
    }
    let help = match window_button(&subrole) {
        Some(called) => {
            name = called.into();
            String::new()
        }
        None => f.text(HELP),
    };
    if kind == Kind::Menu && name.is_empty() {
        return None; // the line between two groups
    }
    Some(Control {
        key: key(e),
        kind,
        state: state(f, kind, role == "AXDisclosureTriangle" || role == "AXMenuButton"),
        disabled: f.yes(ENABLED) == Some(false),
        value: value.chars().take(20_000).collect(),
        shortcut: shortcut(f),
        help: if help == name { String::new() } else { help },
        name,
        out_of_view,
        focused: f.yes(FOCUSED) == Some(true),
        rect,
        window: walk.window,
        el: Element(e.clone()),
    })
}

fn state(f: &Facts, kind: Kind, opens: bool) -> &'static str {
    match f.yes(EXPANDED) {
        Some(true) => return "open",
        // Some programs say this of everything, even of what cannot open.
        Some(false) if matches!(kind, Kind::Combo | Kind::Tree | Kind::Row) || opens => return "closed",
        _ => {}
    }
    if kind == Kind::Menu && !f.text(MARK).is_empty() {
        return "on";
    }
    let on = f.yes(VALUE) == Some(true);
    if kind == Kind::Check && f.text(VALUE) == MIXED {
        return "mixed";
    }
    if kind == Kind::Check {
        return if on { "on" } else { "off" };
    }
    let chosen = matches!(kind, Kind::Radio | Kind::Tab) && on;
    if chosen || f.yes(SELECTED) == Some(true) {
        "selected"
    } else {
        ""
    }
}

/// What a menu says one can press instead.
fn shortcut(f: &Facts) -> String {
    let letter = f.text(LETTER).to_lowercase();
    if letter.trim().is_empty() {
        return String::new();
    }
    let held = f.text(HELD).parse().unwrap_or(0);
    let keys = [(8, 0, "cmd+"), (4, 4, "ctrl+"), (2, 2, "option+"), (1, 1, "shift+")];
    keys.iter().filter(|(bit, set, _)| held & bit == *set).map(|k| k.2).chain([letter.as_str()]).collect()
}

/// The system's own identity for it, kept for as long as it exists.
fn key(e: &Ax) -> Vec<i32> {
    let mut h = DefaultHasher::new();
    let of: &CFType = &e.0;
    of.hash(&mut h);
    let n = h.finish();
    vec![e.pid() as i32, (n >> 32) as i32, n as i32]
}
