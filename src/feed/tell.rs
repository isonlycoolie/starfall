//! Writes down only what the conversation does not know yet.
use super::describe::{cut, describe};
use super::{find::matches_for, Control, Kind, Known, Reading};
use crate::desktop::{frame, program_of, title};
use std::collections::HashSet;

/// Out of view is still real, but a whole library would drown the conversation.
const MOST_OUT_OF_VIEW: usize = 260;

#[derive(Default)]
struct Page {
    lines: Vec<String>,
    words: Vec<String>,
    out_of_view: Vec<String>,
    left_out: usize,
}

impl Page {
    /// Plain words run together on one line.
    fn word(&mut self, s: String) {
        self.words.push(s);
        if self.words.len() >= 12 {
            self.flush()
        }
    }
    fn flush(&mut self) {
        if !self.words.is_empty() {
            self.lines.push(format!("\"{}\"", self.words.join(" | ")));
            self.words.clear()
        }
    }
}

/// A row that only wraps a link or button, and a label that only repeats what was just said, are one thing to a person.
fn repeats(c: &Control, next: Option<&Control>, said: &[String]) -> bool {
    let holds = |n: &Control| matches!(n.kind, Kind::Link | Kind::Button | Kind::Check | Kind::Radio);
    let wraps = matches!(c.kind, Kind::Item | Kind::Row)
        && next.is_some_and(|n| !n.name.is_empty() && holds(n) && c.name.contains(&n.name));
    let echoes = matches!(c.kind, Kind::Text | Kind::Image | Kind::Area)
        && c.value.is_empty()
        && said.iter().any(|s| s.contains(&c.name));
    wraps || echoes
}
