//! Keys are kept locked with the person's own Windows sign-in: the file is useless to anyone else.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::ffi::c_void;
use windows::core::BOOL;

#[repr(C)]
struct Blob {
    length: u32,
    data: *mut u8,
}

// Declared here because their part of the bindings takes minutes and gigabytes to build.
windows::core::link!("crypt32.dll" "system" fn CryptProtectData(open: *const Blob, about: *const u16, extra: *const Blob, no: *const c_void, ask: *const c_void, flags: u32, locked: *mut Blob) -> BOOL);
windows::core::link!("crypt32.dll" "system" fn CryptUnprotectData(locked: *const Blob, about: *mut *mut u16, extra: *const Blob, no: *const c_void, ask: *const c_void, flags: u32, open: *mut Blob) -> BOOL);
windows::core::link!("kernel32.dll" "system" fn LocalFree(what: *mut c_void) -> *mut c_void);

const NEVER_ASK: u32 = 1;

/// Takes what Windows wrote and gives its memory back.
unsafe fn take(b: Blob) -> Vec<u8> {
    let bytes = std::slice::from_raw_parts(b.data, b.length as usize).to_vec();
    LocalFree(b.data as *mut c_void);
    bytes
}

pub fn lock(secret: &str) -> Option<String> {
    let open = Blob { length: secret.len() as u32, data: secret.as_ptr() as *mut u8 };
    let mut locked = Blob { length: 0, data: std::ptr::null_mut() };
    let no = std::ptr::null();
    unsafe {
        CryptProtectData(&open, std::ptr::null(), std::ptr::null(), no, no, NEVER_ASK, &mut locked)
            .as_bool()
            .then(|| STANDARD.encode(take(locked)))
    }
}

pub fn unlock(text: &str) -> Option<String> {
    let mut bytes = STANDARD.decode(text).ok()?;
    let locked = Blob { length: bytes.len() as u32, data: bytes.as_mut_ptr() };
    let mut open = Blob { length: 0, data: std::ptr::null_mut() };
    let no = std::ptr::null();
    unsafe {
        CryptUnprotectData(&locked, std::ptr::null_mut(), std::ptr::null(), no, no, NEVER_ASK, &mut open)
            .as_bool()
            .then(|| String::from_utf8(take(open)).ok())?
    }
}

/// The person's agents, all in one text.
pub fn lock_all(text: &str) -> Option<String> {
    lock(text)
}
pub fn unlock_all(text: &str) -> Option<String> {
    unlock(text)
}
/// What they asked before, locked the same way.
pub fn seal(text: &str) -> Option<String> {
    lock(text)
}
pub fn unseal(text: &str) -> Option<String> {
    unlock(text)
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
