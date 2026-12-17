//! The one shortcut that opens starfall from anywhere.
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

pub const NAME: &str = "Control  Shift  Space";

#[repr(C)]
struct Kind {
    class: u32,
    kind: u32,
}
#[repr(C)]
struct Id {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        call: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
        count: usize,
        kinds: *const Kind,
        with: *mut c_void,
        handler: *mut *mut c_void,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        with: u32,
        id: Id,
        target: *mut c_void,
        options: u32,
        key: *mut *mut c_void,
    ) -> i32;
}

const SPACE: u32 = 49;
const SHIFT: u32 = 1 << 9;
const CONTROL: u32 = 1 << 12;

static PRESSED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

extern "C" fn on_key(_: *mut c_void, _: *mut c_void, _: *mut c_void) -> i32 {
    if let Some(pressed) = PRESSED.get() {
        pressed()
    }
    0
}

/// Calls `pressed` each time. Does nothing if another program holds the shortcut; the menu bar still opens us.
pub fn listen(pressed: impl Fn() + Send + Sync + 'static) {
    let _ = PRESSED.set(Box::new(pressed));
    let pressed = Kind { class: u32::from_be_bytes(*b"keyb"), kind: 5 };
    let (mut handler, mut key) = (null_mut(), null_mut());
    unsafe {
        let us = GetApplicationEventTarget();
        InstallEventHandler(us, on_key, 1, &pressed, null::<c_void>() as *mut c_void, &mut handler);
        let id = Id { signature: u32::from_be_bytes(*b"star"), id: 1 };
        RegisterEventHotKey(SPACE, SHIFT | CONTROL, id, us, 0, &mut key);
    }
}
