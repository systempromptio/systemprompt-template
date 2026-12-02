//! The sidebar with no row to list: one muted line that says why (loading,
//! no sessions yet, nothing matches the search, or the list failed to load,
//! which adds a Retry icon). New session and Clear
//! search stay where they always are: the button above and the palette.

use crate::frame::strings::FrameWords;
use systemprompt_screens::sidebar::EmptyList;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::titlebar::{control_size, sized};
use super::super::{Dispatch, FrameIntent, SizeClass, strings, tip};
use super::leaf_inset;

pub(crate) fn empty(t: &Tokens, why: EmptyList, size: SizeClass, locale: Locale) -> El {
    let words = strings::empty(locale, why);
    let key = match why {
        EmptyList::Loading => "sessions-loading",
        EmptyList::NoSessions => "sessions-empty",
        EmptyList::NoMatches => "sessions-no-matches",
    };
    let line = text(words)
        .key(key)
        .role("status")
        .label(words)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .w_full()
        .pt(t.layout.space.sm)
        .px(leaf_inset(t) + t.layout.space.xs)
        .wrap();
    if matches!(why, EmptyList::Loading) {
        return line.busy(true);
    }
    line
}

// Why: a list that failed says so with its cause in one muted line, and
// the one way on is a Retry icon whose tooltip names it.
pub(crate) fn failed<S: 'static>(
    t: &Tokens,
    cause: &str,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let s = &t.layout.space;
    let words = strings::sessions_failed(locale, cause);
    let retry = IconButtonProps::new(
        "retry-sessions",
        &glyphs::REFRESH,
        FrameWords::RetrySessions.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::RetrySessions);
    });
    row()
        .key("sessions-failed")
        .w_full()
        .pt(s.sm)
        .pl(leaf_inset(t) + s.xs)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .child(
            text(words.clone())
                .key("sessions-failed-cause")
                .role("status")
                .label(words)
                .font(TextRole::Meta.style(t, size))
                .color(t.kit.c.text_muted)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .wrap(),
        )
        .child(tip(
            sized(retry, t, size),
            FrameWords::RetrySessions.text(locale),
            &FrameIntent::RetrySessions,
        ))
}
