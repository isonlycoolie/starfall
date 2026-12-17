//! The person's ChatGPT plan, through the Codex they signed in to. starfall never sees the login.
use super::{pipe::Pipe, Brain};
use crate::machine::locate;
use serde_json::{json, Value};
use std::process::Command;

pub struct ChatGpt {
    pipe: Pipe,
    thread: String,
    effort: String,
    calls: u64,
}

/// The models this person's plan has, best known first.
pub fn models() -> Result<Vec<String>, String> {
    let list = ChatGpt::connect("low")?.call("model/list", json!({}))?;
    let shown = list["data"].as_array().into_iter().flatten().filter(|m| m["hidden"] != true);
    Ok(shown.filter_map(|m| m["model"].as_str().or(m["id"].as_str())).map(String::from).collect())
}

impl ChatGpt {
    fn connect(effort: &str) -> Result<ChatGpt, String> {
        let mut c = Command::new(locate::codex().ok_or("Codex is not installed")?);
        // It has our actions and nothing else: no shell, no web, no plug-ins of the person's.
        c.args(["app-server", "-c", "notify=[]", "-c", "web_search=\"disabled\""]);
        for off in ["shell_tool", "plugins", "apps", "computer_use", "memories", "multi_agent", "image_generation"] {
            c.args(["-c", &format!("features.{off}=false")]);
        }
        let mut me = ChatGpt { pipe: Pipe::start(&mut c)?, thread: String::new(), effort: effort.into(), calls: 0 };
        let client = json!({"name": "starfall", "title": "starfall", "version": env!("CARGO_PKG_VERSION")});
        me.call("initialize", json!({"clientInfo": client, "capabilities": null}))?;
        me.pipe.send(&json!({"method": "initialized"}))?;
        Ok(me)
    }
    pub fn start(model: &str, effort: &str, rules: &str) -> Result<ChatGpt, String> {
        let mut me = ChatGpt::connect(effort)?;
        let start = json!({
            "model": model,
            "baseInstructions": rules,
            "config": me.without_plugins()?,
            "ephemeral": true,
            "sandbox": "read-only",
            "approvalPolicy": "never",
        });
        let started = me.call("thread/start", start)?;
        me.thread = started["thread"]["id"].as_str().ok_or("Codex did not start a conversation")?.into();
        Ok(me)
    }
    /// The person's own connected servers would start with every conversation. Each has to be turned off by name.
    fn without_plugins(&mut self) -> Result<Value, String> {
        let own = self.call("config/read", json!({"includeLayers": false}))?;
        let servers = own["config"]["mcp_servers"].as_object().cloned().unwrap_or_default();
        Ok(servers.keys().map(|name| (format!("mcp_servers.{name}.enabled"), json!(false))).collect())
    }
    fn send(&mut self, method: &str, params: Value) -> Result<u64, String> {
        self.calls += 1;
        self.pipe.send(&json!({"id": self.calls, "method": method, "params": params}))?;
        Ok(self.calls)
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params)?;
        loop {
            let m = self.pipe.next()?;
            if m["id"] == id && m["method"].is_null() {
                return reply(&m);
            }
        }
    }
}

fn reply(m: &Value) -> Result<Value, String> {
    match m["error"]["message"].as_str() {
        Some(e) => Err(e.into()),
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
