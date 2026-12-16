//! Proof from the states, so the AI need not spend a turn on checking.
use super::{action::Target, worker::*};
use crate::feed::{alternatives, Control, Reading};
use std::time::{Duration, Instant};

const STATES: [&str; 6] = ["on", "off", "selected", "open", "closed", "disabled"];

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
    if STATES.contains(&low.as_str()) {
        // A pressed toggle says "on", a chosen tab or option says "selected".
        return c.state == low || (low == "on" && c.state == "selected") || (low == "selected" && c.state == "on");
    }
    let held = if c.value.is_empty() { &c.name } else { &c.value };
    held.to_lowercase().contains(&low) || same_number(held, wanted)
}

fn says(c: &Control) -> String {
    let words = [c.value.as_str(), c.state].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join(", ");
    if words.is_empty() {
        "nothing".into()
    } else {
        crate::feed::cut(&words, 200)
    }
}

impl Worker {
    /// Holds at once if it is so, or as soon as it becomes so.
    pub(super) fn expect(&mut self, t: &Target, value: Option<&str>) -> Result<(), String> {
        let (start, mut from, mut seen) = (Instant::now(), self.acted, None);
        loop {
            self.follow();
            if let Some(r) = self.eye.since(self.window, from) {
                let found = self.meant(t, &r);
                if found.iter().any(|c| value.is_none_or(|v| holds(c, v))) {
                    return Ok(());
                }
                seen = found.first().map(|c| says(c));
            }
            if start.elapsed() > Duration::from_millis(1200) {
                break;
            }
            nap(40);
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
                let low = name.to_lowercase();
                let exact: Vec<_> = r.controls.iter().filter(|c| c.name.to_lowercase() == low).collect();
                if !exact.is_empty() {
                    return exact;
                }
                let either = alternatives(name);
                r.controls.iter().filter(|c| either.iter().any(|w| mentions(c, w))).collect()
            }
            Target::At(..) => vec![],
        }
    }
}
