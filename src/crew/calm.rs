//! A pause is "at most so long". Before a look it ends as soon as the window has reacted and is calm again: the window is
//! watched on while the AI thinks, and if more came in the time it asked for, its answer is not used and it is told
//! again. So nothing is missed that the whole pause would have shown. How long calm has to last is learned from each
//! program while it is used, and forgotten when starfall ends. A line that proves itself, such as a press on something
//! that was not there before, needs no calm at all. Before anything else a pause is as long as it says.
use super::{action::Action, action::Target, aim::pick, worker::*};
use crate::feed::{Control, Kind, Reading};
use crate::hand::{held, person};
use crate::machine::desktop::{pid, program_of};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The longest one pause may be, in ms, and the shortest that is worth cutting.
const MOST: u64 = 3000;
const WORTH: u64 = 120;
/// Nothing is calm before it was still for so long.
const LEAST: u64 = 150;
/// The same for a program that is not known yet.
const UNKNOWN: u64 = 250;
/// It is known after so many pauses, and so many of them are remembered.
const ENOUGH: usize = 3;
const KEPT: usize = 10;

/// A pause the AI asked for, not yet spent: what comes next decides how much of it is needed.
pub(super) struct Spare {
    from: Instant,
    pub until: Instant,
    asked: u64,
}

/// A pause that was cut before a look: the window as it was, until when something could still come, and what the AI
/// had asked to see.
pub(super) struct Cut {
    told: Arc<Reading>,
    calm_from: Instant,
    until: Instant,
    asked: u64,
    pub wanted: Action,
}

/// The longest stillness in each of the last pauses after which something still came.
#[derive(Default)]
struct Rhythm {
    gaps: VecDeque<u64>,
    /// So many more pauses are as long as they say, as something came late.
    whole: usize,
}

impl Rhythm {
    fn learn(&mut self, gap: u64) {
        self.whole = self.whole.saturating_sub(1);
        self.gaps.push_back(gap);
        if self.gaps.len() > KEPT {
            self.gaps.pop_front();
        }
    }
    /// An answer was given too early, which costs a turn. That may happen once in so many pauses, not more.
    fn was_late(&mut self, gap: u64) {
        self.learn(gap);
        self.whole = KEPT
    }
    /// How long it has to be still before nothing more is to be expected.
    fn needs(&self, asked: u64) -> u64 {
        if self.whole > 0 {
            return asked;
        }
        let longest = self.gaps.iter().max().map_or(0, |gap| gap * 5 / 4 + 100);
        let least = if self.gaps.len() < ENOUGH { UNKNOWN } else { LEAST };
        longest.max(least).min(asked)
    }
}

static RHYTHMS: Mutex<Option<HashMap<String, Rhythm>>> = Mutex::new(None);

fn rhythm<T>(program: &str, with: impl FnOnce(&mut Rhythm) -> T) -> T {
    let mut all = RHYTHMS.lock().unwrap_or_else(|e| e.into_inner());
    with(all.get_or_insert_default().entry(program.into()).or_default())
}

/// A bar or a spinner that was not there before: it says itself that more is coming.
fn is_busy(r: &Reading, before: Option<&Reading>) -> bool {
    let was = |c: &Control| before.is_some_and(|b| b.controls.iter().any(|o| o.key == c.key));
    r.arriving || r.controls.iter().any(|c| c.kind == Kind::Progress && !c.out_of_view && !was(c))
}

/// Something one can type into, with the keyboard in it.
fn takes_keys(c: &&Control) -> bool {
    c.focused && matches!(c.kind, Kind::Field | Kind::Combo)
}

