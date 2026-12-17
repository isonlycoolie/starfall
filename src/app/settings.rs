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
    /// Charcoal instead of white.
    pub dark: bool,
    /// Show where the pointer went.
    pub star: bool,
    /// It may take a picture of the window it works in, when words are not enough.
    pub pictures: bool,
    /// It may begin with what is safe while they still speak.
    pub ahead: bool,
    /// They know what is sent to their AI.
    pub agreed: bool,
    /// Where they put the companion.
    pub place: Option<(i32, i32)>,
}

impl Default for Settings {
    fn default() -> Settings {
        let choices = PLANS.map(Choice::of);
        Settings { plan: 0, choices, dark: false, star: true, pictures: true, ahead: false, agreed: false, place: None }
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
    pub fn save(&self) {
        let Some(file) = file() else { return };
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(file, format!("{:#}", self.to_json()));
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
            "dark": self.dark,
            "star": self.star,
            "pictures": self.pictures,
            "ahead": self.ahead,
            "agreed": self.agreed,
            "place": self.place,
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
        v
    }
}

impl From<&Value> for Settings {
    fn from(v: &Value) -> Settings {
        let mut s = Settings { agreed: v["agreed"] == true, ahead: v["ahead"] == true, ..Settings::default() };
        s.plan = NAMES.iter().position(|n| v["plan"] == *n).unwrap_or(0);
        (s.star, s.pictures, s.dark) = (v["star"] != false, v["pictures"] != false, v["dark"] == true);
        s.place = serde_json::from_value(v["place"].clone()).unwrap_or_default();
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
            dark: true,
            star: false,
            ahead: true,
            agreed: true,
            place: Some((5, -6)),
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
