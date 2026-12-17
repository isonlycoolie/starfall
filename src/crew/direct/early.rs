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
mod tests {
    use super::*;
    use crate::crew::action::Action::*;
    use crate::crew::direct::steps::one_of;

    /// Plays a sentence the way it is heard, and tells what was begun after each reading.
    fn begun(heard: &[&str]) -> Vec<Vec<Action>> {
        let programs = ["Word", "Paint", "Paint 3D"];
        let find = |said: &str| one_of(programs.iter().map(|p| p.to_string()), said);
        let around = Around { program: &find, window: &|_| None };
        let mut early = Early::default();
        let each = heard.iter().map(|words| {
            let new = early.next(beginning(words, None, &around));
            early.done.extend(new.clone());
            new
        });
        each.collect()
    }
    fn open(name: &str) -> Vec<Action> {
        vec![Open(name.into())]
    }

    #[test]
    fn it_begins_once_they_went_on_and_only_once() {
        let heard = [
            "Open",
            "Open Word.",
            "Open Word and write",
            "Open Word and write a letter",
            "Open Word and write a letter to",
        ];
        assert_eq!(begun(&heard), [vec![], vec![], vec![], vec![], open("Word")]);
        let longer = ["Open Word and write a", "Open Word and write a letter", "Open Word and write a letter to Amina"];
        assert_eq!(begun(&longer), [vec![], open("Word"), vec![]]);
    }
    #[test]
    fn a_name_that_grows_is_waited_for() {
        let heard = ["Open Paint", "Open Paint", "Open Paint 3D and draw a", "Open Paint 3D and draw a house"];
        assert_eq!(begun(&heard), [vec![], vec![], vec![], open("Paint 3D")]);
    }
    #[test]
    fn words_that_change_begin_nothing() {
        assert!(begun(&["Open Word and write a", "Open Paint and draw a"]).concat().is_empty());
        assert!(begun(&["Open Word, no, open Paint", "Open Word, no, open Paint instead"]).concat().is_empty());
    }
    #[test]
    fn what_cannot_be_taken_back_waits_for_the_end() {
        for words in
            ["Click Save and then scroll down", "Press enter and then scroll down", "Type hello and scroll down"]
        {
            assert!(begun(&[words, words]).concat().is_empty(), "{words}");
        }
        let heard = ["Scroll down, then click Save and", "Scroll down, then click Save and scroll up"];
        assert_eq!(begun(&heard), [vec![], vec![Scroll(-5)]]);
    }
}
