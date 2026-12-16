//! The window: home, settings, the tray and the star.
mod choices;
mod engine;
mod home;
mod settings;
mod shortcut;
mod star;
mod voice;
mod window;

slint::include_modules!();

pub use home::run;
