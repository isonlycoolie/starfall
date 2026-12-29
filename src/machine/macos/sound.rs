//! Short sounds.
use objc2::AllocAnyThread;
use objc2_app_kit::NSSound;
use objc2_foundation::NSData;

/// Plays it once. The system lets go of it when it has ended.
pub fn play(wave: &'static [u8]) {
    std::thread::spawn(|| {
        let Some(sound) = NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(wave)) else { return };
        sound.play();
        std::thread::sleep(std::time::Duration::from_millis(400))
    });
}
