//! The person's ChatGPT plan, through the Codex they signed in to. starfall never sees the login.
//! What it says: https://developers.openai.com/codex/app-server.
use super::trouble::{Kind, Trouble};
use super::wait::{Gone, Patience, START, THINK};
use super::{account, pipe::Pipe, Brain, Plan};
use serde_json::{json, Value};

pub struct ChatGpt {
    pipe: Pipe,
    thread: String,
    /// What it works on now.
    turn: Value,
    effort: String,
    calls: u64,
    begun: bool,
}

fn trouble(kind: Kind, detail: impl Into<String>) -> Trouble {
    Trouble::of(Plan::ChatGpt, kind, detail)
}

/// The models this person's plan has, best known first.
pub fn models(account: &str) -> Result<Vec<String>, Trouble> {
    Ok(listed(account)?.into_iter().map(|(m, _)| m).collect())
}
/// The one the plan itself would take.
pub fn usual_model(account: &str) -> Result<Option<String>, Trouble> {
    let all = listed(account)?;
    Ok(all.iter().find(|(_, usual)| *usual).or(all.first()).map(|(m, _)| m.clone()))
}
fn listed(account: &str) -> Result<Vec<(String, bool)>, Trouble> {
    let list = ChatGpt::connect(account, "low")?.call("model/list", json!({}))?;
    let shown = list["data"].as_array().into_iter().flatten().filter(|m| m["hidden"] != true);
    let name = |m: &Value| m["model"].as_str().or(m["id"].as_str()).map(String::from);
    Ok(shown.filter_map(|m| Some((name(m)?, m["isDefault"] == true))).collect())
}

/// What a failed turn means for the person.
fn kind(error: &Value) -> Kind {
    let (info, said) = (&error["codexErrorInfo"], error["message"].as_str().unwrap_or(""));
    match info.as_str() {
        Some("usageLimitExceeded") => Kind::Limit,
        Some("unauthorized") => Kind::SignedOut,
        Some("contextWindowExceeded") => Kind::Long,
        Some("serverOverloaded" | "internalServerError") => Kind::Busy,
        _ if said.contains("model_not_found") => Kind::NoModel,
        // {"httpConnectionFailed": {"httpStatusCode": 503}}
        None if info.is_object() => {
            let status = info.as_object().and_then(|o| o.values().next()).map(|v| &v["httpStatusCode"]);
            Kind::of_status(status.and_then(Value::as_u64))
        }
        _ => Kind::Other,
    }
}

