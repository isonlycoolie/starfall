//! The crew: workers that think side by side and share one hand.
mod act;
mod action;
mod aim;
mod calm;
mod change;
mod consent;
mod direct;
mod ends;
mod fast;
mod gone;
mod high;
mod hold;
mod kept;
mod later;
mod lesson;
mod long;
mod pace;
mod path;
mod pay;
mod plan;
mod prove;
mod reflex;
mod role;
mod see;
mod session;
mod stream;
mod sure;
mod teach;
mod team;
mod track;
mod wait;
mod watching;
mod words;
mod worker;

use crate::machine;
use std::sync::LazyLock;

pub use high::allow_admin;
pub use kept::{keep_out, site_of};
pub use role::Role;
pub use session::Session;
pub use teach::Shown;
pub use team::{Event, Mail, Outcome, Question, Report};

/// What the AI is told about the bridge. No program is named in it.
pub static RULES: LazyLock<String> = LazyLock::new(|| format!("{}{}", include_str!("rules.txt"), machine::RULES));
