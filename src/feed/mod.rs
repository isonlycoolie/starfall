//! The feed: what a window is, as states. The system describes every program in the same words.
mod control;
mod describe;
mod filling;
mod find;
mod known;
mod limits;
mod page;
mod span;
mod tell;
mod watch;

pub use crate::machine::feed::Reader;
pub(crate) use control::worth_telling;
pub use control::{middle, Control, Found, Kind};
pub use describe::is_surface;
pub(crate) use describe::{as_words, cut, told_name};
pub use filling::Filling;
pub use find::{alternatives, in_menus};
pub use known::Known;
pub(crate) use limits::Limits;
pub(crate) use span::span;
pub use watch::{Reading, Watch};
