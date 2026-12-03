//! The toasts on screen: a stack at the foot of the window, clear of the
//! home indicator and the keyboard, each closed by its own button or its
//! timeout. Their arrival is announced politely.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::toast::Toast;

use super::super::Ctx;
use super::super::words::ShellWords;
use crate::state::PhoneState;

pub const TOASTS_KEY: &str = "toasts";

pub(super) fn region(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let shown = s.overlay.toasts.shown();
    if shown.is_empty() {
        return None;
    }
    let sp = &c.t.layout.space;
    let toasts = shown.iter().map(|queued| {
        let id = queued.id;
        let toast = Toast::new(
            format!("toast-{id}"),
            queued.spec.tone,
            queued.spec.title.clone(),
        )
        .on_close(move |s: &mut PhoneState| {
            s.overlay.toasts.dismiss(id);
        });
        match &queued.spec.description {
            Some(description) => toast.description(description.clone()),
            None => toast,
        }
        .build(c.t)
    });
    Some(
        col()
            .key(TOASTS_KEY)
            .role("region")
            .label(ShellWords::Notices.text(s.locale))
            .pin(
                Some(sp.md),
                None,
                Some(sp.md),
                Some(c.insets.lift() + sp.md),
            )
            .gap(sp.sm)
            .items_center()
            .live_region(LiveRegion::Polite)
            .children(toasts),
    )
}
