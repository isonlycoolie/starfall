//! Proof from the states, so the AI need not spend a turn on checking.
use super::{action::Target, worker::*};
use crate::feed::{alternatives, as_words, told_name, Control, Reading};
use crate::hand::person;
use crate::machine::desktop::pid;
use std::time::{Duration, Instant};

const STATES: [&str; 6] = ["on", "off", "mixed", "selected", "open", "closed"];

fn mentions(c: &Control, low: &str) -> bool {
    c.name.to_lowercase().contains(low) || c.value.to_lowercase().contains(low)
}

/// "$1,200.00" and "1200" are the same number to a person.
fn same_number(a: &str, b: &str) -> bool {
    let number = |s: &str| {
        let plain: String = s.chars().filter(|c| !matches!(c, ',' | ' ' | '$' | '€' | '£')).collect();
        plain.trim_end_matches('%').parse::<f64>().ok()
    };
    number(a).zip(number(b)).is_some_and(|(a, b)| (a - b).abs() < 1e-9)
}

/// Is this true of the control?
fn holds(c: &Control, wanted: &str) -> bool {
    let low = wanted.to_lowercase();
    if low == "disabled" {
        return c.disabled;
    }
    if STATES.contains(&low.as_str()) {
        // A pressed toggle says "on", a chosen tab or option says "selected".
        return c.state == low || (low == "on" && c.state == "selected") || (low == "selected" && c.state == "on");
    }
    let held = if c.value.is_empty() { &c.name } else { &c.value };
    held.to_lowercase().contains(&low) || same_number(held, wanted)
}

fn says(c: &Control) -> String {
    let disabled = if c.disabled { "disabled" } else { "" };
    let words =
        [c.value.as_str(), c.state, disabled].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join(", ");
    if words.is_empty() {
        "nothing".into()
    } else {
        crate::feed::cut(&words, 200)
    }
}

/// Anywhere on a page, in view or not.
fn in_text(t: &Target, r: &Reading) -> bool {
    let Target::Name(words) = t else { return false };
    let text = r.text().to_lowercase();
    alternatives(words).iter().any(|w| text.contains(w))
}

impl Worker {
    /// Is this true of it in that reading?
    pub(super) fn is_so(&self, t: &Target, value: Option<&str>, r: &Reading) -> bool {
        self.meant(t, r).iter().any(|c| value.is_none_or(|v| holds(c, v))) || (value.is_none() && in_text(t, r))
    }
    /// Holds at once if it is so, or as soon as it becomes so.
    pub(super) fn expect(&mut self, t: &Target, value: Option<&str>) -> Result<(), String> {
        // A pause before it is time for it to become so.
        let start = self.patient.take().unwrap_or_else(Instant::now).max(Instant::now());
        let (mut from, mut seen) = (self.acted, None);
        loop {
            self.follow();
            let heard = person::changes(pid(self.window));
            if let Some(r) = self.eye.since(self.window, from) {
                if self.is_so(t, value, &r) {
                    return Ok(());
                }
                seen = self.meant(t, &r).first().map(|c| says(c));
            }
            if start.elapsed() > Duration::from_millis(1200) {
                break;
            }
            person::await_change(pid(self.window), heard, 40);
            from = Instant::now()
        }
        Err(match (seen, value) {
            (Some(is), Some(v)) => format!("expected {v:?}, but it is {is}"),
            _ => "it is not there".into(),
        })
    }

    fn meant<'r>(&self, t: &Target, r: &'r Reading) -> Vec<&'r Control> {
        match t {
            Target::Id(id) => {
                let key = self.known.get(*id).map(|c| &c.key);
                r.controls.iter().filter(|c| Some(&c.key) == key).collect()
            }
            Target::Name(name) => {
                let (low, cut) = (as_words(told_name(name)), told_name(name) != name);
                let is_it = |c: &&Control| {
                    let called = as_words(&c.name);
                    called == low || (cut && called.starts_with(&low))
                };
                let exact: Vec<_> = r.controls.iter().filter(is_it).collect();
                if !exact.is_empty() {
                    return exact;
                }
                let either = alternatives(name);
                r.controls.iter().filter(|c| either.iter().any(|w| mentions(c, w))).collect()
            }
            Target::At(..) | Target::Seen(..) => vec![],
        }
    }

    fn not_seen(&mut self, r: &Reading) -> Vec<String> {
        self.typed
            .unseen
            .retain(|w| !r.controls.iter().any(|c| mentions(c, w)) && !r.text().to_lowercase().contains(w));
        std::mem::take(&mut self.typed.unseen)
    }
    pub(super) fn all_landed(&mut self, r: &Reading) -> bool {
        let lost = self.not_seen(r);
        self.typed.unseen = lost;
        self.typed.unseen.is_empty()
    }
    /// What was typed must be somewhere. If no control holds it, it was painted, or it never landed.
    pub(super) fn lost(&mut self, r: &Reading) -> String {
        let lost = self.not_seen(r);
        if lost.is_empty() {
            return String::new();
        }
        let words = lost.iter().map(|w| format!("{w:?}")).collect::<Vec<_>>().join(", ");
        format!("NOT FOUND in any control: your typed {words}. Unless you already committed it to a canvas, it did not land: nothing was ready to take text.\n")
    }
}

#[cfg(test)]
mod tests {
    use super::same_number;

    #[test]
    fn numbers_match_however_they_are_written() {
        assert!(same_number("$1,200.00", "1200"));
        assert!(same_number("45%", "45"));
        assert!(!same_number("12", "120"));
        assert!(!same_number("twelve", "12"));
    }
}
