//! sherpa-onnx, loaded when it is needed: it finds where someone speaks, and turns that into words.
use super::fetch::folder;
use super::mic::RATE;
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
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
