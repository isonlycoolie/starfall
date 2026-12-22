//! How long a person's hands would need, by the Keystroke-Level Model.
//! Think 1.35 s, point 1.1 s, click 0.2 s, key 0.28 s. Their reading time is not counted.
use super::action::Action;

const THINK: f64 = 1.35;
const POINT: f64 = 1.1;
const CLICK: f64 = 0.2;
const KEY: f64 = 0.28;

pub fn by_hand(a: &Action) -> f64 {
    let keys = |s: &str| s.chars().count() as f64 * KEY;
    match a {
        Action::Open(_) | Action::Pick(..) => THINK + 2.0 * (POINT + CLICK),
        Action::Use(_)
        | Action::Press(_)
        | Action::Right(_)
        | Action::Check(..)
        | Action::Scroll(_)
        | Action::ScrollTo(..) => THINK + POINT + CLICK,
        Action::Double(_) => THINK + POINT + 2.0 * CLICK,
        Action::Select(..) => THINK + 2.0 * (POINT + CLICK),
        Action::Hover(_) => THINK + POINT,
        Action::Set(_, text) => THINK + POINT + CLICK + keys(text),
        Action::Type(text) => THINK + keys(text),
        Action::Key(combo) => THINK + KEY * combo.split(['+', ' ']).count() as f64,
        Action::Drag(points) => THINK + POINT * points.len() as f64 + CLICK,
        _ => 0.0,
    }
}
