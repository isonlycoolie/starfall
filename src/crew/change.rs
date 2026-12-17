//! Changing what a control holds with the real pointer and keys, then making sure it does hold it.
use super::worker::*;
use crate::feed::{Control, Kind};
use crate::machine::keys::SELECT_ALL;

impl Worker {
    pub(super) fn set(&mut self, c: &Control, text: &str) -> Result<(), String> {
        if c.kind == Kind::Slider {
            let number = text.trim_end_matches(|x: char| !x.is_ascii_digit());
            let v: f64 = number.parse().map_err(|_| "a slider needs a number")?;
            return c.el.set_number(v);
        }
        let (at, goal) = (self.spot(c)?, text.trim_end_matches('\n'));
        let hand = self.hand()?;
        hand.click(at, c.window)?;
        if c.kind == Kind::Combo {
            nap(40);
            hand.keys(SELECT_ALL)?;
            hand.type_text(&format!("{goal}\n"), c.window)?
        } else {
            until(300, || c.el.has_keyboard());
            if !c.value_now().is_empty() {
                hand.select_field()?;
                if goal.is_empty() {
                    hand.keys("delete")?
                }
            }
            hand.type_text(goal, c.window)?
        }
        if !until(900, || c.value_now() == goal) && !c.value_now().is_empty() {
            return Err(format!("it now holds {:?}", c.value_now()));
        }
        if text.ends_with('\n') && c.kind != Kind::Combo {
            hand.keys("enter")?
        }
        Ok(())
    }

    pub(super) fn check(&mut self, c: &Control, on: bool) -> Result<(), String> {
        if c.el.is_on() != Some(on) {
            let at = self.spot(c)?;
            self.hand()?.click(at, c.window)?;
            if !until(500, || c.el.is_on() == Some(on)) {
                return Err("it did not change".into());
            }
        }
        Ok(())
    }

    pub(super) fn pick(&mut self, c: &Control, option: &str) -> Result<(), String> {
        let at = self.spot(c)?;
        self.hand()?.click(at, c.window)?;
        let mut spot = None;
        until(800, || {
            spot = self.reader.option_at(c, option);
            spot.is_some()
        });
        let spot = spot.ok_or(format!("{option:?} is not in the list"))?;
        self.hand()?.click(spot, c.window)?;
        let right = || matches!(c.el.chosen().as_str(), s if s.is_empty() || s == option);
        if until(600, right) {
            Ok(())
        } else {
            Err(format!("it now shows {:?}", c.el.chosen()))
        }
    }
}
