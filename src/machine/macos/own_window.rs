//! What our windows need from macOS itself: where they stand, how they are dragged, where clicks go through.
use super::desktop::{frame, Window};
use super::{main_thread, pointer, Point, Rect};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, ClassType, MainThreadMarker};
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSObject};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::LogicalPosition;
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::OnceLock;

pub fn handle(w: &slint::Window) -> Option<Window> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::AppKit(h) => {
            let view: &NSView = unsafe { h.ns_view.cast().as_ref() };
            Some(view.window()?.windowNumber()).filter(|n| *n > 0)
        }
        _ => None,
    }
}

static OPEN: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "StarfallDoor"]
    struct Door;
    impl Door {
        #[unsafe(method(opened:with:))]
        fn opened(&self, _: &NSAppleEventDescriptor, _: &NSAppleEventDescriptor) {
            if let Some(open) = OPEN.get() {
                open()
            }
        }
    }
);

/// Opening an app that already runs, or pressing it in the Dock, only tells it so.
pub fn when_opened_again(open: impl Fn() + Send + Sync + 'static) {
    let _ = OPEN.set(Box::new(open));
    // After the system has set its own way of answering.
    main_thread::soon(|_| unsafe {
        let door: Retained<Door> = msg_send![Door::class(), new];
        let manager = NSAppleEventManager::sharedAppleEventManager();
        let (class, again) = (u32::from_be_bytes(*b"aevt"), u32::from_be_bytes(*b"rapp"));
        let _: () = msg_send![
            &manager,
            setEventHandler: &*door,
            andSelector: sel!(opened:with:),
            forEventClass: class,
            andEventID: again
        ];
        // It is needed for as long as we run.
        std::mem::forget(door)
    })
}

fn ours(w: Window, here: MainThreadMarker) -> Option<Retained<NSWindow>> {
    NSApplication::sharedApplication(here).windowWithWindowNumber(w)
}

/// The height of the main screen: windows count from its bottom, everything else from its top.
fn tall(here: MainThreadMarker) -> f64 {
    NSScreen::screens(here).iter().next().map_or(0.0, |s| s.frame().size.height)
}

fn downwards(r: CGRect, here: MainThreadMarker) -> Rect {
    let top = tall(here) - r.origin.y - r.size.height;
    CGRect::new(CGPoint::new(r.origin.x, top), r.size).into()
}

/// The part of the screen at this point that the menu bar and the Dock leave free.
fn free_area(at: Point) -> Rect {
    let Some(here) = MainThreadMarker::new() else { return Rect::default() };
    let screens = NSScreen::screens(here);
    let there = screens.iter().find(|s| downwards(s.frame(), here).holds(at)).or_else(|| screens.iter().next());
    there.map(|s| downwards(s.visibleFrame(), here)).unwrap_or_default()
}

/// In the middle of the screen the pointer is on. `width` and `height` as they are in the interface.
pub fn centre(w: &slint::Window, width: f32, height: f32) {
    let area = free_area(pointer::at());
    let x = (area.left + area.right) as f32 / 2.0 - width / 2.0;
    w.set_position(LogicalPosition::new(x, (area.top + area.bottom) as f32 / 2.0 - height / 2.0));
}

/// At the bottom edge, or where the person put it, as long as that is still on a screen.
pub fn place(w: &slint::Window, width: f32, height: f32, wanted: Option<(i32, i32)>) {
    let (wide, high) = (width as i32, height as i32);
    let middle = wanted.map(|(x, y)| Point { x: x + wide / 2, y: y + high - 52 });
    let area = free_area(middle.unwrap_or_else(pointer::at));
    let on_screen = |p: &Point| Rect { bottom: area.bottom + 30, ..area }.holds(*p);
    let (x, y) = match wanted {
