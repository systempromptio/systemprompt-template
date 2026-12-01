//! The inbox, the documents and one document on the grouped ground, and
//! the preferences as grouped sections.

mod preferences;

pub use preferences::preferences;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::Ctx;
use super::nav::glyph_box;
use super::states::{Empty, carded, grouped_page};
use crate::clock::{absolute, relative};
use crate::model::InboxRow;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

fn note_row(c: &Ctx<'_>, item: &InboxRow) -> El {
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
    if item.unread {
        entry = entry.trailing(grouped::mark(c.t, "new", "New", c.t.phone.signal, false));
    }
    entry
        .on_press(move |s: &mut PhoneState| s.open_notification(id.clone()))
        .build(c.t)
}

/// The list's header: how many are unread, leading, and Mark all as read as
/// its trailing action.
fn unread_header(c: &Ctx<'_>, unread: u32) -> El {
    let t = c.t;
    let words = if unread == 1 {
        "1 unread".to_owned()
    } else {
        format!("{unread} unread")
    };
    row()
        .key("inbox-header")
        .w_full()
        .center_y()
        .gap(t.layout.space.sm)
        .child(
            grouped::section_label(t, "unread-heading", words)
                .grow(1.0)
                .shrink(),
        )
        .child(super::touch(
            ButtonProps::new("mark-all-read", "Mark all as read")
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(t, |s: &mut PhoneState| s.send(Intent::MarkAllRead)),
            c,
        ))
}

pub fn inbox(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.inbox;
    let rows = model.rows.iter().map(|item| note_row(c, item)).collect();
    let empty = Empty {
        what: "the inbox",
        title: "You are all caught up.",
        next: "Mentions, results and requests for you appear here.",
        leading: None,
    };
    let mut children = Vec::new();
    if model.unread > 0 && model.phase.shows_rows() {
        children.push(unread_header(c, model.unread));
    }
    if let Some(why) = &model.fault {
        children.push(
            InlineNotice::new("inbox-fault", why.clone())
                .size_class(c.size)
                .build(c.t),
        );
    }
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Inbox));
    grouped_page(c, s, "inbox-list", "Inbox", children)
}

pub fn documents(c: &Ctx<'_>, s: &PhoneState) -> El {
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
                entry
                    .chevron()
                    .on_press(move |s: &mut PhoneState| s.open_folder(Some(id.clone())))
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
    let mut children = Vec::new();
    if model.folder.is_some() {
        children.push(
            GroupedCard::new(
                "documents-up",
                grouped::inset(c.t, Some(Avatar::default_side(c.t))),
            )
            .rows([GroupedRow::new("documents-top", "All documents")
                .leading(glyph_box(c, &glyphs::CHEVRON_LEFT))
                .label("Back to all documents")
                .on_press(|s: &mut PhoneState| s.open_folder(None))
                .build(c.t)])
            .build(c.t),
        );
    }
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Documents));
    grouped_page(c, s, "documents-list", "Documents", children)
}

fn comment(c: &Ctx<'_>, item: &crate::model::CommentLine) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let when = item.at.map_or_else(String::new, absolute);
    let words = format!("{} wrote, {when}: {}", item.author, item.body);
    col()
        .key(format!("comment-{}", item.id))
        .w_full()
        .px(sp.md)
        .py(sp.sm)
        .gap(sp.xxs)
        .label(words)
        .child(
            text(item.author.clone())
                .font(t.kit.ty.text_small_medium)
                .color(t.phone.text_tertiary)
                .a11y_hidden(),
        )
        .child(
            text(item.body.clone())
                .font(t.kit.ty.ui)
                .color(t.phone.text)
                .wrap()
                .a11y_hidden(),
        )
}

pub fn document(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.document;
    let t = c.t;
    let mut children = Vec::new();
    if let Some(path) = &model.path {
        children.push(
            text(path.clone())
                .key("doc-path")
                .font(t.kit.ty.text_small)
                .color(t.phone.text_tertiary)
                .px(t.layout.space.md),
        );
    }
    let comments = model.comments.iter().map(|item| comment(c, item)).collect();
    let empty = Empty {
        what: "the document",
        title: "No comments yet.",
        next: "Write the first one below.",
        leading: None,
    };
    children.push(grouped::section_label(t, "comments-heading", "Comments"));
    children.extend(carded(
        c,
        &model.phase,
        comments,
        &empty,
        &Screen::Document(model.id.clone()),
    ));
    if let Some(why) = &model.fault {
        children.push(
            Callout::new(
                "comment-refused",
                CalloutTone::Danger,
                "The comment was not posted",
                why.clone(),
            )
            .next_step("Your comment is still in the box below.")
            .size_class(c.size)
            .build(t),
        );
    }
    children.push(
        TextFieldProps::new("comment", "Comment")
            .placeholder("Add a comment")
            .view(t, &s.comment, |s: &mut PhoneState| &mut s.comment),
    );
    children.push(super::touch(
        ButtonProps::new("post-comment", "Post")
            .size(super::control(c.size))
            .kind(ButtonKind::Primary)
            .busy(model.commenting)
            .disabled(model.commenting)
            .view(t, PhoneState::post_comment),
        c,
    ));
    grouped_page(c, s, "document", "Document", children)
}
