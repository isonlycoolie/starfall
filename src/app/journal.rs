//! What each job did and how long each part took, kept on this computer for two days, so a job that stalled can be
//! understood afterwards. Never sent anywhere.
use crate::machine::run::keeps;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const DAY: u64 = 86_400;
const KEPT_DAYS: u64 = 2;
/// What the AI was told is cut here: enough to follow a job, not a copy of every screen.
const TOLD: usize = 600;

static OPEN: Mutex<()> = Mutex::new(());

fn folder() -> Option<PathBuf> {
    Some(keeps()?.join("starfall").join("log"))
}

fn now() -> (u64, String) {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let s = ms / 1000;
    (s / DAY, format!("{:02}:{:02}:{:02}.{:03}Z", s % DAY / 3600, s % 3600 / 60, s % 60, ms % 1000))
}

/// One line, at the end of today's file. Files older than two days are deleted when a new day's begins.
pub fn write(what: &str) {
    let Some(dir) = folder() else { return };
    let _one = OPEN.lock().unwrap_or_else(|b| b.into_inner());
    let (day, at) = now();
    let file = dir.join(format!("day-{day}.txt"));
    if !file.exists() {
        let _ = fs::create_dir_all(&dir);
        for old in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = old.file_name().to_string_lossy().to_string();
            let past = name.strip_prefix("day-").and_then(|n| n.strip_suffix(".txt")?.parse::<u64>().ok());
            if past.is_some_and(|p| p + KEPT_DAYS <= day) {
                let _ = fs::remove_file(old.path());
            }
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(file) {
        let one_line = what.replace('\n', " / ");
        let _ = writeln!(f, "{at} {one_line}");
    }
}

pub fn told(text: &str) -> String {
    let cut: String = text.chars().take(TOLD).collect();
    if cut.len() < text.len() {
        format!("{cut}…")
    } else {
        cut
    }
}
