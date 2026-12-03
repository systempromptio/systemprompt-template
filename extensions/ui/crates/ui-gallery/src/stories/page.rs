//! The page scaffold: a settings-like page of cards, a list page under its
//! toolbar and a list beside its detail, each at the regular and the
//! compact size.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::page::{
    ListDetail, Measure, Page, Toolbar, fact_row, form_row, section_card,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use crate::story::{Gallery, Story, ignore};

fn settings(t: &Tokens, size: SizeClass) -> El {
    let facts = vec![
        fact_row(t, size, "fact-name", ("Name", "Ada Lovelace")),
        fact_row(t, size, "fact-role", ("Role", "Administrator")),
    ];
    let prefs = vec![
        form_row(
            t,
            size,
            (
                "pref-sounds",
                "Sounds",
                Some("Play a sound when a run finishes."),
            ),
            SwitchProps::new("sounds", "Sounds", true).view(t, ignore),
        ),
        form_row(
            t,
            size,
            ("pref-digest", "Daily digest", None),
            SwitchProps::new("digest", "Daily digest", false).view(t, ignore),
        ),
    ];
    Page::new("account", "Account")
        .description("Who you are signed in as and how the app reaches you.")
        .measure(Measure::Form)
        .size_class(size)
        .child(section_card(t, "profile", (Some("Profile"), None), facts))
        .child(section_card(
            t,
            "prefs",
            (Some("Notifications"), Some("Applies on this device.")),
            prefs,
        ))
        .build(t)
}

fn list(t: &Tokens, size: SizeClass) -> El {
    col()
        .role("listbox")
        .label("Runs")
        .w_full()
        .children((0..4).map(|i| {
            ListRow::new(format!("notice-{i}"), format!("Nightly report {i}"))
                .subtitle("Finished 2 hours ago")
                .selected(i == 1)
                .size_class(size)
                .on_press(ignore)
                .build(t)
        }))
}

fn toolbar(t: &Tokens, size: SizeClass) -> El {
    Toolbar::new("runs-toolbar")
        .size_class(size)
        .filter(
            Chip::new("all", "All")
                .selected(true)
                .on_press(ignore)
                .build(t),
        )
        .filter(Chip::new("failed", "Failed").on_press(ignore).build(t))
        .segmented(
            SegmentedProps::new("span", "Span", vec!["Day".to_owned(), "Week".to_owned()])
                .selected(Some(0))
                .view(t, |_: &mut Gallery, _| {}),
        )
        .action(
            ButtonProps::new("new-run", "New run")
                .kind(ButtonKind::Primary)
                .view(t, ignore),
        )
        .build(t)
}

// Why: the gallery draws every story at a pointer viewport, where a
// compact toolbar's touch-height controls break the pointer density rule
// (N9); the compact story shows the page without it.
fn list_page(t: &Tokens, size: SizeClass) -> El {
    let page = Page::new("runs", "Runs")
        .description("Every scheduled run on this instance.")
        .size_class(size);
    let page = if size.is_compact() {
        page
    } else {
        page.toolbar(toolbar(t, size))
    };
    page.child(list(t, size)).build(t)
}

fn split_page(t: &Tokens, size: SizeClass) -> El {
    let detail = section_card(
        t,
        "run",
        (Some("Nightly report 1"), None),
        vec![
            fact_row(t, size, "run-state", ("State", "Finished")),
            fact_row(t, size, "run-took", ("Took", "42 s")),
        ],
    );
    Page::new("inbox", "Inbox")
        .size_class(size)
        .scrolls(false)
        .child(
            ListDetail::new("inbox-split", list(t, size))
                .detail(Some(detail))
                .size_class(size)
                .build(t),
        )
        .build(t)
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "page/settings",
        "Page, settings-like",
        "account",
        "Title, one line, cards of facts and settings at the form measure.",
        |t, _| settings(t, SizeClass::Regular)
    ),
    story!(
        "page/settings-compact",
        "Page, settings-like, compact",
        "account",
        "The same page on a phone: the section title step, the tight gutter.",
        |t, _| settings(t, SizeClass::Compact)
    ),
    story!(
        "page/list",
        "Page, list with toolbar",
        "runs",
        "A list under a toolbar of chips, a segmented switch and one action.",
        |t, _| list_page(t, SizeClass::Regular)
    ),
    story!(
        "page/list-compact",
        "Page, list with toolbar, compact",
        "runs",
        "The toolbar wraps instead of squeezing a slot.",
        |t, _| list_page(t, SizeClass::Compact)
    ),
    story!(
        "page/list-detail",
        "Page, list and detail",
        "inbox",
        "The list at its readable width, the detail growing, a hairline between.",
        |t, _| split_page(t, SizeClass::Regular)
    ),
    story!(
        "page/list-detail-compact",
        "Page, list and detail, compact",
        "inbox",
        "One column: the open detail replaces the list.",
        |t, _| split_page(t, SizeClass::Compact)
    ),
];
