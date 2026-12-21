//! While the AI controls something live, the moments just before each look, so a picture shows what moves, which way
//! and how fast: one still cannot tell a car being caught up from one standing still.
use super::{frame_at, Picture};
use crate::machine::desktop::Window;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;

/// One pixel of a moment for so many of the window: sharp enough to see a car far ahead.
pub const SCALE: f64 = 2.0;
/// A moment is kept this often, and so many before the one taken at the look.
pub const EVERY: Duration = Duration::from_millis(200);
const KEPT: usize = 3;

static RECENT: Mutex<Vec<Picture>> = Mutex::new(Vec::new());
static RUNNING: AtomicBool = AtomicBool::new(false);

fn recent() -> std::sync::MutexGuard<'static, Vec<Picture>> {
    RECENT.lock().unwrap_or_else(|b| b.into_inner())
}

/// Keeps the last moments of the window for as long as `live` says.
pub fn follow(window: Window, live: fn() -> bool) {
    if RUNNING.swap(true, SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        while live() {
            if let Ok(p) = frame_at(window, SCALE) {
                let mut r = recent();
                r.push(p);
                let extra = r.len().saturating_sub(KEPT);
                r.drain(..extra);
            }
            std::thread::sleep(EVERY);
        }
        recent().clear();
        RUNNING.store(false, SeqCst);
    });
}

/// The kept moments, oldest first, then the window now.
pub fn moments(window: Window) -> Result<Vec<Picture>, String> {
    let mut all = std::mem::take(&mut *recent());
    all.push(frame_at(window, SCALE)?);
    Ok(all)
}
