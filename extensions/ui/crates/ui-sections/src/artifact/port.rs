//! The one port a host serves for Artifacts: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::body::{Body, Value};
use super::edit::EditNote;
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
        body: Body,
    },
    // Why: tell the agent what the person's landed edits did.
    Tell {
        id: RowRef,
        title: String,
        version: u32,
        notes: Vec<EditNote>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    Read,
    Open,
    Copy,
    Submit(RowRef),
    Write(RowRef),
    Tell(RowRef),
}

#[derive(Debug, Clone)]
pub enum ArtifactAnswer {
    Held {
        conversation: RowRef,
        items: Vec<(RowRef, String, u32, Body)>,
    },
    Changed {
        id: RowRef,
        title: String,
        version: u32,
        body: Body,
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
    Refused {
        asked: Asked,
        problem: ArtifactProblem,
    },
}

pub trait ArtifactPort {
    fn artifacts(&mut self) -> &mut ArtifactState;
    fn request(&mut self, request: ArtifactRequest);
}
