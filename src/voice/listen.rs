//! From sound to sentences, while the person goes on speaking.
use super::recogniser::Recogniser;
use super::turns::Turns;
use super::{Heard, PIECE, RATE};
use crate::brain::{Kind, Trouble};
use crate::machine::mic::Mic;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::{Duration, Instant};

/// Kept from before someone is noticed, so that the first sound of a sentence is not lost.
const BEFORE: usize = RATE * 2 / 5;

pub struct Ears {
    recogniser: Recogniser,
    sound: Vec<f32>,
    turns: Turns,
    /// When to read the unfinished sentence again: less often the longer that takes.
    again: Instant,
}

impl Ears {
    pub fn new() -> Result<Ears, String> {
        Ok(Ears { recogniser: Recogniser::start()?, sound: vec![], turns: Turns::default(), again: Instant::now() })
    }

    /// `behind`: more sound is waiting, so there is no time for a sentence that is not over.
    pub fn hear(&mut self, piece: &[f32], behind: bool, tell: &dyn Fn(Heard)) {
        self.sound.extend_from_slice(piece);
        let speaking = self.recogniser.hear(piece);
        self.turns.sound(speaking, Instant::now(), tell);
        while let Some(sentence) = self.recogniser.sentence() {
            let said = self.recogniser.words(&sentence);
            self.sound.clear();
            self.turns.paused(said, Instant::now(), tell)
        }
        if !speaking {
            let extra = self.sound.len().saturating_sub(BEFORE);
            self.sound.drain(..extra);
        } else if !behind && Instant::now() > self.again {
            let began = Instant::now();
            let so_far = self.recogniser.words(&self.sound);
            self.again = Instant::now() + (began.elapsed() * 4).max(Duration::from_millis(400));
            self.turns.saying(so_far, tell)
        }
    }
}

fn loudness(piece: &[f32]) -> f32 {
    let power = piece.iter().map(|s| s * s).sum::<f32>() / piece.len() as f32;
    // From a quiet room to someone speaking up.
    ((20.0 * power.sqrt().max(1e-5).log10() + 52.0) / 34.0).clamp(0.0, 1.0)
}

/// So many pieces, five seconds, without any sound since it was opened: it is not really open.
const SILENT: usize = 5 * RATE / PIECE;

pub fn listen(on: &AtomicBool, tell: &dyn Fn(Heard)) -> Result<(), Trouble> {
    let mut mic = Mic::open()?;
    tell(Heard::Ready);
    let mut waiting: Vec<[f32; PIECE]> = vec![];
    // The model takes two seconds to read in. What is said meanwhile is kept.
    let ears = std::thread::spawn(Ears::new);
    while !ears.is_finished() {
        waiting.extend(std::iter::from_fn(|| mic.read()));
        std::thread::sleep(Duration::from_millis(8));
    }
    let broken = |e: String| Trouble::new(Kind::Voice, e);
    let mut ears = ears.join().map_err(|_| broken("it broke".into()))?.map_err(broken)?;
    // Even a quiet room is never exactly nothing.
    let mut nothing = Some(0);
    while on.load(SeqCst) {
        waiting.extend(std::iter::from_fn(|| mic.read()));
        let Some(last) = waiting.last() else {
            std::thread::sleep(Duration::from_millis(8));
            continue;
        };
        tell(Heard::Level(loudness(last)));
        let count = waiting.len();
        nothing = nothing.filter(|_| waiting.iter().all(|p| p.iter().all(|s| *s == 0.0))).map(|n| n + count);
        if nothing.is_some_and(|n| n > SILENT) {
            return Err(Trouble::new(Kind::Silent, ""));
        }
        for (i, piece) in waiting.drain(..).enumerate() {
            ears.hear(&piece, i + 1 < count, tell)
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn silence_is_silent_and_speech_is_not() {
        assert_eq!(loudness(&[0.0; PIECE]), 0.0);
        assert!(loudness(&[0.1; PIECE]) > 0.8);
    }
    /// Needs the voice files, and recordings in the folder STARFALL_WAVS.
    #[test]
    #[ignore]
    fn recordings_become_sentences() {
        let folder = std::env::var("STARFALL_WAVS").unwrap();
        let mut ears = Ears::new().unwrap();
        let said = RefCell::new(vec![]);
        let mut files: Vec<_> = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        for f in files {
            let bytes = std::fs::read(f).unwrap();
            let mut sound: Vec<f32> =
                bytes[46..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
            sound.resize(sound.len() + RATE, 0.0);
            for piece in sound.chunks_exact(PIECE) {
                ears.hear(piece, true, &|h| {
                    if let Heard::Said(s) = h {
                        said.borrow_mut().push(s)
                    }
                })
            }
        }
        println!("{:#?}", said.borrow());
        assert!(said.borrow().iter().any(|s| s.contains("Scroll down")));
    }
}