impl Worker {
    /// Nothing is waited for yet. Keys that are held and games go on meanwhile, so there a pause is what it says.
    pub(super) fn pause(&mut self, asked: u64) {
        let asked = asked.min(MOST);
        if asked < WORTH || self.window == 0 || !held::now().is_empty() || !super::fast::now().is_empty() {
            return self.exactly(asked);
        }
        self.rest(); // the one before it
        let from = Instant::now();
        self.spare = Some(Spare { from, until: from + Duration::from_millis(asked), asked })
    }
    pub(super) fn exactly(&mut self, ms: u64) {
        self.rest();
        until(ms.min(MOST), person::stopped);
    }
    /// The whole pause.
    pub(super) fn rest(&mut self) {
        if let Some(spare) = self.spare.take() {
            let left = spare.until.saturating_duration_since(Instant::now());
            until(left.as_millis() as u64, person::stopped);
        }
    }

    /// Before the next line: does it prove itself, or does it need the whole pause?
    pub(super) fn rest_before(&mut self, a: &Action) {
        let Some(spare) = &self.spare else { return };
        let (from, end) = (spare.from, spare.until);
        let before = self.before.clone().filter(|r| r.window == self.window);
        // Of a way through menus, the first is the one to find.
        let first = |n: &str| n.split(" > ").next().unwrap_or(n).to_string();
        let is_new = match (a, &before) {
            (_, None) => false,
            (
                Action::Press(Target::Name(n))
                | Action::Double(Target::Name(n))
                | Action::Right(Target::Name(n))
                | Action::Hover(Target::Name(n))
                | Action::Set(Target::Name(n), _)
                | Action::Check(Target::Name(n), _)
                | Action::Pick(Target::Name(n), _),
                Some(r),
            ) => pick(&r.controls, &first(n)).is_none(),
            (Action::Expect(t, value), Some(r)) => !self.is_so(t, value.as_deref(), r),
            (Action::Type(_), Some(r)) => self.field_came(r, end),
            _ => false,
        };
        if !is_new {
            return self.rest();
        }
        if !matches!(a, Action::Type(_)) {
            // It is looked for at once, and for as long as it would have been.
            self.patient = Some(end)
        } else {
            self.note(format!("a place to type came after {} ms", from.elapsed().as_millis()))
        }
        self.spare = None
    }
    /// The keyboard goes into a field it was not in before. That is what a pause before typing waits for.
    fn field_came(&mut self, before: &Reading, end: Instant) -> bool {
        let old = before.controls.iter().find(takes_keys).map(|c| c.key.clone());
        while Instant::now() < end && !person::stopped() {
            self.follow();
            let heard = person::changes(pid(self.window));
            let Some(r) = self.eye.since(self.window, Instant::now()) else { return false };
            if r.controls.iter().find(takes_keys).is_some_and(|c| Some(&c.key) != old.as_ref()) {
                return true;
            }
            nap((r.took.as_millis() as u64 / 2).clamp(5, 60));
            person::await_change(pid(self.window), heard, 100);
        }
        false
    }

