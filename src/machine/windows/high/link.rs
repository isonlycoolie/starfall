//! starfall's side: starting the helper as administrator, with the person's yes, and talking to it.
use crate::hand::person;
use serde_json::Value;
use std::fs::File;
use std::hash::{BuildHasher, RandomState};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::FromRawHandle;
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX, PIPE_ACCESS_INBOUND};
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::{GetCurrentProcessId, GetProcessId};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// What is said to the helper and what it answers. One question at a time.
struct Link {
    to: File,
    from: BufReader<File>,
}

static LINK: Mutex<Option<Link>> = Mutex::new(None);

pub const NO: &str = "you did not allow it";

pub fn running() -> bool {
    LINK.lock().unwrap().is_some()
}

/// A pipe only the program we start may use, and only once.
fn pipe(name: &str, both: bool) -> Result<HANDLE, String> {
    let way = if both { PIPE_ACCESS_DUPLEX } else { PIPE_ACCESS_INBOUND };
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    let h = unsafe {
        CreateNamedPipeW(&HSTRING::from(name), way | FILE_FLAG_FIRST_PIPE_INSTANCE, mode, 1, 65536, 65536, 0, None)
    };
    if h.is_invalid() {
        return Err("could not make a way to talk to the helper".into());
    }
    Ok(h)
}

/// Waits for the helper to come to the pipe, and makes sure it is the helper.
fn meet(h: HANDLE, name: &str, helper: u32) -> Result<File, String> {
    let (done, came) = mpsc::channel();
    let raw = h.0 as usize;
    std::thread::spawn(move || {
        let _ = unsafe { ConnectNamedPipe(HANDLE(raw as *mut _), None) };
        let _ = done.send(());
    });
    if came.recv_timeout(Duration::from_secs(20)).is_err() {
        let _ = File::open(name); // lets the waiting thread go
        let _ = unsafe { CloseHandle(h) };
        return Err("the helper did not start".into());
    }
    let mut client = 0;
    let _ = unsafe { GetNamedPipeClientProcessId(h, &mut client) };
    let file = unsafe { File::from_raw_handle(h.0) };
    if client != helper {
        return Err("another program answered instead of the helper".into());
    }
    Ok(file)
}

