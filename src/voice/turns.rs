//! Whose turn it is. Voice projects agree on this much: someone who seems to speak gets silence at once, but nothing
//! is given up until there are words. Without words it was only noise, and the work goes on as if nothing had been.
use super::Heard;
use std::time::{Duration, Instant};

/// A shorter sound is a click or a cough.
const SPEAKS: Duration = Duration::from_millis(250);
/// This long without a single word is noise: music, a fan, a room full of people.
const NOISE: Duration = Duration::from_secs(2);
/// How long to wait for the rest of a sentence that does not sound finished.
const REST: Duration = Duration::from_millis(900);

#[derive(Default)]
pub struct Turns {
    /// Since when there is sound that may be speech.
    since: Option<Instant>,
    /// The work has been asked to wait.
    waiting: bool,
    words: bool,
    /// The first part of a sentence that goes on.
    so_far: String,
    until: Option<Instant>,
}

impl Turns {
    /// Is someone making a sound that may be speech?
    pub fn sound(&mut self, on: bool, now: Instant, tell: &dyn Fn(Heard)) {
        if on {
            let since = *self.since.get_or_insert(now);
            self.until = None;
            let noise = !self.words && self.so_far.is_empty() && now - since > NOISE;
            self.wait((now - since >= SPEAKS || !self.so_far.is_empty()) && !noise, tell)
        } else {
            self.since = None;
            if self.until.is_some_and(|u| now >= u) {
                self.finish(tell)
            } else if self.until.is_none() {
                self.wait(false, tell)
            }
        }
    }
    /// What the sentence seems to be so far.
    pub fn saying(&mut self, words: String, tell: &dyn Fn(Heard)) {
        if !words.is_empty() {
            self.words = true;
            tell(Heard::Saying(self.joined(&words)))
        }
    }
    /// They paused after this.
    pub fn paused(&mut self, words: String, now: Instant, tell: &dyn Fn(Heard)) {
        self.since = None;
        // A cough has no words.
        if words.chars().any(char::is_alphanumeric) {
            self.so_far = self.joined(&words)
        }
        self.words = false;
        if self.so_far.is_empty() {
            tell(Heard::Saying(String::new()));
            return self.wait(false, tell);
        }
        // The recogniser puts a full stop only where a sentence sounds complete.
        if self.so_far.ends_with(['.', '?', '!']) {
            self.finish(tell)
        } else {
            self.until = Some(now + REST)
        }
    }

    fn joined(&self, more: &str) -> String {
        if self.so_far.is_empty() {
            more.into()
        } else {
            format!("{} {more}", self.so_far)
        }
    }
    /// The words come first, so that nothing starts again before they are known.
    fn finish(&mut self, tell: &dyn Fn(Heard)) {
        self.until = None;
        tell(Heard::Said(std::mem::take(&mut self.so_far)));
        self.wait(false, tell)
    }
    fn wait(&mut self, on: bool, tell: &dyn Fn(Heard)) {
        if std::mem::replace(&mut self.waiting, on) != on {
            tell(Heard::Speaking(on))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Plays this out, with times in ms, and tells what came of it.
    fn play(script: impl FnOnce(&mut Turns, &dyn Fn(u64) -> Instant, &dyn Fn(Heard))) -> Vec<String> {
        let (start, log) = (Instant::now(), RefCell::new(vec![]));
        let tell = |h: Heard| {
            log.borrow_mut().push(match h {
                Heard::Speaking(on) => if on { "wait" } else { "go on" }.to_string(),
                Heard::Said(s) => s,
                _ => return,
            })
        };
        script(&mut Turns::default(), &|ms| start + Duration::from_millis(ms), &tell);
        log.into_inner()
    }

    #[test]
    fn a_click_changes_nothing() {
        let log = play(|t, at, tell| {
            t.sound(true, at(0), tell);
            t.sound(true, at(100), tell);
            t.sound(false, at(200), tell)
        });
        assert!(log.is_empty());
    }
    #[test]
    fn noise_only_makes_it_wait_a_moment() {
        let log = play(|t, at, tell| {
            (0..40).for_each(|i| t.sound(true, at(i * 100), tell));
            t.paused(String::new(), at(4100), tell);
        });
        assert_eq!(log, ["wait", "go on"]);
    }
    #[test]
    fn words_are_heard_before_anything_goes_on() {
        let log = play(|t, at, tell| {
            t.sound(true, at(0), tell);
            t.sound(true, at(300), tell);
            t.saying("No, no".into(), tell);
            (4..40).for_each(|i| t.sound(true, at(i * 100), tell));
            t.paused("No, no, another one.".into(), at(4100), tell)
        });
        assert_eq!(log, ["wait", "No, no, another one.", "go on"]);
    }
    #[test]
    fn a_pause_inside_a_sentence_does_not_end_it() {
        let log = play(|t, at, tell| {
            t.sound(true, at(0), tell);
            t.sound(true, at(300), tell);
            t.paused("Open the".into(), at(1000), tell);
            t.sound(false, at(1300), tell);
            t.sound(true, at(1500), tell);
            t.sound(true, at(1800), tell);
            t.paused("browser.".into(), at(2400), tell)
        });
        assert_eq!(log, ["wait", "Open the browser.", "go on"]);
    }
    #[test]
    fn an_unfinished_sentence_is_taken_after_a_while() {
        let log = play(|t, at, tell| {
            t.sound(true, at(0), tell);
            t.sound(true, at(300), tell);
            t.paused("Go back".into(), at(1000), tell);
            t.sound(false, at(1500), tell);
            t.sound(false, at(2000), tell)
        });
        assert_eq!(log, ["wait", "Go back", "go on"]);
    }
}
