//! Waiting for an AI, but never forever, and never longer than the person wants.
use super::trouble::Kind;
use crate::hand::person;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// How often to look whether the person stopped it.
const LOOK: Duration = Duration::from_millis(50);
/// To say the first word about itself. A virus scanner may read a new program through first.
pub const START: Duration = Duration::from_secs(45);
/// Without any sign of life while it thinks.
pub const THINK: Duration = Duration::from_secs(180);

/// Both programs go on trying when nothing answers: Claude Code for minutes, Codex for as long as it takes.
/// The person should hear of it sooner.
const TRY: Duration = Duration::from_secs(15);

#[derive(Default)]
pub struct Patience(Option<Instant>);

impl Patience {
    /// It failed and tries again. True if that is enough.
    pub fn ends(&mut self, kind: Kind) -> bool {
        // It may renew an old login once. After that, trying again does not sign anyone in.
        let before = self.0.is_some();
        self.0.get_or_insert_with(Instant::now).elapsed() > TRY || (before && kind == Kind::SignedOut)
    }
    /// It got through.
    pub fn renew(&mut self) {
        self.0 = None
    }
}

/// Why nothing came.
#[derive(PartialEq, Debug)]
pub enum Gone {
    Slow,
    /// The person stopped it.
    Left,
    Ended,
}

/// The next thing that comes. `heeds`: the person can end the wait.
pub fn next<T>(from: &Receiver<T>, limit: Duration, heeds: bool) -> Result<T, Gone> {
    let began = Instant::now();
    loop {
        match from.recv_timeout(LOOK) {
            Ok(x) => return Ok(x),
            Err(RecvTimeoutError::Disconnected) => return Err(Gone::Ended),
            Err(RecvTimeoutError::Timeout) if heeds && person::gave_up() => return Err(Gone::Left),
            Err(RecvTimeoutError::Timeout) if began.elapsed() > limit => return Err(Gone::Slow),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_may_be_renewed_once() {
        let mut p = Patience::default();
        assert!(!p.ends(Kind::SignedOut) && p.ends(Kind::SignedOut));
        p.renew();
        assert!(!p.ends(Kind::Offline) && !p.ends(Kind::Offline));
    }
    #[test]
    fn nobody_waits_forever() {
        let (send, from) = std::sync::mpsc::channel();
        assert_eq!(next(&from, Duration::from_millis(80), false), Err::<u8, _>(Gone::Slow));
        send.send(1).unwrap();
        drop(send);
        assert_eq!(next(&from, START, false), Ok(1));
        assert_eq!(next(&from, START, false), Err(Gone::Ended));
    }
}
