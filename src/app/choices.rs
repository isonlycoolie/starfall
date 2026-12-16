//! The settings page: shows what is chosen and takes up changes at once.
use super::home::{on_window, Home};
use super::settings::{Settings, PLANS};
use super::{Connection, Theme};
use crate::brain::{label, Choice, Plan, Server};
use crate::sight;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

const EFFORTS: [&str; 3] = ["low", "medium", "high"];
/// As many as a menu shows at a glance.
const MODELS: usize = 5;
const API: usize = 2;

fn name(plan: Plan) -> &'static str {
    match plan {
        Plan::Claude => "Claude",
        Plan::ChatGpt => "ChatGPT",
        Plan::Api => "Your own API",
    }
}

fn connection(choice: &Choice) -> Connection {
    let ready = choice.ready();
    let note = match (choice.plan, ready) {
        (Plan::Claude, true) => "Through Claude Code on this computer".into(),
        (Plan::Claude, false) => "Install Claude Code and sign in to it first".into(),
        (Plan::ChatGpt, true) => "Through Codex on this computer".into(),
        (Plan::ChatGpt, false) => "Install Codex and sign in to it first".into(),
        (Plan::Api, true) => format!("{} at {}", label(&choice.model), choice.server.address),
        (Plan::Api, false) => "Any OpenAI-compatible address, also on this computer".into(),
    };
    Connection { name: name(choice.plan).into(), note: note.into(), ready }
}

/// Finds out whether it works. Gives back what to tell the person if it does not.
fn check(choice: &Choice) -> Result<(), String> {
    if choice.server.address.is_empty() {
        return Err("Write the address first.".into());
    }
    if choice.model.is_empty() {
        let some: Vec<String> = choice.models().map_err(|e| format!("No: {e}."))?.into_iter().take(6).collect();
        return Err(match some.is_empty() {
            true => "Write the name of the model too.".into(),
            false => format!("It answers. Now write a model, like {}.", some.join(", ")),
        });
    }
    choice.test().map_err(|e| format!("No: {}.", e.trim_end_matches('.')))
}

impl Home {
    pub fn connect_settings(&self) {
        let app = &self.app;
        app.on_choose_plan(|i| on_window(move |h| h.change(|s| s.plan = i as usize % PLANS.len())));
        app.on_choose_model(|i| {
            on_window(move |h| {
                let model = h.models.borrow().get(i as usize).cloned();
                if let Some(model) = model {
                    h.change(|s| s.choice_mut().model = model);
                    h.show_fields()
                }
            })
        });
        app.on_choose_effort(|i| {
            on_window(move |h| {
                // How hard to think belongs to the person, not to one AI.
                h.change(|s| s.choices.iter_mut().for_each(|c| c.effort = EFFORTS[i as usize % 3].into()))
            })
        });
        app.on_flip_pictures(|| on_window(|h| h.change(|s| s.pictures = !s.pictures)));
        app.on_choose_look(|i| on_window(move |h| h.change(|s| s.dark = i == 1)));
        app.on_flip_star(|| on_window(|h| h.change(|s| s.star = !s.star)));
        app.on_connect(|address, key, model| {
            let server = Server { address: address.trim().into(), key: key.trim().into() };
            let model = model.trim().to_string();
            on_window(move |h| h.try_api(server, model))
        });
        self.show_fields()
    }

    fn try_api(&self, server: Server, model: String) {
        let choice = Choice { server, model, ..self.settings.borrow().choices[API].clone() };
        self.app.set_api_busy(true);
        self.app.set_api_says("".into());
        std::thread::spawn(move || {
            let found = check(&choice);
            on_window(move |h| {
                h.app.set_api_busy(false);
                h.app.set_api_wrong(found.is_err());
                h.app.set_api_says(found.as_ref().err().cloned().unwrap_or("Connected.".into()).into());
                if found.is_ok() {
                    h.change(|s| s.choices[API] = choice)
                }
            })
        });
    }

    fn change(&self, how: impl FnOnce(&mut Settings)) {
        how(&mut self.settings.borrow_mut());
        let now = self.settings.borrow().clone();
        now.save();
        self.star.show(now.star);
        sight::allow(now.pictures);
        self.engine.choose(now.choice().clone());
        self.refresh_settings()
    }

    fn show_fields(&self) {
        let api = self.settings.borrow().choices[API].clone();
        self.app.set_address(api.server.address.into());
        self.app.set_key(api.server.key.into());
        self.app.set_api_model(api.model.into())
    }
    pub fn refresh_settings(&self) {
        let (s, app) = (self.settings.borrow().clone(), &self.app);
        let choice = s.choice().clone();
        app.set_ai(if choice.plan == Plan::Api { "AI service" } else { name(choice.plan) }.into());
        app.set_plan(s.plan as i32);
        app.set_connections(ModelRc::new(VecModel::from(s.choices.iter().map(connection).collect::<Vec<_>>())));
        app.set_effort(EFFORTS.iter().position(|e| *e == choice.effort).unwrap_or(0) as i32);
        app.global::<Theme>().set_dark(s.dark);
        self.companion.global::<Theme>().set_dark(s.dark);
        app.set_star(s.star);
        app.set_pictures(s.pictures);
        self.show_models(choice.usual_models());
        if choice.plan == Plan::Claude || !choice.ready() {
            return;
        }
        std::thread::spawn(move || {
            let Ok(models) = choice.models() else { return };
            on_window(move |h| {
                if *h.settings.borrow().choice() == choice {
                    h.show_models(models)
                }
            })
        });
    }
    fn show_models(&self, mut models: Vec<String>) {
        let chosen = self.settings.borrow().choice().model.clone();
        if !chosen.is_empty() && !models.iter().take(MODELS).any(|m| *m == chosen) {
            models.retain(|m| *m != chosen);
            models.insert(0, chosen.clone())
        }
        models.truncate(MODELS);
        let shown = |m: &String| SharedString::from(label(m));
        let app = &self.app;
        app.set_model(models.iter().position(|m| *m == chosen).unwrap_or(0) as i32);
        app.set_model_name(if chosen.is_empty() { "Choose a model".into() } else { shown(&chosen) });
        app.set_models(ModelRc::new(VecModel::from(models.iter().map(shown).collect::<Vec<_>>())));
        *self.models.borrow_mut() = models
    }
}
