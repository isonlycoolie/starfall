//! The windows: the conversation, settings, the bubble, the tray and the star.
mod agents;
mod apart;
mod bubble;
mod choices;
mod click;
mod connect;
mod drawing;
mod engine;
mod form;
mod hearing;
mod helping;
mod home;
mod journal;
mod listening;
mod over;
mod own_key;
mod past;
mod permissions;
mod plan;
mod schedule;
mod send_off;
mod settings;
mod shape;
mod spending;
pub(crate) mod star;
mod talk;
mod telling;
mod updating;

slint::include_modules!();

pub use home::start;
use talk::words_of;
