//! Doing it: with the same hand and the same care as for the AI, in the window the person has in front.
use super::{read, steps::one_of, Around};
use crate::crew::action::{Action, Target};
use crate::crew::team::{Event, Outcome};
use crate::crew::words::in_words;
use crate::crew::worker::{nap, Typed, Worker};
use crate::feed::{Control, Reading};
use crate::hand::person;
use crate::machine::desktop::{open, title};
use crate::machine::until;
use std::time::{Duration, Instant};

/// Someone may scroll all day. The AI only needs to hear of the last of it.
const MOST_NEWS: usize = 1500;

/// Dots and signs around a name are not spoken.
fn spoken(name: &str) -> String {
    name.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// The only control that is called this. Two of them, or none, are for the AI to tell apart.
fn only<'r>(r: &'r Reading, name: &str) -> Option<&'r Control> {
    let called = |name: &str| {
        let low = spoken(name);
        let is_it = |c: &&Control| !c.kind.is_label() && c.state != "disabled" && spoken(&c.name) == low;
        let mut found = r.controls.iter().filter(is_it);
        found.next().filter(|_| !low.is_empty() && found.next().is_none())
    };
    // "The Save button" is called Save.
    let kinds = [" button", " link", " tab", " menu", " icon", " option", " checkbox"];
    let low = name.to_lowercase();
    called(name).or_else(|| kinds.iter().find_map(|k| low.strip_suffix(k)).and_then(called))
}

impl Worker {
    /// Does what needs no thinking. The outcome if that was all of it; None if the AI has to go on from there.
    pub(in crate::crew) fn directly(&mut self, words: &str) -> Option<Outcome> {
        let programs = |said: &str| one_of(self.team.programs.iter().map(|p| p.name.clone()), said);
        let windows = |said: &str| one_of(open().into_iter().map(title), said);
        let said = read(words, self.last.as_ref(), &Around { program: &programs, window: &windows });
        if said.steps.is_empty() {
            return None;
        }
        let names: Vec<String> = said.steps.iter().map(|a| in_words(a, &self.known)).collect();
        (self.direct, self.typed) = (true, Typed::default());
        let (mut done, mut failed) = (0, None);
        for (step, name) in said.steps.iter().zip(&names) {
            (self.team.tell)(Event::Step { worker: self.id, line: name.clone(), words: name.clone() });
            let first = said.steps[..done].iter().all(|a| matches!(a, Action::Pause(_)));
            if let Err(e) = self.take_step(step, first) {
                failed = Some(e);
                break;
            }
            self.last = Some(step.clone());
            done += 1
        }
        (self.direct, self.typed) = (false, Typed::default());
        self.release();
        if person::gave_up() {
            return Some(Outcome::Stopped);
        }
        if self.meanwhile.len() > MOST_NEWS {
            self.meanwhile.clear()
        }
        self.meanwhile += &format!("ALREADY DONE without you: {}\n", names[..done].join("; "));
        if let Some(why) = failed {
            let left = names[done..].join("; ");
            self.meanwhile += &format!("NOT DONE, this is yours: {left}. The first of it did not work: {why}\n");
            if let Some(question) = self.needs_yes.take() {
                return Some(Outcome::Asks(question));
            }
            return None;
        }
        said.all.then(|| Outcome::Done("Done.".into()))
    }

    fn take_step(&mut self, step: &Action, first: bool) -> Result<(), String> {
        match step {
            Action::Open(_) | Action::Use(_) => return self.perform("", step),
            Action::Pause(ms) => {
                let start = Instant::now();
                while start.elapsed() < Duration::from_millis(*ms) && !person::stopped() {
                    nap(20)
                }
                return if person::stopped() { Err("stopped".into()) } else { Ok(()) };
            }
            _ => {}
        }
        if first {
            self.face_the_front()?
        }
        // A program that was only just asked for may still be on its way.
