//! New versions of starfall. It looks for one itself, takes only what was signed for it, and puts it in place.
//! Only the program is fetched: the voice stays where it is.
use crate::machine::replace;
use crate::machine::run::keeps;
use base64::{prelude::BASE64_STANDARD, Engine};
use ed25519_compact::{PublicKey, Signature};
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

pub const NOW: &str = env!("CARGO_PKG_VERSION");
pub const PAGE: &str = "https://theskyfall.site";
/// Goes up when the voice changes. A program that needs another voice cannot be put beside the old one.
const VOICE: u64 = 1;
/// Where the newest version is, and the key that has to have signed it. A build for trying an update has its own.
const PLACE: &str = match option_env!("STARFALL_UPDATES") {
    Some(place) => place,
    None => "https://github.com/isonlycoolie/starfall/releases/latest/download",
};
const KEY: &str = match option_env!("STARFALL_UPDATE_KEY") {
    Some(key) => key,
    None => include_str!("update.pub"),
};
const LARGEST: u64 = 200 << 20;

/// A newer version than this one.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    pub news: Vec<String>,
    /// Nothing, if the person has to install it themselves.
    part: Option<Part>,
}

/// What it needs on this system.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    file: String,
    signature: Vec<u8>,
}

/// The newer version, if there is one.
pub fn look() -> Result<Option<Update>, String> {
    let list = fetch("update.json", 1 << 16)?;
    check(KEY, &list, &fetch("update.sig", 1 << 10)?)?;
    let list = serde_json::from_slice(&list).map_err(|_| "the list of versions could not be read")?;
    Ok(read(&list, NOW).map(|u| if replace::possible() { u } else { Update { part: None, ..u } }))
}

fn read(list: &Value, now: &str) -> Option<Update> {
    let version = list["version"].as_str()?;
    if number(version)? <= number(now)? {
        return None;
    }
    let part = |of: &Value| {
        let signature = BASE64_STANDARD.decode(of["signature"].as_str()?).ok()?;
        Some(Part { file: of["file"].as_str()?.into(), signature })
    };
    let news = list["news"].as_array().into_iter().flatten().filter_map(|n| Some(n.as_str()?.into())).take(4);
    let part = if list["voice"] == VOICE { part(&list[replace::SYSTEM]) } else { None };
    Some(Update { version: version.into(), news: news.collect(), part })
}

/// "0.10.2" as something to compare.
fn number(version: &str) -> Option<[u64; 3]> {
    let parts: Option<Vec<u64>> = version.split('.').map(|p| p.parse().ok()).collect();
    parts?.try_into().ok()
}

impl Update {
    /// It can be put in place from here.
    pub fn is_ours_to_do(&self) -> bool {
        self.part.is_some()
    }
    fn kept(&self) -> Result<PathBuf, String> {
        Ok(keeps().ok_or("there is no place to keep it")?.join("starfall").join("update").join(&self.version))
    }
    /// Fetches it, unless that was done before.
    pub fn prepare(&self) -> Result<(), String> {
        let Some(part) = &self.part else { return Ok(()) };
        if self.prepared().is_ok() {
            return Ok(());
        }
        let package = fetch(&part.file, LARGEST)?;
        check(KEY, &package, &part.signature)?;
        let kept = self.kept()?;
        let folder = kept.parent().ok_or("there is no place to keep it")?;
        // An older one was never put in place, and never will be.
        let _ = std::fs::remove_dir_all(folder);
        std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&kept, package)).map_err(|e| e.to_string())
    }
    /// As it was signed, whatever happened to the file since.
    fn prepared(&self) -> Result<Vec<u8>, String> {
        let part = self.part.as_ref().ok_or("it has to be installed by hand")?;
        let package = std::fs::read(self.kept()?).map_err(|e| e.to_string())?;
        check(KEY, &package, &part.signature).map(|_| package)
    }
    /// From the next start on this is the program.
    pub fn install(&self) -> Result<(), String> {
        replace::replace(&self.prepared()?, &self.version)?;
        let _ = std::fs::remove_file(self.kept()?);
        Ok(())
    }
}

fn fetch(file: &str, most: u64) -> Result<Vec<u8>, String> {
    let wait = Some(Duration::from_secs(600));
    let answer = crate::net::agent().get(format!("{PLACE}/{file}")).config().timeout_global(wait).build().call();
    let mut answer = answer.map_err(|e| e.to_string())?;
    if answer.status() != 200 {
        return Err(format!("{file}: {}", answer.status()));
    }
    answer.body_mut().with_config().limit(most).read_to_vec().map_err(|e| e.to_string())
}

fn check(key: &str, what: &[u8], signature: &[u8]) -> Result<(), String> {
    let key = BASE64_STANDARD.decode(key.trim()).ok().and_then(|k| PublicKey::from_slice(&k).ok());
    let (Some(key), Ok(signature)) = (key, Signature::from_slice(signature)) else {
        return Err("it is not signed".into());
    };
    key.verify(what, &signature).map_err(|_| "it is not signed by starfall".into())
}

