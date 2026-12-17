//! Puts a new version in the place of this one. A program that runs cannot be overwritten, but it can be renamed.
use super::run::quietly;
use std::fs::{remove_dir_all, remove_file, rename};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SYSTEM: &str = "windows";
/// What the person should know before.
pub const NOTE: &str = "";
/// Said to the one that follows us.
pub const AGAIN: &str = "--again";
const OLD: &str = "starfall-old";
const LISTED: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\starfall_is1";

fn program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Only what people installed or unpacked, where we may write. While it is developed the voice is elsewhere.
pub fn possible() -> bool {
    let Some(folder) = program().and_then(|p| p.parent().map(Path::to_owned)) else { return false };
    let trial = folder.join("starfall-trial");
    folder.join("voice").is_dir() && std::fs::write(&trial, "").and_then(|_| remove_file(&trial)).is_ok()
}

pub fn replace(package: &[u8], version: &str) -> Result<(), String> {
    let program = program().ok_or("starfall does not know where it is")?;
    let folder = program.parent().ok_or("starfall does not know where it is")?;
    let new = folder.join("starfall-new");
    let _ = remove_dir_all(&new);
    let done = unpack(package, &new).and_then(|_| swap(&program, &new.join("starfall.exe"), folder));
    let _ = remove_dir_all(&new);
    done?;
    // Windows lists installed programs with their version.
    let reg = |rest: &[&str]| {
        let said = quietly(Command::new("reg").args(rest)).stdin(Stdio::null()).output();
        said.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
    };
    if reg(&["query", LISTED, "/v", "InstallLocation"]).contains(&*folder.to_string_lossy()) {
        reg(&["add", LISTED, "/v", "DisplayVersion", "/d", version, "/f"]);
    }
    Ok(())
}

fn unpack(package: &[u8], to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join(r"System32\tar.exe");
    let mut tar = quietly(Command::new(tar).args(["-xzf", "-", "-C"]).arg(to).stdin(Stdio::piped()))
        .spawn()
        .map_err(|e| e.to_string())?;
    let given = tar.stdin.take().map(|mut i| i.write_all(package));
    let ended = tar.wait().map_err(|e| e.to_string())?;
    if ended.success() && matches!(given, Some(Ok(()))) {
        Ok(())
    } else {
        Err("it could not be unpacked".into())
    }
}

fn swap(program: &Path, new: &Path, folder: &Path) -> Result<(), String> {
    if !new.is_file() {
        return Err("the new version is incomplete".into());
    }
    let old = folder.join(format!("{OLD}-{}.exe", std::process::id()));
    let _ = remove_file(&old);
    rename(program, &old).map_err(|e| e.to_string())?;
    rename(new, program).map_err(|e| {
        let _ = rename(&old, program);
        e.to_string()
    })
}

/// The old one can only go once it has ended.
pub fn tidy() {
    let Some(folder) = program().and_then(|p| p.parent().map(Path::to_owned)) else { return };
    let files = || std::fs::read_dir(&folder).into_iter().flatten().flatten();
    for _ in 0..20 {
        let left = files().filter(|f| f.file_name().to_string_lossy().starts_with(OLD));
        if left.filter(|f| remove_file(f.path()).is_err()).count() == 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(500))
    }
}

/// `program` as it was before it was renamed. It waits until we are gone.
pub fn start_again(program: &Path) {
    let _ = Command::new(program).arg(AGAIN).spawn();
}
