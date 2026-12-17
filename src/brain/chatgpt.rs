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

impl Brain for ChatGpt {
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), String> {
        let mut input = vec![json!({"type": "text", "text": text, "text_elements": []})];
        input.extend(picture.map(|png| json!({"type": "image", "url": format!("data:image/png;base64,{png}")})));
        let id = self.send("turn/start", json!({"threadId": self.thread, "input": input, "effort": self.effort}))?;
        let mut part = Value::Null;
        loop {
            let m = self.pipe.next()?;
            // It may answer in several messages. Each begins a new line.
            if m["method"] == "item/agentMessage/delta" && m["params"]["itemId"] != part {
                part = m["params"]["itemId"].clone();
                on("\n")
            }
            match m["method"].as_str() {
                None if m["id"] == id => drop(reply(&m)?),
                Some("item/agentMessage/delta") => on(m["params"]["delta"].as_str().unwrap_or("")),
                Some("turn/completed") => {
                    let turn = &m["params"]["turn"];
                    let why = turn["error"]["message"].as_str().unwrap_or("it stopped");
                    return if turn["status"] == "completed" { Ok(()) } else { Err(why.into()) };
                }
                _ => {}
            }
        }
    }
}
