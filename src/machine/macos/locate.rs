//! Finding the AI programs the person installed.
use super::run::folders;
use std::path::PathBuf;

fn find(file: &str) -> Option<PathBuf> {
    folders().into_iter().map(|d| d.join(file)).find(|p| p.is_file())
}

pub fn claude() -> Option<PathBuf> {
    find("claude")
}

pub fn codex() -> Option<PathBuf> {
    let inside_chatgpt = PathBuf::from("/Applications/Codex.app/Contents/Resources/codex");
    find("codex").or_else(|| Some(inside_chatgpt).filter(|p| p.is_file()))
}
