# Only for a try-out build: a thread that writes down the pointer, the buttons, the keys and the menus that are open,
# each time one of them changes. It asks Windows only, never the program, so the timing stays what it is.
import sys
at = sys.argv[1] + "/src/"
def sub(path, a, b):
    s = open(at + path, encoding="utf-8", newline="").read().replace("\r\n", "\n"); assert s.count(a) == 1, (path, a, s.count(a))
    open(at + path, "w", encoding="utf-8", newline="").write(s.replace(a, b))
sub("machine/windows/feed/reach.rs", "const MOST_STEPS", '''pub fn note(what: String) {
    static NOTES: std::sync::OnceLock<std::sync::mpsc::Sender<(std::time::Instant, String)>> = std::sync::OnceLock::new();
    let to = NOTES.get_or_init(|| {
        let (to, notes) = std::sync::mpsc::channel::<(std::time::Instant, String)>();
        let began = std::time::Instant::now();
        std::thread::spawn(move || notes.iter().for_each(|(t, w)| eprintln!("{:9.1} {w}", t.saturating_duration_since(began).as_secs_f64() * 1000.0)));
        let seen = to.clone();
        std::thread::spawn(move || {
            use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
            let mut last = (String::new(), String::new());
            loop {
                let p = crate::machine::pointer::at();
                let down: Vec<&str> = [(1, "LEFT"), (2, "RIGHT"), (18, "ALT"), (27, "ESC"), (112, "F1"), (39, "ARROW")]
                    .into_iter().filter(|(k, _)| unsafe { GetAsyncKeyState(*k) } as u16 & 0x8001 != 0).map(|(_, n)| n).collect();
                let (mut menus, mut w) = (vec![], Default::default());
                while let Ok(next) = unsafe { FindWindowExW(None, Some(w), windows::core::w!("#32768"), None) } {
                    if next.is_invalid() || menus.len() > 9 { break }
                    w = next;
                    let mut r = Default::default();
                    let _ = unsafe { GetWindowRect(w, &mut r) };
                    if unsafe { IsWindowVisible(w) }.as_bool() { menus.push(format!("{}:{},{}-{},{}", w.0 as usize, r.left, r.top, r.right, r.bottom)) }
                }
                let front = unsafe { GetForegroundWindow() }.0 as usize;
                let now = (format!("{},{}", p.x, p.y), format!("down {down:?} menus {menus:?} front {front}"));
                if now != last {
                    let _ = seen.send((std::time::Instant::now(), format!("    . {} {}", now.0, if now.1 == last.1 { "" } else { &now.1 })));
                    last = now
                }
                std::thread::sleep(std::time::Duration::from_micros(300));
            }
        });
        to
    });
    let _ = to.send((std::time::Instant::now(), what));
}

const MOST_STEPS''')
N = "crate::machine::feed::note"
sub("crew/aim.rs", "        (self.on_menu, self.unopened) = (None, false);\n", '''        (self.on_menu, self.unopened) = (None, false);
        NOTE(format!("WALK {steps:?}"));
'''.replace("NOTE", N))
sub("crew/aim.rs", "        let there = self.hand()?.hover_by(", '''        NOTE(format!("item {:?} after {menu:?} window {} {:?} from {},{} to {},{}", c.name, c.window, c.rect, from.x, from.y, to.x, to.y));
        let there = self.hand()?.hover_by('''.replace("NOTE", N))
sub("crew/aim.rs", "            self.unopened = true;\n            return there", '''            NOTE(format!("REFUSED {there:?} other {other:?} rect {:?}", c.rect_now()));
            self.unopened = true;
            return there'''.replace("NOTE", N))
sub("crew/aim.rs", "        self.hand()?.click(to, c.window)\n    }\n", '''        NOTE("checked".into());
        let done = self.hand()?.click(to, c.window);
        NOTE(format!("pressed {done:?}"));
        done
    }
'''.replace("NOTE", N))
sub("crew/aim.rs", "            self.behind = None;\n            pressed?\n", '''            self.behind = None;
            NOTE(format!("step {step:?} {pressed:?} unopened {}", self.unopened));
            pressed?
'''.replace("NOTE", N))
sub("machine/windows/feed/mod.rs", "pub use read::Reader;\n", "pub use reach::note;\npub use read::Reader;\n")
