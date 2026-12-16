//! Any model behind an OpenAI-compatible address: a company's, a router's, or one running on this computer.
use super::{Brain, Server};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::time::Duration;
use ureq::tls::{TlsConfig, TlsProvider};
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

fn agent() -> Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).build();
    let connect = Some(Duration::from_secs(10));
    Agent::config_builder().tls_config(tls).timeout_connect(connect).http_status_as_error(false).build().into()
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
    if !server.key.is_empty() {
        ask = ask.header("Authorization", format!("Bearer {}", server.key))
    }
    let mut r = ask.config().timeout_global(Some(Duration::from_secs(15))).build().call().map_err(unreachable)?;
    let body = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(explain(r.status().as_u16(), &body));
    }
    let v: Value = serde_json::from_str(&body).map_err(|_| "this address does not speak like an AI service")?;
    Ok(v["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(String::from)).collect())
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

