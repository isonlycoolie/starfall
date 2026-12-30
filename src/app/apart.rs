//! What starfall stays out of: the page with the list, and the small window that adds to it.
use super::home::{on_window, Home};
use super::{Apart, Page};
use crate::crew::site_of;
use crate::machine::desktop::programs;
use crate::machine::run::choose_program;
use crate::spending;
use slint::{ModelRc, VecModel};
use std::cell::{Cell, RefCell};

/// More than one looks through. The rest is found by writing.
const MOST: usize = 120;
const OFTEN: [&str; 3] = ["1Password", "Banking", "Photos"];

/// How it is drawn: a place in `Kinds.icons` of apart.slint, and words that names of the kind have in them.
const APP: i32 = 0;
pub const WEB: i32 = 1;
const KINDS: [(i32, &[&str]); 8] = [
    (2, &["password", "bitwarden", "lastpass", "keepass", "keychain", "authenticator"]),
    (3, &["bank", "pay", "wallet", "money"]),
    (4, &["excel", "sheets", "numbers", "calc"]),
    (5, &["outlook", "mail", "thunderbird"]),
    (6, &["photo", "picture", "image", "gallery"]),
    (7, &["whatsapp", "telegram", "signal", "messenger", "messages", "chat", "slack", "teams", "discord"]),
    (WEB, &["chrome", "edge", "firefox", "safari", "opera", "brave", "browser"]),
    (8, &["word", "note", "docs", "pages"]),
];

#[derive(Default)]
pub struct Aparts {
    /// What is installed here, once it was looked for.
    programs: RefCell<Vec<String>>,
    written: RefCell<String>,
    /// The small window adds to the places agents may pay in, and not to those it stays out of.
    pays: Cell<bool>,
}

pub fn kind(name: &str) -> i32 {
    let name = name.to_lowercase();
    KINDS.iter().find(|(_, words)| words.iter().any(|w| name.contains(w))).map_or(APP, |(k, _)| *k)
}
fn has(all: &[String], name: &str) -> bool {
    all.iter().any(|n| n.eq_ignore_ascii_case(name))
}
fn model(all: Vec<Apart>) -> ModelRc<Apart> {
    ModelRc::new(VecModel::from(all))
}

/// What the small window offers for these words: a website, or programs by a part of their name.
fn found(words: &str, programs: &[String], out: &[String], sites: &[String]) -> Vec<Apart> {
    let words = words.trim();
    let site = site_of(words);
    if !site.is_empty() {
        let (out, note) = (has(sites, &site), "Website, with all its pages".into());
        return vec![Apart { name: site.into(), kind: WEB, note, out }];
    }
    // Their own ones first, then what is installed.
    let own = out.iter().rev().filter(|n| !has(programs, n));
    let part = words.to_lowercase();
    let all = own.chain(programs).filter(|n| n.to_lowercase().contains(&part));
    let one = |n: &String| Apart { name: n.into(), kind: kind(n), out: has(out, n), ..Apart::default() };
    let mut found: Vec<Apart> = all.take(MOST).map(one).collect();
    if !words.is_empty() && !found.iter().any(|a| a.name.eq_ignore_ascii_case(words)) {
        found.push(Apart { name: words.into(), note: "Add it by this name".into(), ..Apart::default() })
    }
    found
}

impl Home {
    pub fn connect_apart(&self) {
        let app = &self.app;
        app.on_apart_add(|| on_window(|h| h.find_app(false)));
        app.on_apart_find(|words| {
            on_window(move |h| {
                *h.aparts.written.borrow_mut() = words.into();
                h.show_found()
            })
        });
        app.on_apart_put(|name| {
            on_window(move |h| {
                h.put_apart(&name);
                h.app.set_apart_name("".into())
            })
        });
        app.on_apart_first(|| {
            on_window(|h| {
                let words = h.aparts.written.take();
                if words.trim().is_empty() {
                    return;
                }
                let first = h.found(&words).into_iter().find(|a| !a.out);
                h.show_found();
                if let Some(first) = first {
                    h.put_apart(&first.name)
                }
            })
        });
        app.on_apart_to_own(|| {
            on_window(|h| {
                let words = h.aparts.written.take();
                let words = if site_of(&words).is_empty() { words.trim() } else { "" };
                h.app.set_apart_name(words.into());
                h.app.set_apart_own(true);
                h.show_found()
            })
        });
        app.on_apart_file(|| {
            std::thread::spawn(|| {
                let Some(file) = choose_program("Choose the program") else { return };
                let name = file.file_stem().unwrap_or_default().to_string_lossy().to_string();
                on_window(move |h| h.app.set_apart_name(name.into()))
            });
        });
        app.on_apart_done(|| {
            on_window(|h| {
                h.app.set_adding(false);
                h.app.set_apart_own(false);
                h.app.set_apart_name("".into())
            })
        });
        app.on_apart_let_in(|name| on_window(move |h| h.let_in(&name)))
    }

