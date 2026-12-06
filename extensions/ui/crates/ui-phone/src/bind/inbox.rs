//! The inbox as the Notifications section hears it.
//!
//! The client's snapshot as the section's feed, a refused mark as its refusal,
//! and where this phone's push notifications stand from the device's permission
//! and the instance's registration.

use chrono::{DateTime, Local, Utc};
use systemprompt_mobile::{FeatureFault, FeaturePhase, InboxSnapshot, PushState};
use systemprompt_models::notifications::PushProvider;
use systemprompt_ui_sections::notifications::model::{Notice, NoticeDay, Subject};
use systemprompt_ui_sections::notifications::{
    Feed, FeedStanding, MarkScope, NoticesProblem, NotificationsAnswer, NotificationsAsked,
    PushStanding, answer,
};
use systemprompt_ui_sections::row::RowRef;

use super::faults::FaultWords as F;
use super::words::fault_words;
use crate::clock::{elapsed, of_system};
use crate::platform::PushPermission;
use crate::state::PhoneState;
use systemprompt_ui_components::locale::{Catalogue, Locale};

const WEEK_DAYS: i64 = 7;
const MONTH_DAYS: i64 = 30;

fn problem(locale: Locale, fault: &FeatureFault) -> NoticesProblem {
    match fault {
        FeatureFault::Network { .. } => NoticesProblem::Unreachable,
        FeatureFault::NotFound { .. } => NoticesProblem::Gone,
        other => NoticesProblem::Said(fault_words(locale, other)),
    }
}

// Why: the day a notice is listed under, by the phone's own calendar.
fn day(now: DateTime<Utc>, at: DateTime<Utc>) -> NoticeDay {
    let days =
        (now.with_timezone(&Local).date_naive() - at.with_timezone(&Local).date_naive()).num_days();
    match days {
        i64::MIN..=0 => NoticeDay::Today,
        1 => NoticeDay::Yesterday,
        d if d <= WEEK_DAYS => NoticeDay::PreviousWeek,
        d if d <= MONTH_DAYS => NoticeDay::PreviousMonth,
        _ => NoticeDay::Older,
    }
}

fn standing(locale: Locale, phase: &FeaturePhase, now: DateTime<Utc>) -> FeedStanding {
    match phase {
        FeaturePhase::Loading => FeedStanding::Connecting,
        FeaturePhase::Empty | FeaturePhase::Content | FeaturePhase::Waiting => FeedStanding::Live,
        FeaturePhase::Stale { since, fault } => FeedStanding::Failing {
            problem: problem(locale, fault),
            since: Some(elapsed(now, of_system(*since))),
        },
        FeaturePhase::Error { fault } => FeedStanding::Failing {
            problem: problem(locale, fault),
            since: None,
        },
    }
}

#[must_use]
pub fn feed(locale: Locale, snapshot: &InboxSnapshot, now: DateTime<Utc>) -> Feed {
    Feed {
        notices: snapshot
            .notifications
            .iter()
            .map(|n| Notice {
                id: RowRef(n.id.to_string()),
                title: n.title.clone(),
                body: n.body.clone(),
                day: day(now, n.last_event_at),
                ago: elapsed(now, n.last_event_at),
                unread: n.read_at.is_none(),
                subject: Subject::Feed,
                from: systemprompt_ui_sections::notifications::Provenance::default(),
            })
            .collect(),
        unread: u64::try_from(snapshot.unread).unwrap_or(0),
        capped: snapshot.unread_capped,
        more: snapshot.has_next_page,
        standing: standing(locale, &snapshot.phase, now),
    }
}

const fn provider(provider: PushProvider) -> &'static str {
    match provider {
        PushProvider::Apns => "APNs",
        PushProvider::Fcm => "FCM",
    }
}

// Why: no line before the device has said, and none while allowed and not
// yet registered (the token is on its way).
#[must_use]
pub fn push_standing(
    locale: Locale,
    permission: Option<PushPermission>,
    push: &PushState,
    now: DateTime<Utc>,
) -> Option<PushStanding> {
    let failed = |problem: NoticesProblem| PushStanding::Failed {
        problem,
        can_register: true,
    };
    match (permission?, push) {
        (PushPermission::NotAsked, _) => Some(PushStanding::Ask),
        (PushPermission::Denied, _) => Some(PushStanding::Denied),
        (PushPermission::Granted, PushState::Unregistered) => None,
        (PushPermission::Granted, PushState::Registering) => Some(PushStanding::Registering),
        (PushPermission::Granted, PushState::Registered { registration }) => {
            Some(PushStanding::Registered {
                provider: provider(registration.provider).to_owned(),
                ago: elapsed(now, registration.registered_at),
            })
        },
        (PushPermission::Granted, PushState::Refused { .. }) => Some(failed(NoticesProblem::Said(
            F::PushTokenUnusable.text(locale).to_owned(),
        ))),
        (PushPermission::Granted, PushState::Revoked) => {
            Some(PushStanding::Revoked { can_register: true })
        },
        (PushPermission::Granted, PushState::Failed { fault }) => {
            Some(failed(problem(locale, fault)))
        },
    }
}

// Why: the feed and the push line as of now, from the snapshot last heard:
// a new snapshot, the minute turning or the device's permission changing
// each read it again.
pub(crate) fn hear(s: &mut PhoneState) {
    let Some(snapshot) = s.heard.inbox.as_ref() else {
        let push = push_standing(s.locale, s.push_permission, &PushState::Unregistered, s.now);
        answer(s, NotificationsAnswer::Push(push));
        return;
    };
    let feed = feed(s.locale, snapshot, s.now);
    let push = push_standing(s.locale, s.push_permission, &snapshot.push, s.now);
    answer(s, NotificationsAnswer::Feed(Box::new(feed)));
    answer(s, NotificationsAnswer::Push(push));
}

// Why: a mark the instance refused is news once, when a snapshot first
// carries it; one that names no ids was a mark of everything.
pub(crate) fn changed(s: &mut PhoneState, snapshot: InboxSnapshot) {
    let was = s.heard.inbox.as_ref().and_then(|h| h.action_fault.clone());
    let refused = snapshot
        .action_fault
        .clone()
        .filter(|f| Some(f) != was.as_ref());
    s.heard.inbox = Some(snapshot);
    hear(s);
    let Some(refused) = refused else {
        return;
    };
    let said = problem(s.locale, &refused.fault);
    let scopes: Vec<MarkScope> = match refused.marking.ids.as_slice() {
        [] => vec![MarkScope::All],
        ids => ids
            .iter()
            .map(|id| MarkScope::One(RowRef(id.to_string())))
            .collect(),
    };
    for scope in scopes {
        let asked = NotificationsAsked::Mark(scope);
        let problem = said.clone();
        answer(s, NotificationsAnswer::Refused { asked, problem });
    }
}
