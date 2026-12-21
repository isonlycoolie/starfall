//! Taking the hand for a burst of actions, and letting it go.
use super::team::Event;
use super::worker::Worker;
use crate::hand::{person, Hand};
use crate::machine::desktop::{bring_forward, exists, front, frozen, open, pid, pops_from, Window, FROZEN};
use std::time::{Duration, Instant};

const BLOCKED: &str = "its window would not come to the front";

impl Worker {
    /// The hand, with this worker's window in front.
    pub(super) fn hand(&mut self) -> Result<&mut Hand, String> {
        if self.holding.is_none() {
            let hand = self.team.take_hand();
            let start = Instant::now();
            // An empty line is starfall speaking for itself, not an action of the AI's.
            let (tell, worker) = (&self.team.tell, self.id);
            let free = person::wait_until_still(700, || {
                tell(Event::Step { worker, line: String::new(), words: "Waiting for you to finish".into() })
            });
            if start.elapsed() > Duration::from_millis(50) {
                self.report.polite += start.elapsed().as_secs_f64()
            }
            self.holding = Some(hand);
            if !free {
                self.release();
                return Err("stopped".into());
            }
            person::acting(true);
            if let Err(e) = self.bring_forward() {
                self.release(); // what is in front is not ours
                return Err(e);
            }
        }
        Ok(self.holding.as_mut().unwrap())
    }
    pub(super) fn release(&mut self) {
        if let Some(hand) = self.holding.take() {
            person::acting(false);
            self.team.give_back(hand)
        }
    }
    pub(super) fn bring_forward(&mut self) -> Result<(), String> {
        let (w, f) = (self.window, front());
        if w != 0 && !exists(w) {
            return Err("its window is gone".into());
        }
        if let Some(out) = super::kept::window_listed(w) {
            return Err(super::kept::refusal(&out));
        }
        if f == w || w == 0 || (f != 0 && pid(f) == pid(w) && pops_from(f, w)) {
            return Ok(());
        }
        if frozen(w) {
            return Err(FROZEN.into());
        }
        let mut holding = self.holding.as_mut();
        let there = bring_forward(w, f, &mut |keys| holding.as_mut().map_or(Ok(()), |hand| hand.tap(keys)))?;
        there.then_some(()).ok_or(BLOCKED.into())
    }
    pub(super) fn go_to(&mut self, w: Window) -> Result<(), String> {
        self.window = w;
        self.team.claim(w, self.id);
        if self.holding.is_some() {
            return self.bring_forward();
        }
        self.hand().map(drop)
    }
    /// Did our actions bring this window about? One the person already had open never counts: going there has to be
    /// asked for by name.
    pub(super) fn came_from_us(&self, w: Window) -> bool {
        let theirs = self.team.theirs.lock().unwrap().contains(&w) || self.team.belongs_to_another(w, self.id);
        !theirs && (pid(w) == pid(self.window) || !person::active_within(1500))
    }
    /// Keeps up with the program: the window it opened for us is now ours.
    pub(super) fn follow(&mut self) {
        // A slow program's window may come long after it was asked for.
        if let Some(old) = &self.coming {
            let new = open().into_iter().find(|w| !old.contains(w) && self.came_from_us(*w));
            if let Some(w) = new {
                self.coming = None;
                self.window = w;
                self.team.claim(w, self.id);
                if self.holding.is_some() {
                    let _ = self.bring_forward();
                }
                return;
            }
        }
        let f = front();
        if f != 0 && self.holding.is_some() && (self.team.belongs_to(f, self.id) || self.came_from_us(f)) {
            self.window = f;
            self.team.claim(f, self.id)
        }
        // Never fall back on a window of the person's: what is in it is theirs.
        if !exists(self.window) {
            self.window = if self.team.belongs_to(f, self.id) { f } else { 0 }
        }
    }
}
