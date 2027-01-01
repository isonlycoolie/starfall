//! Only whether something was copied, never what.
use objc2::rc::autoreleasepool;
use objc2_app_kit::NSPasteboard;

/// Another number each time something is copied.
pub fn changes() -> u64 {
    autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount() as u64)
}
