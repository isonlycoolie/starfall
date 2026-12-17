//! One long conversation by voice: the microphone stays open, and every sentence goes where it belongs.
use super::hearing::Hearing;
use super::home::{on_window, Home};
use crate::hand::person;
use crate::voice::{Heard, Voice};
use slint::{Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::time::Duration;

/// So many levels make one movement: about 100 ms. Something that gets a new goal with every picture never gets there.
const LEVELS: u8 = 3;

#[derive(Default)]
pub struct Listening {
    voice: RefCell<Option<Voice>>,
    pub hearing: Hearing,
    /// The loudest since the last time it was shown, and how often it was heard since.
    loudest: Cell<(f32, u8)>,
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
        self.note("Getting ready to listen");
        *self.listening.voice.borrow_mut() = Some(Voice::start(|heard| on_window(move |h| h.heard(heard))))
    }
    pub fn is_listening(&self) -> bool {
        self.listening.voice.borrow().is_some()
    }
    pub fn stop_listening(&self) {
        *self.listening.voice.borrow_mut() = None;
        self.engine.ahead(String::new());
        person::speaks(false);
        self.show_listening(false);
        self.note("");
        self.listening.hearing.show("")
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
                let (loudest, times) = self.listening.loudest.get();
                let (loudest, times) = (loudest.max(l), times + 1);
                self.listening.loudest.set((loudest, times));
                if times >= LEVELS {
                    self.listening.loudest.take();
                    self.app.set_voice(loudest);
                    self.companion.set_voice(loudest)
                }
            }
            Heard::Speaking(on) => person::speaks(on),
            Heard::Saying(words) => {
                self.listening.hearing.show(&words);
                if self.settings.borrow().ahead && !self.busy() {
                    self.engine.ahead(words)
                }
            }
            Heard::Said(words) => {
                self.listening.hearing.finish(&words);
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
