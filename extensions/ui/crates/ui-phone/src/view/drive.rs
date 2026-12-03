//! The Drive on the phone: the section's pages drawn by the shared view at
//! the phone's size class, each press sent to the section through the
//! phone's port. The list is the root page and an open document is pushed
//! over it; what the section opens over a page is a bottom sheet on the
//! overlay layer, and what destroys something is a confirmation there.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::drive::DriveIntent;
use systemprompt_ui_views::drive::section::{
    DriveSlots, DriveWords as W, Over, drive_over, drive_section_page, drive_section_root,
};

use super::overlay::{Confirm, Sheet};
use super::{Ctx, states};
use crate::route::Screen;
use crate::state::PhoneState;

fn send(s: &mut PhoneState, intent: DriveIntent) {
    s.drive_intent(intent);
}

fn close(s: &mut PhoneState) {
    send(s, DriveIntent::CloseSheet);
}

// Why: The bar's title for one of the Drive's pages.
pub(super) fn title(s: &PhoneState, screen: &Screen) -> String {
    let open = s
        .drive
        .reader
        .as_ref()
        .filter(|_| matches!(screen, Screen::Document(_)));
    open.map_or_else(
        || W::Title.text(s.locale).to_owned(),
        |reader| reader.name.clone(),
    )
}

// Why: what the section has open, presented the phone's way.
fn over(c: &Ctx<'_>, s: &PhoneState) {
    match drive_over::<PhoneState>(c.t, &s.drive, (c.size, send)) {
        None => {},
        Some(Over::Sheet(view)) => {
            let mut sheet = Sheet::new(view.key, view.title, close);
            for child in view.children {
                sheet = sheet.child(child);
            }
            c.overlay.sheet(c, s, sheet);
        },
        Some(Over::Confirm(ask)) => {
            let yes = ask.yes;
            c.overlay.confirm(
                c,
                Confirm {
                    key: ask.key,
                    title: ask.title,
                    body: ask.body,
                    cancel: ask.cancel,
                    confirm: ask.confirm,
                    destructive: ask.destructive,
                },
                close,
                move |s: &mut PhoneState| send(s, yes.clone()),
            );
        },
    }
}

fn slots(c: &Ctx<'_>, s: &PhoneState) -> DriveSlots {
    DriveSlots {
        under_title: vec![super::knowledge::entry(c, s)],
        page_frame: None,
    }
}

// Why: The page of one of the Drive's screens. The list under a pushed
// document opens nothing: what the section has open belongs to the page on
// top, which draws it.
pub(super) fn page(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let covered = *screen == Screen::Documents && s.routes.depth() > 1;
    let body = if covered {
        drive_section_root::<PhoneState>(c.t, &s.drive, (c.size, send), slots(c, s))
    } else {
        over(c, s);
        drive_section_page::<PhoneState>(c.t, &s.drive, (c.size, send), slots(c, s))
    };
    states::scroll_page(c, s, "drive", W::Title.text(s.locale), vec![body])
}
