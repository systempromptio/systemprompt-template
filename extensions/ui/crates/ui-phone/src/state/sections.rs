//! The phone as the host of the Notifications and Approvals sections: it
//! lends each its state, and carries each request to the client as an
//! intent, to the route stack, or to the device.
//!
//! The client watches both surfaces for the whole session, so a watch asks
//! nothing more. An opened notice stays on its own page: the phone has no
//! other page to lead to yet, and no policy to ask access of.

use systemprompt_identifiers::CallId;
use systemprompt_mobile::{ApprovalsSnapshot, InboxSnapshot};
use systemprompt_ui_sections::approvals::{
    self, ApprovalFeel, ApprovalsIntent, ApprovalsPort, ApprovalsRequest, ApprovalsState,
};
use systemprompt_ui_sections::notifications::{
    self, Asked, Capability, NoticesProblem, NotificationIntent, NotificationsAnswer,
    NotificationsPort, NotificationsRequest, NotificationsState, PushAsk, Stay,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Intent, PhoneState};
use crate::platform::HapticKind;
use crate::route::Screen;

/// The client's snapshots as last heard, kept so the sections' ages and
/// deadlines are read again as the clock moves.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heard {
    pub inbox: Option<InboxSnapshot>,
    pub approvals: Option<ApprovalsSnapshot>,
    pub history: Option<systemprompt_mobile::ChatHistorySnapshot>,
}

const fn haptic(feel: ApprovalFeel) -> HapticKind {
    match feel {
        ApprovalFeel::Commit => HapticKind::Commit,
        ApprovalFeel::Deny => HapticKind::Deny,
        ApprovalFeel::Snap => HapticKind::Snap,
        ApprovalFeel::Refused => HapticKind::Refused,
    }
}

impl NotificationsPort for PhoneState {
    fn notifications(&mut self) -> &mut NotificationsState {
        &mut self.notifications
    }

    fn request(&mut self, request: NotificationsRequest) {
        match request {
            NotificationsRequest::Read => self.send(Intent::Refresh(Screen::Inbox)),
            NotificationsRequest::Watch
            | NotificationsRequest::Close
            | NotificationsRequest::Reference(_) => {},
            NotificationsRequest::Older => self.send(Intent::MoreInbox),
            NotificationsRequest::Mark(notifications::MarkScope::One(row)) => {
                self.send(Intent::MarkRead(row.0));
            },
            NotificationsRequest::Mark(notifications::MarkScope::All) => {
                self.send(Intent::MarkAllRead);
            },
            NotificationsRequest::Open(row) => {
                let page = Screen::Notice(row.0.clone());
                if self.routes.top() != &page {
                    self.routes.push(page);
                }
                let stay = Stay::Plain;
                notifications::answer(self, NotificationsAnswer::Stays { row, stay });
            },
            NotificationsRequest::AskAccess => {
                let capability = Capability::Access;
                notifications::answer(
                    self,
                    NotificationsAnswer::Refused {
                        asked: Asked::Access,
                        problem: NoticesProblem::Withheld { capability },
                    },
                );
            },
            NotificationsRequest::Push(PushAsk::Allow) => self.platform.request_push_permission(),
            NotificationsRequest::Push(PushAsk::Settings) => {
                self.platform.open_notification_settings();
            },
            NotificationsRequest::Push(PushAsk::Register) => self.platform.request_push_token(),
            NotificationsRequest::Push(PushAsk::Revoke) => self.send(Intent::RevokePush),
        }
    }
}

impl ApprovalsPort for PhoneState {
    fn approvals(&mut self) -> &mut ApprovalsState {
        &mut self.approvals
    }

    fn request(&mut self, request: ApprovalsRequest) {
        match request {
            ApprovalsRequest::Read => self.send(Intent::Refresh(Screen::Approvals)),
            ApprovalsRequest::Watch => {},
            ApprovalsRequest::Detail(call) => {
                let id = CallId::new(call.0);
                let page = Screen::Approval(id.clone());
                if self.routes.top() != &page {
                    self.routes.push(page);
                }
                self.send(Intent::OpenApproval(id));
            },
            ApprovalsRequest::Close => self.send(Intent::CloseApproval),
            ApprovalsRequest::Decide {
                call,
                verdict,
                reason,
                ..
            } => self.send(Intent::Decide {
                id: CallId::new(call.0),
                verdict,
                reason,
            }),
        }
    }
}

impl PhoneState {
    // Why: a press in the inbox, handed to its section.
    pub fn notice_intent(&mut self, intent: NotificationIntent) {
        notifications::dispatch(self, intent);
    }

    // Why: a press in Approvals, handed to its section; what the section
    // felt is played on the device.
    pub fn approvals_intent(&mut self, intent: ApprovalsIntent) {
        approvals::dispatch(self, intent);
        self.play_approval_feels();
    }

    pub(crate) fn play_approval_feels(&mut self) {
        for feel in self.approvals.take_feels() {
            self.platform.haptic(haptic(feel));
        }
    }

    pub fn open_approval(&mut self, id: &CallId) {
        self.approvals_intent(ApprovalsIntent::Open(RowRef(id.to_string())));
    }

    // Why: a notice opened from a push may not be in the feed yet; it is
    // marked read all the same, and its page fills once the feed lists it.
    pub fn open_notification(&mut self, id: String) {
        let row = RowRef(id.clone());
        let listed = self
            .notifications
            .feed
            .as_ref()
            .is_some_and(|feed| feed.notices.iter().any(|n| n.id == row));
        if !listed {
            self.send(Intent::MarkRead(id));
        }
        self.notice_intent(NotificationIntent::Open(row));
    }

    // Why: allow or deny a call from outside the queue's own page (one a
    // conversation holds). A call the queue lists goes through the section,
    // so a widening allow still asks once more; one it has not read yet is
    // sent as it is.
    pub fn decide(&mut self, id: CallId, allow: bool) {
        let call = RowRef(id.to_string());
        if self.approvals.waiting(&call).is_some() {
            self.approvals_intent(if allow {
                ApprovalsIntent::Allow(call)
            } else {
                ApprovalsIntent::Deny(call)
            });
            return;
        }
        let (verdict, feel) = if allow {
            (approvals::Verdict::Once, HapticKind::Commit)
        } else {
            (approvals::Verdict::Deny, HapticKind::Deny)
        };
        self.platform.haptic(feel);
        self.send(Intent::Decide {
            id,
            verdict,
            reason: None,
        });
    }

    // Why: how many things wait on the person behind a destination, for
    // the drawer's counts and the header's label.
    #[must_use]
    pub fn waiting_approvals(&self) -> usize {
        self.approvals.waiting_count()
    }

    #[must_use]
    pub fn unread_notices(&self) -> usize {
        usize::try_from(self.notifications.unread()).unwrap_or(usize::MAX)
    }
}
