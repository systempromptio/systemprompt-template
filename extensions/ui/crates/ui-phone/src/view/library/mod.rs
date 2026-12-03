//! The inbox (with its line about notifications on this phone), the
//! documents by folder and page, and one document on the grouped ground,
//! and the preferences as grouped sections. A row whose action is in flight
//! says so.

mod document;
mod drive;
mod preferences;
mod push;

pub(super) use document::document;
pub(crate) use drive::not_offered;
pub(super) use drive::{library, library_title, reader, reader_title};
pub use preferences::SHEET_KEY;
pub(super) use preferences::{open_settings_sheet, preferences, setting};

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::Ctx;
use super::nav::glyph_box;
use super::states::{Empty, carded, scroll_page};
use crate::clock::{absolute, relative};
use crate::model::{InboxRow, ListPhase, PushLine};
use crate::route::Screen;
use crate::state::PhoneState;

fn note_row(c: &Ctx<'_>, item: &InboxRow, marking: bool) -> El {
    let id = item.id.clone();
    let state = if item.unread { "unread" } else { "read" };
    let words = format!(
        "{}, {}, {state}, {}",
        item.title,
        item.body,
        absolute(item.at)
    );
    let mut entry = GroupedRow::new(format!("note-{}", item.id), item.title.clone())
        .subtitle(item.body.clone())
        .meta(relative(c.now, item.at))
        .label(words);
    if marking {
        entry = entry.trailing(grouped::mark(
            c.t,
            "marking",
            "Marking as read",
            c.t.phone.text_tertiary,
            true,
        ));
    } else if item.unread {
        entry = entry.trailing(grouped::mark(c.t, "new", "New", c.t.phone.signal, false));
    }
    entry
        .on_press(move |s: &mut PhoneState| s.open_notification(id.clone()))
        .build(c.t)
}

pub(super) fn inbox(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.inbox;
    let rows = model
        .rows
        .iter()
        .map(|item| note_row(c, item, model.marking.contains(&item.id)))
        .collect();
    let empty = Empty {
        what: "the inbox",
        title: "You are all caught up.",
        next: "Mentions, results and requests for you appear here.",
        leading: None,
    };
    let mut children = Vec::new();
    if let Some(line) = PushLine::of(s.push_permission, &model.push) {
        children.push(push::line(c, &line));
    }
    if let Some(why) = &model.fault {
        children.push(
            InlineNotice::new("inbox-fault", why.clone())
                .size_class(c.size)
                .build(c.t),
        );
    }
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Inbox));
    scroll_page(c, s, "inbox-list", "Inbox", children)
}

// Why: the Library's way in from the Documents page.
fn library_entry(c: &Ctx<'_>, s: &PhoneState) -> El {
    super::touch(
        ButtonProps::new("open-library", library_title(s))
            .size(super::control(c.size))
            .kind(ButtonKind::Secondary)
            .view(c.t, PhoneState::library_enter),
        c,
    )
}

pub(super) fn documents(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.documents;
    let rows = model
        .rows
        .iter()
        .map(|item| {
            let (kind, glyph) = if item.folder {
                ("Folder", &kit_glyphs::FOLDER)
            } else {
                ("Document", &kit_glyphs::FILE_TEXT)
            };
            let words = item.updated_at.map_or_else(
                || format!("{}, {kind}", item.name),
                |at| format!("{}, {kind}, updated {}", item.name, absolute(at)),
            );
            let mut entry = GroupedRow::new(format!("doc-{}", item.id), item.name.clone())
                .subtitle(kind)
                .leading(glyph_box(c, glyph))
                .label(words);
            if let Some(at) = item.updated_at {
                entry = entry.meta(relative(c.now, at));
            }
            let id = item.id.clone();
            entry = if item.folder {
                let name = item.name.clone();
                entry
                    .chevron()
                    .on_press(move |s: &mut PhoneState| s.open_folder(id.clone(), name.clone()))
            } else {
                entry
                    .chevron()
                    .on_press(move |s: &mut PhoneState| s.open_document(id.clone()))
            };
            entry.build(c.t)
        })
        .collect();
    let empty = Empty {
        what: "documents",
        title: "No documents yet.",
        next: "Documents shared with you appear here.",
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut children = vec![library_entry(c, s), super::knowledge::entry(c, s)];
    if let Some((_, name)) = s.folders.last() {
        let above = s
            .folders
            .iter()
            .rev()
            .nth(1)
            .map_or("Documents", |(_, name)| name.as_str());
        children.push(super::touch(
            ButtonProps::new("folder-up", format!("Back to {above}"))
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .glyph(&systemprompt_ui_components::glyphs::CHEVRON_LEFT)
                .view(c.t, |s: &mut PhoneState| {
                    s.folder_up();
                }),
            c,
        ));
        children.push(grouped::section_label(c.t, "folder-heading", name.clone()));
    }
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Documents));
    if model.more && model.phase.shows_rows() {
        children.push(super::touch(
            ButtonProps::new("more-documents", "Show more")
                .size(super::control(c.size))
                .kind(ButtonKind::Secondary)
                .busy(model.phase == ListPhase::Waiting)
                .view(c.t, PhoneState::more_documents),
            c,
        ));
    }
    scroll_page(c, s, "documents-list", "Documents", children)
}
