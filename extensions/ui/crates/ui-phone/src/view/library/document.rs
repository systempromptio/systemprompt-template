//! One document: its path, its body as paragraphs, its comments each with
//! resolve or reopen (in flight while the instance settles it), and the
//! comment box.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, TextStyle, col, row, text};
use systemprompt_ui_components::{focus, grouped, motion};

use super::super::Ctx;
use super::super::states::{Empty, carded, grouped_page};
use crate::clock::absolute;
use crate::model::{CommentLine, DocumentModel};
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

fn comment(c: &Ctx<'_>, item: &CommentLine, settling: bool) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let when = item.at.map_or_else(String::new, absolute);
    let state = if item.resolved { ", resolved" } else { "" };
    let words = format!("{} wrote, {when}{state}: {}", item.author, item.body);
    let (key, label) = if item.resolved {
        (format!("reopen-{}", item.id), "Reopen")
    } else {
        (format!("resolve-{}", item.id), "Resolve")
    };
    let id = item.id.clone();
    let settle = settle_action(c, key, label, settling)
        .on_press(move |s: &mut PhoneState| s.settle_comment(id.clone()));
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
                .color(if item.resolved {
                    t.phone.text_tertiary
                } else {
                    t.phone.text
                })
                .wrap()
                .a11y_hidden(),
        )
        .child(row().key("comment-actions").w_full().child(settle))
}

// Why: resolve and reopen read as an action by the weight a chosen
// segment takes, in the body ink because the signal ink falls under the
// text contrast floor on the card in light. They start at the comment's
// own text edge, with the full touch height; while the instance settles it the
// words dim and it is busy.
fn settle_action(c: &Ctx<'_>, key: String, label: &str, settling: bool) -> El {
    let t = c.t;
    let font = TextStyle {
        weight: t.headings.title.weight,
        ..t.kit.ty.ui
    };
    let ink = if settling {
        t.phone.text_tertiary
    } else {
        t.phone.text
    };
    let action = row()
        .key(key)
        .role("button")
        .label(label)
        .min_h(c.size.hit_target(t))
        .min_w(c.size.hit_target(t))
        .center_y()
        .focusable(!settling)
        .disabled(settling)
        .busy(settling)
        .child(text(label).font(font).color(ink).a11y_hidden());
    motion::pressable(t, focus::ring(t, action))
}

fn body(c: &Ctx<'_>, model: &DocumentModel) -> Vec<El> {
    let t = c.t;
    let mut out = Vec::new();
    if let Some(why) = &model.body_fault {
        out.push(
            InlineNotice::new("body-fault", why.clone())
                .size_class(c.size)
                .action("Try again", |s: &mut PhoneState| {
                    let id = s.document.id.clone();
                    s.send(Intent::Refresh(Screen::Document(id)));
                })
                .build(t),
        );
    }
    if !model.body.is_empty() {
        out.push(
            col()
                .key("doc-body")
                .role("group")
                .label(model.name.clone())
                .w_full()
                .px(t.layout.space.md)
                .gap(t.layout.space.sm)
                .children(model.body.iter().enumerate().map(|(index, paragraph)| {
                    text(paragraph.clone())
                        .key(format!("para-{index}"))
                        .font(t.kit.ty.body)
                        .color(t.phone.text)
                        .wrap()
                })),
        );
    }
    out
}

pub(crate) fn document(c: &Ctx<'_>, s: &PhoneState) -> El {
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
    if model.phase.shows_rows() {
        children.extend(body(c, model));
    }
    let comments = model
        .comments
        .iter()
        .map(|item| comment(c, item, model.settling.contains(&item.id)))
        .collect();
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
    if let Some(why) = &model.settle_fault {
        children.push(
            InlineNotice::new("settle-refused", why.clone())
                .size_class(c.size)
                .build(t),
        );
    }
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
    children.push(super::super::touch(
        ButtonProps::new("post-comment", "Post")
            .size(super::super::control(c.size))
            .kind(ButtonKind::Primary)
            .busy(model.commenting)
            .disabled(model.commenting)
            .view(t, PhoneState::post_comment),
        c,
    ));
    grouped_page(c, s, "document", "Document", children)
}
