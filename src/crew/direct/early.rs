//! A head start: what is safe to begin with while the person still speaks.
use super::{harmless, in_doubt, steps, Around};
use crate::crew::action::Action;
use crate::crew::direct::pieces::{bare, pieces};

/// The harmless beginning of a sentence that is not over. A part counts only once they clearly went on to the next:
/// "open Paint" may still become "open Paint 3D".
pub(super) fn beginning(words: &str, last: Option<&Action>, around: &Around) -> Vec<Action> {
    let words = words.replace(['“', '”', '„'], "\"");
    let mut found: Vec<Action> = vec![];
    if in_doubt(&words) {
        return found;
    }
    for two in pieces(&words).windows(2) {
        let said = bare(two[0].text);
        if said.is_empty() {
            continue;
        }
        let went_on = bare(two[1].text).contains(' ');
        match steps::step(said, found.last().or(last), around).filter(|s| went_on && harmless(s)) {
            Some(step) => found.push(step),
            None => break,
        }
    }
    found
}

/// What was begun of the sentence being spoken.
#[derive(Default)]
pub(in crate::crew) struct Early {
    pub done: Vec<Action>,
    /// How the sentence was understood the last time.
    seen: Vec<Action>,
    /// Something did not work. The rest waits for the whole sentence.
    pub off: bool,
    /// It is being done right now, so their voice is no reason to wait.
    pub now: bool,
}

impl Early {
    /// What to do now. Words still change while they are being spoken, so it takes the same twice in a row.
    pub(super) fn next(&mut self, now: Vec<Action>) -> Vec<Action> {
        let same = now.iter().zip(&self.seen).take_while(|(a, b)| a == b).count();
        let sure = now[..same].to_vec();
        self.seen = now;
        match sure.strip_prefix(&self.done[..]) {
            Some(more) if !self.off => more.to_vec(),
            _ => vec![],
        }
    }
}

#[cfg(test)]
