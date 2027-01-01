//! Waiting for a program: until it settles, or until something in particular comes.
use super::worker::*;
use crate::feed::{alternatives, Control, Filling, Kind, Reading};
use crate::hand::person::{self, quiet};
use crate::machine::desktop::{pid, title};
use crate::machine::feed::{LATE, PATIENCE};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// A window that is never quiet, such as one with a clock or a film, counts as ready when nothing came or went for this
/// long.
const SAME: Duration = ms(120);

impl Worker {
    /// Until the program has been quiet for `calm` ms. None if the window cannot be read.
    fn until_quiet(&mut self, calm: u64, start: Instant) -> Option<()> {
        let mut shape = None;
        while quiet(pid(self.window)) < calm && start.elapsed() < ms(1200) {
            nap(4);
            if start.elapsed() < ms(60) {
                continue;
            }
            let r = self.eye.since(self.window, self.acted + LATE)?;
            let now = (r.window, r.shape());
            match shape {
                Some((was, since)) if was == now => {
                    if r.at.saturating_duration_since(since) >= SAME {
                        break;
                    }
                }
                _ => shape = Some((now, r.at)),
            }
            // The next look at it, without keeping the program busy with looks.
            nap((r.took.as_millis() as u64).clamp(8, 60));
            self.eye.since(self.window, Instant::now())?;
        }
        Some(())
    }

    /// The window once it has finished reacting to what we did. None if it cannot be read.
    pub(super) fn settled(&mut self) -> Option<Arc<Reading>> {
        let start = Instant::now();
        let mut last = self.before.as_ref().filter(|r| r.window == self.window).map(|r| r.controls.len());
        // A window never seen before may still be filling up.
        let calm = if last.is_some() { 40 } else { 100 };
        let (mut from, mut filling) = (self.acted + LATE, Filling::default());
        std::thread::sleep(from.saturating_duration_since(Instant::now()));
        loop {
            self.follow();
            self.until_quiet(calm, start)?;
            let r = self.eye.since(self.window, from)?;
            if self.acted.elapsed() < PATIENCE && self.before.as_ref().is_some_and(|b| b.says_the_same(&r)) {
                nap(40);
                from = Instant::now();
                continue;
            }
            let steady = r.still_true() || last.is_some_and(|n| n.abs_diff(r.controls.len()) <= 2);
            // A new window shows its frame first and its content a moment later.
            let new = !self.known.has_met(r.window);
            // A page that was as empty before is drawn as a picture, such as a game: nothing is on its way.
            let was_empty = self.before.as_ref().is_some_and(|b| b.window == r.window && b.arriving);
            let arriving = if new { filling.goes_on(&r) } else { r.arriving && !was_empty };
            let longest = match (arriving, new) {
                (true, true) => LIMIT, // it says itself when it has been enough
                (true, false) => ms(5000),
                _ => ms(1800),
            };
            if (steady && !arriving) || start.elapsed() > longest || self.began.elapsed() > LIMIT || person::stopped() {
                self.bare = new && r.is_bare();
                return Some(r);
            }
            last = Some(r.controls.len());
            nap(if arriving { 100 } else { 30 });
            from = Instant::now()
        }
    }

    /// Until something new contains the words. Nobody keeps the hand while waiting if someone else needs it.
    pub(super) fn wait(&mut self, words: &str, patient: Option<u64>) -> Result<(), String> {
        let typed = self.typed.last.clone();
        if !self.typed.sent && !typed.is_empty() && typed.contains(&words.trim().to_lowercase()) {
            return Ok(nap(120)); // it just typed that itself
        }
        let wanted = alternatives(words);
        // Our own words coming back (an address bar, a tab named after the address) are not an arrival.
        let echo = |x: &str| typed.len() > 2 && x.contains(&typed) && x.len() < typed.len() + 24;
        let before = self.before.clone();
        let was: HashMap<&[i32], &Control> =
            before.iter().flat_map(|r| &r.controls).map(|c| (c.key.as_slice(), c)).collect();
        let says = |c: &Control| {
            let (name, value) = (c.name.to_lowercase(), c.value.to_lowercase());
            let ours = c.kind == Kind::Field || echo(&name);
            let in_value = !matches!(c.kind, Kind::Link | Kind::Doc);
            !ours && wanted.iter().any(|w| name.contains(w) || (in_value && value.contains(w)))
        };
        // What has the keyboard may be what we just wrote. In a window that only now came, nobody wrote anything yet.
        let new = |c: &Control| {
            (!c.focused || was.is_empty())
                && was.get(c.key.as_slice()).is_none_or(|w| w.name != c.name || w.value != c.value)
        };
        let (mut start, mut from, mut size, mut moved) = (Instant::now(), self.acted, 0, Instant::now());
        let most = patient.map_or(12000, |p| p.min(14500));
        while start.elapsed() < ms(most) && self.began.elapsed() < LIMIT && !person::stopped() {
            // The time Windows' own question takes is theirs, not the program's.
            if self.let_them_answer()? {
                (start, from, moved) = (Instant::now(), self.acted, Instant::now())
            }
            self.follow();
            if let Some(why) = self.reach_high() {
                return Err(why);
            }
            if self.team.someone_needs_the_hand() && self.eye.latest().is_none_or(|r| r.popups == 0) {
                self.release()
            }
            if self.window == 0 {
                nap(40);
                continue;
            }
            let heard = person::changes(pid(self.window));
            let Some(r) = self.eye.since(self.window, from) else { break };
            // What was already there counts too, once the window has had time to change.
            let old_counts = start.elapsed() > if self.typed.sent { ms(3000) } else { ms(1000) };
            let titled = title(self.window).to_lowercase();
            let in_title = start.elapsed() > ms(300)
                && !echo(titled.split(" - ").next().unwrap_or(""))
                && wanted.iter().any(|w| titled.contains(w));
            let far_down = || old_counts && wanted.iter().any(|w| r.text().to_lowercase().contains(w));
            if in_title
                || r.controls.iter().any(|c| says(c) && (new(c) || (old_counts && !c.out_of_view)))
                || far_down()
            {
                return Ok(());
            }
            if r.controls.len() != size || r.arriving {
                (size, moved) = (r.controls.len(), Instant::now())
            }
            // Something else came and has settled: the words were a wrong guess. Asking again costs less than waiting.
            let stayed = r.controls.iter().filter(|c| was.contains_key(c.key.as_slice())).count();
            let patience = match (stayed * 3 > size * 2, self.typed.sent) {
                _ if was.is_empty() => ms(3000), // a program that is still starting
                (true, _) => ms(7000),
                (false, true) => ms(1200),
                (false, false) => ms(600),
            };
            if patient.is_none() && moved.elapsed() > patience {
                break;
            }
            // Looked at again the moment the program says something changed, but never without a breath between.
            nap((r.took.as_millis() as u64 / 2).clamp(4, 40));
            person::await_change(pid(self.window), heard, 40);
            from = Instant::now()
        }
        Err(format!("{words:?} did not appear"))
    }
}
