//! What our windows need from Windows itself: where they stand, how they are dragged, where clicks go through.
use crate::machine::desktop::{frame, hwnd, Window};
use crate::machine::{until, Point};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::PhysicalPosition;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetFocus, VK_LBUTTON};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn handle(w: &slint::Window) -> Option<Window> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as Window),
        _ => None,
    }
}

/// Each starfall on this computer has a bell of its own: one that is started while it runs only rings it.
fn bell() -> HSTRING {
    let program = std::env::current_exe().unwrap_or_default().to_string_lossy().to_lowercase();
    HSTRING::from(format!(r"Local\starfall {}", program.replace('\\', "/")))
}
/// And a voice, to say that its window is there.
fn voice() -> HSTRING {
    HSTRING::from(format!("{} answers", bell()))
}

/// One of us runs, and looks at the clock itself.
pub fn is_running() -> bool {
    unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &bell()).map(|bell| CloseHandle(bell)).is_ok() }
}
/// Is it open already? Then that one comes forward, and this one is not needed. `follows`: the one before is ending.
pub fn is_open_already(follows: bool) -> bool {
    unsafe {
        let there = || OpenEventW(EVENT_MODIFY_STATE, false, &bell());
        let is_gone = || there().map(|bell| CloseHandle(bell)).is_err();
        if follows {
            until(10_000, is_gone);
        }
        let Ok(voice) = CreateEventW(None, false, false, &voice()) else { return false };
        let Ok(bell) = there() else { return false };
        // Only the one that was just opened may bring a window to the front, and it passes that on.
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let _ = SetEvent(bell);
        let _ = CloseHandle(bell);
        // One that is just ending, or frozen, does not answer. Then this one is needed after all.
        let mut answers = false;
        until(5_000, || {
            answers = WaitForSingleObject(voice, 50) == WAIT_OBJECT_0;
            answers || is_gone()
        });
        let _ = CloseHandle(voice);
        answers
    }
}
/// Said by the window itself, so it is known to live.
pub fn answer_opened() {
    unsafe {
        if let Ok(voice) = OpenEventW(EVENT_MODIFY_STATE, false, &voice()) {
            let _ = SetEvent(voice);
            let _ = CloseHandle(voice);
        }
    }
}
/// Starting the program again rings the bell of the one that runs.
pub fn when_opened_again(open: impl Fn() + Send + Sync + 'static) {
    std::thread::spawn(move || unsafe {
        let Ok(bell) = CreateEventW(None, false, false, &bell()) else { return };
        while WaitForSingleObject(bell, INFINITE) == WAIT_OBJECT_0 {
            open()
        }
    });
}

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

/// The screen to stand on: where the pointer is, or where the window is already.
fn screen(w: &slint::Window, anew: bool) -> RECT {
    let (at, size) = (w.position(), w.size());
    let middle = POINT { x: at.x + size.width as i32 / 2, y: at.y + size.height as i32 / 2 };
    free_area(if anew { pointer() } else { middle })
}

/// How much room there is, as it is counted in the interface.
pub fn room(w: &slint::Window, anew: bool) -> (f32, f32) {
    let (area, scale) = (screen(w, anew), w.scale_factor());
    ((area.right - area.left) as f32 / scale, (area.bottom - area.top) as f32 / scale)
}

/// In the middle of the screen, or where the person put it. Never beyond the edges, and its top is always in reach.
pub fn stand(w: &slint::Window, width: f32, height: f32, anew: bool, middle: bool) {
    let (area, real) = (screen(w, anew), |v: f32| (v * w.scale_factor()) as i32);
    let (wide, tall, at) = (real(width), real(height), w.position());
    let (x, y) =
        if middle { ((area.left + area.right - wide) / 2, (area.top + area.bottom - tall) / 2) } else { (at.x, at.y) };
    let (x, y) = (x.min(area.right - wide).max(area.left), y.min(area.bottom - tall).max(area.top));
    w.set_position(PhysicalPosition::new(x, y));
}

/// At the bottom edge, or where the person put it, as long as that is still on a screen. What one takes it by is so
/// far above its lower edge.
pub fn place(w: &slint::Window, (width, height): (f32, f32), grip: f32, wanted: Option<(i32, i32)>) {
    let real = |v: f32| (v * w.scale_factor()) as i32;
    let (wide, tall) = (real(width), real(height));
    let middle = wanted.map(|(x, y)| POINT { x: x + wide / 2, y: y + tall - real(grip) });
    let area = free_area(middle.unwrap_or(pointer()));
    let on_screen = |p: &POINT| p.x > area.left && p.x < area.right && p.y > area.top && p.y < area.bottom;
    let (x, y) = match wanted {
        Some(at) if middle.as_ref().is_some_and(on_screen) => at,
        _ => ((area.left + area.right - wide) / 2, area.bottom - tall),
    };
    w.set_position(PhysicalPosition::new(x, y));
}

