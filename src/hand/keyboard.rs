//! Pressing keys and typing.
use super::{person::still_ours, Hand};
use crate::machine::desktop::{front, pid, Window};
use crate::machine::keys::{named, press, write, Key, WHOLE_FIELD};
use std::time::{Duration, Instant};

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
        let start = Instant::now();
        // A pop-up toolbar never comes to the front itself; its program does.
        while front() != top && pid(front()) != pid(top) {
            if start.elapsed() > Duration::from_millis(400) {
                return Err("the window did not come to the front".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        for u in text.encode_utf16() {
            still_ours()?;
            write(u)?;
            std::thread::sleep(Duration::from_millis(if u == b'\n' as u16 { 12 } else { 3 }));
        }
        Ok(())
    }
}
