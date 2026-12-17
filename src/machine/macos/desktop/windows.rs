//! The windows on screen. No program is known by name here.
use crate::machine::system::{ax::Ax, Rect};
use objc2_application_services::AXError;
use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// A window's number. The menu bar of a program stands outside of its windows, so it counts as one of its own:
/// minus the number of the program.
pub type Window = isize;

/// Menus and lists that popped up lie on this layer, ordinary windows on none.
const POPPED_UP: i64 = 101;
const MODAL: i64 = 8;

/// What the window server says about a window.
struct Told {
    window: Window,
    pid: u32,
    layer: i64,
    frame: Rect,
    program: String,
    shown: bool,
    /// It is on its way out: closed menus take a moment to fade.
    fading: bool,
}

type Facts = CFDictionary<CFString, CFType>;

fn number(d: &Facts, key: &CFString) -> Option<i64> {
    d.get(key)?.downcast_ref::<CFNumber>()?.as_i64()
}

fn told(d: &Facts) -> Option<Told> {
    unsafe {
        let mut frame = CGRect::default();
        let bounds = d.get(kCGWindowBounds)?.downcast::<CFDictionary>().ok()?;
        CGRectMakeWithDictionaryRepresentation(Some(&bounds), &mut frame);
        Some(Told {
            window: number(d, kCGWindowNumber)? as Window,
            pid: number(d, kCGWindowOwnerPID)? as u32,
            layer: number(d, kCGWindowLayer)?,
            frame: frame.into(),
            program: d
                .get(kCGWindowOwnerName)
                .and_then(|n| Some(n.downcast_ref::<CFString>()?.to_string()))
                .unwrap_or_default(),
            fading: d
                .get(kCGWindowAlpha)
                .and_then(|a| a.downcast_ref::<CFNumber>()?.as_f64())
                .is_some_and(|a| a < 0.99),
            shown: d.get(kCGWindowIsOnscreen).and_then(|v| crate::machine::system::ax::yes(&v)).unwrap_or(false),
        })
    }
}

fn list(which: CGWindowListOption, of: u32) -> Vec<Told> {
    let Some(all) = CGWindowListCopyWindowInfo(which, of) else { return vec![] };
    // That is what the window server promises to give.
    let all = unsafe { CFRetained::cast_unchecked::<CFArray<Facts>>(all) };
    all.iter().filter_map(|d| told(&d)).collect()
}

fn about(w: Window) -> Option<Told> {
    if w <= 0 {
        return None;
    }
    list(CGWindowListOption::OptionIncludingWindow, w as u32).into_iter().find(|t| t.window == w)
}

fn on_screen() -> Vec<Told> {
    let which = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let us = std::process::id();
    list(which, 0).into_iter().filter(|t| t.pid != us).collect()
}

pub fn pid(w: Window) -> u32 {
    static KNOWN: Mutex<Option<HashMap<Window, u32>>> = Mutex::new(None);
    if w <= 0 {
        return -w as u32;
    }
    if let Some(pid) = KNOWN.lock().unwrap().get_or_insert_default().get(&w) {
        return *pid;
    }
    let Some(t) = about(w) else { return 0 };
    KNOWN.lock().unwrap().get_or_insert_default().insert(w, t.pid);
    t.pid
}

/// The window as its program describes it. Menus that popped up have none.
pub(crate) fn element(w: Window) -> Option<Ax> {
    static KNOWN: Mutex<Option<HashMap<Window, Ax>>> = Mutex::new(None);
    if w <= 0 {
        return None;
    }
    let known = KNOWN.lock().unwrap().get_or_insert_default().get(&w).cloned();
    if let Some(e) = known.filter(|e| e.ask("AXRole").is_ok()) {
        return Some(e);
    }
    let program = Ax::program(pid(w));
    let mut all = program.many("AXWindows");
    // The list can be empty while its windows are on another desktop.
    all.extend(["AXFocusedWindow", "AXMainWindow"].iter().filter_map(|n| program.one(n)));
    let found = all.into_iter().find(|e| e.window() == Some(w as u32))?;
    KNOWN.lock().unwrap().get_or_insert_default().insert(w, found.clone());
    Some(found)
}

pub fn title(w: Window) -> String {
    let title = element(w).map(|e| e.text("AXTitle")).unwrap_or_default();
    // Some programs put marks in their titles that nobody can see, or write again.
    let unseen = |c: &char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}');
    title.chars().filter(|c| !unseen(c)).collect()
}

pub fn exists(w: Window) -> bool {
    about(w).is_some_and(|t| t.shown) || element(w).is_some()
}

/// It had two seconds to answer and did not.
pub fn frozen(w: Window) -> bool {
    Ax::everything();
    w > 0 && Ax::program(pid(w)).ask("AXRole").err() == Some(AXError::CannotComplete)
}

/// The window in front, or 0 when it is our own.
pub fn front() -> Window {
    let Some(program) = Ax::everything().one("AXFocusedApplication") else {
        return on_screen().iter().find(|t| t.layer == 0).map_or(0, |t| t.window);
    };
    if program.pid() == std::process::id() {
        return 0;
    }
    let window = program.one("AXFocusedWindow").or_else(|| program.one("AXMainWindow"));
    window.and_then(|w| w.window()).map_or(0, |w| w as Window)
}

pub fn frame(w: Window) -> Rect {
    if w < 0 {
        return Ax::program(pid(w)).one("AXMenuBar").and_then(|b| b.rect()).unwrap_or_default();
    }
    about(w).map(|t| t.frame).unwrap_or_default()
}

/// The name of the program behind a window.
pub fn program_of(w: Window) -> String {
    about(w).map(|t| t.program.to_lowercase()).unwrap_or_default()
}

/// Every window really on the desktop, front first. Our own are left out.
pub fn visible() -> Vec<Window> {
    on_screen().iter().filter(|t| (0..=MODAL).contains(&t.layer)).map(|t| t.window).collect()
}

/// The ones a person would see as windows.
pub fn open() -> Vec<Window> {
    visible().into_iter().filter(|w| !title(*w).is_empty()).collect()
}

/// Did this window pop out of that one: a menu, a list?
pub fn pops_from(w: Window, top: Window) -> bool {
    about(w).is_some_and(|t| t.layer == POPPED_UP && t.pid == pid(top))
}

/// A window and everything that popped out of it, the window itself last.
pub fn family(top: Window) -> Vec<Window> {
    let of = pid(top);
    let popped = |t: &&Told| t.layer == POPPED_UP && t.pid == of && t.window != top && !t.fading;
    let mut v: Vec<Window> = on_screen().iter().filter(popped).map(|t| t.window).collect();
    v.push(top);
    v
}
