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
