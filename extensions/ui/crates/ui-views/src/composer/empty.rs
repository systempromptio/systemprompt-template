//! The empty session, the frame's home. On a phone: one quiet line of
//! greeting, the real composer under it and the suggestions the host has to
//! start from. On a desktop the product's wordmark over its one still glow,
//! the composer under it, and a quiet row of context under that (project,
//! branch, agent); no greeting and no foot line, the mark and the field say
//! it. The frame centres it in the page. With no suggestions there is no
//! row.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::strings::ComposerWords as W;
use super::{ComposerIntent, Dispatch, ambient, context};
use crate::transcript::RowRef;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;

/// What the desktop's empty session shows around its composer, each part drawn
/// only when the host knows it.
///
/// `branch` is `None` for a project that is not a git repository (drawn as `No
/// Git`); `switch_project` makes the project chip a button that opens the
/// project switcher.
#[derive(Debug)]
pub struct EmptyParts<S> {
    pub project: Option<String>,
    pub branch: Option<String>,
    pub agent: Option<String>,
    pub switch_project: Option<fn(&mut S)>,
    pub locale: Locale,
}

impl<S> Default for EmptyParts<S> {
    fn default() -> Self {
        Self {
            project: None,
            branch: None,
            agent: None,
            switch_project: None,
            locale: Locale::En,
        }
    }
}

fn suggestion<S: 'static>(
    t: &Tokens,
    i: usize,
    words: &str,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let target = RowRef(i.to_string());
    // Why: a suggestion is a control, the kit's pressable chip as it is: a
    // fill at the control radius with no outline (N5).
    Chip::new(format!("suggestion-{i}"), words.to_owned())
        .size(ChipSize::Md)
        .size_class(size)
        .command(true)
        .on_press(move |state: &mut S| send(state, ComposerIntent::UseSuggestion(target.clone())))
        .build(t)
}

fn suggestions<S: 'static>(
    t: &Tokens,
    l: Locale,
    suggestions: &[String],
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    if suggestions.is_empty() {
        return None;
    }
    Some(
        row()
            .key("suggestions")
            .role("list")
            .label(W::Suggestions.text(l))
            .w_full()
            .gap(t.layout.space.xs)
            .flex_wrap()
            .justify_center()
            .children(
                suggestions
                    .iter()
                    .enumerate()
                    .map(|(i, words)| suggestion(t, i, words, size, send)),
            ),
    )
}

pub fn empty_session<S: 'static>(
    t: &Tokens,
    suggestions: &[String],
    composer: El,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    empty_session_with(
        t,
        suggestions,
        composer,
        (size, send),
        &EmptyParts::default(),
    )
}

// Why: a phone keeps its greeting, composer and suggestions; a desktop has
// the room for the wordmark, which stands in for the greeting, and for the
// context row.
pub fn empty_session_with<S: 'static>(
    t: &Tokens,
    ideas: &[String],
    composer: El,
    (size, send): (SizeClass, Dispatch<S>),
    parts: &EmptyParts<S>,
) -> El {
    let s = &t.layout.space;
    let page = col().key("empty-session").w_full().items_center();
    if size.is_compact() {
        let greeting = text(W::Greeting.text(parts.locale))
            .key("greeting")
            .role("heading")
            .level(1)
            .font(TextRole::SectionTitle.style(t, size))
            .color(t.kit.c.text_muted)
            .wrap();
        return page
            .gap(s.md)
            .child(greeting)
            .child(composer)
            .children(suggestions(t, parts.locale, ideas, size, send));
    }
    page.gap(s.xl)
        .child(ambient::watermark(t))
        .child(
            col()
                .key("empty-body")
                .w_full()
                .gap(s.md)
                .items_center()
                .child(composer)
                .children(context::context(t, parts, size)),
        )
        .children(suggestions(t, parts.locale, ideas, size, send))
}
