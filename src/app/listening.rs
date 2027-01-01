//! One long conversation by voice: the microphone stays open, and every sentence goes where it belongs.
use super::hearing::Hearing;
use super::helping::labels;
use super::home::{on_window, Home};
use super::Page;
use crate::brain::Trouble;
use crate::hand::person;
use crate::machine::{mic, permissions};
use crate::voice::{self, Heard, State, Voice};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::time::Duration;

/// So many levels make one movement: about 100 ms. Something that gets a new goal with every picture never gets there.
const LEVELS: u8 = 3;
/// While the settings are open, so that they are right again as soon as something was put right.
const CHECK: Duration = Duration::from_secs(2);

/// How often to look whether the microphone was allowed, and how many times.
const ALLOWED: Duration = Duration::from_secs(1);
const TIMES: u32 = 180;

/// How long the last words of a sentence can still be read.
const HEARD: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Listening {
    voice: RefCell<Option<Voice>>,
    pub hearing: Hearing,
    /// The loudest since the last time it was shown, and how often it was heard since.
    loudest: Cell<(f32, u8)>,
    tuck: Timer,
    back: Timer,
    checks: Timer,
    allowed: Timer,
    asked: Cell<u32>,
    /// What keeps the voice from beginning, if anything does.
    wrong: RefCell<Option<Trouble>>,
}

/// Shown instead of doing what they may not have said.
const UNHEARD: &str = "Say that again";
const UNHEARD_FOR: Duration = Duration::from_millis(2500);

/// What people say between two things, and to each other. On its own it asks for nothing.
const BETWEEN: [&str; 20] = [
    "ok", "okay", "yeah", "yep", "yes", "um", "uh", "hmm", "mm", "mhm", "well", "so", "and", "then", "but", "like",
    "right", "alright", "oh", "ah",
];
fn means_nothing(words: &str) -> bool {
    let low = words.to_lowercase();
    low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).all(|w| BETWEEN.contains(&w))
}

/// Said on its own this means now, without asking any AI.
fn means_stop(words: &str) -> bool {
    let plain: String = words.to_lowercase().chars().filter(|c| c.is_alphabetic() || *c == ' ').collect();
    let mut words = plain.split_whitespace().peekable();
    words.peek().is_some() && words.all(|w| w == "stop")
}

impl Home {
    pub fn connect_listening(&self) {
        self.app.on_voice_help(|i| {
            on_window(move |h| {
                let wrong = h.listening.wrong.borrow().clone();
                if let Some((t, fix)) = wrong.as_ref().and_then(|t| Some((t, t.fixes().get(i as usize)?))) {
                    h.help(*fix, t)
                }
            })
        });
        self.listening.checks.start(TimerMode::Repeated, CHECK, || on_window(|h| h.check_voice()))
    }
    /// Can the voice begin? Nobody is listened to for this.
    pub fn check_voice(&self) {
        if self.app.get_page() != Page::Settings {
            return;
        }
        let loaded = self.is_listening() || voice::is_ready();
        std::thread::spawn(move || {
            let found = voice::check(loaded);
            on_window(move |h| h.show_voice(found))
        });
    }
    fn show_voice(&self, found: Result<String, Trouble>) {
        let says = match &found {
            Ok(name) => format!("Ready, through {name}"),
            Err(t) => t.sentence(),
        };
        self.app.set_voice_says(says.into());
        let wrong = found.err();
        if *self.listening.wrong.borrow() != wrong {
            self.app.set_voice_fixes(wrong.as_ref().map(|t| labels(t, t.fixes())).unwrap_or_default());
            *self.listening.wrong.borrow_mut() = wrong
        }
    }

    /// Opens the place where the person allows it. Someone who wanted to speak need not press anything again.
    pub fn ask_for_microphone(&self) {
        permissions::show_microphone();
        if self.app.get_page() == Page::Settings {
            return;
        }
        self.note("Waiting until you allow the microphone");
        self.listening.asked.set(0);
        self.listening.allowed.start(TimerMode::Repeated, ALLOWED, || on_window(|h| h.is_allowed_now()))
    }
    fn is_allowed_now(&self) {
        let asked = &self.listening.asked;
        asked.set(asked.get() + 1);
        if !self.listening.allowed.running() {
            return;
        }
        if mic::available().is_ok() {
            self.listen()
        } else if asked.get() > TIMES {
            self.listening.allowed.stop();
            self.note("")
        }
    }
    /// The microphone button: on until it is pressed again.
    pub fn listen(&self) {
        if self.is_listening() {
            return self.stop_listening();
        }
        self.listening.allowed.stop();
        self.close_notice();
        self.note(&State::Loading(0).words());
        *self.listening.voice.borrow_mut() = Some(Voice::start(|heard| on_window(move |h| h.heard(heard))))
    }
    pub fn is_listening(&self) -> bool {
        self.listening.voice.borrow().is_some()
    }
    pub fn stop_listening(&self) {
        *self.listening.voice.borrow_mut() = None;
        self.engine.ahead(String::new());
        person::speaks(false);
        self.note("");
        self.show_listening(false);
        self.listening.hearing.show("")
    }
    /// Words of theirs stand under the bubble right now.
    pub fn is_hearing(&self) -> bool {
        self.is_listening() && self.bubble.get_yours() && self.app.get_hearing().row_count() > 0
    }
    fn show_listening(&self, on: bool) {
        self.app.set_listening(on);
        self.bubble.set_listening(on);
        self.app.set_voice(0.0);
        self.bubble.set_voice(0.0);
        self.refresh_bubble()
    }
    /// What the voice is doing, where one would write.
    fn note(&self, words: &str) {
        self.app.set_voice_note(words.into());
        self.refresh_bubble()
    }

