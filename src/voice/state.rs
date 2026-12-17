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

