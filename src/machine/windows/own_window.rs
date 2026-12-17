//! What our windows need from Windows itself: where they stand, how they are dragged, where clicks go through.
use crate::machine::desktop::{frame, hwnd, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::PhysicalPosition;
use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetFocus, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn handle(w: &slint::Window) -> Option<Window> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as Window),
        _ => None,
    }
}

/// Starting the program again opens another window here, so there is nothing to notice.
pub fn when_opened_again(_open: impl Fn() + Send + Sync + 'static) {}

/// The part of the screen at this point that the taskbar leaves free.
fn free_area(at: POINT) -> RECT {
    unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut info);
        info.rcWork
    }
}

fn pointer() -> POINT {
    let mut at = POINT::default();
    let _ = unsafe { GetCursorPos(&mut at) };
    at
}

/// In the middle of the screen the pointer is on. `width` and `height` as they are in the interface.
pub fn centre(w: &slint::Window, width: f32, height: f32) {
    let (area, real) = (free_area(pointer()), |v: f32| (v * w.scale_factor()) as i32);
    let x = (area.left + area.right - real(width)) / 2;
    w.set_position(PhysicalPosition::new(x, (area.top + area.bottom - real(height)) / 2));
}

/// At the bottom edge, or where the person put it, as long as that is still on a screen.
pub fn place(w: &slint::Window, width: f32, height: f32, wanted: Option<(i32, i32)>) {
    let real = |v: f32| (v * w.scale_factor()) as i32;
    let (wide, tall) = (real(width), real(height));
    let middle = wanted.map(|(x, y)| POINT { x: x + wide / 2, y: y + tall - real(52.0) });
    let area = free_area(middle.unwrap_or(pointer()));
    let on_screen = |p: &POINT| p.x > area.left && p.x < area.right && p.y > area.top && p.y < area.bottom + real(30.0);
    let (x, y) = match wanted {
        Some(at) if middle.as_ref().is_some_and(on_screen) => at,
        _ => ((area.left + area.right - wide) / 2, area.bottom - tall + real(6.0)),
    };
    w.set_position(PhysicalPosition::new(x, y));
}

pub fn corner(w: Window) -> (i32, i32) {
    let f = frame(w);
    (f.left, f.top)
}

pub fn bring_forward(w: Window) {
    unsafe {
        let _ = SetForegroundWindow(hwnd(w));
        let _ = SetFocus(Some(hwnd(w)));
    }
}

/// Lets Windows move it with the pointer, the way it moves any window by its title bar.
pub fn drag(w: Window) {
    unsafe {
        let _ = ReleaseCapture();
        let _ = PostMessageW(Some(hwnd(w)), WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
    }
}
/// True once the button is up again. The window never saw that happen, so it is told.
pub fn drag_is_over(w: Window) -> bool {
    let over = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } >= 0;
    if over {
        let _ = unsafe { PostMessageW(Some(hwnd(w)), WM_LBUTTONUP, WPARAM(0), LPARAM(-1)) };
    }
    over
}

/// While the hand works, its clicks must reach what is under us.
pub fn let_clicks_through(w: Window, through: bool) {
    if w == 0 {
        return;
    }
    let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
    unsafe {
        let now = GetWindowLongPtrW(hwnd(w), GWL_EXSTYLE);
        let next = if through { now | bits } else { now & !(WS_EX_TRANSPARENT.0 as isize) };
        if next != now {
            SetWindowLongPtrW(hwnd(w), GWL_EXSTYLE, next);
        }
    }
}

/// Only this part of the window exists: the rest neither shows nor takes clicks. Windows is not to draw anything
/// itself, since it would do so in white.
pub fn only(w: Window, r: RECT) {
    unsafe {
        let part = CreateRectRgn(r.left, r.top, r.right, r.bottom);
        SetWindowRgn(hwnd(w), Some(part), false);
    }
}

/// Not in the taskbar or Alt+Tab, it never takes the keyboard by appearing, and it has no frame that Windows could
/// draw for a moment.
pub fn be_a_tool(w: Window) {
    unsafe {
        let now = GetWindowLongPtrW(hwnd(w), GWL_EXSTYLE);
        let next = (now | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd(w), GWL_EXSTYLE, next);
        let frame = (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
        SetWindowLongPtrW(hwnd(w), GWL_STYLE, GetWindowLongPtrW(hwnd(w), GWL_STYLE) & !frame);
    }
}
