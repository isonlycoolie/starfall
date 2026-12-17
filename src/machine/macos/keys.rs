//! The keyboard, through the system's own event stream.
use super::pointer::{post, source};
use objc2_core_graphics::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

/// A key by its place on the keyboard, and what it changes while it is held.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Key {
    code: u16,
    /// Holding shift writes the character.
    shift: bool,
    holds: u64,
}

const fn key(code: u16) -> Key {
    Key { code, shift: false, holds: 0 }
}
const fn held(code: u16, flag: CGEventFlags) -> Key {
    Key { code, shift: false, holds: flag.0 }
}

const COMMAND: Key = held(55, CGEventFlags::MaskCommand);
const SHIFT: Key = held(56, CGEventFlags::MaskShift);
const OPTION: Key = held(58, CGEventFlags::MaskAlternate);
const CONTROL: Key = held(59, CGEventFlags::MaskControl);
const RETURN: Key = key(36);
const TAB: Key = key(48);

/// What selects everything in a field, one after another: to its start, then with shift to its end.
pub const WHOLE_FIELD: [&[Key]; 2] = [&[COMMAND, key(126)], &[COMMAND, SHIFT, key(125)]];
pub const SELECT_ALL: &str = "cmd+a";

/// Is this for the system itself, whatever is in front?
pub fn for_the_system(combo: &str) -> bool {
    ["cmd+space", "command+space", "win+space", "cmd+tab", "ctrl+up", "ctrl+down"].iter().any(|k| combo.starts_with(k))
}

/// Which key writes which character on the keyboard the person has set.
static LETTERS: LazyLock<HashMap<u16, Key>> = LazyLock::new(|| {
    let mut found = HashMap::new();
    for shift in [false, true] {
        for code in 0..=50 {
            let event = CGEvent::new_keyboard_event(None, code, true);
            CGEvent::set_flags(event.as_deref(), CGEventFlags(if shift { SHIFT.holds } else { 0 }));
            let (mut b, mut n) = ([0u16; 4], 0);
            unsafe { CGEvent::keyboard_get_unicode_string(event.as_deref(), 4, &mut n, b.as_mut_ptr()) };
            if n == 1 && b[0] > 32 && b[0] != 127 {
                found.entry(b[0]).or_insert(Key { code, shift, holds: 0 });
            }
        }
    }
    found
});

pub fn named(name: &str) -> Option<Key> {
    Some(match name {
        "cmd" | "command" | "win" | "super" | "meta" => COMMAND,
        "shift" => SHIFT,
        "alt" | "option" | "opt" => OPTION,
        "ctrl" | "control" => CONTROL,
        "enter" | "return" => RETURN,
        "esc" | "escape" => key(53),
        "tab" => TAB,
        "space" => key(49),
        "backspace" => key(51),
        "delete" | "del" => key(117),
        "home" => key(115),
        "end" => key(119),
        "pageup" | "pgup" => key(116),
        "pagedown" | "pgdn" => key(121),
        "left" => key(123),
        "right" => key(124),
        "down" => key(125),
        "up" => key(126),
        "plus" => return LETTERS.get(&('+' as u16)).copied(),
        "minus" => return LETTERS.get(&('-' as u16)).copied(),
        _ => {
            let mut letters = name.encode_utf16();
            if let (Some(c), None) = (letters.next(), letters.next()) {
                return LETTERS.get(&c).copied();
            }
            let n = name.strip_prefix('f')?.parse::<usize>().ok()?;
            let codes = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90];
            key(*codes.get(n.checked_sub(1)?)?)
        }
    })
}

/// The arrows and their neighbours carry a mark of their own.
fn mark(code: u16) -> u64 {
    match code {
        123..=126 => (CGEventFlags::MaskNumericPad | CGEventFlags::MaskSecondaryFn).0,
        115..=117 | 119 | 121 | 96..=111 | 118 | 120 | 122 => CGEventFlags::MaskSecondaryFn.0,
        _ => 0,
    }
}
