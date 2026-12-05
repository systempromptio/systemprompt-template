//! Approvals on the grouped ground, drawn by the shared views from the
//! section's state.
//!
//! The queue as the root page, one request pushed over it, and the second
//! confirmation of an allow that widens the sandbox as a sheet over the
//! request.

use systemprompt_identifiers::CallId;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, TextEdit};
use systemprompt_ui_sections::approvals::ApprovalsIntent;
use systemprompt_ui_sections::approvals::model::RequestFace;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::approvals::{
    ApprovalsHost, Confirming, confirm_title, queue_cards, request_cards, widening_cards,
};

use super::Ctx;
use super::overlay::Sheet;
use super::states::scroll_page;
use super::words::ShellWords;
use crate::state::PhoneState;

const fn reason(s: &mut PhoneState) -> &mut TextEdit {
    &mut s.approvals.reason
}

const HOST: ApprovalsHost<PhoneState> = ApprovalsHost {
    reason,
    send: PhoneState::approvals_intent,
};

pub(super) fn queue(c: &Ctx<'_>, s: &PhoneState) -> El {
    let cards = queue_cards(c.t, &s.approvals.list(), c.size, HOST.send);
    scroll_page(
        c,
        s,
        "approvals-list",
        ShellWords::Approvals.text(c.locale),
        cards,
    )
}

pub(super) fn request(c: &Ctx<'_>, s: &PhoneState, id: &CallId) -> El {
    let model = s.approvals.request(&RowRef(id.to_string()));
    if let RequestFace::Waiting(waiting) = &model.face
        && waiting.confirming
    {
        let sheet = Sheet::new("widening", confirm_title(model.locale), |s| {
            s.approvals_intent(ApprovalsIntent::CancelWiden);
        });
        let sheet = widening_cards(c.t, waiting, (c.size, model.locale), HOST.send)
            .into_iter()
            .fold(sheet, Sheet::child);
        c.overlay.sheet(c, s, sheet);
    }
    let cards = request_cards(
        c.t,
        &model,
        &s.approvals.reason,
        c.size,
        (HOST, Confirming::Host),
    );
    let title = ShellWords::Request.text(s.locale);
    scroll_page(c, s, "approval-card", title, cards)
}
