//! The page scaffold where room is short: a pane of the narrowest width a
//! page is drawn at, its long description wrapping, its toolbar's chips on
//! a line of their own under a search field that keeps its least width, a
//! long fact value wrapping inside its card; and a card grid beside a
//! sidebar, whose columns follow the room it is given.

use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::page::{LIST_WIDTH, Page, Place, Toolbar, fact_row, section_card};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};

use crate::story::{Gallery, Story, ignore, page};

// Why: the narrowest pane a page is drawn in, the width every page is
// held to without running past its edge.
const NARROW: f32 = 320.0;

// Why: the least width a search field still shows a query in.
const SEARCH_LEAST: f32 = 160.0;

// Why: the narrowest a document card reads at.
const CARD_LEAST: f32 = 180.0;

const FILTERS: [&str; 4] = ["All", "Failed", "Running", "Scheduled"];
const DOCUMENTS: [&str; 5] = ["Draft", "Review", "Approve", "Publish", "Archive"];

fn narrow(t: &Tokens, g: &Gallery) -> El {
    let size = SizeClass::Regular;
    let mut bar = Toolbar::new("fit-toolbar")
        .size_class(size)
        .search(
            TextFieldProps::new("fit-search", "Search")
                .input_key("fit-query")
                .view(t, &g.empty, |s: &mut Gallery| &mut s.empty),
        )
        .search_min_width(SEARCH_LEAST);
    for (i, name) in FILTERS.iter().enumerate() {
        bar = bar.filter(
            Chip::new(format!("fit-filter-{i}"), *name)
                .selected(i == 0)
                .on_press(ignore)
                .build(t),
        );
    }
    let facts = vec![
        fact_row(t, size, "fit-owner", ("Owner", "Ada Lovelace")),
        fact_row(
            t,
            size,
            "fit-endpoint",
            (
                "Endpoint",
                "https://reports.internal.example/api/v1/scheduled-runs/nightly-report",
            ),
        ),
    ];
    let pane = Page::new("fit", "Runs")
        .description("Every scheduled run on this instance, with who owns it and where it reports.")
        .place(Place::Pane)
        .size_class(size)
        .action(ButtonProps::new("fit-add", "Add").view(t, ignore))
        .toolbar(bar.build(t))
        .child(section_card(
            t,
            "fit-run",
            (Some("Nightly report"), None),
            facts,
        ))
        .build(t);
    page(t, col().w(NARROW).h_full().child(pane))
}

fn beside(t: &Tokens, g: &Gallery) -> El {
    let mut grid = CardGrid::new("cards", "Documents", g.port.grid_width, CARD_LEAST)
        .measured(|g: &mut Gallery| &mut g.port.grid_width);
    for (i, label) in DOCUMENTS.iter().enumerate() {
        grid = grid.card(GridCard {
            id: format!("card-{i}"),
            label: (*label).to_owned(),
            body: text(*label),
        });
    }
    let sidebar = col()
        .key("cards-sidebar")
        .w(LIST_WIDTH)
        .h_full()
        .child(text("Folders"));
    let room = col()
        .key("cards-room")
        .grow(1.0)
        .min_w(t.layout.space.none)
        .child(grid.build(t, &DragState::default()));
    page(
        t,
        row()
            .w_full()
            .gap(t.layout.space.md)
            .child(sidebar)
            .child(room),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "page/narrow",
        "Page, narrow pane",
        "fit",
        "At 320pt the description wraps, the chips take a line of their own under a search field that keeps its least width, and a long value wraps in its card.",
        |t, g| narrow(t, g)
    ),
    story!(
        "card-grid/beside-sidebar",
        "Card grid, beside a sidebar",
        "cards",
        "The grid measures the room beside the sidebar and takes as many columns as that holds.",
        |t, g| beside(t, g)
    ),
];
