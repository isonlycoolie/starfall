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
