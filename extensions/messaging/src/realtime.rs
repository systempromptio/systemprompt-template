//! One process-wide fan-out of committed messaging writes.
//!
//! Every write commits with a `pg_notify` on [`EVENTS_CHANNEL`] carrying the
//! conversation id. [`MessagingNotifier::spawn`] subscribes to that channel on
//! the node's `NotificationHub` and relays each id to in-process subscribers,
//! so a write on any replica wakes the open event streams of every replica. A
//! notification can be lost (a reconnect, a pooler dropping `LISTEN`); a
//! stream therefore also sends a `resync` frame when the link comes back, and
//! the client re-reads its conversations, so the notification only makes
//! delivery prompt, never correct.

use systemprompt::database::{HubEvent, HubSubscription, NotificationHub};
use systemprompt::traits::BackgroundTasks;
use tokio::sync::broadcast;

use crate::ids::ConversationId;
use crate::repository::EVENTS_CHANNEL;

const CAPACITY: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Wake {
    Conversation(ConversationId),
    Resync,
}

#[derive(Debug, Clone)]
pub(crate) struct MessagingNotifier {
    sender: broadcast::Sender<Wake>,
}

impl MessagingNotifier {
    pub(crate) fn spawn(tasks: &BackgroundTasks, hub: &NotificationHub) -> Self {
        let (sender, _) = broadcast::channel(CAPACITY);
        let notifier = Self { sender };
        let relay = notifier.clone();
        let subscription = hub.subscribe(&[EVENTS_CHANNEL]);
        tasks.spawn_cancellable("messaging_event_listener", move |cancel| async move {
            tokio::select! {
                () = cancel.cancelled() => {},
                () = relay.relay(subscription) => {},
            }
        });
        notifier
    }

    pub(crate) fn subscribe(&self) -> broadcast::Receiver<Wake> {
        self.sender.subscribe()
    }

    async fn relay(self, mut subscription: HubSubscription) {
        loop {
            let wake = match subscription.recv().await {
                HubEvent::Notification(notification) => {
                    Wake::Conversation(ConversationId::new(notification.payload.as_ref()))
                },
                HubEvent::Listening { .. } => Wake::Resync,
                HubEvent::Lost => continue,
            };
            if self.sender.send(wake).is_err() {
                tracing::trace!("no open messaging stream for this notification");
            }
        }
    }
}
