//! The inbox page: a heading with Mark all read as an icon button, the push
//! line where the host has push, then the notices grouped under their day,
//! newest first. Loading is skeleton rows at the row's own height; empty is
//! one muted line; stale is the rows under one quiet line saying when they
//! were last fresh and why; a refused mark is one line with a retry; failed
//! and a refusal by policy each say why and what to do.

use systemprompt_screens::sidebar::DayBucket;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::push::{action_failed, push_banner};
use super::row::notice_row;
use super::{Dispatch, InboxModel, NotificationIntent, strings};
use crate::governance::{
    Failure, PageLoad, failed, icon_hit, icon_size, muted_line, refused, skeleton_rows, stale_line,
    touch_height, two_line_height,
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

fn header<S: 'static>(t: &Tokens, model: &InboxModel, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    // Why: Mark all read speaks for a list that has arrived; while it
    // loads, fails or is refused it would act on a guess. The unread count
    // is the bar's label, not a figure drawn in the chrome.
    let known = matches!(
        model.load,
        PageLoad::Ready | PageLoad::Offline | PageLoad::Empty | PageLoad::Stale { .. }
    );
    let mut bar = row()
        .key("inbox-header")
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            typography::section_title(t, size, strings::INBOX)
                .key(INBOX_HEADING)
                .role("heading")
                .label(strings::INBOX)
                .level(1)
                .focusable(true)
                .truncate()
                .shrink()
                .min_w(s.none),
        )
        .children(known.then(|| {
            col()
                .key("inbox-count")
                .role("status")
                .label(strings::unread(model.unread, model.capped))
                .live_region(LiveRegion::Polite)
        }))
        .child(row().grow(1.0));
    if known && model.unread > 0 {
        bar = bar.child(
            IconButtonProps::new("mark-all", &glyphs::CHECK, strings::MARK_ALL)
                .kind(IconButtonKind::Ghost)
                .size(icon_size(size))
                .view(t, move |state: &mut S| {
                    send(state, NotificationIntent::MarkAllRead);
                })
                .min_w(icon_hit(t, size))
                .min_h(icon_hit(t, size)),
        );
    }
    bar
}

fn groups<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out: Vec<(DayBucket, Vec<El>)> = Vec::new();
    for notice in &model.notices {
        let el = notice_row(t, notice, model.mark(&notice.id), size, send);
        match out.last_mut() {
            Some((day, rows)) if *day == notice.day => rows.push(el),
            _ => out.push((notice.day, vec![el])),
        }
    }
    out.into_iter()
        .map(|(day, rows)| {
            let words = strings::day(day);
            col()
                .key(format!("inbox-day-{words}"))
                .role("list")
                .label(words)
                .w_full()
                .child(SectionHeader::new(format!("inbox-day-{words}-title"), words).build(t))
                .children(rows)
        })
        .collect()
}

fn content<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    if model.load == PageLoad::Empty || model.notices.is_empty() {
        return vec![muted_line(t, "inbox-empty", strings::EMPTY, size)];
    }
    let mut out = groups(t, model, size, send);
    if model.more {
        out.push(button(
            Ctx { t, size, send },
            "inbox-more",
            strings::MORE,
            ButtonKind::Secondary,
            NotificationIntent::LoadMore,
        ));
    }
    out
}

pub fn inbox<S: 'static>(t: &Tokens, model: &InboxModel, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let mut body = col()
        .key("inbox-body")
        .role("region")
        .label(strings::LIST)
        .w_full()
        .gap(s.md)
        .child(header(t, model, size, send))
        .children(
            model
                .push
                .as_ref()
                .map(|banner| push_banner(t, banner, size, send)),
        )
        .children(
            model
                .action_failed
                .as_deref()
                .map(|cause| action_failed(t, cause, size, send)),
        );
    body = match &model.load {
        PageLoad::Loading => body.child(skeleton_rows(
            t,
            "inbox-loading",
            SKELETON_ROWS,
            two_line_height(t, size),
            t.kit.c.layer_01,
        )),
        PageLoad::Failed { cause } => {
            let retry = button(
                Ctx { t, size, send },
                "inbox-retry",
                strings::RETRY,
                ButtonKind::Secondary,
                NotificationIntent::Refresh,
            );
            body.child(failed(
                t,
                &Failure {
                    key: "inbox-failed",
                    title: strings::UNAVAILABLE,
                    cause,
                },
                size,
                retry,
            ))
        },
        PageLoad::Refused(refusal) => {
            let ask = button(
                Ctx { t, size, send },
                "inbox-ask",
                crate::governance::ASK_ACCESS,
                ButtonKind::Secondary,
                NotificationIntent::AskForAccess,
            );
            body.child(refused(t, "inbox-refused", refusal, size, ask))
        },
        PageLoad::Offline | PageLoad::Ready | PageLoad::Empty => {
            body.children(content(t, model, size, send))
        },
        PageLoad::Stale { since, cause } => body
            .child(stale_line(t, "inbox-stale", *since, cause, size))
            .children(content(t, model, size, send)),
    };
    // Why: the page is drawn unfilled so it sits on the pane's material, and
    // may shrink to the pane's narrowest width.
    col()
        .key(INBOX_KEY)
        .w_full()
        .min_w(s.none)
        .h_full()
        .py(s.lg)
        .child(crate::look::column("inbox-column", body))
}
