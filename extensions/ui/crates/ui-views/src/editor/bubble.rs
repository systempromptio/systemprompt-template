//! The bubble over a selection: bold, italic, the link (and removing it)
//! and Comment. Where the reader may only comment, Comment alone shows.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::float::float;
use super::model::{EditorChrome, InlineMark};
use super::toolbar::{toggled, tool};
use super::words::ChromeWords as W;
use super::{EditorIntent, EditorParts, Send};

pub(super) const BUBBLE_KEY: &str = "editor-bubble";

pub(super) fn bubble<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    parts: EditorParts<'_>,
    send: Send<S>,
    layer: &mut Vec<El>,
) {
    let Some(at) = parts.bubble.spot() else {
        return;
    };
    let (locale, size) = (c.locale, parts.size);
    let mut tools = row()
        .role("toolbar")
        .label(W::Bubble.text(locale))
        .gap(t.layout.space.xxs)
        .padding(t.layout.space.xxs)
        .center_y();
    if c.access.editable() {
        for mark in [InlineMark::Bold, InlineMark::Italic] {
            tools = tools.child(tool(
                t,
                (
                    &format!("bubble-{}", mark.slug()),
                    mark.word().text(locale),
                    toggled(c.marks.has(mark)),
                ),
                (false, size),
                (send, EditorIntent::ToggleMark(mark)),
            ));
        }
        tools = tools.child(tool(
            t,
            (
                "bubble-link",
                W::Link.text(locale),
                toggled(c.link.is_some()),
            ),
            (false, size),
            (send, EditorIntent::EditLink),
        ));
        if c.link.is_some() {
            tools = tools.child(tool(
                t,
                ("bubble-unlink", W::RemoveLink.text(locale), toggled(false)),
                (false, size),
                (send, EditorIntent::RemoveLink),
            ));
        }
    }
    let comment = tool(
        t,
        ("bubble-comment", W::Comment.text(locale), toggled(true)),
        (false, size),
        (send, EditorIntent::Comment),
    );
    float(
        t,
        (BUBBLE_KEY, at, Placement::TopStart),
        tools.child(comment),
        layer,
    );
}
