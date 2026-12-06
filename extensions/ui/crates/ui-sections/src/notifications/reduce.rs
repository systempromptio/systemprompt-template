//! How Notifications moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a feed or the device; every effect is a
//! request handed to the port.

use systemprompt_ui_components::locale::Locale;

use super::intent::NotificationIntent;
use super::model::NoticeMark;
use super::port::{
    MarkScope, NotificationsAnswer, NotificationsAsked, NotificationsPort, NotificationsRequest,
    PushAsk,
};
use super::problem::NoticesProblem;
use super::state::{Feed, NotificationsOpened, NotificationsState, PushStanding, Retry};
use crate::row::RowRef;

// Why: the inbox came on screen: it speaks the app's language, shows its
// list as last held and asks the feed for what is new.
pub fn enter<P: NotificationsPort>(port: &mut P, locale: Locale) {
    let s = port.notifications();
    s.locale = locale;
    s.opening = None;
    port.request(NotificationsRequest::Read);
    if !port.notifications().watching {
        port.notifications().watching = true;
        port.request(NotificationsRequest::Watch);
    }
}

// Why: an unread notice is drawn read at once, unless its mark is already
// on its way.
fn mark_one<P: NotificationsPort>(port: &mut P, row: &RowRef) {
    let s = port.notifications();
    let unread = s.notice(row).is_some_and(|n| n.unread);
    if !unread || s.mark(row) == NoticeMark::Marking {
        return;
    }
    s.set_mark(row, NoticeMark::Marking);
    port.request(NotificationsRequest::Mark(MarkScope::One(row.clone())));
}

fn mark_all<P: NotificationsPort>(port: &mut P) {
    let s = port.notifications();
    let unread: Vec<RowRef> = s
        .notices()
        .iter()
        .filter(|n| n.unread)
        .map(|n| n.id.clone())
        .collect();
    if unread.is_empty() {
        return;
    }
    for row in &unread {
        s.set_mark(row, NoticeMark::Marking);
    }
    port.request(NotificationsRequest::Mark(MarkScope::All));
}

fn retry_mark<P: NotificationsPort>(port: &mut P) {
    match port.notifications().retry.take() {
        Some(Retry::Mark(MarkScope::One(row))) => {
            port.notifications().set_mark(&row, NoticeMark::Settled);
            mark_one(port, &row);
        },
        Some(Retry::Mark(MarkScope::All)) => mark_all(port),
        Some(Retry::Older) => port.request(NotificationsRequest::Older),
        None => {},
    }
}

// Why: the opened notice's Retry sends its refused mark again.
fn retry_opening<P: NotificationsPort>(port: &mut P) {
    let s = port.notifications();
    let Some(row) = s.opening.as_ref().map(|opened| opened.row.clone()) else {
        return;
    };
    if s.mark(&row) != NoticeMark::Refused {
        return;
    }
    s.set_mark(&row, NoticeMark::Settled);
    s.retry = None;
    mark_one(port, &row);
}

fn toggle<T: PartialEq>(picked: &mut Vec<T>, item: T) {
    if let Some(at) = picked.iter().position(|p| *p == item) {
        picked.remove(at);
    } else {
        picked.push(item);
    }
}

// Why: no endpoint marks a list of ids at once here, so a group's mark is
// one mark per unread notice in it.
fn mark_group<P: NotificationsPort>(port: &mut P, key: &str) {
    let Some(group) = port.notifications().group_of(key) else {
        return;
    };
    for row in group.unread_ids() {
        mark_one(port, &row);
    }
}

fn push<P: NotificationsPort>(port: &mut P, ask: PushAsk) {
    if ask == PushAsk::Register {
        port.notifications().push = Some(PushStanding::Registering);
    }
    port.request(NotificationsRequest::Push(ask));
}

