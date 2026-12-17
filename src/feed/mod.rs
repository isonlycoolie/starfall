//! The feed: what a window is, as states. The system describes every program in the same words.
mod control;
mod describe;
mod find;
mod known;
mod page;
mod tell;
mod watch;

pub use crate::machine::feed::Reader;
pub(crate) use control::worth_telling;
pub use control::{middle, Control, Kind};
pub(crate) use describe::cut;
pub use describe::is_surface;
pub use find::alternatives;
pub use known::Known;
pub use watch::{Reading, Watch};
