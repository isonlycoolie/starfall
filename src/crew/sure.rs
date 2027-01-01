//! Nothing is done blindly. Of every press it is known whether anything came of it before the next step builds on it;
//! what cannot be taken back is pressed only in a window the AI has seen as it is; and a job is done only once something
//! proved it, or the AI has looked.
use super::{action::Action, action::Target, calm::takes_keys, consent::risk_of, worker::*};
use crate::feed::{as_words, Control, Kind, Reading};
use crate::hand::person;
use crate::machine::clipboard;
use crate::machine::desktop::{exists, front, pid, title, Window};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The next step waits so long for anything to come of a press. Mostly it comes at once.
const ANSWERS: Duration = Duration::from_millis(900);
/// Someone who waits for words goes on waiting so long though nothing at all came of the press before.
const DEAD: Duration = Duration::from_secs(4);
/// So often in one job it is shown its window before "done" counts. More would only go round in circles.
const SHOWN: usize = 3;

#[derive(Default)]
pub(super) struct Sure {
    pressed: Option<Pressed>,
    /// The last thing done that nothing has proved yet.
    unproved: Option<String>,
    /// What "done" was not taken for the last time, and how often that was in this job.
    shown: (String, usize),
    /// So many steps since the AI was last told what its window shows.
    steps: usize,
    /// The person agreed to these steps beforehand, as they stand.
    pub agreed: bool,
    /// How it was before the press that is being made, if anything can be told from that.
    pub aimed: Option<Around>,
}

/// What a press may change without a word of its window being another one.
pub(super) struct Around {
    title: String,
    front: Window,
    copied: u64,
}
impl Around {
    pub fn of(w: Window) -> Around {
        Around { title: title(w), front: front(), copied: clipboard::changes() }
    }
}

/// A press nobody has seen anything come of, and its window as it was.
struct Pressed {
    line: String,
    at: Instant,
    window: Window,
    around: Around,
    was: Arc<Reading>,
}

impl Pressed {
    fn nothing_came(&self) -> String {
        format!("nothing came of {}: the window says exactly what it said before", self.line)
    }
    /// A window that says nothing at all may well have changed.
    fn can_tell(&self) -> bool {
        !self.was.is_bare()
    }
}

/// Names that change by themselves, such as "Messages (3)" or a time, are still the same thing.
fn still_called(was: &str, is: &str) -> bool {
    let letters = |s: &str| as_words(s).chars().filter(|c| c.is_alphabetic()).collect::<String>();
    let (was, is) = (letters(was), letters(is));
    was == is || (!was.is_empty() && !is.is_empty() && (was.starts_with(&is) || is.starts_with(&was)))
}

/// The same for what cannot be taken back: there a number may be what it costs or who gets it.
fn still_exactly(was: &str, is: &str) -> bool {
    let numbers = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    still_called(was, is) && numbers(was) == numbers(is)
}

/// Does it say anything it did not say before? That the button which was pressed has the keyboard now is no answer: a
/// dead one takes it too. A place to write in that has it is one.
fn says_more(was: &Reading, now: &Reading) -> bool {
    // What is added to the name of the open tab, such as the memory it uses, comes by itself. A new page shows in the title.
    let tab = |a: &Control, b: &Control| a.kind == Kind::Tab && a.state == "selected" && still_called(&a.name, &b.name);
    let same = |(a, b): (&Control, &Control)| {
        let name = if tab(a, b) { &a.name } else { &b.name };
        (&a.key, &a.name, &a.value, a.state, a.disabled) == (&b.key, name, &b.value, b.state, b.disabled)
    };
    let writes = |r: &Reading| r.controls.iter().find(takes_keys).map(|c| c.key.clone());
    was.controls.len() != now.controls.len()
        || !was.controls.iter().zip(&now.controls).all(same)
        || (writes(now).is_some() && writes(now) != writes(was))
}

