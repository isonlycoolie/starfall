//! Pressing keys and typing.
use super::{person::still_ours, Hand};
use crate::machine::desktop::{front, pid, Window};
use crate::machine::keys::{named, press, write, Key, WHOLE_FIELD};
use std::time::{Duration, Instant};

/// From one letter to the next.
const BEAT: Duration = Duration::from_millis(3);
/// After a new line programs have more to do.
const LINE: Duration = Duration::from_millis(12);
/// So many letters may follow at once when the system let us sleep too long.
const CATCH_UP: u32 = 4;
/// After so many letters it looks again whether they still go where they should.
const LOOK: usize = 16;

/// When the next letter is due. Counted from when this one was, so that sleeping too long does not add up.
fn due(last: Instant, now: Instant) -> Instant {
    (last + BEAT).max(now - BEAT * CATCH_UP)
}

/// Waits a moment for a window to be in front.
fn in_front(top: Window) -> bool {
    let start = Instant::now();
    // A pop-up toolbar never comes to the front itself; its program does.
    while front() != top && pid(front()) != pid(top) {
        if start.elapsed() > Duration::from_millis(400) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

/// What the AI hears when another window took the front, after so many letters.
fn cut_off(text: &str, typed: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take(typed).collect();
    let done = String::from_utf16_lossy(&units);
    let last: Vec<char> = done.chars().rev().take(30).collect();
    let last: String = last.into_iter().rev().collect();
    format!("another window came to the front while typing. The last that was typed is {last:?}, the rest was not")
}

impl Hand {
    pub(crate) fn tap(&mut self, keys: &[Key]) -> Result<(), String> {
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
    /// Selects everything in the field, so typing replaces it.
    pub fn select_field(&mut self) -> Result<(), String> {
        WHOLE_FIELD.iter().try_for_each(|keys| self.tap(keys))?;
        std::thread::sleep(Duration::from_millis(8));
        Ok(())
    }
    /// Types into whatever has the keyboard, but only while that window is in front.
    /// About 3 ms a key: every program keeps up, and no typist comes close.
    pub fn type_text(&mut self, text: &str, top: Window) -> Result<(), String> {
        if !in_front(top) {
            return Err("the window did not come to the front".into());
        }
        let mut next = Instant::now();
        for (i, u) in text.encode_utf16().enumerate() {
            still_ours()?;
            if i > 0 && i % LOOK == 0 && !in_front(top) {
                return Err(cut_off(text, i));
            }
            write(u)?;
            let now = Instant::now();
            next = if u == b'\n' as u16 { now + LINE } else { due(next, now) };
            std::thread::sleep(next.saturating_duration_since(now));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_that_is_cut_off_says_how_far_it_came() {
        let said = cut_off("Dear Asha,\nthank you for the invitation to the party", 32);
        assert!(said.contains("thank you for the inv") && !said.contains("invitation"), "{said}");
    }

    #[test]
    fn sleeping_too_long_does_not_slow_typing() {
        let start = Instant::now();
        assert_eq!(due(start, start), start + BEAT);
        // Two letters late: the next is due at once, and the one after it still keeps the beat.
        let late = start + BEAT * 3;
        assert_eq!(due(start, late), start + BEAT);
        // After a long stop it does not send everything in one go.
        let stopped = start + Duration::from_secs(5);
        assert_eq!(due(start, stopped), stopped - BEAT * CATCH_UP);
    }
}