pub fn dispatch<P: NotificationsPort>(port: &mut P, intent: NotificationIntent) {
    match intent {
        // Why: a notice is marked read on its way to wherever it leads.
        NotificationIntent::Open(row) => {
            mark_one(port, &row);
            port.request(NotificationsRequest::Open(row));
        },
        NotificationIntent::MarkRead(row) => mark_one(port, &row),
        NotificationIntent::MarkAllRead => mark_all(port),
        NotificationIntent::Refresh => {
            port.notifications().read_failed = None;
            port.request(NotificationsRequest::Read);
        },
        NotificationIntent::LoadMore => port.request(NotificationsRequest::Older),
        NotificationIntent::RetryMark => retry_mark(port),
        NotificationIntent::RetryOpening => retry_opening(port),
        NotificationIntent::OpenReference(reference) => {
            port.request(NotificationsRequest::Reference(reference));
        },
        NotificationIntent::CloseOpening => {
            port.notifications().opening = None;
            port.request(NotificationsRequest::Close);
        },
        NotificationIntent::AskForAccess => port.request(NotificationsRequest::AskAccess),
        NotificationIntent::AllowPush => push(port, PushAsk::Allow),
        NotificationIntent::OpenPushSettings => push(port, PushAsk::Settings),
        NotificationIntent::RegisterPush => push(port, PushAsk::Register),
        NotificationIntent::RevokePush => push(port, PushAsk::Revoke),
        NotificationIntent::Filter(filter) => port.notifications().filter = filter,
        NotificationIntent::ToggleSource(source) => {
            toggle(&mut port.notifications().picked, source);
        },
        NotificationIntent::ToggleGroup(key) => toggle(&mut port.notifications().expanded, key),
        NotificationIntent::MarkGroupRead(key) => mark_group(port, &key),
        NotificationIntent::ToggleHideRead => {
            let s = port.notifications();
            s.hide_read = Some(!s.hides_read());
        },
    }
}

// Why: a mark leaves the row drawn read at once; a later feed that holds
// it read, or does not hold it, settles it.
fn heard_feed(s: &mut NotificationsState, feed: Feed) {
    s.marks.retain(|(row, mark)| {
        *mark != NoticeMark::Marking || feed.notices.iter().any(|n| &n.id == row && n.unread)
    });
    s.read_failed = None;
    s.feed = Some(feed);
}

fn marked(s: &mut NotificationsState, scope: &MarkScope) {
    for row in s.in_scope(scope) {
        s.set_mark(&row, NoticeMark::Settled);
    }
    s.failed = None;
    s.retry = None;
}

// Why: a refused mark puts its rows back as the instance holds them, with
// the reason and a retry.
fn mark_refused(s: &mut NotificationsState, scope: MarkScope, problem: NoticesProblem) {
    for row in s.in_scope(&scope) {
        s.set_mark(&row, NoticeMark::Refused);
    }
    s.failed = Some(problem);
    s.retry = Some(Retry::Mark(scope));
}

fn refused(s: &mut NotificationsState, asked: NotificationsAsked, problem: NoticesProblem) {
    match asked {
        NotificationsAsked::Read => s.read_failed = Some(problem),
        NotificationsAsked::Older => {
            s.failed = Some(problem);
            s.retry = Some(Retry::Older);
        },
        NotificationsAsked::Mark(scope) => mark_refused(s, scope, problem),
        NotificationsAsked::Open(_) | NotificationsAsked::Access => s.failed = Some(problem),
        NotificationsAsked::Push(_) => {
            s.push = Some(PushStanding::Failed {
                problem,
                can_register: true,
            });
        },
    }
}

pub fn answer<P: NotificationsPort>(port: &mut P, answer: NotificationsAnswer) {
    let s = port.notifications();
    match answer {
        NotificationsAnswer::Feed(feed) => heard_feed(s, *feed),
        NotificationsAnswer::Marked(scope) => marked(s, &scope),
        NotificationsAnswer::Older => {
            if s.retry == Some(Retry::Older) {
                s.retry = None;
                s.failed = None;
            }
        },
        NotificationsAnswer::Stays { row, stay } => {
            s.opening = Some(NotificationsOpened { row, stay });
        },
        NotificationsAnswer::Push(standing) => s.push = standing,
        NotificationsAnswer::Refused { asked, problem } => refused(s, asked, problem),
    }
}
