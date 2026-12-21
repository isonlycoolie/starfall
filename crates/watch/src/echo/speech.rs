//! What a speech model hears in a piece of sound: the words, their language, the tone they were said in, and a sound
//! that is not words (laughter, applause, music). One model gives all four in one pass (SenseVoice, through
//! sherpa-onnx); the app brings it, so this crate stays free of the system. Here: cutting the sound into the pieces
//! someone may speak in, and the model's labels in the words a person uses.
use super::level::{decibels, rms};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub words: String,
    pub language: String,
    /// The model's label for the tone, such as HAPPY or NEUTRAL.
    pub tone: String,
    /// The model's label for the sound, such as Speech, Laughter or BGM.
    pub sound: String,
}

/// Turns one piece of sound into what was heard in it. The app's is a speech model.
pub trait Listener {
    fn listen(&mut self, samples: &[f32], rate: u32) -> Option<Heard>;
}

fn bare(label: &str) -> String {
    label.trim_matches(|c| c == '<' || c == '|' || c == '>' || c == ' ').to_uppercase()
}

/// A tone worth noting; a neutral or unknown one says nothing.
pub fn tone(label: &str) -> Option<&'static str> {
    Some(match bare(label).as_str() {
        "HAPPY" => "happy",
        "SAD" => "sad",
        "ANGRY" => "angry",
        "FEARFUL" => "afraid",
        "DISGUSTED" => "disgusted",
        "SURPRISED" => "surprised",
        _ => return None,
    })
}

/// A sound that is not words; speech itself is not one.
pub fn sound(label: &str) -> Option<&'static str> {
    Some(match bare(label).as_str() {
        "LAUGHTER" => "laughter",
        "APPLAUSE" => "applause",
        "BGM" => "music",
        "CRY" => "crying",
        "COUGH" => "cough",
        "SNEEZE" => "sneeze",
        "BREATH" => "breath",
        _ => return None,
    })
}

/// Cuts sound into pieces that are louder than the quiet around them, as one would hear where a sentence begins
/// and ends. 10 ms at a time; the quiet is followed as the lowest level, rising slowly.
pub struct Pieces {
    rate: u32,
    heard: usize,
    quiet: f32,
    piece: Vec<f32>,
    began: f64,
    still: f64,
    frame: Vec<f32>,
}

/// Louder than the quiet by this many dB is sound worth a model; this long of quiet ends a piece; pieces are kept
/// between the shortest and longest lengths.
const ABOVE: f32 = 10.0;
const GAP: f64 = 0.4;
const SHORTEST: f64 = 0.3;
const LONGEST: f64 = 15.0;

impl Pieces {
    pub fn new(rate: u32) -> Pieces {
        Pieces { rate, heard: 0, quiet: f32::MAX, piece: vec![], began: 0.0, still: 0.0, frame: vec![] }
    }
    /// The pieces that ended in this sound: when each began, and its samples.
    pub fn push(&mut self, samples: &[f32]) -> Vec<(f64, Vec<f32>)> {
        let (step, mut out) = (self.rate as usize / 100, vec![]);
        for &s in samples {
            self.frame.push(s);
            if self.frame.len() < step {
                continue;
            }
            let (db, t) = (decibels(rms(&self.frame)), self.heard as f64 / self.rate as f64);
            self.heard += step;
            self.quiet = if db < self.quiet { db } else { self.quiet + 0.002 * (db - self.quiet) };
            let loud = db > self.quiet + ABOVE;
            if self.piece.is_empty() && loud {
                (self.began, self.still) = (t, 0.0)
            }
            if !self.piece.is_empty() || loud {
                self.piece.append(&mut self.frame);
                self.still = if loud { 0.0 } else { self.still + 0.01 };
                let long = self.piece.len() as f64 / self.rate as f64;
                if self.still >= GAP || long >= LONGEST {
                    let piece = std::mem::take(&mut self.piece);
                    if long - self.still >= SHORTEST {
                        out.push((self.began, piece))
                    }
                }
            }
            self.frame.clear()
        }
        out
    }
}
