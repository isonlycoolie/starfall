//! Taking the hand for a burst of actions, and letting it go.
use super::worker::{until, Worker};
use crate::desktop::{exists, front, frozen, hwnd, open, pid, pops_from, Window};
use crate::hand::{person, Hand};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
use windows::Win32::UI::WindowsAndMessaging::*;

const BLOCKED: &str = "its window would not come to the front";
pub(super) const FROZEN: &str = "this program is frozen: Windows says it is not responding";

impl Worker {
    /// The hand, with this worker's window in front.
    pub(super) fn hand(&mut self) -> Result<&mut Hand, String> {
        if self.holding.is_none() {
            let hand = self.team.take_hand();
            let start = Instant::now();
            let free = person::wait_until_still(700);
            if start.elapsed() > Duration::from_millis(50) {
                self.report.polite += start.elapsed().as_secs_f64()
            }
            self.holding = Some(hand);
            if !free {
                self.release();
                return Err("stopped".into());
            }
            person::acting(true);
            self.bring_forward()?;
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
        if f == w || !exists(w) || (f != 0 && pid(f) == pid(w) && pops_from(f, w)) {
            return Ok(());
        }
        unsafe {
            if IsIconic(hwnd(w)).as_bool() {
                let _ = ShowWindowAsync(hwnd(w), SW_RESTORE);
            }
            // Windows lets a program change the front window only right after a key.
            if let Some(hand) = &mut self.holding {
        if frozen(w) {
            return Err(FROZEN.into());
        }
                hand.tap(&[VK_MENU])?
            }
            let _ = SetForegroundWindow(hwnd(w));
            if until(250, || front() == w) {
                return Ok(());
            }
            // Or when it shares the keyboard with the window that is there now.
            let (mine, theirs) = (GetCurrentThreadId(), GetWindowThreadProcessId(GetForegroundWindow(), None));
            let _ = AttachThreadInput(mine, theirs, true);
            let _ = BringWindowToTop(hwnd(w));
            let _ = SetForegroundWindow(hwnd(w));
            let _ = AttachThreadInput(mine, theirs, false);
            if frozen(f) {
                SwitchToThisWindow(hwnd(w), true); // what Alt+Tab does; it asks nothing of the frozen one
                return if until(800, || front() == w) { Ok(()) } else { Err(BLOCKED.into()) };
            }
        }
        if until(400, || front() == w) {
            Ok(())
        } else {
            Err(BLOCKED.into())
        }
    }
    pub(super) fn go_to(&mut self, w: Window) -> Result<(), String> {
        self.window = w;
        self.team.claim(w, self.id);
        if self.holding.is_some() {
            return self.bring_forward();
        }
        self.hand().map(drop)
    }
    /// Keeps up with the program: the window it opened for us is now ours.
    pub(super) fn follow(&mut self) {
        // A slow program's window may come long after it was asked for.
        if let Some(old) = &self.coming {
            let new = open().into_iter().find(|w| !old.contains(w) && !self.team.belongs_to_another(*w, self.id));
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
        // While the hand is ours the window in front is too, unless the person just went somewhere else.
        let f = front();
        let ours = self.holding.is_some() && (pid(f) == pid(self.window) || !person::active_within(1500));
        if f != 0 && ours {
            self.window = f;
            self.team.claim(f, self.id)
        }
        // Never fall back on a window of the person's: what is in it is theirs.
        if !exists(self.window) {
            self.window = if self.team.belongs_to(f, self.id) { f } else { 0 }
        }
    }
}
