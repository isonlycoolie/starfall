//! Putting a window in front, which Windows lets a program do only under its own conditions.
use super::windows::{front, frozen, hwnd, Window};
use crate::machine::keys::Key;
use crate::machine::until;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Puts `w` in front of `was`. `tap` presses keys with the hand that is at work, if any.
pub fn bring_forward(
    w: Window,
    was: Window,
    tap: &mut dyn FnMut(&[Key]) -> Result<(), String>,
) -> Result<bool, String> {
    unsafe {
        if IsIconic(hwnd(w)).as_bool() {
            let _ = ShowWindowAsync(hwnd(w), SW_RESTORE);
        }
        // Windows lets a program change the front window only right after a key.
        tap(&[VK_MENU])?;
        let _ = SetForegroundWindow(hwnd(w));
        if until(250, || front() == w) {
            return Ok(true);
        }
        if frozen(was) {
            SwitchToThisWindow(hwnd(w), true); // what Alt+Tab does; it asks nothing of the frozen one
            return Ok(until(800, || front() == w));
        }
        // Or when it shares the keyboard with the window that is there now.
        let (mine, theirs) = (GetCurrentThreadId(), GetWindowThreadProcessId(GetForegroundWindow(), None));
        let _ = AttachThreadInput(mine, theirs, true);
        let _ = BringWindowToTop(hwnd(w));
        let _ = SetForegroundWindow(hwnd(w));
        let _ = AttachThreadInput(mine, theirs, false);
    }
    Ok(until(400, || front() == w))
}
