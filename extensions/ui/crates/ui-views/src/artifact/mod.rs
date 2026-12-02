//! The working pane: the artifact the agent made or last updated, drawn
//! natively by kind (a document as Markdown, a table, a list, a chart, a form)
//! under a header with its title, kind and version.
//!
//! The chat refines it; the pane changes nothing itself. A form's draft lives
//! in the host's state, and what the person does here reaches the host as an
//! [`ArtifactIntent`].

mod bindings;
mod body;
mod keys;
mod model;
mod strings;
mod view;

pub use keys::{
    ArtifactBinding, ArtifactPane, CLEAR_FIELD_CHORD, COPY_TABLE_CHORD, MakeArtifact, SUBMIT_CHORD,
    artifact_keys,
};
pub use bindings::artifact_bindings;
pub use model::{
    ArtifactBody, ArtifactKind, ArtifactView, Cell, ChartKind, FieldKind, FormField,
    FormSubmission, FormValue, ListItem, Point, Series, TableColumn,
};
pub use systemprompt_ui_components::form::FormDraft;
pub use view::{ARTIFACT_KEY, COPY_KEY, SUBMIT_KEY, VERSION_KEY, artifact, body_key};

/// What the person did in the working pane, for the host to carry out.
#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactIntent {
    Submit(FormSubmission),
    CopyTable,
}

/// Hands an intent to the host.
pub type Dispatch<S> = fn(&mut S, ArtifactIntent);

/// How the pane reaches the host: the form draft in its state, and where
/// intents go.
#[derive(Debug)]
pub struct ArtifactHost<S> {
    pub draft: for<'a> fn(&'a mut S) -> &'a mut FormDraft,
    pub send: Dispatch<S>,
}

impl<S> Clone for ArtifactHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ArtifactHost<S> {}
