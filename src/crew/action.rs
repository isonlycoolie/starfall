//! The words the AI acts with.
use crate::schedule::When;
use serde_json::Deserializer;
use starfall_marks::{Colour, How};

#[derive(Debug, PartialEq, Clone)]
pub enum Target {
    Name(String),
    Id(usize),
    /// Counted from the window's corner.
    At(i32, i32),
    /// A spot in the last picture, written @x,y.
    Seen(i32, i32),
}

/// What to take a picture of.
#[derive(Debug, PartialEq, Clone)]
pub enum Part {
    Whole,
    Of(Target),
    /// Two corners.
    Box(Target, Target),
}

/// Something pointed out to the person, on their screen.
#[derive(Debug, PartialEq, Clone)]
pub struct Mark {
    pub on: Part,
    pub how: Option<How>,
    pub colour: Option<Colour>,
    /// What they are told about it.
    pub words: String,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Action {
    Open(String),
    Use(String),
    Press(Target),
    Double(Target),
    Right(Target),
    Hover(Target),
    Set(Target, String),
    Check(Target, bool),
    Pick(Target, String),
    Type(String),
    Key(String),
    Drag(Vec<Target>),
    /// Keys ("mouse" is its button) held down for so many ms, or until let go, while the AI goes on.
    Hold(Vec<String>, Option<u64>),
    LetGo(Vec<String>),
    /// The AI's program, run on every picture until replaced; none stops it.
    Play(Option<String>),
    /// The mouse moved by so many pixels of the last picture from wherever it is: what turns a game's view.
    Move(i32, i32),
    Scroll(i32),
    /// To so many hundredths of all there is. Without a target, what is in the middle of the window.
    ScrollTo(Option<Target>, u8),
    /// The words from here, or from the first to the second, as a person marks them. Without a target, where they are.
    Select(Option<Target>, String, Option<String>),
    /// At most so many ms: it ends when the window is calm again.
    Pause(u64),
    /// So many ms, whatever happens.
    Exactly(u64),
    /// Words to wait for, and how long to keep waiting even when nothing else changes.
    Wait(String, Option<u64>),
    /// Words to wait for until they are no longer there.
    Gone(String, Option<u64>),
    /// The control, and what must be true of it. Nothing means it must be there.
    Expect(Target, Option<String>),
    Find(String),
    /// All the text of something, or of the page, from these words on.
    Read(Option<Target>, String),
    Look,
    See(Part),
    /// A watch plan, its statements apart by ;
    Watch(String),
    /// So many seconds of the window, or of a part of it, as one picture.
    Stream(f64, Part),
    Also(String),
    /// The steps of a long job, in order.
    Plan(Vec<String>),
    /// A step finished, or, with words, changed.
    Step(usize, Option<String>),
    /// A line an agent keeps about the person, or a new one for that number. Without words it is forgotten.
    Remember(Option<usize>, String),
    /// What the next press will cost, for a limit of the person's.
    Price(String),
    /// To do this job at that time, without being asked again.
    Schedule(When, String),
    /// All that is scheduled, for the AI to read.
    Schedules,
    /// The one with this number is not wanted any more.
    Unschedule(u64),
    /// An agent at work by itself looks at the same thing once more then.
    Again(When),
    /// None takes all marks away.
    Show(Option<Mark>),
    /// The person does the next step, and this is what it is.
    Yours(String),
    /// Rules that are watched and done here, line by line.
    Reflex(String),
    /// A lesson on the board about this, beside the window it is in if that holds the notes.
    Lesson(String, bool),
    /// A piece of it is written.
    Board,
    Join,
    /// And the answers they may press.
    Ask(String, Vec<String>),
    Done(String),
}

/// The keys of hold and let go, each word of the quotes a key, and mouse for its button; then a time, as 2s or 300ms.
fn held(rest: &str) -> (Vec<String>, Option<u64>) {
    let (quote, after) = quoted(rest).unwrap_or_default();
    let mut names: Vec<String> = quote.split_whitespace().map(|k| k.to_lowercase()).collect();
    let mut time = None;
    for w in if quote.is_empty() { rest } else { after }.split_whitespace() {
        if w == "mouse" {
            names.push(w.into())
        } else if let Some(ms) = w.strip_suffix("ms").and_then(|n| n.parse::<f64>().ok()) {
            time = Some(ms as u64)
        } else if let Some(s) = w.strip_suffix('s').and_then(|n| n.parse::<f64>().ok()) {
            time = Some((s * 1000.0) as u64)
        }
    }
    (names, time)
}

/// Reads a leading "quoted" string and returns it with the rest.
fn quoted(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start();
    if !s.starts_with('"') {
        return None;
    }
    let mut words = Deserializer::from_str(s).into_iter::<String>();
    match words.next() {
        Some(Ok(w)) => Some((w, s[words.byte_offset()..].trim())),
        _ => Some((s.trim_matches('"').into(), "")),
    }
}

fn text(s: &str) -> String {
    quoted(s).map(|q| q.0).unwrap_or_else(|| s.trim().into())
}

/// An answer in full, whatever quotes it has inside.
fn whole(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').unwrap_or(s);
    s.strip_suffix('"').unwrap_or(s).replace("\\n", "\n").replace("\\\"", "\"")
}

/// A question, and answers to press if nothing but quoted ones follow it.
fn ask(s: &str) -> Action {
    let (mut rest, mut all) = (s.trim(), vec![]);
    while let Some((one, more)) = quoted(rest).filter(|_| rest.starts_with('"')) {
        all.push(one);
        // The rules put the answers in brackets, and some write those too.
        rest = more.trim_start().trim_start_matches(['[', ',']).trim_start()
    }
    let rest = rest.trim_start_matches(']').trim();
    let short = |a: &String| !a.trim().is_empty() && a.chars().count() <= LONGEST_ANSWER;
    if rest.is_empty() && (2..=1 + MOST_ANSWERS).contains(&all.len()) && all[1..].iter().all(short) {
        let question = all.remove(0);
        return Action::Ask(question, all);
    }
    Action::Ask(whole(s), vec![])
}

/// T or two corners, then in any order how, which colour and "words".
fn show(rest: &str) -> Result<Action, String> {
    let (first, mut more) = target(rest)?;
    let mut on = Part::Of(first);
    if let Part::Of(corner @ (Target::At(..) | Target::Seen(..))) = &on {
        let (next, after) = more.split_once(' ').unwrap_or((more, ""));
        if let Ok(other) = point(next) {
            (on, more) = (Part::Box(corner.clone(), other), after)
        }
    }
    let mut mark = Mark { on, how: None, colour: None, words: String::new() };
    while !more.trim().is_empty() {
        if let Some((words, after)) = quoted(more) {
            (mark.words, more) = (words, after);
            continue;
        }
        let (word, after) = more.trim().split_once(' ').unwrap_or((more.trim(), ""));
        mark.how = word.parse().ok().or(mark.how);
        mark.colour = word.parse().ok().or(mark.colour);
        more = after
    }
    Ok(Action::Show(Some(mark)))
}

const SCHEDULE: &str =
    "schedule needs a time and a job, such as schedule \"weekdays 09:00\" \"Read the new orders and answer them\"";
const MOST_ANSWERS: usize = 3;
/// More is no button any more.
const LONGEST_ANSWER: usize = 24;

/// Every "quoted" string in a row.
fn all_quoted(mut s: &str) -> Vec<String> {
    let mut all = vec![];
    while let Some((one, rest)) = quoted(s) {
        all.push(one);
        s = rest
    }
    all
}

/// Anything else that begins with the word is a thought, such as "Step 1: open it".
fn step(s: &str) -> Option<Action> {
    let (n, rest) = s.trim().split_once(' ').unwrap_or((s.trim(), ""));
    let n = n.parse().ok()?;
    match rest.trim() {
        "" | "done" => Some(Action::Step(n, None)),
        words if words.starts_with('"') => Some(Action::Step(n, Some(text(words)))),
        _ => None,
    }
}

/// "words", or a number and "words". Anything else that begins with the word is a thought.
fn remember(s: &str) -> Option<Action> {
    if let Some((line, _)) = quoted(s) {
        return Some(Action::Remember(None, line));
    }
    let (n, line) = s.trim().split_once(' ')?;
    Some(Action::Remember(Some(n.parse().ok()?), quoted(line)?.0))
}

/// to 80%, to bottom, 12 to top.
fn share(s: &str) -> Option<u8> {
    match s.trim().strip_prefix("to ")?.trim().trim_matches('"') {
        "top" | "start" => Some(0),
        "bottom" | "end" => Some(100),
        n => n.strip_suffix('%')?.trim().parse::<f64>().ok().filter(|n| (0.0..=100.0).contains(n)).map(|n| n as u8),
    }
}

fn scroll(rest: &str) -> Result<Action, String> {
    const HOW: &str = "scroll needs a number of lines, or to and a share, such as scroll to 80% or scroll to bottom";
    if let Some(n) = rest.split_whitespace().next().filter(|_| !rest.contains(" to ")).and_then(|n| n.parse().ok()) {
        return Ok(Action::Scroll(n));
    }
    if let Some(to) = share(rest) {
        return Ok(Action::ScrollTo(None, to));
    }
    let (t, more) = target(rest)?;
    Ok(Action::ScrollTo(Some(t), share(more).ok_or(HOW)?))
}

/// "words", T "words", "from" to "to", T "from" to "to".
fn select(rest: &str) -> Result<Action, String> {
    const HOW: &str = "select needs the words, such as select \"first words\" to \"last words\"";
    let to = |s: &str| s.trim().strip_prefix("to").and_then(quoted).map(|q| q.0);
    let (first, more) = target(rest)?;
    if let (Target::Name(words), true) = (&first, more.is_empty() || to(more).is_some()) {
        return Ok(Action::Select(None, words.clone(), to(more)));
    }
    let (words, more) = quoted(more).ok_or(HOW)?;
    Ok(Action::Select(Some(first), words, to(more)))
}

/// wait exactly 1500, or wait 1500 exactly.
fn exactly(rest: &str) -> Option<u64> {
    let rest = rest.trim();
    rest.strip_prefix("exactly").or_else(|| rest.strip_suffix("exactly"))?.trim().parse().ok()
}

/// Words to wait for, and for how long: "Skip" 14s, gone "Saving", "Saving" gone 14s.
fn wait(rest: &str) -> Action {
    let first = rest.trim().strip_prefix("gone").filter(|r| r.trim_start().starts_with('"'));
    let Some((words, after)) = quoted(first.unwrap_or(rest)) else { return Action::Wait(text(rest), None) };
    let after = after.trim();
    let last = after.strip_prefix("gone");
    let time = last.unwrap_or(after).trim().strip_suffix('s').and_then(|n| n.parse::<f64>().ok());
    let time = time.map(|s| (s * 1000.0) as u64);
    if first.or(last).is_some() {
        Action::Gone(words, time)
    } else {
        Action::Wait(words, time)
    }
}

fn point(s: &str) -> Result<Target, String> {
    let number = |v: &str| v.trim().parse::<f64>().map(|v| v as i32).map_err(|_| format!("{s:?} is not a point"));
    let (x, y) = s.trim_start_matches('@').split_once(',').ok_or(format!("{s:?} is not a point"))?;
    let make = if s.starts_with('@') { Target::Seen } else { Target::At };
    Ok(make(number(x)?, number(y)?))
}

/// stream, stream 5, stream 5s 10,10 400,300
fn stream(s: &str) -> Result<Action, String> {
    let (first, rest) = s.trim().split_once(' ').unwrap_or((s.trim(), ""));
    Ok(match first.trim_end_matches('s').parse() {
        Ok(seconds) => Action::Stream(seconds, part(rest)?),
        Err(_) => Action::Stream(3.0, part(s)?),
    })
}

fn part(s: &str) -> Result<Part, String> {
    if s.trim().is_empty() {
        return Ok(Part::Whole);
    }
    Ok(match target(s)? {
        (a @ (Target::At(..) | Target::Seen(..)), more) => Part::Box(a, point(more)?),
        (one, _) => Part::Of(one),
    })
}

fn target(s: &str) -> Result<(Target, &str), String> {
    if let Some((name, rest)) = quoted(s) {
        return Ok((Target::Name(name), rest));
    }
    let (first, rest) = s.trim().split_once(' ').unwrap_or((s.trim(), ""));
    if first.contains(',') {
        return Ok((point(first)?, rest.trim()));
    }
    match first.parse() {
        Ok(id) => Ok((Target::Id(id), rest.trim())),
        // A name that lost its quotes.
        Err(_) if !s.trim().is_empty() => Ok((Target::Name(s.trim().into()), "")),
        Err(_) => Err("this needs a name, an id or x,y".into()),
    }
}

impl Action {
    /// None for a stray thought.
    pub fn read(line: &str) -> Result<Option<Action>, String> {
        let (verb, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        let on = |make: fn(Target) -> Action| target(rest).map(|t| make(t.0));
        let with = |make: fn(Target, String) -> Action| target(rest).map(|(t, more)| make(t, text(more)));
        Ok(Some(match verb {
            "open" => Action::Open(text(rest)),
            "use" => Action::Use(text(rest)),
            "press" => on(Action::Press)?,
            "double" => on(Action::Double)?,
            "right" => on(Action::Right)?,
            "hover" => on(Action::Hover)?,
            "set" => with(Action::Set)?,
            "pick" => with(Action::Pick)?,
            "check" => target(rest).map(|(t, more)| Action::Check(t, text(more) == "on"))?,
            "type" => Action::Type(text(rest)),
            "key" => Action::Key(text(rest)),
            "drag" => Action::Drag(rest.split_whitespace().map(point).collect::<Result<_, _>>()?),
            "hold" => {
                let (names, time) = held(rest);
                if names.is_empty() {
                    return Err("hold needs its keys, such as hold \"up\" 2s, or hold mouse".into());
                }
                Action::Hold(names, time)
            }
            "play" if rest.trim() == "off" => Action::Play(None),
            "let" if rest.trim_start().starts_with("go") => Action::LetGo(held(&rest.trim_start()[2..]).0),
            "move" => {
                let by = rest.trim().strip_prefix("by").and_then(|p| p.trim().split_once(','));
                let by = by.and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)));
                let (x, y) = by.ok_or("move by x,y: pixels of the last picture, - for left and up")?;
                Action::Move(x, y)
            }
            "scroll" => scroll(rest)?,
            "select" => select(rest)?,
            "read" if rest.trim().is_empty() => Action::Read(None, String::new()),
            "read" => target(rest).map(|(t, more)| Action::Read(Some(t), text(more)))?,
            "wait" => match rest.trim().parse() {
                Ok(ms) => Action::Pause(ms),
                Err(_) => exactly(rest).map_or_else(|| wait(rest), Action::Exactly),
            },
            "expect" => {
                let (t, more) = target(rest)?;
                Action::Expect(t, (!more.is_empty()).then(|| text(more.trim_start_matches(['=', ' ']))))
            }
            "find" => Action::Find(text(rest)),
            "look" => Action::Look,
            "see" => Action::See(part(rest)?),
            "stream" => stream(rest)?,
            "watch" if !rest.trim().is_empty() => Action::Watch(rest.trim().into()),
            "watch" => return Err("watch needs its plan, such as watch when cut say \"New scene\"; until 10m".into()),
            "also" => Action::Also(text(rest)),
            "plan" => match all_quoted(rest) {
                steps if steps.is_empty() => return Err("plan needs its steps, each in quotes".into()),
                steps => Action::Plan(steps),
            },
            "step" => match step(rest) {
                Some(a) => a,
                None => return Ok(None),
            },
            "remember" => match remember(rest) {
                Some(a) => a,
                None => return Ok(None),
            },
            "price" if rest.trim_start().starts_with('"') => Action::Price(text(rest)),
            "schedule" if rest.trim_start().starts_with('"') => {
                let all = all_quoted(rest);
                let [when, job] = &all[..] else { return Err(SCHEDULE.into()) };
                Action::Schedule(when.parse()?, job.trim().into())
            }
            "schedules" if rest.trim().is_empty() => Action::Schedules,
            "unschedule" => {
                let id = rest.trim().trim_matches(['"', '#']).parse();
                Action::Unschedule(
                    id.map_err(|_| "unschedule needs the number that schedules gave, such as unschedule 3")?,
                )
            }
            "again" if rest.trim_start().starts_with('"') => Action::Again(text(rest).parse()?),
            "show" if rest.trim() == "off" => Action::Show(None),
            "show" if rest.trim_start().starts_with(|c: char| c == '"' || c == '@' || c.is_ascii_digit()) => {
                show(rest)?
            }
            "your" if rest.trim_start().starts_with("turn") => {
                let words = quoted(&rest.trim_start()[4..]).ok_or("your turn needs what they are to do, in quotes")?.0;
                Action::Yours(words)
            }
            "lesson" if rest.trim_start().starts_with('"') => {
                let (title, more) = quoted(rest).unwrap_or_default();
                Action::Lesson(title, more.contains("notes"))
            }
            "end" if rest.trim() == "board" => Action::Board,
            "join" => Action::Join,
            "ask" => ask(rest),
            "done" => Action::Done(whole(rest)),
            _ => return Ok(None),
        }))
    }
    /// Does it end the AI's turn?
    pub fn ends_turn(&self) -> bool {
        use Action::*;
        matches!(
            self,
            Find(_)
                | Read(..)
                | Look
                | See(_)
                | Watch(_)
                | Stream(..)
                | Join
                | Schedules
                | Yours(_)
                | Lesson(..)
                | Board
                | Reflex(_)
                | Ask(..)
                | Done(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, Target::*, *};

    fn read(s: &str) -> Action {
        Action::read(s).unwrap().unwrap()
    }

    #[test]
    fn targets_are_names_ids_or_points() {
        assert_eq!(read(r#"press "Save as""#), Press(Name("Save as".into())));
        assert_eq!(read("press 12"), Press(Id(12)));
        assert_eq!(read("double 10,20.6"), Double(At(10, 20)));
        assert_eq!(read("press A1"), Press(Name("A1".into())));
        assert!(Action::read("press").is_err());
    }
    #[test]
    fn a_line_to_keep_is_in_quotes() {
        assert_eq!(read(r#"remember "Reply in Swahili""#), Remember(None, "Reply in Swahili".into()));
        assert_eq!(read(r#"remember 2 """#), Remember(Some(2), String::new()));
        assert_eq!(read(r#"price "49.90 USD""#), Price("49.90 USD".into()));
        assert_eq!(
            read(r#"schedule "weekdays 09:00" "Read the orders""#),
            Schedule("weekdays 09:00".parse().unwrap(), "Read the orders".into())
        );
        assert!(Action::read(r#"schedule "soon" "Read the orders""#).is_err());
        assert_eq!(Action::read("schedule it for later"), Ok(None));
        assert_eq!(Action::read("remember to save it"), Ok(None));
    }
    #[test]
    fn a_lesson_can_stand_beside_their_notes() {
        assert_eq!(read(r#"lesson "Networks" with notes"#), Lesson("Networks".into(), true));
        assert_eq!(read(r#"lesson "Networks""#), Lesson("Networks".into(), false));
        assert_eq!(read("end board"), Board);
        assert_eq!(Action::read("lesson one is about names"), Ok(None));
    }
    #[test]
    fn schedules_are_read_and_cancelled_by_number() {
        assert_eq!(read("schedules"), Schedules);
        assert_eq!(read("unschedule 3"), Unschedule(3));
        assert!(Action::read("unschedule the first").is_err());
        assert_eq!(read(r#"again "2026-12-31 14:30""#), Again("2026-12-31 14:30".parse().unwrap()));
        assert_eq!(Action::read("again and again"), Ok(None));
    }
    #[test]
    fn a_mark_is_on_something_and_may_say_more() {
        let mark = |on, how, colour, words: &str| Show(Some(Mark { on, how, colour, words: words.into() }));
        let save = Part::Of(Name("Save".into()));
        assert_eq!(read(r#"show "Save""#), mark(save.clone(), None, None, ""));
        assert_eq!(
            read(r#"show "Save" circle red "This keeps it""#),
            mark(save, Some(How::Circle), Some(Colour::Red), "This keeps it")
        );
        assert_eq!(read("show 10,20 90,60 arrow"), mark(Part::Box(At(10, 20), At(90, 60)), Some(How::Arrow), None, ""));
        assert_eq!(read(r#"show 7 "Here""#), mark(Part::Of(Id(7)), None, None, "Here"));
        assert_eq!(read("show off"), Show(None));
        assert_eq!(read(r#"your turn "Press Save""#), Yours("Press Save".into()));
        assert_eq!(Action::read("show them how it goes"), Ok(None));
    }
    #[test]
    fn seeing_takes_a_part_a_box_or_nothing() {
        assert_eq!(read("see"), See(Part::Whole));
        assert_eq!(read("stream"), Stream(3.0, Part::Whole));
        assert_eq!(read("stream 5s 10,20 300,400"), Stream(5.0, Part::Box(At(10, 20), At(300, 400))));
        assert_eq!(read(r#"hold "up left" 1.5s"#), Hold(vec!["up".into(), "left".into()], Some(1500)));
        assert_eq!(read("hold mouse 300ms"), Hold(vec!["mouse".into()], Some(300)));
        assert_eq!(read(r#"hold "w""#), Hold(vec!["w".into()], None));
        assert_eq!(read("let go"), LetGo(vec![]));
        assert_eq!(read(r#"let go "up""#), LetGo(vec!["up".into()]));
        assert_eq!(read("move by -40,12"), Move(-40, 12));
        assert_eq!(read("play off"), Play(None));
        assert_eq!(
            read(r#"watch when cut say "New scene"; until 5m"#),
            Watch(r#"when cut say "New scene"; until 5m"#.into())
        );
        assert_eq!(read(r#"see "Seat map""#), See(Part::Of(Name("Seat map".into()))));
        assert_eq!(read("see 10,20 300,400"), See(Part::Box(At(10, 20), At(300, 400))));
        assert_eq!(read("press @12,34"), Press(Seen(12, 34)));
        assert_eq!(read("drag @1,2 3,4"), Drag(vec![Seen(1, 2), At(3, 4)]));
    }
    #[test]
    fn text_keeps_its_quotes_and_lines() {
        assert_eq!(read(r#"type "a \"b\"\nc""#), Type("a \"b\"\nc".into()));
        assert_eq!(read(r#"set 4 "new name""#), Set(Id(4), "new name".into()));
        assert_eq!(read(r#"done "It is "Pro" now""#), Done("It is \"Pro\" now".into()));
    }
    #[test]
    fn a_question_may_bring_its_answers() {
        let asks = |q: &str, a: &[&str]| Ask(q.into(), a.iter().map(|a| a.to_string()).collect());
        assert_eq!(read(r#"ask "Which one?""#), asks("Which one?", &[]));
        assert_eq!(
            read(r#"ask "Send it?\nHello" "Don't send" "Send it""#),
            asks("Send it?\nHello", &["Don't send", "Send it"])
        );
        assert_eq!(read(r#"ask "Send it?" ["No", "Yes"]"#), asks("Send it?", &["No", "Yes"]));
        assert_eq!(read(r#"ask "Is "Pro" right?""#), asks("Is \"Pro\" right?", &[]));
    }
    #[test]
    fn expectations_may_leave_out_the_value() {
        assert_eq!(read(r#"expect "Bold" on"#), Expect(Name("Bold".into()), Some("on".into())));
        assert_eq!(read(r#"expect 7 = "42""#), Expect(Id(7), Some("42".into())));
        assert_eq!(read(r#"expect "Saved""#), Expect(Name("Saved".into()), None));
    }
    #[test]
    fn waiting_takes_words_or_time() {
        assert_eq!(read("wait 200"), Pause(200));
        assert_eq!((read("wait exactly 900"), read("wait 900 exactly")), (Exactly(900), Exactly(900)));
        assert_eq!(read(r#"wait "Skip" 14s"#), Wait("Skip".into(), Some(14000)));
        assert_eq!(read(r#"wait "a|b""#), Wait("a|b".into(), None));
        assert_eq!(read("wait Gone Home"), Wait("Gone Home".into(), None));
        assert_eq!(read(r#"wait gone "Saving…""#), Gone("Saving…".into(), None));
        assert_eq!(read(r#"wait "Loading|Saving" gone 14s"#), Gone("Loading|Saving".into(), Some(14000)));
    }
    #[test]
    fn the_end_can_be_said_instead_of_the_way() {
        assert_eq!(read("scroll -5"), Scroll(-5));
        assert_eq!(read("scroll to 80%"), ScrollTo(None, 80));
        assert_eq!(read("scroll to bottom"), ScrollTo(None, 100));
        assert_eq!(read(r#"scroll "Messages" to top"#), ScrollTo(Some(Name("Messages".into())), 0));
        assert_eq!(read("scroll 12 to 50%"), ScrollTo(Some(Id(12)), 50));
        assert!(Action::read("scroll to 300%").is_err() && Action::read("scroll down").is_err());
        assert_eq!(read(r#"select "two words""#), Select(None, "two words".into(), None));
        assert_eq!(read(r#"select "Dear" to "party""#), Select(None, "Dear".into(), Some("party".into())));
        assert_eq!(read(r#"select 7 "Dear" to "party""#), Select(Some(Id(7)), "Dear".into(), Some("party".into())));
        assert_eq!(read(r#"select "Notes" "Dear""#), Select(Some(Name("Notes".into())), "Dear".into(), None));
        assert_eq!(read("read"), Read(None, String::new()));
        assert_eq!(read(r#"read 7 "Chapter 2""#), Read(Some(Id(7)), "Chapter 2".into()));
    }
    #[test]
    fn a_plan_is_its_steps_and_steps_are_ticked_by_number() {
        assert_eq!(read(r#"plan "Set the tempo" "Add drums""#), Plan(vec!["Set the tempo".into(), "Add drums".into()]));
        assert!(Action::read("plan").is_err());
        assert_eq!(read("step 2 done"), Step(2, None));
        assert_eq!(read("step 3"), Step(3, None));
        assert_eq!(read(r#"step 4 "Add bass instead""#), Step(4, Some("Add bass instead".into())));
        assert_eq!(Action::read("Step 1: open it").unwrap(), None);
    }
    #[test]
    fn prose_is_not_an_action() {
        assert_eq!(Action::read("Now I will open it").unwrap(), None);
    }
}
