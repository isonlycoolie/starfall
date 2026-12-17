#![windows_subsystem = "windows"]

fn main() {
    if let Err(e) = starfall::app::run() {
        eprintln!("starfall could not open its window: {e}")
    }
}
