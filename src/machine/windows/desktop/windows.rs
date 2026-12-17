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
    // Some programs put marks in their titles that nobody can see, or write again.
    let unseen = |c: &char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}');
    String::from_utf16_lossy(&b[..n]).chars().filter(|c| !unseen(c)).collect()
}

pub fn exists(w: Window) -> bool {
    unsafe { IsWindow(Some(hwnd(w))).as_bool() }
}

/// Windows has had no sign of life from it for five seconds. Anything that waits for its answer would hang with it.
pub fn frozen(w: Window) -> bool {
    unsafe { IsHungAppWindow(hwnd(w)).as_bool() }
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

/// Every window really on the desktop, front first. Our own are left out.
pub fn visible() -> Vec<Window> {
    unsafe extern "system" fn collect(h: HWND, l: LPARAM) -> BOOL {
        let mut hidden = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut hidden as *mut _ as *mut _, 4);
        if IsWindowVisible(h).as_bool() && hidden == 0 && pid(h.0 as Window) != GetCurrentProcessId() {
            (*(l.0 as *mut Vec<Window>)).push(h.0 as Window)
        }
        BOOL(1)
    }
    let mut v: Vec<Window> = vec![];
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut v as *mut _ as isize)) };
    v
}

/// The ones a person would see in the taskbar.
pub fn open() -> Vec<Window> {
    let tool = |w| unsafe { GetWindowLongW(hwnd(w), GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0;
    let main = |w| unsafe { GetAncestor(hwnd(w), GA_ROOTOWNER) == hwnd(w) };
    visible()
        .into_iter()
        .filter(|w| !tool(*w) && main(*w) && !matches!(title(*w).as_str(), "" | "Program Manager"))
        .collect()
}

/// Did this window pop out of that one: a menu, a list, a dialog?
pub fn pops_from(w: Window, top: Window) -> bool {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd(w), &mut b) }.max(0) as usize;
    let class = String::from_utf16_lossy(&b[..n]);
    let owned = unsafe { GetAncestor(hwnd(w), GA_ROOTOWNER) == hwnd(top) };
    owned || (pid(w) == pid(top) && (class == "#32768" || class.contains("Popup")))
}

/// A window and everything that popped out of it, the window itself last.
pub fn family(top: Window) -> Vec<Window> {
    let mut v: Vec<Window> = visible().into_iter().filter(|w| *w != top && pops_from(*w, top)).collect();
    v.push(top);
    v
}
