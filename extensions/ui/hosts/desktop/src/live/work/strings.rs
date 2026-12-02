//! Every word the host adds to the working pane:
//!
//! a document opened from a receipt before its name is known, the lines drawn
//! where a body has nothing to show, a form value shown as text, the palette's
//! entries for the pane, and how long ago a proposal was opened.

use systemprompt_harness::client::screen::governance::Ago;

pub const DOCUMENT: &str = "Document";
pub const FORM_FAILED: &str = "The form was not sent";
pub const DOCUMENT_LOADING: &str = "Reading the document.";
pub const ARTIFACT_MISSING: &str = "This artifact is not in the open session.";
pub const NO_SESSION: &str = "No session is open.";
pub const NO_CHANGE: &str = "This change is no longer in the session.";
pub const JUST_NOW: &str = "just now";
pub const EMPTY_VALUE: &str = "(empty)";
pub const YES: &str = "yes";
pub const NO: &str = "no";
pub const PANE_BACK: &str = "Working pane: Back";
pub const PANE_FORWARD: &str = "Working pane: Forward";
pub const PANE_CLOSE: &str = "Working pane: Close";
pub const DETAILS: &str = "Details";

#[must_use]
pub fn ago(ago: Ago) -> String {
    let unit = |n: u32, one: &str| {
        if n == 1 {
            format!("1 {one} ago")
        } else {
            format!("{n} {one}s ago")
        }
    };
    match ago {
        Ago::JustNow => JUST_NOW.to_owned(),
        Ago::Minutes(n) => unit(n, "minute"),
        Ago::Hours(n) => unit(n, "hour"),
        Ago::Days(n) => unit(n, "day"),
    }
}
