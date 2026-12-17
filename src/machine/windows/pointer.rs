//! The pointer, through Windows' own input queue.
use super::desktop::{pid, Window};
use super::Point;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
pub enum Button {
    Left,
    Right,
}

pub(super) fn send(events: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(events, size_of::<INPUT>() as i32) } as usize;
    if sent == events.len() {
        Ok(())
    } else {
        Err("Windows refused the input (is that window running as administrator?)".into())
    }
}

fn event(dx: i32, dy: i32, data: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    let mi = MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }
}

pub fn at() -> Point {
    let mut at = Point::default();
    let _ = unsafe { GetCursorPos(&mut at) };
    at
}

pub fn put(to: Point) -> Result<(), String> {
    let screen = |m| unsafe { GetSystemMetrics(m) } as i64;
    let (left, top) = (screen(SM_XVIRTUALSCREEN), screen(SM_YVIRTUALSCREEN));
    let (width, height) = (screen(SM_CXVIRTUALSCREEN), screen(SM_CYVIRTUALSCREEN));
    let part = |v: i64, size: i64| ((v * 65536 + size / 2) / size) as i32;
    let flags = MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
    send(&[event(part(to.x as i64 - left, width), part(to.y as i64 - top, height), 0, flags)])
}

pub fn press(button: Button) -> Result<(), String> {
    let (down, up) = match button {
        Button::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        Button::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
    };
    send(&[event(0, 0, 0, down), event(0, 0, 0, up)])
}

/// Keeps the left button down, or lets it go.
pub fn hold(on: bool) -> Result<(), String> {
    send(&[event(0, 0, 0, if on { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP })])
}

pub fn wheel(lines: i32) -> Result<(), String> {
    send(&[event(0, 0, lines * WHEEL_DELTA as i32, MOUSEEVENTF_WHEEL)])
}

/// Would a press at this point go to that window, or to another of its program?
pub fn reaches(to: Point, top: Window) -> bool {
    let under = unsafe { GetAncestor(WindowFromPoint(to), GA_ROOT) }.0 as Window;
    under == top || pid(under) == pid(top)
}
