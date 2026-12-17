//! Which of the person's accounts to use. Claude Code and Codex keep each one in a folder of its own,
//! and say themselves which are signed in. Nothing in those folders is read.
use super::Plan;
use crate::machine::{locate, run::quietly};
use serde_json::Value;
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// The ones that were signed in when we last looked, so that not every start has to ask.
static FOUND: Mutex<[Option<String>; 2]> = Mutex::new([None, None]);

/// Where they differ: the usual folder, what is in every such folder, and how to name another one.
fn habits(plan: Plan) -> (&'static str, &'static [&'static str], &'static str) {
    match plan {
        Plan::Claude => (".claude", &[".claude.json"], "CLAUDE_CONFIG_DIR"),
        _ => (".codex", &["auth.json", "config.toml"], "CODEX_HOME"),
    }
}

/// The usual one first, then every other, like `.claude-work`.
pub fn accounts(plan: Plan) -> Vec<String> {
    let (usual, inside, _) = habits(plan);
    let folders = std::env::home_dir().and_then(|h| std::fs::read_dir(h).ok());
    let kept = folders.into_iter().flatten().flatten().filter(|f| inside.iter().any(|i| f.path().join(i).is_file()));
    let names = kept.filter_map(|f| f.file_name().into_string().ok());
    let mut all: Vec<String> = names.filter(|n| n.strip_prefix(usual).is_some_and(|n| n.starts_with('-'))).collect();
    all.sort();
    all.insert(0, usual.into());
    all
}

/// ".claude-work" as the person calls it.
pub fn name(account: &str) -> &str {
    account.split_once('-').map_or("Default", |(_, name)| name)
}

/// Claude Code or Codex, set to one account.
pub fn program(plan: Plan, account: &str) -> Result<Command, String> {
    let found = match plan {
        Plan::Claude => locate::claude().ok_or("Claude Code is not installed")?,
        _ => locate::codex().ok_or("Codex is not installed")?,
    };
    let mut c = Command::new(found);
    // Started from inside another Claude session, it would take itself for a part of that one.
    for (name, _) in std::env::vars() {
        if name == "CLAUDECODE" || (name.starts_with("CLAUDE_") && name != "CLAUDE_CONFIG_DIR") {
            c.env_remove(name);
        }
    }
    let (usual, _, folder) = habits(plan);
    let home = std::env::home_dir().ok_or("there is no home folder")?;
    if account != usual {
        c.env(folder, home.join(account));
    } else if std::env::var_os(folder).is_some_and(|f| accounts(plan).iter().any(|a| home.join(a) == *f)) {
        // Started from a terminal that was set to another of them.
        c.env_remove(folder);
    }
    Ok(c)
}

/// Nothing, if it is too old to say.
pub fn signed_in(plan: Plan, account: &str) -> Option<bool> {
    let mut c = program(plan, account).ok()?;
    let asked: [&str; 2] = if plan == Plan::Claude { ["auth", "status"] } else { ["login", "status"] };
    let said = quietly(c.args(asked)).stdin(Stdio::null()).output().ok()?;
    match plan {
        Plan::Claude => serde_json::from_slice::<Value>(&said.stdout).ok()?["loggedIn"].as_bool(),
        _ => said.status.code().filter(|c| *c < 2).map(|c| c == 0),
    }
}

/// The account to start with: the wanted one, or without a wish the first that is signed in.
pub fn pick(plan: Plan, wanted: &str) -> Result<String, String> {
    let mut all = accounts(plan);
    if all.iter().any(|a| a == wanted) {
        return Ok(wanted.into());
    }
    if let Some(found) = FOUND.lock().unwrap()[plan as usize].clone() {
        return Ok(found);
    }
    if all.len() > 1 {
        let asked: Vec<_> = all.iter().cloned().map(|a| std::thread::spawn(move || signed_in(plan, &a))).collect();
        let states: Vec<_> = asked.into_iter().map(|t| t.join().unwrap_or(None)).collect();
        let best = best(&states).ok_or("None of your accounts is signed in. Sign in to one, then try again.")?;
        all.swap(0, best)
    }
    let found = all.swap_remove(0);
    FOUND.lock().unwrap()[plan as usize] = Some(found.clone());
    Ok(found)
}

/// One that is surely signed in, or else one that did not say.
fn best(states: &[Option<bool>]) -> Option<usize> {
    let first = |state| states.iter().position(|s| *s == state);
    first(Some(true)).or(first(None))
}

/// What to tell a person whose login ended.
pub fn signed_out(plan: Plan, account: &str) -> String {
    let (ai, program) = if plan == Plan::Claude { ("Claude", "claude") } else { ("ChatGPT", "codex") };
    let which = if accounts(plan).len() > 1 { format!(" account “{}”", name(account)) } else { " account".into() };
    format!("Your {ai}{which} is signed out. Run “{program}” in a terminal and sign in, then try again.")
}

/// Look again next time.
pub fn forget(plan: Plan) {
    FOUND.lock().unwrap()[plan as usize] = None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_signed_in_account_is_used() {
        assert_eq!(best(&[Some(false), Some(true), Some(true)]), Some(1));
        assert_eq!(best(&[Some(false), None]), Some(1));
        assert_eq!(best(&[Some(false), Some(false)]), None);
    }
    #[test]
    fn accounts_have_the_names_people_gave_them() {
        assert_eq!((name(".claude-work"), name(".codex-my-team"), name(".codex")), ("work", "my-team", "Default"));
    }
}
