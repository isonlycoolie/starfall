//! Putting a window in front.
use super::windows::{element, front, pid, Window};
use crate::machine::keys::Key;
use crate::machine::system::ax::Ax;
use crate::machine::until;
use objc2_core_foundation::CFBoolean;

/// Puts `w` in front of `was`. No key is needed for that here.
pub fn bring_forward(
    w: Window,
    _was: Window,
    _tap: &mut dyn FnMut(&[Key]) -> Result<(), String>,
) -> Result<bool, String> {
    let (program, window) = (Ax::program(pid(w)), element(w).ok_or("its window is gone")?);
    let (yes, no) = (CFBoolean::new(true), CFBoolean::new(false));
    for _ in 0..3 {
        if window.yes("AXMinimized") == Some(true) {
            window.set("AXMinimized", no);
        }
        program.set("AXFrontmost", yes);
        window.perform("AXRaise");
        window.set("AXMain", yes);
        if until(400, || front() == w) {
            return Ok(true);
        }
    }
    Ok(false)
}
