//! Noticing the person's own hand, and the moment a program goes quiet.
use super::TAKEN;
use crate::machine::hooks::{self, now};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const UNSEEN: &str = "starfall could not notice your own mouse and keyboard, so it does not move them. Restart the computer, then try again.";

static ACTING: AtomicBool = AtomicBool::new(false);
static TOUCHED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static SPEAKS: AtomicBool = AtomicBool::new(false);
static MOVES: AtomicU32 = AtomicU32::new(0);
static LAST_TOUCH: AtomicU64 = AtomicU64::new(0);
static LAST_PRESS: AtomicU64 = AtomicU64::new(0);
/// When each program last said something of its own changed, and how often it has said so.
static CHANGED: Mutex<Option<HashMap<u32, (u64, u64)>>> = Mutex::new(None);
/// Rings when one does.
static RINGS: Condvar = Condvar::new();

/// How long a program has been quiet, in ms. The system announces changes, so nothing is polled.
pub fn quiet(pid: u32) -> u64 {
    hooks::follow(pid);
    let last = CHANGED.lock().unwrap().as_ref().and_then(|m| m.get(&pid).copied()).unwrap_or_default();
    now().saturating_sub(last.0)
}

/// How often a program has said that something changed.
pub fn changes(pid: u32) -> u64 {
    hooks::follow(pid);
    CHANGED.lock().unwrap().as_ref().and_then(|m| m.get(&pid).copied()).unwrap_or_default().1
}

/// Waits until it says so more often than `heard`, `ms` at most. True if it did.
pub fn await_change(pid: u32, heard: u64, ms: u64) -> bool {
    let (start, most) = (Instant::now(), Duration::from_millis(ms));
    let mut all = CHANGED.lock().unwrap();
    loop {
        if all.as_ref().and_then(|m| m.get(&pid)).is_some_and(|c| c.1 > heard) {
            return true;
        }
        let left = most.saturating_sub(start.elapsed());
        if left.is_zero() {
            return false;
        }
        all = RINGS.wait_timeout(all, left).unwrap().0
    }
}

/// Has the person used the mouse or keyboard in the last `ms`?
pub fn active_within(ms: u64) -> bool {
    now().saturating_sub(LAST_TOUCH.load(SeqCst)) < ms
}

/// Have they pressed, scrolled or written anything in the last `ms`? Moving the mouse is none of that.
pub fn pressed_within(ms: u64) -> bool {
    now().saturating_sub(LAST_PRESS.load(SeqCst)) < ms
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

/// After this long of waiting for them, they are told why nothing moves.
const TELL_AFTER: Duration = Duration::from_secs(1);

/// Waits until the person has been still for `ms`, and calls `waiting` once if that takes a while. False if they
/// stopped the job.
pub fn wait_until_still(ms: u64, waiting: impl FnOnce()) -> bool {
    let (start, mut waiting) = (Instant::now(), Some(waiting));
    while !stopped() && active_within(ms) {
        if start.elapsed() > TELL_AFTER {
            if let Some(tell) = waiting.take() {
                tell()
            }
        }
        std::thread::sleep(Duration::from_millis(20))
    }
    !stopped()
}

/// Their mouse moved, or did more than that.
pub(crate) fn used_mouse(only_moved: bool) {
    LAST_TOUCH.store(now(), SeqCst);
    if !only_moved {
        LAST_PRESS.store(now(), SeqCst)
    }
    // A bumped desk is a few events, a hand is many. A real press counts at once.
    let meant = !only_moved || MOVES.fetch_add(1, SeqCst) >= 6;
    if ACTING.load(SeqCst) && meant {
        TOUCHED.store(true, SeqCst)
    }
}

/// They pressed a key. True if it must not reach any program.
pub(crate) fn used_key(escape: bool) -> bool {
    LAST_TOUCH.store(now(), SeqCst);
    LAST_PRESS.store(now(), SeqCst);
    if !ACTING.load(SeqCst) {
        if escape {
            stop()
        }
        return false;
    }
    if escape {
        stop();
        TOUCHED.store(true, SeqCst);
        return true;
    }
    // Swallow their first key: it was meant for another window, not the field we are in.
    !TOUCHED.swap(true, SeqCst)
}

/// A program said that something of its own changed.
pub(crate) fn changed(pid: u32) {
    let mut all = CHANGED.lock().unwrap();
    let one = all.get_or_insert_default().entry(pid).or_default();
    *one = (now(), one.1 + 1);
    drop(all);
    RINGS.notify_all()
}

/// Starts watching, once. Without it starfall could not give way, so it must not drive.
pub(super) fn watch() -> Result<(), String> {
    static WATCHES: Mutex<bool> = Mutex::new(false);
    let mut watches = WATCHES.lock().unwrap_or_else(|e| e.into_inner());
    if !*watches {
        *watches = hooks::watch();
        LAST_TOUCH.store(now(), SeqCst); // begin only once they have let go
    }
    if *watches {
        Ok(())
    } else {
        Err(UNSEEN.into())
    }
}
