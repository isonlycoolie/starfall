//! From sound to sentences, while the person goes on speaking.
use super::recogniser::Recogniser;
use super::state::{State, Watch};
use super::turns::Turns;
use super::{Heard, PIECE, RATE};
use crate::brain::{Kind, Trouble};
use crate::machine::mic::{self, Mic};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Kept from before someone is noticed, so that the first sound of a sentence is not lost.
const BEFORE: usize = RATE * 2 / 5;
/// A sentence longer than this is read on from where it stands, not again from its start.
const CONTEXT: usize = RATE * 20;

pub struct Ears {
    recogniser: Recogniser,
    /// The sentence so far, from a little before it began, read again as a whole at each pause. A word is understood
    /// with those around it, and the parts marked as speech lose their first and last sounds. On accented English,
    /// those parts read alone got 27.6% of words wrong, the whole sentence 23.7%.
    sound: Vec<f32>,
    /// What was said before `sound`, in a long sentence.
    before: String,
    turns: Turns,
    /// When to read the unfinished sentence again: less often the longer that takes.
    again: Instant,
}

impl Ears {
    /// Ready for a new person speaking, nothing kept of before.
    fn fresh(self) -> Ears {
        Ears { sound: vec![], before: String::new(), turns: Turns::default(), again: Instant::now(), ..self }
    }

    pub fn new() -> Result<Ears, String> {
        let (sound, before, turns) = (vec![], String::new(), Turns::default());
        Ok(Ears { recogniser: Recogniser::start()?, sound, before, turns, again: Instant::now() })
    }

    fn read(&self) -> String {
        let said = self.recogniser.words(&self.sound);
        match (self.before.is_empty(), said.is_empty()) {
            (true, _) => said,
            (false, true) => self.before.clone(),
            (false, false) => format!("{} {said}", self.before),
        }
    }

    /// The first sentence takes longer than the others, so it is one of silence, before anyone is told to speak.
    fn try_out(&mut self) {
        self.recogniser.words(&[0.0; RATE]);
    }

