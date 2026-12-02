//! The working pane's artifact intents on a key, in a table gate U6 reads:
//! a form submitted, the focused field cleared (an edit made by key) and a
//! table copied. Each row is made from the pane as it stands, so a key the
//! shown artifact cannot take does nothing and passes on.

use systemprompt_ui_components::form::FormDraft;
use systemprompt_ui_components::theme::rune::{Chord, KeyEvent, Tx};

use super::model::{
    ArtifactBody, ArtifactKind, ArtifactView, Cell, FieldKind, FormSubmission, FormValue,
};
use super::{ArtifactHost, ArtifactIntent, body, body_key};

/// The keys of the table, which the pane's frame names in its tooltips.
pub const SUBMIT_CHORD: &str = "Mod+Enter";
pub const CLEAR_FIELD_CHORD: &str = "Mod+Shift+Backspace";
pub const COPY_TABLE_CHORD: &str = "Mod+Shift+C";

/// The pane a row reads: the artifact shown, its form draft and the field
/// that has focus, if any.
pub struct ArtifactPane<'a> {
    pub view: &'a ArtifactView,
    pub draft: &'a mut FormDraft,
    pub focused_field: Option<String>,
}

/// Makes a row's intent from the pane, or nothing when it does not apply.
pub type MakeArtifact = fn(&mut ArtifactPane<'_>) -> Option<ArtifactIntent>;

/// One row of the table: the chord and what it makes.
pub struct ArtifactBinding {
    pub keys: &'static str,
    pub make: MakeArtifact,
}

const fn chord(make: MakeArtifact, keys: &'static str) -> ArtifactBinding {
    ArtifactBinding { keys, make }
}

impl ArtifactIntent {
    // Why: Submit by key checks the fields as the button does and sends the
    // typed values, or leaves each field's error in the draft.
    #[must_use]
    pub fn submit(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        let ArtifactBody::Form { fields, .. } = &pane.view.body else {
            return None;
        };
        if pane.draft.submitting() {
            return None;
        }
        let fields: Vec<_> = fields.iter().map(body::field).collect();
        let values = pane.draft.validate(&fields, &body::form_words())?;
        Some(Self::Submit(FormSubmission {
            artifact_id: pane.view.id.clone(),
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

    // Why: an edit by key empties the typed field that has focus; a choice
    // or a flag is changed by its own control's keys.
    #[must_use]
    pub fn edit_field(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        let ArtifactBody::Form { fields, .. } = &pane.view.body else {
            return None;
        };
        let key = pane.focused_field.clone()?;
        let typed = fields.iter().any(|f| {
            f.key == key
                && matches!(
                    f.kind,
                    FieldKind::Text | FieldKind::Multiline | FieldKind::Number
                )
        });
        if !typed || pane.draft.submitting() {
            return None;
        }
        pane.draft.set_text(&key, "");
        Some(Self::EditField {
            key,
            value: Cell::Empty,
        })
    }

    #[must_use]
    pub fn copy_table(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        matches!(pane.view.body, ArtifactBody::Table { .. }).then_some(Self::CopyTable)
    }
}

#[must_use]
pub fn artifact_bindings() -> Vec<ArtifactBinding> {
    vec![
        chord(ArtifactIntent::submit, SUBMIT_CHORD),
        chord(ArtifactIntent::edit_field, CLEAR_FIELD_CHORD),
        chord(ArtifactIntent::copy_table, COPY_TABLE_CHORD),
    ]
}

// Why: the form field that holds focus, by the key the form gives each
// field (`{form}-{field}`).
fn focused_field(view: &ArtifactView, tx: &Tx) -> Option<String> {
    let ArtifactBody::Form { fields, .. } = &view.body else {
        return None;
    };
    let form = body_key(ArtifactKind::Form);
    fields
        .iter()
        .find(|f| tx.focus_within(&format!("{form}-{}", f.key)))
        .map(|f| f.key.clone())
}

// Why: the pane's on_key: the first row whose chord the key matches and
// which applies to the shown artifact goes to the host.
pub(super) fn on_key<S>(
    state: &mut S,
    ev: &KeyEvent,
    tx: &Tx,
    view: &ArtifactView,
    host: ArtifactHost<S>,
) -> bool {
    let focused = focused_field(view, tx);
    let draft = (host.draft)(state);
    let mut pane = ArtifactPane {
        view,
        draft,
        focused_field: focused,
    };
    let intent = artifact_bindings()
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
