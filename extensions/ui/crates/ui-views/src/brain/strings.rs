//! Every word the Brain page shows, so the view bodies hold none.

use systemprompt_screens::brain::{BrainFailure, Decision};

pub const BRAIN: &str = "Brain";
pub const FACTS: &str = "Facts";
pub const LOADING: &str = "Loading the Brain";
pub const SEARCH: &str = "Search facts";
pub const SEARCH_HINT: &str = "Search";
pub const FILTERS: &str = "Filters";
pub const LOAD_MORE: &str = "Load more facts";
pub const MORE_TO_LOAD: &str = "More facts to load";
pub const PINNED: &str = "Pinned, ";
pub const RETRY: &str = "Try again";
pub const NEXT_LOAD: &str = "Check the connection, then try again.";

pub const EMPTY: &str = "No facts yet; accepted memory proposals land here.";
pub const NO_MATCHES: &str = "No matching facts.";
pub const UNAVAILABLE: &str = "Brain unavailable";
pub const OFFLINE_TITLE: &str = "Offline";
pub const OFFLINE: &str = "Facts show when the connection returns";
pub const DENIED_TITLE: &str = "Brain blocked by policy";
pub const DENIED: &str = "Your account may not read the Brain on this instance";
pub const NEXT_DENIED: &str = "Ask an administrator for access.";
pub const ASK_ACCESS: &str = "Ask for access";

#[must_use]
pub fn invalid_search(cause: &str) -> String {
    format!("That search is not a filter the Brain takes: {cause}")
}

pub const WITHHELD_TITLE: &str = "Brain withheld here";
pub const WITHHELD: &str = "This instance does not admit the Brain for this app.";
pub const NEXT_WITHHELD: &str =
    "Ask an administrator to admit the Brain extension for this app on the instance.";
pub const DETACHED_TITLE: &str = "No instance connected";
pub const DETACHED: &str = "The Brain shows once this app is connected to an instance.";
pub const NEXT_DETACHED: &str = "Sign in to an instance in Settings, Account.";
pub const DISABLED_TITLE: &str = "Brain turned off";
pub const DISABLED: &str = "This instance answers that its Brain is turned off, so there are no facts or proposals to show.";
pub const NEXT_DISABLED: &str = "Ask an administrator to set brain.enabled to true in the instance's profile and restart the instance.";

pub const FACT: &str = "Fact";
pub const FACT_LOADING: &str = "Loading the fact";
pub const CLOSE_FACT: &str = "Close the fact";
pub const SOURCE: &str = "Source";
pub const RECORDED: &str = "Recorded";
pub const FIELDS: &str = "Fields";
pub const TIMELINE: &str = "Timeline";
pub const NO_TIMELINE: &str = "No revisions recorded.";

pub const PROPOSALS: &str = "Memory proposals";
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

// Why: a fact row's meta line: its kind, where it came from in words, and
// when; its subject key and ids stay in the fact's detail.
#[must_use]
pub fn fact_meta(kind: &str, source: &str, when: &str) -> String {
    format!("{kind}, {source}, {when}")
}

pub const ENTERED: &str = "Entered by hand";
pub const FROM_SESSION: &str = "From a session";
pub const FROM_DOCUMENT: &str = "From a document";
pub const FROM_COMMENT: &str = "From a comment";
pub const FROM_RUN: &str = "From an agent run";
pub const ACROSS_SESSIONS: &str = "Seen across sessions";

/// Where a fact came from, in the words its row shows.
#[must_use]
pub fn origin(origin: &super::model::FactOrigin) -> String {
    use super::model::FactOrigin;
    match origin {
        FactOrigin::Entered => ENTERED.to_owned(),
        FactOrigin::Session => FROM_SESSION.to_owned(),
        FactOrigin::Document => FROM_DOCUMENT.to_owned(),
        FactOrigin::Comment => FROM_COMMENT.to_owned(),
        FactOrigin::Run => FROM_RUN.to_owned(),
        FactOrigin::Aggregate => ACROSS_SESSIONS.to_owned(),
        FactOrigin::External(system) => format!("From {system}"),
    }
}

#[must_use]
pub fn named(what: &str, name: &str) -> String {
    format!("{what}: {name}")
}
