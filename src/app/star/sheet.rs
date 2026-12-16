//! A clear sheet over the whole desktop that clicks pass through.
use super::paint::Canvas;
use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Sheet {
    window: HWND,
    memory: HDC,
    pixels: *mut u8,
    corner: POINT,
    size: SIZE,
    /// What the last frame drew on, to be wiped before the next.
    drawn: RECT,
    shown: bool,
}

const NOTHING: RECT = RECT { left: i32::MAX, top: i32::MAX, right: 0, bottom: 0 };

unsafe extern "system" fn on_message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

impl Sheet {
    pub fn new() -> Option<Sheet> {
        unsafe {
            let corner = POINT { x: GetSystemMetrics(SM_XVIRTUALSCREEN), y: GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let size = SIZE { cx: GetSystemMetrics(SM_CXVIRTUALSCREEN), cy: GetSystemMetrics(SM_CYVIRTUALSCREEN) };
            let us = GetModuleHandleW(None).ok()?;
            let class = w!("starfall-sky");
            let kind = WNDCLASSW {
                lpfnWndProc: Some(on_message),
                hInstance: us.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&kind);
            let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let (x, y) = (corner.x, corner.y);
            let window = CreateWindowExW(
                style,
                class,
                w!(""),
                WS_POPUP,
                x,
                y,
                size.cx,
                size.cy,
                None,
                None,
                Some(us.into()),
                None,
            )
            .ok()?;
            let mut about = BITMAPINFO::default();
            about.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.cx,
                biHeight: -size.cy, // top row first
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            };
            let mut pixels = std::ptr::null_mut();
            let memory = CreateCompatibleDC(None);
            let picture = CreateDIBSection(None, &about, DIB_RGB_COLORS, &mut pixels, None, 0).ok()?;
            SelectObject(memory, picture.into());
            Some(Sheet { window, memory, pixels: pixels as *mut u8, corner, size, drawn: NOTHING, shown: false })
        }
    }

    pub fn draw(&mut self, paint: impl FnOnce(&mut Canvas)) {
        let (width, height) = (self.size.cx, self.size.cy);
        // The picture lives as long as this sheet, and only this thread touches it.
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.pixels, (width * height * 4) as usize) };
        let old = self.drawn;
        for y in old.top..old.bottom {
            let row = y * width;
            pixels[((row + old.left) * 4) as usize..((row + old.right) * 4) as usize].fill(0)
        }
        let mut canvas = Canvas { pixels, width, height, corner: self.corner, touched: NOTHING };
        paint(&mut canvas);
        self.drawn = canvas.touched;
        self.publish(old)
    }

    /// Gives Windows only the part that changed.
    fn publish(&mut self, old: RECT) {
        let new = self.drawn;
        let changed = RECT {
            left: old.left.min(new.left),
            top: old.top.min(new.top),
            right: old.right.max(new.right),
            bottom: old.bottom.max(new.bottom),
        };
        if changed.left >= changed.right {
            return;
        }
        let blend = BLENDFUNCTION { SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let origin = POINT::default();
        let update = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            psize: &self.size,
            hdcSrc: self.memory,
            pptSrc: &origin,
            pptDst: &self.corner,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: if self.shown { &changed } else { std::ptr::null() },
            ..Default::default()
        };
        unsafe {
            let _ = UpdateLayeredWindowIndirect(self.window, &update);
            if !self.shown {
                let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.shown = true
            }
        }
    }
    /// Windows sends every window a message now and then, and waits for it.
    pub fn answer_windows(&self) {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, Some(self.window), 0, 0, PM_REMOVE) }.as_bool() {
            unsafe { DispatchMessageW(&m) };
        }
    }
    pub fn hide(&mut self) {
        if self.shown {
            self.draw(|_| ());
            let _ = unsafe { ShowWindow(self.window, SW_HIDE) };
            self.shown = false
        }
    }
}
