//! One alarm: at this time Windows starts starfall, also if it is closed or the computer sleeps.
use super::run::quietly;
use std::io::{Error, Result};
use std::path::PathBuf;
use std::process::Command;
use windows::Win32::System::Power::*;

pub use super::high::asking as is_locked;

/// The uninstaller takes it away by this name too.
const TASK: &str = "starfall";

fn tasks(words: &[&str]) -> Result<()> {
    let folder = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let said = quietly(Command::new(folder.join(r"System32\schtasks.exe")).args(words)).output()?;
    let why = || Error::other(String::from_utf8_lossy(&said.stderr).trim().to_string());
    said.status.success().then_some(()).ok_or_else(why)
}

/// As the person, with no more rights than they have, on batteries too, and at once if the time was slept through.
fn task(program: &str, [y, m, d, hour, minute]: [i64; 5]) -> String {
    let program = program.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts starfall when one of your agents has something to do.</Description></RegistrationInfo>
  <Triggers><TimeTrigger><StartBoundary>{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:00</StartBoundary></TimeTrigger></Triggers>
  <Principals><Principal id="Author"><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <WakeToRun>true</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>"{program}"</Command><Arguments>{}</Arguments></Exec></Actions>
</Task>"#,
        crate::machine::WAKE
    )
}

/// Year, month, day, hour and minute on the wall. None takes it away.
pub fn set(at: Option<[i64; 5]>) -> Result<()> {
    let Some(at) = at else {
        // It may not be there at all.
        let _ = tasks(&["/Delete", "/TN", TASK, "/F"]);
        return Ok(());
    };
    let text = task(&std::env::current_exe()?.to_string_lossy(), at);
    let bytes: Vec<u8> = "\u{feff}".encode_utf16().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    let file = std::env::temp_dir().join(format!("starfall-alarm-{}.xml", std::process::id()));
    std::fs::write(&file, bytes)?;
    let done = tasks(&["/Create", "/TN", TASK, "/XML", &file.to_string_lossy(), "/F"]);
    let _ = std::fs::remove_file(file);
    done
}

/// While an agent works alone, nobody moves the mouse to keep the computer awake.
pub fn stay_awake(on: bool) {
    let more = if on { ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { EXECUTION_STATE(0) };
    unsafe { SetThreadExecutionState(ES_CONTINUOUS | more) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_time_and_the_program_stand_in_the_task() {
        let text = super::task(r"C:\R&D\starfall.exe", [2027, 1, 4, 9, 5]);
        assert!(
            text.contains("2027-01-04T09:05:00") && text.contains(r#"<Command>"C:\R&amp;D\starfall.exe"</Command>"#)
        );
    }
}