/// Pressing it again changes nothing, and that is no mistake. What a menu does, such as making words bold, is often not
/// to be read anywhere either.
pub(super) fn is_so_already(c: &Control) -> bool {
    c.state == "selected"
        || c.kind == Kind::Menu
        || (c.focused && matches!(c.kind, Kind::Field | Kind::Combo | Kind::Doc))
}

impl Worker {
    /// A step was carried out. What is to be seen of it?
    pub(super) fn has_done(&mut self, line: &str, a: &Action) {
        use Action::*;
        let proves = matches!(a, Wait(..) | Gone(..) | Expect(..));
        let acts = matches!(
            a,
            Press(_) | Double(_) | Right(_) | Key(_) | Type(_) | Drag(_) | Set(..) | Check(..) | Pick(..) | Open(_)
        );
        if proves {
            // Words that were there before the press prove nothing. What a control is expected to be is how it has to be.
            let now = self.eye.latest();
            let came = self.sure.pressed.as_ref().is_none_or(|p| self.came_of(p, now.as_deref()));
            if came {
                self.sure.pressed = None
            }
            if came || matches!(a, Expect(..)) {
                self.sure.unproved = None
            }
        }
        let aimed = self.sure.aimed.take();
        if !acts {
            return;
        }
        self.sure.steps += 1;
        // These look for themselves whether it holds, and what was typed is looked for before the end.
        let looked = match a {
            Set(..) | Check(..) | Pick(..) => true,
            Type(text) => !text.ends_with('\n'),
            Open(_) => self.window != 0,
            _ => false,
        };
        if !looked {
            self.sure.unproved = Some(line.into())
        }
        self.sure.pressed = None;
        let (Press(t) | Double(t) | Right(t)) = a else { return };
        // What is only painted can be told by a picture, and the AI looks at that itself.
        if matches!(t, Target::At(..) | Target::Seen(..)) {
            return;
        }
        let Some(was) = self.before.clone().filter(|r| r.window == self.window) else { return };
        let Some(around) = aimed else { return };
        self.sure.pressed = Some(Pressed { line: line.into(), at: self.acted, window: was.window, around, was })
    }

    /// Is anything in its window, or in front of it, not as it was before the press?
    fn came_of(&self, p: &Pressed, r: Option<&Reading>) -> bool {
        let now = Around::of(p.window);
        self.window != p.window
            || !exists(p.window)
            || now.title != p.around.title
            || now.copied != p.around.copied
            || (now.front != p.around.front && ![0, p.window].contains(&now.front))
            || r.is_some_and(|r| r.popups != p.was.popups || says_more(&p.was, r))
    }

