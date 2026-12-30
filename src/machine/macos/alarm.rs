//! One alarm: at this time the system starts starfall, also if it is closed. A Mac that sleeps does it when it wakes.
use objc2_core_foundation::CFString;
use objc2_core_graphics::CGSessionCopyCurrentDictionary;
use std::io::{Error, Result};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

const NAME: &str = "app.starfall.alarm";
/// The one that runs looks at the clock itself. When the person signs in it is asked too, for a Mac that was off when
/// the time came, and does nothing while that time is still ahead.
const START: &str =
    r#"[ "$(/bin/date +%Y%m%d%H%M)" -lt "$2" ] || /usr/bin/pgrep -xq starfall || /usr/bin/open -g "$0" --args "$1""#;

extern "C" {
    fn getuid() -> u32;
}

fn launchctl(words: &[&str]) -> Result<()> {
    let said = Command::new("/bin/launchctl").args(words).stdin(Stdio::null()).output()?;
    let why = || Error::other(String::from_utf8_lossy(&said.stderr).trim().to_string());
    said.status.success().then_some(()).ok_or_else(why)
}

fn agent(app: &str, [year, month, day, hour, minute]: [i64; 5]) -> String {
    let plain = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let due = format!("{year:04}{month:02}{day:02}{hour:02}{minute:02}");
    let words =
        ["/bin/sh", "-c", START, app, crate::machine::WAKE, &due].map(|w| format!("<string>{}</string>", plain(w)));
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{NAME}</string>
<key>ProgramArguments</key><array>{}</array>
<key>RunAtLoad</key><true/>
<key>StartCalendarInterval</key><dict>
<key>Month</key><integer>{month}</integer><key>Day</key><integer>{day}</integer>
<key>Hour</key><integer>{hour}</integer><key>Minute</key><integer>{minute}</integer>
</dict></dict></plist>"#,
        words.concat()
    )
}

/// Year, month, day, hour and minute on the wall. None takes it away.
pub fn set(at: Option<[i64; 5]>) -> Result<()> {
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or(std::io::ErrorKind::NotFound)?;
    let folder = home.join("Library/LaunchAgents");
    let file = folder.join(format!("{NAME}.plist"));
    let user = format!("gui/{}", unsafe { getuid() });
    // It may not be there at all.
    let _ = launchctl(&["bootout", &format!("{user}/{NAME}")]);
    let Some(at) = at else {
        let _ = std::fs::remove_file(file);
        return Ok(());
    };
    let program = std::env::current_exe()?;
    let app = program.ancestors().nth(3).filter(|a| a.extension().is_some_and(|e| e == "app")).unwrap_or(&program);
    std::fs::create_dir_all(folder)?;
    std::fs::write(&file, agent(&app.to_string_lossy(), at))?;
    launchctl(&["bootstrap", &user, &file.to_string_lossy()])
}

/// The person has to sign in first. Nothing of ours can be read or pressed meanwhile.
pub fn is_locked() -> bool {
    let Some(now) = CGSessionCopyCurrentDictionary() else { return true };
    let key = CFString::from_static_str("CGSSessionScreenIsLocked");
    unsafe { now.contains_ptr_key((&*key as *const CFString).cast()) }
}

/// While an agent works alone, nobody moves the mouse to keep the computer awake.
pub fn stay_awake(on: bool) {
    static AWAKE: Mutex<Option<Child>> = Mutex::new(None);
    let mut awake = AWAKE.lock().unwrap();
    if let Some(mut one) = awake.take() {
        let _ = one.kill().and_then(|_| one.wait());
    }
    if on {
        let ours = std::process::id().to_string();
        *awake = Command::new("/usr/bin/caffeinate").args(["-di", "-w", &ours]).spawn().ok()
    }
}
