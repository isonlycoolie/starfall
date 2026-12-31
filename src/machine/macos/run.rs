//! Starting other programs.
use std::path::PathBuf;
use std::process::Command;

/// Where people's own programs are. An app started with a click is told of almost none of them.
pub fn folders() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut all: Vec<PathBuf> = std::env::split_paths(&path).collect();
    all.extend(
        [".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin", ".volta/bin", "bin"]
            .iter()
            .map(|f| home.join(f)),
    );
    all.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    let versions = std::fs::read_dir(home.join(".nvm/versions/node")).into_iter().flatten().flatten();
    all.extend(versions.map(|v| v.path().join("bin")));
    all
}

/// A Mac makes room by itself, so this is never the reason.
pub fn free_memory() -> u64 {
    u64::MAX
}

/// Where programs keep what they remember about a person.
pub fn keeps() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
}

/// Started like this it finds what it needs itself, as it would from the person's terminal.
pub fn quietly(command: &mut Command) -> &mut Command {
    match std::env::join_paths(folders()) {
        Ok(path) => command.env("PATH", path),
        Err(_) => command,
    }
}

/// Lets the person point at a program. Waits until they did, or chose not to.
pub fn choose_program(title: &str) -> Option<PathBuf> {
    chosen(&format!("POSIX path of (choose file with prompt \"{title}\")"))
}
/// Where the person wants to keep something, beginning with this name and ending with this. Waits until they said so,
/// or chose not to.
pub fn choose_place(name: &str, end: &str) -> Option<PathBuf> {
    let name: String = name.chars().filter(|c| !matches!(c, '"' | '\\')).collect();
    chosen(&format!("POSIX path of (choose file name default name \"{name}.{end}\")"))
}
fn chosen(ask: &str) -> Option<PathBuf> {
    let said = Command::new("/usr/bin/osascript").args(["-e", ask]).output().ok()?;
    let path = String::from_utf8_lossy(&said.stdout).trim().trim_end_matches('/').to_string();
    Some(path).filter(|p| !p.is_empty()).map(PathBuf::from)
}

/// Shows a page in the person's own browser, or a page of the settings.
pub fn show_page(address: &str) {
    let _ = Command::new("/usr/bin/open").arg(address).spawn();
}
