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
    /// The person, or who looks after the computer, does not let programs hear them.
    Blocked,
    Muted,
    /// It is open, but nothing at all comes from it.
    Silent,
    Voice,
    /// The voice does not fit into what is free.
    Memory,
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
    /// Where the microphone is chosen and made louder.
    Sound,
    /// Try to listen again.
    Listen,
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

impl Trouble {
    pub fn new(kind: Kind, detail: impl Into<String>) -> Trouble {
        Trouble { kind, plan: None, service: String::new(), detail: detail.into(), until: None }
    }
    /// It did not say what we waited for.
    pub fn gone(plan: Plan, why: Gone, detail: String) -> Trouble {
        let kind = if why == Gone::Slow { Kind::Slow } else { Kind::Gone };
        Trouble::of(plan, kind, if detail.is_empty() { format!("{why:?}") } else { detail })
    }
    pub fn of(plan: Plan, kind: Kind, detail: impl Into<String>) -> Trouble {
        Trouble { plan: Some(plan), ..Trouble::new(kind, detail) }
    }
    fn who(&self) -> String {
        match self.plan {
            Some(Plan::Claude) => "Claude".into(),
            Some(Plan::ChatGpt) => "ChatGPT".into(),
            _ if !self.service.is_empty() => self.service.clone(),
            _ => "The AI".into(),
        }
    }
    fn program(&self) -> &'static str {
        self.plan.map_or("Its program", program::name)
    }

    /// What happened, and what it means for them.
    pub fn sentence(&self) -> String {
        let (who, program) = (self.who(), self.program());
        match self.kind {
            Kind::Unset => "starfall has no AI to think with yet.".into(),
            Kind::Missing => format!("{program} was not found on this computer."),
            Kind::Broken => format!("{program} is on this computer, but it does not start. A new version may help."),
            Kind::SignedOut => format!("You are signed out of {who}."),
            Kind::NoModel => format!("{who} does not have this model. Choose another one."),
            Kind::Limit => match self.until.and_then(from_now) {
                Some(time) => format!("Your {who} limit is reached. You can go on in {time}."),
                None => format!("Your {who} limit is reached. Try later, or use another AI."),
            },
            Kind::NoCredit => format!("{who} says that your account has no credit left."),
            Kind::Busy => format!("{who} has a problem right now. Try again in a moment."),
            Kind::Offline => format!("{who} could not be reached. Check your internet connection."),
            Kind::LocalOff => format!("{who} does not answer. Open it on this computer, then try again."),
            Kind::BadKey => format!("{who} did not accept your key. Check it, then paste it again."),
            Kind::Long => "This conversation got too long. Trying again starts a new one.".into(),
            Kind::Slow => format!("{who} did not answer in time."),
            Kind::Gone => format!("{who} stopped in the middle of it. Trying again usually helps."),
            Kind::Crashed => "Something went wrong in starfall. It is ready again.".into(),
            Kind::NoMicrophone => "No microphone was found. Connect one, then try again.".into(),
            Kind::Microphone => "The microphone could not be opened. Another program may be using it.".into(),
            Kind::Blocked => "Allow your microphone, so that starfall can hear you.".into(),
            Kind::Muted => "Your microphone is muted. Turn it on, then try again.".into(),
            Kind::Silent => "No sound comes from your microphone. It may be off, or the wrong one is chosen.".into(),
            Kind::Memory => {
                "There is too little free memory for the voice. Close some programs, then try again.".into()
            }
            Kind::Stuck => "A program on your computer does not answer, so starfall still waits for it.".into(),
            Kind::Voice => "The voice part is missing or damaged. Install starfall again to speak to it.".into(),
            Kind::Unsaved => "Your settings could not be saved. They last until you close starfall.".into(),
            Kind::Job => self.detail.clone(),
            Kind::Other => format!("{who} could not answer."),
        }
    }

    pub fn fixes(&self) -> &'static [Fix] {
        use Fix::*;
        match self.kind {
            Kind::Unset | Kind::BadKey | Kind::NoModel => &[Settings],
            Kind::Missing => &[Get, Choose, Settings],
            Kind::Broken => &[Again, Get, Choose],
            Kind::SignedOut => &[SignIn, Settings],
            Kind::Limit | Kind::NoCredit | Kind::Offline | Kind::LocalOff | Kind::Busy => &[Again, Settings],
            Kind::Long => &[Again],
            Kind::Slow | Kind::Other => &[Again, Settings, Details],
            Kind::Gone | Kind::Crashed => &[Again, Details],
            Kind::NoMicrophone | Kind::Microphone | Kind::Silent | Kind::Muted => &[Sound, Listen],
            Kind::Blocked => &[Microphone],
            Kind::Memory => &[Listen],
            Kind::Stuck => &[Again, Restart],
            Kind::Voice => &[Download],
            Kind::Unsaved => &[Details],
            Kind::Job => &[],
        }
    }
    pub fn label(&self, fix: Fix) -> String {
        match fix {
            Fix::SignIn => format!("Sign in to {}", self.program()),
            Fix::Get if self.kind == Kind::Broken => format!("Update {}", self.program()),
            Fix::Get => format!("Get {}", self.program()),
            Fix::Choose => "Choose the program".into(),
            Fix::Again | Fix::Listen => "Try again".into(),
            Fix::Settings => match self.kind {
                Kind::Unset => "Connect an AI",
                Kind::BadKey => "Paste the key",
                Kind::NoModel => "Choose a model",
                _ => "Use another AI",
            }
            .into(),
            Fix::Microphone => "Allow the microphone".into(),
            Fix::Sound => "Sound settings".into(),
            Fix::Download => "Get starfall again".into(),
            Fix::Restart => "Restart starfall".into(),
            Fix::Details => "Copy details".into(),
        }
    }
}

