//! Noticing the person's own hand and what programs change. What we send carries our mark: anything without it is
//! the person's own.
use super::ax::{allowed, Ax};
use super::pointer::OURS;
use crate::hand::person;
use crate::machine::until;
use objc2_application_services::{AXError, AXObserver, AXUIElement};
use objc2_core_foundation::{kCFRunLoopCommonModes, CFMachPort, CFRetained, CFRunLoop, CFString};
use objc2_core_graphics::*;
use std::collections::HashSet;
use std::ffi::c_void;
use std::ptr::{null_mut, NonNull};
use std::sync::atomic::{AtomicPtr, Ordering::SeqCst};
use std::sync::{LazyLock, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

static START: LazyLock<Instant> = LazyLock::new(Instant::now);
/// The thread that waits for events, once it does.
static LOOP: OnceLock<Loop> = OnceLock::new();
static TAP: AtomicPtr<CFMachPort> = AtomicPtr::new(null_mut());

struct Loop(CFRetained<CFRunLoop>);
// Adding to the loop of another thread is allowed.
unsafe impl Send for Loop {}
unsafe impl Sync for Loop {}

/// Milliseconds, counted from well before the start, so that "never" is long ago.
pub fn now() -> u64 {
    600_000 + START.elapsed().as_millis() as u64
}

const ESCAPE: i64 = 53;

unsafe extern "C-unwind" fn on_input(
    _: CGEventTapProxy,
    what: CGEventType,
    event: NonNull<CGEvent>,
    _: *mut c_void,
) -> *mut CGEvent {
    let (e, pass) = (Some(event.as_ref()), event.as_ptr());
    if what == CGEventType::TapDisabledByTimeout || what == CGEventType::TapDisabledByUserInput {
        if let Some(tap) = TAP.load(SeqCst).as_ref() {
            CGEvent::tap_enable(tap, true)
        }
        return pass;
    }
    if CGEvent::integer_value_field(e, CGEventField::EventSourceUserData) == OURS {
        return pass;
    }
    let swallow = match what {
        CGEventType::KeyDown => {
            person::used_key(CGEvent::integer_value_field(e, CGEventField::KeyboardEventKeycode) == ESCAPE)
        }
        _ => {
            person::used_mouse(what == CGEventType::MouseMoved);
            false
        }
    };
    if swallow {
        null_mut()
    } else {
        pass
    }
}

fn listen() -> Option<()> {
    use CGEventType as T;
    let wanted = [
        T::KeyDown,
        T::MouseMoved,
        T::LeftMouseDown,
        T::RightMouseDown,
        T::OtherMouseDown,
        T::LeftMouseDragged,
        T::RightMouseDragged,
        T::ScrollWheel,
    ];
    let mask = wanted.iter().fold(0u64, |m, t| m | 1 << t.0);
    let (at, first) = (CGEventTapLocation::SessionEventTap, CGEventTapPlacement::HeadInsertEventTap);
    let tap = unsafe { CGEvent::tap_create(at, first, CGEventTapOptions::Default, mask, Some(on_input), null_mut()) }?;
    let source = CFMachPort::new_run_loop_source(None, Some(&tap), 0)?;
    let here = CFRunLoop::current()?;
    here.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    CGEvent::tap_enable(&tap, true);
    // Kept for good: it is asked to go on whenever the system pauses it.
    TAP.store(CFRetained::into_raw(tap).as_ptr(), SeqCst);
    let _ = LOOP.set(Loop(here));
    Some(())
}

/// Starts watching, as soon as the person has allowed it. Until then nothing can be driven either.
pub fn watch() -> bool {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        LazyLock::force(&START);
        std::thread::spawn(|| {
            while !allowed() || listen().is_none() {
                std::thread::sleep(Duration::from_millis(300))
            }
            CFRunLoop::run()
        });
    });
    until(600, || !allowed() || are_set());
    true
}

/// Is the person's hand being noticed?
pub fn are_set() -> bool {
    LOOP.get().is_some()
}

unsafe extern "C-unwind" fn on_change(
    _: NonNull<AXObserver>,
    _: NonNull<AXUIElement>,
    _: NonNull<CFString>,
    of: *mut c_void,
) {
    person::changed(of as usize as u32)
}

const CHANGES: [&str; 14] = [
    "AXValueChanged",
    "AXUIElementDestroyed",
    "AXCreated",
    "AXFocusedUIElementChanged",
    "AXFocusedWindowChanged",
    "AXWindowCreated",
    "AXMenuOpened",
    "AXMenuClosed",
    "AXTitleChanged",
    "AXLayoutChanged",
    "AXRowCountChanged",
    "AXSelectedRowsChanged",
    "AXSelectedChildrenChanged",
    "AXLoadComplete",
];

/// A program only tells of its changes to those who asked it to.
pub fn follow(pid: u32) {
    static FOLLOWED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
    let Some(here) = LOOP.get().filter(|_| pid != 0) else { return };
    if !FOLLOWED.lock().unwrap().get_or_insert_default().insert(pid) {
        return;
    }
    let mut observer: *mut AXObserver = null_mut();
    unsafe {
        let e = AXObserver::create(pid as i32, Some(on_change), NonNull::from(&mut observer));
        let Some(observer) = NonNull::new(observer).filter(|_| e == AXError::Success) else { return };
        // Kept for as long as we run.
        let observer = observer.as_ref();
        let program = Ax::program(pid);
        for change in CHANGES {
            observer.add_notification(&program.0, &CFString::from_static_str(change), pid as usize as *mut c_void);
        }
        here.0.add_source(Some(&observer.run_loop_source()), kCFRunLoopCommonModes)
    }
}
