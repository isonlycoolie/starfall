//! What the person chose, kept between starts. Nothing about their work is.
use crate::brain::{Choice, Plan};
use crate::machine::run::keeps;
use crate::machine::secret;
use serde_json::{json, Value};
use std::path::PathBuf;

pub const PLANS: [Plan; 3] = [Plan::Claude, Plan::ChatGpt, Plan::Api];
/// The place of the service with the person's own key.
pub const API: usize = 2;
const NAMES: [&str; 3] = ["claude", "chatgpt", "api"];

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// Which of `choices` thinks now. Each keeps its own model.
    pub plan: usize,
    pub choices: [Choice; 3],
    /// They chose it. Until then it is whatever this computer has.
    pub picked: bool,
    /// Where Claude Code and Codex are, if the person had to show us.
    pub programs: [String; 2],
    /// Charcoal instead of white.
    pub dark: bool,
    /// Show where the pointer went.
    pub star: bool,
    /// It may take a picture of the window it works in, when words are not enough.
    pub pictures: bool,
    /// It may begin with what is safe while they still speak.
    pub ahead: bool,
    /// It may ask Windows to reach windows that run as administrator, such as installers.
    pub admin: bool,
    /// They know what is sent to their AI.
    pub agreed: bool,
    /// Where they put the bubble.
    pub bubble: Option<(i32, i32)>,
    /// Programs and websites starfall must never touch, the newest last.
    pub kept_out: Vec<String>,
    pub sites: Vec<String>,
    /// What they ask is kept on this computer, until they delete it.
    pub keeps: bool,
    /// One hears the send button.
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        let choices = PLANS.map(Choice::of);
        let (plan, dark, ahead, agreed, picked, bubble, programs) = Default::default();
        let (kept_out, sites) = Default::default();
        Settings {
            plan,
            choices,
            picked,
            programs,
            dark,
            star: true,
            pictures: true,
            ahead,
            admin: true,
            agreed,
            bubble,
            kept_out,
            sites,
            keeps: true,
            sound: true,
        }
    }
}

fn file() -> Option<PathBuf> {
    Some(keeps()?.join("starfall").join("settings.json"))
}

impl Settings {
    pub fn load() -> Settings {
        let text = file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        serde_json::from_str(&text).map(|v| Settings::from(&v)).unwrap_or_default()
    }
    /// Written beside it first: a computer that goes off in the middle must not leave half a file.
    pub fn save(&self) -> std::io::Result<()> {
        let file = file().ok_or(std::io::ErrorKind::NotFound)?;
        let new = file.with_extension("new");
        file.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        std::fs::write(&new, format!("{:#}", self.to_json()))?;
        std::fs::rename(new, file)
    }
    pub fn choice(&self) -> &Choice {
        &self.choices[self.plan]
    }
    pub fn choice_mut(&mut self) -> &mut Choice {
        &mut self.choices[self.plan]
    }
    fn to_json(&self) -> Value {
        let mut v = json!({
            "plan": NAMES[self.plan],
            "picked": self.picked,
            "dark": self.dark,
            "star": self.star,
            "pictures": self.pictures,
            "ahead": self.ahead,
            "admin": self.admin,
            "agreed": self.agreed,
            "bubble": self.bubble,
            "kept_out": self.kept_out,
            "sites": self.sites,
            "keeps": self.keeps,
            "sound": self.sound,
        });
        for (name, c) in NAMES.iter().zip(&self.choices) {
            v[name] = json!({"model": c.model, "effort": c.effort});
            if !c.account.is_empty() {
                v[name]["account"] = json!(c.account)
            }
            if !c.server.address.is_empty() {
                v[name]["address"] = json!(c.server.address);
                v[name]["key"] = json!(secret::lock(&c.server.key))
            }
        }
        for (name, program) in NAMES.iter().zip(&self.programs).filter(|(_, p)| !p.is_empty()) {
            v[name]["program"] = json!(program)
        }
        v
    }
}

impl From<&Value> for Settings {
    fn from(v: &Value) -> Settings {
        let mut s = Settings { agreed: v["agreed"] == true, ahead: v["ahead"] == true, ..Settings::default() };
        s.plan = NAMES.iter().position(|n| v["plan"] == *n).unwrap_or(0);
        // Before 0.1.2 only another one than the first was surely chosen.
        s.picked = v["picked"].as_bool().unwrap_or(s.plan > 0);
        for (name, program) in NAMES.iter().zip(&mut s.programs) {
            *program = v[name]["program"].as_str().unwrap_or("").into()
        }
        (s.star, s.pictures, s.dark) = (v["star"] != false, v["pictures"] != false, v["dark"] == true);
        (s.admin, s.keeps, s.sound) = (v["admin"] != false, v["keeps"] != false, v["sound"] != false);
        s.bubble = serde_json::from_value(v["bubble"].clone()).unwrap_or_default();
        s.sites = serde_json::from_value(v["sites"].clone()).unwrap_or_default();
        s.kept_out = serde_json::from_value(v["kept_out"].clone()).unwrap_or_default();
        for (name, c) in NAMES.iter().zip(&mut s.choices) {
            let text = |key: &str| v[name][key].as_str().filter(|s| !s.is_empty()).map(String::from);
            c.model = text("model").unwrap_or(std::mem::take(&mut c.model));
            c.effort = text("effort").unwrap_or(std::mem::take(&mut c.effort));
            c.account = text("account").unwrap_or_default();
            c.server.address = text("address").unwrap_or_default();
            c.server.key = text("key").and_then(|k| secret::unlock(&k)).unwrap_or_default()
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Server;

    #[test]
    fn settings_survive_a_restart_and_the_key_is_locked() {
        let mut s = Settings {
            plan: 2,
            picked: true,
            programs: ["C:/x/claude.exe".into(), String::new()],
            dark: true,
            star: false,
            ahead: true,
            admin: false,
            agreed: true,
            bubble: Some((5, -6)),
            kept_out: vec!["Bank".into()],
            sites: vec!["example.com".into()],
            keeps: false,
            sound: false,
            ..Settings::default()
        };
        s.choice_mut().model = "some-model".into();
        s.choices[0].account = ".claude-work".into();
        s.choice_mut().server = Server { address: "http://x/v1".into(), key: "sk-1".into() };
        let written = s.to_json();
        assert!(!written.to_string().contains("sk-1"));
        assert_eq!(Settings::from(&written), s);
    }
    #[test]
    fn a_broken_file_means_the_usual_settings() {
        assert_eq!(Settings::from(&Value::Null), Settings::default());
    }
}
