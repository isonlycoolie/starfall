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
