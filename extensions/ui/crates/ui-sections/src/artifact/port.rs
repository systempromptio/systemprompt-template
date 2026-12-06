//! The one port a host serves for Artifacts: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::body::{ArtifactBody, Value};
use super::edit::EditNote;
use super::kept::{Consent, KeptItem, KeptRef, LiveAction, LiveRefusal, LiveSource, Stamp};
use super::problem::ArtifactProblem;
use super::state::ArtifactState;
use crate::row::RowRef;

#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactRequest {
    // Why: read the bodies of the conversation named.
    Read(RowRef),
    OpenInPane(RowRef),
    Copy {
        id: RowRef,
        text: String,
    },
    Submit {
        id: RowRef,
        version: u32,
        values: Vec<(String, Value)>,
    },
    // Why: bring the artifact's transcript row into view.
    Reveal(RowRef),
    // Why: write a person's edit as a new version over base_version.
    Write {
        id: RowRef,
        base_version: u32,
        title: Option<String>,
        body: ArtifactBody,
    },
    // Why: tell the agent what the person's landed edits did.
    Tell {
        id: RowRef,
        title: String,
        version: u32,
        notes: Vec<EditNote>,
    },
    // Why: list what this chat kept as Drive documents.
    ReadKept(RowRef),
    Keep {
        id: RowRef,
        title: String,
        version: u32,
        body: ArtifactBody,
    },
    Pin {
        id: RowRef,
        pinned: bool,
    },
    OpenInDrive {
        id: RowRef,
        document: String,
    },
    Declare {
        id: RowRef,
        document: String,
    },
    Consent {
        id: RowRef,
        document: String,
        server: String,
        allow: bool,
    },
    // Why: approve and run the binding once, in one step.
    Refresh {
        id: RowRef,
        document: String,
    },
    // Why: ask in a dock row outside the block before a tool action runs.
    AskAction {
        id: RowRef,
        title: String,
        action: LiveAction,
    },
    RunAction {
        id: RowRef,
        document: String,
        action: String,
    },
    // Why: a prompt action goes to the chat as the person's message.
    Prompt {
        id: RowRef,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactAsked {
    Read,
    Open,
    Copy,
    Submit(RowRef),
    Write(RowRef),
    Tell(RowRef),
    ReadKept,
    Keep(RowRef),
    Live(RowRef),
}

#[derive(Debug, Clone)]
pub enum ArtifactAnswer {
    Held {
        conversation: RowRef,
        items: Vec<(RowRef, String, u32, ArtifactBody)>,
    },
    Changed {
        id: RowRef,
        title: String,
        version: u32,
        body: ArtifactBody,
    },
    Removed(RowRef),
    Copied(RowRef),
    Sent(RowRef),
    Written {
        id: RowRef,
        version: u32,
    },
    WriteRefused {
        id: RowRef,
        problem: ArtifactProblem,
        current_version: Option<u32>,
    },
    Told(RowRef),
    KeptListed {
        conversation: RowRef,
        items: Vec<KeptItem>,
    },
    Kept {
        id: RowRef,
        kept: KeptRef,
    },
    LiveRead {
        id: RowRef,
        source: Option<LiveSource>,
        consent: Consent,
        actions: Vec<LiveAction>,
    },
    Declared(RowRef),
    // Why: what the dock row showed differs from the action; nothing
    // ran and the row asks again.
    ActionChanged(RowRef),
    Consented {
        id: RowRef,
        granted: bool,
    },
    Refreshed {
        id: RowRef,
        body: ArtifactBody,
        stamp: Stamp,
        missing: Vec<String>,
    },
    Aged(RowRef),
    ActionRan {
        id: RowRef,
        action: String,
    },
    LiveRefused {
        id: RowRef,
        refusal: LiveRefusal,
    },
    Refused {
        asked: ArtifactAsked,
        problem: ArtifactProblem,
    },
}

pub trait ArtifactPort {
    fn artifacts(&mut self) -> &mut ArtifactState;
    fn request(&mut self, request: ArtifactRequest);
}