/// The part of the screen where this is that the taskbar leaves free. Without one, where the pointer is.
pub fn free(at: Option<RECT>) -> RECT {
    free_area(at.map_or_else(pointer, |r| POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }))
}
/// Moves our window so that it fills this. Gives back its size, as it is counted in the interface.
pub fn fill(w: &slint::Window, r: RECT) -> (f32, f32) {
    w.set_position(PhysicalPosition::new(r.left, r.top));
    let scale = w.scale_factor();
    ((r.right - r.left) as f32 / scale, (r.bottom - r.top) as f32 / scale)
}

/// Where a place in the window is on the desktop, and how many pixels of that one of the interface is.
pub fn spot(w: &slint::Window, x: f32, y: f32) -> (Point, f32) {
    let (at, scale) = (w.position(), w.scale_factor());
    (Point { x: at.x + (x * scale).round() as i32, y: at.y + (y * scale).round() as i32 }, scale)
}

/// Is it put away into the taskbar? The system itself is asked, as it is also put away and brought back there.
pub fn is_away(w: Window) -> bool {
    unsafe { IsIconic(hwnd(w)) }.as_bool()
}

/// Here a window keeps what it is drawn on.
pub fn loses_surface() -> bool {
    false
}

/// The person asked Windows to keep still.
pub fn calm() -> bool {
    let mut moves = windows::core::BOOL(1);
    let to = Some(std::ptr::from_mut(&mut moves).cast());
    let known = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, to, Default::default()) };
    known.is_ok() && !moves.as_bool()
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

/// Only these parts of the window exist: the rest neither shows nor takes clicks. Windows is not to draw anything
/// itself, since it would do so in white.
/// Without any part it is hidden. Whenever something moves in one of our windows, all of them are drawn, and one that
/// only seemed to be away took every picture from the one somebody looked at.
pub fn only(w: Window, parts: [RECT; 2]) {
    let shows = parts.iter().any(|r| *r != RECT::default());
    unsafe {
        // Windows that are minimised are never drawn. This one is not, but it says so while it is hidden.
        let style = GetWindowLongPtrW(hwnd(w), GWL_STYLE);
        let small = WS_MINIMIZE.0 as isize;
        if shows && !IsWindowVisible(hwnd(w)).as_bool() {
            SetWindowLongPtrW(hwnd(w), GWL_STYLE, style & !small);
            let _ = ShowWindow(hwnd(w), SW_SHOWNA);
        } else if !shows {
            let _ = ShowWindow(hwnd(w), SW_HIDE);
            SetWindowLongPtrW(hwnd(w), GWL_STYLE, GetWindowLongPtrW(hwnd(w), GWL_STYLE) | small);
        }
        let [all, more] = parts.map(|r| CreateRectRgn(r.left, r.top, r.right, r.bottom));
        CombineRgn(Some(all), Some(all), Some(more), RGN_OR);
        let _ = DeleteObject(more.into());
        SetWindowRgn(hwnd(w), Some(all), false);
    }
}

/// What nothing is drawn on shows what is behind it. Asked for once when a window is made, which Windows forgets when its
/// painter is started anew, as it is when the memory ran out: then the bubble stood in a black block.
fn be_clear(w: HWND) {
    unsafe {
        let nothing = CreateRectRgn(0, 0, -1, -1);
        let dwFlags = DWM_BB_ENABLE | DWM_BB_BLURREGION;
        let clear = DWM_BLURBEHIND { dwFlags, fEnable: true.into(), hRgnBlur: nothing, ..Default::default() };
        let _ = DwmEnableBlurBehindWindow(w, &clear);
        let _ = DeleteObject(nothing.into());
    }
}
unsafe extern "system" fn on_new_painter(w: HWND, m: u32, a: WPARAM, b: LPARAM, _: usize, _: usize) -> LRESULT {
    if m == WM_DWMCOMPOSITIONCHANGED {
        be_clear(w)
    }
    DefSubclassProc(w, m, a, b)
}
/// For a window that is made see-through: it stays so. Said once for each, by the thread that made it.
pub fn stay_clear(w: Window) {
    let _ = unsafe { SetWindowSubclass(hwnd(w), Some(on_new_painter), 1, 0) };
}

/// The mark never has the keyboard here: Windows gives it to the program behind.
pub fn take_over(_: Window) {}
/// Here every key comes by itself.
pub fn follow_command(_: &slint::Window) {}

/// The icon of the program, in the sizes Windows wants. Slint gives it only the small one, which looked lost between the
/// others in the taskbar.
pub fn show_icon(w: Window) {
    unsafe {
        let Ok(program) = GetModuleHandleW(None) else { return };
        let dpi = GetDpiForWindow(hwnd(w));
        for (kind, size) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            let size = GetSystemMetricsForDpi(size, dpi);
            // The first in the program, put there by build.rs.
            let first = PCWSTR(std::ptr::without_provenance(1));
            if let Ok(icon) = LoadImageW(Some(program.into()), first, IMAGE_ICON, size, size, LR_DEFAULTCOLOR) {
                let (kind, icon) = (WPARAM(kind as usize), LPARAM(icon.0 as isize));
                SendMessageW(hwnd(w), WM_SETICON, Some(kind), Some(icon));
            }
        }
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
