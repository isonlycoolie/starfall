//! Finding the AI programs the person installed.
use std::path::{Path, PathBuf};

fn on_path(file: &str) -> Option<PathBuf> {
    let dirs = std::env::var_os("PATH")?;
    std::env::split_paths(&dirs).map(|d| d.join(file)).find(|p| p.is_file())
}

/// npm puts a script on the path and the program itself deeper down. The script cannot carry our words safely.
fn inside(folder: &Path, file: &str, depth: usize) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).collect();
    let here = entries.iter().find(|p| p.is_file() && p.file_name().is_some_and(|n| n == file)).cloned();
    here.or_else(|| entries.iter().filter(|p| depth > 0 && p.is_dir()).find_map(|p| inside(p, file, depth - 1)))
}

fn from_npm(script: &str, package: &str, file: &str) -> Option<PathBuf> {
    inside(&on_path(script)?.parent()?.join("node_modules").join(package), file, 8)
}

pub fn claude() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    on_path("claude.exe")
        .or_else(|| home.map(|h| h.join(r".local\bin\claude.exe")).filter(|p| p.is_file()))
        .or_else(|| from_npm("claude.cmd", "@anthropic-ai/claude-code", "claude.exe"))
}

pub fn codex() -> Option<PathBuf> {
    on_path("codex.exe").or_else(|| from_npm("codex.cmd", "@openai/codex", "codex.exe"))
}
