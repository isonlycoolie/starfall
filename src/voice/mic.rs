//! The person's microphone, as 16 kHz samples. Windows does the conversion.
use std::ffi::c_void;
use std::ptr::null_mut;

pub const RATE: usize = 16_000;
/// 32 ms: what the recogniser looks at in one go.
pub const PIECE: usize = 512;
const PIECES: usize = 24;

#[repr(C, packed(2))]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_a_second: u32,
    bytes_a_sample: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut i16,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    reserved: usize,
}

windows::core::link!("winmm.dll" "system" fn waveInOpen(mic: *mut *mut c_void, device: u32, format: *const Format, call: usize, with: usize, flags: u32) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInPrepareHeader(mic: *mut c_void, header: *mut Header, size: u32) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInUnprepareHeader(mic: *mut c_void, header: *mut Header, size: u32) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInAddBuffer(mic: *mut c_void, header: *mut Header, size: u32) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInStart(mic: *mut c_void) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInReset(mic: *mut c_void) -> u32);
windows::core::link!("winmm.dll" "system" fn waveInClose(mic: *mut c_void) -> u32);

const ANY_DEVICE: u32 = u32::MAX;
const DONE: u32 = 1;
const SIZE: u32 = size_of::<Header>() as u32;

pub struct Mic {
    mic: *mut c_void,
    /// Windows holds on to both until the microphone is closed, so neither may move.
    headers: Box<[Header]>,
    _sound: Box<[[i16; PIECE]]>,
    next: usize,
}

impl Mic {
    pub fn open() -> Result<Mic, String> {
        let rate = RATE as u32;
        let format =
            Format { tag: 1, channels: 1, rate, bytes_a_second: rate * 2, bytes_a_sample: 2, bits: 16, extra: 0 };
        let mut mic = null_mut();
        if unsafe { waveInOpen(&mut mic, ANY_DEVICE, &format, 0, 0, 0) } != 0 {
            return Err("no microphone could be opened. Check that one is connected and that Windows lets desktop apps use it (Settings, Privacy, Microphone).".into());
        }
