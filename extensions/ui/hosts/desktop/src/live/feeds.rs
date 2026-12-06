//! The feeds the window follows for its whole life:
//!
//! each watched value posted as it changes, and each broadcast drained in
//! batches at most once a frame, so a streaming reply costs one update per
//! frame, not one per token.

use std::time::Duration;

use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::sync::broadcast::{self};
use tokio::sync::watch;

use super::destinations::{brain, drive, notifications};
use super::members::messages::MessagesEvent;
use super::members::{MemberEvent, messages_feed};
use super::runner::ServiceLink;
use super::scheduled::desks;
use super::{Event, LiveApp};
use systemprompt_ui_views::components::theme::rune::Tx;

const FRAME: Duration = Duration::from_millis(16);

impl ServiceLink {
    // Why: the five feeds the window follows for its whole life.
    pub fn follow(&'static self) {
        let s = &self.services;
        self.watched(s.accounts.subscribe(), Event::Accounts);
        self.follow_person();
        self.watched(s.sync.subscribe(), Event::Sync);
        let mut enabled = s.enablement.subscribe();
        self.follow_task("enabled feed", async move {
            loop {
                let listed: Option<Vec<String>> = {
                    let current = enabled.borrow_and_update();
                    current
                        .as_ref()
                        .map(|set| set.iter().map(|id| id.as_str().to_owned()).collect())
                };
                self.post(Event::Enabled(listed));
                if enabled.changed().await.is_err() {
                    break;
                }
            }
        });
        self.watched(s.notifications.subscribe(), |held| {
            Event::Notifications(notifications::NoticeEvent::Inbox(held))
        });
        self.watched(s.brain.subscribe(), |held| {
            Event::Brain(brain::BrainEvent::Feed(held))
        });
        self.watched(s.drive.sync().subscribe(), |held| {
            Event::Drive(drive::DriveEvent::Sync(held))
        });
        self.batched(s.store.subscribe(), Event::Changes);
        self.batched(s.engine.subscribe(), Event::Engine);
        self.batched(s.routines.desk().subscribe(), |heard| {
            Event::Desks(desks::DesksEvent::Heard(heard))
        });
        self.follow_task(
            "messages feed",
            messages_feed::follow(s.members.clone(), move |frame| {
                self.post(Event::Members(MemberEvent::Messages(
                    MessagesEvent::Stream(frame),
                )));
            }),
        );
        self.handle.update(move |app: &mut LiveApp, _: &mut Tx| {
            app.desks.cards.seed(self.services.routines.desk());
        });
    }

    fn watched<T: Clone + Send + Sync + 'static>(
        &'static self,
        mut feed: watch::Receiver<T>,
        wrap: fn(T) -> Event,
    ) {
        self.follow_task("watched feed", async move {
            loop {
                self.post(wrap(feed.borrow_and_update().clone()));
                if feed.changed().await.is_err() {
                    break;
                }
            }
        });
    }

    fn batched<T: Clone + Send + 'static>(
        &'static self,
        mut feed: broadcast::Receiver<T>,
        wrap: fn(Vec<T>) -> Event,
    ) {
        self.follow_task("batched feed", async move {
            loop {
                let first = match feed.recv().await {
                    Ok(item) => item,
                    Err(RecvError::Lagged(_)) => {
                        self.post(Event::Lagged);
                        continue;
                    },
                    Err(RecvError::Closed) => break,
                };
                let mut batch = vec![first];
                loop {
                    match feed.try_recv() {
                        Ok(item) => batch.push(item),
                        Err(TryRecvError::Lagged(_)) => self.post(Event::Lagged),
                        Err(TryRecvError::Empty | TryRecvError::Closed) => break,
                    }
                }
                self.post(wrap(batch));
                tokio::time::sleep(FRAME).await;
            }
        });
    }
}
