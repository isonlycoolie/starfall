//! Puts a window of another program somewhere, and back again.
use super::windows::{element, Window};
use crate::machine::system::{ax::Ax, Rect};
use objc2_application_services::{AXValue, AXValueType};
use objc2_core_foundation::{CGPoint, CGSize};
use std::ptr::NonNull;

/// How it stood before.
#[derive(Clone, Copy)]
pub struct Stood(Rect);

fn place(e: &Ax, r: &Rect) -> bool {
    let mut at = CGPoint { x: r.left as f64, y: r.top as f64 };
    let mut size = CGSize { width: (r.right - r.left) as f64, height: (r.bottom - r.top) as f64 };
    let (at, size) = unsafe {
        (
            AXValue::new(AXValueType::CGPoint, NonNull::from(&mut at).cast()),
            AXValue::new(AXValueType::CGSize, NonNull::from(&mut size).cast()),
        )
    };
    let (Some(at), Some(size)) = (at, size) else { return false };
    // The size again at the end: where it stood before there may have been no room for it.
    e.set("AXSize", &size) && e.set("AXPosition", &at) && e.set("AXSize", &size)
}

/// Its edges come to lie here. `None` if it does not let itself be moved.
pub fn put(w: Window, to: Rect) -> Option<Stood> {
    let e = element(w)?;
    let before = e.rect()?;
    place(&e, &to).then_some(Stood(before))
}

pub fn put_back(w: Window, stood: &Stood) {
    if let Some(e) = element(w) {
        place(&e, &stood.0);
    }
}
