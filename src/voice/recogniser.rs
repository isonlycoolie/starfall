//! sherpa-onnx, loaded when it is needed: it finds where someone speaks, and turns that into words.
use super::mic::RATE;
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::null;
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};

type Thing = *const c_void;

/// The beginning of its settings; everything after that stays at zero, which means "as usual".
#[repr(C)]
struct Words {
    rate: i32,
    features: i32,
    encoder: *const c_char,
    decoder: *const c_char,
    joiner: *const c_char,
    /// Other kinds of models, in this order: paraformer 1, nemo 1, whisper 6, tdnn 1.
    others: [usize; 9],
    tokens: *const c_char,
    threads: i32,
    debug: i32,
    provider: *const c_char,
    kind: *const c_char,
    rest: [usize; 160],
}

#[repr(C)]
struct Silence {
    model: *const c_char,
    threshold: f32,
    min_silence: f32,
    min_speech: f32,
    window: i32,
    max_speech: f32,
    gap: i32,
    rate: i32,
    threads: i32,
    provider: *const c_char,
    debug: i32,
    rest: [usize; 16],
}

#[repr(C)]
struct Segment {
    start: i64,
    samples: *const f32,
    n: i32,
}

macro_rules! library {
    ($($name:ident = $symbol:literal ($($arg:ty),*) $(-> $out:ty)?;)*) => {
        struct Library { $($name: unsafe extern "C" fn($($arg),*) $(-> $out)?),* }
        impl Library {
            unsafe fn of(m: HMODULE) -> Option<Library> {
                Some(Library { $($name: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(
                    GetProcAddress(m, PCSTR(concat!("SherpaOnnx", $symbol, "\0").as_ptr()))?)),* })
            }
        }
    };
}
library! {
    new_words = "CreateOfflineRecognizer" (*const Words) -> Thing;
    end_words = "DestroyOfflineRecognizer" (Thing);
    new_stream = "CreateOfflineStream" (Thing) -> Thing;
    end_stream = "DestroyOfflineStream" (Thing);
    feed = "AcceptWaveformOffline" (Thing, i32, *const f32, i32);
    decode = "DecodeOfflineStream" (Thing, Thing);
    result = "GetOfflineStreamResult" (Thing) -> *const *const c_char;
    end_result = "DestroyOfflineRecognizerResult" (*const *const c_char);
    new_silence = "CreateVoiceActivityDetector" (*const Silence, f32) -> Thing;
    end_silence = "DestroyVoiceActivityDetector" (Thing);
    hear = "VoiceActivityDetectorAcceptWaveform" (Thing, *const f32, i32);
    empty = "VoiceActivityDetectorEmpty" (Thing) -> i32;
    detected = "VoiceActivityDetectorDetected" (Thing) -> i32;
    front = "VoiceActivityDetectorFront" (Thing) -> *const Segment;
    pop = "VoiceActivityDetectorPop" (Thing);
    end_segment = "DestroySpeechSegment" (*const Segment);
}

pub struct Recogniser {
    library: Library,
    words: Thing,
    silence: Thing,
}

fn text(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())
}

/// The voice comes with the program: in the folder beside it, or one further up while it is being developed.
fn folder() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    program.ancestors().skip(1).take(2).map(|f| f.join("voice")).find(|f| f.join("engine.txt").is_file())
}

// It may be read in by one thread and used by another, never by two at once.
unsafe impl Send for Recogniser {}

impl Recogniser {
    pub fn start() -> Result<Recogniser, String> {
        let home = folder().ok_or("the voice is missing. Install starfall again.")?;
        let file: Vec<u16> =
            home.join("sherpa-onnx-c-api.dll").as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        // Its neighbours must come from the same folder: Windows has an older one of the same name.
        let module = unsafe { LoadLibraryExW(PCWSTR(file.as_ptr()), None, LOAD_WITH_ALTERED_SEARCH_PATH) };
        let module = module.map_err(|e| format!("the voice part could not be loaded: {e}"))?;
        let library = unsafe { Library::of(module) }.ok_or("the voice part is not the one expected")?;

        let (encoder, decoder) = (text(&home.join("encoder.int8.onnx"))?, text(&home.join("decoder.int8.onnx"))?);
        let (joiner, tokens) = (text(&home.join("joiner.int8.onnx"))?, text(&home.join("tokens.txt"))?);
        let (model, cpu, kind) = (text(&home.join("silero_vad.onnx"))?, c"cpu", c"nemo_transducer");
        // Otherwise threads without work spin, at many times the processor time.
        let engine = format!("cpu:{}", home.join("engine.txt").to_string_lossy());
        let engine = CString::new(engine).map_err(|e| e.to_string())?;
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let settings = Words {
            rate: RATE as i32,
            features: 80,
            encoder: encoder.as_ptr(),
            decoder: decoder.as_ptr(),
            joiner: joiner.as_ptr(),
            others: [0; 9],
            tokens: tokens.as_ptr(),
            threads: cores.min(4) as i32,
            debug: 0,
            provider: engine.as_ptr(),
            kind: kind.as_ptr(),
            rest: [0; 160],
        };
        let silence = Silence {
            model: model.as_ptr(),
            threshold: 0.4,
            min_silence: 0.5,
            min_speech: 0.1,
            window: super::mic::PIECE as i32,
            max_speech: 25.0,
            gap: 0,
            rate: RATE as i32,
            threads: 1,
            provider: cpu.as_ptr(),
            debug: 0,
            rest: [0; 16],
        };
        let words = unsafe { (library.new_words)(&settings) };
        let silence = unsafe { (library.new_silence)(&silence, 60.0) };
        if words == null() || silence == null() {
            return Err("the voice model could not be read".into());
        }
        Ok(Recogniser { library, words, silence })
    }

    /// Gives it the next piece of sound. True while someone speaks.
    pub fn hear(&self, sound: &[f32]) -> bool {
        unsafe {
            (self.library.hear)(self.silence, sound.as_ptr(), sound.len() as i32);
            (self.library.detected)(self.silence) != 0
        }
    }
    /// The sound of a sentence that is over.
    pub fn sentence(&self) -> Option<Vec<f32>> {
        unsafe {
            if (self.library.empty)(self.silence) != 0 {
                return None;
            }
            let s = (self.library.front)(self.silence);
            let sound = std::slice::from_raw_parts((*s).samples, (*s).n as usize).to_vec();
            (self.library.end_segment)(s);
            (self.library.pop)(self.silence);
            Some(sound)
        }
    }
    pub fn words(&self, sound: &[f32]) -> String {
        let l = &self.library;
        unsafe {
            let stream = (l.new_stream)(self.words);
            (l.feed)(stream, RATE as i32, sound.as_ptr(), sound.len() as i32);
            (l.decode)(self.words, stream);
            // The text is the first thing in the result.
            let result = (l.result)(stream);
            let said = CStr::from_ptr(*result).to_string_lossy().trim().to_string();
            (l.end_result)(result);
            (l.end_stream)(stream);
            said
        }
    }
}

impl Drop for Recogniser {
    fn drop(&mut self) {
        unsafe {
            (self.library.end_silence)(self.silence);
            (self.library.end_words)(self.words);
        }
    }
}
