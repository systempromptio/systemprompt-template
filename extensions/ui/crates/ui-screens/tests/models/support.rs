//! Ids and results shared by the screen model tests.

use systemprompt_identifiers::engine::{IdClock, SessionId};

pub fn id(n: u32) -> SessionId {
    SessionId::parse(&format!("ses_000000000000100000000{n:05}")).unwrap()
}

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

// One clock for every id the tests mint, so ids a test compares are ordered.
pub static IDS: IdClock = IdClock::new();
