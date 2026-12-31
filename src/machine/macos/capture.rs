//! Asks the window server for a window as it is, so nothing lying over it is ever in the picture.
use crate::machine::desktop::{family, Window};
use crate::machine::Rect;
use crate::sight::{shrink::average, Picture};
use objc2_core_foundation::{CFArray, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use std::ffi::c_void;

/// `part` of a window and of what popped out of it, one pixel for each point.
pub fn capture(window: Window, part: Rect) -> Result<Picture, String> {
    small(window, part, 1.0)
}

/// The same, one pixel for `by` points, for who looks again and again.
pub fn small(window: Window, part: Rect, by: f64) -> Result<Picture, String> {
    if !CGPreflightScreenCaptureAccess() {
        CGRequestScreenCaptureAccess();
        return Err("starfall may not take pictures on this Mac yet. The person can allow it in System Settings, Privacy & Security, Screen Recording. Go on with words".into());
    }
    let (width, height) = (part.right - part.left, part.bottom - part.top);
    let (origin, size) = (CGPoint::new(part.left as f64, part.top as f64), CGSize::new(width as f64, height as f64));
    let mut windows: Vec<*const c_void> = family(window).into_iter().map(|w| w as usize as *const c_void).collect();
    let seen = unsafe {
        // The numbers themselves stand in this list, not objects.
        let list = CFArray::new(None, windows.as_mut_ptr(), windows.len() as _, std::ptr::null()).ok_or("no window")?;
        let how = CGWindowImageOption::BoundsIgnoreFraming | CGWindowImageOption::BestResolution;
        #[allow(deprecated)] // what replaces it wants the person to pick a window each time
        CGWindowListCreateImageFromArray(CGRect::new(origin, size), &list, how)
    };
    let seen = seen.ok_or("the window could not be seen")?;
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let colours = CGColorSpace::new_device_rgb();
    // Red, green, blue and one byte that counts for nothing.
    let order = CGImageAlphaInfo::NoneSkipLast.0;
    let (w, h) = (width as usize, height as usize);
    let canvas =
        unsafe { CGBitmapContextCreate(pixels.as_mut_ptr().cast(), w, h, 8, w * 4, colours.as_deref(), order) };
    let canvas = canvas.ok_or("the window could not be seen")?;
    CGContext::draw_image(Some(&canvas), CGRect::new(CGPoint::ZERO, size), Some(&seen));
    drop(canvas);
    Ok(average::<4>(&pixels, (width, height), by, [0, 1, 2]))
}
