//! The working pane's artifact intents on a key, in a table gate U6 reads:
//! a form submitted and a table copied. Each row is made from the pane as it
//! stands, so a key the shown artifact cannot take does nothing and passes on.

use systemprompt_ui_components::form::FormDraft;
use systemprompt_ui_components::theme::rune::{Chord, KeyEvent, Tx};

use super::model::{ArtifactBody, ArtifactView, FormSubmission, FormValue};
use super::{ArtifactHost, ArtifactIntent, body};

/// The keys of the table, which the pane's frame names in its tooltips.
pub const SUBMIT_CHORD: &str = "Mod+Enter";
pub const COPY_TABLE_CHORD: &str = "Mod+Shift+C";

/// The pane a row reads: the artifact shown and its form draft.
pub(crate) struct ArtifactPane<'a> {
    pub(crate) view: &'a ArtifactView,
    pub(crate) draft: &'a mut FormDraft,
}

/// Makes a row's intent from the pane, or nothing when it does not apply.
pub(crate) type MakeArtifact = fn(&mut ArtifactPane<'_>) -> Option<ArtifactIntent>;

/// One row of the table: the chord and what it makes.
pub(crate) struct ArtifactBinding {
    pub(crate) keys: &'static str,
    pub(crate) make: MakeArtifact,
}

const fn chord(make: MakeArtifact, keys: &'static str) -> ArtifactBinding {
    ArtifactBinding { keys, make }
}

impl ArtifactIntent {
    // Why: Submit by key checks the fields as the button does and sends the
    // typed values, or leaves each field's error in the draft.
    #[must_use]
    pub(crate) fn submit(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        let ArtifactBody::Form { fields, .. } = &pane.view.body else {
            return None;
        };
        if pane.draft.submitting() {
            return None;
        }
        let fields: Vec<_> = fields.iter().map(body::field).collect();
        let values = pane.draft.validate(&fields, &body::form_words())?;
        Some(Self::Submit(FormSubmission {
            artifact_id: pane.view.id.clone().into(),
            version: pane.view.version,
            values: values
                .into_iter()
                .map(|(key, value)| FormValue {
                    key,
                    value: body::cell(value),
                })
                .collect(),
        }))
    }

    #[must_use]
    pub(crate) fn copy_table(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        matches!(pane.view.body, ArtifactBody::Table { .. }).then_some(Self::CopyTable)
    }
}

#[must_use]
pub(crate) fn artifact_keys() -> Vec<ArtifactBinding> {
    vec![
        chord(ArtifactIntent::submit, SUBMIT_CHORD),
        chord(ArtifactIntent::copy_table, COPY_TABLE_CHORD),
    ]
}


// Why: the pane's on_key: the first row whose chord the key matches and
// which applies to the shown artifact goes to the host.
pub(super) fn on_key<S>(
    state: &mut S,
    ev: &KeyEvent,
    _: &Tx,
    view: &ArtifactView,
    host: ArtifactHost<S>,
) -> bool {
    let draft = (host.draft)(state);
    let mut pane = ArtifactPane { view, draft };
    let intent = artifact_keys()
        .iter()
        .filter(|b| Chord::parse(b.keys).is_ok_and(|c| c.matches(ev)))
        .find_map(|b| (b.make)(&mut pane));
    intent.is_some_and(|intent| {
        (host.send)(state, intent);
        true
    })
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
