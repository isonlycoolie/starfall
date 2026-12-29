//! Files that only this person can open on this computer: their agents and their conversations.
use crate::machine::run::keeps;
use serde_json::{json, Value};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

pub struct Locked {
    /// What is in it, and so what its file is called.
    pub name: &'static str,
    pub lock: fn(&str) -> Option<String>,
    pub unlock: fn(&str) -> Option<String>,
}

pub enum Found {
    Nothing,
    Open(Value),
    /// It is there, but the person did not let us open it. Then nothing may be written over it.
    Closed,
}

impl Locked {
    pub fn file(&self) -> Option<PathBuf> {
        Some(keeps()?.join("starfall").join(self.name).with_extension("json"))
    }
    /// What cannot be opened is never written over: it may be all they have. On a Mac they can still say yes the next
    /// time; on Windows it is put aside.
    pub fn read(&self, file: &Path) -> Found {
        let Ok(text) = std::fs::read_to_string(file) else { return Found::Nothing };
        let kept: Value = serde_json::from_str(&text).unwrap_or_default();
        let open = kept[self.name].as_str().and_then(self.unlock).and_then(|t| serde_json::from_str(&t).ok());
        match open {
            Some(v) => Found::Open(v),
            None if cfg!(windows) && std::fs::rename(file, file.with_extension("unread")).is_ok() => Found::Nothing,
            None => Found::Closed,
        }
    }
    /// Written beside it first: a computer that goes off in the middle must not leave half a file.
    pub fn write(&self, file: &Path, what: &Value) -> Result<()> {
        let locked = (self.lock)(&what.to_string()).ok_or(Error::from(ErrorKind::PermissionDenied))?;
        let new = file.with_extension("new");
        file.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        std::fs::write(&new, json!({ self.name: locked }).to_string())?;
        std::fs::rename(new, file)
    }
}
