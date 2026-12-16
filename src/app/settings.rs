//! What the person chose, kept between starts. Nothing about their work is.
use crate::brain::{Choice, Plan};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub choice: Choice,
    /// Show where the pointer went.
    pub star: bool,
    /// It may take a picture of the window it works in, when words are not enough.
    pub pictures: bool,
    /// They know what is sent to their AI.
    pub agreed: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { choice: Choice::default(), star: true, pictures: true, agreed: false }
    }
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("starfall").join("settings.json"))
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
    fn to_json(&self) -> Value {
        let plan = if self.choice.plan == Plan::Claude { "claude" } else { "chatgpt" };
        json!({
            "plan": plan,
            "model": self.choice.model,
            "effort": self.choice.effort,
            "star": self.star,
            "pictures": self.pictures,
            "agreed": self.agreed,
        })
    }
}

impl From<&Value> for Settings {
    fn from(v: &Value) -> Settings {
        let mut choice = Choice::of(if v["plan"] == "chatgpt" { Plan::ChatGpt } else { Plan::Claude });
        let text = |key: &str| v[key].as_str().filter(|s| !s.is_empty()).map(String::from);
        choice.model = text("model").unwrap_or(choice.model);
        choice.effort = text("effort").unwrap_or(choice.effort);
        Settings { choice, star: v["star"] != false, pictures: v["pictures"] != false, agreed: v["agreed"] == true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart() {
        let choice = Choice { plan: Plan::ChatGpt, model: "some-model".into(), effort: "high".into() };
        let s = Settings { choice, star: false, pictures: false, agreed: true };
        assert_eq!(Settings::from(&s.to_json()), s);
    }
    #[test]
    fn a_broken_file_means_the_usual_settings() {
        assert_eq!(Settings::from(&Value::Null), Settings::default());
    }
}
