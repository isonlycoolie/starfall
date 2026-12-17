//! The person's own Claude Code, signed in by them and unmodified. starfall never sees the login.
use super::{account, pipe::Pipe, Brain, Plan};
use serde_json::json;

pub struct Claude(Pipe);

impl Claude {
    pub fn start(account: &str, model: &str, effort: &str, rules: &str) -> Result<Claude, String> {
        let mut c = account::program(Plan::Claude, account)?;
        c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
        c.args(["--include-partial-messages", "--no-session-persistence"]);
        c.args(["--safe-mode", "--strict-mcp-config", "--tools", ""]); // it has our actions and nothing else
        c.args(["--model", model, "--effort", effort, "--system-prompt", rules]);
        Ok(Claude(Pipe::start(&mut c)?))
    }
}

impl Brain for Claude {
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), String> {
        let mut content = vec![json!({"type": "text", "text": text})];
        content.extend(
            picture.map(
                |png| json!({"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": png}}),
            ),
        );
        self.0.send(&json!({"type": "user", "message": {"role": "user", "content": content}}))?;
        loop {
            let m = self.0.next()?;
            if m["type"] == "stream_event" {
                if let Some(words) = m["event"]["delta"]["text"].as_str() {
                    on(words)
                }
            } else if m["type"] == "result" {
                let refused = m["is_error"] == true;
                return if refused { Err(m["result"].as_str().unwrap_or("it refused").into()) } else { Ok(()) };
            }
        }
    }
}
