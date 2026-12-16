//! What the workers of one conversation share.
use super::worker::Worker;
use crate::brain::Pool;
use crate::desktop::{Program, Window};
use crate::hand::{person, Hand};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What happens while a job runs, for whoever shows it.
pub enum Event {
    /// An action begins, in the AI's words.
    Step { worker: usize, line: String },
    /// Something the bridge noticed.
    Note { worker: usize, text: String },
    /// What the AI was told, and how long its first word took.
    Turn { worker: usize, told: String, thought: Duration, read: Duration },
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Done(String),
    /// Only the person can go on from here. Their reply continues the same conversation.
    Asks(String),
    Failed(String),
    Stopped,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Report {
    pub seconds: f64,
    /// Spent waiting for the person to let go of the mouse. Not in `seconds`.
    pub polite: f64,
    pub actions: usize,
    /// What a person's hands would have needed.
    pub by_hand: f64,
    pub turns: usize,
    pub workers: usize,
}

#[derive(Default)]
struct Helpers {
    started: usize,
    answers: Vec<String>,
    report: Report,
}
