//! Puts a new version in the place of this one. The app is one sealed whole, so a copy is changed, checked and swapped.
use std::fs::{remove_dir_all, remove_file, rename};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SYSTEM: &str = "mac";
/// What the person should know before.
pub const NOTE: &str = "Your Mac will ask you to allow starfall again.";
const ID: &str = "app.starfall.desktop";

/// starfall.app, if that is what runs.
fn app() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let app = program.ancestors().nth(3)?;
    (app.extension()? == "app").then(|| app.to_owned())
}

/// Not from the disk image, and not where the system keeps what it does not trust yet.
pub fn possible() -> bool {
    let Some(app) = app() else { return false };
    let Some(folder) = app.parent() else { return false };
    let trial = folder.join(".starfall-trial");
    !app.to_string_lossy().contains("/AppTranslocation/")
        && std::fs::write(&trial, "").and_then(|_| remove_file(&trial)).is_ok()
}

fn run(program: &str, words: &[&str], on: &Path) -> Result<(), String> {
    let said = Command::new(program).args(words).arg(on).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    let words = String::from_utf8_lossy(&said.stderr).trim().to_owned();
    said.status.success().then_some(()).ok_or(words)
}

pub fn replace(package: &[u8], _version: &str) -> Result<(), String> {
    let app = app().ok_or("starfall does not know where it is")?;
    let (new, old) = (app.with_file_name(".starfall-new.app"), app.with_file_name(".starfall-old.app"));
    let _ = (remove_dir_all(&new), remove_dir_all(&old));
    let done = change(package, &app, &new).and_then(|_| swap(&app, &new, &old));
    let _ = (remove_dir_all(&new), remove_dir_all(&old));
    done?;
    // Without a Developer ID the system takes every version for another program, and would keep a yes that no
    // longer counts. Asked anew, it is one press.
    let sealed = Command::new("/usr/bin/codesign").arg("-dv").arg(&app).output();
    if sealed.is_ok_and(|s| String::from_utf8_lossy(&s.stderr).contains("adhoc")) {
        let _ = Command::new("/usr/bin/tccutil").args(["reset", "All", ID]).output();
    }
    Ok(())
}

