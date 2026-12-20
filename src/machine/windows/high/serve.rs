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

fn open(name: &str, parent: u32) -> Option<File> {
    let file = (0..50).find_map(|_| {
        let f = OpenOptions::new().read(true).write(true).open(name);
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
            let (found, arriving) = reader.read(window).map_err(fail)?;
            json!({"controls": kept.reading(&found), "arriving": arriving})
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

