//! Which programs run above starfall. Windows keeps a program from reading or pressing anything in a window of a
//! program that runs as administrator, unless it runs as administrator too.
use crate::machine::desktop::{pid, Window};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::*;
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, OpenInputDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS,
};
use windows::Win32::System::Threading::*;

/// How much a program may do, as Windows counts it: 0x2000 is a usual program, 0x3000 one run as administrator.
fn level_of(process: HANDLE) -> Option<u32> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let mut size = 0;
        let _ = GetTokenInformation(token, TokenIntegrityLevel, None, 0, &mut size);
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let got = GetTokenInformation(token, TokenIntegrityLevel, Some(buf.as_mut_ptr().cast()), size, &mut size);
        let _ = CloseHandle(token);
        got.ok()?;
        let sid = (*buf.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        Some(*GetSidSubAuthority(sid, count.checked_sub(1)? as u32))
    }
}

pub fn ours() -> u32 {
    static OURS: LazyLock<u32> = LazyLock::new(|| level_of(unsafe { GetCurrentProcess() }).unwrap_or(0x2000));
    *OURS
}

/// The level of a program. None if it does not even say: then it is above us.
pub fn of(pid: u32) -> Option<u32> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let level = level_of(process);
        let _ = CloseHandle(process);
        level
    }
}

static KNOWN: LazyLock<Mutex<HashMap<u32, bool>>> = LazyLock::new(Default::default);

/// Does this program run above `level`?
pub fn is_above(pid: u32, level: u32) -> bool {
    if pid == 0 {
        return false;
    }
    *KNOWN.lock().unwrap().entry(pid).or_insert_with(|| of(pid).is_none_or(|l| l > level))
}

/// Is this window out of our reach, unless we are lifted?
pub fn is_high(w: Window) -> bool {
    w != 0 && is_above(pid(w), ours())
}

/// Programs end and their numbers are given again.
pub fn forget() {
    KNOWN.lock().unwrap().clear()
}

/// Windows shows a screen of its own that only the person can answer: allowing a program to run as administrator,
/// or the lock screen. Nothing of ours can be read or pressed meanwhile.
pub fn asking() -> bool {
    match unsafe { OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) } {
        Ok(desk) => {
            let _ = unsafe { CloseDesktop(desk) };
            false
        }
        Err(_) => true,
    }
}
