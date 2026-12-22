//! Agents that come with starfall. Their craft was learned from how good open-source projects for such work do it, and
//! put in as few words as it takes: every job pays for them. See docs/agents.md.

pub struct Ready {
    pub key: &'static str,
    pub name: &'static str,
    /// For the person, in one line.
    pub about: &'static str,
    /// For the AI.
    pub craft: &'static str,
}

pub const READY: [Ready; 3] = [
    Ready {
        key: "researcher",
        name: "Researcher",
        about: "Finds things out and shows what they rest on",
        craft: include_str!("researcher.txt"),
    },
    Ready {
        key: "writer",
        name: "Writer",
        about: "Writes and improves texts so they sound like you",
        craft: include_str!("writer.txt"),
    },
    Ready {
        key: "designer",
        name: "Designer",
        about: "Makes posters, posts and pages in your design program",
        craft: include_str!("designer.txt"),
    },
];
