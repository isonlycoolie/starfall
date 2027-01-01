//! What our windows need from macOS itself: where they stand, how they are dragged, where clicks go through.
use super::desktop::{frame, Window};
use super::{main_thread, pointer, Point, Rect};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, ClassType, MainThreadMarker};
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSObject, NSProcessInfo};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::platform::{Key, WindowEvent};
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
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

/// The Dock takes it from the program.
pub fn show_icon(_: Window) {}
/// A program for the clipboard or for dictation pastes with a V that only says Command is down. That key itself never
/// comes, so a "v" would be written.
pub fn follow_command(w: &slint::Window) {
    w.on_winit_window_event(|w, event| {
        if matches!(event, winit::event::WindowEvent::ModifiersChanged(m) if m.state().super_key()) {
            w.dispatch_event(WindowEvent::KeyPressed { text: Key::Control.into() })
        }
        EventResult::Propagate
    })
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

/// The system itself never opens an app twice.
pub fn is_running() -> bool {
    false
}
pub fn is_open_already(_follows: bool) -> bool {
    false
}
pub fn answer_opened() {}

/// Opening an app that already runs, or pressing it in the Dock, only tells it so.
pub fn when_opened_again(open: impl Fn() + Send + Sync + 'static) {
    let _ = OPEN.set(Box::new(open));
    // After the system has set its own way of answering.
    main_thread::soon(|_| unsafe {
        main_thread::runs();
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
        std::mem::forget(door);
        // The first time there was no window yet to bring forward.
        if let Some(open) = OPEN.get() {
            open()
        }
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

/// Where the window is, in points: from its corner and its size.
fn stands(w: &slint::Window) -> Rect {
    let (at, size) = (w.position().to_logical(w.scale_factor()), w.size().to_logical(w.scale_factor()));
    let (left, top) = (at.x as i32, at.y as i32);
    Rect { left, top, right: left + size.width as i32, bottom: top + size.height as i32 }
}

/// The screen to stand on: where the pointer is, or where the window is already.
fn screen(w: &slint::Window, anew: bool) -> Rect {
    let r = stands(w);
    let middle = Point { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
    free_area(if anew { pointer::at() } else { middle })
}

/// How much room there is, as it is counted in the interface.
pub fn room(w: &slint::Window, anew: bool) -> (f32, f32) {
    let area = screen(w, anew);
    ((area.right - area.left) as f32, (area.bottom - area.top) as f32)
}

/// In the middle of the screen, or where the person put it. Never beyond the edges, and its top is always in reach.
pub fn stand(w: &slint::Window, width: f32, height: f32, anew: bool, middle: bool) {
    let (area, at) = (screen(w, anew), stands(w));
    let (wide, tall) = (width as i32, height as i32);
    let (x, y) = if middle {
        ((area.left + area.right - wide) / 2, (area.top + area.bottom - tall) / 2)
    } else {
        (at.left, at.top)
    };
    let (x, y) = (x.min(area.right - wide).max(area.left), y.min(area.bottom - tall).max(area.top));
    w.set_position(LogicalPosition::new(x as f32, y as f32));
}

/// At the bottom edge, or where the person put it, as long as that is still on a screen. What one takes it by is so
/// far above its lower edge.
pub fn place(w: &slint::Window, (width, height): (f32, f32), grip: f32, wanted: Option<(i32, i32)>) {
    let (wide, high) = (width as i32, height as i32);
    let middle = wanted.map(|(x, y)| Point { x: x + wide / 2, y: y + high - grip as i32 });
    let area = free_area(middle.unwrap_or_else(pointer::at));
    let on_screen = |p: &Point| area.holds(*p);
    let (x, y) = match wanted {
        Some(at) if middle.as_ref().is_some_and(on_screen) => at,
        _ => ((area.left + area.right - wide) / 2, area.bottom - high),
    };
    w.set_position(LogicalPosition::new(x as f32, y as f32));
}

/// The part of the screen where this is that the menu bar and the Dock leave free. Without one, where the pointer is.
pub fn free(at: Option<Rect>) -> Rect {
    free_area(at.map_or_else(pointer::at, |r| Point { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }))
}
/// Moves our window so that it fills this. Gives back its size, as it is counted in the interface.
pub fn fill(w: &slint::Window, r: Rect) -> (f32, f32) {
    w.set_position(LogicalPosition::new(r.left as f32, r.top as f32));
    ((r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

/// Where a place in the window is on the desktop. Everything there is counted in points, as in the interface.
pub fn spot(w: &slint::Window, x: f32, y: f32) -> (Point, f32) {
    let at = stands(w);
    (Point { x: at.left + x.round() as i32, y: at.top + y.round() as i32 }, 1.0)
}

/// Is it put away into the Dock? The system itself is asked, as it is also brought back there.
pub fn is_away(w: Window) -> bool {
    MainThreadMarker::new().and_then(|here| ours(w, here)).is_some_and(|w| w.isMiniaturized())
}

/// Only in the trials: what the window is drawn on, and if wanted never more than eight bits a colour.
pub fn eight_bits(w: Window, set: bool) -> String {
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSString;
    let Some(w) = MainThreadMarker::new().and_then(|here| ours(w, here)) else { return String::new() };
    fn layers(l: &AnyObject, set: bool, deep: usize, said: &mut String) {
        unsafe {
            if set {
                let _: () = msg_send![l, setContentsFormat: &*NSString::from_str("RGBA8")];
            }
            let format: Option<Retained<NSString>> = msg_send![l, contentsFormat];
            let contents: Option<Retained<AnyObject>> = msg_send![l, contents];
            let contents = contents.map(|c| {
                let d: Retained<NSString> = msg_send![&c, description];
                d.to_string().chars().take(200).collect::<String>()
            });
            *said += &format!(
                " {}{}:{:?}:{:?}",
                ">".repeat(deep),
                l.class().name().to_string_lossy(),
                format.map(|f| f.to_string()),
                contents
            );
            let inside: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = msg_send![l, sublayers];
            if let Some(all) = inside.filter(|_| deep < 5) {
                all.iter().for_each(|l| layers(&l, set, deep + 1, said))
            }
        }
    }
    unsafe {
        if set {
            // 24 bits for red, green and blue together.
            let _: () = msg_send![&w, setDepthLimit: 520i32];
        }
        let depth: i32 = msg_send![&w, depthLimit];
        let mut said = format!("depth {depth}");
        if let Some(view) = w.contentView() {
            let l: Option<Retained<AnyObject>> = msg_send![&view, layer];
            if let Some(l) = l {
                layers(&l, set, 0, &mut said)
            }
        }
        said
    }
}

/// From macOS 26 a window that stands still may lose what it is drawn on, and then shows stripes or nothing until it gets
/// another size.
pub fn loses_surface() -> bool {
    NSProcessInfo::processInfo().operatingSystemVersion().majorVersion >= 26
}

/// The person asked the system to keep still.
pub fn calm() -> bool {
    unsafe { msg_send![&NSWorkspace::sharedWorkspace(), accessibilityDisplayShouldReduceMotion] }
}

pub fn corner(w: Window) -> (i32, i32) {
    let f = frame(w);
    (f.left, f.top)
}

pub fn bring_forward(w: Window) {
    let Some(here) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(here);
    #[allow(deprecated)] // the one that replaces it waits for the program in front to agree
    app.activateIgnoringOtherApps(true);
    if let Some(w) = ours(w, here) {
        w.makeKeyAndOrderFront(None)
    }
}

/// What they type goes here when another window of ours closes. Never takes the keyboard from another program.
pub fn take_over(w: Window) {
    let Some(here) = MainThreadMarker::new() else { return };
    if NSApplication::sharedApplication(here).isActive() {
        if let Some(w) = ours(w, here) {
            w.makeKeyWindow()
        }
    }
}

/// How the mark on the screen is being used.
#[derive(Default)]
struct Mark {
    window: Cell<Window>,
    /// The only parts of it that take clicks, from its top left corner.
    parts: Cell<[Rect; 2]>,
    /// While it is dragged: from its corner to the pointer.
    grip: Cell<Option<(f64, f64)>>,
    watching: RefCell<Vec<Retained<objc2::runtime::AnyObject>>>,
}
thread_local!(static MARK: Mark = Mark::default());
/// While the hand works, its clicks must reach what is under us.
static THROUGH: AtomicBool = AtomicBool::new(false);

/// Moves with the pointer until the button is up.
pub fn drag(w: Window) {
    let Some(here) = MainThreadMarker::new() else { return };
    let Some(window) = ours(w, here) else { return };
    let (at, corner) = (NSEvent::mouseLocation(), window.frame().origin);
    MARK.with(|m| {
        m.grip.set(Some((at.x - corner.x, at.y - corner.y)));
        if m.window.get() != w {
            // The large window moves by itself.
            m.grip.set(None);
            if let Some(e) = NSApplication::sharedApplication(here).currentEvent() {
                window.performWindowDragWithEvent(&e)
            }
        }
    });
    watch_pointer()
}
/// True once the button is up again.
pub fn drag_is_over(_w: Window) -> bool {
    let over = NSEvent::pressedMouseButtons() & 1 == 0;
    if over {
        MARK.with(|m| m.grip.set(None))
    }
    over
}

pub fn let_clicks_through(w: Window, through: bool) {
    if w == 0 {
        return;
    }
    THROUGH.store(through, SeqCst);
    main_thread::now(move |here| {
        if let Some(w) = ours(w, here) {
            w.setIgnoresMouseEvents(through)
        }
        if !through {
            follow_pointer()
        }
    })
}

/// Only these parts of the window take clicks; around them they go to what is below. They are in pixels.
pub fn only(w: Window, parts: [Rect; 2]) {
    let Some(here) = MainThreadMarker::new() else { return };
    let scale = ours(w, here).map_or(1.0, |w| w.backingScaleFactor());
    let point = |v: i32| (v as f64 / scale).round() as i32;
    let part =
        |r: Rect| Rect { left: point(r.left), top: point(r.top), right: point(r.right), bottom: point(r.bottom) };
    MARK.with(|m| {
        m.window.set(w);
        m.parts.set(parts.map(part))
    });
    watch_pointer();
    follow_pointer()
}

/// A window here takes the clicks of all of its area or of none, so that changes as the pointer comes and goes.
fn follow_pointer() {
    let Some(here) = MainThreadMarker::new() else { return };
    MARK.with(|m| {
        let Some(w) = ours(m.window.get(), here) else { return };
        let (at, f) = (NSEvent::mouseLocation(), w.frame());
        if let Some((x, y)) = m.grip.get() {
            return w.setFrameOrigin(CGPoint::new(at.x - x, at.y - y));
        }
        let inside = Point { x: (at.x - f.origin.x) as i32, y: (f.origin.y + f.size.height - at.y) as i32 };
        let takes = m.parts.get().iter().any(|p| p.holds(inside)) && !THROUGH.load(SeqCst);
        if w.ignoresMouseEvents() == takes {
            w.setIgnoresMouseEvents(!takes)
        }
    })
}

fn watch_pointer() {
    MARK.with(|m| {
        let mut watching = m.watching.borrow_mut();
        if !watching.is_empty() {
            return;
        }
        let moves = NSEventMask::MouseMoved | NSEventMask::LeftMouseDragged;
        // One hears of it while the pointer is over others, the other while it is over us.
        let outside = RcBlock::new(|_: NonNull<NSEvent>| follow_pointer());
        let inside = RcBlock::new(|e: NonNull<NSEvent>| {
            follow_pointer();
            e.as_ptr()
        });
        watching.extend(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(moves, &outside));
        watching.extend(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(moves, &inside) });
    })
}

/// Stays above everything on every desktop, and never takes the keyboard by appearing.
pub fn be_a_tool(w: Window) {
    let Some(here) = MainThreadMarker::new() else { return };
    let Some(w) = ours(w, here) else { return };
    w.setLevel(NSStatusWindowLevel);
    w.setHidesOnDeactivate(false);
    w.setHasShadow(false);
    w.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    let _: () = unsafe { msg_send![&w, setAcceptsMouseMovedEvents: true] };
}
