//! What a window is made of, as a Mac describes it: the same words for every program.
mod element;
mod ends;
mod reach;
mod read;
mod wake;
mod words;

pub(crate) use element::Element;
pub use read::Reader;

/// Programs announce most changes here, not all. So a reading counts for a moment only.
pub(crate) const TRUST: std::time::Duration = std::time::Duration::from_millis(250);

/// How long after an action a window may still show what it was before.
pub(crate) const LATE: std::time::Duration = std::time::Duration::from_millis(100);

/// How long after an action that seems to have done nothing it may still turn out to have. Programs animate first and tell afterwards.
pub(crate) const PATIENCE: std::time::Duration = std::time::Duration::from_millis(450);