    fn heard(&self, heard: Heard) {
        // The last words of a microphone that is already closed.
        if !self.is_listening() {
            return;
        }
        match heard {
            Heard::Open => {
                self.show_listening(true);
                self.listen_aside()
            }
            Heard::State(state) => self.note(&state.words()),
            Heard::Level(l) => {
                let (loudest, times) = self.listening.loudest.get();
                let (loudest, times) = (loudest.max(l), times + 1);
                self.listening.loudest.set((loudest, times));
                if times >= LEVELS {
                    self.listening.loudest.take();
                    self.app.set_voice(loudest);
                    self.bubble.set_voice(loudest)
                }
            }
            Heard::Speaking(on) => person::speaks(on),
            Heard::Saying(words) => {
                self.listening.hearing.show(&words.text());
                if !words.is_empty() {
                    self.make_room();
                    self.tell_heard()
                }
                if self.settings.borrow().ahead && !self.busy() {
                    self.engine.ahead(words.beginning())
                }
            }
            Heard::Said(words) => {
                let (text, mut time) = (words.text(), HEARD);
                self.listening.hearing.finish(&text);
                if means_stop(&text) {
                    self.stop()
                } else if !words.is_heard() {
                    self.engine.ahead(String::new());
                    self.tell_hearing(UNHEARD);
                    time = UNHEARD_FOR
                } else if means_nothing(&text) && !self.waits_for_answer() {
                    self.engine.ahead(String::new())
                } else {
                    self.send(&words.marked())
                }
                // What it was at stands there again, once theirs could be read.
                self.listening.back.start(TimerMode::SingleShot, time, || {
                    on_window(|h| {
                        if (h.busy() || h.is_listening()) && h.bubble.get_yours() {
                            h.show_bubble()
                        }
                    })
                })
            }
            Heard::Failed(e) => {
                self.stop_listening();
                self.notice(e)
            }
        }
    }

    /// The window makes room as soon as they can speak: the bubble listens.
    fn listen_aside(&self) {
        if self.window_open() && self.app.get_page() == Page::Home && !self.is_unconnected() {
            let _ = self.app.hide();
            self.show_bubble()
        } else if self.pod.there.get() && !self.bubble.get_box() {
            self.show_bubble()
        }
    }
    /// They speak: an answer they have read makes room, and only that it listens stands there. A question stays, as it
    /// is what they answer.
    fn make_room(&self) {
        let b = &self.bubble;
        if b.get_box() && !self.is_writing() && self.asks.borrow().is_none() {
            b.set_box(false)
        }
    }
    /// Did starfall ask them something? Then "okay" says a lot.
    fn waits_for_answer(&self) -> bool {
        let last = self.said.iter().filter(|m| !m.mine).last();
        self.asks.borrow().is_some() || last.is_some_and(|m| m.text.trim_end().ends_with('?'))
    }
    /// They have begun to write in the small box.
    pub fn is_writing(&self) -> bool {
        self.bubble.get_box() && !self.bubble.get_words().is_empty()
    }

    /// While one speaks on, an answer makes room again once there was time to read it.
    pub fn tuck_away(&self, words: usize) {
        let time = Duration::from_millis(3500 + 45 * words as u64);
        self.listening.tuck.start(TimerMode::SingleShot, time, || {
            on_window(|h| {
                if h.is_listening() && !h.busy() && h.asks.borrow().is_none() && h.pod.there.get() && !h.is_writing() {
                    h.bubble.set_box(false);
                    h.show_bubble()
                }
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{means_nothing, means_stop};

    #[test]
    fn talk_between_two_things_is_no_job() {
        assert!(means_nothing("Yeah, Okay.") && means_nothing("Okay, and then"));
        assert!(!means_nothing("No") && !means_nothing("Okay, close it") && !means_nothing("Go on"));
    }

    #[test]
    fn only_a_bare_stop_stops() {
        assert!(means_stop("Stop.") && means_stop("Stop, stop!"));
        assert!(!means_stop("Stop the music.") && !means_stop("") && !means_stop("Don't stop"));
    }
}
