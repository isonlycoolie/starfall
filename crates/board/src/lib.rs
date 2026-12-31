//! A board that is written on by hand, for lessons and exams. It knows no screen and no AI: it is given lines such as
//! `text "An API carries the question"`, and answers which strokes a pen makes, in what order and how fast.
mod draw;
mod exam;
mod graph;
pub mod icon;
pub mod ink;
mod maths;
pub mod pdf;
pub mod pen;
pub mod player;
mod quiz;
mod read;
mod shape;
mod sheet;

pub use exam::Exam;
pub use quiz::{points, same, Kind, Question};
pub use sheet::{Does, Item, Sheet, OWN, WIDE};
