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
use super::{ApprovalsIntent, ApprovalsModel, Dispatch, WaitingApproval, strings};
use crate::governance::{
    Failure, PageLoad, failed, muted_line, refused, skeleton_rows, stale_line, touch_height,
    two_line_height,
};

pub const APPROVALS_KEY: &str = "approvals";
pub const APPROVALS_HEADING: &str = "approvals-heading";

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 5;

fn retry<S: 'static>(t: &Tokens, key: &str, size: SizeClass, send: Dispatch<S>) -> El {
    ButtonProps::new(key.to_owned(), strings::RETRY)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(state, ApprovalsIntent::Refresh);
        })
        .min_h(touch_height(t, size))
}

fn header(t: &Tokens, size: SizeClass) -> El {
    row()
        .key("approvals-header")
        .w_full()
        .min_h(touch_height(t, size))
        .center_y()
        .child(
            typography::section_title(t, size, strings::APPROVALS)
                .key(APPROVALS_HEADING)
                .role("heading")
                .label(strings::APPROVALS)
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
    if model.waiting.is_empty() && model.recent.is_empty() {
        return vec![muted_line(t, "approvals-empty", strings::EMPTY, size)];
    }
    let mut out = Vec::new();
    if !model.waiting.is_empty() {
        let mut waiting: Vec<&WaitingApproval> = model.waiting.iter().collect();
        waiting.sort_by_key(|request| request.lapses_in_ms);
        let rows = waiting
            .into_iter()
            .map(|request| waiting_row(t, request, size, send))
            .collect();
        out.push(section(t, "approvals-waiting", strings::WAITING, rows));
    }
    if !model.recent.is_empty() {
        let rows = model
            .recent
            .iter()
            .map(|decided| recent_row(t, decided, size, send))
            .collect();
        out.push(section(t, "approvals-recent", strings::RECENT, rows));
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
    let body = col()
        .key("approvals-body")
        .role("region")
        .label(strings::LIST)
        .w_full()
        .gap(s.md)
        .child(header(t, size));
    let body = match &model.load {
        PageLoad::Loading => body.child(skeleton_rows(
            t,
            "approvals-loading",
            SKELETON_ROWS,
            two_line_height(t, size),
            t.kit.c.layer_01,
        )),
        PageLoad::Failed { cause } => body.child(failed(
            t,
            &Failure {
                key: "approvals-failed",
                title: strings::UNAVAILABLE,
                cause,
            },
            size,
            retry(t, "approvals-retry", size, send),
        )),
        PageLoad::Refused(refusal) => body.child(refused(
            t,
            "approvals-refused",
            refusal,
            size,
            retry(t, "approvals-retry", size, send),
        )),
        PageLoad::Stale { since, cause } => body
            .child(stale_line(t, "approvals-stale", *since, cause, size))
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