    /// `behind`: more sound is waiting, so there is no time for a sentence that is not over.
    pub fn hear(&mut self, piece: &[f32], behind: bool, watch: &mut Watch, tell: &dyn Fn(Heard)) {
        self.sound.extend_from_slice(piece);
        let speaking = self.recogniser.hear(piece);
        self.turns.sound(speaking, Instant::now(), tell);
        watch.speaking(speaking);
        while let Some(part) = self.recogniser.sentence() {
            let had = !self.turns.open().is_empty();
            let said = self.read();
            watch.understood(had || !said.is_empty(), part.len());
            self.turns.paused(said, Instant::now(), tell);
            // Without words it was noise, which may go on for as long as music plays.
            let open = !self.turns.open().is_empty();
            if !open || self.sound.len() > CONTEXT {
                self.before = self.turns.open().to_string();
                self.sound.drain(..self.sound.len().saturating_sub(BEFORE));
            }
        }
        // Said, or only noise: the next sentence starts from nothing.
        if !speaking && self.turns.open().is_empty() {
            let extra = self.sound.len().saturating_sub(BEFORE);
            self.sound.drain(..extra);
            self.before.clear()
        } else if speaking && !behind && Instant::now() > self.again {
            let began = Instant::now();
            let so_far = self.read();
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
/// A microphone gives a piece every 32 ms. One that gives none for so long was disconnected, or never worked.
const STOPPED: Duration = Duration::from_secs(4);
/// What is said while the model is read in is kept, but not more than half a minute of it.
const KEPT: usize = 30 * RATE / PIECE;
/// How often the system is asked about a microphone that is quiet.
const ASK: Duration = Duration::from_secs(2);

/// The model of a microphone that was closed before it was read in may still be loading. Two would not fit.
static ONE: Mutex<()> = Mutex::new(());

/// The voice, once read in, kept until starfall closes: the next time it is there at once, even when the memory has
/// filled up since. It is heavy, but a voice that will not start is worse.
static SAVED: Mutex<Option<Ears>> = Mutex::new(None);

fn kept() -> std::sync::MutexGuard<'static, Option<Ears>> {
    SAVED.lock().unwrap_or_else(|broken| broken.into_inner())
}

pub fn is_kept() -> bool {
    kept().is_some()
}

/// Reads the voice in while nobody waits for it, when starfall starts and the memory is likely still free.
pub fn warm() {
    std::thread::spawn(|| {
        let _one = ONE.lock().unwrap_or_else(|broken| broken.into_inner());
        if is_kept() || super::free_memory() < super::MEMORY {
            return;
        }
        if let Ok(mut ears) = Ears::new() {
            ears.try_out();
            *kept() = Some(ears)
        }
    });
}

/// Reads in the model, which takes seconds to a minute, while the microphone is open already.
fn load(on: &Arc<AtomicBool>, sound: &mut Sound, tell: &dyn Fn(Heard)) -> Result<Option<Ears>, Trouble> {
    let (began, wanted) = (Instant::now(), on.clone());
    let ears = std::thread::spawn(move || {
        let _one = ONE.lock().unwrap_or_else(|broken| broken.into_inner());
        if !wanted.load(SeqCst) {
            return Ok(None);
        }
        if let Some(ears) = kept().take() {
            return Ok(Some(ears.fresh()));
        }
        let mut ears = Ears::new().map_err(|e| Trouble::new(Kind::Voice, e))?;
        ears.try_out();
        Ok(Some(ears))
    });
    let mut shown = None;
    while !ears.is_finished() {
        if !on.load(SeqCst) {
            return Ok(None);
        }
        let passed = began.elapsed().as_secs();
        if shown.replace(passed) != Some(passed) {
            tell(Heard::State(State::Loading(passed)))
        }
        sound.take(tell)?;
        let extra = sound.waiting.len().saturating_sub(KEPT);
        sound.waiting.drain(..extra);
        std::thread::sleep(Duration::from_millis(8));
    }
    ears.join().map_err(|_| Trouble::new(Kind::Voice, "it broke"))?
}

/// What came from the microphone and was not looked at yet.
struct Sound {
    mic: Mic,
    waiting: Vec<[f32; PIECE]>,
    last: Instant,
    /// So many pieces were exactly nothing, as long as all of them were. Even a quiet room never is.
    nothing: Option<usize>,
}

impl Sound {
    /// True if there is something new.
    fn take(&mut self, tell: &dyn Fn(Heard)) -> Result<bool, Trouble> {
        let before = self.waiting.len();
        self.waiting.extend(std::iter::from_fn(|| self.mic.read()));
        let new = &self.waiting[before..];
        let Some(last) = new.last() else {
            let stopped = self.last.elapsed() > STOPPED;
            return if stopped { Err(Trouble::new(Kind::Silent, "it gives nothing")) } else { Ok(false) };
        };
        self.last = Instant::now();
        tell(Heard::Level(loudness(last)));
        self.nothing = self.nothing.filter(|_| new.iter().flatten().all(|s| *s == 0.0)).map(|n| n + new.len());
        if self.nothing.is_some_and(|n| n > SILENT) {
            return Err(Trouble::new(Kind::Silent, "all of it is zero"));
        }
        Ok(true)
    }
}

pub fn listen(on: &Arc<AtomicBool>, tell: &dyn Fn(Heard)) -> Result<(), Trouble> {
    super::check(is_kept())?;
    let mut sound = Sound { mic: Mic::open()?, waiting: vec![], last: Instant::now(), nothing: Some(0) };
    tell(Heard::Open);
    let Some(mut ears) = load(on, &mut sound, tell)? else { return Ok(()) };
    let heard = hear_all(on, &mut sound, &mut ears, tell);
    *kept() = Some(ears);
    heard
}

fn hear_all(on: &Arc<AtomicBool>, sound: &mut Sound, ears: &mut Ears, tell: &dyn Fn(Heard)) -> Result<(), Trouble> {
    let mut watch = Watch::new(Instant::now());
    let (mut shown, mut ask) = (None, Instant::now());
    while on.load(SeqCst) {
        if !sound.take(tell)? && sound.waiting.is_empty() {
            std::thread::sleep(Duration::from_millis(8));
            continue;
        }
        let count = sound.waiting.len();
        for (i, piece) in sound.waiting.drain(..).enumerate() {
            if !on.load(SeqCst) {
                return Ok(());
            }
            if watch.sound(&piece, Instant::now()) && Instant::now() > ask {
                let about = mic::about();
                watch.quiet(about.muted, about.name);
                ask = Instant::now() + ASK
            }
            ears.hear(&piece, i + 1 < count, &mut watch, tell);
            if shown.as_ref() != Some(watch.state()) {
                shown = Some(watch.state().clone());
                tell(Heard::State(watch.state().clone()))
            }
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
        let (mut ears, mut watch) = (Ears::new().unwrap(), Watch::new(Instant::now()));
        let said = RefCell::new(vec![]);
        let mut files: Vec<_> = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        for f in files {
            let bytes = std::fs::read(f).unwrap();
            let mut sound: Vec<f32> =
                bytes[46..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
            sound.resize(sound.len() + RATE, 0.0);
            for piece in sound.chunks_exact(PIECE) {
                ears.hear(piece, true, &mut watch, &|h| {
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
