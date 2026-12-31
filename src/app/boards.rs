//! Every board of before, each in a locked file of its own, by the number of its conversation.
use super::home::on_window;
use crate::brain::{Kind, Trouble};
use crate::locked::{Found, Locked};
use crate::machine::secret;
use serde_json::{json, Value};
use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::JoinHandle;

const FILE: Locked = Locked { name: "board", lock: secret::seal, unlock: secret::unseal };

type Kept = (u64, Vec<String>);

#[derive(Default)]
pub struct Boards {
    there: OnceCell<RefCell<HashSet<u64>>>,
    /// Writes them, so that no pen waits for a disk.
    writer: RefCell<Option<(mpsc::Sender<Kept>, JoinHandle<()>)>>,
}

fn file(id: u64) -> Option<PathBuf> {
    Some(FILE.file()?.with_file_name(format!("board-{id}.json")))
}
fn number(name: &str) -> Option<u64> {
    name.strip_prefix("board-")?.strip_suffix(".json")?.parse().ok()
}

impl Boards {
    fn all(&self) -> &RefCell<HashSet<u64>> {
        self.there.get_or_init(|| {
            let folder = FILE.file().and_then(|f| std::fs::read_dir(f.parent()?).ok());
            let names = folder.into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok());
            RefCell::new(names.filter_map(|n| number(&n)).collect())
        })
    }
    pub fn has(&self, id: u64) -> bool {
        self.all().borrow().contains(&id)
    }
    pub fn load(&self, id: u64) -> Vec<String> {
        // The last lines of it may still be on their way.
        self.finish();
        let Some(file) = file(id).filter(|_| self.has(id)) else { return vec![] };
        let Found::Open(v) = FILE.read(&file) else { return vec![] };
        let lines = v.as_array().into_iter().flatten();
        lines.filter_map(Value::as_str).map(String::from).collect()
    }
