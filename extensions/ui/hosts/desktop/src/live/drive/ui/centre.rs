//! The open document where the Drive holds the centre column: its tabs,
//! Share and page there, and its drawer with the changes proposed to it as
//! the working pane's body.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col};
use systemprompt_ui_views::drive::proposals;
use systemprompt_ui_views::drive::workspace::drive_workspace_side;
use systemprompt_ui_views::frame::SizeClass;

use super::super::super::destinations::drive;
use super::super::super::{LiveApp, work};
use super::draw::{WORKSPACE_HOST, head, parts, sheet};
use super::pane::Seat;
use super::workspace::document;

// Why: none while the Drive's centre shows its browser.
#[must_use]
pub fn document_centre(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> Option<El> {
    let open = work::centre::document(app)?;
    let at = (&open.id, open.name.as_str());
    Some(
        col()
            .key("drive-centre-document")
            .w_full()
            .h_full()
            .min_h(t.layout.space.none)
            .gap(t.layout.space.sm)
            .child(head(app, t, at, size, layer))
            .child(sheet(app, t, at, (size, Seat::Centre), layer)),
    )
}

#[must_use]
pub fn document_side(app: &LiveApp, t: &'static Tokens, (id, size): (&str, SizeClass)) -> El {
    let Ok(doc_id) = DocumentId::try_new(id.to_owned()) else {
        return col();
    };
    let name = app
        .drive
        .open
        .as_ref()
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let cards = app
        .work
        .proposals
        .get(id)
        .map_or(&[][..], |held| held.cards.as_slice());
    let doc = document(app, &doc_id, &name);
    let mut body = col()
        .key("work-document-side")
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm);
    if !cards.is_empty() {
        body = body.child(proposals(t, id, cards, (size, app.locale), drive::intent));
    }
    body.child(drive_workspace_side(
        t,
        &doc,
        parts(app, size),
        WORKSPACE_HOST,
    ))
}
