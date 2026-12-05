//! How an inline artifact reaches its host: where an intent goes (through the
//! transcript's dispatch, or straight to a section handler) and where the
//! text of a filter or a form field is edited.

use std::collections::BTreeMap;

use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::artifact::ArtifactIntent;

use crate::transcript::{Dispatch, TranscriptIntent, TranscriptState};

pub type ArtifactEdits = BTreeMap<String, TextEdit>;

#[derive(Debug)]
pub enum Route<S> {
    Transcript(Dispatch<S>),
    Direct(fn(&mut S, ArtifactIntent)),
}

impl<S> Clone for Route<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Route<S> {}

impl<S> Route<S> {
    pub fn go(self, state: &mut S, intent: ArtifactIntent) {
        match self {
            Self::Transcript(send) => send(state, TranscriptIntent::Artifact(intent)),
            Self::Direct(send) => send(state, intent),
        }
    }
}

#[derive(Debug)]
pub enum Lens<S> {
    Transcript(fn(&mut S) -> &mut TranscriptState),
    Direct(fn(&mut S) -> &mut ArtifactEdits),
}

impl<S> Clone for Lens<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Lens<S> {}

#[derive(Debug)]
pub struct InlineHost<S> {
    pub send: Route<S>,
    pub edits: Lens<S>,
}

impl<S> Clone for InlineHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for InlineHost<S> {}

impl<S> InlineHost<S> {
    pub fn go(self, state: &mut S, intent: ArtifactIntent) {
        self.send.go(state, intent);
    }

    pub fn edit<'a>(self, state: &'a mut S, key: &str) -> &'a mut TextEdit {
        let edits = match self.edits {
            Lens::Transcript(write) => &mut write(state).artifact_edits,
            Lens::Direct(write) => write(state),
        };
        edits.entry(key.to_owned()).or_default()
    }

    pub fn text(self, state: &mut S, key: &str) -> String {
        self.edit(state, key).text.clone()
    }
}
