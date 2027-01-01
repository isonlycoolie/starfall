//! Windows.
pub(crate) mod alarm;
pub(crate) mod capture;
pub(crate) mod clipboard;
pub(crate) mod clock;
pub mod desktop;
pub mod feed;
pub mod high;
pub(crate) mod hooks;
pub(crate) mod keys;
pub(crate) mod library;
pub(crate) mod locate;
pub(crate) mod mic;
pub(crate) mod own_window;
pub(crate) mod permissions;
pub(crate) mod pointer;
pub(crate) mod replace;
pub(crate) mod run;
pub(crate) mod secret;
pub(crate) mod sheet;
pub(crate) mod shortcut;
pub(crate) mod sound;

pub use windows::Win32::Foundation::{POINT as Point, RECT as Rect};

pub const NAME: &str = "Windows";
/// Some graphics drivers crash, or never come back.
pub const DRIVERS_FAIL: bool = true;
/// What the AI has to know about this system besides the rules.
pub const RULES: &str = "When a program or installer starts as administrator, Windows first asks the person on a screen of its own. starfall waits for their yes, then you use its window as usual: just go on.\n";
