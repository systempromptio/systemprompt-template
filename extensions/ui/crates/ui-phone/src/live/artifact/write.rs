//! A person's edit of a kept artifact written as the document's new page:
//! a raw HTML write over the revision it was read at, through the fork's
//! broker. Another write landed first is Stale, and the section puts the
//! body back.

use std::sync::Arc;

use systemprompt_mobile_app::artifacts::PutFault;
use systemprompt_ui_sections::artifact::{ArtifactAnswer, ArtifactProblem};
use systemprompt_ui_sections::row::RowRef;

use super::super::Inner;
use super::{answer, broker, heard_written};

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

pub(super) async fn write(
    inner: &Arc<Inner>,
    (id, document): (RowRef, String),
    base: String,
    html: String,
    context: Option<String>,
) {
    let Ok(broker) = broker(inner) else {
        return refused(inner, id, ArtifactProblem::Withheld);
    };
    match broker
        .put_html(&document, &base, html, context.as_deref())
        .await
    {
        Ok(revision) => heard_written(inner, id, document, revision),
        Err(PutFault::Stale) => refused(inner, id, ArtifactProblem::Stale),
        Err(PutFault::NotSignedIn) => refused(inner, id, ArtifactProblem::Withheld),
        Err(PutFault::Other) => refused(inner, id, ArtifactProblem::Unwritable),
    }
}
