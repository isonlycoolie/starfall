//! The AI side. Anything that can hold a conversation and stream its words can drive starfall.
mod chatgpt;
mod claude;
mod locate;
mod pipe;
mod pool;

pub use pool::Pool;

pub trait Brain: Send {
    /// Sends one message and streams the reply to `on`. The conversation itself is the only memory.
    fn ask(&mut self, text: &str, on: &mut dyn FnMut(&str)) -> Result<(), String>;
}

/// Which of the person's own plans does the thinking.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plan {
    Claude,
    ChatGpt,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Choice {
    pub plan: Plan,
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
        };
        Choice { plan, model: model.into(), effort: "low".into() }
    }
    /// Starts the AI and waits until it has answered once, so the first real question does not pay for the start.
    pub fn start(&self, rules: &str) -> Result<Box<dyn Brain>, String> {
        let mut brain: Box<dyn Brain> = match self.plan {
            Plan::Claude => Box::new(claude::Claude::start(&self.model, &self.effort, rules)?),
            Plan::ChatGpt => Box::new(chatgpt::ChatGpt::start(&self.model, &self.effort, rules)?),
        };
        brain.ask("Reply with: look", &mut |_| ())?;
        Ok(brain)
    }
}

impl Plan {
    /// Is the program this plan works through installed?
    pub fn installed(self) -> bool {
        match self {
            Plan::Claude => locate::claude().is_some(),
            Plan::ChatGpt => locate::codex().is_some(),
        }
    }
}
