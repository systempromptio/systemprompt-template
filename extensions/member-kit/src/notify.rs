//! [`OptionalNotifier`]: the notifications sink when the composition has an available one, else a notifier that records nothing.

use chrono::Utc;
use sqlx::PgConnection;
use systemprompt::identifiers::UserId;
use systemprompt::models::notifications::{NotificationEvent, NotificationKind};
use systemprompt_extension::DynNotificationSink;
use systemprompt_extension::notifications::NotificationSinkError;

#[derive(Clone, Default)]
pub struct OptionalNotifier {
    sink: Option<DynNotificationSink>,
}

impl std::fmt::Debug for OptionalNotifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OptionalNotifier")
            .field("sink", &self.sink.is_some())
            .finish()
    }
}

impl OptionalNotifier {
    #[must_use]
    pub fn new(sink: Option<DynNotificationSink>) -> Self {
        Self {
            sink: sink.filter(|s| s.is_available()),
        }
    }

    #[must_use]
    pub fn event(
        &self,
        kind: &'static str,
        actor: UserId,
        member: &str,
    ) -> Option<NotificationEvent> {
        self.sink.as_ref()?;
        match NotificationKind::new(kind) {
            Ok(kind) => Some(NotificationEvent::new(kind, actor, Utc::now())),
            Err(error) => {
                tracing::error!(error = %error, "{member} notification kind rejected");
                None
            },
        }
    }

    pub async fn emit(
        &self,
        conn: &mut PgConnection,
        event: &NotificationEvent,
    ) -> Result<(), NotificationSinkError> {
        match self.sink.as_ref() {
            Some(sink) => sink.emit(conn, event).await,
            None => Ok(()),
        }
    }
}
