//! Asks a window to paint itself for us, so nothing lying over it is ever in the picture.
use crate::machine::desktop::{family, hwnd, Window};
use crate::sight::Picture;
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

/// `part` of a window and of what popped out of it.
pub fn capture(window: Window, part: RECT) -> Result<Picture, String> {
    const FAILED: &str = "the window could not be seen";
    let whole = Canvas::new(part.right - part.left, part.bottom - part.top).ok_or(FAILED)?;
    // The family comes front first; paint from the back.
    for w in family(window).into_iter().rev() {
        paint(hwnd(w), &whole, part);
    }
    unsafe {
        let _ = GdiFlush();
    }
    // The bits live as long as the canvas, four bytes a pixel, blue first.
    let bits = unsafe { std::slice::from_raw_parts(whole.bits, (whole.width * whole.height * 4) as usize) };
    let pixels = bits.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    Ok(Picture { width: whole.width, height: whole.height, pixels })
}

fn paint(w: HWND, on: &Canvas, part: RECT) -> Option<()> {
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(w, &mut r).ok()?;
        let own = Canvas::new(r.right - r.left, r.bottom - r.top)?;
        PrintWindow(w, own.dc, PW_RENDERFULLCONTENT).ok().ok()?;
        let (x, y) = (r.left - part.left, r.top - part.top);
        BitBlt(on.dc, x, y, own.width, own.height, Some(own.dc), 0, 0, SRCCOPY).ok()
    }
}
