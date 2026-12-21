#![windows_subsystem = "windows"]

fn main() {
    // A copy started as administrator only helps the one that started it.
    if starfall::machine::high::serves() {
        return;
    }
    starfall::app::start()
}
