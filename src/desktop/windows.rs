//! The windows on screen. No program is known by name here.
use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// A window's handle, as a number so it can travel between threads.
pub type Window = isize;

pub fn hwnd(w: Window) -> HWND {
    HWND(w as *mut _)
}

pub fn pid(w: Window) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(hwnd(w), Some(&mut p)) };
    p
}

pub fn title(w: Window) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(hwnd(w), &mut b) }.max(0) as usize;
    String::from_utf16_lossy(&b[..n])
}

pub fn exists(w: Window) -> bool {
    unsafe { IsWindow(Some(hwnd(w))).as_bool() }
}

/// The window in front, or 0 when it is our own.
pub fn front() -> Window {
    let w = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOT).0 as Window };
    if pid(w) == unsafe { GetCurrentProcessId() } {
        0
    } else {
        w
    }
}

/// The window's edges as a person sees them, without the invisible border.
pub fn frame(w: Window) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let size = size_of::<RECT>() as u32;
        let seen = DwmGetWindowAttribute(hwnd(w), DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut _, size);
        if seen.is_err() {
            let _ = GetWindowRect(hwnd(w), &mut r);
        }
    }
    r
}

/// The file name of the program behind a window.
pub fn program_of(w: Window) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid(w)) else { return String::new() };
        let (mut b, mut n) = ([0u16; 512], 512u32);
        let read = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if read.is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&b[..n as usize]).rsplit('\\').next().unwrap_or("").to_lowercase()
    }
}