/// What to send to someone who can help. Nothing the person asked for, no key, and not who they are.
pub fn details(t: &Trouble) -> String {
    let used = t.plan.map(|p| format!("{}: {}\n", program::name(p), program::describe(p))).unwrap_or_default();
    let service = if t.service.is_empty() { String::new() } else { format!("service: {}\n", t.service) };
    let (version, system) = (env!("CARGO_PKG_VERSION"), crate::machine::NAME);
    format!("starfall {version}, {system}\n{:?}\n{service}{}", t.kind, without_secrets(&format!("{used}{}", t.detail)))
}
fn without_secrets(text: &str) -> String {
    let home = std::env::home_dir().map(|h| h.to_string_lossy().into_owned()).unwrap_or_default();
    // Inside JSON each backslash is written twice.
    let text =
        if home.is_empty() { text.into() } else { text.replace(&home.replace('\\', "\\\\"), "~").replace(&home, "~") };
    let secret =
        |w: &str| w.contains("sk-") || w.contains('@') || w.chars().filter(|c| c.is_alphanumeric()).count() > 48;
    let words = text.split_inclusive([' ', '\n', '"', ',']);
    words.map(|w| if secret(w) { "… " } else { w }).collect()
}

/// "2 h 10 min". Nothing, if it is over already.
fn from_now(until: u64) -> Option<String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let minutes = until.checked_sub(now)?.div_ceil(60).max(1);
    Some(match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, m) => format!("{m} min"),
        (0, h, m) => format!("{h} h {m} min"),
        (1, h, _) => format!("1 day {h} h"),
        (d, h, _) => format!("{d} days {h} h"),
    })
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.sentence())
    }
}
/// Said about the job itself, in words for the person.
impl From<String> for Trouble {
    fn from(words: String) -> Trouble {
        Trouble::new(Kind::Job, words)
    }
}
impl From<&str> for Trouble {
    fn from(words: &str) -> Trouble {
        words.to_string().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 26] = [
        Kind::Unset,
        Kind::Missing,
        Kind::Broken,
        Kind::SignedOut,
        Kind::NoModel,
        Kind::Limit,
        Kind::NoCredit,
        Kind::Busy,
        Kind::Offline,
        Kind::LocalOff,
        Kind::BadKey,
        Kind::Long,
        Kind::Slow,
        Kind::Gone,
        Kind::Crashed,
        Kind::NoMicrophone,
        Kind::Microphone,
        Kind::Blocked,
        Kind::Muted,
        Kind::Silent,
        Kind::Memory,
        Kind::Stuck,
        Kind::Voice,
        Kind::Unsaved,
        Kind::Job,
        Kind::Other,
    ];

    #[test]
    fn every_trouble_has_a_way_out_and_never_shows_its_cause() {
        for kind in ALL.into_iter().filter(|k| *k != Kind::Job) {
            let t = Trouble::of(Plan::ChatGpt, kind, "os error 5 at C:\\x");
            assert!(!t.fixes().is_empty(), "{kind:?} is a dead end");
            assert!(!t.sentence().contains("os error"), "{kind:?} shows its cause");
            assert!(t.sentence().ends_with('.') && t.fixes().iter().all(|f| !t.label(*f).is_empty()));
        }
    }
    #[test]
    fn details_carry_no_secrets() {
        let home = std::env::home_dir().unwrap();
        let said = without_secrets(&format!("{}\\x key sk-abc123 of me@x.org", home.display()));
        assert_eq!(said, "~\\x key … of … ");
    }
    #[test]
    fn a_limit_says_when_it_ends() {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(from_now(now + 7800).unwrap(), "2 h 10 min");
        assert_eq!(from_now(now + 20).unwrap(), "1 min");
        assert_eq!(from_now(now - 5), None);
    }
}
