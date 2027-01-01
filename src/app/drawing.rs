//! Some graphics drivers fail: the window never comes, or it stops answering. Then starfall draws without them, and
//! remembers it until the next version.
use crate::machine::{own_window, replace, run::keeps, DRIVERS_FAIL};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;

const STARTING: &str = "starting";
const PLAIN: &str = concat!("plain ", env!("CARGO_PKG_VERSION"));
/// Long enough to have drawn everything there is.
const PROVEN: Duration = Duration::from_secs(5);
/// So many seconds without an answer is not a slow computer any more.
const HUNG: u32 = 30;

fn file() -> Option<PathBuf> {
    Some(keeps()?.join("starfall").join("drawing"))
}
fn note(what: &str) {
    let Some(file) = file() else { return };
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(file, what);
}

/// It draws without a graphics driver, so every picture costs the processor.
pub fn is_plain() -> bool {
    std::env::var("SLINT_BACKEND").is_ok_and(|b| b.contains("software"))
}

/// Before anything is drawn.
pub fn prepare() {
    if !DRIVERS_FAIL {
        return;
    }
    let last = file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    if last == STARTING || last == PLAIN {
        // The last one ended before it was seen to work.
        note(PLAIN);
        std::env::set_var("SLINT_BACKEND", "winit-software")
    } else {
        note(STARTING)
    }
}
/// It did not even begin. True if it is worth another try without the graphics driver.
pub fn failed() -> bool {
    if !DRIVERS_FAIL {
        return false;
    }
    let was_plain = std::env::var("SLINT_BACKEND").is_ok_and(|b| b == "winit-software");
    note(PLAIN);
    !was_plain
}
/// It works, or it was ended by the person.
pub fn works() {
    if let Some(file) = file().filter(|f| std::fs::read_to_string(f).is_ok_and(|l| l == STARTING)) {
        let _ = std::fs::remove_file(file);
    }
}

/// Windows puts our pictures together with everything else on the screen by itself, and a timer sets their pace. Waiting
/// for the screen after each of them as well only holds up our other window.
pub fn never_wait(window: &slint::Window) {
    if DRIVERS_FAIL {
        // Without a graphics driver there is nothing to wait for.
        let _ = window.set_rendering_notifier(|state, api| {
            if let slint::RenderingState::RenderingSetup = state {
                let_go(api)
            }
        });
    }
}
fn let_go(api: &slint::GraphicsAPI) {
    let slint::GraphicsAPI::NativeOpenGL { get_proc_address } = api else { return };
    let wait = get_proc_address(c"wglSwapIntervalEXT");
    if !wait.is_null() {
        // Its form is set by WGL_EXT_swap_control. The window that is being set up is the current one.
        let wait: extern "system" fn(i32) -> i32 = unsafe { std::mem::transmute(wait) };
        wait(0);
    }
}

/// A new macOS may lose what a window is drawn on, and then shows it empty or in stripes until it gets another size.
/// Remembers it for `renew`, for one window.
pub fn hold(window: &slint::Window) {
    if !DRIVERS_FAIL {
        let _ = window.set_rendering_notifier(|state, _| {
            if let slint::RenderingState::BeforeRendering = state {
                own_window::hold_surface()
            }
        });
    }
}
/// To be called now and then while that window is there.
pub fn renew(window: &slint::Window) {
    if !DRIVERS_FAIL {
        own_window::renew_surface();
        window.request_redraw()
    }
}

/// Asks the window again and again whether it is still there.
pub fn watch() {
    if !DRIVERS_FAIL {
        return;
    }
    static ANSWERED: AtomicBool = AtomicBool::new(true);
    std::thread::spawn(|| {
        std::thread::sleep(PROVEN);
        let _ = slint::invoke_from_event_loop(works);
        let mut silent = 0;
        // Counted and not measured: while the computer sleeps nothing is counted.
        loop {
            std::thread::sleep(Duration::from_secs(1));
            silent = if ANSWERED.swap(false, SeqCst) { 0 } else { silent + 1 };
            if silent == 0 && slint::invoke_from_event_loop(|| ANSWERED.store(true, SeqCst)).is_err() {
                return;
            }
            if silent > HUNG {
                note(PLAIN);
                let _ = std::env::current_exe().map(|program| replace::start_again(&program));
                std::process::exit(1)
            }
        }
    });
}
