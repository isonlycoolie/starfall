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

