//! Controls as they travel between starfall and its helper, one line of JSON each way.
use super::super::feed::Element;
use crate::feed::{Control, Kind};
use crate::machine::Rect;
use serde_json::{json, Value};

const KINDS: [Kind; 17] = [
    Kind::Button,
    Kind::Field,
    Kind::Check,
    Kind::Radio,
    Kind::Combo,
    Kind::Link,
    Kind::Item,
    Kind::Menu,
    Kind::Tab,
    Kind::Tree,
    Kind::Doc,
    Kind::Text,
    Kind::Slider,
    Kind::Row,
    Kind::Image,
    Kind::Progress,
    Kind::Area,
];
/// The states a control can be in. They are kept as words that never change.
const STATES: [&str; 7] = ["", "on", "off", "selected", "open", "closed", "disabled"];

pub fn rect_out(r: Rect) -> Value {
    json!([r.left, r.top, r.right, r.bottom])
}
pub fn rect_in(v: &Value) -> Option<Rect> {
    let n = |i: usize| v.get(i)?.as_i64().map(|x| x as i32);
    Some(Rect { left: n(0)?, top: n(1)?, right: n(2)?, bottom: n(3)? })
}

/// A control, with the number the helper keeps its element by.
pub fn out(c: &Control, id: u64) -> Value {
    json!({
        "key": c.key, "kind": KINDS.iter().position(|k| *k == c.kind), "name": c.name, "value": c.value,
        "state": c.state, "shortcut": c.shortcut, "help": c.help, "hidden": c.out_of_view,
        "focused": c.focused, "rect": rect_out(c.rect), "window": c.window, "id": id,
    })
}

pub fn back(v: &Value) -> Option<Control> {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let said = v["state"].as_str().unwrap_or_default();
    Some(Control {
        key: v["key"].as_array()?.iter().filter_map(|x| x.as_i64().map(|x| x as i32)).collect(),
        kind: *KINDS.get(v["kind"].as_u64()? as usize)?,
        name: text("name"),
        value: text("value"),
        state: STATES.iter().find(|s| **s == said).copied().unwrap_or(""),
        shortcut: text("shortcut"),
        help: text("help"),
        out_of_view: v["hidden"].as_bool().unwrap_or(false),
        focused: v["focused"].as_bool().unwrap_or(false),
        rect: rect_in(&v["rect"])?,
        window: v["window"].as_i64()? as isize,
        el: Element::Far(v["id"].as_u64()?),
    })
}

