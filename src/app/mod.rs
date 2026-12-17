//! The window: the conversation, settings, the companion, the tray and the star.
mod choices;
mod companion;
mod engine;
mod hearing;
mod home;
mod listening;
mod own_key;
mod permissions;
mod settings;
pub(crate) mod star;
mod updating;

slint::include_modules!();

pub use home::run;
