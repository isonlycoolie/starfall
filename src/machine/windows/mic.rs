//! The person's microphone, as 16 kHz samples. Windows does the conversion.
use super::permissions::may_hear;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eCapture, eConsole, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::*;

use crate::brain::{Kind, Trouble};
use crate::voice::{PIECE, RATE};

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

windows::core::link!("winmm.dll" "system" fn waveInGetNumDevs() -> u32);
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

#[derive(Default)]
pub struct About {
    /// As Windows calls it.
    pub name: Option<String>,
    /// Switched off, or turned down to nothing.
    pub muted: bool,
}

/// What Windows knows about the microphone that is used.
pub fn about() -> About {
    let ask = || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let mic = all.GetDefaultAudioEndpoint(eCapture, eConsole)?;
        let volume: IAudioEndpointVolume = mic.Activate(CLSCTX_ALL, None)?;
        let muted = volume.GetMute()?.as_bool() || volume.GetMasterVolumeLevelScalar()? < 0.01;
        let name = mic.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
        windows::core::Result::Ok(About { name: Some(name).filter(|n| !n.is_empty()), muted })
    };
    ask().unwrap_or_default()
}

pub struct Mic {
    mic: *mut c_void,
    /// Windows holds on to both until the microphone is closed, so neither may move.
    headers: Box<[Header]>,
    _sound: Box<[[i16; PIECE]]>,
    next: usize,
}

/// Is there one, and may we hear it?
pub fn available() -> Result<(), Trouble> {
    if !may_hear() {
        return Err(Trouble::new(Kind::Blocked, ""));
    }
    if unsafe { waveInGetNumDevs() } == 0 {
        return Err(Trouble::new(Kind::NoMicrophone, ""));
    }
    Ok(())
}

impl Mic {
    pub fn open() -> Result<Mic, Trouble> {
        let rate = RATE as u32;
        let format =
            Format { tag: 1, channels: 1, rate, bytes_a_second: rate * 2, bytes_a_sample: 2, bits: 16, extra: 0 };
        let mut mic = null_mut();
        let code = unsafe { waveInOpen(&mut mic, ANY_DEVICE, &format, 0, 0, 0) };
        if code != 0 {
            return Err(Trouble::new(Kind::Microphone, format!("waveInOpen {code}")));
        }
        let mut sound = vec![[0i16; PIECE]; PIECES].into_boxed_slice();
        let header = |s: &mut [i16; PIECE]| Header {
            data: s.as_mut_ptr(),
            length: (PIECE * 2) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: null_mut(),
            reserved: 0,
        };
        let mut headers: Box<[Header]> = sound.iter_mut().map(header).collect();
        for h in headers.iter_mut() {
            unsafe {
                waveInPrepareHeader(mic, h, SIZE);
                waveInAddBuffer(mic, h, SIZE);
            }
        }
        unsafe { waveInStart(mic) };
        Ok(Mic { mic, headers, _sound: sound, next: 0 })
    }

    /// The next piece, once it is there.
    pub fn read(&mut self) -> Option<[f32; PIECE]> {
        let h = &mut self.headers[self.next];
        // Windows sets this from its own thread.
        if unsafe { std::ptr::read_volatile(&h.flags) } & DONE == 0 {
            return None;
        }
        let heard = unsafe { std::slice::from_raw_parts(h.data, (h.recorded / 2) as usize) };
        let mut out = [0.0; PIECE];
        out.iter_mut().zip(heard).for_each(|(o, s)| *o = *s as f32 / 32768.0);
        h.flags &= !DONE;
        unsafe { waveInAddBuffer(self.mic, h, SIZE) };
        self.next = (self.next + 1) % PIECES;
        Some(out)
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.mic);
            for h in self.headers.iter_mut() {
                waveInUnprepareHeader(self.mic, h, SIZE);
            }
            waveInClose(self.mic);
        }
    }
}
