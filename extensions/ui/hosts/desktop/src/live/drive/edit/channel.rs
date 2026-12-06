//! The one live channel open per document: opened when the session asks,
//! its events posted back as `EditEvent::Live`, and stopped when it closes.

use std::sync::PoisonError;

use systemprompt_identifiers::DocumentId;

use super::super::super::Event;
use super::super::super::runner::ServiceLink;
use super::EditEvent;

// Why: the one live channel open per document, stopped when the session
// closes it; dropping the channel stops its reader.
pub(super) fn open(link: &'static ServiceLink, id: DocumentId) {
    close(link, &id);
    let task_id = id.clone();
    let task = link.owned_task("drive edit channel", async move {
        let channel = super::run::client(link).map(|c| c.collab_live(&task_id));
        if let Some(Ok(mut channel)) = channel {
            while let Some(event) = channel.next().await {
                link.post(Event::DriveEdit(EditEvent::Live {
                    id: task_id.clone(),
                    event: Some(event),
                }));
            }
        }
        link.post(Event::DriveEdit(EditEvent::Live {
            id: task_id,
            event: None,
        }));
    });
    let mut open = link
        .services
        .held
        .channels
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    open.push((id, task));
}

pub(super) fn close(link: &ServiceLink, id: &DocumentId) {
    let mut open = link
        .services
        .held
        .channels
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    open.retain(|(at, task)| {
        if at == id {
            task.abort();
        }
        at != id
    });
}
