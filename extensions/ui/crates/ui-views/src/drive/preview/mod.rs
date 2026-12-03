//! The open document as the inspector shows it: a header with the row's
//! glyph and name; the body the model gives (Markdown, plain text, or a plain
//! word that there is none); the document's details; and its revisions, each
//! with who made it and when.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::page::loading;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{self, TextRole};

mod card;

use self::card::{card, open_button};
use super::lines::{dated, pair};
use super::model::{DrivePreview, PreviewBody, RevisionLine};
use super::row::{entry_key, ident};
use super::strings::DriveWords as W;
use super::threads::{ReplyBox, threads};
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub(crate) const PREVIEW_KEY: &str = "drive-preview";
pub const PREVIEW_HEADING_KEY: &str = "drive-preview-heading";

// Why: the skeleton's lines stand for the first paragraph a document most
// often opens on.
const BODY_LINES: usize = 4;

// Why: a document reads at a prose measure, about seventy characters of
// body copy, however wide the inspector pane is dragged; the pane needs
// this plus its gutters to show a line whole.
pub const MEASURE: f32 = 640.0;

pub fn drive_preview<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    preview_with(t, preview, None, size, send)
}

// Why: a host that lends a reply field gets the threads' Reply; without
// one the threads are read only.
pub(super) fn preview_with<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    reply: Option<ReplyBox<'_, S>>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = preview.locale;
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
        .child(
            col()
                .key("preview-measure")
                .w_full()
                .max_w(MEASURE)
                .gap(s.lg)
                .child(body::<S>(t, preview, size, send))
                .children(
                    (!matches!(preview.body, PreviewBody::None))
                        .then(|| details(t, &preview.facts, (size, locale))),
                )
                .child(revisions(t, &preview.revisions, (size, locale)))
                .child(threads(t, &preview.threads, reply, (size, locale), send)),
        );
    root.child(body)
}

fn header<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = preview.locale;
    let s = &t.layout.space;
    let heading = ident(t, &preview.name, preview.kind, (false, true), size)
        .key(PREVIEW_HEADING_KEY)
        .role("heading")
        .level(1)
        .label(preview.name.clone())
        .focusable(true)
        .min_h(look::hit(t, size))
        .center_y()
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        );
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
            IconButtonProps::new(
                "preview-close",
                &glyphs::CLOSE,
                W::ClosePreview.text(locale),
            )
            .kind(IconButtonKind::Ghost)
            .view(t, move |state: &mut S| {
                send(state, DriveIntent::ClosePreview);
            }),
        );
    }
    // Why: a file with no body carries its own Open in the card below.
    let head = col()
        .key("preview-header")
        .w_full()
        .px(s.md)
        .py(s.sm)
        .gap(s.sm)
        .child(top);
    if matches!(preview.body, PreviewBody::None) {
        return head;
    }
    head.child(
        row()
            .w_full()
            .child(open_button(t, preview, (ButtonKind::Secondary, size), send)),
    )
}

fn body<S: 'static>(t: &Tokens, preview: &DrivePreview, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let locale = preview.locale;
    let slot = col().key("preview-body").w_full();
    match &preview.body {
        PreviewBody::Loading => slot
            .role("status")
            .label(W::PreviewLoading.text(locale))
            .busy(true)
            .child(loading(
                t,
                "preview-lines",
                (RowKind::Title, BODY_LINES),
                locale,
            )),
        PreviewBody::Markdown { source, truncated } => {
            let mut slot = slot.child(
                Markdown::new("preview-markdown", source.clone())
                    .label(W::Preview.text(locale))
                    .selectable(true)
                    .view(t, |_: &mut S, _| {}),
            );
            if *truncated {
                slot = slot.child(muted(
                    t,
                    "preview-truncated",
                    W::Truncated.text(locale),
                    size,
                ));
            }
            slot
        },
        PreviewBody::Text(words) => slot.child(
            text(words.clone())
                .key("preview-text")
                .font(TextRole::Mono.style(t, size))
                .color(k.c.text_base)
                .wrap(),
        ),
        PreviewBody::None => slot.child(card::<S>(t, preview, size, send)),
        // Why: the preview is one part of the page that failed; the header's
        // Open in the browser is the way on, so the notice carries no action.
        PreviewBody::Failed { cause } => slot.child(
            InlineNotice::new(
                "preview-failed",
                explain(cause, W::NextPreview.text(locale)),
            )
            .size_class(size)
            .build(t),
        ),
    }
}

pub(super) fn muted(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    typography::meta(t, size, words).key(key.to_owned()).wrap()
}

pub(super) fn section(t: &Tokens, key: &str, title: &str, size: SizeClass) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            typography::item_title(t, size, title)
                .role("heading")
                .level(2),
        )
}

fn details(t: &Tokens, facts: &[(String, String)], (size, locale): (SizeClass, Locale)) -> El {
    section(t, "preview-details", W::Details.text(locale), size).children(
        facts
            .iter()
            .enumerate()
            .map(|(i, (name, value))| pair(t, format!("detail-{i}"), (name, value), size)),
    )
}

fn revisions(t: &Tokens, list: &[RevisionLine], (size, locale): (SizeClass, Locale)) -> El {
    let group = section(t, "preview-revisions", W::Revisions.text(locale), size);
    if list.is_empty() {
        return group.child(muted(t, "no-revisions", W::NoRevisions.text(locale), size));
    }
    let items = col()
        .role("list")
        .label(W::Revisions.text(locale))
        .w_full()
        .children(list.iter().map(|r| {
            dated(
                t,
                format!("revision-{}", r.id.as_str()),
                strings::revision(locale, &r.label, &r.by, &r.when.absolute),
                (&r.label, &r.by, strings::ago(locale, r.when.ago_ms)),
                size,
            )
        }));
    group.child(items)
}
