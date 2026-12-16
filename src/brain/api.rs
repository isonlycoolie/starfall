//! Any model behind an OpenAI-compatible address: a company's, a router's, or one running on this computer.
use super::{service::can_talk, Brain, Server};
use crate::net::agent;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::time::Duration;

use ureq::{http, Agent, Body};

pub struct Api {
    agent: Agent,
    server: Server,
    model: String,
    /// Left out once a server says it does not know it.
    effort: Option<String>,
    sees: bool,
    /// The whole conversation goes along every time; the server keeps none of it.
    said: Vec<Value>,
}

/// What went wrong, in words the person can act on.
fn explain(status: u16, body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap_or_default();
    let said = v["error"]["message"].as_str().or(v["error"].as_str()).or(v["message"].as_str()).unwrap_or("");
    match status {
        401 | 403 => "the key was not accepted".into(),
        402 => "this account has no credit left".into(),
        404 if said.is_empty() => "nothing answers at this address, or it has no such model".into(),
        429 => format!("the service is busy or your limit is reached. {said}").trim().into(),
        500.. => "the service has a problem right now".into(),
        _ if said.is_empty() => format!("the service answered {status}"),
        _ => said.chars().take(240).collect(),
    }
}

fn unreachable(e: ureq::Error) -> String {
    match e {
        ureq::Error::BadUri(_) => "this is not an address".into(),
        e => format!("the address could not be reached: {e}"),
    }
}

/// The models a server offers.
pub fn models(server: &Server) -> Result<Vec<String>, String> {
    let mut ask = agent().get(format!("{}/models", server.base()));
    if server.address.contains("api.anthropic.com") {
        // Speaks like the others everywhere but here.
        ask = ask.header("x-api-key", &server.key).header("anthropic-version", "2023-06-01")
    } else if !server.key.is_empty() {
        ask = ask.header("Authorization", format!("Bearer {}", server.key))
    }
    let mut r = ask.config().timeout_global(Some(Duration::from_secs(15))).build().call().map_err(unreachable)?;
    let body = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(explain(r.status().as_u16(), &body));
    }
    let v: Value = serde_json::from_str(&body).map_err(|_| "this address does not speak like an AI service")?;
    let mut all: Vec<&Value> = v["data"].as_array().into_iter().flatten().collect();
    // The newest first, where the service says how old they are.
    all.sort_by_key(|m| std::cmp::Reverse(m["created"].as_i64().unwrap_or(0)));
    Ok(all.iter().filter_map(|m| m["id"].as_str()).filter(|m| can_talk(m)).map(String::from).collect())
}

impl Api {
    pub fn start(server: &Server, model: &str, effort: &str, rules: &str) -> Result<Api, String> {
        if server.address.trim().is_empty() || model.trim().is_empty() {
            return Err("your own API needs an address and a model; set them in Settings".into());
        }
        Ok(Api {
            agent: agent(),
            server: server.clone(),
            model: model.into(),
            effort: Some(effort.into()),
            sees: true,
            said: vec![json!({"role": "system", "content": rules})],
        })
    }

    fn post(&self) -> Result<http::Response<Body>, String> {
        let mut body = json!({"model": self.model, "messages": self.said, "stream": true});
        if let Some(effort) = &self.effort {
            body["reasoning_effort"] = json!(effort)
        }
        let mut ask = self.agent.post(format!("{}/chat/completions", self.server.base()));
        ask = ask.header("Content-Type", "application/json").header("Accept", "text/event-stream");
        if !self.server.key.is_empty() {
            ask = ask.header("Authorization", format!("Bearer {}", self.server.key))
        }
        ask.send(body.to_string()).map_err(unreachable)
    }

    /// Servers differ in what they take. What one refuses is left out from then on.
    fn open(&mut self, picture: bool) -> Result<http::Response<Body>, String> {
        loop {
            let mut r = self.post()?;
            let status = r.status().as_u16();
            if r.status().is_success() {
                return Ok(r);
            }
            let body = r.body_mut().read_to_string().unwrap_or_default();
            let low = body.to_lowercase();
            if self.effort.is_some() && (low.contains("reasoning") || low.contains("effort")) {
                self.effort = None;
            } else if picture && self.sees && matches!(status, 400 | 404 | 415 | 422 | 500) {
                self.sees = false;
                self.without_picture()
            } else {
                return Err(explain(status, &body));
            }
        }
    }

    /// Only the newest picture is worth its price every time.
    fn forget_pictures(&mut self) {
        for m in self.said.iter_mut().filter(|m| m["content"].is_array()) {
            m["content"] = m["content"][0]["text"].take()
        }
    }
    fn without_picture(&mut self) {
        if let Some(last) = self.said.last_mut() {
            let words = last["content"][0]["text"].as_str().unwrap_or("").to_string();
            last["content"] = json!(format!("{words}\n{BLIND}"))
        }
    }
}

