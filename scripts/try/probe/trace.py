# Only for a try-out build: says where the pointer goes and what it meets there.
import sys
def add(path, before, code):
    s = open(path, encoding="utf-8").read(); assert s.count(before) == 1, (path, before)
    open(path, "w", encoding="utf-8").write(s.replace(before, code + before))
at = sys.argv[1] + "/src/"
add(at + "hand/pointer.rs", "        travel(from, to, self.glide, |t| 1.0", '        let began = std::time::Instant::now();\n')
add(at + "hand/pointer.rs", "        if !reaches(to, top) {", '        eprintln!("    hand {from:?} -> {to:?} in {top}, there {:?} {:?}, reaches {}", at(), began.elapsed(), reaches(to, top));\n')
add(at + "crew/aim.rs", "        let Some(name) = over else { return c.place() };", '        eprintln!("    spot {:?} {:?} was {:?} now {:?} window {} over {over:?} after {:?}", c.name, c.kind, c.rect, c.rect_now(), c.window, asked.elapsed());\n')
add(at + "crew/aim.rs", "        let at = c.place()?;\n        let mut over", "        let asked = Instant::now();\n")
