//! Noticing the person's own hand, and the moment a program goes quiet.
use super::TAKEN;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::{mpsc, Mutex, Once};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::*;

static ACTING: AtomicBool = AtomicBool::new(false);
static TOUCHED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static SPEAKS: AtomicBool = AtomicBool::new(false);
static MOVES: AtomicU32 = AtomicU32::new(0);
static LAST_TOUCH: AtomicU64 = AtomicU64::new(0);
/// When each program last said something of its own changed.
static CHANGED: Mutex<Option<HashMap<u32, u64>>> = Mutex::new(None);

fn now() -> u64 {
    unsafe { GetTickCount64() }
}

/// How long a program has been quiet, in ms. Windows announces changes, so nothing is polled.
pub fn quiet(pid: u32) -> u64 {
    let last = CHANGED.lock().unwrap().as_ref().and_then(|m| m.get(&pid).copied()).unwrap_or(0);
    now().saturating_sub(last)
}

/// Has the person used the mouse or keyboard in the last `ms`?
pub fn active_within(ms: u64) -> bool {
    now().saturating_sub(LAST_TOUCH.load(SeqCst)) < ms
}

/// Nothing more of what is going on should be done.
pub fn stopped() -> bool {
    STOP.load(SeqCst) || INTERRUPTED.load(SeqCst)
}
/// It is over, not only changed.
pub fn gave_up() -> bool {
    STOP.load(SeqCst)
}
/// The person said something new: leave the rest of this step and hear them.
pub fn interrupt(on: bool) {
    INTERRUPTED.store(on, SeqCst)
}
/// Someone seems to speak: wait at the next safe place until it is known what they want.
pub fn speaks(on: bool) {
    SPEAKS.store(on, SeqCst)
}
pub fn is_speaking() -> bool {
    SPEAKS.load(SeqCst) && !stopped()
}
pub fn stop() {
    STOP.store(true, SeqCst)
}
pub fn clear_stop() {
    STOP.store(false, SeqCst);
    INTERRUPTED.store(false, SeqCst)
}

static WHEN_ACTING: Mutex<Option<Box<dyn Fn(bool) + Send>>> = Mutex::new(None);
/// Calls this whenever the hand starts or stops working.
pub fn when_acting(tell: impl Fn(bool) + Send + 'static) {
    *WHEN_ACTING.lock().unwrap() = Some(Box::new(tell))
}

/// Only while acting does a touch interrupt. While the AI thinks, the mouse is the person's.
pub fn acting(on: bool) {
    MOVES.store(0, SeqCst);
    if on {
        TOUCHED.store(false, SeqCst)
    }
    ACTING.store(on, SeqCst);
    if let Some(tell) = &*WHEN_ACTING.lock().unwrap() {
        tell(on)
    }
}

pub(super) fn still_ours() -> Result<(), String> {
    if TOUCHED.load(SeqCst) {
        Err(TAKEN.into())
    } else {
        Ok(())
    }
}

/// Waits until the person has been still for `ms`. False if they stopped the job.
pub fn wait_until_still(ms: u64) -> bool {
    while !stopped() && active_within(ms) {
        std::thread::sleep(Duration::from_millis(20))
    }
    !stopped()
}

// Windows marks every event that came from a program. Anything unmarked is the person's own hand.

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && (*(l.0 as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0 {
        LAST_TOUCH.store(now(), SeqCst);
        // A bumped desk is a few events, a hand is many. A real press counts at once.
        let meant = w.0 as u32 != WM_MOUSEMOVE || MOVES.fetch_add(1, SeqCst) >= 6;
        if ACTING.load(SeqCst) && meant {
            TOUCHED.store(true, SeqCst)
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let key = &*(l.0 as *const KBDLLHOOKSTRUCT);
    let theirs = key.flags.0 & LLKHF_INJECTED.0 == 0 && matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    if code >= 0 && theirs {
        LAST_TOUCH.store(now(), SeqCst);
        if ACTING.load(SeqCst) {
            if key.vkCode == VK_ESCAPE.0 as u32 {
                stop();
                TOUCHED.store(true, SeqCst);
                return LRESULT(1);
            }
            // Swallow their first key: it was meant for another window, not the field we are in.
            if !TOUCHED.swap(true, SeqCst) {
                return LRESULT(1);
            }
        } else if key.vkCode == VK_ESCAPE.0 as u32 {
            stop()
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn on_change(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object != OBJID_CURSOR.0 && object != OBJID_CARET.0 {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        CHANGED.lock().unwrap().get_or_insert_default().insert(pid, now());
    }
}

/// Starts watching, once. Without it starfall could not give way, so it must not drive.
pub(super) fn watch() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let (ready, watching) = mpsc::channel();
        std::thread::spawn(move || unsafe {
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0);
            let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0);
            for (from, to) in [
                (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND),
                (EVENT_OBJECT_CREATE, EVENT_OBJECT_ACCELERATORCHANGE),
            ] {
                SetWinEventHook(from, to, None, Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT);
            }
            let _ = ready.send(mouse.is_ok() && keys.is_ok());
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        });
        assert!(watching.recv().unwrap_or(false), "cannot notice the person's hand, so not driving");
        LAST_TOUCH.store(now(), SeqCst); // begin only once they have let go
    });
}
