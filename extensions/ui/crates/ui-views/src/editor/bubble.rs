//! The bubble over a selection: bold, italic, the link (and removing it)
//! and Comment, as icon buttons. Where the reader may only comment, Comment
//! alone shows.

use systemprompt_ui_components::glyphs as g;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::bindings::shortcut;
use super::float::float;
use super::model::{EditorChrome, InlineMark};
use super::words::ChromeWords as W;
use super::{EditorIntent, EditorParts, Send};

pub(super) const BUBBLE_KEY: &str = "editor-bubble";

fn button<S: 'static>(
    t: &Tokens,
    (key, icon, label): (&str, &'static Icon, &str),
    on: Option<bool>,
    (send, intent): (Send<S>, EditorIntent),
) -> El {
    let mut props =
        IconButtonProps::new(key.to_owned(), icon, label.to_owned()).kind(IconButtonKind::Ghost);
    if let Some(on) = on {
        props = props.pressed(on);
    }
    if let Some(keys) = shortcut(&intent) {
        props = props.shortcut(keys);
    }
    let pressed = on == Some(true);
    let el = props.view(t, move |state: &mut S| send(state, intent.clone()));
    if pressed {
        el.fill(t.colors.interaction_selected)
            .radius(t.layout.control_radius)
    } else {
        el
    }
}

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
    let locale = c.locale;
    let mut tools = row()
        .role("toolbar")
        .label(W::Bubble.text(locale))
        .gap(t.layout.space.xxs)
        .padding(t.layout.space.xxs)
        .center_y();
    if c.access.editable() {
        for (mark, icon) in [
            (InlineMark::Bold, &g::BOLD),
            (InlineMark::Italic, &g::ITALIC),
        ] {
            tools = tools.child(button(
                t,
                (
                    &format!("bubble-{}", mark.slug()),
                    icon,
                    mark.word().text(locale),
                ),
                Some(c.marks.has(mark)),
                (send, EditorIntent::ToggleMark(mark)),
            ));
        }
        tools = tools.child(button(
            t,
            ("bubble-link", &g::LINK, W::Link.text(locale)),
            Some(c.link.is_some()),
            (send, EditorIntent::EditLink),
        ));
        if c.link.is_some() {
            tools = tools.child(button(
                t,
                (
                    "bubble-unlink",
                    &kit_glyphs::CLOSE,
                    W::RemoveLink.text(locale),
                ),
                None,
                (send, EditorIntent::RemoveLink),
            ));
        }
    }
    let comment = button(
        t,
        ("bubble-comment", &g::COMMENT, W::Comment.text(locale)),
        None,
        (send, EditorIntent::Comment),
    );
    float(
        t,
        (BUBBLE_KEY, at, Placement::TopStart),
        tools.child(comment),
        layer,
    );
}
