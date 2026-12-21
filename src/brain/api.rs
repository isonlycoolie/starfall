//! Any model behind an OpenAI-compatible address: a company's, a router's, or one running on this computer.
use super::trouble::{Kind, Trouble};
use super::wait::{self, Gone, THINK};
use super::{service::can_talk, Brain, Server};
use crate::net::agent;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// What comes back, one after the other.
enum Heard {
    Open,
    Refused(u16, String),
    Failed(ureq::Error),
    Broke(String),
    Line(String),
}

pub struct Api {
    server: Server,
    model: String,
    /// Left out once a server says it does not know it.
    effort: Option<String>,
    sees: bool,
    /// The whole conversation goes along every time; the server keeps none of it.
    said: Vec<Value>,
}

/// What its answer means for the person. The status alone is not always enough.
fn kind(status: u16, body: &str) -> Kind {
    let low = body.to_lowercase();
    match status {
        // OpenAI answers like this when the credit is used up, and it is not the same as being too fast.
        429 if low.contains("insufficient_quota") || low.contains("credit") => Kind::NoCredit,
        400 if low.contains("api key") || low.contains("api_key") => Kind::BadKey,
        400 | 413 if ["context_length", "context length", "too long"].iter().any(|w| low.contains(w)) => Kind::Long,
        400 if low.contains("model") && (low.contains("not found") || low.contains("not exist")) => Kind::NoModel,
        // Some services answer like this in countries they do not serve. No key helps against that.
        403 if !low.contains("country") && !low.contains("region") && !low.contains("location") => Kind::BadKey,
        _ => match Kind::of_status(Some(status.into())) {
            Kind::SignedOut => Kind::BadKey,
            kind => kind,
        },
    }
}

impl Server {
    fn trouble(&self, kind: Kind, detail: impl Into<String>) -> Trouble {
        // Nobody answers on this computer: then its program is not open. The internet has no part in it.
        let kind = if kind == Kind::Offline && self.is_here() { Kind::LocalOff } else { kind };
        Trouble { service: self.name(), ..Trouble::new(kind, detail) }
    }
    fn refused(&self, status: u16, body: &str) -> Trouble {
        self.trouble(kind(status, body), format!("{status}: {}", body.chars().take(400).collect::<String>()))
    }
    fn unreachable(&self, e: ureq::Error) -> Trouble {
        self.trouble(Kind::Offline, e.to_string())
    }
}

/// The models a server offers.
pub fn models(server: &Server) -> Result<Vec<String>, Trouble> {
    let mut ask = agent().get(format!("{}/models", server.base()));
    if server.address.contains("api.anthropic.com") {
        // Speaks like the others everywhere but here.
        ask = ask.header("x-api-key", &server.key).header("anthropic-version", "2023-06-01")
    } else if !server.key.is_empty() {
        ask = ask.header("Authorization", format!("Bearer {}", server.key))
    }
    let mut r =
        ask.config().timeout_global(Some(Duration::from_secs(15))).build().call().map_err(|e| server.unreachable(e))?;
    let body = r.body_mut().read_to_string().map_err(|e| server.unreachable(e))?;
    if !r.status().is_success() {
        return Err(server.refused(r.status().as_u16(), &body));
    }
    let v: Value = serde_json::from_str(&body)
        .map_err(|_| server.trouble(Kind::Other, "the address does not speak like an AI service"))?;
    let mut all: Vec<&Value> = v["data"].as_array().into_iter().flatten().collect();
    // The newest first, where the service says how old they are.
    all.sort_by_key(|m| std::cmp::Reverse(m["created"].as_i64().unwrap_or(0)));
    Ok(all.iter().filter_map(|m| m["id"].as_str()).filter(|m| can_talk(m)).map(String::from).collect())
}

impl Api {
    pub fn start(server: &Server, model: &str, effort: &str, rules: &str) -> Result<Api, Trouble> {
        if server.address.trim().is_empty() || model.trim().is_empty() {
            return Err(Trouble::new(Kind::Unset, ""));
        }
        Ok(Api {
            server: server.clone(),
            model: model.into(),
            effort: Some(effort.into()),
            sees: true,
            said: vec![json!({"role": "system", "content": rules})],
        })
    }

