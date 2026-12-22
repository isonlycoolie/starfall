//! The keyboard, through the system's own event stream.
use super::ax::Ax;
use super::pointer::{post, source};
use crate::hand::person::quiet;
use crate::machine::until;
use objc2_core_graphics::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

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
/// What one holds for the shortcuts every program has.
pub const MAIN: &str = "cmd";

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

fn stroke(k: Key, down: bool, with: u64) -> Result<(), String> {
    let event = CGEvent::new_keyboard_event(source(), k.code, down);
    CGEvent::set_flags(event.as_deref(), CGEventFlags(with | mark(k.code)));
    post(event)
}

/// One key down or up, for as long as a game wants it held.
pub fn set(k: Key, down: bool) -> Result<(), String> {
    stroke(k, down, if down { k.holds } else { 0 })
}

/// Presses these together, then lets them go.
pub fn press(keys: &[Key]) -> Result<(), String> {
    WRITTEN.lock().unwrap().clear();
    let (mut with, mut down, mut failed) = (0, 0, None);
    for k in keys {
        with |= k.holds | if k.shift { SHIFT.holds } else { 0 };
        if let Err(e) = stroke(*k, true, with) {
            failed = Some(e);
            break;
        }
        down += 1
    }
    // Every key that went down comes up, even when one was refused, so none stays held for the person.
    for k in keys[..down].iter().rev() {
        with &= !k.holds;
        if let Err(e) = stroke(*k, false, with) {
            failed.get_or_insert(e);
        }
    }
    failed.map_or(Ok(()), Err)
}

/// What was written since the last key that is not a letter.
static WRITTEN: Mutex<String> = Mutex::new(String::new());

/// Enter takes what a field holds. One that looks things up while someone types can be behind, so it gets time to
/// take in every letter first.
fn taken_in() -> Result<(), String> {
    let written = std::mem::take(&mut *WRITTEN.lock().unwrap()).to_lowercase();
    let field = Ax::in_front().and_then(|p| p.one("AXFocusedUIElement"));
    let Some(field) = field.filter(|f| matches!(f.role().as_str(), "AXTextField" | "AXComboBox")) else {
        return Ok(());
    };
    let mut holds = String::new();
    let all = until(1500, || {
        holds = field.text("AXValue").to_lowercase();
        holds.contains(&written)
    });
    if !all && !holds.is_empty() && written.starts_with(&holds) {
        return Err(format!("the field only took {holds:?} of what was typed"));
    }
    // Its suggestions are for the first letters until it has gone quiet, and enter would choose one of those.
    until(1200, || quiet(field.pid()) > 150);
    Ok(())
}

/// One character: the key a person would press for it on this keyboard, or the character itself.
pub fn write(u: u16) -> Result<(), String> {
    static HALF: Mutex<Option<u16>> = Mutex::new(None);
    match u {
        10 => {
            taken_in()?;
            return press(&[RETURN]);
        }
        9 => return press(&[TAB]),
        // Rare characters come in two halves that only mean something together.
        0xd800..=0xdbff => {
            *HALF.lock().unwrap() = Some(u);
            return Ok(());
        }
        _ => {}
    }
    WRITTEN.lock().unwrap().extend(char::from_u32(u as u32));
    let (half, key) = (HALF.lock().unwrap().take(), LETTERS.get(&u).copied());
    let letters: Vec<u16> = half.into_iter().chain([u]).collect();
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(source(), key.map_or(0, |k| k.code), down);
        let shift = key.is_some_and(|k| k.shift);
        CGEvent::set_flags(event.as_deref(), CGEventFlags(if shift { SHIFT.holds } else { 0 }));
        unsafe { CGEvent::keyboard_set_unicode_string(event.as_deref(), letters.len() as _, letters.as_ptr()) };
        post(event)?
    }
    Ok(())
}
