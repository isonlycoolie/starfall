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

