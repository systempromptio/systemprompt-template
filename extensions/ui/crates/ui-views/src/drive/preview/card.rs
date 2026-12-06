//! A file the inspector has no body for (an image, a PDF, any other file):
//! a centred raised card with its glyph, name, type and size lines, and the
//! action that opens it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::Surface;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row};
use systemprompt_ui_components::typography;

use super::super::model::DrivePreview;
use super::super::row::{glyph, target};
use super::super::strings::DrivePageWords as W;
use super::super::{Dispatch, DriveIntent};
use crate::look;

// Why: the card is a file's card, not a page: about this wide however wide
// the inspector is dragged.
const CARD: f32 = 360.0;

pub(super) fn open_button<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    (kind, size): (ButtonKind, SizeClass),
    send: Dispatch<S>,
) -> El {
    let id = preview.id.clone();
    ButtonProps::new("preview-open", W::OpenInBrowser.text(preview.locale))
        .kind(kind)
        .view(t, move |state: &mut S| {
            send(state, DriveIntent::OpenInBrowser(id.clone()));
        })
        .min_h(look::control_height(t, size).max(target(t, size)))
}

pub(super) fn card<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (k, s) = (&t.kit, &t.layout.space);
    let mut inner = col()
        .w_full()
        .padding(s.lg)
        .gap(s.xs)
        .items_center()
        .child(
            icon(glyph(preview.kind, false), t.icons.lg)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            typography::item_title(t, size, preview.name.clone())
                .key("preview-card-name")
                .wrap()
                .max_lines(2),
        );
    for (i, (name, value)) in preview.facts.iter().enumerate() {
        inner = inner.child(
            typography::meta(t, size, format!("{name}: {value}")).key(format!("detail-{i}")),
        );
    }
    let inner = inner
        .child(typography::meta(t, size, W::NoBody.text(preview.locale)).wrap())
        .child(row().pt(s.sm).gap(s.xs).child(open_button(
            t,
            preview,
            (ButtonKind::Primary, size),
            send,
        )));
    let card = Surface::new("preview-none")
        .label(preview.name.clone())
        .child(inner)
        .build(t)
        .w_full()
        .max_w(CARD);
    row()
        .key("preview-card")
        .w_full()
        .py(s.lg)
        .center()
        .child(card)
}
