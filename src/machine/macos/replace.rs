//! Puts a new version in the place of this one. The app is one sealed whole, so a copy is changed, checked and swapped.
use std::fs::{remove_dir_all, remove_file, rename};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Said to the one that follows us.
pub const AGAIN: &str = "--again";
pub const SYSTEM: &str = "mac";
/// What the person should know before.
pub const NOTE: &str = "Your Mac will ask you to allow starfall again.";
pub const ID: &str = "app.starfall.desktop";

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

/// A copy of the app with the new parts in it.
fn change(package: &[u8], app: &Path, new: &Path) -> Result<(), String> {
    let from = app.to_string_lossy();
    // The first takes no room and no time, where the disk can do that.
    if run("/bin/cp", &["-c", "-R", &from], new).is_err() {
        let _ = remove_dir_all(new);
        run("/bin/cp", &["-R", &from], new)?
    }
    let inside = new.join("Contents");
    let mut tar = Command::new("/usr/bin/tar")
        .args(["-xzf", "-", "-C"])
        .arg(&inside)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let given = tar.stdin.take().map(|mut i| i.write_all(package));
    if !tar.wait().map_err(|e| e.to_string())?.success() || !matches!(given, Some(Ok(()))) {
        return Err("it could not be unpacked".into());
    }
    run("/usr/bin/codesign", &["--verify", "--strict"], new)
}

fn swap(app: &Path, new: &Path, old: &Path) -> Result<(), String> {
    rename(app, old).map_err(|e| e.to_string())?;
    rename(new, app).map_err(|e| {
        let _ = rename(old, app);
        e.to_string()
    })
}

/// Nothing of the old one stays.
pub fn tidy() {}

/// As another start of the same app: this one has not quite ended.
pub fn start_again(program: &Path) {
    if let Some(app) = program.ancestors().nth(3) {
        let _ = Command::new("/usr/bin/open").arg("-n").arg(app).spawn();
    }
}
