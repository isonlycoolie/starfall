//! Simple things someone asks for, done at once and without the AI: "scroll down", "click Save, then press enter".
//! All of it has to be clear. Of a longer wish only a harmless beginning is done ahead, while the AI gets the whole.
mod early;
mod pieces;
mod run;
mod steps;
#[cfg(test)]
mod tests;

use super::action::Action;
use crate::voice::is_unsure;
pub(super) use early::Early;
use pieces::{bare, pieces, Joint};

/// What there is to open and to go to: the full name for what someone called it.
pub(super) struct Around<'a> {
    pub program: &'a dyn Fn(&str) -> Option<String>,
    pub window: &'a dyn Fn(&str) -> Option<String>,
}

#[derive(PartialEq, Debug)]
struct Said {
    steps: Vec<Action>,
    /// Nothing is left for the AI.
    all: bool,
}

/// Words that may take back or change what came before them.
const DOUBTS: [&str; 18] = [
    "no", "not", "don't", "dont", "never", "instead", "actually", "rather", "unless", "if", "before", "when", "until",
    "while", "sorry", "mean", "without", "wait",
];

fn in_doubt(words: &str) -> bool {
    if is_unsure(words) {
        return true;
    }
    let low = words.to_lowercase().replace('’', "'");
    low.split(|c: char| !c.is_alphanumeric() && c != '\'').any(|w| DOUBTS.contains(&w))
}

/// Doing it and then wanting something else costs them nothing.
fn harmless(a: &Action) -> bool {
    matches!(a, Action::Open(_) | Action::Scroll(_))
}

/// Was something called by a name, which may go on after an "and"?
fn names_something(a: &Action) -> bool {
    matches!(
        a,
        Action::Press(_) | Action::Double(_) | Action::Right(_) | Action::Open(_) | Action::Use(_) | Action::Wait(..)
    )
}

fn read(words: &str, last: Option<&Action>, around: &Around) -> Said {
    let words = words.replace(['“', '”', '„'], "\"");
    let (mut steps, mut all) = (vec![], true);
    for piece in pieces(&words) {
        let said = bare(piece.text);
        if said.is_empty() {
            continue;
        }
        let part_of_a_name =
            piece.joint == Joint::And && steps.last().is_some_and(names_something) && !said.contains(' ');
        match steps::step(said, steps.last().or(last), around).filter(|_| !part_of_a_name) {
            Some(step) => steps.push(step),
            None => {
                all = false;
                break;
            }
        }
    }
    if !all {
        let ahead = if in_doubt(&words) { 0 } else { steps.iter().take_while(|a| harmless(a)).count() };
        steps.truncate(ahead)
    }
    Said { all: all && !steps.is_empty(), steps }
}
