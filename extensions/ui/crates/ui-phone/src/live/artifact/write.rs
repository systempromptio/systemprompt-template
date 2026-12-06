//! A person's edit of a kept artifact written as the document's new page:
//! a raw HTML write over the revision it was read at, through the fork's
//! broker. Another write landed first is Stale: the section puts the body
//! back, and when the refusal names the head the conversation's kept list is
//! read again so the next edit is over it. A write core takes for an app's
//! (`agent_forbidden`: the phone's session is its bridge session, not the
//! person's) or an ended sign-in is Withheld, with the reason in words.

use std::sync::Arc;

use systemprompt_identifiers::ContextId;
use systemprompt_mobile_app::artifacts::{LiveFault, PutFault, routes};
use systemprompt_ui_sections::artifact::{ArtifactAnswer, ArtifactProblem};
use systemprompt_ui_sections::row::RowRef;

use super::super::Inner;
use super::{answer, broker, heard_written, list, said};
use crate::state::artifact::ArtifactPhoneSay;

const AGENT_FORBIDDEN: &str = "agent_forbidden";

fn refused(inner: &Inner, id: RowRef, problem: ArtifactProblem) {
    answer(
        inner,
        ArtifactAnswer::WriteRefused {
            id,
            problem,
            current_version: None,
        },
    );
}

// Why: what a refused write tells the section, and the words the phone adds.
#[must_use]
pub(crate) fn put_refusal(fault: &PutFault) -> (ArtifactProblem, Option<ArtifactPhoneSay>) {
    match fault {
        PutFault::Stale(_) => (ArtifactProblem::Stale, None),
        PutFault::NotSignedIn => (
            ArtifactProblem::Withheld,
            Some(ArtifactPhoneSay::SignInAgain),
        ),
        PutFault::Refused(LiveFault::Code(code)) if code == AGENT_FORBIDDEN => (
            ArtifactProblem::Withheld,
            Some(ArtifactPhoneSay::EditOnComputer),
        ),
        PutFault::Refused(LiveFault::Code(code)) if code == routes::REAUTH => (
            ArtifactProblem::Withheld,
            Some(ArtifactPhoneSay::SignInAgain),
        ),
        PutFault::Refused(_) => (ArtifactProblem::Unwritable, None),
    }
}

pub(super) async fn write(
    inner: &Arc<Inner>,
    (id, document): (RowRef, String),
    base: String,
    html: String,
    context: Option<String>,
) {
    let Ok(broker) = broker(inner) else {
        refused(inner, id, ArtifactProblem::Withheld);
        return said(inner, ArtifactPhoneSay::SignInAgain);
    };
    let fault = match broker
        .put_html(&document, &base, html, context.as_deref())
        .await
    {
        Ok(revision) => return heard_written(inner, id, document, revision),
        Err(fault) => fault,
    };
    let (problem, words) = put_refusal(&fault);
    refused(inner, id, problem);
    if let Some(words) = words {
        said(inner, words);
    }
    if let PutFault::Stale(Some(_head)) = fault
        && let Some(context) = context
        && let Ok(context) = ContextId::try_new(context)
    {
        list::listed(inner, context).await;
    }
}

#[cfg(test)]
mod tests {
    use systemprompt_mobile_app::artifacts::{LiveFault, PutFault};
    use systemprompt_ui_sections::artifact::ArtifactProblem;

    use super::put_refusal;
    use crate::state::artifact::ArtifactPhoneSay;

    #[test]
    fn a_refused_write_is_put_back_with_the_reason_in_words() {
        let code = |c: &str| PutFault::Refused(LiveFault::Code(c.to_owned()));
        assert_eq!(
            put_refusal(&PutFault::Stale(Some("r9".to_owned()))),
            (ArtifactProblem::Stale, None)
        );
        assert_eq!(
            put_refusal(&code("agent_forbidden")),
            (
                ArtifactProblem::Withheld,
                Some(ArtifactPhoneSay::EditOnComputer)
            )
        );
        assert_eq!(
            put_refusal(&code("reauth")),
            (
                ArtifactProblem::Withheld,
                Some(ArtifactPhoneSay::SignInAgain)
            )
        );
        assert_eq!(
            put_refusal(&PutFault::Refused(LiveFault::Offline)),
            (ArtifactProblem::Unwritable, None)
        );
    }
}
