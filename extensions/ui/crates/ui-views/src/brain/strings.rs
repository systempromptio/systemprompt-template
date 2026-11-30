//! Every word the Brain page shows, so the view bodies hold none.

use systemprompt_harness::client::screen::brain::{BrainFailure, Decision};

pub const BRAIN: &str = "Brain";
pub const FACTS: &str = "Facts";
pub const LOADING: &str = "Loading the Brain";
pub const SEARCH: &str = "Search facts";
pub const SEARCH_HINT: &str = "Search";
pub const FILTERS: &str = "Filters";
pub const CLEAR_FILTERS: &str = "Clear the filters";
pub const LOAD_MORE: &str = "Load more facts";
pub const MORE_TO_LOAD: &str = "More facts to load";
pub const PINNED: &str = "Pinned, ";
pub const RETRY: &str = "Try again";
pub const NEXT_LOAD: &str = "Check the connection, then try again.";

pub const EMPTY_TITLE: &str = "No facts yet";
pub const EMPTY_BODY: &str = "A fact arrives here when you accept a memory proposal. Agents propose one when a session settles a decision or a preference.";
pub const NO_MATCHES_TITLE: &str = "No matching facts";
pub const NO_MATCHES_BODY: &str = "Clear the filters or try other words.";
pub const UNAVAILABLE: &str = "Brain unavailable";
pub const OFFLINE_TITLE: &str = "Offline";
pub const OFFLINE: &str = "Facts show when the connection returns";
pub const DENIED_TITLE: &str = "Brain blocked by policy";
pub const DENIED: &str = "Your account may not read the Brain on this instance";
pub const NEXT_DENIED: &str = "Ask an administrator for access.";
pub const ASK_ACCESS: &str = "Ask for access";

pub const WITHHELD_TITLE: &str = "Brain off for this instance";
pub const WITHHELD_BODY: &str = "An administrator turns it on for this app in the instance's extension settings. It shows here once they have.";
pub const DETACHED_TITLE: &str = "Brain off";
pub const DETACHED_BODY: &str = "Connect to an instance to see your team's memory.";
pub const DISABLED_TITLE: &str = "Brain off on this instance";
pub const DISABLED_BODY: &str =
    "The instance has its Brain turned off. An administrator can turn it on.";
pub const OPEN_INSTANCE: &str = "Open the instance";

pub const FACT: &str = "Fact";
pub const FACT_LOADING: &str = "Loading the fact";
pub const CLOSE_FACT: &str = "Close the fact";
pub const SOURCE: &str = "Source";
pub const RECORDED: &str = "Recorded";
pub const FIELDS: &str = "Fields";
pub const TIMELINE: &str = "Timeline";
pub const NO_TIMELINE: &str = "No revisions recorded.";

pub const PROPOSALS: &str = "Memory proposals";
pub const WILL_REMEMBER: &str = "Will remember";
pub const ACCEPT: &str = "Accept";
pub const REJECT: &str = "Reject";
pub const ACCEPTING: &str = "Remembering";
pub const REJECTING: &str = "Rejecting";
pub const REFUSED_TITLE: &str = "Decision refused";
pub const NEXT_REFUSED: &str = "The proposal is back in the queue; decide again.";

pub const fn failure(failure: BrainFailure) -> &'static str {
    match failure {
        BrainFailure::NoInstance => "No instance with the Brain is connected",
        BrainFailure::Unconfirmed => "The instance has not confirmed its Brain yet",
        BrainFailure::Disabled => "The Brain is turned off on this instance",
        BrainFailure::NotFound => "That fact or proposal is no longer visible to you",
        BrainFailure::Forbidden => "Your account may not do that on this instance",
        BrainFailure::Tombstoned => "That fact was erased and cannot be recorded again",
        BrainFailure::Conflict => "That proposal changed meanwhile",
        BrainFailure::Invalid => "The instance did not accept that request",
        BrainFailure::SignedOut => "Your sign-in has expired",
        BrainFailure::RateLimited => "The instance is busy",
        BrainFailure::Unreachable => "The instance could not be reached",
        BrainFailure::Unexpected => "The instance answered in a way this app does not understand",
    }
}

// Why: the way forward for a failure; only the ones worth retrying say so.
pub const fn next(failure: BrainFailure) -> &'static str {
    match failure {
        BrainFailure::SignedOut => "Sign in again, then retry.",
        BrainFailure::Forbidden => NEXT_DENIED,
        BrainFailure::NotFound | BrainFailure::Tombstoned => "Refresh the list.",
        BrainFailure::Conflict => "Refresh, then decide again.",
        BrainFailure::Disabled | BrainFailure::NoInstance => "Ask an administrator to turn it on.",
        BrainFailure::Invalid => "Try another way, or ask an administrator.",
        BrainFailure::Unconfirmed
        | BrainFailure::RateLimited
        | BrainFailure::Unreachable
        | BrainFailure::Unexpected => "Try again in a moment.",
    }
}

pub const fn decision(decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => ACCEPT,
        Decision::Reject => REJECT,
    }
}

pub const fn deciding(decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => ACCEPTING,
        Decision::Reject => REJECTING,
    }
}

pub const fn decided(decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => "Proposal accepted; the Brain remembers it now.",
        Decision::Reject => "Proposal rejected; nothing was remembered.",
    }
}

#[must_use]
pub fn pending(n: usize) -> String {
    if n == 1 {
        "1 proposal waiting".to_owned()
    } else {
        format!("{n} proposals waiting")
    }
}

#[must_use]
pub fn from(source: &str, ago: &str) -> String {
    format!("From {source}, {ago}")
}

#[must_use]
pub fn saved(when: &str) -> String {
    format!("Showing the facts as saved {when}")
}

#[must_use]
pub fn fact_line(kind: &str, subject: &str) -> String {
    format!("{kind}, {subject}")
}

#[must_use]
pub fn named(what: &str, name: &str) -> String {
    format!("{what}: {name}")
}
