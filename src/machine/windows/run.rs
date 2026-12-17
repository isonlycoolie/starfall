//! Starting other programs.
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows::core::{w, HSTRING};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Where programs keep what they remember about a person.
pub fn keeps() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

/// It will not open a console window.
pub fn quietly(command: &mut Command) -> &mut Command {
    command.creation_flags(CREATE_NO_WINDOW.0)
}

/// Shows a page in the person's own browser.
pub fn show_page(address: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL) };
}
