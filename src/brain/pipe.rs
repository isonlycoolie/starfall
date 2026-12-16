//! Talking to a program through its pipes, one JSON message per line.
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// Ends the program when dropped.
pub struct Pipe {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

impl Pipe {
    /// Starts it in an empty folder, so it has no project of the person's in front of it.
    pub fn start(command: &mut Command) -> Result<Pipe, String> {
        let empty = std::env::temp_dir().join("starfall-empty");
        let _ = std::fs::create_dir_all(&empty);
        command.current_dir(empty).creation_flags(CREATE_NO_WINDOW.0);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut child = command.spawn().map_err(|e| format!("the AI did not start: {e}"))?;
        let (to, from) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        Ok(Pipe { child, to, from })
    }
    pub fn send(&mut self, message: &Value) -> Result<(), String> {
        writeln!(self.to, "{message}").and_then(|_| self.to.flush()).map_err(|e| format!("the AI is gone: {e}"))
    }
    pub fn next(&mut self) -> Result<Value, String> {
        let mut line = String::new();
        loop {
            line.clear();
            match self.from.read_line(&mut line) {
                Ok(0) => return Err("the AI ended the conversation".into()),
                Ok(_) => {}
                Err(e) => return Err(format!("the AI is gone: {e}")),
            }
            if let Ok(v) = serde_json::from_str(&line) {
                return Ok(v);
            }
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
