//! The inbox as grouped Compact content, for a host whose chrome owns the
//! title and the scroll: the line about this device's push notifications, a
//! refused change with its retry, then the notices on one card per day, each
//! row with its unread dot, its body and its age.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Elapsed, Locale, ago_short};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, el};

use super::cards_push::{call, push_line, quiet};
use super::strings::{self, NoticeWords as W, word};
use super::{
    Dispatch, FeedLoad, InboxModel, Notice, NoticeDay, NoticeMark, NotificationIntent, age,
};
use crate::compact::{Action, Nothing, skeleton_card};
use crate::governance::ago_in;

pub const INBOX_CARDS_KEY: &str = "inbox-cards";

// Why: the leading slot is held for every row, so read and unread titles
// start on one line.
fn unread_slot(t: &Tokens, unread: bool, l: Locale) -> El {
    let side = t.layout.space.sm;
    let slot = col().key("unread-slot").size(side, side).center();
    if unread {
        slot.child(grouped::mark(
            t,
            "unread",
            word(l, W::UnreadMark),
            t.phone.signal,
            false,
        ))
    } else {
        slot.child(el().a11y_hidden())
    }
}

fn note_row<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    mark: NoticeMark,
    l: Locale,
    send: Dispatch<S>,
) -> El {
    // Why: a mark in flight is drawn done; a refused one shows the row as
    // the instance still holds it.
    let unread = notice.unread && mark != NoticeMark::Marking;
    let body = notice.body.clone();
    // Why: the row says its age in full; its trailing column, beside a
    // title that wants the width, shows the short form.
    let (when, shown) = match mark {
        NoticeMark::Settled => {
            let ago = age(notice.ago);
            (ago_in(l, ago), ago_short(l, Elapsed::from_ago(ago)))
        },
        NoticeMark::Marking => (word(l, W::Marking).to_owned(), String::new()),
        NoticeMark::Refused => (word(l, W::MarkRefused).to_owned(), String::new()),
    };
    let shown = if shown.is_empty() {
        when.clone()
    } else {
        shown
    };
    let title = strings::row_label(l, &notice.title, unread);
    let said = W::RowSaid.say(l, &[("title", &title), ("body", &body), ("when", &when)]);
    let ink = if unread {
        t.phone.text_strong
    } else {
        t.phone.text_secondary
    };
    let id = notice.id.clone();
    GroupedRow::new(format!("notice-{}", notice.id), notice.title.clone())
        .subtitle(body)
        .leading(unread_slot(t, unread, l))
        .meta(shown)
        .title_ink(ink)
        .chevron()
        .label(said)
        .on_press(move |state: &mut S| send(state, NotificationIntent::Open(id.clone())))
        .build(t)
}

fn day_cards<S: 'static>(t: &Tokens, model: &InboxModel, send: Dispatch<S>) -> Vec<El> {
    let l = model.locale;
    let mut days: Vec<(NoticeDay, Vec<El>)> = Vec::new();
    for notice in &model.notices {
        let el = note_row(t, notice, model.mark(&notice.id), l, send);
        match days.last_mut() {
            Some((day, rows)) if *day == notice.day => rows.push(el),
            _ => days.push((notice.day, vec![el])),
        }
    }
    let inset = grouped::inset(t, Some(t.layout.space.sm));
    days.into_iter()
        .flat_map(|(day, rows)| {
            // Why: the group's key names its day in English whatever the
            // language, so the host and the tests find it by one name.
            let named = strings::day(day);
            let id = word(Locale::En, named);
            [
                grouped::section_label(t, format!("inbox-day-{id}-title"), word(l, named)),
                GroupedCard::new(format!("inbox-day-{id}"), inset)
                    .rows(rows)
                    .build(t),
            ]
        })
        .collect()
}

fn listed<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    if model.notices.is_empty() {
        return vec![
            Nothing {
                key: "inbox-empty",
                glyph: &glyphs::INBOX,
                title: word(l, W::EmptyTitle),
                next: word(l, W::EmptyNext),
            }
            .build(t),
        ];
    }
    let mut out = day_cards(t, model, send);
    if model.more {
        out.push(
            Action {
                key: "inbox-more",
                words: word(l, W::More),
                kind: ButtonKind::Secondary,
                busy: false,
                disabled: false,
            }
            .build(t, size, call(send, NotificationIntent::LoadMore)),
        );
    }
    out
}

fn by_load<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let say = |key: W| word(l, key).to_owned();
    match &model.load {
        FeedLoad::Loading => vec![skeleton_card(
            t,
            "inbox-loading",
            word(l, W::Loading),
            Some(t.layout.space.sm),
        )],
        FeedLoad::Failed { cause } => vec![
            Callout::new(
                "inbox-failed",
                CalloutTone::Danger,
                say(W::Unavailable),
                cause.clone(),
            )
            .size_class(size)
            .action(say(W::Retry), call(send, NotificationIntent::Refresh))
            .build(t),
        ],
        FeedLoad::Refused { reason } => vec![
            Callout::new(
                "inbox-refused",
                CalloutTone::Info,
                say(W::NotHere),
                reason.clone(),
            )
            .size_class(size)
            .build(t),
        ],
        FeedLoad::Stale { since, cause } => {
            let when = ago_in(l, age(*since));
            let words = W::StaleSince.say(l, &[("when", &when), ("cause", cause)]);
            let mut out = vec![
                quiet("inbox-stale", words, size)
                    .action(say(W::Refresh), call(send, NotificationIntent::Refresh))
                    .build(t),
            ];
            out.extend(listed(t, model, size, send));
            out
        },
        FeedLoad::Ready | FeedLoad::Empty => listed(t, model, size, send),
    }
}

pub fn inbox_cards<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let mut out = Vec::new();
    if let Some(banner) = &model.push {
        out.push(push_line(t, banner, (size, l), send));
    }
    if let Some(cause) = &model.action_failed {
        out.push(
            quiet(
                "inbox-action-failed",
                strings::with_cause(l, W::ActionFailed, cause),
                size,
            )
            .action(
                word(l, W::Retry).to_owned(),
                call(send, NotificationIntent::RetryMark),
            )
            .build(t)
            .live_region(LiveRegion::Polite),
        );
    }
    out.push(
        col()
            .key(INBOX_CARDS_KEY)
            .role("region")
            .label(strings::unread(l, model.unread, model.capped))
            .w_full()
            .gap(t.layout.space.sm)
            .children(by_load(t, model, size, send)),
    );
    out
}