    /// The page and what the settings say about it.
    pub fn show_apart(&self) {
        let (s, app) = (self.settings.borrow(), &self.app);
        let one = |n: &String, kind: i32| Apart { name: n.into(), kind, out: true, ..Apart::default() };
        app.set_apart_apps(model(s.kept_out.iter().rev().map(|n| one(n, kind(n))).collect()));
        app.set_apart_sites(model(s.sites.iter().rev().map(|n| one(n, WEB)).collect()));
        app.set_apart_count((s.kept_out.len() + s.sites.len()) as i32);
        let often = OFTEN.map(|n| Apart { name: n.into(), kind: kind(n), ..Apart::default() });
        app.set_apart_often(model(often.into()));
        drop(s);
        if app.get_adding() {
            self.show_found()
        }
    }
    /// `pays`: for the places agents may pay in.
    pub fn find_app(&self, pays: bool) {
        self.aparts.pays.set(pays);
        self.aparts.written.take();
        self.app.set_apart_own(false);
        self.app.set_adding(true);
        self.show_found();
        std::thread::spawn(|| {
            let mut names: Vec<String> = programs().into_iter().map(|p| p.name).collect();
            names.sort_by_key(|n| n.to_lowercase());
            names.dedup();
            on_window(move |h| {
                *h.aparts.programs.borrow_mut() = names;
                h.show_found()
            })
        });
    }
    fn found(&self, words: &str) -> Vec<Apart> {
        let programs = self.aparts.programs.borrow();
        if self.aparts.pays.get() {
            // What one pays in a browser belongs to the website.
            let programs: Vec<String> = programs.iter().filter(|n| kind(n) != WEB).cloned().collect();
            let names: Vec<String> = spending::now().apps.into_iter().map(|a| a.name).collect();
            let (sites, own): (Vec<_>, Vec<_>) = names.into_iter().partition(|n| site_of(n) == *n);
            return found(words, &programs, &own, &sites);
        }
        let s = self.settings.borrow();
        found(words, &programs, &s.kept_out, &s.sites)
    }
    fn show_found(&self) {
        let words = self.aparts.written.borrow().clone();
        self.app.set_apart_looking(!words.trim().is_empty());
        self.app.set_apart_found(model(self.found(&words)))
    }
    /// On the list, or off it again.
    fn put_apart(&self, name: &str) {
        let name = name.trim().to_string();
        // On its own page it is the name of a program, whatever it looks like.
        let site = if self.app.get_apart_own() { String::new() } else { site_of(&name) };
        if self.aparts.pays.get() {
            let name = if site.is_empty() { name } else { site };
            if !name.is_empty() {
                self.change_spending(|s| match s.apps.iter().position(|a| a.name.eq_ignore_ascii_case(&name)) {
                    Some(at) => drop(s.apps.remove(at)),
                    None => s.apps.push(spending::App { name, ..Default::default() }),
                })
            }
            return self.show_found();
        }
        self.change(|s| {
            let (list, name) = if site.is_empty() { (&mut s.kept_out, name) } else { (&mut s.sites, site) };
            if has(list, &name) {
                list.retain(|n| !n.eq_ignore_ascii_case(&name))
            } else if !name.is_empty() {
                list.push(name)
            }
        })
    }
    fn let_in(&self, name: &str) {
        let was = (self.settings.borrow().kept_out.clone(), self.settings.borrow().sites.clone());
        self.change(|s| {
            s.kept_out.retain(|n| n != name);
            s.sites.retain(|n| n != name)
        });
        self.toast_with(&format!("starfall can use {name} again"), "Undo", move |h| {
            h.change(|s| (s.kept_out, s.sites) = was);
            h.app.set_page(Page::Apart)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(words: &str) -> Vec<String> {
        let programs = ["Excel", "Photos", "Word"].map(String::from);
        let own = ["Till".to_string(), "photos".into(), "My bank".into()];
        found(words, &programs, &own, &["example.com".into()]).iter().map(|a| format!("{}{}", a.name, a.out)).collect()
    }
    #[test]
    fn own_ones_come_first_and_a_new_name_can_be_added() {
        assert_eq!(names(""), ["My banktrue", "Tilltrue", "Excelfalse", "Photostrue", "Wordfalse"]);
        assert_eq!(names(" wo "), ["Wordfalse", "wofalse"]);
        assert_eq!(names("word"), ["Wordfalse"]);
        assert_eq!(names("https://www.Example.com/a"), ["example.comtrue"]);
    }
    #[test]
    fn each_is_drawn_as_what_it_is() {
        let kinds = ["1Password", "Banking", "Google Chrome", "Excel", "Photos", "Word", "Till"].map(kind);
        assert_eq!(kinds, [2, 3, 1, 4, 6, 8, 0]);
    }
}
