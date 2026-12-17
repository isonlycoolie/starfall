//! What the person is saying, word by word. A sentence is read again and again while it grows: only what is new in it
//! may move on the screen.
use slint::{Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

/// Between two words that were heard at once, and for all of them together. The next reading follows soon.
const PACE: Duration = Duration::from_millis(80);
const ALL: Duration = Duration::from_millis(480);
/// How long a finished sentence can still be read.
const REST: Duration = Duration::from_millis(1100);

#[derive(Default)]
pub struct Hearing(Rc<Parts>);

#[derive(Default)]
struct Parts {
    shown: Rc<VecModel<SharedString>>,
    /// Heard, and about to be shown.
    coming: RefCell<VecDeque<String>>,
    next: Timer,
    over: Timer,
}

/// Commas, capitals and full stops come and go while a sentence grows. It is still the same word.
fn bare(word: &str) -> String {
    word.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Where each of the new words was before, if it was there: the longest run of words both have in common.
fn kept(old: &[String], new: &[String]) -> Vec<Option<usize>> {
    let (a, b): (Vec<_>, Vec<_>) = (old.iter().map(|w| bare(w)).collect(), new.iter().map(|w| bare(w)).collect());
    // How much is in common from here to the end.
    let mut common = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            let one = if a[i] == b[j] { common[i + 1][j + 1] + 1 } else { 0 };
            common[i][j] = one.max(common[i + 1][j]).max(common[i][j + 1])
        }
    }
    let (mut i, mut found) = (0, vec![]);
    for j in 0..b.len() {
        while i < a.len() && a[i] != b[j] && common[i + 1][j] >= common[i][j + 1] {
            i += 1
        }
        let same = i < a.len() && a[i] == b[j];
        found.push(same.then_some(i));
        i += same as usize
    }
    found
}

impl Hearing {
    pub fn model(&self) -> ModelRc<SharedString> {
        ModelRc::from(self.0.shown.clone())
    }

    /// The sentence as it seems to be now.
    pub fn show(&self, sentence: &str) {
        self.0.over.stop();
        let waiting = self.0.correct(sentence);
        if waiting == 0 {
            return self.0.next.stop();
        }
        let (parts, pace) = (Rc::downgrade(&self.0), PACE.min(ALL / waiting as u32));
        self.0.next.start(TimerMode::Repeated, pace, move || {
            if let Some(p) = parts.upgrade().filter(|p| !p.one_more()) {
                p.next.stop()
            }
        });
        self.0.one_more();
    }

    /// All of it was said. It stays until it could be read.
    pub fn finish(&self, sentence: &str) {
        self.show(sentence);
        let parts = Rc::downgrade(&self.0);
        self.0.over.start(TimerMode::SingleShot, REST, move || {
            if let Some(p) = parts.upgrade() {
                p.next.stop();
                p.shown.set_vec(vec![])
            }
        })
    }
}

impl Parts {
    /// Puts right what is there already. How many words are still to come after it?
    fn correct(&self, sentence: &str) -> usize {
        let new: Vec<String> = sentence.split_whitespace().map(String::from).collect();
        let old: Vec<String> = self.shown.iter().map(String::from).collect();
        let kept = kept(&old, &new);
        // Only the end may grow slowly. A gap in the middle would push the rest back and forth.
        let end = kept.iter().rposition(Option::is_some).map_or(0, |last| last + 1);
        let mut gone = 0;
        for (at, (word, was)) in new.iter().zip(&kept).take(end).enumerate() {
            let Some(was) = was else {
                self.shown.insert(at, word.into());
                continue;
            };
            // Whatever stood before it is not there any more.
            (gone..*was).for_each(|_| drop(self.shown.remove(at)));
            gone = was + 1;
            if self.shown.row_data(at).is_some_and(|w| w != word.as_str()) {
                self.shown.set_row_data(at, word.into())
            }
        }
        while self.shown.row_count() > end {
            self.shown.remove(end);
        }
        let waiting = new.len() - end;
        *self.coming.borrow_mut() = new.into_iter().skip(end).collect();
        waiting
    }
    /// Shows the next word. False if there is none after it.
    fn one_more(&self) -> bool {
        let mut coming = self.coming.borrow_mut();
        if let Some(word) = coming.pop_front() {
            self.shown.push(word.into())
        }
        !coming.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows these one after another, each in full. Tells what is put right at once, and how many words come after.
    fn play(readings: &[&str]) -> Vec<(String, usize)> {
        let parts = Parts::default();
        let each = readings.iter().map(|sentence| {
            let waiting = parts.correct(sentence);
            let at_once = parts.shown.iter().collect::<Vec<_>>().join(" ");
            while parts.one_more() {}
            assert_eq!(parts.shown.iter().collect::<Vec<_>>().join(" "), *sentence);
            (at_once, waiting)
        });
        each.collect()
    }
    fn is(at_once: &str, waiting: usize) -> (String, usize) {
        (at_once.into(), waiting)
    }

    #[test]
    fn only_new_words_are_added() {
        let heard = ["Open", "Open Word.", "Open word and write a", "Open Word, and write a letter."];
        assert_eq!(play(&heard), [is("", 1), is("Open", 1), is("Open word", 3), is("Open Word, and write a", 1)]);
    }
    #[test]
    fn a_corrected_word_changes_in_its_place() {
        let heard = ["I want to by a car", "I want to buy a car", "I want to buy a red car now"];
        assert_eq!(play(&heard)[1..], [is("I want to buy a car", 0), is("I want to buy a red car", 1)]);
        let heard = ["find me the the bus", "find me the bus", "find a bus"];
        assert_eq!(play(&heard)[1..], [is("find me the bus", 0), is("find a bus", 0)]);
    }
    #[test]
    fn it_may_turn_out_to_be_something_else() {
        assert_eq!(play(&["one two three", "four five", "", "a a b a"])[1..], [is("", 2), is("", 0), is("", 4)]);
    }
    #[test]
    fn words_still_to_come_are_not_lost() {
        let parts = Parts::default();
        parts.correct("Open Word and write");
        parts.one_more();
        assert_eq!(parts.correct("Open Word and write a letter"), 5);
        while parts.one_more() {}
        assert_eq!(parts.shown.row_count(), 6);
    }
}
