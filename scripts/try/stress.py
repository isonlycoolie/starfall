# Only for a try-out build: starfall asks one of its questions about the screen all the time, on a thread of its own,
# as a job does now and then. What goes wrong once in a hundred jobs goes wrong here within seconds.
import sys
def add(path, before, code):
    s = open(path, encoding="utf-8").read()
    assert s.count(before) == 1, path
    open(path, "w", encoding="utf-8").write(s.replace(before, code + before))
mac = sys.argv[1] + "/src/machine/macos/"
add(mac + "keys.rs", "/// One character: the key", "pub fn asks_for_the_field() {\n    let _ = taken_in();\n}\n\n")
add(mac + "own_window.rs", "fn ours(w: Window", '''pub fn ask_all_the_time() {
    let Ok(what) = std::env::var("STARFALL_ASKS") else { return };
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(12));
        for i in 0u64.. {
            match what.as_str() {
                "front" => drop(super::desktop::front()),
                "under" => drop(pointer::reaches(Point { x: 512, y: 384 }, 0)),
                _ => super::keys::asks_for_the_field(),
            }
            if i % 500 == 0 {
                eprintln!("asked {what} {i} times")
            }
            std::thread::sleep(std::time::Duration::from_micros(300));
        }
    });
}

''')
add(mac + "own_window.rs", "    let _ = OPEN.set(Box::new(open));", "    ask_all_the_time();\n")
