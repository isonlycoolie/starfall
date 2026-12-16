//! The one shortcut that opens starfall from anywhere.
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

pub const NAME: &str = "Ctrl  Shift  Space";

/// Calls `pressed` each time. Does nothing if another program holds the shortcut; the tray still opens us.
pub fn listen(pressed: impl Fn() + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let keys = MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT;
        if RegisterHotKey(None, 1, keys, VK_SPACE.0 as u32).is_err() {
            return;
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_HOTKEY {
                pressed()
            }
        }
    });
}
