//! Kept artifacts on the desktop: a session artifact kept as a Drive document
//! holding the artifact-wire page, listed with its conversation, pinned and
//! opened in the Drive, and a bound one refreshed and its actions run through
//! the person's live-page broker.
//!
//! [`effects`] builds the person's Drive client and [`broker::Broker`] (the
//! account's bridge session for the live-page routes and the chat's context,
//! the person's ui session for content writes) behind one [`seam::KeptSeam`],
//! so the jobs in [`keep`], [`listing`] and [`live`] run the same against a
//! fake. A refreshed result lives only here ([`KeptHost::live`]); the document
//! is written only by Keep, a person's edit of a document row, or the agent.

pub(crate) mod auto;
pub(crate) mod broker;
pub(crate) mod broker_content;
mod chat;
pub(crate) mod convert;
mod convert_back;
mod dock;
pub(crate) mod effects;
mod heard;
mod heard_live;
pub(crate) mod keep;
mod keep_refused;
pub(crate) mod listing;
pub(crate) mod live;
pub(crate) mod place;
pub(crate) mod record;
pub(crate) mod refusal;
mod requests;
mod scan;
pub(crate) mod seam;
pub(crate) mod source;
mod wire;

use std::collections::{HashMap, HashSet};

use systemprompt_artifact_wire::KeptArtifact;
use systemprompt_ui_sections::artifact::{ArtifactBody, Stamp};
use systemprompt_ui_sections::row::RowRef;

pub(crate) use dock::dock;
pub(crate) use effects::run_effect;
pub(crate) use heard::on_event;
pub(crate) use requests::{after_written, request, write_doc};

use broker::Refusal;
use keep::{KeepJob, Landed};
use listing::{Found, ListJob};
use live::{LiveJob, LiveOutcome, LiveStep};
use place::KeepPlace;
use record::{KeptBook, KeptRecord};

// Why: the row a document that names no artifact of this chat is held under.
pub(crate) const DOC_ROW: &str = "doc:";
pub(crate) const DOCK_CALL: &str = "artifact:";

#[derive(Debug, Clone)]
pub(crate) struct Fresh {
    pub body: ArtifactBody,
    pub stamp: Stamp,
}

#[derive(Debug, Default)]
pub(crate) struct KeptHost {
    pub book: KeptBook,
    pub loaded: bool,
    // Why: the chat whose listing waits on the record file's first read.
    pub pending_list: Option<String>,
    pub live: HashMap<String, Fresh>,
    pub islands: HashMap<String, KeptArtifact>,
    // Why: when each bound row's data turns stale, in epoch milliseconds.
    pub aging: Vec<(RowRef, i64)>,
    // Why: the dock call of the action each row is running.
    pub running: HashMap<RowRef, String>,
    // Why: documents refreshed on their own since their chat was listed.
    pub auto: HashSet<String>,
}

#[derive(Debug, Clone)]
pub struct KeptFx(pub(crate) KeptEffect);

#[derive(Debug, Clone)]
pub struct KeptNews(pub(crate) KeptHeard);

#[derive(Debug, Clone)]
pub(crate) enum KeptEffect {
    LoadBook,
    Save(KeptBook),
    List(ListJob),
    Keep(Box<KeepJob>),
    Live(Box<LiveJob>),
    Wake(u64),
}

#[derive(Debug, Clone)]
pub(crate) enum KeptHeard {
    Book(KeptBook),
    Listed {
        session: String,
        found: Vec<Found>,
    },
    Kept {
        row: RowRef,
        session: String,
        write_version: Option<u32>,
        result: Result<Box<Landed>, Refusal>,
    },
    Live {
        row: RowRef,
        document: String,
        outcome: LiveOutcome,
        made_context: Option<String>,
    },
    Tick,
}

#[must_use]
pub(crate) fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

#[must_use]
pub(crate) fn doc_row(document: &str) -> RowRef {
    RowRef(format!("{DOC_ROW}{document}"))
}

#[must_use]
pub(crate) fn dock_call(row: &RowRef, action: &str) -> String {
    format!("{DOCK_CALL}{}:{action}", row.0)
}
