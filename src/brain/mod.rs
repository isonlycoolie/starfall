//! The AI side. Anything that can hold a conversation and stream its words can drive starfall.
mod account;
mod api;
mod chatgpt;
mod claude;
mod pipe;
mod pool;
mod service;

pub use account::{accounts, name as account_name, pick as pick_account};
pub use pool::Pool;
pub use service::{first_choice, service_at, SERVICES};

use crate::machine::locate;

pub trait Brain: Send {
    /// Sends one message, with a PNG in base64 if there is something to see, and streams the reply to `on`.
    /// The conversation itself is the only memory.
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), String>;
}

/// What does the thinking: a plan the person is signed in to on this computer, or a service they have a key for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plan {
    Claude,
    ChatGpt,
    Api,
}

/// Where an OpenAI-compatible service is, and the key to it.
#[derive(Clone, PartialEq, Default)]
pub struct Server {
    pub address: String,
    pub key: String,
}

impl Server {
    /// However the person wrote it.
    fn base(&self) -> String {
        let a = self.address.trim().trim_end_matches('/').trim_end_matches("/chat/completions").trim_end_matches('/');
        let here = a.starts_with("localhost") || a.starts_with("127.");
        let whole = if a.contains("://") { a.into() } else { format!("http{}://{a}", if here { "" } else { "s" }) };
        // Windows takes two seconds to find out that nobody answers at the other address of localhost.
        whole.replacen("//localhost", "//127.0.0.1", 1)
    }
}

impl std::fmt::Debug for Server {
    /// The key is never written anywhere.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Server({})", self.address)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Choice {
    pub plan: Plan,
    /// Whose plan, when the person has several. Empty: whichever is signed in.
    pub account: String,
    pub server: Server,
    pub model: String,
    /// How hard it thinks: low, medium or high.
    pub effort: String,
}

impl Default for Choice {
    fn default() -> Choice {
        Choice::of(Plan::Claude)
    }
}

impl Choice {
    /// The fastest model of a plan that does the work well.
    pub fn of(plan: Plan) -> Choice {
        let model = match plan {
            Plan::Claude => "sonnet",
            Plan::ChatGpt => "gpt-6-luna",
            Plan::Api => "",
        };
        Choice { plan, account: String::new(), server: Server::default(), model: model.into(), effort: "low".into() }
    }
    /// Starts the AI and waits until it has answered once, so the first real question does not pay for the start.
    pub fn start(&self, rules: &str) -> Result<Box<dyn Brain>, String> {
        if self.plan == Plan::Api {
            return self.warm("", rules);
        }
        let first = account::pick(self.plan, &self.account)?;
        match self.warm(&first, rules) {
            Err(_) if account::signed_in(self.plan, &first) == Some(false) => {}
            done => return done,
        }
        // Another one may still be signed in, if the person leaves the choice to us.
        account::forget(self.plan);
        let next = account::pick(self.plan, &self.account)?;
        if next != first {
            return self.warm(&next, rules);
        }
        Err(account::signed_out(self.plan, &first))
    }
    fn warm(&self, account: &str, rules: &str) -> Result<Box<dyn Brain>, String> {
        let mut brain: Box<dyn Brain> = match self.plan {
            Plan::Claude => Box::new(claude::Claude::start(account, &self.model, &self.effort, rules)?),
            Plan::ChatGpt => Box::new(chatgpt::ChatGpt::start(account, &self.model, &self.effort, rules)?),
            // Nothing has to start, so nothing is asked, or paid for, before the person asks.
            Plan::Api => return Ok(Box::new(api::Api::start(&self.server, &self.model, &self.effort, rules)?)),
        };
        brain.ask("Reply with: look", None, &mut |_| ())?;
        Ok(brain)
    }
}

/// "gpt-6-luna" as a person would write it. Routers put the maker in front.
pub fn label(model: &str) -> String {
    let model = model.rsplit('/').next().unwrap_or(model);
    let word = |w: &str| match w {
        "gpt" => "GPT".into(),
        w => w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>(),
    };
    model.split('-').filter(|w| !w.is_empty()).map(word).collect::<Vec<_>>().join(" ")
}

impl Choice {
    /// What to offer before the plan itself has answered.
    pub fn usual_models(&self) -> Vec<String> {
        match self.plan {
            Plan::Claude => ["haiku", "sonnet", "opus"].map(String::from).to_vec(),
            _ => Some(self.model.clone()).filter(|m| !m.is_empty()).into_iter().collect(),
        }
    }
    /// The models there are to choose from. Takes a moment.
    pub fn models(&self) -> Result<Vec<String>, String> {
        match self.plan {
            Plan::Claude => Ok(self.usual_models()),
            Plan::ChatGpt => chatgpt::models(&account::pick(self.plan, &self.account)?),
            Plan::Api => api::models(&self.server),
        }
    }
    /// Is everything there that it needs?
    pub fn ready(&self) -> bool {
        match self.plan {
            Plan::Claude => locate::claude().is_some(),
            Plan::ChatGpt => locate::codex().is_some(),
            Plan::Api => !self.server.address.is_empty() && !self.model.is_empty(),
        }
    }
    /// One small question, to know that it really answers.
    pub fn test(&self) -> Result<(), String> {
        self.start("Reply with the one word you are asked for.")?.ask("Reply with: ready", None, &mut |_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_may_be_written_in_any_way() {
        let base = |a: &str| Server { address: a.into(), key: String::new() }.base();
        assert_eq!(base(" https://openrouter.ai/api/v1/ "), "https://openrouter.ai/api/v1");
        assert_eq!(base("api.openai.com/v1/chat/completions"), "https://api.openai.com/v1");
        assert_eq!(base("localhost:11434/v1"), "http://127.0.0.1:11434/v1");
    }
    #[test]
    fn models_have_readable_names() {
        assert_eq!(label("gpt-6-luna"), "GPT 6 Luna");
        assert_eq!(label("google/gemini-3-flash"), "Gemini 3 Flash");
    }
}
