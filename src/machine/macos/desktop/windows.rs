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
