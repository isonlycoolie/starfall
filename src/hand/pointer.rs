//! Moving, pressing, dragging and scrolling.
use super::{person::still_ours, send, Hand};
use crate::desktop::{pid, Window};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn event(dx: i32, dy: i32, data: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    let mi = MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }
}

fn press(down: MOUSE_EVENT_FLAGS, up: MOUSE_EVENT_FLAGS) -> Result<(), String> {
    send(&[event(0, 0, 0, down), event(0, 0, 0, up)])
}

fn put(to: POINT) -> Result<(), String> {
    let screen = |m| unsafe { GetSystemMetrics(m) } as i64;
    let (left, top) = (screen(SM_XVIRTUALSCREEN), screen(SM_YVIRTUALSCREEN));
    let (width, height) = (screen(SM_CXVIRTUALSCREEN), screen(SM_CYVIRTUALSCREEN));
    let part = |v: i64, size: i64| ((v * 65536 + size / 2) / size) as i32;
    let flags = MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
    send(&[event(part(to.x as i64 - left, width), part(to.y as i64 - top, height), 0, flags)])
}

/// Travels there in `time`, giving way the moment the person touches the mouse.
fn travel(from: POINT, to: POINT, time: Duration, ease: impl Fn(f64) -> f64) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < time {
        let k = ease(start.elapsed().as_secs_f64() / time.as_secs_f64());
        let at = |a: i32, b: i32| a + ((b - a) as f64 * k) as i32;
        put(POINT { x: at(from.x, to.x), y: at(from.y, to.y) })?;
        std::thread::sleep(Duration::from_millis(1));
        still_ours()?;
    }
    put(to)
}

impl Hand {
    /// Goes there and makes sure the right window is underneath.
    pub fn hover(&mut self, to: POINT, top: Window) -> Result<(), String> {
        still_ours()?;
        let mut from = POINT::default();
        let _ = unsafe { GetCursorPos(&mut from) };
        if let Some(tell) = &self.on_move {
            tell(from, to)
        }
        travel(from, to, self.glide, |t| 1.0 - (1.0 - t).powi(3))?;
        let under = unsafe { GetAncestor(WindowFromPoint(to), GA_ROOT) }.0 as Window;
        if under != top && pid(under) != pid(top) {
            return Err("another window is covering it".into());
        }
        Ok(())
    }
    pub fn click(&mut self, to: POINT, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        press(MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
    }
    pub fn right(&mut self, to: POINT, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        press(MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
    }
    pub fn scroll(&mut self, to: POINT, lines: i32, top: Window) -> Result<(), String> {
        self.hover(to, top)?;
        send(&[event(0, 0, lines * WHEEL_DELTA as i32, MOUSEEVENTF_WHEEL)])
    }
    /// Holds the button and moves through the points. Programs that draw look at the pointer once
    /// per frame, so each leg lasts a few frames.
    pub fn drag(&mut self, points: &[POINT], top: Window) -> Result<(), String> {
        let [first, _, ..] = points else { return Err("a drag needs two points".into()) };
        self.hover(*first, top)?;
        send(&[event(0, 0, 0, MOUSEEVENTF_LEFTDOWN)])?;
        std::thread::sleep(Duration::from_millis(12));
        let moved = points.windows(2).try_for_each(|leg| {
            let far = ((leg[1].x - leg[0].x) as f64).hypot((leg[1].y - leg[0].y) as f64);
            travel(leg[0], leg[1], Duration::from_secs_f64((far / 12000.0).clamp(0.008, 0.06)), |t| t)
        });
        std::thread::sleep(Duration::from_millis(12));
        send(&[event(0, 0, 0, MOUSEEVENTF_LEFTUP)])?; // always let go, even when stopped half way
        moved
    }
}