    /// Before the next step: did anything come of the last press? If not, what was planned after it is not done.
    pub(super) fn sure_of_last(&mut self, next: &Action) -> Result<(), String> {
        use Action::*;
        // These wait for something themselves, or touch nothing.
        if matches!(next, Pause(_) | Exactly(_) | Wait(..) | Gone(..) | Expect(..) | Show(_) | LetGo(_)) {
            return Ok(());
        }
        let Some(p) = self.sure.pressed.take() else { return Ok(()) };
        if !p.can_tell() {
            return Ok(());
        }
        // A pause between the two is time for it too.
        let end = self.patient.map_or(p.at + ANSWERS, |t| t.max(p.at + ANSWERS));
        let (mut from, program) = (p.at, pid(p.window));
        loop {
            self.follow();
            let heard = person::changes(program);
            let r = if self.window == p.window { self.eye.since(p.window, from) } else { None };
            if person::stopped() {
                return Ok(());
            }
            if self.came_of(&p, r.as_deref()) {
                self.sure.unproved.take_if(|line| *line == p.line);
                return Ok(());
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            person::await_change(program, heard, 60.min(left.as_millis() as u64));
            from = Instant::now()
        }
        Err(p.nothing_came())
    }

    /// Someone waits for what the last press was to bring. Says so once it is plain that nothing came of it.
    pub(super) fn waits_for_nothing(&mut self, r: &Reading) -> Option<String> {
        let p = self.sure.pressed.as_ref()?;
        // Until then it may only have flickered, so what counts is how the window stands at that moment.
        if p.at.elapsed() < DEAD {
            return None;
        }
        if !p.can_tell() || self.came_of(p, Some(r)) {
            self.sure.pressed = None;
            return None;
        }
        Some(p.nothing_came())
    }

    /// A new job: what was done before counts no more. Or there is no window to look at.
    pub(super) fn nothing_to_prove(&mut self) {
        self.sure = Sure::default()
    }
    /// The AI is told how its window is now. What is worth saying about the last press?
    pub(super) fn has_seen(&mut self, r: &Reading) -> String {
        (self.sure.steps, self.sure.unproved) = (0, None);
        match self.sure.pressed.take() {
            Some(p) if p.can_tell() && !self.came_of(&p, Some(r)) => {
                let line = p.line;
                format!("NOTHING CAME OF {line}. Do not take it as done and do not wait for it: see, or press something else.\n")
            }
            _ => String::new(),
        }
    }

    /// It says that it is done. None if something proved it, or else what it has to hear first.
    pub(super) fn unproved(&mut self) -> Option<String> {
        if self.direct || self.taught {
            return None;
        }
        let line = self.sure.unproved.take()?;
        // It was shown the window after just this already, and still means it.
        let (last, times) = &mut self.sure.shown;
        if *last == line || *times == SHOWN {
            return None;
        }
        (*last, *times) = (line.clone(), *times + 1);
        Some(format!(
            "NOT TOLD THEM YET: nobody has seen what came of {line}. Below is how it is now. If that is what they wanted, write done again; if not, go on.\n"
        ))
    }

    /// Before what cannot be taken back: the AI must have seen the window after everything it did in it, and the button
    /// must still be there under its name.
    pub(super) fn look_first(&mut self, name: &str) -> Result<(), String> {
        if self.sure.agreed || self.direct {
            return Ok(());
        }
        if self.sure.steps > 0 {
            return Err(format!(
                "{name:?} cannot be taken back, and you have not seen the window since you changed it. Check in the state that everything is right, then press it as the first line of your answer"
            ));
        }
        let r = self.eye.since(self.window, Instant::now()).ok_or("the window cannot be read")?;
        let there = r.partial || r.controls.iter().any(|c| !c.disabled && still_exactly(name, &c.name));
        there.then_some(()).ok_or(format!("{name:?} is not there any more. Look again"))
    }

    /// An id stands for what it was called when the AI was told of it. Lists put something else in the same place.
    pub(super) fn is_still(&self, id: usize, c: &Control) -> Result<(), String> {
        let now = self.eye.latest().filter(|r| r.window == c.window);
        let all = || now.iter().flat_map(|r| &r.controls);
        let Some(here) = all().find(|o| o.key == c.key) else { return Ok(()) };
        // With only a number changed it may have counted on, or the list moved and what was meant stands elsewhere.
        let moved = || here.name != c.name && all().any(|o| o.kind == c.kind && o.name == c.name);
        let same = if risk_of(&c.name).is_some() { still_exactly } else { still_called };
        if same(&c.name, &here.name) && !moved() {
            return Ok(());
        }
        Err(format!("{id} was {:?} and is now {:?}. Look again", c.name, here.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_or_a_time_in_a_name_is_still_the_same_thing() {
        assert!(still_called("Messages (3)", "Messages (4)") && still_called("0:07", "0:08"));
        assert!(still_called("Save", "Save as draft") && still_called("", ""));
        assert!(
            still_called("Speed Lab", "Speed Lab - Memory usage - 49.2 MB") && !still_called("Speed Lab", "Orders")
        );
        assert!(!still_called("Delete Asha", "Delete Juma") && !still_called("Reply", "Forward"));
        assert!(still_exactly("Pay 20", "Pay 20") && !still_exactly("Pay 20", "Pay 50"));
    }
}
