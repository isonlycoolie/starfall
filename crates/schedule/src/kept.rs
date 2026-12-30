//! The book as it is written down. Who keeps it also locks it.
use crate::book::Book;
use crate::plan::{How, May, Plan, Run};
use crate::wall::Wall;
use serde_json::{json, Value};

const HOW: [(How, &str); 8] = [
    (How::Begun, "begun"),
    (How::Cut, "cut"),
    (How::Done, "done"),
    (How::Asks, "asks"),
    (How::Failed, "failed"),
    (How::Skipped, "skipped"),
    (How::Stopped, "stopped"),
    (How::Missed, "missed"),
];

impl Book {
    pub fn to_json(&self) -> Value {
        let run = |r: &Run| json!([r.slot.0, HOW.iter().find(|h| h.0 == r.how).map(|h| h.1), r.said]);
        let one = |p: &Plan| {
            json!({
                "id": p.id, "agent": p.agent, "job": p.job, "when": p.when.to_string(), "on": p.on, "asks": p.asks,
                "send": p.may.send, "delete": p.may.delete, "until": p.until.0,
                "again": p.again.map(|t| t.0), "looks": p.looks, "runs": p.runs.iter().map(run).collect::<Vec<_>>(),
            })
        };
        self.all.iter().map(one).collect()
    }
}

fn run(v: &Value) -> Option<Run> {
    let how = HOW.iter().find(|h| v[1] == h.1)?.0;
    Some(Run { slot: Wall(v[0].as_i64()?), how, said: v[2].as_str()?.into() })
}

/// None if it cannot be understood. What is missing is never more than nothing allowed.
fn plan(v: &Value) -> Option<Plan> {
    Some(Plan {
        id: v["id"].as_u64()?,
        agent: v["agent"].as_u64()?,
        job: v["job"].as_str()?.into(),
        when: v["when"].as_str()?.parse().ok()?,
        on: v["on"] == true,
        asks: v["asks"] != false,
        may: May { send: v["send"] == true, delete: v["delete"] == true },
        until: Wall(v["until"].as_i64()?),
        again: v["again"].as_i64().map(Wall),
        looks: v["looks"].as_u64().map_or(0, |n| n.min(u8::MAX.into()) as u8),
        waited: None,
        runs: v["runs"].as_array().into_iter().flatten().filter_map(run).collect(),
    })
}

impl From<&Value> for Book {
    fn from(v: &Value) -> Book {
        Book { all: v.as_array().into_iter().flatten().filter_map(plan).collect() }
    }
}
