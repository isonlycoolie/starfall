//! What a window is made of, as Windows describes it: the same words for every program.
mod element;
mod reach;
mod read;

pub(crate) use element::Element;
pub use read::Reader;

/// Windows announces every change, so a reading holds until it does.
pub(crate) const TRUST: std::time::Duration = std::time::Duration::MAX;
