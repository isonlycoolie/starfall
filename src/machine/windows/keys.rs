//! The keyboard, through Windows' own input queue.
use super::pointer::send;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub type Key = VIRTUAL_KEY;
/// What selects everything in a field, one after another. Works where Ctrl+A does not.
pub const WHOLE_FIELD: [&[Key]; 2] = [&[VK_CONTROL, VK_HOME], &[VK_CONTROL, VK_LSHIFT, VK_END]];
pub const SELECT_ALL: &str = "ctrl+a";
/// What one holds for the shortcuts every program has.
pub const MAIN: &str = "ctrl";

/// Is this for the system itself, whatever is in front?
pub fn for_the_system(combo: &str) -> bool {
    combo.starts_with("win")
}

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

pub fn named(key: &str) -> Option<Key> {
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

/// One key down or up, for as long as a game wants it held. With the key's place on the keyboard too, which games in a
/// browser read rather than its name.
pub fn set(k: Key, down: bool) -> Result<(), String> {
    let scan = unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16;
    send(&[event(k, scan, apart(k) | if down { DOWN } else { KEYEVENTF_KEYUP })])
}

/// One character: the keys a person would press for it on this layout, or the character itself.
pub fn write(u: u16) -> Result<(), String> {
    let mut out = Vec::with_capacity(4);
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
    send(&out)
}

/// Presses these together, then lets them go. Should Windows take the presses but refuse the rest, the keys are let
/// go on their own, so no Ctrl or Shift stays down for the person.
pub fn press(keys: &[Key]) -> Result<(), String> {
    let ups: Vec<INPUT> = keys.iter().rev().map(|k| event(*k, 0, apart(*k) | KEYEVENTF_KEYUP)).collect();
    let mut events: Vec<INPUT> = keys.iter().map(|k| event(*k, 0, apart(*k))).collect();
    events.extend(ups.iter().copied());
    send(&events).inspect_err(|_| {
        let _ = send(&ups);
    })
}
