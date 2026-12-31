//! Puts a window of another program somewhere, and back again.
use super::windows::{frame, hwnd, Window};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::*;

/// How it stood before.
#[derive(Clone, Copy)]
pub struct Stood(WINDOWPLACEMENT);

/// Its edges, as a person sees them, come to lie here, over other windows. `None` if it does not let itself be moved.
pub fn put(w: Window, to: RECT) -> Option<Stood> {
    unsafe {
        let mut before = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        GetWindowPlacement(hwnd(w), &mut before).ok()?;
        if IsZoomed(hwnd(w)).as_bool() || IsIconic(hwnd(w)).as_bool() {
            let _ = ShowWindow(hwnd(w), SW_SHOWNOACTIVATE);
        }
        // Around what one sees there is an edge that nobody sees.
        let (seen, mut whole) = (frame(w), RECT::default());
        GetWindowRect(hwnd(w), &mut whole).ok()?;
        let (x, y) = (to.left - (seen.left - whole.left), to.top - (seen.top - whole.top));
        let right = to.right + (whole.right - seen.right);
        let bottom = to.bottom + (whole.bottom - seen.bottom);
        let how = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
        SetWindowPos(hwnd(w), Some(HWND_TOP), x, y, right - x, bottom - y, how).ok()?;
        Some(Stood(before))
    }
}

pub fn put_back(w: Window, stood: &Stood) {
    let _ = unsafe { SetWindowPlacement(hwnd(w), &stood.0) };
}
