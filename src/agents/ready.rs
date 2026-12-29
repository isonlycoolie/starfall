//! Agents that come with starfall. Their craft was learned from how good open-source projects for such work do it, and
//! put in as few words as it takes: every job pays for them.

/// How a thing to ask is drawn, in the order of the pictures in talk.slint.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Idea {
    Note,
    Table,
    Web,
    Again,
}
use Idea::{Note, Table, Web};

pub struct Ready {
    pub key: &'static str,
    pub name: &'static str,
    /// What one could ask it first, each with the kind of thing it is.
    pub ideas: [(Idea, &'static str); 3],
    /// For the AI.
    pub craft: &'static str,
}

pub const READY: [Ready; 3] = [
    Ready {
        key: "researcher",
        name: "Researcher",
        ideas: [
            (Web, "Find a bus from Dar es Salaam to Arusha tomorrow"),
            (Table, "Compare three phones under 600,000 shillings"),
            (Note, "Find out what a bakery licence needs"),
        ],
        craft: include_str!("researcher.txt"),
    },
    Ready {
        key: "writer",
        name: "Writer",
        ideas: [
            (Note, "Tell Juma that his bread order is ready"),
            (Note, "Make this text shorter and friendlier"),
            (Web, "Answer the last mail from the flour supplier"),
        ],
        craft: include_str!("writer.txt"),
    },
    Ready {
        key: "designer",
        name: "Designer",
        ideas: [
            (Note, "Make a poster for the new bread"),
            (Web, "Make a post for Saturday, square"),
            (Table, "Make a price list in A4"),
        ],
        craft: include_str!("designer.txt"),
    },
];
