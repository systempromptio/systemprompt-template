//! Approvals drawn from its section: the queue, or the request the section
//! holds open with its answers, each press sent back through the section's
//! port.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_sections::approvals::{ApprovalsPort, ApprovalsState};
use systemprompt_ui_sections::row::RowRef;

use super::request::{Confirming, request_cards};
use super::strings::{ApprovalWords as W, word};
use super::view::approvals;
use super::{ApprovalsHost, ApprovalsIntent, Dispatch};

fn reason<P: ApprovalsPort>(port: &mut P) -> &mut TextEdit {
    &mut port.approvals().reason
}

fn request<P: ApprovalsPort + 'static>(
    t: &Tokens,
    state: &ApprovalsState,
    call: &RowRef,
    (size, send): (SizeClass, Dispatch<P>),
) -> El {
    let host = ApprovalsHost {
        reason: reason::<P>,
        send,
    };
    let back = ButtonProps::new("approvals-back", word(state.locale, W::Approvals))
        .kind(ButtonKind::Ghost)
        .glyph(&glyphs::CHEVRON_LEFT)
        .view(t, move |s: &mut P| send(s, ApprovalsIntent::Close))
        .min_h(crate::frame::hit_target(t, size));
    let cards = request_cards(
        t,
        &state.request(call),
        &state.reason,
        size,
        (host, Confirming::Inline),
    );
    let body = col()
        .key("approvals-request-body")
        .w_full()
        .gap(t.layout.space.md)
        .child(back)
        .children(cards);
    col()
        .key("approvals-request")
        .w_full()
        .h_full()
        .py(t.layout.space.lg)
        .fill(surface::fill(t, Elevation::Flat))
        .child(crate::look::column("approvals-request-column", body))
}

// Why: `send` is how a press reaches the section: its own `dispatch`
// unless the host wraps it.
pub fn approvals_page<P: ApprovalsPort + 'static>(
    t: &Tokens,
    state: &ApprovalsState,
    size: SizeClass,
    send: Dispatch<P>,
) -> El {
    state.opened.as_ref().map_or_else(
        || approvals(t, &state.list(), size, send),
        |call| request(t, state, call, (size, send)),
    )
}
