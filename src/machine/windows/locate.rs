//! Where the AI programs may be. None of these is trusted before it has answered: see brain/program.rs.
use super::run::path;
use std::path::{Path, PathBuf};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily};

fn on_path(file: &str) -> Vec<PathBuf> {
    path().into_iter().map(|d| d.join(file)).filter(|p| p.is_file()).collect()
}

/// npm puts a script on the path and the program itself deeper down. The script cannot carry our words safely.
fn inside(folder: &Path, file: &str, depth: usize) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).collect();
    let here = entries.iter().find(|p| p.is_file() && p.file_name().is_some_and(|n| n == file)).cloned();
    here.or_else(|| entries.iter().filter(|p| depth > 0 && p.is_dir()).find_map(|p| inside(p, file, depth - 1)))
}

fn from_npm(script: &str, package: &str, file: &str) -> Vec<PathBuf> {
    let folders = on_path(script).into_iter().filter_map(|s| Some(s.parent()?.join("node_modules").join(package)));
    folders.filter_map(|f| inside(&f, file, 8)).collect()
}

fn under(variable: &str, rest: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os(variable)?).join(rest)).filter(|p| p.exists())
}

/// The folder of an app from the Microsoft Store. Windows says where it is, since that changes with every version.
fn store_app(family: PCWSTR) -> Option<PathBuf> {
    unsafe {
        let (mut count, mut length) = (0, 0);
        let _ = GetPackagesByPackageFamily(family, &mut count, None, &mut length, None);
        if count == 0 {
            return None;
        }
        let (mut names, mut letters) = (vec![PWSTR::null(); count as usize], vec![0u16; length as usize]);
        let (first, text) = (Some(names.as_mut_ptr()), Some(PWSTR(letters.as_mut_ptr())));
        if GetPackagesByPackageFamily(family, &mut count, first, &mut length, text) != ERROR_SUCCESS {
            return None;
        }
        let name = PCWSTR(names.last()?.0);
        let mut length = 0;
        let _ = GetPackagePathByFullName(name, &mut length, None);
        let mut folder = vec![0u16; length as usize];
        if GetPackagePathByFullName(name, &mut length, Some(PWSTR(folder.as_mut_ptr()))) != ERROR_SUCCESS {
            return None;
        }
        Some(String::from_utf16_lossy(&folder).trim_end_matches('\0').into())
    }
}

/// The app keeps each version in a folder with a name of its own. The newest first.
fn newest(folder: PathBuf, file: &str) -> Vec<PathBuf> {
    let folders = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path().join(file));
    let mut all: Vec<PathBuf> = folders.filter(|p| p.is_file()).collect();
    all.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    all
}

/// Claude Code's own installer puts it into `.local\bin`.
pub fn claude() -> Vec<PathBuf> {
    let mut all = on_path("claude.exe");
    all.extend(under("USERPROFILE", r".local\bin\claude.exe"));
    all.extend(from_npm("claude.cmd", "@anthropic-ai/claude-code", "claude.exe"));
    all
}

/// Codex's own installer puts it into `Programs\OpenAI`. The Codex app brings one along: that is written down nowhere,
/// so it comes last.
pub fn codex() -> Vec<PathBuf> {
    let mut all = on_path("codex.exe");
    all.extend(under("LOCALAPPDATA", r"Programs\OpenAI\Codex\bin\codex.exe"));
    all.extend(from_npm("codex.cmd", "@openai/codex", "codex.exe"));
    all.extend(under("LOCALAPPDATA", r"OpenAI\Codex\bin").map(|f| newest(f, "codex.exe")).unwrap_or_default());
    all.extend(store_app(w!("OpenAI.Codex_2p2nqsd0c76g0")).map(|f| within_app(&f.join("app"))));
    all.retain(|p| p.is_file());
    all
}

/// Someone who points at an app means the program inside of it.
pub fn within_app(folder: &Path) -> PathBuf {
    folder.join(r"resources\codex.exe")
}
pub fn meant(chosen: &Path) -> PathBuf {
    let inside = chosen.parent().map(within_app).filter(|p| p.is_file());
    inside.unwrap_or_else(|| chosen.into())
}
