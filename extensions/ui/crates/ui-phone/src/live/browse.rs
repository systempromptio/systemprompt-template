//! The intents that move through documents and past conversations, settle
//! a comment, and sync the session again.

use std::sync::Arc;

use systemprompt_identifiers::{AgentName, DocumentCommentId, DocumentFolderId};
use systemprompt_mobile::MobileError;
use systemprompt_ui_sections::conversation::SessionChange;

use super::Inner;
use super::act::{id, surface};
use crate::state::Intent;

pub(super) async fn run(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::SyncNow => surface(inner, |s| s.session.as_ref())?.sync().await,
        Intent::OpenFolder(folder) => {
            let folder = folder
                .map(|folder| id(DocumentFolderId::try_new(folder)))
                .transpose()?;
            surface(inner, |s| s.document_list.as_ref())?
                .open_folder(folder)
                .await
        },
        Intent::MoreDocuments => {
            surface(inner, |s| s.document_list.as_ref())?
                .next_page()
                .await
        },
        Intent::ResolveComment(comment) => {
            let comment = id(DocumentCommentId::try_new(comment))?;
            surface(inner, |s| s.document.as_ref())?
                .resolve_comment(comment)
                .await
        },
        Intent::ReopenComment(comment) => {
            let comment = id(DocumentCommentId::try_new(comment))?;
            surface(inner, |s| s.document.as_ref())?
                .reopen_comment(comment)
                .await
        },
        Intent::FilterHistory(agent) => {
            let agent = agent
                .map(|agent| id(AgentName::try_new(agent)))
                .transpose()?;
            surface(inner, |s| s.history.as_ref())?
                .filter_by_agent(agent)
                .await
        },
        Intent::MoreHistory => surface(inner, |s| s.history.as_ref())?.next_page().await,
        Intent::ArchivedHistory(archived) => {
            surface(inner, |s| s.history.as_ref())?
                .show_archived(archived)
                .await
        },
        Intent::ChangeChat { id, change } => {
            let history = surface(inner, |s| s.history.as_ref())?;
            match change {
                SessionChange::Rename(title) => history.rename(id, title).await,
                SessionChange::Archive => history.archive(id).await,
                SessionChange::Restore => history.restore(id).await,
                SessionChange::Delete => history.delete(id).await,
            }
        },
        Intent::Knowledge(intent) => {
            super::knowledge::run(inner, &intent);
            Ok(())
        },
        _ => Ok(()),
    }
}
