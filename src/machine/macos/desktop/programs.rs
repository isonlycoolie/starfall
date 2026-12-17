//! Every program installed here: the bundles in the folders where a Mac keeps them.
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone)]
pub struct Program {
    pub name: String,
    place: PathBuf,
}

fn look_in(folder: &Path, depth: usize, found: &mut Vec<Program>) {
    for place in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()) {
        let name = place.file_stem().unwrap_or_default().to_string_lossy().to_string();
        if place.extension().is_some_and(|e| e == "app") {
            if !name.to_lowercase().contains("uninstall") && found.iter().all(|p| p.name != name) {
                found.push(Program { name, place })
            }
        } else if depth > 0 && place.is_dir() {
            look_in(&place, depth - 1, found)
        }
    }
}

pub fn programs() -> Vec<Program> {
    let mut found = vec![];
    let own = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Applications"));
    let shared = ["/Applications", "/System/Applications"].map(PathBuf::from);
    shared.into_iter().chain(own).for_each(|folder| look_in(&folder, 1, &mut found));
    let finder = PathBuf::from("/System/Library/CoreServices/Finder.app");
    found.push(Program { name: "Finder".into(), place: finder });
    // Parts of the system that are not in the folders people see.
    look_in(Path::new("/System/Cryptexes/App/System/Applications"), 0, &mut found);
    found
}

/// One that already runs comes forward, with a window if it has none.
pub fn launch(p: &Program) -> Result<(), String> {
    let started = Command::new("/usr/bin/open").arg("-a").arg(&p.place).status();
    if started.is_ok_and(|s| s.success()) {
        Ok(())
    } else {
        Err(format!("macOS could not start {}", p.name))
    }
}
