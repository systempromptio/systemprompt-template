//! The inbox page on the shared page scaffold: its title, one line on what it
//! holds and Mark all read at the trailing edge, then the push line where the
//! host has push, then the notices grouped under their day, newest first,
//! with a hairline between rows. Loading is skeleton rows at the row's own
//! height; empty is the kit's designed empty state; stale is the rows under
//! one quiet line saying when they were last fresh and why; a refused mark
//! is one line with a retry; failed and a refusal by policy each say why and
//! what to do.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{self, Empty, Page};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};

use super::push::{action_failed, push_banner};
use super::row::{day_heading, divided, notice_row, title_inset};
use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, FeedLoad, InboxModel, NoticeDay, NotificationIntent, age};
use crate::frame::work::Place;
use crate::governance::{
    Failure, failed_in, muted_line, skeleton_rows_in, stale_line_in, touch_height, two_line_height,
};

pub const INBOX_KEY: &str = "inbox";
pub const INBOX_HEADING: &str = "inbox-heading";

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 6;

// Why: what every inbox builder shares: the tokens, the size class and
// where intents go.
struct Ctx<'a, S> {
    t: &'a Tokens,
    size: SizeClass,
    send: Dispatch<S>,
}

impl<S> Clone for Ctx<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Ctx<'_, S> {}

// Why: a page action or a row's follow-up keeps its own width; only its
// height grows to the touch target on a phone.
fn button<S: 'static>(
    c: Ctx<'_, S>,
    key: &str,
    words: &str,
    kind: ButtonKind,
    intent: NotificationIntent,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    ButtonProps::new(key.to_owned(), words.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(touch_height(t, size))
}

// Why: Mark all read speaks for a list that has arrived; while it loads,
// fails or is refused it would act on a guess.
const fn known(load: &FeedLoad) -> bool {
    matches!(
        load,
        FeedLoad::Ready | FeedLoad::Empty | FeedLoad::Stale { .. }
    )
}

// Why: the unread count is the page's label for assistive tech, not a
// figure drawn in the chrome.
fn count(model: &InboxModel) -> Option<El> {
    known(&model.load).then(|| {
        col()
            .key("inbox-count")
            .role("status")
            .label(strings::unread(model.locale, model.unread, model.capped))
            .live_region(LiveRegion::Polite)
    })
}

fn groups<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let mut out: Vec<(NoticeDay, Vec<El>)> = Vec::new();
    for notice in &model.notices {
        let el = notice_row(t, notice, model.mark(&notice.id), (size, l), send);
        match out.last_mut() {
            Some((day, rows)) if *day == notice.day => rows.push(el),
            _ => out.push((notice.day, vec![el])),
        }
    }
    out.into_iter()
        .map(|(day, rows)| {
            // Why: the group's key names its day in English whatever the
            // language, so the host and the tests find it by one name.
            let named = strings::day(day);
            let (id, words) = (word(Locale::En, named), word(l, named));
            let group = format!("inbox-day-{id}");
            col()
                .key(group.clone())
                .role("list")
                .label(words)
                .w_full()
                .child(day_heading(t, size, format!("{group}-title"), words))
                .children(divided(t, &group, rows))
        })
        .collect()
}

fn content<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    if model.load == FeedLoad::Empty || model.notices.is_empty() {
        return vec![
            Empty::new("inbox-empty", word(l, W::EmptyTitle), word(l, W::EmptyNext))
                .glyph(&systemprompt_ui_components::glyphs::INBOX)
                .build(t, size),
        ];
    }
    let mut out = groups(t, model, size, send);
    if model.more {
        let more = button(
            Ctx { t, size, send },
            "inbox-more",
            word(l, W::More),
            ButtonKind::Secondary,
            NotificationIntent::LoadMore,
        );
        out.push(
            row()
                .key("inbox-more-row")
                .w_full()
                .pl(title_inset(t))
                .pt(t.layout.space.sm)
                .child(more),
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
    match &model.load {
        FeedLoad::Loading => vec![skeleton_rows_in(
            t,
            "inbox-loading",
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )],
        FeedLoad::Failed { cause } => {
            let retry = button(
                Ctx { t, size, send },
                "inbox-retry",
                word(l, W::Retry),
                ButtonKind::Secondary,
                NotificationIntent::Refresh,
            );
            vec![failed_in(
                t,
                &Failure {
                    key: "inbox-failed",
                    title: word(l, W::Unavailable),
                    cause,
                },
                size,
                retry,
                l,
            )]
        },
        FeedLoad::Refused { reason } => {
            let ask = button(
                Ctx { t, size, send },
                "inbox-ask",
                crate::governance::ask_access(l),
                ButtonKind::Secondary,
                NotificationIntent::AskForAccess,
            );
            vec![
                muted_line(t, "inbox-refused", reason, size),
                row().key("inbox-ask-row").child(ask),
            ]
        },
        FeedLoad::Ready | FeedLoad::Empty => content(t, model, size, send),
        FeedLoad::Stale { since, cause } => {
            let mut out = vec![stale_line_in(
                t,
                "inbox-stale",
                (age(*since), cause),
                size,
                l,
            )];
            out.extend(content(t, model, size, send));
            out
        },
    }
}

const fn page_place(place: Place) -> page::Place {
    match place {
        Place::Centre => page::Place::Centre,
        Place::Pane => page::Place::Pane,
    }
}

// Why: the page in the working pane.
pub fn inbox<S: 'static>(t: &Tokens, model: &InboxModel, size: SizeClass, send: Dispatch<S>) -> El {
    inbox_in(t, model, (Place::Pane, size), send)
}

pub fn inbox_in<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    (place, size): (Place, SizeClass),
    send: Dispatch<S>,
) -> El {
    let l = model.locale;
    let body = col()
        .key("inbox-body")
        .role("region")
        .label(word(l, W::List))
        .w_full()
        .min_w(t.layout.space.none)
        .gap(t.layout.space.md)
        .children(
            model
                .push
                .as_ref()
                .map(|banner| push_banner(t, banner, (size, l), send)),
        )
        .children(
            model
                .action_failed
                .as_deref()
                .map(|cause| action_failed(t, cause, (size, l), send)),
        )
        .children(by_load(t, model, size, send))
        // Why: the count draws nothing; last, its gap falls after the list
        // rather than between the header and the first day.
        .children(count(model));
    let mut page = Page::new(INBOX_KEY, word(l, W::Inbox))
        .description(word(l, W::Summary))
        .child(body)
        .place(page_place(place))
        .size_class(size)
        .focusable_title(true)
        .locale(l);
    // Why: while the list loads the action stands disabled where it will
    // land, so the header keeps its height and nothing shifts on arrival.
    let loading = model.load == FeedLoad::Loading;
    if loading || (known(&model.load) && model.unread > 0) {
        let mark = ButtonProps::new("mark-all".to_owned(), word(l, W::MarkAll).to_owned())
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .disabled(loading)
            .view(t, move |state: &mut S| {
                send(state, NotificationIntent::MarkAllRead);
            })
            .min_h(touch_height(t, size));
        page = page.action(mark);
    }
    page.build(t)
}
