//! Headless tests for the page scaffold where room is short, at a pane's
//! 320pt, a laptop's 1000pt and a desktop's 1440pt: nothing runs past the
//! window's edge, the toolbar's search keeps its least width while the
//! chips take a line of their own, the description and a long fact value
//! wrap inside the column, and a measured card grid takes its columns from
//! the room beside a sidebar; a held card is filled and a press on a card
//! holds it and moves focus to it.
#![cfg(test)]

use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard, columns};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::page::{
    LIST_WIDTH, PAGE_MAX, Page, Place, Toolbar, fact_row, section_card,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{
    Cx, El, ElementInfo, Env, Runtime, col, el, row, text,
};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

const WIDTHS: [f32; 3] = [320.0, 1000.0, 1440.0];
const HEIGHT: f32 = 900.0;
const SLACK: f32 = 0.5;
const COMPACT_BELOW: f32 = 600.0;
const SEARCH_LEAST: f32 = 160.0;
const CARD_LEAST: f32 = 180.0;
const VALUE: &str =
    "https://reports.internal.example/api/v1/scheduled-runs/nightly-report-for-every-region";

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

const fn size_for(width: f32) -> SizeClass {
    if width < COMPACT_BELOW {
        SizeClass::Compact
    } else {
        SizeClass::Regular
    }
}

fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El, width: f32) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, (width, HEIGHT), Env::new(false, 2.0));
    rt.frame(0.0);
    rt.frame(1.0);
    rt
}

fn element<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

fn nothing_past<S: 'static>(rt: &Runtime<S>, width: f32) {
    for e in rt.elements() {
        if e.exiting || e.rect[2] <= 0.0 {
            continue;
        }
        let end = e.rect[0] + e.rect[2];
        assert!(
            end <= width + SLACK,
            "{:?} runs past {width}: {:?}",
            e.key,
            e.rect
        );
    }
}

struct Fit {
    width: f32,
}

fn fit_view(s: &Fit, _: &mut Cx<Fit>) -> El {
    let t = tokens();
    let size = size_for(s.width);
    let mut bar = Toolbar::new("bar")
        .size_class(size)
        .search(el().key("query").w_full().h(t.layout.space.xl))
        .search_min_width(SEARCH_LEAST);
    for name in [
        "All",
        "Failed",
        "Running",
        "Scheduled",
        "Cancelled",
        "Archived",
    ] {
        bar = bar.filter(
            Chip::new(format!("chip-{name}"), name)
                .on_press(|_: &mut Fit| {})
                .build(t),
        );
    }
    Page::new("fit", "Runs")
        .description("Every scheduled run on this instance, with who owns it, where it reports and when it last finished.")
        .place(Place::Pane)
        .size_class(size)
        .action(ButtonProps::new("add", "Add").view(t, |_: &mut Fit| {}))
        .toolbar(bar.build(t))
        .child(section_card(
            t,
            "run",
            (Some("Nightly report"), None),
            vec![fact_row(t, size, "endpoint", ("Endpoint", VALUE))],
        ))
        .build(t)
}

#[test]
fn nothing_runs_past_the_window_at_any_width() {
    for width in WIDTHS {
        let rt = runtime(Fit { width }, fit_view, width);
        nothing_past(&rt, width);
        assert!(element(&rt, "fit-column").rect[2] <= PAGE_MAX + SLACK);
    }
}

#[test]
fn the_search_keeps_its_least_width_and_the_chips_wrap_under_it() {
    for width in WIDTHS {
        let rt = runtime(Fit { width }, fit_view, width);
        let search = element(&rt, "bar-search");
        assert!(
            search.rect[2] >= SEARCH_LEAST - SLACK,
            "{width}: {:?}",
            search.rect
        );
        let filters = element(&rt, "bar-filters");
        let filters_end = filters.rect[0] + filters.rect[2];
        assert!(filters_end <= width + SLACK);
        if width <= WIDTHS[0] {
            assert!(
                filters.rect[1] >= search.rect[1] + search.rect[3] - SLACK,
                "chips on a line of their own"
            );
            let first = element(&rt, "chip-All");
            let last = element(&rt, "chip-Archived");
            assert!(
                last.rect[1] > first.rect[1],
                "the chips wrap among themselves"
            );
        }
    }
}

