//! Asks a window to paint itself for us, so nothing lying over it is ever in the picture.
use crate::machine::desktop::{family, hwnd, Window};
use crate::sight::{shrink::average, Picture};
use std::cell::RefCell;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, PW_RENDERFULLCONTENT};

// The one thing we need from the printing part of the bindings, which takes minutes and gigabytes to build.
windows::core::link!("user32.dll" "system" fn PrintWindow(window: HWND, on: HDC, how: u32) -> BOOL);

/// Memory that can be painted on. Frees itself.
struct Canvas {
    dc: HDC,
    map: HBITMAP,
    bits: *mut u8,
    width: i32,
    height: i32,
}

impl Canvas {
    fn new(width: i32, height: i32) -> Option<Canvas> {
        let mut about = BITMAPINFO::default();
        about.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top row first
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        unsafe {
            let mut bits = std::ptr::null_mut();
            let map = CreateDIBSection(None, &about, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            let dc = CreateCompatibleDC(None);
            SelectObject(dc, map.into());
            Some(Canvas { dc, map, bits: bits as *mut u8, width, height })
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.map.into());
        }
    }
}

thread_local! {
    /// The picture and the window it is put together from. Who looks many times a second paints on the same ones.
    static KEPT: RefCell<[Option<Canvas>; 2]> = const { RefCell::new([None, None]) };
}

/// An empty one of this size: the kept one if it fits.
fn canvas(kept: &mut Option<Canvas>, width: i32, height: i32) -> Option<&Canvas> {
    match kept {
        // Four bytes a pixel, and nobody paints on it now.
        Some(c) if (c.width, c.height) == (width, height) => unsafe {
            let _ = GdiFlush();
            std::ptr::write_bytes(c.bits, 0, (width * height * 4) as usize)
        },
        _ => *kept = Canvas::new(width, height),
    }
    kept.as_ref()
}

/// `part` of a window and of what popped out of it.
pub fn capture(window: Window, part: RECT) -> Result<Picture, String> {
    let taken = small(window, part, 1.0);
    // Large ones are for a single look.
    KEPT.with_borrow_mut(|k| *k = [None, None]);
    taken
}

/// The same, one pixel for `by` of the window, for who looks again and again.
pub fn small(window: Window, part: RECT, by: f64) -> Result<Picture, String> {
    const FAILED: &str = "the window could not be seen";
    KEPT.with_borrow_mut(|[whole, own]| {
        let whole = canvas(whole, part.right - part.left, part.bottom - part.top).ok_or(FAILED)?;
        // The family comes front first; paint from the back.
        for w in family(window).into_iter().rev() {
            paint(hwnd(w), whole, own, part);
        }
        unsafe {
            let _ = GdiFlush();
        }
        // The bits live as long as the canvas, four bytes a pixel, blue first.
        let bits = unsafe { std::slice::from_raw_parts(whole.bits, (whole.width * whole.height * 4) as usize) };
        if by > 1.0 {
            return Ok(average::<4>(bits, (whole.width, whole.height), by, [2, 1, 0]));
        }
        let mut pixels = vec![0; bits.len() / 4 * 3];
        let each = pixels.chunks_exact_mut(3).zip(bits.chunks_exact(4));
        each.for_each(|(to, p)| (to[0], to[1], to[2]) = (p[2], p[1], p[0]));
        Ok(Picture { width: whole.width, height: whole.height, pixels })
    })
}

fn paint(w: HWND, on: &Canvas, own: &mut Option<Canvas>, part: RECT) -> Option<()> {
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(w, &mut r).ok()?;
        let own = canvas(own, r.right - r.left, r.bottom - r.top)?;
        PrintWindow(w, own.dc, PW_RENDERFULLCONTENT).ok().ok()?;
        let (x, y) = (r.left - part.left, r.top - part.top);
        BitBlt(on.dc, x, y, own.width, own.height, Some(own.dc), 0, 0, SRCCOPY).ok()
    }
}
