//! The composer's place as a projection of the live state.
//!
//! After every change the held set the transcript draws its waiting lines from
//! is written again from the docks, the notices and the review are set or
//! cleared from what the window knows (the sync, the open session's revert, a
//! send that failed), and where the docks ask focus to go becomes an effect.
//! The docks own every pending request; nothing here keeps a copy.

use std::collections::BTreeSet;

use systemprompt_device::view::{SyncErrorKind, SyncStatus};
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::docks::{
    Attempt, DockNotice, DockRequest, NoticeKind, PendingReview, SendFailure, SlotFocus,
};

use super::{Effect, LiveApp};

impl LiveApp {
    // Why: the one place the docks follow the host's state; it runs after
    // every event and every press, and changes nothing when nothing moved.
    pub(super) fn sync_dock(&mut self) {
        self.sync_instance_down();
        self.sync_sign_in();
        self.sync_offline();
        self.sync_review();
        self.sync_send_failure();
        self.sync_held();
        // Why: discard-ok: the desktop plays no haptics; the queue is drained so it
        // does not grow.
        let _feels = self.dock.take_feels();
        // Why: the composer's place is drawn only under an open session; with
        // none open a notice waits there without moving focus.
        let focus = self.dock.take_focus().filter(|_| self.open.is_some());
        match focus {
            Some(SlotFocus::Dock) => {
                // Why: a request that arrives belongs to the run at the end
                // of the conversation, so the transcript follows it there.
                if self
                    .dock
                    .head()
                    .is_some_and(|h| self.transcript.is_held(h.id()))
                {
                    self.transcript.set_following(true);
                }
                self.push(Effect::FocusDock);
            },
            Some(SlotFocus::Composer) => self.push(Effect::FocusInput),
            None => {},
        }
    }

    // Why: the transcript's waiting lines name the approvals and questions
    // the docks hold, written from them and never kept apart.
    fn sync_held(&mut self) {
        let held: BTreeSet<String> = self
            .dock
            .requests()
            .iter()
            .filter_map(|r| match r {
                DockRequest::Approval(a) => Some(a.call.clone()),
                DockRequest::Question(q) => Some(q.call.clone()),
                DockRequest::Review(_)
                | DockRequest::Notice(_)
                | DockRequest::ArtifactAction(_) => None,
            })
            .collect();
        if self.transcript.set_held(held) {
            self.rebuild();
        }
    }

    fn sync_error(&self, kind: SyncErrorKind) -> bool {
        matches!(&self.sync, Some(SyncStatus::Error { kind: k, .. }) if *k == kind)
    }

    // Why: the instance refused the signed-in session's credential (the
    // sync's `Refused`, whose fix is Sign in). A credential the accounts
    // already call signed out opens the gate over the window instead.
    fn sync_sign_in(&mut self) {
        if self.live && self.gate.is_none() && self.sync_error(SyncErrorKind::Refused) {
            let instance = self.accounts.active_account().map(|a| a.url.clone());
            self.dock.set_notice(DockNotice::SignInExpired { instance });
        } else {
            self.dock.clear_notice(NoticeKind::SignInExpired);
        }
    }

    // Why: the instance is out of reach when the sync says so or the first
    // sync never answered; a retry in flight is kept until the sync speaks.
    // The window keeps no time of the content it shows and queues nothing
    // while offline, so neither is named.
    fn sync_offline(&mut self) {
        let unreachable = self.sync_error(SyncErrorKind::Unreachable)
            || (self.sync_wait.overdue() && !self.key_awaits_review());
        if !(self.live && unreachable) {
            self.dock.clear_notice(NoticeKind::Offline);
            return;
        }
        let attempt = self
            .dock
            .notice(NoticeKind::Offline)
            .map_or(Attempt::Idle, DockNotice::attempt);
        self.dock.set_notice(DockNotice::Offline {
            saved_at_ms: None,
            queued: 0,
            attempt,
        });
    }

    // Why: the sync ended (synced or failed), so a retry the offline notice
    // sent has its answer; one still syncing keeps it in flight.
    pub(super) fn settle_offline_retry(&mut self) {
        if matches!(self.sync, None | Some(SyncStatus::Syncing { .. })) {
            return;
        }
        if let Some(DockNotice::Offline {
            saved_at_ms,
            queued,
            ..
        }) = self.dock.notice(NoticeKind::Offline).cloned()
        {
            self.dock.set_notice(DockNotice::Offline {
                saved_at_ms,
                queued,
                attempt: Attempt::Idle,
            });
        }
    }

    // Why: the open session stays reverted until the next prompt makes it
    // final; its review holds the composer's place until then. A review
    // already held keeps its phase (a restore in flight).
    fn sync_review(&mut self) {
        let reverted = self
            .open
            .as_ref()
            .and_then(|o| o.session.as_ref())
            .and_then(|s| {
                let revert = s.revert.as_ref()?;
                Some((
                    s.id.as_str().to_owned(),
                    revert.message_id.as_str().to_owned(),
                ))
            });
        match reverted {
            Some((session, message)) => {
                if self.dock.review().map(|r| r.session.as_str()) != Some(session.as_str()) {
                    self.dock
                        .set_review(PendingReview::new(session, Some(message)));
                }
            },
            None => {
                self.dock.clear_review();
            },
        }
    }

    // Why: a send the instance took, or a run under way, ends the failure;
    // a retry the notice sent keeps it until that send has its answer.
    fn sync_send_failure(&mut self) {
        let Some(held) = self.dock.notice(NoticeKind::SendFailed) else {
            return;
        };
        let retrying = held.attempt() == Attempt::Retrying;
        let over = match self.composer.phase {
            SendPhase::Streaming => true,
            SendPhase::Sending => !retrying,
            _ => false,
        };
        if over {
            self.dock.clear_notice(NoticeKind::SendFailed);
        }
    }

    // Why: a send on the open session failed: the notice takes the
    // composer's place and is the one place the failure is said, so the
    // composer goes back to idle with its draft and files kept.
    pub(super) fn hold_send_failure(&mut self, cause: String) {
        self.composer.phase = SendPhase::Idle;
        self.dock
            .set_notice(DockNotice::SendFailed(SendFailure::new(cause)));
    }
}
