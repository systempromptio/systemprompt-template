//! The window's toasts: one for each notice that arrives while the
//! Notifications destination is not open,
//!
//! and one for each action failure the window would otherwise only log (a send
//! to a session not on screen, a compact or delete of one, a refused sign-out
//! or an unsaved window file while Settings is closed).
//!
//! Drawn with the notifications views' toast region in the window's layer. A
//! Drive sync conflict raises one toast when it first appears while the Drive
//! is not open. Each leaves at the kit's timeout on the wall clock the reducer
//! reads, Open goes to its subject, and the close dismisses it.

use std::collections::HashSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use systemprompt_drive::sync::ConflictNotice;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::components::toast::{ToastQueue, ToastSpec};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::notifications::{
    NotificationIntent, Subject, notice_toast_in, toasts_in,
};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::destinations::{drive, notifications};
use super::{Effect, Event, LiveApp, work};
use words::HostWords;

// Why: the window's own catalogue sits under live/words; it is reached
// through this module so the toasts, the palette and the commands share it.
#[path = "words/mod.rs"]
pub mod words;

pub const SEND_FAILED: HostWords = HostWords::SendFailed;
pub const COMPACT_FAILED: HostWords = HostWords::CompactFailed;
pub const DELETE_FAILED: HostWords = HostWords::DeleteFailed;
pub const REVERT_FAILED: HostWords = HostWords::RevertFailed;
pub const RESTORE_FAILED: HostWords = HostWords::RestoreFailed;
pub const RENAME_FAILED: HostWords = HostWords::RenameFailed;
pub const SIGN_OUT_FAILED: HostWords = HostWords::SignOutFailed;
pub const PREFS_NOT_SAVED: HostWords = HostWords::PrefsNotSaved;
pub const DRIVE_CONFLICT: HostWords = HostWords::DriveConflict;

fn conflict_words(conflict: &ConflictNotice, locale: Locale) -> String {
    HostWords::ConflictWords.say(
        locale,
        &[
            ("path", conflict.path.as_str()),
            ("sibling", conflict.sibling.as_str()),
        ],
    )
}

/// Where a toast's Open goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastSubject {
    Notice { row: RowRef, session: bool },
    Session(SessionId),
    Settings(SettingsSection),
    DriveIssues,
    Update(UpdateAction),
    ScheduledRun(RowRef),
}

/// What an update toast's action does: restart into the ready update,
/// download the one found, or check again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    Restart,
    Download,
    Retry,
}

impl UpdateAction {
    const fn intent(self) -> FrameIntent {
        match self {
            Self::Restart => FrameIntent::UpdateRestart,
            Self::Download => FrameIntent::UpdateDownload,
            Self::Retry => FrameIntent::CheckForUpdates,
        }
    }

    const fn word(self) -> HostWords {
        match self {
            Self::Restart => HostWords::Restart,
            Self::Download => HostWords::Download,
            Self::Retry => HostWords::TryAgain,
        }
    }
}

/// The queue the region draws, and each toast's subject by its id.
#[derive(Debug, Clone, Default)]
pub struct Toasts {
    pub queue: ToastQueue,
    subjects: Vec<(u64, ToastSubject)>,
}

impl Toasts {
    #[must_use]
    pub fn subject(&self, id: u64) -> Option<&ToastSubject> {
        self.subjects
            .iter()
            .find(|(at, _)| *at == id)
            .map(|(_, s)| s)
    }

    // Why: the queue drops toasts in its own order (a close, a timeout), and
    // keeps them oldest first, so a subject older than the first left is gone.
    fn prune(&mut self) {
        let first = self.queue.shown().first().map(|q| q.id);
        match first {
            Some(first) => self.subjects.retain(|(id, _)| *id >= first),
            None => self.subjects.clear(),
        }
    }
}

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

const fn queue_of(app: &mut LiveApp) -> &mut ToastQueue {
    &mut app.toasts.queue
}

impl LiveApp {
    pub(super) fn toast_at(&mut self, spec: ToastSpec, subject: Option<ToastSubject>, now: f64) {
        let id = self.toasts.queue.push(spec, now);
        if let Some(subject) = subject {
            self.toasts.subjects.push((id, subject));
        }
        self.toasts.prune();
        self.wake_toasts(now);
    }

    pub(super) fn toast_failure(
        &mut self,
        title: HostWords,
        cause: String,
        subject: Option<ToastSubject>,
    ) {
        let mut spec = ToastSpec::new(Tone::Danger, title.text(self.locale)).description(cause);
        if subject.is_some() {
            spec = spec.undo(HostWords::Open.text(self.locale));
        }
        self.toast_at(spec, subject, now_s());
    }

