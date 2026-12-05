//! Drawing a diff page: the bar with Back, the file's path and its counts,
//! then a virtual list of hunk headers, lines and folded unchanged runs.
//! Each line carries its old and new numbers and its own +/- sign, so an
//! added line is told from a removed one by more than colour; the code is
//! in the embedded mono face.

use crate::frame::edit_strings::EditWords;
use std::borrow::Cow;

use systemprompt_ui_components::locale::{Catalogue, Locale};

use systemprompt_models::session::diff::{DiffLine, LineKind};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{Dispatch, FrameIntent, SizeClass, edit_strings as words, row_height};
use super::{DiffPage, DiffRow, MAX_LINES};

/// How the page reads the host's diff from inside its virtual rows, and
/// where its presses go.
#[derive(Debug)]
pub struct DiffHost<S> {
    pub read: fn(&S) -> Option<&DiffPage>,
    pub send: Dispatch<S>,
}

impl<S> Clone for DiffHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DiffHost<S> {}

fn line_height(t: &Tokens) -> f32 {
    (t.kit.ty.mono.size * 1.6).ceil()
}

fn number_width(t: &Tokens) -> f32 {
    (t.kit.ty.mono.size * 3.6).ceil()
}

fn bar<S: 'static>(t: &Tokens, page: &DiffPage, send: Dispatch<S>, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let back = ButtonProps::new("diff-back", EditWords::Back.text(page.locale))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .glyph(&glyphs::CHEVRON_LEFT)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::CloseChange);
        });
    row()
        .key("diff-bar")
        .w_full()
        .min_h(row_height(t, size))
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .child(back.autofocus())
        .child(
            text(page.path.clone())
                .key("diff-path")
                .role("heading")
                .level(2)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate(),
        )
        .child(
            text(words::stat(page.added, page.removed))
                .key("diff-stat")
                .font(TextRole::Mono.style(t, size))
                .color(k.c.text_muted),
        )
}

fn number(t: &Tokens, key: &str, n: Option<u32>, size: SizeClass) -> El {
    row()
        .key(key.to_owned())
        .w(number_width(t))
        .justify_end()
        .a11y_hidden()
        .child(
            text(n.map(|n| n.to_string()).unwrap_or_default())
                .font(TextRole::Mono.style(t, size))
                .color(t.kit.c.text_muted),
        )
}

fn line_row(t: &Tokens, line: &DiffLine, size: SizeClass, locale: Locale) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let d = &t.diff;
    let (sign, fill, ink) = match line.kind {
        LineKind::Added => ("+", Some(d.added_bg), d.added_fg),
        LineKind::Removed => ("-", Some(d.removed_bg), d.removed_fg),
        LineKind::Context => (" ", None, k.c.text_muted),
        LineKind::NoNewline => ("\\", None, k.c.text_muted),
    };
    let label = words::line(
        locale,
        line.kind,
        line.new_line.or(line.old_line),
        &line.text,
    );
    let mut el = row()
        .w_full()
        .min_h(line_height(t))
        .px(s.sm)
        .gap(s.xs)
        .items_start()
        .role("listitem")
        .label(label);
    if let Some(fill) = fill {
        el = el.fill(fill);
    }
    el.child(number(t, "old", line.old_line, size))
        .child(number(t, "new", line.new_line, size))
        .child(
            text(sign)
                .key("sign")
                .font(TextRole::Mono.style(t, size))
                .color(ink)
                .a11y_hidden(),
        )
        .child(
            text(line.text.clone())
                .key("code")
                .font(TextRole::Mono.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
}

fn band(t: &Tokens) -> El {
    row()
        .w_full()
        .min_h(line_height(t))
        .px(t.layout.space.md)
        .center_y()
        .fill(t.diff.hunk_bg)
}

fn diff_row<S: 'static>(
    t: &Tokens,
    at: &DiffRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let muted = t.kit.c.text_muted;
    match at {
        DiffRow::Hunk(header) => band(t).role("listitem").label(header.clone()).child(
            text(header.clone())
                .font(TextRole::Mono.style(t, size))
                .color(muted)
                .truncate()
                .a11y_hidden(),
        ),
        DiffRow::Line(line) => line_row(t, line, size, locale),
        DiffRow::Folded { fold, hidden } => {
            let fold = *fold;
            let open = ButtonProps::new(
                format!("diff-fold-{fold}"),
                words::show_unchanged(locale, *hidden),
            )
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| {
                send(state, FrameIntent::ExpandFold(fold));
            });
            band(t).child(open)
        },
        DiffRow::Cut => band(t).child(
            text(words::cut(locale, MAX_LINES))
                .key("diff-cut")
                .font(TextRole::Body.style(t, size))
                .color(muted)
                .truncate(),
        ),
    }
}

fn note(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .font(TextRole::Body.style(t, size))
        .color(t.kit.c.text_muted)
        .px(t.layout.space.md)
        .truncate()
}

fn body<S: 'static>(t: &'static Tokens, page: &DiffPage, host: DiffHost<S>, size: SizeClass) -> El {
    let locale = page.locale;
    if page.binary {
        return note(t, "diff-binary", EditWords::Binary.text(locale), size);
    }
    if page.rows.is_empty() {
        return note(t, "diff-empty", EditWords::NoLines.text(locale), size);
    }
    let DiffHost { read, send } = host;
    // Why: a virtual stack windows against the scroll viewport around it,
    // so the lines are a column inside the scrolling list, never the list.
    let lines = col()
        .key("diff-rows")
        .w_full()
        .growth(crate::look::still_growth(t))
        .virtual_rows(
            page.rows.len(),
            line_height(t),
            // Why: a virtual row is keyed by this; a fold opening bumps the
            // version, so the shifted rows are built again.
            move |_: &S, i| Cow::Owned(format!("diff-row-{i}")),
            move |state: &S, i| {
                read(state)
                    .and_then(|page| page.rows.get(i))
                    .map_or_else(col, |at| diff_row(t, at, (size, locale), send))
            },
        )
        .virtual_rows_version(page.version);
    col()
        .key("diff-lines")
        .role("list")
        .label(EditWords::Diff.text(locale))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .child(lines)
}

// Why: the diff page: Back, the path and its counts over the lines.
#[must_use]
pub fn diff_page<S: 'static>(
    t: &'static Tokens,
    page: &DiffPage,
    host: DiffHost<S>,
    size: SizeClass,
) -> El {
    col()
        .key("diff-page")
        .role("group")
        .label(page.path.clone())
        .w_full()
        .h_full()
        .child(bar(t, page, host.send, size))
        .child(body(t, page, host, size))
}
