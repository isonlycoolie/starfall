//! Which agent works when, and what it may do while nobody watches. It knows no system, no window and no AI: it is
//! told what the clock on the wall says, and answers what is due.
mod book;
mod kept;
mod plan;
mod read;
mod wall;
mod when;

pub use book::{Book, Due, Look, GUARD};
pub use plan::{How, May, Plan, Run};
pub use read::{clock, time_of_day};
pub use wall::Wall;
pub use when::{Days, When, LEAST};
