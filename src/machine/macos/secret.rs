//! Keys are kept in the person's keychain. The settings only say that there is one.
use security_framework::passwords::{get_generic_password, set_generic_password};

const SERVICE: &str = if cfg!(test) { "starfall test" } else { "starfall" };
const THERE: &str = "in the keychain";

/// Tests run at the same time, so each has one of its own.
fn account() -> String {
    let test = std::thread::current().name().filter(|_| cfg!(test)).unwrap_or_default().to_string();
    format!("own key{test}")
}

fn kept() -> Option<String> {
    String::from_utf8(get_generic_password(SERVICE, &account()).ok()?).ok()
}

pub fn lock(secret: &str) -> Option<String> {
    if secret.is_empty() {
        return Some(String::new());
    }
    if kept().as_deref() != Some(secret) {
        set_generic_password(SERVICE, &account(), secret.as_bytes()).ok()?
    }
    Some(THERE.into())
}

pub fn unlock(text: &str) -> Option<String> {
    if text == THERE {
        kept()
    } else {
        Some(String::new())
    }
}

fn agents() -> String {
    account().replace("own key", "agents")
}
/// The person's agents, all in one text.
pub fn lock_all(text: &str) -> Option<String> {
    set_generic_password(SERVICE, &agents(), text.as_bytes()).ok()?;
    Some(THERE.into())
}
pub fn unlock_all(text: &str) -> Option<String> {
    let kept = || String::from_utf8(get_generic_password(SERVICE, &agents()).ok()?).ok();
    (text == THERE).then(kept)?
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_key_comes_back_and_is_not_readable_meanwhile() {
        let locked = super::lock("sk-secret").unwrap();
        assert!(!locked.contains("secret"));
        assert_eq!(super::unlock(&locked).as_deref(), Some("sk-secret"));
    }
}
