//! The inbox, the documents and one document, and the preferences.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography::{body, meta, section_title};

use super::Ctx;
use super::states::{Empty, listed, page};
use crate::clock::{absolute, relative};
use crate::model::ThemeWord;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

/// The inbox, newest first, unread marked.
pub fn inbox(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.inbox;
    let rows = model
        .rows
        .iter()
        .map(|item| {
            let id = item.id.clone();
            let state = if item.unread { "unread" } else { "read" };
            let words = format!(
                "{}, {}, {state}, {}",
                item.title,
                item.body,
                absolute(item.at)
            );
            let mut entry = ListRow::new(format!("note-{}", item.id), item.title.clone())
                .subtitle(item.body.clone())
                .meta(relative(c.now, item.at))
                .tall()
                .on_press(move |s: &mut PhoneState| s.open_notification(id.clone()));
            if item.unread {
                entry = entry.trailing(Chip::new("new", "New").tone(ChipTone::Info).build(c.t));
            }
            entry
                .build(c.t)
                .role("button")
                .min_h(c.size.hit_target(c.t))
                .label(words)
        })
        .collect();
    let empty = Empty {
        what: "the inbox",
        title: "You are all caught up",
        next: "Mentions, results and requests for you appear here.",
    };
    let mut children = Vec::new();
    if model.unread > 0 {
        children.push(super::touch(
            ButtonProps::new("mark-all-read", "Mark all as read")
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, |s: &mut PhoneState| s.send(Intent::MarkAllRead)),
            c,
        ));
    }
    if let Some(why) = &model.fault {
        children.push(
            InlineNotice::new("inbox-fault", why.clone())
                .size_class(c.size)
                .build(c.t),
        );
    }
    children.extend(listed(c, &model.phase, rows, &empty, &Screen::Inbox));
    page(c, "inbox-list", "Inbox", children)
}

/// The documents: folders first, then documents.
pub fn documents(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.documents;
    let rows = model
        .rows
        .iter()
        .map(|item| {
            let kind = if item.folder { "Folder" } else { "Document" };
            let mut entry =
                ListRow::new(format!("doc-{}", item.id), item.name.clone()).subtitle(kind);
            if let Some(at) = item.updated_at {
                entry = entry.meta(relative(c.now, at));
            }
            if !item.folder {
                let id = item.id.clone();
                entry = entry.on_press(move |s: &mut PhoneState| s.open_document(id.clone()));
            }
            let words = item.updated_at.map_or_else(
                || format!("{}, {kind}", item.name),
                |at| format!("{}, {kind}, updated {}", item.name, absolute(at)),
            );
            entry
                .build(c.t)
                .role("button")
                .min_h(c.size.hit_target(c.t))
                .label(words)
        })
        .collect();
    let empty = Empty {
        what: "documents",
        title: "No documents yet",
        next: "Documents shared with you appear here.",
    };
    page(
        c,
        "documents-list",
        "Documents",
        listed(c, &model.phase, rows, &empty, &Screen::Documents),
    )
}

/// One document with its comments and the comment composer.
pub fn document(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.document;
    let mut children = Vec::new();
    if let Some(path) = &model.path {
        children.push(meta(c.t, c.size, path.clone()).key("doc-path"));
    }
    let comments = model
        .comments
        .iter()
        .map(|comment| {
            let when = comment.at.map_or_else(String::new, absolute);
            let words = format!("{} wrote, {when}: {}", comment.author, comment.body);
            col()
                .key(format!("comment-{}", comment.id))
                .w_full()
                .label(words)
                .child(meta(c.t, c.size, comment.author.clone()).a11y_hidden())
                .child(body(c.t, c.size, comment.body.clone()).wrap().a11y_hidden())
        })
        .collect();
    let empty = Empty {
        what: "the document",
        title: "No comments yet",
        next: "Write the first one below.",
    };
    children.push(section_title(c.t, c.size, "Comments").key("comments-heading"));
    children.extend(listed(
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
            .build(c.t),
        );
    }
    children.push(
        TextFieldProps::new("comment", "Comment")
            .placeholder("Add a comment")
            .view(c.t, &s.comment, |s: &mut PhoneState| &mut s.comment),
    );
    children.push(super::touch(
        ButtonProps::new("post-comment", "Post")
            .size(super::control(c.size))
            .kind(ButtonKind::Primary)
            .busy(model.commenting)
            .disabled(model.commenting)
            .view(c.t, PhoneState::post_comment),
        c,
    ));
    page(c, "document", "Document", children)
}

/// The preferences: the scheme, notifications, what this app is, sign-out.
pub fn preferences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.preferences;
    let sp = &c.t.layout.space;
    let themes = ThemeWord::ALL.into_iter().map(|theme| {
        Chip::new(
            format!("theme-{}", theme.label().to_lowercase()),
            theme.label(),
        )
        .selected(model.theme == theme)
        .size_class(c.size)
        .on_press(move |s: &mut PhoneState| s.set_theme(theme))
        .build(c.t)
    });
    let on = model.notifications;
    let mut children = vec![
        section_title(c.t, c.size, "Appearance").key("appearance-heading"),
        row().key("themes").gap(sp.xs).flex_wrap().children(themes),
        section_title(c.t, c.size, "Notifications").key("notifications-heading"),
        Chip::new(
            "notifications",
            if on {
                "Notifications on"
            } else {
                "Notifications off"
            },
        )
        .selected(on)
        .size_class(c.size)
        .on_press(move |s: &mut PhoneState| s.send(Intent::SetNotifications(!on)))
        .build(c.t),
    ];
    if model.save_failed {
        children.push(
            InlineNotice::new(
                "save-failed",
                "That setting could not be kept on this phone.",
            )
            .size_class(c.size)
            .build(c.t),
        );
    }
    children.push(section_title(c.t, c.size, "About").key("about-heading"));
    children.push(meta(c.t, c.size, format!("Instance: {}", model.instance)).key("about-instance"));
    children.push(meta(c.t, c.size, format!("Version: {}", model.version)).key("about-version"));
    children.push(super::touch(
        ButtonProps::new("sign-out", "Sign out")
            .size(super::control(c.size))
            .kind(ButtonKind::Danger)
            .busy(model.signing_out)
            .disabled(model.signing_out)
            .view(c.t, |s: &mut PhoneState| s.send(Intent::SignOut)),
        c,
    ));
    page(c, "preferences", "Settings", children)
}