    /// Before the AI is told: only as much of the pause as the window needs, if what it asks for can be told again.
    pub(super) fn rest_to_look(&mut self, end: Option<&Action>) {
        let wanted = match end {
            None | Some(Action::Look) => Action::Look,
            Some(Action::Find(words)) => Action::Find(words.clone()),
            // What is only painted does not say when it comes.
            Some(Action::See(part)) if self.eye.latest().is_some_and(|r| r.window == self.window && !r.is_bare()) => {
                Action::See(part.clone())
            }
            _ => return self.rest(),
        };
        let Some(spare) = self.spare.take() else { return };
        let before = self.before.clone();
        let (mut last, mut changed, mut gap): (Option<Arc<Reading>>, Option<Instant>, u64) = (None, None, 0);
        let mut needs = spare.asked;
        let cut = loop {
            if Instant::now() >= spare.until || person::stopped() || person::is_speaking() {
                break false;
            }
            self.follow();
            if self.window == 0 {
                nap(15);
                continue;
            }
            let program = pid(self.window);
            let heard = person::changes(program);
            let fresh = self.eye.latest().filter(|r| r.window == self.window && r.still_true());
            let Some(r) = fresh.or_else(|| self.eye.since(self.window, Instant::now())) else { break false };
            let differs = |old: &Arc<Reading>| !old.says_the_same(&r);
            if last.as_ref().or(before.as_ref()).is_none_or(differs) {
                gap = gap.max(changed.map_or(0, |c| r.since.duration_since(c).as_millis() as u64));
                changed = Some(r.since);
                needs = rhythm(&program_of(self.window), |x| x.needs(spare.asked))
            }
            let took = r.took;
            let busy = is_busy(&r, before.as_deref());
            last = Some(r);
            let calm = changed.map_or(0, |c| c.elapsed().as_millis() as u64);
            if changed.is_some() && !busy && calm >= needs {
                break true;
            }
            let left = spare.until.saturating_duration_since(Instant::now()).as_millis() as u64;
            let wait = if changed.is_some() && !busy { needs - calm } else { left };
            // Reading costs the program time too.
            nap((took.as_millis() as u64 / 2).clamp(5, 60).min(left));
            person::await_change(program, heard, wait.min(left).min(100));
        };
        let (Some(told), Some(calm_from)) = (last, changed) else { return };
        rhythm(&program_of(told.window), |x| x.learn(gap));
        let (took, asked) = (spare.from.elapsed().as_millis() as u64, spare.asked);
        self.note(format!("paused {} of {asked} ms, needed {needs} ms of calm, longest gap {gap} ms", took.min(asked)));
        if cut {
            self.eye.mark(spare.until);
            self.cut = Some(Cut { told, calm_from, until: spare.until, asked, wanted })
        }
    }

    /// The AI begins to answer. Did something come in the rest of the pause? Then it answers from what is no longer so:
    /// gives back what it had asked to see.
    pub(super) fn came_late(&mut self) -> Option<Action> {
        let cut = self.cut.take()?;
        until(cut.until.saturating_duration_since(Instant::now()).as_millis() as u64, person::stopped);
        until(1000, || self.eye.marked().is_some() || person::stopped());
        self.follow();
        let then = self.eye.marked().filter(|r| r.window == cut.told.window);
        let gap = match then {
            _ if person::stopped() => return None,
            Some(r) if self.window == r.window && cut.told.says_the_same(&r) => {
                if !matches!(&cut.wanted, Action::See(part) if self.looks_different(part)) {
                    return None;
                }
                cut.asked // when it was painted is not known
            }
            Some(r) => r.since.saturating_duration_since(cut.calm_from).as_millis() as u64,
            None => cut.asked,
        };
        rhythm(&program_of(cut.told.window), |x| x.was_late(gap));
        self.note(format!("more came {gap} ms after it was calm, so it is told again"));
        Some(cut.wanted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_nobody_knows_gets_time() {
        let mut r = Rhythm::default();
        assert_eq!((r.needs(1500), r.needs(200)), (UNKNOWN, 200));
        (0..ENOUGH).for_each(|_| r.learn(0));
        assert_eq!((r.needs(1500), r.needs(120)), (LEAST, 120));
    }
    #[test]
    fn what_came_late_is_waited_for_from_then_on() {
        let mut r = Rhythm::default();
        (0..5).for_each(|_| r.learn(20));
        r.learn(600);
        assert_eq!((r.needs(3000), r.needs(700)), (850, 700));
        // And is forgotten when it does not come again.
        (0..KEPT).for_each(|_| r.learn(0));
        assert_eq!(r.needs(3000), LEAST);
    }
    #[test]
    fn a_turn_is_lost_once_and_not_again_soon() {
        let mut r = Rhythm::default();
        r.was_late(300);
        for _ in 0..KEPT {
            assert_eq!(r.needs(1500), 1500);
            r.learn(0)
        }
        assert_eq!(r.needs(1500), LEAST);
    }
}
