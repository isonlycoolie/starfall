//! The helper: a copy of starfall run as administrator, which reads and presses for it what it cannot reach itself.
//! It answers only the starfall that started it, does nothing else, and ends with it.
use super::level::{is_above, of};
use super::wire::{out, rect_out};
use crate::feed::{Control, Reader};
use crate::machine::feed::Element;
use crate::machine::Point;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::AsRawHandle;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;

/// Readings whose elements are kept. Older ones are gone from the screen anyway.
const KEPT: usize = 8;

/// The news pipe only carries what the helper writes, so it is opened for writing alone.
fn open(name: &str, parent: u32, read: bool) -> Option<File> {
    let file = (0..50).find_map(|_| {
        let f = OpenOptions::new().read(read).write(true).open(name);
        f.map_err(|_| std::thread::sleep(Duration::from_millis(100))).ok()
    })?;
    let mut server = 0;
    let _ = unsafe { GetNamedPipeServerProcessId(HANDLE(file.as_raw_handle()), &mut server) };
    (server == parent).then_some(file)
}

/// Elements by number, the newest readings only.
#[derive(Default)]
struct Kept {
    next: u64,
    all: HashMap<u64, Element>,
    readings: VecDeque<Vec<u64>>,
}

impl Kept {
    fn reading(&mut self, controls: &[Control]) -> Vec<Value> {
        let mut ids = vec![];
        let said = controls.iter().map(|c| {
            self.next += 1;
            self.all.insert(self.next, c.el.clone());
            ids.push(self.next);
            out(c, self.next)
        });
        let said = said.collect();
        self.readings.push_back(ids);
        if self.readings.len() > KEPT {
            self.readings.pop_front().into_iter().flatten().for_each(|id| drop(self.all.remove(&id)))
        }
        said
    }
    fn one(&mut self, c: Option<Control>) -> Value {
        c.map_or(Value::Null, |c| self.reading(&[c]).remove(0))
    }
    fn get(&self, v: &Value) -> Result<&Element, String> {
        v.as_u64().and_then(|id| self.all.get(&id)).ok_or("that control is gone".into())
    }
}

fn answer(reader: &Reader, kept: &mut Kept, q: &Value) -> Result<Value, String> {
    let window = q["window"].as_i64().unwrap_or(0) as isize;
    let words = q["words"].as_str().unwrap_or_default();
    let fail = |e: windows::core::Error| e.message();
    Ok(match q["do"].as_str().unwrap_or_default() {
        "read" => {
            let f = reader.read(window).map_err(fail)?;
            json!({"controls": kept.reading(&f.controls), "arriving": f.arriving, "partial": f.partial})
        }
        "named" => json!(kept.reading(&reader.read_named(window, words).map_err(fail)?)),
        "text" => {
            let page = super::wire::back(&q["control"]).ok_or("no such control")?;
            let page = Control { el: kept.get(&q["control"]["id"])?.clone(), ..page };
            kept.one(reader.usable_at(&page, words))
        }
        "option" | "covering" => {
            let c = super::wire::back(&q["control"]).ok_or("no such control")?;
            let c = Control { el: kept.get(&q["control"]["id"])?.clone(), ..c };
            if q["do"] == "option" {
                json!(reader.option_at(&c, words).map(|p| [p.x, p.y]))
            } else {
                let at = Point { x: q["x"].as_i64().unwrap_or(0) as i32, y: q["y"].as_i64().unwrap_or(0) as i32 };
                json!(reader.covering(&c, at))
            }
        }
        "scroll_to" => {
            let c = super::wire::back(&q["control"]).map(|c| {
                let el = kept.get(&q["control"]["id"])?.clone();
                Ok::<_, String>(Control { el, ..c })
            });
            json!(reader.scroll_to(window, c.transpose()?.as_ref(), q["number"].as_f64().unwrap_or(0.0)))
        }
        "element" => element(kept.get(&q["id"])?, q)?,
        "input" => {
            let bytes: Vec<u8> =
                q["bytes"].as_array().ok_or("no input")?.iter().filter_map(|b| b.as_u64()).map(|b| b as u8).collect();
            super::super::pointer::send_bytes(&bytes)?;
            Value::Null
        }
        other => return Err(format!("the helper does not do {other:?}")),
    })
}

fn element(el: &Element, q: &Value) -> Result<Value, String> {
    Ok(match q["op"].as_str().unwrap_or_default() {
        "rect" => el.rect().map_or(Value::Null, rect_out),
        "out_of_view" => json!(el.out_of_view()),
        "scroll_into_view" => json!(el.scroll_into_view()),
        "has_keyboard" => json!(el.has_keyboard()),
        "value" => json!(el.value()),
        "writable" => json!(el.writable()),
        "is_on" => json!(el.is_on()),
        "chosen" => json!(el.chosen()),
        "set_number" => json!(el.set_number(q["number"].as_f64().unwrap_or(0.0))?),
        "select" => json!(el.select(q["from"].as_str().unwrap_or_default(), q["to"].as_str())?),
        "all_text" => json!(el.all_text()),
        other => return Err(format!("the helper does not do {other:?}")),
    })
}

/// Tells starfall what changes in windows above it, as its own watch would if it could.
fn tell_changes(mut news: File, parent: u32) {
    let level = of(parent).unwrap_or(0x2000);
    let (send, changes) = mpsc::channel::<u32>();
    super::super::hooks::on_changes(send);
    // Programs change many times a second; once in a while is enough to know it is not quiet.
    let mut last: HashMap<u32, Instant> = HashMap::new();
    for pid in changes {
        let fresh = last.get(&pid).is_none_or(|t| t.elapsed() > Duration::from_millis(10));
        if fresh && is_above(pid, level) {
            last.insert(pid, Instant::now());
            if writeln!(news, "{pid}").is_err() {
                return;
            }
        }
    }
}

pub fn serve(name: &str, parent: u32) {
    let (Some(talk), Some(news)) = (open(name, parent, true), open(&format!("{name}-news"), parent, false)) else {
        return;
    };
    std::thread::spawn(move || tell_changes(news, parent));
    let Ok(reader) = Reader::new() else { return };
    let (mut to, mut kept) = (talk.try_clone().expect("pipe"), Kept::default());
    for line in BufReader::new(talk).lines().map_while(Result::ok) {
        let q: Value = serde_json::from_str(&line).unwrap_or_default();
        let said = match answer(&reader, &mut kept, &q) {
            Ok(v) => json!({"ok": v}),
            Err(e) => json!({"error": e}),
        };
        if writeln!(to, "{said}").and_then(|_| to.flush()).is_err() {
            return;
        }
    }
}
