//! What is on this machine: the windows on screen and the programs installed.
mod programs;
mod windows;

pub use programs::{launch, programs, Program};
pub use windows::*;

/// Coordinates are real pixels on every screen, whatever its scaling.
pub fn use_real_pixels() {
    use ::windows::Win32::UI::HiDpi::*;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
