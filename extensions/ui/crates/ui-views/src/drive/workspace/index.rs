//! The document's index beside it: its headings to three levels from the
//! top one, the one being read marked, each a press that goes there.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{Send, WorkspaceIntent};
use crate::drive::touch_target;
use crate::look;

const INDEX_KEY: &str = "workspace-index";

// Why: the index shows three levels under the document's top one, as
// dynapps' does; deeper headings sit at the third.
const DEPTH: u8 = 3;

// Why: the index takes this share of the main pane, the rest is the page.
const SHARE: f32 = 0.25;

pub(super) fn index<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    let top = doc.outline.iter().map(|h| h.level).min().unwrap_or(1);
    let items = doc.outline.iter().enumerate().map(|(i, h)| {
        let depth = (h.level.saturating_sub(top) + 1).min(DEPTH);
        let reading = doc.reading == Some(i);
        let kind = if reading {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        let id = h.id.clone();
        let button = ButtonProps::new(format!("heading-{}", h.id.as_str()), h.text.clone())
            .kind(kind)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| {
                send(state, WorkspaceIntent::GoToHeading(id.clone()));
            })
            .min_h(look::control_height(t, size).max(touch_target(t, size)));
        row()
            .role("listitem")
            .w_full()
            .pl(s.sm * f32::from(depth - 1))
            .child(button)
    });
    col()
        .key(INDEX_KEY)
        .role("navigation")
        .label(W::Outline.text(doc.locale))
        .w_frac(SHARE)
        .h_full()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .px(s.sm)
        .gap(s.xxs)
        .child(
            typography::item_title(t, size, W::Outline.text(doc.locale))
                .role("heading")
                .level(2),
        )
        .child(
            col()
                .role("list")
                .label(W::Outline.text(doc.locale))
                .w_full()
                .children(items),
        )
}
