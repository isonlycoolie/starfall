//! What a person has to allow before starfall can work.
use crate::machine::Permission;

/// Windows lets the programs of a person do all of it.
pub const ALL: &[Permission] = &[];

/// Where the person lets programs hear them.
pub fn show_microphone() {
    super::run::show_page("ms-settings:privacy-microphone")
}
