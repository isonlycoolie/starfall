//! Talking to a program through its pipes, one JSON message per line.
use super::wait::{self, Gone};
use crate::machine::run::quietly;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Ends the program when dropped.
pub struct Pipe {
    child: Child,
    to: ChildStdin,
    from: Receiver<Value>,
    /// The last it complained about, for the details.
    complaints: Arc<Mutex<String>>,
    /// The person can stop what it is asked from now on.
    pub heeds: bool,
    /// Its last answer was not heard to the end, so the rest of it comes first.
    pub owes: bool,
}

impl Pipe {
    /// Starts it in an empty folder, so it has no project of the person's in front of it.
    pub fn start(command: &mut Command) -> Result<Pipe, String> {
        let empty = std::env::temp_dir().join("starfall-empty");
        let _ = std::fs::create_dir_all(&empty);
        quietly(command.current_dir(empty));
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|e| format!("it did not start: {e}"))?;
        let (Some(to), Some(out), Some(errors)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            return Err("it has no pipes".into());
        };
        let (send, from) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if serde_json::from_str(&line).is_ok_and(|v| send.send(v).is_err()) {
                    return;
                }
            }
        });
        let complaints = Arc::<Mutex<String>>::default();
        let theirs = complaints.clone();
        std::thread::spawn(move || keep_last(errors, &theirs));
        Ok(Pipe { child, to, from, complaints, heeds: false, owes: false })
    }
    pub fn send(&mut self, message: &Value) -> Result<(), Gone> {
        writeln!(self.to, "{message}").and_then(|_| self.to.flush()).map_err(|_| Gone::Ended)
    }
    pub fn next(&mut self, limit: Duration) -> Result<Value, Gone> {
        wait::next(&self.from, limit, self.heeds)
    }
    pub fn ended(&mut self) -> bool {
        self.child.try_wait().is_ok_and(|how| how.is_some())
    }
    pub fn complaint(&self) -> String {
        self.complaints.lock().map(|c| c.trim().to_string()).unwrap_or_default()
    }
}

/// It has to be read, or the program would wait for us to. Only the end is of use.
fn keep_last(mut errors: impl Read, to: &Mutex<String>) {
    const MOST: usize = 600;
    let mut some = [0u8; 1024];
    while let Ok(n @ 1..) = errors.read(&mut some) {
        let Ok(mut kept) = to.lock() else { return };
        *kept += &String::from_utf8_lossy(&some[..n]);
        let extra = kept.chars().count().saturating_sub(MOST);
        *kept = kept.chars().skip(extra).collect()
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
