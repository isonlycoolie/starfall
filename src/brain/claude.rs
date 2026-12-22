//! The person's own Claude Code, signed in by them and unmodified. starfall never sees the login.
//! What it says about errors: https://code.claude.com/docs/en/agent-sdk/typescript and /headless.
use super::trouble::{Kind, Trouble};
use super::wait::{Gone, Patience, START, THINK};
use super::{account, pipe::Pipe, Brain, Plan};
use serde_json::{json, Value};

pub struct Claude {
    pipe: Pipe,
    begun: bool,
}

fn kind(error: &str, status: &Value) -> Kind {
    match error {
        "authentication_failed" | "oauth_org_not_allowed" => Kind::SignedOut,
        "billing_error" => Kind::NoCredit,
        "rate_limit" => Kind::Limit,
        "overloaded" | "server_error" => Kind::Busy,
        "model_not_found" => Kind::NoModel,
        // Without any answer it is "unknown" too.
        "unknown" => Kind::of_status(status.as_u64()),
        _ => Kind::Other,
    }
}

impl Claude {
    pub fn start(account: &str, model: &str, effort: &str, rules: &str) -> Result<Claude, Trouble> {
        let mut c = account::program(Plan::Claude, account)?;
        c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
        c.args(["--include-partial-messages", "--no-session-persistence"]);
        c.args(["--safe-mode", "--strict-mcp-config", "--tools", ""]); // it has our actions and nothing else
        c.args(["--model", model, "--effort", effort, "--system-prompt", rules]);
        let pipe = Pipe::start(&mut c).map_err(|e| Trouble::of(Plan::Claude, Kind::Broken, e))?;
        Ok(Claude { pipe, begun: false })
    }
    fn lost(&self, why: Gone) -> Trouble {
        let t = Trouble::gone(Plan::Claude, why, self.pipe.complaint());
        // One that never said a word cannot work with us.
        if self.begun {
            t
        } else {
            Trouble { kind: Kind::Broken, ..t }
        }
    }
    fn listen(&mut self, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
        let trouble = |kind, detail: &str| Trouble::of(Plan::Claude, kind, detail);
        let (mut patience, mut wrong, mut until) = (Patience::default(), Kind::Other, None);
        loop {
            let m = self.pipe.next(if self.begun { THINK } else { START }).map_err(|e| self.lost(e))?;
            self.begun = true;
            match (m["type"].as_str(), m["subtype"].as_str()) {
                (Some("stream_event"), _) => {
                    patience.renew();
                    if let Some(words) = m["event"]["delta"]["text"].as_str() {
                        on(words)
                    }
                }
                (Some("system"), Some("api_retry")) => {
                    let kind = kind(m["error"].as_str().unwrap_or("unknown"), &m["error_status"]);
                    if patience.ends(kind) {
                        return Err(trouble(kind, &m.to_string()));
                    }
                }
                (Some("assistant"), _) if m["error"].is_string() => {
                    wrong = kind(m["error"].as_str().unwrap_or(""), &m["api_error_status"])
                }
                (Some("rate_limit_event"), _) if m["rate_limit_info"]["status"] == "rejected" => {
                    until = m["rate_limit_info"]["resetsAt"].as_u64()
                }
                (Some("result"), _) => {
                    self.pipe.owes = false;
                    if m["is_error"] != true {
                        return Ok(());
                    }
                    let said = m["result"].as_str().unwrap_or("");
                    if wrong == Kind::Other && said.to_lowercase().contains("prompt is too long") {
                        wrong = Kind::Long
                    }
                    return Err(Trouble { until, ..trouble(wrong, said) });
                }
                _ => {}
            }
        }
    }
}

impl Brain for Claude {
    fn ended(&mut self) -> bool {
        self.pipe.ended()
    }
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
        if self.pipe.owes {
            let left = self.listen(&mut |_| ());
            if self.pipe.owes {
                return left;
            }
        }
        let mut content = vec![json!({"type": "text", "text": text})];
        content.extend(
            picture.map(
                |png| json!({"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": png}}),
            ),
        );
        let said = self.pipe.send(&json!({"type": "user", "message": {"role": "user", "content": content}}));
        said.map_err(|e| self.lost(e))?;
        self.pipe.owes = true;
        self.listen(on)
    }
    fn heed(&mut self) {
        self.pipe.heeds = true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_errors_mean_something_to_the_person() {
        assert_eq!(kind("authentication_failed", &Value::Null), Kind::SignedOut);
        assert_eq!(kind("unknown", &Value::Null), Kind::Offline);
        assert_eq!(kind("unknown", &json!(529)), Kind::Busy);
        assert_eq!(kind("something_new", &Value::Null), Kind::Other);
    }
}
