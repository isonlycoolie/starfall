//! The window: the conversation, settings, the companion, the tray and the star.
mod agents;
mod choices;
mod companion;
mod connect;
mod drawing;
mod engine;
mod hearing;
mod helping;
mod home;
mod journal;
mod listening;
mod own_key;
mod permissions;
mod settings;
pub(crate) mod star;
mod updating;

slint::include_modules!();

pub use home::start;
