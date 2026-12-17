//! What sends, pays or deletes waits for the person's yes, unless they asked for exactly that. The AI is told to ask by
//! itself; this holds even when it does not.
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Risk {
    Pay,
    Delete,
    Send,
}
use Risk::*;

/// How the names of such buttons begin. Looked through in this order: "Submit order" pays, "Submit" only sends.
const BUTTONS: [(Risk, &[&str]); 3] = [
    (
        Pay,
        &[
            "pay",
            "buy",
            "purchase now",
            "order now",
            "place order",
            "place your order",
            "place my order",
            "complete order",
            "complete purchase",
            "confirm order",
            "confirm purchase",
            "confirm payment",
            "confirm and pay",
            "submit order",
            "submit payment",
            "book now",
            "subscribe",
            "donate",
            "transfer",
        ],
    ),
    (
        Delete,
        &[
            "delete",
            "permanently delete",
            "erase",
            "discard",
            "uninstall",
            "wipe",
            "empty trash",
            "empty bin",
            "empty recycle bin",
            "move to trash",
            "move to bin",
            "don't save",
            "do not save",
            "factory reset",
        ],
    ),
    (Send, &["send", "post", "publish", "submit", "tweet"]),
];

/// Words of the person, or of a question to them, that mean it.
fn means(risk: Risk) -> &'static [&'static str] {
    match risk {
        Pay => &["pay", "buy", "purchase", "order", "book", "subscribe", "donate", "transfer"],
        Delete => &["delete", "erase", "discard", "uninstall", "remove", "wipe", "trash", "empty"],
        Send => &["send", "post", "publish", "submit", "reply", "forward", "tweet"],
    }
}

const NO: [&str; 9] = ["no", "not", "don't", "dont", "never", "without", "before", "until", "nothing"];
/// A reply that begins like this agrees.
const YES: [&str; 13] = [
    "yes",
    "yeah",
    "yep",
    "yup",
    "ok",
    "okay",
    "sure",
    "confirm",
    "confirmed",
    "go ahead",
    "go on",
    "do it",
    "send it",
];
/// After these a yes is not a plain one.
const BUT: [&str; 6] = ["but", "first", "wait", "change", "instead", "except"];

