//! Waiting until something is no longer there: a spinner, "Saving…", the bar of an installation.
use super::worker::*;
use crate::feed::{alternatives, Control, Kind};
use crate::hand::person;
use crate::machine::desktop::title;
use std::time::{Duration, Instant};

/// Gone counts once it stayed away this long: spinners come back between two parts of the same work.
const STAYS: Duration = Duration::from_millis(300);
/// What was never seen may only be late.
const LATE: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Leaving {
    seen: bool,
    away: Option<Instant>,
}

impl Leaving {
    /// Is it over? None if this look could not tell whether it is there.
    fn over(&mut self, here: Option<bool>, now: Instant) -> bool {
        match here {
            Some(false) => {
                let away = *self.away.get_or_insert(now);
                now.duration_since(away) >= if self.seen { STAYS } else { LATE }
            }
            there => {
                self.seen |= there == Some(true);
                self.away = None;
                false
            }
        }
    }
}

/// "Saving..." and "Saving…" are the same words.
fn plain(words: &str) -> &str {
    words.trim_end_matches(['.', '…', ' '])
}

fn says(name: &str, value: &str, kind: Kind, wanted: &[String]) -> bool {
    let holds = |s: &str| !s.is_empty() && wanted.iter().any(|w| s.to_lowercase().contains(plain(w)));
    // Many bars and spinners have no name at all.
    holds(name) || holds(value) || (kind == Kind::Progress && wanted.iter().any(|w| w == "progress"))
}

impl Worker {
    pub(super) fn wait_gone(&mut self, words: &str, patient: Option<u64>) -> Result<(), String> {
        let wanted = alternatives(words);
        let there = |c: &Control| {
            let written = matches!(c.kind, Kind::Field | Kind::Doc);
            !c.out_of_view && !written && says(&c.name, &c.value, c.kind, &wanted)
        };
        let (start, mut from, mut leaving) = (Instant::now(), self.acted, Leaving::default());
        let most = Duration::from_millis(patient.map_or(12000, |p| p.min(14500)));
        while start.elapsed() < most && self.began.elapsed() < LIMIT && !person::stopped() {
            self.let_them_answer()?;
            self.follow();
            if let Some(why) = self.reach_high() {
                return Err(why);
            }
            if self.team.someone_needs_the_hand() && self.eye.latest().is_none_or(|r| r.popups == 0) {
                self.release()
            }
            // Its window closed, and everything in it went with it.
            let closed = self.window == 0 && self.coming.is_none();
            leaving.seen |= closed;
            let read = if self.window == 0 { None } else { self.eye.since(self.window, from) };
            let here = read.and_then(|r| {
                let here = says(&title(self.window), "", Kind::Text, &wanted) || r.controls.iter().any(there);
                // A page drawn as a picture always looks as if it were still to come.
                let coming = r.arriving && start.elapsed() < Duration::from_secs(5);
                (here || !(r.partial || coming)).then_some(here)
            });
            if leaving.over(here.or(closed.then_some(false)), Instant::now()) {
                return Ok(());
            }
            from = Instant::now();
            nap(60)
        }
        Err(format!("{words:?} is still there. If it only takes long, wait gone again"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_over_when_it_was_there_and_stays_away() {
        let (start, mut l) = (Instant::now(), Leaving::default());
        let at = |ms| start + Duration::from_millis(ms);
        assert!(!l.over(Some(true), at(0)));
        assert!(!l.over(Some(false), at(100)));
        assert!(!l.over(Some(true), at(200)), "it came back");
        assert!(!l.over(Some(false), at(300)));
        assert!(!l.over(None, at(550)), "a look that failed proves nothing");
        assert!(!l.over(Some(false), at(600)));
        assert!(l.over(Some(false), at(900)));
    }

    #[test]
    fn what_was_never_seen_may_still_come() {
        let (start, mut l) = (Instant::now(), Leaving::default());
        assert!(!l.over(Some(false), start));
        assert!(!l.over(Some(false), start + Duration::from_millis(1900)));
        assert!(l.over(Some(false), start + LATE));
    }

    #[test]
    fn dots_do_not_matter_and_a_bar_needs_no_name() {
        let words = |s: &str| alternatives(s);
        assert!(says("Saving…", "", Kind::Text, &words("saving...")));
        assert!(says("", "40", Kind::Progress, &words("progress")));
        assert!(!says("Saved", "", Kind::Text, &words("Saving…|Loading")));
    }
}
