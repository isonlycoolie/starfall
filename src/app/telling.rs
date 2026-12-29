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
    fn a_long_sentence_comes_in_even_parts() {
        assert_eq!(phrases("Opening your budget sheet"), ["Opening your budget sheet"]);
        assert_eq!(phrases("Taxis and small gifts are still missing"), ["Taxis and small gifts", "are still missing"]);
        assert_eq!(phrases("It is ready. Shall I send it?"), ["It is ready.", "Shall I send it?"]);
        assert!(phrases("  ").is_empty());
        let long = phrases(&"reading the next page of the report ".repeat(6));
        let letters: Vec<usize> = long.iter().map(|p| p.chars().count()).collect();
        assert!(letters.iter().all(|l| (18..=48).contains(l)), "{letters:?}");
        assert!(phrases(&"日本語".repeat(40))[0].chars().count() <= LINE);
    }
    #[test]
    fn only_what_is_short_stays_under_the_bubble() {
        let answers = ["Keep both".to_string(), "Replace".to_string()];
        assert!(fits_with("Replace the old budget?", &answers) && !fits_with("Replace the old budget?", &[]));
        assert!(!fits_with(&"Really? ".repeat(9), &answers) && !fits_with("Send this?\nHello Juma", &answers));
        assert!(fits("Your budget is ready") && !fits("One\nTwo") && !fits(&"word ".repeat(20)));
    }
    #[test]
    fn only_letters_begin_to_write() {
        assert!(writes("a") && writes("é") && writes(" ") && writes("日"));
        assert!(!writes("") && !writes("\n") && !writes("\u{1b}") && !writes("\u{f700}"));
    }
    #[test]
    fn time_is_told_as_one_says_it() {
        let told = |s| took(Duration::from_secs(s));
        assert_eq!([told(0), told(24), told(89)], ["1 second", "24 seconds", "89 seconds"]);
        assert_eq!([told(90), told(600), told(7200)], ["2 minutes", "10 minutes", "2 hours"]);
    }
}
