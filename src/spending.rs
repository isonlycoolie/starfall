//! What the person lets agents spend: one place for the page that sets it and the press that needs it.
use crate::locked::{Found, Locked};
use crate::machine::secret;
use serde_json::Value;
use std::io::{ErrorKind, Result};
use std::sync::{LazyLock, Mutex};

pub use starfall_spending::*;

const FILE: Locked = Locked { name: "spending", lock: secret::seal, unlock: secret::unseal };

struct Kept {
    now: Spending,
    /// It is there, but cannot be opened. Then agents pay nothing, and nothing is written over it.
    closed: bool,
}
static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(|| {
    let found = FILE.file().map_or(Found::Nothing, |f| FILE.read(&f));
    let closed = matches!(found, Found::Closed);
    let now = if let Found::Open(v) = &found { Spending::from(v) } else { Spending::from(&Value::Null) };
    Mutex::new(Kept { now, closed })
});

pub fn now() -> Spending {
    KEPT.lock().unwrap().now.clone()
}
/// What is not written down does not hold, unless it only turns spending off.
pub fn change(how: impl FnOnce(&mut Spending)) -> Result<()> {
    let mut kept = KEPT.lock().unwrap();
    let mut new = kept.now.clone();
    how(&mut new);
    let file = FILE.file().filter(|_| !kept.closed).ok_or(ErrorKind::PermissionDenied.into());
    let written = file.and_then(|f| FILE.write(&f, &new.to_json()));
    if written.is_ok() || !new.on {
        kept.now = new
    }
    written
}
