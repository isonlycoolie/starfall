//! The crew: workers that think side by side and share one hand.
mod act;
mod action;
mod aim;
mod change;
mod consent;
mod direct;
mod hold;
mod pace;
mod long;
mod prove;
mod see;
mod plan;
mod plan;
mod session;
mod team;
mod wait;
mod words;
mod worker;

use crate::machine;
use std::sync::LazyLock;

pub use session::Session;
pub use team::{Event, Mail, Outcome, Report};

/// What the AI is told about the bridge. No program is named in it.
pub static RULES: LazyLock<String> = LazyLock::new(|| format!("{}{}", include_str!("rules.txt"), machine::RULES));
