//! The empty session, the frame's home. On a phone: one quiet line of
//! greeting, the real composer under it and the suggestions the host has to
//! start from. On a desktop the same, set under the product's wordmark drawn
//! large and very faint, over a slow ambient wash, with a quiet row of
//! context under the composer (project, branch, agent) and the host's one
//! line of provider or instance hint at the foot. The frame centres it in
//! the page. With no suggestions there is no row.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{ComposerIntent, Dispatch, ambient, context, strings};
use crate::transcript::RowRef;
use systemprompt_ui_components::size_class::SizeClass;

/// What the desktop's empty session shows around its composer, each part
/// drawn only when the host knows it. `branch` is `None` for a project that
/// is not a git repository (drawn as `No Git`); `switch_project` makes the
/// project chip a button that opens the project switcher. `running` and
/// `reduced_motion` (`Cx::is_reduced_motion`) hold the ambient wash still.
pub struct EmptyParts<S> {
    pub project: Option<String>,
    pub branch: Option<String>,
    pub agent: Option<String>,
    pub hint: Option<String>,
    pub running: bool,
    pub reduced_motion: bool,
    pub switch_project: Option<fn(&mut S)>,
}

impl<S> Default for EmptyParts<S> {
    fn default() -> Self {
        Self {
            project: None,
            branch: None,
            agent: None,
            hint: None,
            running: false,
            reduced_motion: false,
            switch_project: None,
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
        .on_press(move |state: &mut S| send(state, ComposerIntent::UseSuggestion(target.clone())))
        .build(t)
}

fn suggestions<S: 'static>(
    t: &Tokens,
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
            .label(strings::SUGGESTIONS)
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
    empty_session_with(t, suggestions, composer, size, send, &EmptyParts::default())
}

// Why: a phone keeps its greeting, composer and suggestions; the
// wordmark, the wash and the context row are a desktop's, where the page has
// the room for them.
pub fn empty_session_with<S: 'static>(
    t: &Tokens,
    ideas: &[String],
    composer: El,
    size: SizeClass,
    send: Dispatch<S>,
    parts: &EmptyParts<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let compact = size.is_compact();
    let role = if compact {
        TextRole::SectionTitle
    } else {
        TextRole::Body
    };
    let greeting = text(strings::GREETING)
        .key("greeting")
        .role("heading")
        .level(1)
        .font(role.style(t, size))
        .color(k.c.text_muted)
        .wrap();
    let page = col().key("empty-session").w_full().items_center();
    if compact {
        return page
            .gap(s.md)
            .child(greeting)
            .child(composer)
            .children(suggestions(t, ideas, size, send));
    }
    let still_now = parts.running || parts.reduced_motion;
    let hint = parts.hint.as_deref().map(|words| {
        text(words.to_owned())
            .key("empty-hint")
            .role("text")
            .font(TextRole::Caption.style(t, size))
            .color(k.c.text_faint)
            .wrap()
            .pt(s.xl)
    });
    page.gap(s.lg)
        .child(ambient::wash(t, still_now))
        .child(
            col()
                .key("empty-head")
                .gap(s.sm)
                .items_center()
                .child(ambient::watermark(t))
                .child(greeting),
        )
        .child(
            col()
                .key("empty-body")
                .w_full()
                .gap(s.md)
                .items_center()
                .child(composer)
                .children(context::context(t, parts, size)),
        )
        .children(suggestions(t, ideas, size, send))
        .children(hint)
}
