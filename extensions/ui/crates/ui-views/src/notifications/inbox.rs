//! The inbox page: a heading with the rolling unread count and Mark all
//! read, then the notices grouped under their day, newest first. Loading is
//! skeleton rows at the row's own height; empty, failed, offline and a
//! refusal by policy each say why and what to do.

use systemprompt_harness::client::screen::sidebar::DayBucket;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::{RollingText, glyphs};
use systemprompt_ui_components::typography::{self, TextRole};

use super::row::notice_row;
use super::{Dispatch, InboxModel, Notice, NotificationIntent, strings};
use crate::governance::{
    Failure, PageLoad, failed, refused, skeleton_rows, touch_height, two_line_height,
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
    let k = &t.kit;
    let s = &t.layout.space;
    let count = strings::unread(model.unread, model.capped);
    // Why: the count and Mark all read speak for a list that has arrived;
    // while it loads, fails or is refused they would state a guess.
    let known = matches!(model.load, PageLoad::Ready | PageLoad::Offline);
    let mut bar = row()
        .key("inbox-header")
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            typography::page_title(t, size, strings::INBOX)
                .key(INBOX_HEADING)
                .role("heading")
                .label(strings::INBOX)
                .level(1)
                .focusable(true),
        )
        .children(known.then(|| {
            col()
                .key("inbox-count")
                .role("status")
                .label(count.clone())
                .live_region(LiveRegion::Polite)
                .child(
                    RollingText::new("inbox-count-words", count)
                        .font(TextRole::Meta.style(t, size))
                        .color(k.c.text_muted)
                        .spring(t.motion.control)
                        .build(k)
                        .a11y_hidden(),
                )
        }))
        .child(row().grow(1.0));
    if known && model.unread > 0 {
        bar = bar.child(button(
            Ctx { t, size, send },
            "mark-all",
            strings::MARK_ALL,
            ButtonKind::Ghost,
            NotificationIntent::MarkAllRead,
        ));
    }
    bar
}

fn groups<S: 'static>(
    t: &Tokens,
    notices: &[Notice],
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out: Vec<(DayBucket, Vec<El>)> = Vec::new();
    for notice in notices {
        let el = notice_row(t, notice, size, send);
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
    if model.notices.is_empty() {
        let check = button(
            Ctx { t, size, send },
            "inbox-check",
            strings::CHECK,
            ButtonKind::Primary,
            NotificationIntent::Refresh,
        );
        return vec![
            EmptyState::new("inbox-empty", strings::EMPTY)
                .icon(&glyphs::CHECK)
                .description(strings::EMPTY_NEXT)
                .action(check)
                .build(t),
        ];
    }
    let mut out = groups(t, &model.notices, size, send);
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
        .child(header(t, model, size, send));
    body = match &model.load {
        PageLoad::Loading => body.child(skeleton_rows(
            t,
            "inbox-loading",
            SKELETON_ROWS,
            two_line_height(t, size) + t.layout.space.sm * 2.0,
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
        PageLoad::Offline | PageLoad::Ready => body.children(content(t, model, size, send)),
    };
    // Why: the page fades as it leaves for the subject a row opened, so the
    // row's title flies over a page that is going rather than a gap.
    let page = col()
        .key(INBOX_KEY)
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column("inbox-column", body));
    motion::reflow(t, page)
}
