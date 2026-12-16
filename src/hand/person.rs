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

pub fn stopped() -> bool {
    STOP.load(SeqCst)
}
pub fn stop() {
    STOP.store(true, SeqCst)
}
pub fn clear_stop() {
    STOP.store(false, SeqCst)
}

/// Only while acting does a touch interrupt. While the AI thinks, the mouse is the person's.
pub fn acting(on: bool) {
    MOVES.store(0, SeqCst);
    if on {
        TOUCHED.store(false, SeqCst)
    }
    ACTING.store(on, SeqCst);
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

