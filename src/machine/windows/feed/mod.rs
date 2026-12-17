//! What a window is made of, as Windows describes it: the same words for every program.
mod element;
mod reach;
mod read;

pub(crate) use element::Element;
pub use read::Reader;

/// Windows announces every change, so a reading holds until it does.
pub(crate) const TRUST: std::time::Duration = std::time::Duration::MAX;

/// How long after an action a window may still show what it was before.
pub(crate) const LATE: std::time::Duration = std::time::Duration::from_millis(30);