#[test]
fn the_description_and_a_long_value_wrap_inside_the_column() {
    for width in WIDTHS {
        let rt = runtime(Fit { width }, fit_view, width);
        let column = element(&rt, "fit-column");
        for key in ["fit-description", "endpoint-value"] {
            let e = element(&rt, key);
            assert!(
                e.rect[0] + e.rect[2] <= column.rect[0] + column.rect[2] + SLACK,
                "{key} at {width}: {:?}",
                e.rect
            );
        }
        if width <= WIDTHS[0] {
            let value = element(&rt, "endpoint-value");
            let line = value.text_style.as_ref().map_or(0.0, |s| s.line_height);
            assert!(
                value.rect[3] > line + SLACK,
                "the value wraps: {:?}",
                value.rect
            );
        }
    }
}

struct Grid {
    width: f32,
    window: f32,
    drag: DragState,
}

fn grid_view(s: &Grid, _: &mut Cx<Grid>) -> El {
    let t = tokens();
    let mut grid = CardGrid::new("cards", "Documents", s.width, CARD_LEAST)
        .size_class(size_for(s.window))
        .reduced_motion(true)
        .measured(|s: &mut Grid| &mut s.width)
        .reorder(|s: &mut Grid| &mut s.drag, |_, _, _| {});
    for name in ["a", "b", "c", "d", "e", "f", "g"] {
        grid = grid.card(GridCard {
            id: name.to_owned(),
            label: name.to_owned(),
            body: text(name),
        });
    }
    let sidebar = col()
        .key("sidebar")
        .w(LIST_WIDTH.min(s.window / 2.0))
        .h_full();
    let room = col()
        .key("room")
        .grow(1.0)
        .min_w(t.layout.space.none)
        .child(grid.build(t, &s.drag));
    row().w_full().h_full().child(sidebar).child(room)
}

fn grid(window: f32) -> Runtime<Grid> {
    runtime(
        Grid {
            width: window,
            window,
            drag: DragState::default(),
        },
        grid_view,
        window,
    )
}

#[test]
fn a_measured_grid_takes_its_columns_from_the_room_beside_the_sidebar() {
    let t = tokens();
    for window in WIDTHS {
        let rt = grid(window);
        let room = element(&rt, "cards").rect[2];
        assert!(
            (rt.state.width - room).abs() <= SLACK,
            "{window}: held {} laid {room}",
            rt.state.width
        );
        assert!(room < window, "narrower than the window");
        let gap = if size_for(window).is_compact() {
            t.layout.space.sm
        } else {
            t.layout.space.md
        };
        let want = columns(room, CARD_LEAST, gap).0;
        let first = element(&rt, "cards-card-a").rect[1];
        let line = ["a", "b", "c", "d", "e", "f", "g"]
            .iter()
            .filter(|k| (element(&rt, &format!("cards-card-{k}")).rect[1] - first).abs() < SLACK)
            .count();
        assert_eq!(line, want.min(7), "{window}");
        nothing_past(&rt, window);
    }
}

#[test]
fn a_press_holds_the_card_fills_it_and_moves_focus_to_it() {
    for window in WIDTHS {
        let mut rt = grid(window);
        let idle = element(&rt, "cards-card-b").fill;
        let b = element(&rt, "cards-card-b").rect;
        let (x, y) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
        rt.pointer_down(x, y);
        rt.frame(2.0);
        assert_eq!(rt.state.drag.held(), Some(1), "{window}");
        assert_eq!(focused(&rt).as_deref(), Some("cards-card-b"), "{window}");
        assert_ne!(
            element(&rt, "cards-card-b").fill,
            idle,
            "the held card takes the selection fill"
        );
        rt.pointer_up(x, y);
        rt.frame(3.0);
        assert_eq!(rt.state.drag.held(), None);
    }
}
