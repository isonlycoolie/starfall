//! The person's microphone, as 16 kHz samples. The system does the conversion.
use super::permissions::{microphone, Answer};
use crate::brain::{Kind, Trouble};
use crate::voice::{PIECE, RATE};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::Mutex;

const PIECES: usize = 12;

#[repr(C)]
struct Format {
    rate: f64,
    kind: u32,
    flags: u32,
    bytes_a_packet: u32,
    frames_a_packet: u32,
    bytes_a_frame: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut c_void,
    length: u32,
    user: *mut c_void,
    packets: u32,
    descriptions: *mut c_void,
    count: u32,
}

type Queue = *mut c_void;
type Heard = extern "C" fn(*mut c_void, Queue, *mut Buffer, *const c_void, u32, *const c_void);

#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    fn AudioQueueNewInput(
        format: *const Format,
        call: Heard,
        with: *mut c_void,
        run_loop: *const c_void,
        mode: *const c_void,
        flags: u32,
        queue: *mut Queue,
    ) -> i32;
    fn AudioQueueAllocateBuffer(queue: Queue, size: u32, buffer: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(queue: Queue, buffer: *mut Buffer, n: u32, descriptions: *const c_void) -> i32;
    fn AudioQueueStart(queue: Queue, when: *const c_void) -> i32;
    fn AudioQueueDispose(queue: Queue, at_once: u8) -> i32;
}

const PLAIN_SOUND: u32 = u32::from_be_bytes(*b"lpcm");
/// Whole numbers with a sign, packed.
const WHOLE: u32 = 4 | 8;

#[derive(Default)]
pub struct About {
    pub name: Option<String>,
    pub muted: bool,
}
/// Nothing a Mac would tell us here is needed: whether starfall may hear is asked before.
pub fn about() -> About {
    About::default()
}

/// May we hear it? Someone who was not asked yet is asked when they first speak.
pub fn available() -> Result<(), Trouble> {
    if microphone::answer() == Answer::No {
        return Err(Trouble::new(Kind::Blocked, ""));
    }
    Ok(())
}

pub struct Mic {
    queue: Queue,
    /// What was heard and not read yet. The system writes here from its own thread.
    heard: Box<Mutex<VecDeque<i16>>>,
}

extern "C" fn on_sound(with: *mut c_void, queue: Queue, b: *mut Buffer, _: *const c_void, _: u32, _: *const c_void) {
    unsafe {
        let heard = &*(with as *const Mutex<VecDeque<i16>>);
        let samples = std::slice::from_raw_parts((*b).data as *const i16, ((*b).length / 2) as usize);
        heard.lock().unwrap().extend(samples);
        AudioQueueEnqueueBuffer(queue, b, 0, null());
    }
}

impl Mic {
    pub fn open() -> Result<Mic, Trouble> {
        if microphone::ask_and_wait() == Answer::No {
            return Err(Trouble::new(Kind::Blocked, ""));
        }
        let format = Format {
            rate: RATE as f64,
            kind: PLAIN_SOUND,
            flags: WHOLE,
            bytes_a_packet: 2,
            frames_a_packet: 1,
            bytes_a_frame: 2,
            channels: 1,
            bits: 16,
            reserved: 0,
        };
        let heard = Box::new(Mutex::new(VecDeque::new()));
        let mut queue = null_mut();
        let with = &*heard as *const Mutex<VecDeque<i16>> as *mut c_void;
        // Without a loop of ours it calls from a thread of its own.
        if unsafe { AudioQueueNewInput(&format, on_sound, with, null(), null(), 0, &mut queue) } != 0 {
            return Err(Trouble::new(Kind::NoMicrophone, "no device"));
        }
        let mic = Mic { queue, heard };
        for _ in 0..PIECES {
            let mut b = null_mut();
            unsafe {
                if AudioQueueAllocateBuffer(queue, (PIECE * 2) as u32, &mut b) == 0 {
                    AudioQueueEnqueueBuffer(queue, b, 0, null());
                }
            }
        }
        if unsafe { AudioQueueStart(queue, null()) } != 0 {
            return Err(Trouble::new(Kind::Microphone, "it did not start"));
        }
        Ok(mic)
    }

    /// The next piece, once it is there.
    pub fn read(&mut self) -> Option<[f32; PIECE]> {
        let mut heard = self.heard.lock().unwrap();
        if heard.len() < PIECE {
            return None;
        }
        let mut out = [0.0; PIECE];
        out.iter_mut().zip(heard.drain(..PIECE)).for_each(|(o, s)| *o = s as f32 / 32768.0);
        Some(out)
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        // Returns once nothing more is written.
        unsafe { AudioQueueDispose(self.queue, 1) };
    }
}
