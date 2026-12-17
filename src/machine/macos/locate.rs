//! Where the AI programs may be. None of these is trusted before it has answered: see brain/program.rs.
use super::run::folders;
use std::path::{Path, PathBuf};

const INSIDE: &str = "Contents/Resources/codex";

fn find(file: &str) -> Vec<PathBuf> {
    folders().into_iter().map(|d| d.join(file)).filter(|p| p.is_file()).collect()
}

pub fn claude() -> Vec<PathBuf> {
    find("claude")
}

/// The Codex app brings one along.
pub fn codex() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let apps = [PathBuf::from("/Applications"), home.join("Applications")];
    let mut all = find("codex");
    all.extend(apps.iter().map(|a| a.join("Codex.app").join(INSIDE)).filter(|p| p.is_file()));
    all
}

/// Someone who points at an app means the program inside of it.
pub fn meant(chosen: &Path) -> PathBuf {
    Some(chosen.join(INSIDE)).filter(|p| p.is_file()).unwrap_or_else(|| chosen.into())
}
