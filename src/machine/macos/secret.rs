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

/// What they asked before is too much for the keychain, and the system would ask for their password after every
/// update. So the file is locked, and its key lies beside it where only this person can read it.
mod sealed {
    use super::super::run::keeps;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;

    const KEY: usize = 32;
    const START: usize = 16;
    const PROOF: usize = 32;
    const LOCKS: u32 = 0;
    const OPENS: u32 = 1;
    const AES: u32 = 0;
    const FILLED: u32 = 1;
    const SHA256: u32 = 2;

    // Both are part of the system itself.
    extern "C" {
        fn arc4random_buf(to: *mut c_void, size: usize);
        fn CCCrypt(
            what: u32,
            how: u32,
            options: u32,
            key: *const u8,
            key_size: usize,
            start: *const u8,
            from: *const u8,
            from_size: usize,
            to: *mut u8,
            to_size: usize,
            done: *mut usize,
        ) -> i32;
        fn CCHmac(how: u32, key: *const u8, key_size: usize, of: *const u8, size: usize, to: *mut u8);
    }

    fn random<const N: usize>() -> [u8; N] {
        let mut b = [0; N];
        unsafe { arc4random_buf(b.as_mut_ptr().cast(), N) };
        b
    }
    /// One half locks, the other proves that nobody changed it.
    fn key() -> Option<[u8; 2 * KEY]> {
        let file = keeps()?.join("starfall").join(if cfg!(test) { "history test.key" } else { "history.key" });
        if let Some(key) = std::fs::read(&file).ok().and_then(|k| k.try_into().ok()) {
            return Some(key);
        }
        std::fs::create_dir_all(file.parent()?).ok()?;
        let key = random();
        let _ = std::fs::remove_file(&file);
        let mut new = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&file).ok()?;
        new.write_all(&key).ok()?;
        Some(key)
    }
    fn crypt(what: u32, key: &[u8], start: &[u8], from: &[u8]) -> Option<Vec<u8>> {
        let (mut to, mut done) = (vec![0; from.len() + START], 0);
        let ended = unsafe {
            let (k, s, f) = (key.as_ptr(), start.as_ptr(), from.as_ptr());
            CCCrypt(what, AES, FILLED, k, KEY, s, f, from.len(), to.as_mut_ptr(), to.len(), &mut done)
        };
        to.truncate(done);
        (ended == 0).then_some(to)
    }
    fn proof(key: &[u8], of: &[u8]) -> [u8; PROOF] {
        let mut b = [0; PROOF];
        unsafe { CCHmac(SHA256, key.as_ptr(), KEY, of.as_ptr(), of.len(), b.as_mut_ptr()) };
        b
    }
    pub fn seal(text: &str) -> Option<String> {
        let (key, start) = (key()?, random::<START>());
        let mut all = start.to_vec();
        all.extend(crypt(LOCKS, &key[..KEY], &start, text.as_bytes())?);
        all.extend(proof(&key[KEY..], &all));
        Some(STANDARD.encode(all))
    }
    pub fn unseal(text: &str) -> Option<String> {
        let (key, all) = (key()?, STANDARD.decode(text).ok()?);
        let (locked, told) = all.split_at_checked(all.len().checked_sub(PROOF)?)?;
        let same = proof(&key[KEY..], locked).iter().zip(told).fold(0, |a, (x, y)| a | (x ^ y)) == 0;
        let (start, from) = locked.split_at_checked(START).filter(|_| same)?;
        String::from_utf8(crypt(OPENS, &key[..KEY], start, from)?).ok()
    }
}
pub use sealed::{seal, unseal};

#[cfg(test)]
mod tests {
    #[test]
    fn what_was_sealed_opens_only_unchanged() {
        let sealed = super::seal("Asha asked for bread").unwrap();
        assert!(!sealed.contains("Asha"));
        assert_eq!(super::unseal(&sealed).as_deref(), Some("Asha asked for bread"));
        let other = if sealed.starts_with('A') { "B" } else { "A" };
        assert_eq!(super::unseal(&format!("{other}{}", &sealed[1..])), None);
    }
    #[test]
    fn a_key_comes_back_and_is_not_readable_meanwhile() {
        let locked = super::lock("sk-secret").unwrap();
        assert!(!locked.contains("secret"));
        assert_eq!(super::unlock(&locked).as_deref(), Some("sk-secret"));
    }
}
