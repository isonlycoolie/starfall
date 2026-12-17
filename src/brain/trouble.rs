//! What can go wrong, and what the person can do about it. What they read about it stands here and nowhere else.
use super::{program, wait::Gone, Plan};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// No AI was chosen, or what it needs was never filled in.
    Unset,
    /// Its program is not on this computer.
    Missing,
    /// The program is there but does not work.
    Broken,
    SignedOut,
    /// The plan or the service does not have this model.
    NoModel,
    Limit,
    NoCredit,
    /// The service has a problem of its own.
    Busy,
    Offline,
    /// A model on this computer, whose program is not running.
    LocalOff,
    BadKey,
    /// The conversation does not fit into it any more.
    Long,
    Slow,
    /// It ended while it was needed.
    Gone,
    /// Something in starfall itself broke.
    Crashed,
    NoMicrophone,
    Microphone,
    /// It is open, but nothing at all comes from it.
    Silent,
    Voice,
    /// The last thing is still being ended, since a program does not answer.
    Stuck,
    /// What the person chose could not be written down.
    Unsaved,
    /// The job did not work out. The detail says why, in words for the person.
    Job,
    Other,
}

impl Kind {
    /// What an answer of the service means for a plan. Nothing at all came if there is no number.
    pub fn of_status(status: Option<u64>) -> Kind {
        match status {
            None => Kind::Offline,
            Some(401) => Kind::SignedOut,
            Some(402) => Kind::NoCredit,
            Some(404) => Kind::NoModel,
            Some(429) => Kind::Limit,
            Some(500..) => Kind::Busy,
            Some(_) => Kind::Other,
        }
    }
}

/// A button that helps.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fix {
    SignIn,
    Get,
    /// Show starfall where the program is.
    Choose,
    Again,
    Settings,
    Microphone,
    Download,
    /// Start starfall again.
    Restart,
    /// What happened, to send to someone who can help.
    Details,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Trouble {
    pub kind: Kind,
    /// The AI it is about.
    pub plan: Option<Plan>,
    /// The service, for a person's own key.
    pub service: String,
    /// The exact cause. Shown only for a job, and copied with the details.
    pub detail: String,
    /// When a limit ends, in seconds since 1970.
    pub until: Option<u64>,
}