    pub(super) fn toast_update(&mut self, spec: ToastSpec, action: Option<UpdateAction>) {
        let spec = match action {
            Some(action) => spec.undo(action.word().text(self.locale)),
            None => spec,
        };
        self.toast_at(spec, action.map(ToastSubject::Update), now_s());
    }

    pub(super) fn toasts_due_at(&mut self, now: f64) {
        self.toasts.queue.expire(now);
        self.toasts.prune();
        self.wake_toasts(now);
    }

    pub(super) fn toasts_due(&mut self) {
        self.toasts_due_at(now_s());
    }

    // Why: the queue keeps no clock, so the window is woken when the next
    // shown toast's time is up.
    fn wake_toasts(&mut self, now: f64) {
        if let Some(deadline) = self.toasts.queue.next_deadline() {
            let after = Duration::try_from_secs_f64((deadline - now).max(0.0)).unwrap_or_default();
            self.push(Effect::WakeToasts(after));
        }
    }

    // Why: what the inbox held before a new inbox lands; `None` before the
    // first, which is the inbox as it was, not news.
    pub(super) fn known_notices(&self) -> Option<HashSet<String>> {
        let inbox = self.notices.inbox.as_ref()?;
        Some(
            inbox
                .items()
                .iter()
                .map(|n| n.id.as_str().to_owned())
                .collect(),
        )
    }

    pub(super) fn toast_arrivals(&mut self, known: Option<HashSet<String>>) {
        let Some(known) = known else {
            return;
        };
        if notifications::is_open(self) {
            return;
        }
        let arrived: Vec<_> = self
            .notifications
            .notices()
            .iter()
            .filter(|n| n.unread && !known.contains(&n.id.0))
            .cloned()
            .collect();
        let now = now_s();
        for notice in &arrived {
            let subject = ToastSubject::Notice {
                row: notice.id.clone(),
                session: matches!(notice.subject, Subject::Session(_)),
            };
            self.toast_at(notice_toast_in(notice, self.locale), Some(subject), now);
        }
    }

    // Why: a conflict is news once, when a sync status first names it; the
    // Drive page draws it in its sync row, so none is raised while it is open.
    pub(super) fn toast_conflicts(&mut self, before: &[ConflictNotice]) {
        if drive::is_open(self) {
            return;
        }
        let fresh: Vec<String> = self
            .drive
            .sync
            .conflicts
            .iter()
            .filter(|c| {
                !before
                    .iter()
                    .any(|b| b.path == c.path && b.sibling == c.sibling)
            })
            .map(|c| conflict_words(c, self.locale))
            .collect();
        let now = now_s();
        for words in fresh {
            let spec = ToastSpec::new(Tone::Warning, DRIVE_CONFLICT.text(self.locale))
                .description(words)
                .undo(HostWords::Open.text(self.locale));
            self.toast_at(spec, Some(ToastSubject::DriveIssues), now);
        }
    }

    // Why: a send that failed on the open session takes the composer's
    // place; one on a session not on screen would otherwise go unseen.
    pub(super) fn send_failed(&mut self, id: &SessionId, cause: String) {
        if self.current() == Some(id) {
            self.hold_send_failure(cause);
        } else {
            self.toast_failure(SEND_FAILED, cause, Some(ToastSubject::Session(id.clone())));
        }
    }
}

// Why: Open goes where the toast's subject is, as its own row would.
pub fn open(app: &mut LiveApp, id: u64) {
    let subject = app.toasts.subject(id).cloned();
    // Why: discard-ok: the toast leaves as its subject opens.
    let _gone = app.toasts.queue.dismiss(id);
    app.toasts.prune();
    match subject {
        Some(ToastSubject::Notice { row, session }) => {
            if !session {
                work::open_destination(app, DestinationView::Inbox);
            }
            notifications::intent(app, NotificationIntent::Open(row));
        },
        Some(ToastSubject::Session(id)) => app.select(id),
        Some(ToastSubject::Settings(section)) => app.open_settings(Some(section)),
        Some(ToastSubject::DriveIssues) => {
            app.drive.issues_open = true;
            work::open_destination(app, DestinationView::Drive);
        },
        Some(ToastSubject::Update(action)) => super::intents::frame(app, action.intent()),
        Some(ToastSubject::ScheduledRun(run)) => {
            super::scheduled::open(app);
            super::scheduled::desks::open_run(app, &run);
        },
        None => {},
    }
}

// Why: the runner's side of the wake: the toasts are due once `after`
// has passed.
pub async fn wake(after: Duration) -> Event {
    tokio::time::sleep(after).await;
    Event::ToastsDue
}

#[must_use]
pub fn region(app: &LiveApp, t: &'static Tokens) -> Option<El> {
    (!app.toasts.queue.is_empty())
        .then(|| toasts_in(t, &app.toasts.queue, queue_of, open, app.locale))
}
