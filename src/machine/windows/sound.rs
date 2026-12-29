//! Short sounds.
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};

/// Plays it to its end, on a thread of its own: the first sound of a program takes Windows a moment.
pub fn play(wave: &'static [u8]) {
    std::thread::spawn(|| {
        let _ = unsafe { PlaySoundW(PCWSTR(wave.as_ptr().cast()), None, SND_MEMORY | SND_NODEFAULT | SND_SYNC) };
    });
}
