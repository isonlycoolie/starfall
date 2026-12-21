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
    let said = out.join().unwrap_or_default() + &*errors.join().unwrap_or_default();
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

/// Everywhere it may be. To try starfall as on another computer, STARFALL_PROGRAMS names the only folder to look in.
fn places(plan: Plan) -> Vec<PathBuf> {
    let claude = plan == Plan::Claude;
    if let Some(only) = std::env::var_os("STARFALL_PROGRAMS") {
        let file = format!("{}{}", if claude { "claude" } else { "codex" }, std::env::consts::EXE_SUFFIX);
        return vec![PathBuf::from(only).join(file)];
    }
    if claude {
        locate::claude()
    } else {
        locate::codex()
    }
}

/// A copy that works. It is looked for once, and again when it is gone: an app moves it with every update.
pub fn find(plan: Plan) -> Result<PathBuf, Trouble> {
    let (chosen, works, bad) = known(plan, |k| (k.chosen.clone(), k.works.clone(), k.bad.clone()));
    if let Some((program, _)) = works.filter(|(p, _)| p.is_file()) {
        return Ok(program);
    }
    let mut why = vec![];
    for program in chosen.into_iter().chain(places(plan)).filter(|p| p.is_file()) {
        if why.iter().any(|(p, _)| *p == program) {
            continue;
        }
        let said =
            if bad.contains(&program) { Err("it could not start a conversation".into()) } else { introduce(&program) };
        match said {
            Ok((is, version)) if is == plan => {
                known(plan, |k| k.works = Some((program.clone(), version)));
                return Ok(program);
            }
            Ok(_) => why.push((program, "it is another program".to_string())),
            Err(e) => why.push((program, e)),
        }
    }
    let detail: Vec<String> = why.iter().map(|(p, e)| format!("{}: {e}", p.display())).collect();
    Err(Trouble::of(plan, if why.is_empty() { Kind::Missing } else { Kind::Broken }, detail.join("\n")))
}

/// Is everything there that it needs? Takes a moment.
pub fn check(plan: Plan, wanted: &str) -> Result<(), Trouble> {
    find(plan)?;
    let account = account::pick(plan, wanted)?;
    match account::signed_in(plan, &account) {
        Some(false) => Err(Trouble::of(plan, Kind::SignedOut, "")),
        _ => Ok(()),
    }
}

/// This copy answers but cannot work with us. True if there is another one to try.
pub fn give_up_on(plan: Plan) -> bool {
    known(plan, |k| k.bad.extend(k.works.take().map(|w| w.0)));
    find(plan).is_ok()
}
/// Looks everywhere again, also at what did not work before.
pub fn look_again(plan: Plan) {
    known(plan, |k| (k.works, k.bad) = (None, vec![]));
    account::forget(plan)
}

/// What the person chose before, from the settings.
pub fn use_chosen(plan: Plan, program: &str) {
    known(plan, |k| k.chosen = Some(PathBuf::from(program)).filter(|p| !p.as_os_str().is_empty()))
}
/// The person shows us a program. It has to be one of the two, and says itself which.
pub fn choose(program: &Path) -> Result<(Plan, PathBuf), String> {
    let program = locate::meant(program);
    let (plan, version) = introduce(&program)?;
    look_again(plan);
    known(plan, |k| (k.chosen, k.works) = (Some(program.clone()), Some((program.clone(), version))));
    Ok((plan, program))
}

/// For the details: the copy in use and its version.
pub fn describe(plan: Plan) -> String {
    known(plan, |k| k.works.as_ref().map(|(p, v)| format!("{v} at {}", p.display()))).unwrap_or("none works".into())
}

/// Lets its own program ask the person to sign in, in their browser. It ends once they did, or gave up.
pub fn sign_in(plan: Plan, wanted: &str) -> Result<Child, Trouble> {
    find(plan)?;
    let account = account::pick(plan, wanted).unwrap_or_else(|_| account::usual(plan).into());
    let mut c = account::program(plan, &account)?;
    c.args(if plan == Plan::Claude { &["auth", "login"][..] } else { &["login"] });
    let quiet = quietly(&mut c).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    quiet.spawn().map_err(|e| Trouble::of(plan, Kind::Broken, e.to_string()))
}

/// Asks one of its accounts something that only needs an answer.
pub(super) fn ask(command: &mut Command) -> Result<(i32, String), String> {
    answer(command)
}
