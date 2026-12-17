//! A clear sheet over the whole desktop that clicks pass through.
use super::{main_thread, Point, Rect};
use crate::app::star::{Canvas, NOTHING};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSScreen, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_quartz_core::{CALayer, CATransaction};
use std::cell::RefCell;

pub struct Sheet {
    pixels: Vec<u8>,
    corner: Point,
    size: (i32, i32),
    drawn: Rect,
    shown: bool,
}

/// The window itself and the piece of it that shows the star.
struct Sky {
    window: Retained<NSWindow>,
    star: Retained<CALayer>,
}
thread_local!(static SKY: RefCell<Option<Sky>> = const { RefCell::new(None) });

struct Star(CFRetained<CGImage>);
// A finished picture never changes, so it may be shown by another thread.
unsafe impl Send for Star {}

/// All screens together.
fn desktop() -> Rect {
    let (mut ids, mut n) = ([0u32; 16], 0u32);
    unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut n) };
    let each = ids[..n as usize].iter().map(|id| Rect::from(CGDisplayBounds(*id)));
    each.fold(NOTHING, |a, b| Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    })
}

/// Windows and layers count from the bottom up, starting at the main screen.
fn upwards(r: Rect, here: MainThreadMarker) -> CGRect {
    let tall = NSScreen::screens(here).iter().next().map_or(0.0, |s| s.frame().size.height);
    let size = CGSize::new((r.right - r.left) as f64, (r.bottom - r.top) as f64);
    CGRect::new(CGPoint::new(r.left as f64, tall - r.bottom as f64), size)
}

fn unroll(all: Rect, here: MainThreadMarker) -> Option<Sky> {
    let (style, how) = (NSWindowStyleMask::Borderless, NSBackingStoreType::Buffered);
    let window = NSWindow::alloc(here);
    let window =
        unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(window, upwards(all, here), style, how, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setHasShadow(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setIgnoresMouseEvents(true);
    window.setLevel(NSStatusWindowLevel);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    let view = window.contentView()?;
    view.setWantsLayer(true);
    let star = CALayer::new();
    view.layer()?.addSublayer(&star);
    Some(Sky { window, star })
}

impl Sheet {
    pub fn new() -> Option<Sheet> {
        let all = desktop();
        let (width, height) = (all.right - all.left, all.bottom - all.top);
        if width <= 0 || height <= 0 {
            return None;
        }
        main_thread::soon(move |here| SKY.set(unroll(all, here)));
        let pixels = vec![0; (width * height * 4) as usize];
        let corner = Point { x: all.left, y: all.top };
        Some(Sheet { pixels, corner, size: (width, height), drawn: NOTHING, shown: false })
    }

    pub fn draw(&mut self, paint: impl FnOnce(&mut Canvas)) {
        let (width, height) = self.size;
        let old = self.drawn;
        for y in old.top..old.bottom {
            let row = y * width;
            self.pixels[((row + old.left) * 4) as usize..((row + old.right) * 4) as usize].fill(0)
        }
        let mut canvas = Canvas { pixels: &mut self.pixels, width, height, corner: self.corner, touched: NOTHING };
        paint(&mut canvas);
        self.drawn = canvas.touched;
        self.publish()
    }

    /// Shows only the part that was drawn on.
    fn publish(&mut self) {
        let (r, tall) = (self.drawn, self.size.1);
        let Some(star) = (!r.is_empty()).then(|| self.cut_out(r)).flatten() else { return };
        self.shown = true;
        main_thread::soon(move |_| {
            SKY.with_borrow(|sky| {
                let Some(sky) = sky else { return };
                let size = CGSize::new((r.right - r.left) as f64, (r.bottom - r.top) as f64);
                // It is drawn anew for every frame, so nothing is to glide by itself.
                CATransaction::begin();
                CATransaction::setDisableActions(true);
                sky.star.setFrame(CGRect::new(CGPoint::new(r.left as f64, (tall - r.bottom) as f64), size));
                let picture: &CGImage = &star.0;
                unsafe { sky.star.setContents(Some(picture.as_ref())) };
                sky.star.setHidden(false);
                CATransaction::commit();
                if !sky.window.isVisible() {
                    sky.window.orderFrontRegardless()
                }
            })
        })
    }
    fn cut_out(&self, r: Rect) -> Option<Star> {
        let (wide, high) = ((r.right - r.left) as usize, (r.bottom - r.top) as usize);
        let mut piece = Vec::with_capacity(wide * high * 4);
        for y in r.top..r.bottom {
            let from = ((y * self.size.0 + r.left) * 4) as usize;
            piece.extend_from_slice(&self.pixels[from..from + wide * 4])
        }
        let data = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(&piece)))?;
        let colours = CGColorSpace::new_device_rgb();
        // Blue, green, red, alpha, already multiplied.
        let order = CGBitmapInfo(CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0);
        let intent = CGColorRenderingIntent::RenderingIntentDefault;
        let decode = std::ptr::null();
        unsafe {
            CGImage::new(wide, high, 8, 32, wide * 4, colours.as_deref(), order, Some(&data), decode, false, intent)
        }
        .map(Star)
    }

    /// Nobody waits for an answer here.
    pub fn answer_system(&self) {}

    pub fn hide(&mut self) {
        if self.shown {
            self.draw(|_| ());
            self.shown = false;
            main_thread::soon(|_| {
                SKY.with_borrow(|sky| {
                    if let Some(sky) = sky {
                        sky.star.setHidden(true);
                        sky.window.orderOut(None)
                    }
                })
            })
        }
    }
}
