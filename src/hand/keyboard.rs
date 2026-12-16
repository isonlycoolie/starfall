//! Pressing keys and typing.
use super::{person::still_ours, send, Hand};
use crate::desktop::{front, pid, Window};
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const DOWN: KEYBD_EVENT_FLAGS = KEYBD_EVENT_FLAGS(0);

fn event(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let ki = KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Keys that sit apart from the main block carry a mark of their own.
fn apart(k: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS {
    match k {
        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_DELETE | VK_INSERT
        | VK_LWIN => KEYEVENTF_EXTENDEDKEY,
        _ => DOWN,
    }
}

fn named(key: &str) -> Option<VIRTUAL_KEY> {
    Some(match key {
        "ctrl" | "control" => VK_CONTROL,
        "shift" => VK_LSHIFT,
        "alt" => VK_MENU,
        "win" => VK_LWIN,
        "enter" | "return" => VK_RETURN,
        "esc" | "escape" => VK_ESCAPE,
        "tab" => VK_TAB,
        "space" => VK_SPACE,
        "backspace" => VK_BACK,
        "delete" | "del" => VK_DELETE,
        "insert" => VK_INSERT,
        "home" => VK_HOME,
        "end" => VK_END,
        "pageup" | "pgup" => VK_PRIOR,
        "pagedown" | "pgdn" => VK_NEXT,
        "left" => VK_LEFT,
        "right" => VK_RIGHT,
        "up" => VK_UP,
        "down" => VK_DOWN,
        "plus" => VK_OEM_PLUS,
        "minus" => VK_OEM_MINUS,
        _ => {
            let mut letters = key.encode_utf16();
            if let (Some(c), None) = (letters.next(), letters.next()) {
                let found = unsafe { VkKeyScanW(c) };
                return (found != -1).then_some(VIRTUAL_KEY((found & 0xff) as u16));
            }
            let n = key.strip_prefix('f')?.parse::<u16>().ok().filter(|n| (1..=24).contains(n))?;
            VIRTUAL_KEY(VK_F1.0 + n - 1)
        }
    })
}

/// The events for one character: the keys a person would press on this layout, or the character itself.
fn letter(u: u16, out: &mut Vec<INPUT>) {
    let found = unsafe { VkKeyScanW(u) };
    let (vk, with) = (VIRTUAL_KEY((found & 0xff) as u16), found >> 8);
    if u == b'\n' as u16 {
        out.extend([event(VK_RETURN, 0, DOWN), event(VK_RETURN, 0, KEYEVENTF_KEYUP)]);
    } else if found != -1 && with & !1 == 0 {
        let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16;
        let shift = |f| event(VK_LSHIFT, 0x2a, f);
        out.extend((with == 1).then(|| shift(DOWN)));
        out.extend([event(vk, scan, DOWN), event(vk, scan, KEYEVENTF_KEYUP)]);
        out.extend((with == 1).then(|| shift(KEYEVENTF_KEYUP)));
    } else {
        let sent = |f| event(VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE | f);
        out.extend([sent(DOWN), sent(KEYEVENTF_KEYUP)]);
    }
}

/// Presses these together, then lets them go.
pub fn press(keys: &[VIRTUAL_KEY]) -> Result<(), String> {
    let mut events: Vec<INPUT> = keys.iter().map(|k| event(*k, 0, apart(*k))).collect();
    events.extend(keys.iter().rev().map(|k| event(*k, 0, apart(*k) | KEYEVENTF_KEYUP)));
    send(&events)
}

impl Hand {
    pub(crate) fn tap(&mut self, keys: &[VIRTUAL_KEY]) -> Result<(), String> {
        still_ours()?;
        press(keys)
    }
    /// "ctrl+shift+n", "enter", or several in a row: "ctrl+home shift+down"
    pub fn keys(&mut self, combos: &str) -> Result<(), String> {
        let combos = combos.to_lowercase().replace("++", "+plus");
        let key = |k: &str| named(k).ok_or(format!("there is no key {k:?}"));
        let all: Result<Vec<Vec<_>>, _> = combos.split_whitespace().map(|c| c.split('+').map(key).collect()).collect();
        for combo in all? {
            self.tap(&combo)?;
            std::thread::sleep(Duration::from_millis(3))
        }
        Ok(())
    }
    /// Selects everything in the field, so typing replaces it. Works where Ctrl+A does not.
    pub fn select_field(&mut self) -> Result<(), String> {
        self.tap(&[VK_CONTROL, VK_HOME])?;
        self.tap(&[VK_CONTROL, VK_LSHIFT, VK_END])?;
        std::thread::sleep(Duration::from_millis(8));
        Ok(())
    }
    /// Types into whatever has the keyboard, but only while that window is in front.
    /// About 3 ms a key: every program keeps up, and no typist comes close.
    pub fn type_text(&mut self, text: &str, top: Window) -> Result<(), String> {
        let start = Instant::now();
        // A pop-up toolbar never comes to the front itself; its program does.
        while front() != top && pid(front()) != pid(top) {
            if start.elapsed() > Duration::from_millis(400) {
                return Err("the window did not come to the front".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut events = Vec::with_capacity(4);
        for u in text.encode_utf16() {
            still_ours()?;
            letter(u, &mut events);
            send(&events)?;
            events.clear();
            std::thread::sleep(Duration::from_millis(if u == b'\n' as u16 { 12 } else { 3 }));
        }
        Ok(())
    }
}
