//! Connecting a service the person has a key for: pick it, paste the key, pick a model.
use super::home::{on_window, Home};
use super::settings::API;
use super::Item;
use crate::brain::{first_choice, label, service_at, Choice, Server, SERVICES};
use slint::{ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use windows::core::{w, HSTRING};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// More than one can look through: they search instead.
const MOST: usize = 60;

#[derive(Default)]
pub struct OwnKey {
    /// Which of `SERVICES` the page shows; one past the last is "Custom".
    service: Cell<usize>,
    models: RefCell<Vec<String>>,
    /// Those that match what is searched.
    found: RefCell<Vec<String>>,
}

/// What came of trying a service.
struct Tried {
    choice: Choice,
    models: Vec<String>,
    wrong: Option<String>,
}

fn attempt(mut choice: Choice) -> Tried {
    let sentence = |e: String| format!("{}{}.", e[..1].to_uppercase(), e[1..].trim_end_matches('.'));
    let end = |choice, models, wrong| Tried { choice, models, wrong };
    if choice.server.address.is_empty() {
        return end(choice, vec![], Some("Write the address first.".into()));
    }
    let models = match choice.models() {
        Ok(models) => models,
        // Some small servers have no list. Then the person has to know the name.
        Err(_) if !choice.model.is_empty() => vec![],
        Err(e) => return end(choice, vec![], Some(sentence(e))),
    };
    if choice.model.is_empty() {
        match first_choice(&choice.server.address, &models) {
            Some(m) => choice.model = m.clone(),
            None => return end(choice, models, Some("It answers, but has no model yet.".into())),
        }
    }
    let wrong = choice.test().err().map(sentence);
    end(choice, models, wrong)
}

impl Home {
    pub fn connect_own_key(&self) {
        let app = &self.app;
        app.on_choose_service(|i| on_window(move |h| h.choose_service(i as usize)));
        app.on_connect(|address, key, model| on_window(move |h| h.try_key(&address, &key, &model)));
        app.on_choose_api_model(|i| {
            on_window(move |h| {
                let model = h.own_key.found.borrow().get(i as usize).cloned().unwrap_or_default();
                h.try_key(&h.app.get_address(), &h.app.get_key(), &model)
            })
        });
        app.on_search_models(|words| on_window(move |h| h.find_models(&words)));
        app.on_get_key(|| {
            on_window(|h| {
                let page = SERVICES.get(h.own_key.service.get()).map_or("", |s| s.keys);
                unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(page), None, None, SW_SHOWNORMAL) };
            })
        });
        self.show_own_key()
    }

    /// Fills the page with what is saved.
    fn show_own_key(&self) {
        let (c, app) = (self.settings.borrow().choices[API].clone(), &self.app);
        let service = match c.server.address.as_str() {
            "" => 0,
            address => service_at(address).unwrap_or(SERVICES.len()),
        };
        self.own_key.service.set(service);
        app.set_service(service as i32);
        app.set_address(c.server.address.into());
        app.set_key(c.server.key.into());
        self.show_own_models(&c.model, vec![])
    }
    fn choose_service(&self, i: usize) {
        self.app.set_api_says("".into());
        let saved = self.settings.borrow().choices[API].server.address.clone();
        if !saved.is_empty() && service_at(&saved).unwrap_or(SERVICES.len()) == i {
            return self.show_own_key();
        }
        self.own_key.service.set(i);
        self.app.set_service(i as i32);
        self.app.set_address("".into());
        self.app.set_key("".into());
        self.show_own_models("", vec![])
    }

    fn try_key(&self, address: &str, key: &str, model: &str) {
        let address = SERVICES.get(self.own_key.service.get()).map_or(address.trim(), |s| s.address);
        let server = Server { address: address.into(), key: key.trim().into() };
        let choice = Choice { server, model: model.trim().into(), ..self.settings.borrow().choices[API].clone() };
        self.app.set_api_busy(true);
        self.app.set_api_wrong(false);
        self.app.set_api_says("".into());
        std::thread::spawn(move || {
            let tried = attempt(choice);
            on_window(move |h| h.tried_key(tried))
        });
    }
    fn tried_key(&self, t: Tried) {
        self.app.set_api_busy(false);
        self.app.set_api_wrong(t.wrong.is_some());
        self.show_own_models(&t.choice.model, t.models);
        self.app.set_api_says(t.wrong.clone().unwrap_or("Connected.".into()).into());
        if t.wrong.is_none() {
            self.change(|s| s.choices[API] = t.choice)
        }
    }

    pub fn show_own_models(&self, chosen: &str, models: Vec<String>) {
        self.app.set_api_model(chosen.into());
        self.app.set_api_listed(!models.is_empty());
        *self.own_key.models.borrow_mut() = models;
        self.find_models("")
    }
    fn find_models(&self, words: &str) {
        let words = words.to_lowercase();
        let all = self.own_key.models.borrow();
        let fits = |m: &&String| words.split_whitespace().all(|w| m.to_lowercase().contains(w));
        let found: Vec<String> = all.iter().filter(fits).take(MOST).cloned().collect();
        let chosen = self.app.get_api_model();
        self.app.set_api_chosen(found.iter().position(|m| *m == chosen.as_str()).map_or(-1, |i| i as i32));
        // With the maker in front where there is one: two may have a model of the same name.
        let item = |m: &String| Item { name: m.trim_start_matches("models/").into(), ..Default::default() };
        self.app.set_api_models(ModelRc::new(VecModel::from(found.iter().map(item).collect::<Vec<_>>())));
        *self.own_key.found.borrow_mut() = found
    }
}

/// How the connected service is called, and what it runs.
pub fn describe(choice: &Choice) -> (String, String) {
    let name = service_at(&choice.server.address).map_or("Custom", |i| SERVICES[i].name);
    (name.into(), label(&choice.model))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Plan;

    #[test]
    fn an_address_is_asked_for_before_anything_is_sent() {
        assert_eq!(attempt(Choice::of(Plan::Api)).wrong.unwrap(), "Write the address first.");
    }
}
