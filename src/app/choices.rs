//! The settings page: shows what is chosen and takes up changes at once.
use super::home::{on_window, Home};
use super::own_key::describe;
use super::settings::{Settings, API, PLANS};
use super::{Connection, Item, Theme};
use crate::brain::{account_name, accounts, label, pick_account, service_at, Choice, Plan, SERVICES};
use crate::sight;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

const EFFORTS: [&str; 3] = ["low", "medium", "high"];
/// As many as a menu shows at a glance.
const MODELS: usize = 5;

fn connection(choice: &Choice) -> Connection {
    let ready = choice.ready();
    let (name, note) = match (choice.plan, ready) {
        (Plan::Claude, true) => ("Claude".into(), "Through Claude Code on this computer".into()),
        (Plan::Claude, false) => ("Claude".into(), "Install Claude Code and sign in to it first".into()),
        (Plan::ChatGpt, true) => ("ChatGPT".into(), "Through Codex on this computer".into()),
        (Plan::ChatGpt, false) => ("ChatGPT".into(), "Install Codex and sign in to it first".into()),
        (Plan::Api, true) => describe(choice),
        (Plan::Api, false) => ("Your own key".into(), "OpenAI, Google, OpenRouter, a local model and more".into()),
    };
    Connection { name: name.into(), note: note.into(), ready }
}

impl Home {
    pub fn connect_settings(&self) {
        let app = &self.app;
        app.on_choose_plan(|i| on_window(move |h| h.change(|s| s.plan = i as usize % PLANS.len())));
        app.on_choose_model(|i| {
            on_window(move |h| {
                let model = h.models.borrow().get(i as usize).cloned();
                if let Some(model) = model {
                    h.change(|s| s.choice_mut().model = model)
                }
            })
        });
        app.on_choose_account(|i| {
            on_window(move |h| {
                // The first leaves it to us.
                let account = accounts(h.settings.borrow().choice().plan)
                    .get((i as usize).wrapping_sub(1))
                    .cloned()
                    .unwrap_or_default();
                h.change(|s| s.choice_mut().account = account)
            })
        });
        app.on_choose_effort(|i| {
            on_window(move |h| {
                // How hard to think belongs to the person, not to one AI.
                h.change(|s| s.choices.iter_mut().for_each(|c| c.effort = EFFORTS[i as usize % 3].into()))
            })
        });
        app.on_flip_pictures(|| on_window(|h| h.change(|s| s.pictures = !s.pictures)));
        app.on_flip_ahead(|| on_window(|h| h.change(|s| s.ahead = !s.ahead)));
        app.on_choose_look(|i| on_window(move |h| h.change(|s| s.dark = i == 1)));
        app.on_flip_star(|| on_window(|h| h.change(|s| s.star = !s.star)));
        self.connect_own_key()
    }

    pub fn change(&self, how: impl FnOnce(&mut Settings)) {
        how(&mut self.settings.borrow_mut());
        let now = self.settings.borrow().clone();
        now.save();
        self.star.show(now.star);
        sight::allow(now.pictures);
        self.engine.choose(now.choice().clone());
        self.refresh_settings()
    }

    pub fn refresh_settings(&self) {
        let (s, app) = (self.settings.borrow().clone(), &self.app);
        let choice = s.choice().clone();
        app.set_plan(s.plan as i32);
        let connections: Vec<Connection> = s.choices.iter().map(connection).collect();
        app.set_ai(connections[s.plan].name.clone());
        app.set_connections(ModelRc::new(VecModel::from(connections)));
        let api = &s.choices[API];
        let service = service_at(&api.server.address).unwrap_or(SERVICES.len());
        app.set_connected(if api.ready() { service as i32 } else { -1 });
        app.set_effort(EFFORTS.iter().position(|e| *e == choice.effort).unwrap_or(0) as i32);
        app.global::<Theme>().set_dark(s.dark);
        self.companion.global::<Theme>().set_dark(s.dark);
        app.set_star(s.star);
        app.set_pictures(s.pictures);
        app.set_ahead(s.ahead);
        self.show_accounts(&choice);
        self.show_models(choice.usual_models());
        if choice.plan == Plan::Claude || !choice.ready() {
            return;
        }
        std::thread::spawn(move || {
            let Ok(models) = choice.models() else { return };
            on_window(move |h| {
                if *h.settings.borrow().choice() != choice {
                    return;
                }
                if choice.plan == Plan::Api {
                    h.show_own_models(&choice.model, models.clone())
                }
                h.show_models(models)
            })
        });
    }
    /// Only for a person with more than one.
    fn show_accounts(&self, choice: &Choice) {
        let plan = choice.plan;
        let all = if plan == Plan::Api { vec![] } else { accounts(plan) };
        let names = std::iter::once("Automatic").chain(all.iter().map(|a| account_name(a)));
        let items: Vec<Item> = names.map(|n| Item { name: n.into(), ..Item::default() }).collect();
        let chosen = all.iter().position(|a| *a == choice.account).map_or(0, |i| i + 1);
        let app = &self.app;
        app.set_account(chosen as i32);
        app.set_account_text(items[chosen].name.clone());
        let several = all.len() > 1;
        app.set_accounts(ModelRc::new(VecModel::from(if several { items } else { vec![] })));
        if several && chosen == 0 {
            std::thread::spawn(move || {
                let Ok(found) = pick_account(plan, "") else { return };
                on_window(move |h| {
                    let now = h.settings.borrow().choice().clone();
                    if now.plan == plan && now.account.is_empty() {
                        h.app.set_account_text(format!("Automatic ({})", account_name(&found)).into())
                    }
                })
            });
        }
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
