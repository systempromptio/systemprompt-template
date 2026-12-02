//! The working pane's artifact intents on a key, in a table gate U6 reads:
//! a form submitted and a table copied. Each row is made from the pane as it
//! stands, so a key the shown artifact cannot take does nothing and passes on.

use systemprompt_ui_components::form::FormDraft;
use systemprompt_ui_components::theme::rune::{Chord, KeyEvent, Tx};

use super::model::{ArtifactBody, ArtifactView};
use super::{ArtifactHost, ArtifactIntent};

pub const SUBMIT_CHORD: &str = "Mod+Enter";
pub const COPY_TABLE_CHORD: &str = "Mod+Shift+C";

pub(crate) struct ArtifactPane<'a> {
    pub(crate) view: &'a ArtifactView,
    pub(crate) draft: &'a mut FormDraft,
}

pub(crate) type MakeArtifact = fn(&mut ArtifactPane<'_>) -> Option<ArtifactIntent>;

pub(crate) struct ArtifactBinding {
    pub(crate) keys: &'static str,
    pub(crate) make: MakeArtifact,
}

const fn chord(make: MakeArtifact, keys: &'static str) -> ArtifactBinding {
    ArtifactBinding { keys, make }
}

impl ArtifactIntent {
    #[must_use]
    pub(crate) fn submit(pane: &mut ArtifactPane<'_>) -> Option<Self> {
        let form = matches!(pane.view.body, ArtifactBody::Form { .. });
        (form && !pane.draft.submitting()).then_some(Self::Submit)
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
