//! What the voice is doing, for the person to read: "Listening" only while every word is really heard.
use super::{PIECE, RATE};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    /// The model is being read in, for so many seconds already.
    Loading(u64),
    Listening,
    /// Someone speaks, and the first words are being worked out.
    Hearing,
    /// They spoke, but it was not understood.
    Unclear,
    Muted,
    /// Not a sound since it was opened, from the microphone with this name.
    Nothing(Option<String>),
}

/// Loading takes longer than this only where memory is short or the disk is slow.
const LONG: u64 = 20;

impl State {
    /// Short, since it also stands in the small window.
    pub fn words(&self) -> String {
        match self {
            State::Loading(0..=2) => "Loading the voice".into(),
            State::Loading(s @ 3..=LONG) => format!("Loading the voice, {s} s"),
            State::Loading(s) => format!("Still loading, {s} s. Close other programs"),
            State::Listening => "Listening".into(),
            State::Hearing => "I hear you".into(),
            State::Unclear => "No words understood. Speak closer".into(),
            State::Muted => "Your microphone is muted".into(),
            State::Nothing(Some(name)) => format!("No sound yet from {name}"),
            State::Nothing(None) => "No sound yet from your microphone".into(),
        }
    }
}

/// No sample of an empty room, or of a microphone that is off, is above this: about -54 dB.
const SOUND: f32 = 0.002;
/// So long without a sound is worth a word.
const QUIET: Duration = Duration::from_secs(8);
/// A shorter sound without words is a cough or a door.
const SPOKEN: usize = RATE;

pub struct Watch {
    state: State,
    /// Was there ever a sound?
    heard: bool,
    quiet_since: Instant,
}

impl Watch {
    pub fn new(now: Instant) -> Watch {
        Watch { state: State::Listening, heard: false, quiet_since: now }
    }
    /// True if the microphone has been quiet for long enough to ask the system about it.
    pub fn sound(&mut self, piece: &[f32; PIECE], now: Instant) -> bool {
        if piece.iter().any(|s| s.abs() > SOUND) {
            self.heard = true;
            self.quiet_since = now;
            if matches!(self.state, State::Muted | State::Nothing(_)) {
                self.state = State::Listening
            }
        }
        now - self.quiet_since > QUIET
    }
    /// What the system says about a microphone that is quiet.
    pub fn quiet(&mut self, muted: bool, name: Option<String>) {
        self.state = match muted {
            true => State::Muted,
            false if !self.heard => State::Nothing(name),
            // They just do not speak.
            false if self.state == State::Muted => State::Listening,
            false => return,
        }
    }
    pub fn speaking(&mut self, on: bool) {
        if on {
            self.state = State::Hearing
        } else if self.state == State::Hearing {
            self.state = State::Listening
        }
    }
    /// So many samples were taken for speech, with or without words in them.
    pub fn understood(&mut self, words: bool, samples: usize) {
        self.state = if words || samples < SPOKEN { State::Listening } else { State::Unclear }
    }
    pub fn state(&self) -> &State {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOUD: [f32; PIECE] = [0.05; PIECE];
    /// What a real microphone gives while it filters out an empty room.
    const EMPTY: [f32; PIECE] = [0.00006; PIECE];

    #[test]
    fn a_microphone_that_gives_nothing_is_named() {
        let start = Instant::now();
        let mut w = Watch::new(start);
        assert!(!w.sound(&EMPTY, start + Duration::from_secs(7)));
        assert!(w.sound(&EMPTY, start + Duration::from_secs(9)));
        w.quiet(false, Some("Headset".into()));
        assert_eq!(w.state().words(), "No sound yet from Headset");
        assert!(!w.sound(&LOUD, start + Duration::from_secs(10)));
        assert_eq!(*w.state(), State::Listening);
    }
    #[test]
    fn someone_who_is_silent_is_not_a_fault_but_a_muted_microphone_is() {
        let start = Instant::now();
        let mut w = Watch::new(start);
        w.sound(&LOUD, start);
        assert!(w.sound(&EMPTY, start + Duration::from_secs(60)));
        w.quiet(false, None);
        assert_eq!(*w.state(), State::Listening);
        w.quiet(true, None);
        assert_eq!(*w.state(), State::Muted);
        w.quiet(false, None);
        assert_eq!(*w.state(), State::Listening);
    }
    #[test]
    fn speech_without_words_is_said_and_a_cough_is_not() {
        let mut w = Watch::new(Instant::now());
        w.speaking(true);
        assert_eq!(*w.state(), State::Hearing);
        w.understood(false, RATE / 2);
        assert_eq!(*w.state(), State::Listening);
        w.understood(false, 2 * RATE);
        w.speaking(false);
        assert_eq!(*w.state(), State::Unclear);
        w.understood(true, 2 * RATE);
        assert_eq!(*w.state(), State::Listening);
    }
    #[test]
    fn every_state_fits_the_small_window() {
        let name = Some("Headset".into());
        let all = [State::Loading(1), State::Loading(9), State::Loading(130), State::Hearing, State::Unclear];
        for s in all.into_iter().chain([State::Muted, State::Nothing(None), State::Nothing(name)]) {
            assert!(s.words().len() <= 44 && s.words() != "Listening", "{}", s.words())
        }
    }
}
