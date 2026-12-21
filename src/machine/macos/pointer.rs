//! The pointer, through the system's own event stream.
use super::desktop::{pid, Window};
use super::{ax::Ax, Point};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::*;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Left,
    Right,
}

/// Marks what we send, so it is not taken for the person's hand.
pub(super) const OURS: i64 = 0x5354_4152;
/// A program needs to see the button go down before it goes up.
const PRESSED: Duration = Duration::from_millis(6);
/// Two presses on one spot within this time are one double press.
const TWICE: Duration = Duration::from_millis(450);

static HELD: AtomicBool = AtomicBool::new(false);
static LAST: Mutex<Option<(Instant, Point, i64)>> = Mutex::new(None);

/// Where our events say they come from. Making one takes longer than sending an event, so there is one.
pub(super) fn source() -> Option<&'static CGEventSource> {
    static SOURCE: LazyLock<Option<Source>> = LazyLock::new(|| {
        let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState);
        // What the person did just before must not hold back ours.
        CGEventSource::set_local_events_suppression_interval(source.as_deref(), 0.0);
        source.map(Source)
    });
    SOURCE.as_ref().map(|s| &*s.0)
}
struct Source(CFRetained<CGEventSource>);
// It is only ever read.
unsafe impl Send for Source {}
unsafe impl Sync for Source {}

pub(super) fn post(event: Option<CFRetained<CGEvent>>) -> Result<(), String> {
    let event = event.ok_or("macOS refused the input")?;
    CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, OURS);
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    Ok(())
}

fn mouse(what: CGEventType, at: Point, button: Button, times: i64) -> Result<(), String> {
    let button = if button == Button::Left { CGMouseButton::Left } else { CGMouseButton::Right };
    let event = CGEvent::new_mouse_event(source(), what, at.into(), button);
    CGEvent::set_integer_value_field(event.as_deref(), CGEventField::MouseEventClickState, times);
    // No key of an earlier shortcut is held while we press.
    CGEvent::set_flags(event.as_deref(), CGEventFlags(0));
    post(event)
}

pub fn at() -> Point {
    let p = CGEvent::location(CGEvent::new(None).as_deref());
    Point { x: p.x.round() as i32, y: p.y.round() as i32 }
}

static AT: Mutex<Option<Point>> = Mutex::new(None);

pub fn put(to: Point) -> Result<(), String> {
    *AT.lock().unwrap() = Some(to);
    let dragged = HELD.load(SeqCst);
    mouse(if dragged { CGEventType::LeftMouseDragged } else { CGEventType::MouseMoved }, to, Button::Left, 0)
}

/// Where we last put it: the system may still be on its way there.
fn here() -> Point {
    AT.lock().unwrap().unwrap_or_else(at)
}

/// How many times this spot has now been pressed in a row.
fn count(at: Point) -> i64 {
    let mut last = LAST.lock().unwrap();
    let again = |(when, spot, _): &(Instant, Point, i64)| {
        when.elapsed() < TWICE && (spot.x - at.x).abs() < 4 && (spot.y - at.y).abs() < 4
    };
    let times = last.filter(again).map_or(1, |(_, _, n)| n + 1);
    *last = Some((Instant::now(), at, times));
    times
}

pub fn press(button: Button) -> Result<(), String> {
    let at = here();
    let (down, up) = match button {
        Button::Left => (CGEventType::LeftMouseDown, CGEventType::LeftMouseUp),
        Button::Right => (CGEventType::RightMouseDown, CGEventType::RightMouseUp),
    };
    let times = if button == Button::Left { count(at) } else { 1 };
    mouse(down, at, button, times)?;
    std::thread::sleep(PRESSED);
    mouse(up, at, button, times)
}

/// Moves by so many pixels from wherever it is, as a hand on a mouse does: games that turn the view read only this.
pub fn nudge(dx: i32, dy: i32) -> Result<(), String> {
    let from = here();
    let to = Point { x: from.x + dx, y: from.y + dy };
    *AT.lock().unwrap() = Some(to);
    let what = if HELD.load(SeqCst) { CGEventType::LeftMouseDragged } else { CGEventType::MouseMoved };
    let event = CGEvent::new_mouse_event(source(), what, to.into(), CGMouseButton::Left);
    CGEvent::set_integer_value_field(event.as_deref(), CGEventField::MouseEventDeltaX, dx as i64);
    CGEvent::set_integer_value_field(event.as_deref(), CGEventField::MouseEventDeltaY, dy as i64);
    post(event)
}

/// Keeps the left button down, or lets it go.
pub fn hold(on: bool) -> Result<(), String> {
    HELD.store(on, SeqCst);
    mouse(if on { CGEventType::LeftMouseDown } else { CGEventType::LeftMouseUp }, here(), Button::Left, 1)
}

pub fn wheel(lines: i32) -> Result<(), String> {
    let event = CGEvent::new_scroll_wheel_event2(source(), CGScrollEventUnit::Line, 1, lines * 3, 0, 0);
    post(event)
}

/// Would a press at this point go to that window, or to another of its program?
pub fn reaches(to: Point, top: Window) -> bool {
    // Our own mark lets clicks through while the hand works. What does not answer is found out by pressing.
    let there = Ax::everything().at(to).map(|e| e.pid());
    there.is_none_or(|p| p == pid(top) || p == std::process::id())
}
