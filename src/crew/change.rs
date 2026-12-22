//! Changing what a control holds with the real pointer and keys, then making sure it does hold it.
use super::worker::*;
use crate::feed::{Control, Kind};
use crate::machine::keys::SELECT_ALL;
use crate::machine::Point;

/// Is what was typed in the field? Some never say what they hold, so nothing at all is a failure only if more speaks for it.
fn landed(was: &str, now: &str, goal: &str, had_keyboard: bool) -> Result<(), String> {
    match now {
        _ if now == goal => Ok(()),
        "" if !was.is_empty() => Err("it reads empty now, though it held something before: look again".into()),
        "" if !had_keyboard => Err("it never took the keyboard and reads empty: the text may be elsewhere".into()),
        "" => Ok(()),
        _ => Err(format!("it now holds {now:?}")),
    }
}

impl Worker {
    pub(super) fn set(&mut self, c: &Control, text: &str) -> Result<(), String> {
        if c.kind == Kind::Slider {
            let number = text.trim_end_matches(|x: char| !x.is_ascii_digit());
            let v: f64 = number.parse().map_err(|_| "a slider needs a number")?;
            return c.el.set_number(v);
        }
        let (at, goal) = (self.spot(c)?, text.trim_end_matches('\n'));
        let (other, was) = (self.written_in(at), c.value_now());
        self.hand()?.click(at, c.window)?;
        let mut had_keyboard = c.kind != Kind::Combo && until(300, || c.el.has_keyboard());
        // Selecting all and typing would replace what that one holds.
        if let Some(o) = other.filter(|o| !until(300, || c.el.has_keyboard() || !o.el.has_keyboard())) {
            return Err(format!("the keyboard stayed in {:?}, so nothing was typed", crate::feed::cut(&o.name, 60)));
        }
        let hand = self.hand()?;
        if c.kind == Kind::Combo {
            nap(40);
            hand.keys(SELECT_ALL)?;
            hand.type_text(&format!("{goal}\n"), c.window)?
        } else {
            if !c.value_now().is_empty() {
                hand.select_field()?;
                if goal.is_empty() {
                    hand.keys("delete")?
                }
            }
            hand.type_text(goal, c.window)?
        }
        if !until(900, || c.value_now() == goal) {
            had_keyboard |= c.kind == Kind::Combo || c.el.has_keyboard();
            landed(&was, &c.value_now(), goal, had_keyboard)?
        }
        if text.ends_with('\n') && c.kind != Kind::Combo {
            hand.keys("enter")?
        }
        Ok(())
    }

    /// What the person or the AI could be writing in now, if it is not at this place.
    fn written_in(&self, at: Point) -> Option<Control> {
        let r = self.eye.latest().filter(|r| r.window == self.window)?;
        let writes = |c: &&Control| c.focused && matches!(c.kind, Kind::Field | Kind::Combo | Kind::Doc);
        let away = |c: &&Control| {
            c.rect_now().is_some_and(|r| at.x < r.left || at.x >= r.right || at.y < r.top || at.y >= r.bottom)
        };
        r.controls.iter().filter(writes).filter(away).find(|c| c.writable() && c.el.has_keyboard()).cloned()
    }

    pub(super) fn check(&mut self, c: &Control, on: bool) -> Result<(), String> {
        // One that is half on may need a second press to come to what is wanted.
        let presses = if c.state == "mixed" { 2 } else { 1 };
        for _ in 0..presses {
            if c.el.is_on() == Some(on) {
                return Ok(());
            }
            let at = self.spot(c)?;
            self.hand()?.click(at, c.window)?;
            if until(500, || c.el.is_on() == Some(on)) {
                return Ok(());
            }
        }
        Err("it did not change".into())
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

#[cfg(test)]
mod tests {
    use super::landed;

    #[test]
    fn a_field_that_reads_empty_is_not_simply_believed() {
        assert!(landed("", "Asha", "Asha", false).is_ok());
        assert!(landed("", "", "Asha", true).is_ok(), "a password is never read back");
        assert!(landed("", "", "Asha", false).is_err());
        assert!(landed("Juma", "", "Asha", true).is_err());
        assert!(landed("Juma", "", "", true).is_ok(), "it was to be emptied");
        assert!(landed("", "JumaAsha", "Asha", true).is_err());
    }
}
