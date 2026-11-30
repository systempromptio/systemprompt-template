//! The open document as the inspector shows it: a header whose glyph and
//! name are the row's, flown here as one matched element and home again on
//! close; the body the model gives (Markdown, plain text, or a plain word
//! that there is none); the document's details; and its revisions, each
//! with who made it and when.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::model::{DrivePreview, PreviewBody, RevisionLine};
use super::row::{entry_key, ident, target};
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub const PREVIEW_KEY: &str = "drive-preview";
pub const PREVIEW_HEADING_KEY: &str = "drive-preview-heading";

// Why: the skeleton's lines stand for the first paragraph a document most
// often opens on.
const BODY_LINES: usize = 4;

#[must_use]
pub fn preview_match(id: &str) -> String {
    format!("drive-doc/{id}")
}

pub fn drive_preview<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let back = entry_key(preview.id.as_str());
    let root = col()
        .key(PREVIEW_KEY)
        .role("document")
        .label(preview.name.clone())
        .w_full()
        .h_full()
        .min_h(s.none)
        // Why: however the preview closes (its button, Escape, the frame's
        // back), focus goes back to the row it opened from.
        .focus_return(back)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if ev.key != Key::Escape {
                return false;
            }
            send(state, DriveIntent::ClosePreview);
            true
        })
        .child(header(t, preview, size, send));
    let body = col()
        .key("preview-scroll")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .px(s.md)
        .pb(s.md)
        .gap(s.lg)
        .child(body::<S>(t, &preview.body))
        .child(details(t, &preview.facts))
        .child(revisions(t, &preview.revisions));
    root.child(body)
}

fn header<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = preview.id.as_str();
    let heading = ident(t, &preview.name, preview.kind, (false, true))
        .key(PREVIEW_HEADING_KEY)
        .role("heading")
        .level(1)
        .label(preview.name.clone())
        .focusable(true)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .matched(preview_match(id))
        .matched_motion(t.motion.morph);
    let open = ButtonProps::new("preview-open", strings::OPEN_IN_BROWSER)
        .kind(ButtonKind::Secondary)
        .view(t, {
            let id = preview.id.clone();
            move |state: &mut S| send(state, DriveIntent::OpenInBrowser(id.clone()))
        })
        .min_h(look::control_height(t, size).max(target(t, size)));
    // Why: the name has the panel's width (the inspector is narrow at Wide
    // and a phone is narrow everywhere), with close beside it where the
    // frame does not lead with its own back button, and the action under it.
    let mut top = row()
        .key("preview-title")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(row().grow(1.0).shrink().min_w(s.none).child(heading));
    if !size.is_compact() {
        top = top.child(
            IconButtonProps::new("preview-close", &glyphs::CLOSE, strings::CLOSE_PREVIEW)
                .kind(IconButtonKind::Ghost)
                .view(t, move |state: &mut S| {
                    send(state, DriveIntent::ClosePreview)
                }),
        );
    }
    col()
        .key("preview-header")
        .w_full()
        .px(s.md)
        .py(s.sm)
        .gap(s.sm)
        .child(top)
        .child(row().w_full().child(open))
}

fn body<S: 'static>(t: &Tokens, body: &PreviewBody) -> El {
    let k = &t.kit;
    let slot = col().key("preview-body").w_full();
    match body {
        PreviewBody::Loading => slot
            .role("status")
            .label(strings::PREVIEW_LOADING)
            .busy(true)
            .child(
                Skeleton::new("preview-lines", strings::PREVIEW_LOADING)
                    .lines(BODY_LINES)
                    .build(t)
                    .a11y_hidden(),
            ),
        PreviewBody::Markdown { source, truncated } => {
            let mut slot = slot.child(
                Markdown::new("preview-markdown", source.clone())
                    .label(strings::PREVIEW)
                    .selectable(true)
                    .view(t, |_: &mut S, _| {}),
            );
            if *truncated {
                slot = slot.child(muted(t, "preview-truncated", strings::TRUNCATED));
            }
            slot
        },
        PreviewBody::Text(words) => slot.child(
            text(words.clone())
                .key("preview-text")
                .font(k.ty.mono)
                .color(k.c.text_base)
                .wrap(),
        ),
        PreviewBody::None => slot.child(muted(t, "preview-none", strings::NO_BODY)),
        PreviewBody::Failed { cause } => slot.child(
            EmptyState::new("preview-failed", strings::PREVIEW)
                .icon(&glyphs::CIRCLE_X)
                .description(explain(cause, strings::NEXT_PREVIEW))
                .build(t),
        ),
    }
}

fn muted(t: &Tokens, key: &str, words: &str) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .font(t.kit.ty.small)
        .color(t.kit.c.text_muted)
        .wrap()
}

fn section(t: &Tokens, key: &str, title: &str) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            text(title.to_owned())
                .role("heading")
                .level(2)
                .font(t.kit.ty.small_medium)
                .color(t.kit.c.text_muted),
        )
}

fn details(t: &Tokens, facts: &[(String, String)]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    section(t, "preview-details", strings::DETAILS).children(facts.iter().enumerate().map(
        |(i, (name, value))| {
            row()
                .key(format!("detail-{i}"))
                .w_full()
                .gap(s.sm)
                .child(
                    text(name.clone())
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .w_frac(0.35),
                )
                .child(
                    text(value.clone())
                        .font(k.ty.small)
                        .color(k.c.text_base)
                        .grow(1.0)
                        .wrap(),
                )
        },
    ))
}

fn revisions(t: &Tokens, list: &[RevisionLine]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let group = section(t, "preview-revisions", strings::REVISIONS);
    if list.is_empty() {
        return group.child(muted(t, "no-revisions", strings::NO_REVISIONS));
    }
    let items = col()
        .role("list")
        .label(strings::REVISIONS)
        .w_full()
        .children(list.iter().map(|r| {
            row()
                .key(format!("revision-{}", r.id.as_str()))
                .role("listitem")
                .label(strings::revision(&r.label, &r.by, &r.when.absolute))
                .w_full()
                .py(s.xxs)
                .gap(s.sm)
                .child(
                    text(r.label.clone())
                        .font(k.ty.ui)
                        .color(k.c.text_base)
                        .a11y_hidden(),
                )
                .child(el().grow(1.0))
                .child(
                    // Why: in a narrow panel the name gives way, not the
                    // change it made; the spacer before it keeps it right.
                    text(r.by.clone())
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .shrink()
                        .min_w(s.none)
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    text(strings::ago(r.when.ago_ms))
                        .font(look::tabular(k.ty.small))
                        .color(k.c.text_muted)
                        .a11y_hidden(),
                )
        }));
    group.child(items)
}
