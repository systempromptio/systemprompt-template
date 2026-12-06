//! The page scaffold's states: loading, empty, failed and refused, each at
//! the regular and the compact size.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{Empty, Page, failed, loading, refused};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Story, ignore};

fn page(t: &Tokens, size: SizeClass, state: El) -> El {
    Page::new("runs", "Runs")
        .description("Every scheduled run on this instance.")
        .size_class(size)
        .child(state)
        .build(t)
}

fn secondary(t: &Tokens, key: &str, label: &str) -> El {
    ButtonProps::new(key, label)
        .kind(ButtonKind::Secondary)
        .view(t, ignore)
}

fn load(t: &Tokens, size: SizeClass) -> El {
    page(
        t,
        size,
        loading(t, "runs-loading", (RowKind::Subtitled, 5), Locale::En),
    )
}

fn empty(t: &Tokens, size: SizeClass) -> El {
    let state = Empty::new(
        "runs-empty",
        "No runs yet",
        "Schedule a run and it shows here.",
    )
    .glyph(&glyphs::INBOX)
    .action(secondary(t, "schedule", "Schedule a run"))
    .build(t, size);
    page(t, size, state)
}

fn fail(t: &Tokens, size: SizeClass) -> El {
    let state = failed(
        t,
        (
            "runs-failed",
            "Runs are unavailable",
            "The server did not answer.",
        ),
        size,
        secondary(t, "retry", "Retry"),
        Locale::En,
    );
    page(t, size, state)
}

fn refuse(t: &Tokens, size: SizeClass) -> El {
    let state = refused(
        t,
        ("runs-refused", "A rule blocks reading runs for your role."),
        size,
        Some(secondary(t, "ask", "Ask for access")),
        Locale::En,
    );
    page(t, size, state)
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "page-state/loading",
        "Page, loading",
        "runs-loading",
        "Skeleton rows in the geometry of the rows to come, busy in the tree.",
        |t, _| load(t, SizeClass::Regular)
    ),
    compact_story!(
        "page-state/loading-compact",
        "Page, loading, compact",
        "runs-loading",
        "The same at the phone's row height.",
        |t, _| load(t, SizeClass::Compact)
    ),
    story!(
        "page-state/empty",
        "Page, empty",
        "runs-empty",
        "A glyph, a title, one line and the action that fills the page.",
        |t, _| empty(t, SizeClass::Regular)
    ),
    compact_story!(
        "page-state/empty-compact",
        "Page, empty, compact",
        "runs-empty",
        "The same on a phone.",
        |t, _| empty(t, SizeClass::Compact)
    ),
    story!(
        "page-state/failed",
        "Page, failed",
        "runs-failed",
        "The warning callout with the cause, the next step and a retry.",
        |t, _| fail(t, SizeClass::Regular)
    ),
    compact_story!(
        "page-state/failed-compact",
        "Page, failed, compact",
        "runs-failed",
        "The same on a phone.",
        |t, _| fail(t, SizeClass::Compact)
    ),
    story!(
        "page-state/refused",
        "Page, refused",
        "runs-refused",
        "The info callout: what the rule blocks and the way to ask.",
        |t, _| refuse(t, SizeClass::Regular)
    ),
    compact_story!(
        "page-state/refused-compact",
        "Page, refused, compact",
        "runs-refused",
        "The same on a phone.",
        |t, _| refuse(t, SizeClass::Compact)
    ),
];
