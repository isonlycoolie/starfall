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
        // Comes to the pipe itself, so the waiting thread ends before the pipe is closed.
        let _ = std::fs::OpenOptions::new().write(true).open(name);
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

/// Asks Windows to run the helper as administrator. The person answers on Windows' own screen.
pub fn lift() -> Result<(), String> {
    if running() {
        return Ok(());
    }
    let ours = unsafe { GetCurrentProcessId() };
    let name = format!(r"\\.\pipe\starfall-high-{ours}-{:016x}", RandomState::new().hash_one(ours));
    let (talk, news) = (pipe(&name, true)?, pipe(&format!("{name}-news"), false)?);
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let (file, args) = (HSTRING::from(program.as_os_str()), HSTRING::from(format!("{} {name} {ours}", super::FLAG)));
    let mut run = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: windows::core::w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    if let Err(e) = unsafe { ShellExecuteExW(&mut run) } {
        let _ = unsafe { (CloseHandle(talk), CloseHandle(news)) };
        return Err(if e.code() == ERROR_CANCELLED.to_hresult() { NO.into() } else { e.message() });
    }
    let helper = unsafe { GetProcessId(run.hProcess) };
    let _ = unsafe { CloseHandle(run.hProcess) };
    let to = meet(talk, &name, helper)?;
    let news = meet(news, &format!("{name}-news"), helper)?;
    // What changes in its windows, as it happens.
    std::thread::spawn(move || {
        for line in BufReader::new(news).lines().map_while(Result::ok) {
            line.trim().parse().into_iter().for_each(person::changed)
        }
    });
    let from = BufReader::new(to.try_clone().map_err(|e| e.to_string())?);
    *LINK.lock().unwrap() = Some(Link { to, from });
    Ok(())
}

/// The helper ends once nobody talks to it.
pub fn lower() {
    LINK.lock().unwrap().take();
    super::level::forget()
}

/// One question to the helper.
pub fn ask(question: Value) -> Result<Value, String> {
    let mut link = LINK.lock().unwrap();
    let l = link.as_mut().ok_or("the helper is not running")?;
    let mut line = String::new();
    let sent = writeln!(l.to, "{question}").and_then(|_| l.to.flush());
    if sent.is_err() || l.from.read_line(&mut line).unwrap_or(0) == 0 {
        *link = None;
        return Err("the helper ended".into());
    }
    let answer: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    match answer["error"].as_str() {
        Some(e) => Err(e.into()),
        None => Ok(answer["ok"].clone()),
    }
}
