//! The AI side. Anything that can hold a conversation and stream its words can drive starfall.
mod account;
mod api;
mod chatgpt;
mod claude;
mod pipe;
mod pool;
pub mod program;
mod service;
pub mod trouble;
mod wait;

pub use account::{accounts, name as account_name, pick as pick_account};
pub use pool::Pool;
pub use service::{first_choice, service_at, SERVICES};
pub use trouble::{Fix, Kind, Trouble};

pub trait Brain: Send {
    /// Sends one message, with a PNG in base64 if there is something to see, and streams the reply to `on`.
    /// The conversation itself is the only memory.
    fn ask(&mut self, text: &str, picture: Option<&str>, on: &mut dyn FnMut(&str)) -> Result<(), Trouble>;
    /// It is no longer there: whatever is asked of it now fails.
    fn ended(&mut self) -> bool {
        false
    }
    /// From now on the person can end the wait for it.
    fn heed(&mut self) {}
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
        let whole =
            if a.contains("://") { a.into() } else { format!("http{}://{a}", if self.is_here() { "" } else { "s" }) };
        // Windows takes two seconds to find out that nobody answers at the other address of localhost.
        whole.replacen("//localhost", "//127.0.0.1", 1)
    }
    /// It runs on this computer.
    pub fn is_here(&self) -> bool {
        let a = self.address.trim();
        let host = a.split_once("://").map_or(a, |(_, rest)| rest);
        ["localhost", "127.", "[::1]"].iter().any(|h| host.starts_with(h))
    }
    /// The service as the person knows it.
    pub fn name(&self) -> String {
        service_at(self.address.trim()).map_or("Your AI service", |i| SERVICES[i].name).into()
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
    pub fn start(&self, rules: &str) -> Result<Box<dyn Brain>, Trouble> {
        if self.plan == Plan::Api {
            // Nothing has to start, so nothing is asked, or paid for, before the person asks.
            return Ok(Box::new(api::Api::start(&self.server, &self.model, &self.effort, rules)?));
        }
        loop {
            match self.signed_in(rules) {
                // Another copy on this computer may be able to.
                Err(t) if t.kind == Kind::Broken && program::give_up_on(self.plan) => {}
                done => return done,
            }
        }
    }
    fn signed_in(&self, rules: &str) -> Result<Box<dyn Brain>, Trouble> {
        let first = account::pick(self.plan, &self.account)?;
        let out = match self.warm(&first, rules) {
            Err(t) if t.kind == Kind::SignedOut => t,
            done => return done,
        };
        // Another one may still be signed in, if the person leaves the choice to us.
        account::forget(self.plan);
        let next = account::pick(self.plan, &self.account)?;
        if next == first {
            return Err(out);
        }
        self.warm(&next, rules)
    }
    fn warm(&self, account: &str, rules: &str) -> Result<Box<dyn Brain>, Trouble> {
        match self.warm_with(account, &self.model, rules) {
            // Plans lose models and gain others. Its own first choice is better than nothing.
            Err(t) if t.kind == Kind::NoModel && self.plan == Plan::ChatGpt => {
                let usual = chatgpt::usual_model(account)?.filter(|m| *m != self.model);
                self.warm_with(account, &usual.ok_or(t)?, rules)
            }
            done => done,
        }
    }
    fn warm_with(&self, account: &str, model: &str, rules: &str) -> Result<Box<dyn Brain>, Trouble> {
        let mut brain: Box<dyn Brain> = match self.plan {
            Plan::Claude => Box::new(claude::Claude::start(account, model, &self.effort, rules)?),
            _ => Box::new(chatgpt::ChatGpt::start(account, model, &self.effort, rules)?),
        };
        brain.ask("Reply with: look", None, &mut |_| ())?;
        brain.heed();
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
    pub fn models(&self) -> Result<Vec<String>, Trouble> {
        match self.plan {
            Plan::Claude => Ok(self.usual_models()),
            Plan::ChatGpt => chatgpt::models(&account::pick(self.plan, &self.account)?),
            Plan::Api => api::models(&self.server),
        }
    }
    /// A service of the person's own, with all it needs.
    pub fn is_filled(&self) -> bool {
        !self.server.address.trim().is_empty() && !self.model.trim().is_empty()
    }
    /// Is everything there that it needs? Takes a moment.
    pub fn check(&self) -> Result<(), Trouble> {
        if self.plan != Plan::Api {
            return program::check(self.plan, &self.account);
        }
        if !self.is_filled() {
            return Err(Trouble::new(Kind::Unset, ""));
        }
        // One on this computer may simply not be open.
        if self.server.is_here() {
            api::models(&self.server).map(drop)
        } else {
            Ok(())
        }
    }
    /// One small question, to know that it really answers.
    pub fn test(&self) -> Result<(), Trouble> {
        self.start("Reply with the one word you are asked for.")?.ask("Reply with: ready", None, &mut |_| ())
    }
    /// A model that runs on this computer right now, without a key.
    pub fn find_local() -> Option<Choice> {
        SERVICES.iter().filter(|s| s.keys.is_empty()).find_map(|s| {
            let server = Server { address: s.address.into(), key: String::new() };
            let model = first_choice(s.address, &api::models(&server).ok()?)?.clone();
            Some(Choice { server, model, ..Choice::of(Plan::Api) })
        })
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
