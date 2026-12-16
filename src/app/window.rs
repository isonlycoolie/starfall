//! Where our window stands, and when clicks go through it.
use crate::desktop::{hwnd, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, PhysicalPosition};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Place {
    /// In the middle, where one looks.
    Centre,
    /// At the bottom edge, out of the way.
    Edge,
}

pub fn handle(w: &slint::Window) -> Option<Window> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as Window),
        _ => None,
    }
}

/// The part of the screen with the pointer that the taskbar leaves free.
fn free_area() -> RECT {
    unsafe {
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTOPRIMARY), &mut info);
        info.rcWork
    }
}

/// `width` and `height` as the window will be, not as it is: it may be about to change.
pub fn put<T: ComponentHandle>(app: &T, place: Place, width: f32, height: f32) {
    let (w, area) = (app.window(), free_area());
    let real = |v: f32| (v * w.scale_factor()) as i32;
    let x = (area.left + area.right - real(width)) / 2;
    let y = match place {
        Place::Centre => area.top + (area.bottom - area.top) * 22 / 100,
        Place::Edge => area.bottom - real(height) + real(12.0),
    };
    w.set_position(PhysicalPosition::new(x, y));
}

pub fn bring_forward(w: Window) {
    unsafe {
        let _ = SetForegroundWindow(hwnd(w));
        let _ = SetFocus(Some(hwnd(w)));
    }
}

/// While the hand works, its clicks must reach what is under us.
pub fn let_clicks_through(w: Window, through: bool) {
    let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
    unsafe {
        let now = GetWindowLongPtrW(hwnd(w), GWL_EXSTYLE);
        let next = if through { now | bits } else { now & !(WS_EX_TRANSPARENT.0 as isize) };
        if next != now {
            SetWindowLongPtrW(hwnd(w), GWL_EXSTYLE, next);
        }
    }
}

/// Not in the taskbar or Alt+Tab: it is a tool, not a document.
pub fn be_a_tool(w: Window) {
    unsafe {
        let now = GetWindowLongPtrW(hwnd(w), GWL_EXSTYLE);
        let next = (now | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd(w), GWL_EXSTYLE, next);
    }
}
