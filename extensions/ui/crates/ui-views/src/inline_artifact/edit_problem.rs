//! An edit the store refused, said under the head with Dismiss: a stale
//! write names the version the artifact is at now, the edit having been put
//! back.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::artifact::{Artifact, ArtifactIntent, ArtifactProblem, ArtifactSay};

use super::host::InlineHost;
use super::keys::part_key;

#[must_use]
pub(super) fn said(locale: Locale, problem: ArtifactProblem, stale_at: Option<u32>) -> String {
    match (problem, stale_at) {
        (ArtifactProblem::Stale, Some(n)) => {
            ArtifactSay::StaleEdit.say(locale, &[("n", &n.to_string())])
        },
        (ArtifactProblem::Unwritable, _) => ArtifactSay::Unwritable.text(locale).to_owned(),
        (ArtifactProblem::Invalid, _) => ArtifactSay::Invalid.text(locale).to_owned(),
        (ArtifactProblem::Untold, _) => ArtifactSay::Untold.text(locale).to_owned(),
        (other, _) => other.say().text(locale).to_owned(),
    }
}

pub(super) fn notice<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> Option<El> {
    let problem = art.look.edit.refused?;
    let id = art.id.clone();
    Some(
        InlineNotice::new(
            part_key(base, "edit-problem"),
            said(locale, problem, art.look.edit.stale_at),
        )
        .size_class(size)
        .action_keyed(
            part_key(base, "dismiss"),
            ArtifactSay::Dismiss.text(locale),
            move |state: &mut S| host.go(state, ArtifactIntent::DismissEditProblem(id.clone())),
        )
        .build(t),
    )
}
