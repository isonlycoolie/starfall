//! The window: the conversation, settings, the companion, the tray and the star.
mod choices;
mod companion;
mod engine;
mod home;
mod listening;
mod own_key;
mod secret;
mod settings;
mod shortcut;
mod star;
mod window;

slint::include_modules!();

pub use home::run;
