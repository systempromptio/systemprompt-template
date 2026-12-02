//! The approvals page drawn: a heading, then by where the read stands
//! skeleton rows, the failure or refusal with Retry, or the two lists (the
//! waiting requests most urgent first, then the recent decisions) with the
//! stale line over them when they are kept after a failed refresh.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::row::{recent_row, waiting_row};
use systemprompt_ui_components::locale::Locale;

use super::strings::{ApprovalWords as W, word};
use super::{ApprovalsIntent, ApprovalsModel, Dispatch, WaitingApproval};
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, refused_in, skeleton_rows_in, stale_line_in,
    touch_height, two_line_height,
};

pub const APPROVALS_KEY: &str = "approvals";
pub const APPROVALS_HEADING: &str = "approvals-heading";

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 5;

fn retry<S: 'static>(
    t: &Tokens,
    key: &str,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    ButtonProps::new(key.to_owned(), word(l, W::Retry))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(state, ApprovalsIntent::Refresh);
        })
        .min_h(touch_height(t, size))
}

fn header(t: &Tokens, size: SizeClass, l: Locale) -> El {
    let title = word(l, W::Approvals);
    row()
        .key("approvals-header")
        .w_full()
        .min_h(touch_height(t, size))
        .center_y()
        .child(
            typography::section_title(t, size, title)
                .key(APPROVALS_HEADING)
                .role("heading")
                .label(title)
                .level(1)
                .focusable(true),
        )
}

fn section(t: &Tokens, key: &str, title: &str, rows: Vec<El>) -> El {
    col()
        .key(key.to_owned())
        .role("list")
        .label(title.to_owned())
        .w_full()
        .child(SectionHeader::new(format!("{key}-title"), title).build(t))
        .children(rows)
}

fn lists<S: 'static>(
    t: &Tokens,
    model: &ApprovalsModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    if model.waiting.is_empty() && model.recent.is_empty() {
        return vec![muted_line(t, "approvals-empty", word(l, W::Empty), size)];
    }
    let mut out = Vec::new();
    if !model.waiting.is_empty() {
        let mut waiting: Vec<&WaitingApproval> = model.waiting.iter().collect();
        waiting.sort_by_key(|request| request.lapses_in_ms);
        let rows = waiting
            .into_iter()
            .map(|request| waiting_row(t, request, (size, l), send))
            .collect();
        out.push(section(t, "approvals-waiting", word(l, W::Waiting), rows));
    }
    if !model.recent.is_empty() {
        let rows = model
            .recent
            .iter()
            .map(|decided| recent_row(t, decided, (size, l), send))
            .collect();
        out.push(section(t, "approvals-recent", word(l, W::Recent), rows));
    }
    out
}

pub fn approvals<S: 'static>(
    t: &Tokens,
    model: &ApprovalsModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let l = model.locale;
    let body = col()
        .key("approvals-body")
        .role("region")
        .label(word(l, W::List))
        .w_full()
        .gap(s.md)
        .child(header(t, size, l));
    let body = match &model.load {
        PageLoad::Loading => body.child(skeleton_rows_in(
            t,
            "approvals-loading",
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )),
        PageLoad::Failed { cause } => body.child(failed_in(
            t,
            &Failure {
                key: "approvals-failed",
                title: word(l, W::Unavailable),
                cause,
            },
            size,
            retry(t, "approvals-retry", (size, l), send),
            l,
        )),
        PageLoad::Refused(refusal) => body.child(refused_in(
            t,
            ("approvals-refused", refusal),
            size,
            retry(t, "approvals-retry", (size, l), send),
            l,
        )),
        PageLoad::Stale { since, cause } => body
            .child(stale_line_in(
                t,
                "approvals-stale",
                (*since, cause),
                size,
                l,
            ))
            .children(lists(t, model, size, send)),
        PageLoad::Empty | PageLoad::Offline | PageLoad::Ready => {
            body.children(lists(t, model, size, send))
        },
    };
    col()
        .key(APPROVALS_KEY)
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column("approvals-column", body))
}
