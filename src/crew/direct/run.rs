//! Doing it: with the same hand and the same care as for the AI, in the window the person has in front.
use super::{early::beginning, read, steps::one_of, Around};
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
        let is_it = |c: &&Control| !c.kind.is_label() && !c.disabled && spoken(&c.name) == low;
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
        let said = self.with_around(|last, around| read(words, last, around));
        // In the end they may have wanted something else than it sounded like.
        if !said.steps.starts_with(&self.early.done) {
            self.forget_early()
        }
        let mut done = std::mem::take(&mut self.early).done.len();
        if said.steps.is_empty() {
            return None;
        }
        let names: Vec<String> = said.steps.iter().map(|a| in_words(a, &self.known)).collect();
        names[..done].iter().for_each(|name| self.tell_step(name));
        if let Some(step) = said.steps[..done].last() {
            self.last = Some(step.clone())
        }
        (self.direct, self.typed) = (true, Typed::default());
        let mut failed = None;
        for (step, name) in said.steps.iter().zip(&names).skip(done) {
            self.tell_step(name);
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
        // Said only if something came of it. If not, the AI looks why.
        if let Err(why) = self.sure_of_last(&Action::Look) {
            self.meanwhile += &format!("BUT {why}\n");
            return None;
        }
        said.all.then(|| Outcome::Done("Done.".into()))
    }

    /// They still speak: begins with what is safe. What is left is done once the sentence is over.
    pub(in crate::crew) fn ahead(&mut self, words: &str) {
        let now = self.with_around(|last, around| beginning(words, last, around));
        for step in self.early.next(now) {
            (self.direct, self.early.now) = (true, true);
            let done = self.take_step(&step, self.early.done.is_empty());
            (self.direct, self.early.now) = (false, false);
            if done.is_err() {
                self.early.off = true;
                break;
            }
            self.early.done.push(step)
        }
        self.release()
    }
    /// It came to nothing, but it was done.
    pub(in crate::crew) fn forget_early(&mut self) {
        let done = std::mem::take(&mut self.early).done;
        if !done.is_empty() {
            let names: Vec<String> = done.iter().map(|a| in_words(a, &self.known)).collect();
            let names = names.join("; ");
            self.meanwhile += &format!("DONE while they were still speaking, maybe not what they want: {names}\n")
        }
    }

    fn tell_step(&self, name: &str) {
        (self.team.tell)(Event::Step { worker: self.id, line: name.into(), words: name.into() })
    }
    fn with_around<T>(&self, read: impl FnOnce(Option<&Action>, &Around) -> T) -> T {
        let programs = |said: &str| one_of(self.team.programs.iter().map(|p| p.name.clone()), said);
        let windows = |said: &str| one_of(open().into_iter().map(title), said);
        read(self.last.as_ref(), &Around { program: &programs, window: &windows })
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
        until(8000, || {
            self.follow();
            self.window != 0 || self.coming.is_none() || person::stopped()
        });
        let name = match step {
            Action::Press(Target::Name(n)) | Action::Double(Target::Name(n)) | Action::Right(Target::Name(n)) => n,
            _ => return self.perform("", step),
        };
        if first {
            // Whatever was read before they spoke may be out of date.
            (self.acted, self.before) = (Instant::now(), None)
        }
        // What an earlier step brings up may take a moment. What is there already is there.
        let (start, patience) = (Instant::now(), Duration::from_millis(if first { 0 } else { 2000 }));
        let called = loop {
            let found = self.settled().and_then(|r| only(&r, name).map(|c| c.name.clone()));
            if found.is_some() || start.elapsed() >= patience || person::stopped() {
                break found;
            }
            nap(60)
        };
        let target = Target::Name(called.ok_or(format!("there is not exactly one thing called {name:?}"))?);
        self.perform(
            "",
            &match step {
                Action::Double(_) => Action::Double(target),
                Action::Right(_) => Action::Right(target),
                _ => Action::Press(target),
            },
        )
    }

    /// They mean the window they are looking at. It stays theirs.
    fn face_the_front(&mut self) -> Result<(), String> {
        let front = open().first().copied().ok_or("there is no window")?;
        if front != self.window {
            (self.window, self.before, self.coming) = (front, None, None);
            if !self.team.belongs_to(front, self.id) {
                self.lent.insert(front);
            }
        }
        Ok(())
    }
}
