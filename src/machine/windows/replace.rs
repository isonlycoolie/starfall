//! Puts a new version in the place of this one. A program that runs cannot be overwritten, but it can be renamed.
use super::run::quietly;
use std::fs::{remove_dir_all, remove_file, rename};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SYSTEM: &str = "windows";
/// What the person should know before.
pub const NOTE: &str = "";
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

