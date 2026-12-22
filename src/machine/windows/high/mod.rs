//! Windows of programs that run as administrator, such as installers. starfall reaches them through a helper that
//! runs as administrator too, started only with the person's yes on Windows' own prompt, and ended with the job.
mod level;
mod link;
mod serve;
mod wire;

use crate::feed::{Control, Found};
use crate::machine::desktop::{front, Window};
use crate::machine::{Point, Rect};
use serde_json::json;

pub use level::{asking, is_high};
pub use link::{lift, lower, running, NO};

/// What the helper is started with.
const FLAG: &str = "--high";

/// Runs as the helper, if that is what this copy was started for.
pub fn serves() -> bool {
    let args: Vec<String> = std::env::args().collect();
    match args.iter().position(|a| a == FLAG) {
        Some(i) => {
            let (name, parent) = (args.get(i + 1), args.get(i + 2).and_then(|p| p.parse().ok()));
            if let (Some(name), Some(parent)) = (name, parent) {
                serve::serve(name, parent)
            }
            true
        }
        None => false,
    }
}

/// Should what reads this window go through the helper?
pub(super) fn through(w: Window) -> bool {
    running() && is_high(w)
}

/// Input for a window in front that runs above us.
pub(super) fn front_is_high() -> bool {
    running() && is_high(front())
}

pub(super) fn read(w: Window) -> Result<Found, String> {
    let got = link::ask(json!({"do": "read", "window": w}))?;
    let controls = got["controls"].as_array().map_or(vec![], |all| all.iter().filter_map(wire::back).collect());
    let is = |what: &str| got[what].as_bool().unwrap_or(false);
    Ok(Found { controls, arriving: is("arriving"), partial: is("partial") })
}

pub(super) fn named(w: Window, name: &str) -> Result<Vec<Control>, String> {
    let got = link::ask(json!({"do": "named", "window": w, "words": name}))?;
    Ok(got.as_array().map_or(vec![], |all| all.iter().filter_map(wire::back).collect()))
}

/// What the helper needs to know of a control: all of it, with its number.
fn sent(c: &Control, id: u64) -> serde_json::Value {
    wire::out(c, id)
}

pub(super) fn text_at(page: &Control, id: u64, words: &str) -> Option<Control> {
    let got = link::ask(json!({"do": "text", "control": sent(page, id), "words": words})).ok()?;
    wire::back(&got)
}

pub(super) fn option_at(c: &Control, id: u64, option: &str) -> Option<Point> {
    let got = link::ask(json!({"do": "option", "control": sent(c, id), "words": option})).ok()?;
    Some(Point { x: got.get(0)?.as_i64()? as i32, y: got.get(1)?.as_i64()? as i32 })
}

pub(super) fn covering(c: &Control, id: u64, at: Point) -> Option<String> {
    let got = link::ask(json!({"do": "covering", "control": sent(c, id), "x": at.x, "y": at.y})).ok()?;
    got.as_str().map(String::from)
}

pub(super) fn scroll_to(w: Window, c: Option<&Control>, share: f64) -> bool {
    let id = c.and_then(|c| c.el.number());
    let c = c.zip(id).map(|(c, id)| sent(c, id));
    link::ask(json!({"do": "scroll_to", "window": w, "control": c, "number": share})).is_ok_and(|v| v == true)
}

pub(super) fn select(id: u64, from: &str, to: Option<&str>) -> Result<(), String> {
    link::ask(json!({"do": "element", "id": id, "op": "select", "from": from, "to": to})).map(drop)
}

/// One question about one element.
pub(super) fn element(id: u64, op: &str, number: f64) -> Result<serde_json::Value, String> {
    link::ask(json!({"do": "element", "id": id, "op": op, "number": number}))
}

pub(super) fn rect(v: &serde_json::Value) -> Option<Rect> {
    wire::rect_in(v)
}

pub(super) fn input(bytes: &[u8]) -> Result<(), String> {
    link::ask(json!({"do": "input", "bytes": bytes})).map(drop)
}