impl ChatGpt {
    fn connect(account: &str, effort: &str) -> Result<ChatGpt, Trouble> {
        let mut c = account::program(Plan::ChatGpt, account)?;
        // It has our actions and nothing else: no shell, no web, no plug-ins of the person's.
        c.args(["app-server", "-c", "notify=[]", "-c", "web_search=\"disabled\""]);
        for off in ["shell_tool", "plugins", "apps", "computer_use", "memories", "multi_agent", "image_generation"] {
            c.args(["-c", &format!("features.{off}=false")]);
        }
        let pipe = Pipe::start(&mut c).map_err(|e| trouble(Kind::Broken, e))?;
        let mut me =
            ChatGpt { pipe, thread: String::new(), turn: Value::Null, effort: effort.into(), calls: 0, begun: false };
        let client = json!({"name": "starfall", "title": "starfall", "version": env!("CARGO_PKG_VERSION")});
        me.call("initialize", json!({"clientInfo": client, "capabilities": null}))?;
        me.pipe.send(&json!({"method": "initialized"})).map_err(|e| me.lost(e))?;
        me.begun = true;
        Ok(me)
    }
    pub fn start(account: &str, model: &str, effort: &str, rules: &str) -> Result<ChatGpt, Trouble> {
        let mut me = ChatGpt::connect(account, effort)?;
        let start = json!({
            "model": model,
            "baseInstructions": rules,
            "config": me.without_plugins()?,
            "ephemeral": true,
            "sandbox": "read-only",
            "approvalPolicy": "never",
        });
        let started = me.call("thread/start", start)?;
        me.thread = started["thread"]["id"].as_str().ok_or(trouble(Kind::Broken, "no conversation"))?.into();
        Ok(me)
    }
    /// The person's own connected servers would start with every conversation. Each has to be turned off by name.
    fn without_plugins(&mut self) -> Result<Value, Trouble> {
        let own = self.call("config/read", json!({"includeLayers": false}))?;
        let servers = own["config"]["mcp_servers"].as_object().cloned().unwrap_or_default();
        Ok(servers.keys().map(|name| (format!("mcp_servers.{name}.enabled"), json!(false))).collect())
    }
    fn lost(&self, why: Gone) -> Trouble {
        let t = Trouble::gone(Plan::ChatGpt, why, self.pipe.complaint());
        // One that never said a word cannot work with us.
        if self.begun {
            t
        } else {
            Trouble { kind: Kind::Broken, ..t }
        }
    }
    /// When the limit that is reached ends.
    fn limit_ends(&mut self) -> Option<u64> {
        let limits = self.call("account/rateLimits/read", json!(null)).ok()?["rateLimits"].take();
        let full = ["primary", "secondary"].map(|w| &limits[w]).into_iter();
        full.filter(|w| w["usedPercent"].as_f64().is_some_and(|p| p >= 100.0))
            .filter_map(|w| w["resetsAt"].as_u64())
            .max()
    }
    fn send(&mut self, method: &str, params: Value) -> Result<u64, Trouble> {
        self.calls += 1;
        self.pipe.send(&json!({"id": self.calls, "method": method, "params": params})).map_err(|e| self.lost(e))?;
        Ok(self.calls)
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value, Trouble> {
        let id = self.send(method, params)?;
        loop {
            let m = self.pipe.next(START).map_err(|e| self.lost(e))?;
            if m["id"] == id && m["method"].is_null() {
                return reply(&m);
            }
        }
    }
}

fn reply(m: &Value) -> Result<Value, Trouble> {
    match m["error"]["message"].as_str() {
        Some(e) => Err(trouble(Kind::Other, e)),
        None => Ok(m["result"].clone()),
    }
}

impl ChatGpt {
    /// Hears the turn to its end. `id` is our question.
    fn listen(&mut self, id: u64, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
        let (mut part, mut patience) = (Value::Null, Patience::default());
        loop {
            let m = self.pipe.next(THINK).map_err(|e| self.lost(e))?;
            let p = &m["params"];
            match m["method"].as_str() {
                None if m["id"] == id => self.turn = reply(&m)?["turn"]["id"].take(),
                Some("item/agentMessage/delta") => {
                    patience.renew();
                    // It may answer in several messages. Each begins a new line.
                    if p["itemId"] != part {
                        part = p["itemId"].clone();
                        on("\n")
                    }
                    on(p["delta"].as_str().unwrap_or(""))
                }
                Some("error") if p["willRetry"] == true && patience.ends(kind(&p["error"])) => {
                    return Err(trouble(kind(&p["error"]), p["error"].to_string()));
                }
                Some("turn/completed") => {
                    self.pipe.owes = false;
                    let turn = &p["turn"];
                    if turn["status"] == "completed" {
                        return Ok(());
                    }
                    let kind = kind(&turn["error"]);
                    let until = if kind == Kind::Limit { self.limit_ends() } else { None };
                    return Err(Trouble { until, ..trouble(kind, turn["error"].to_string()) });
                }
                _ => {}
            }
        }
    }
}

impl Brain for ChatGpt {
    fn ended(&mut self) -> bool {
        self.pipe.ended()
    }
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
        if self.pipe.owes {
            let _ = self.send("turn/interrupt", json!({"threadId": self.thread, "turnId": self.turn}))?;
            let left = self.listen(0, &mut |_| ());
            if self.pipe.owes {
                return left;
            }
        }
        let mut input = vec![json!({"type": "text", "text": text, "text_elements": []})];
        input.extend(picture.map(|png| json!({"type": "image", "url": format!("data:image/png;base64,{png}")})));
        let id = self.send("turn/start", json!({"threadId": self.thread, "input": input, "effort": self.effort}))?;
        self.pipe.owes = true;
        self.listen(id, on)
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
        let of = |info: Value| kind(&json!({"message": "x", "codexErrorInfo": info}));
        assert_eq!(of(json!("usageLimitExceeded")), Kind::Limit);
        assert_eq!(of(json!({"responseStreamDisconnected": {"httpStatusCode": null}})), Kind::Offline);
        assert_eq!(of(json!({"httpConnectionFailed": {"httpStatusCode": 401}})), Kind::SignedOut);
        assert_eq!(of(json!("somethingNew")), Kind::Other);
        let gone = json!({"message": "{\"code\":\"model_not_found\"}", "codexErrorInfo": "other"});
        assert_eq!(kind(&gone), Kind::NoModel);
    }
}
