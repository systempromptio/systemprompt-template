//! The intents that move through documents and past conversations, settle
//! a comment, and sync the session again.

use std::sync::Arc;

use systemprompt_identifiers::AgentName;
use systemprompt_mobile::MobileError;
use systemprompt_ui_sections::conversation::SessionChange;

use super::Inner;
use super::act::{id, surface};
use crate::state::Intent;

pub(super) async fn run(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::SyncNow => surface(inner, |s| s.session.as_ref())?.sync().await,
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
            super::knowledge::run(inner, intent).await;
            Ok(())
        },
        _ => Ok(()),
    }
}
