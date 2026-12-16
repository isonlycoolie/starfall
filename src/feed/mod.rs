//! The feed: what a window is, as states. Windows describes every program in the same words.
mod control;
mod describe;
mod find;
mod known;
mod page;
mod reach;
mod read;
mod tell;
mod watch;

pub use control::{middle, Control, Kind};
pub(crate) use describe::cut;
pub use describe::is_surface;
pub use find::alternatives;
pub use known::Known;
pub use read::Reader;
pub use watch::{Reading, Watch};
