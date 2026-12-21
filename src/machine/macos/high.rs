//! A Mac lets a program with the accessibility permission reach every window, installers too. Only the password
//! prompt is the person's own.
use crate::machine::desktop::Window;

pub const NO: &str = "you did not allow it";

pub fn serves() -> bool {
    false
}
pub fn is_high(_: Window) -> bool {
    false
}
pub fn asking() -> bool {
    false
}
pub fn running() -> bool {
    false
}
pub fn lift() -> Result<(), String> {
    Ok(())
}
pub fn lower() {}
