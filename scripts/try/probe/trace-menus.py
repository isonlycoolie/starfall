# Only for a try-out build: says what is under the pointer before and after each step through a menu.
import sys
at = sys.argv[1] + "/src/"
def sub(path, a, b):
    s = open(at + path, encoding="utf-8", newline="").read().replace("\r\n", "\n"); assert s.count(a) == 1, (path, a, s.count(a))
    open(at + path, "w", encoding="utf-8", newline="").write(s.replace(a, b))
sub("machine/windows/feed/reach.rs", "    pub fn covering(", '''    pub fn under(&self, when: &str) {
        use windows::Win32::UI::WindowsAndMessaging::*;
        let began = std::time::Instant::now();
        let p = crate::machine::pointer::at();
        let w = unsafe { WindowFromPoint(p) };
        let mut class = [0u16; 40];
        let n = unsafe { GetClassNameW(w, &mut class) } as usize;
        let mut r = Default::default();
        let _ = unsafe { GetWindowRect(w, &mut r) };
        let name = unsafe { self.uia.ElementFromPoint(p).and_then(|e| e.CurrentName()) };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() % 100000;
        eprintln!("      {now} {when}: {},{} {} {:?} {},{}-{},{} {:?} ({:?})", p.x, p.y, w.0 as usize, String::from_utf16_lossy(&class[..n]), r.left, r.top, r.right, r.bottom, name.map(|n| n.to_string()), began.elapsed());
    }
    pub fn covering(''')
sub("crew/aim.rs", "        let there = self.hand()?.hover_by(Some(corner(from, to, deep)), to, c.window);\n", '''        eprintln!("    item {:?} deep {deep} window {} {:?} from {from:?} by {:?} to {to:?}", c.name, c.window, c.rect, corner(from, to, deep));
        self.reader.under("before going");
        let there = self.hand()?.hover_by(Some(corner(from, to, deep)), to, c.window);
        self.reader.under("arrived");
''')
sub("crew/aim.rs", "            self.unopened = true;\n            return there", '''            eprintln!("    REFUSED {there:?} other {other:?} rect {:?}", c.rect_now());
            self.unopened = true;
            return there''')
sub("crew/aim.rs", "        self.hand()?.click(to, c.window)\n    }\n", '''        self.reader.under("last look");
        let done = self.hand()?.click(to, c.window);
        self.reader.under("pressed");
        done
    }
''')
sub("crew/aim.rs", "        (self.on_menu, self.unopened) = (None, false);\n", '''        (self.on_menu, self.unopened) = (None, false);
        eprintln!("    WALK {steps:?}");
        self.reader.under("walk begins");
''')
sub("crew/aim.rs", "            self.behind = None;\n            pressed?\n", '''            self.behind = None;
            eprintln!("    step {step:?} {pressed:?} unopened {}", self.unopened);
            self.reader.under("after the step");
            pressed?
''')
