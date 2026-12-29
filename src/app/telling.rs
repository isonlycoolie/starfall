//! What the words under the bubble say, and for how long: a phrase at a time, never longer than a line.
use std::time::Duration;

/// About as many letters as one reads at a glance.
const PHRASE: usize = 36;
/// More than this does not fit under the bubble, whatever it is.
const LINE: usize = 56;
/// As wide as the words may get, and about as wide as one letter, in the units of the interface.
const WIDEST: usize = 500;
const LETTER: usize = 8;
/// What stands around the words and in every button.
const AROUND: usize = 80;
const BUTTON: usize = 36;

/// A sentence at a time, in even parts, so that no word is left alone at the end.
pub fn phrases(text: &str) -> Vec<String> {
    sentences(text).into_iter().flat_map(|s| even(&s)).map(|p| short(&p)).collect()
}
fn sentences(text: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    for word in text.split_whitespace() {
        let now = all.last_mut().expect("there is always one");
        if !now.is_empty() {
            now.push(' ')
        }
        now.push_str(word);
        if word.ends_with(['.', '!', '?']) {
            all.push(String::new())
        }
    }
    all.retain(|s| !s.is_empty());
    all
}
fn even(sentence: &str) -> Vec<String> {
    let whole = sentence.chars().count();
    let parts = whole.div_ceil(PHRASE);
    let mut all: Vec<Vec<&str>> = vec![vec![]; parts];
    let (mut at, mut long) = (0, 0);
    for word in sentence.split(' ') {
        let letters = word.chars().count();
        // It belongs to the part its middle falls into.
        if at + 1 < parts && (2 * long + letters) * parts > 2 * whole * (at + 1) {
            at += 1
        }
        all[at].push(word);
        long += letters + 1
    }
    all.into_iter().filter(|p| !p.is_empty()).map(|p| p.join(" ")).collect()
}
/// A name without any space can be longer than the line.
fn short(phrase: &str) -> String {
    if phrase.chars().count() <= LINE {
        return phrase.into();
    }
    phrase.chars().take(LINE - 1).chain(['…']).collect()
}

/// How long it takes to write it.
pub fn time(phrase: &str) -> Duration {
    Duration::from_millis(260 + 125 * phrase.split_whitespace().count() as u64)
}

/// An answer that needs no more room than the line under the bubble.
pub fn fits(text: &str) -> bool {
    !text.trim().contains('\n') && text.trim().chars().count() < LINE - 4
}
/// A question that stands there with its answers beside it.
pub fn fits_with(text: &str, answers: &[String]) -> bool {
    let buttons: usize = answers.iter().map(|a| BUTTON + LETTER * a.chars().count()).sum();
    !answers.is_empty() && !text.trim().contains('\n') && AROUND + LETTER * text.chars().count() + buttons <= WIDEST
}

/// Letters, not arrows, Enter or a key held with others: those are told as control characters or private ones.
pub fn writes(key: &str) -> bool {
    !key.is_empty() && !key.chars().any(|c| c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c))
}

/// "24 seconds", as one says it.
pub fn took(time: Duration) -> String {
    let seconds = (time.as_secs_f64().round() as u64).max(1);
    let one = |n: u64, what: &str| if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") };
    match seconds {
        ..90 => one(seconds, "second"),
        ..5400 => one((seconds + 30) / 60, "minute"),
        _ => one((seconds + 1800) / 3600, "hour"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
