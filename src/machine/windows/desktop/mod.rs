//! What is on this machine: the windows on screen and the programs installed.
mod forward;
mod programs;
mod side;
mod windows;

pub use forward::bring_forward;
pub use programs::{launch, programs, Program};
pub use side::{put, put_back, Stood};
pub use windows::*;

/// What is said of a program that does not answer.
pub const FROZEN: &str = "this program is frozen: Windows says it is not responding";

/// Coordinates are real pixels on every screen, whatever its scaling.
pub fn use_real_pixels() {
    use ::windows::Win32::UI::HiDpi::*;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