const BLIND: &str = "You were not shown the picture: this model cannot see pictures. Go on with words if you can. If you cannot, tell the person with ask that this model cannot see pictures and that one that can is needed.";

impl Brain for Api {
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), String> {
        if picture.is_some() {
            self.forget_pictures()
        }
        let content = match picture {
            Some(_) if !self.sees => json!(format!("{text}\n{BLIND}")),
            Some(png) => json!([
                {"type": "text", "text": text},
                {"type": "image_url", "image_url": {"url": format!("data:image/png;base64,{png}")}},
            ]),
            None => json!(text),
        };
        self.said.push(json!({"role": "user", "content": content}));
        let r = match self.open(picture.is_some()) {
            Ok(r) => r,
            Err(e) => {
                self.said.pop();
                return Err(e);
            }
        };
        let mut whole = String::new();
        for line in BufReader::new(r.into_body().into_reader()).lines() {
            let line = line.map_err(|e| format!("the connection broke: {e}"))?;
            let Some(data) = line.strip_prefix("data:").map(str::trim) else { continue };
            if data == "[DONE]" {
                break;
            }
            let v: Value = serde_json::from_str(data).unwrap_or_default();
            if let Some(e) = v["error"]["message"].as_str() {
                return Err(e.into());
            }
            if let Some(words) = v["choices"][0]["delta"]["content"].as_str() {
                whole += words;
                on(words)
            }
        }
        self.said.push(json!({"role": "assistant", "content": whole}));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A server that answers each request with the next of these, and gives back what it was asked.
    fn server(answers: Vec<(u16, String)>) -> (Server, std::thread::JoinHandle<Vec<String>>) {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1/", door.local_addr().unwrap());
        let work = std::thread::spawn(move || {
            let answer = |(status, body): (u16, String)| {
                let (mut s, _) = door.accept().unwrap();
                let (mut heard, mut b) = (vec![], [0u8; 4096]);
                loop {
                    let n = s.read(&mut b).unwrap();
                    heard.extend_from_slice(&b[..n]);
                    let text = String::from_utf8_lossy(&heard).to_string();
                    let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
                    let length = head
                        .to_lowercase()
                        .split("content-length: ")
                        .nth(1)
                        .map(|l| l.split("\r\n").next().unwrap().parse::<usize>().unwrap());
                    if body.len() >= length.unwrap_or(0) {
                        break;
                    }
                }
                let head =
                    format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                s.write_all((head + &body).as_bytes()).unwrap();
                String::from_utf8_lossy(&heard).to_string()
            };
            answers.into_iter().map(answer).collect()
        });
        (Server { address, key: "k".into() }, work)
    }
    fn words(s: &str) -> String {
        format!("data: {}\n\ndata: [DONE]\n\n", json!({"choices": [{"delta": {"content": s}}]}))
    }

    #[test]
    fn it_streams_and_remembers() {
        let (s, work) = server(vec![(200, words("look\n")), (200, words("done \"x\""))]);
        let mut api = Api::start(&s, "m", "low", "rules").unwrap();
        let mut heard = String::new();
        api.ask("one", None, &mut |w| heard += w).unwrap();
        api.ask("two", None, &mut |w| heard += w).unwrap();
        assert_eq!(heard, "look\ndone \"x\"");
        let asked = work.join().unwrap();
        assert!(asked[0].contains("/v1/chat/completions") && asked[0].contains("Bearer k"));
        assert!(asked[1].contains("\"look\\n\""), "the second question carries the first answer");
    }
    #[test]
    fn a_model_that_cannot_see_is_told_so_and_goes_on() {
        let refuse = r#"{"error":{"message":"image input is not supported"}}"#;
        let (s, work) = server(vec![(400, refuse.into()), (200, words("ask \"x\""))]);
        let mut api = Api::start(&s, "m", "low", "rules").unwrap();
        api.ask("see", Some("AAAA"), &mut |_| ()).unwrap();
        let asked = work.join().unwrap();
        assert!(asked[0].contains("image_url") && !asked[1].contains("image_url"));
        assert!(asked[1].contains("cannot see pictures"));
    }
    #[test]
    fn what_a_server_does_not_know_is_left_out() {
        let refuse = r#"{"error":{"message":"Unknown parameter: reasoning_effort"}}"#;
        let (s, work) = server(vec![(400, refuse.into()), (200, words("look"))]);
        Api::start(&s, "m", "low", "rules").unwrap().ask("one", None, &mut |_| ()).unwrap();
        let asked = work.join().unwrap();
        assert!(asked[0].contains("reasoning_effort") && !asked[1].contains("reasoning_effort"));
    }
    #[test]
    fn a_bad_key_is_said_plainly() {
        let (s, _work) = server(vec![(401, "{}".into())]);
        let e = Api::start(&s, "m", "low", "rules").unwrap().ask("one", None, &mut |_| ());
        assert_eq!(e.unwrap_err(), "the key was not accepted");
    }
}
