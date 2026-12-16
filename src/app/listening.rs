//! One long conversation by voice: the microphone stays open, and every sentence goes where it belongs.
use super::home::{on_window, Home};
use crate::hand::person;
use crate::voice::{fetch, ready, Heard, Voice, MEGABYTES};
use slint::{Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::time::Duration;

#[derive(Default)]
pub struct Listening {
    voice: RefCell<Option<Voice>>,
    fetching: Cell<bool>,
    tuck: Timer,
}

/// Said on its own this means now, without asking any AI.
fn means_stop(words: &str) -> bool {
    let plain: String = words.to_lowercase().chars().filter(|c| c.is_alphabetic() || *c == ' ').collect();
    let mut words = plain.split_whitespace().peekable();
    words.peek().is_some() && words.all(|w| w == "stop")
}

impl Home {
    /// The microphone button: on until it is pressed again.
    pub fn listen(&self) {
        if self.is_listening() {
            return self.stop_listening();
        }
        if !ready() {
            return self.fetch_voice();
        }
        self.note("Getting ready to listen");
        *self.listening.voice.borrow_mut() = Some(Voice::start(|heard| on_window(move |h| h.heard(heard))))
    }
    pub fn is_listening(&self) -> bool {
        self.listening.voice.borrow().is_some()
    }
    pub fn stop_listening(&self) {
        *self.listening.voice.borrow_mut() = None;
        person::speaks(false);
        self.show_listening(false);
        self.note("");
        self.hearing("")
    }
    fn show_listening(&self, on: bool) {
        self.app.set_listening(on);
        self.companion.set_listening(on);
        self.app.set_voice(0.0);
        self.companion.set_voice(0.0);
        self.refresh_mood()
    }
    /// Something about the voice itself, where one would write.
    fn note(&self, words: &str) {
        self.app.set_voice_note(words.into())
    }
    fn hearing(&self, words: &str) {
        self.app.set_hearing(words.into());
        self.companion.set_hearing(words.into())
    }

    fn heard(&self, heard: Heard) {
        // The last words of a microphone that is already closed.
        if !self.is_listening() {
            return;
        }
        match heard {
            Heard::Ready => {
                self.note("");
                self.show_listening(true)
            }
            Heard::Level(l) => {
                self.app.set_voice(l);
                self.companion.set_voice(l)
            }
            Heard::Speaking(on) => person::speaks(on),
            Heard::Saying(words) => self.hearing(&words),
            Heard::Said(words) => {
                self.hearing("");
                if means_stop(&words) {
                    self.stop()
                } else {
                    self.send(&words)
                }
            }
            Heard::Failed(e) => {
                self.stop_listening();
                self.note(&format!("It cannot listen: {e}"))
            }
        }
    }

    /// While one speaks on, an answer makes room again once there was time to read it.
    pub fn tuck_away(&self, words: usize) {
        let time = Duration::from_millis(3500 + 45 * words as u64);
        self.listening.tuck.start(TimerMode::SingleShot, time, || {
            on_window(|h| {
                if h.is_listening() && !h.busy() && !h.companion.get_asks() && !h.companion.get_writing() {
                    h.show_companion()
                }
            })
        })
    }

    fn fetch_voice(&self) {
        if self.listening.fetching.replace(true) {
            return;
        }
        self.note("Getting the voice, once");
        std::thread::spawn(|| {
            let tell = |megabytes| {
                on_window(move |h| h.note(&format!("Getting the voice, once: {megabytes} of {MEGABYTES} MB")))
            };
            let done = fetch(&tell);
            on_window(move |h| {
                h.listening.fetching.set(false);
                match done {
                    Ok(()) => h.listen(),
                    Err(e) => h.note(&format!("The voice did not arrive: {e}")),
                }
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::means_stop;

    #[test]
    fn only_a_bare_stop_stops() {
        assert!(means_stop("Stop.") && means_stop("Stop, stop!"));
        assert!(!means_stop("Stop the music.") && !means_stop("") && !means_stop("Don't stop"));
    }
}
