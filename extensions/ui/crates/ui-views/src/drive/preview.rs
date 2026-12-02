//! The open document as the inspector shows it: a header with the row's
//! glyph and name; the body the model gives (Markdown, plain text, or a plain
//! word that there is none); the document's details; and its revisions, each
//! with who made it and when.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{self, TextRole};

use super::model::{DrivePreview, PreviewBody, RevisionLine};
use super::row::{entry_key, ident, target};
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
                .child(body::<S>(t, &preview.body, size))
                .child(details(t, &preview.facts, size))
                .child(revisions(t, &preview.revisions, size))
                .child(threads(t, &preview.threads, reply, size, send)),
        );
    root.child(body)
}

fn header<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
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
                    send(state, DriveIntent::ClosePreview);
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

fn body<S: 'static>(t: &Tokens, body: &PreviewBody, size: SizeClass) -> El {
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
                slot = slot.child(muted(t, "preview-truncated", strings::TRUNCATED, size));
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
        PreviewBody::None => slot.child(muted(t, "preview-none", strings::NO_BODY, size)),
        // Why: the preview is one part of the page that failed; the header's
        // Open in the browser is the way on, so the notice carries no action.
        PreviewBody::Failed { cause } => slot.child(
            InlineNotice::new("preview-failed", explain(cause, strings::NEXT_PREVIEW))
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

// Why: a name and its value in two columns; the value takes the rest and
// wraps.
pub(crate) fn pair(t: &Tokens, key: String, (name, value): (&str, &str), size: SizeClass) -> El {
    row()
        .key(key)
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::meta(t, size, name).w_frac(NAME_SHARE))
        .child(typography::body(t, size, value).grow(1.0).wrap())
}

// Why: the name column's share of a pair's row.
const NAME_SHARE: f32 = 0.35;

fn details(t: &Tokens, facts: &[(String, String)], size: SizeClass) -> El {
    section(t, "preview-details", strings::DETAILS, size).children(
        facts
            .iter()
            .enumerate()
            .map(|(i, (name, value))| pair(t, format!("detail-{i}"), (name, value), size)),
    )
}

// Why: one dated line of a history: the change, who made it (giving way
// in a narrow pane) and when, relative; the label carries the absolute.
pub(crate) fn dated(
    t: &Tokens,
    key: String,
    label: String,
    (change, by, ago): (&str, &str, String),
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let meta = look::tabular(TextRole::Meta.style(t, size));
    row()
        .key(key)
        .role("listitem")
        .label(label)
        .w_full()
        .py(s.xxs)
        .gap(s.sm)
        .child(typography::body(t, size, change).a11y_hidden())
        .child(el().grow(1.0))
        .child(
            typography::meta(t, size, by)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            text(ago)
                .font(meta)
                .color(TextRole::Meta.ink(t))
                .a11y_hidden(),
        )
}

fn revisions(t: &Tokens, list: &[RevisionLine], size: SizeClass) -> El {
    let group = section(t, "preview-revisions", strings::REVISIONS, size);
    if list.is_empty() {
        return group.child(muted(t, "no-revisions", strings::NO_REVISIONS, size));
    }
    let items = col()
        .role("list")
        .label(strings::REVISIONS)
        .w_full()
        .children(list.iter().map(|r| {
            dated(
                t,
                format!("revision-{}", r.id.as_str()),
                strings::revision(&r.label, &r.by, &r.when.absolute),
                (&r.label, &r.by, strings::ago(r.when.ago_ms)),
                size,
            )
        }));
    group.child(items)
}
