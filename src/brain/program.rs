//! Claude Code and Codex on this computer: which copy works, and whether the person is signed in to it.
//! Every copy has to answer before it is used, wherever it was found.
use super::trouble::{Kind, Trouble};
use super::{account, Plan};
use crate::machine::locate;
use crate::machine::run::quietly;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A virus scanner may read a new program through first.
const ANSWER: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Known {
    /// The person showed us this one.
    chosen: Option<PathBuf>,
    works: Option<(PathBuf, String)>,
    /// Those that answered, but could not hold a conversation.
    bad: Vec<PathBuf>,
}

static KNOWN: Mutex<[Known; 2]> = Mutex::new([
    const { Known { chosen: None, works: None, bad: vec![] } },
    const { Known { chosen: None, works: None, bad: vec![] } },
]);

fn known<T>(plan: Plan, look: impl FnOnce(&mut Known) -> T) -> T {
    look(&mut KNOWN.lock().unwrap_or_else(|e| e.into_inner())[plan as usize % 2])
}

pub fn name(plan: Plan) -> &'static str {
    match plan {
        Plan::Claude => "Claude Code",
        _ => "Codex",
    }
}
/// Where one gets it.
pub fn page(plan: Plan) -> &'static str {
    match plan {
        Plan::Claude => "https://claude.com/product/claude-code",
        _ => "https://openai.com/codex",
    }
}

/// Waits for a program that only says something and ends. It is ended if it does not.
fn answer(command: &mut Command) -> Result<(i32, String), String> {
    let quiet = quietly(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = quiet.spawn().map_err(|e| e.to_string())?;
    let read = |from: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut words = vec![];
            let _ = from.map(|mut f| f.read_to_end(&mut words));
            String::from_utf8_lossy(&words).into_owned()
        })
    };
    let out = read(child.stdout.take().map(|o| Box::new(o) as _));
    let errors = read(child.stderr.take().map(|o| Box::new(o) as _));
    let code = ended(&mut child, ANSWER).ok_or("it did not answer")?;
    let said = out.join().unwrap_or_default() + &errors.join().unwrap_or_default();
    Ok((code, said.trim().into()))
}

fn ended(child: &mut Child, limit: Duration) -> Option<i32> {
    let began = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.code().unwrap_or(-1)),
            Ok(None) if began.elapsed() < limit => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// Which of the two this is, and its version: "codex-cli 0.160.0", "2.1.351 (Claude Code)".
fn introduce(program: &Path) -> Result<(Plan, String), String> {
    let (code, said) = answer(Command::new(program).arg("--version"))?;
    let low = said.to_lowercase();
    let plan = if low.contains("claude code") {
        Plan::Claude
    } else if low.contains("codex") {
        Plan::ChatGpt
    } else {
        return Err(format!("it ended with {code} and did not say what it is"));
    };
    if code != 0 {
        return Err(format!("it ended with {code}"));
    }
    let version = said.split_whitespace().find(|w| w.starts_with(|c: char| c.is_ascii_digit()));
    Ok((plan, version.unwrap_or("?").into()))
}
