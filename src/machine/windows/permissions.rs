//! What a person has to allow before starfall can work.
use super::run::{registered, show_page};
use crate::machine::Permission;
use windows::core::w;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

/// Windows lets the programs of a person do all of it.
pub const ALL: &[Permission] = &[];

/// Where the person lets programs hear them.
pub fn show_microphone() {
    show_page("ms-settings:privacy-microphone")
}
/// Where the microphone is chosen.
pub fn show_sound() {
    show_page("ms-settings:sound")
}

/// Windows gives silence, not an error, to a program that may not hear.
pub fn may_hear() -> bool {
    const ALL: windows::core::PCWSTR =
        w!(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone");
    const PROGRAMS: windows::core::PCWSTR =
        w!(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged");
    let places = [(HKEY_LOCAL_MACHINE, ALL), (HKEY_CURRENT_USER, ALL), (HKEY_CURRENT_USER, PROGRAMS)];
    !places.into_iter().any(|(root, key)| registered(root, key, w!("Value")).is_some_and(|v| v == "Deny"))
}
