//! Noticing the person's own hand and what programs change. Windows marks every event that came from a program:
//! anything unmarked is the person's own.
use crate::hand::person;
use std::sync::{mpsc, Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Milliseconds since the machine was started.
pub fn now() -> u64 {
    unsafe { GetTickCount64() }
}

/// Windows tells of every program without being asked to.
pub fn follow(_pid: u32) {}

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && (*(l.0 as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0 {
        person::used_mouse(w.0 as u32 == WM_MOUSEMOVE)
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let key = &*(l.0 as *const KBDLLHOOKSTRUCT);
    let theirs = key.flags.0 & LLKHF_INJECTED.0 == 0 && matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    if code >= 0 && theirs && person::used_key(key.vkCode == VK_ESCAPE.0 as u32) {
        return LRESULT(1);
    }
    CallNextHookEx(None, code, w, l)
}

/// In the helper, changes go to starfall instead.
static FORWARD: Mutex<Option<mpsc::Sender<u32>>> = Mutex::new(None);

unsafe extern "system" fn on_change(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object != OBJID_CURSOR.0 && object != OBJID_CARET.0 {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        match FORWARD.lock().unwrap().as_ref() {
            Some(to) => drop(to.send(pid)),
            None => person::changed(pid),
        }
    }
}

const CHANGES: [(u32, u32); 2] =
    [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND), (EVENT_OBJECT_CREATE, EVENT_OBJECT_ACCELERATORCHANGE)];

/// Every change in any program, by its number, for the helper to pass on.
pub(super) fn on_changes(to: mpsc::Sender<u32>) {
    *FORWARD.lock().unwrap() = Some(to);
    std::thread::spawn(|| unsafe {
        for (from, to) in CHANGES {
            SetWinEventHook(from, to, None, Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
    });
}

/// Starts watching. False if the system does not let us.
pub fn watch() -> bool {
    let (ready, watching) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0);
        let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0);
        for (from, to) in CHANGES {
            SetWinEventHook(from, to, None, Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let _ = ready.send(mouse.is_ok() && keys.is_ok());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
    });
    watching.recv().unwrap_or(false)
}
