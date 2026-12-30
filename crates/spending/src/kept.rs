//! The rules and payments as they are written down. Who keeps them also locks them.
use crate::money::Money;
use crate::rules::{App, Paid, Spending};
use serde_json::{json, Value};

impl Spending {
    pub fn to_json(&self) -> Value {
        let app = |a: &App| json!({"name": a.name, "cap": a.cap, "unseen": a.unseen});
        let paid = |p: &Paid| {
            let (cents, currency) = p.price.as_ref().map(|m| (m.cents, m.currency.as_str())).unzip();
            json!([p.day, p.minute, p.agent, p.place, cents, currency])
        };
        json!({
            "on": self.on, "currency": self.currency, "cap": self.cap,
            "apps": self.apps.iter().map(app).collect::<Vec<_>>(),
            "paid": self.paid.iter().map(paid).collect::<Vec<_>>(),
        })
    }
}

impl From<&Value> for Spending {
    /// It is on only if all of it is understood.
    fn from(v: &Value) -> Spending {
        let list = |key: &str| v[key].as_array().cloned().unwrap_or_default();
        let app = |v: &Value| {
            let unseen = v["unseen"].as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0);
            Some(App { name: v["name"].as_str()?.into(), cap: v["cap"].as_u64(), unseen })
        };
        let paid = |v: &Value| {
            let text = |i: usize| v[i].as_str().unwrap_or_default().to_string();
            let price = v[4].as_u64().map(|cents| Money { cents, currency: text(5) });
            Some(Paid { day: v[0].as_i64()?, minute: v[1].as_i64()?, agent: text(2), place: text(3), price })
        };
        let first = Spending::default();
        let (cap, currency) = (v["cap"].as_u64(), v["currency"].as_str());
        Spending {
            on: v["on"] == true && cap.is_some() && currency.is_some(),
            currency: currency.map_or(first.currency, String::from),
            cap: cap.unwrap_or(first.cap),
            apps: list("apps").iter().filter_map(app).collect(),
            paid: list("paid").iter().filter_map(paid).collect(),
        }
    }
}