    /// Asks on a thread of its own, so that the person never waits for the network to give up.
    fn post(&self) -> Receiver<Heard> {
        let mut body = json!({"model": self.model, "messages": self.said, "stream": true});
        if let Some(effort) = &self.effort {
            body["reasoning_effort"] = json!(effort)
        }
        let mut ask = agent().post(format!("{}/chat/completions", self.server.base()));
        ask = ask.header("Content-Type", "application/json").header("Accept", "text/event-stream");
        if !self.server.key.is_empty() {
            ask = ask.header("Authorization", format!("Bearer {}", self.server.key))
        }
        let (send, heard) = channel();
        std::thread::spawn(move || {
            let mut r = match ask.send(body.to_string()) {
                Ok(r) => r,
                Err(e) => return drop(send.send(Heard::Failed(e))),
            };
            if !r.status().is_success() {
                let body = r.body_mut().read_to_string().unwrap_or_default();
                return drop(send.send(Heard::Refused(r.status().as_u16(), body)));
            }
            let _ = send.send(Heard::Open);
            for line in BufReader::new(r.into_body().into_reader()).lines() {
                let heard = line.map_or_else(|e| Heard::Broke(e.to_string()), Heard::Line);
                let over = matches!(heard, Heard::Broke(_));
                if send.send(heard).is_err() || over {
                    return;
                }
            }
        });
        heard
    }
    fn next(&self, from: &Receiver<Heard>) -> Result<Option<Heard>, Trouble> {
        // One on this computer may have to read the model in first.
        let limit = if self.server.is_here() { THINK * 3 } else { THINK };
        match wait::next(from, limit, true) {
            Ok(heard) => Ok(Some(heard)),
            Err(Gone::Ended) => Ok(None),
            Err(why) => Err(self.server.trouble(Kind::Slow, format!("{why:?}"))),
        }
    }

    /// Servers differ in what they take. What one refuses is left out from then on.
    fn open(&mut self, picture: bool) -> Result<Receiver<Heard>, Trouble> {
        loop {
            let from = self.post();
            let (status, body) = match self.next(&from)? {
                Some(Heard::Open) => return Ok(from),
                Some(Heard::Refused(status, body)) => (status, body),
                Some(Heard::Failed(e)) => return Err(self.server.unreachable(e)),
                _ => return Err(self.server.trouble(Kind::Gone, "")),
            };
            let low = body.to_lowercase();
            if self.effort.is_some() && (low.contains("reasoning") || low.contains("effort")) {
                self.effort = None;
            } else if picture && self.sees && matches!(status, 400 | 404 | 415 | 422 | 500) {
                self.sees = false;
                self.without_picture()
            } else {
                return Err(self.server.refused(status, &body));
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
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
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
        let mut whole = String::new();
        if let Err(t) = self.hear(picture.is_some(), &mut whole, on) {
            // Only what was answered is part of the conversation.
            self.said.pop();
            return Err(t);
        }
        self.said.push(json!({"role": "assistant", "content": whole}));
        Ok(())
    }
}

impl Api {
    fn hear(&mut self, picture: bool, whole: &mut String, on: &mut dyn FnMut(&str)) -> Result<(), Trouble> {
        let from = self.open(picture)?;
        while let Some(heard) = self.next(&from)? {
            let line = match heard {
                Heard::Line(line) => line,
                Heard::Broke(e) => return Err(self.server.trouble(Kind::Gone, e)),
                _ => continue,
            };
            let Some(data) = line.strip_prefix("data:").map(str::trim) else { continue };
            if data == "[DONE]" {
                break;
            }
            let v: Value = serde_json::from_str(data).unwrap_or_default();
            if v["error"].is_object() {
                let status = v["error"]["code"].as_u64().and_then(|c| u16::try_from(c).ok()).unwrap_or(500);
                return Err(self.server.refused(status, &v["error"].to_string()));
            }
            if let Some(words) = v["choices"][0]["delta"]["content"].as_str() {
                *whole += words;
                on(words)
            }
        }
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
                s.write_all((head + &*body).as_bytes()).unwrap();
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
    fn what_it_refuses_is_said_plainly() {
        let told = |status, body: &str| {
            let (s, _work) = server(vec![(status, body.into())]);
            Api::start(&s, "m", "low", "rules").unwrap().ask("one", None, &mut |_| ()).unwrap_err().kind
        };
        assert_eq!(told(401, "{}"), Kind::BadKey);
        assert_eq!(
            told(400, r#"{"error":{"message":"API key not valid. Please pass a valid API key."}}"#),
            Kind::BadKey
        );
        assert_eq!(told(429, r#"{"error":{"code":"insufficient_quota"}}"#), Kind::NoCredit);
        assert_eq!(told(429, "{}"), Kind::Limit);
        assert_eq!(told(403, "{}"), Kind::BadKey);
        assert_eq!(told(403, r#"{"error":{"code":"unsupported_country_region_territory"}}"#), Kind::Other);
        assert_eq!(told(503, "oops"), Kind::Busy);
    }
    #[test]
    fn a_program_that_is_not_open_is_not_called_the_internet() {
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let s = Server { address: format!("http://{closed}/v1"), key: String::new() };
        assert_eq!(models(&s).unwrap_err().kind, Kind::LocalOff);
        let e = Api::start(&s, "m", "low", "rules").unwrap().ask("one", None, &mut |_| ());
        assert_eq!(e.unwrap_err().kind, Kind::LocalOff);
    }
}
