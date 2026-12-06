//! The kit pieces a kept artifact is drawn from: stat tiles with and without
//! a change, a dashboard grid laying blocks out one level deep, an image view
//! in each of its states, and the freshness badge in each of its states.
//! The tiles and the grid are drawn at Compact, Regular and Wide.

use systemprompt_ui_components::dashboard_grid::{DashboardGrid, GridCell, Span};
use systemprompt_ui_components::freshness::{Fresh, FreshnessBadge};
use systemprompt_ui_components::image_view::{ImageState, ImageView};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::stat_tiles::{Delta, DeltaTone, StatTiles, Tile};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::body;

use crate::story::{Gallery, Story, page};

fn change(change: f64, shown: &str, higher_is_better: bool) -> Delta {
    Delta {
        change,
        shown: shown.into(),
        tone: DeltaTone::of(change, higher_is_better),
    }
}

fn tiles() -> Vec<Tile> {
    vec![
        Tile::new("requests", "Requests", "18,204").delta(change(12.4, "12.4%", true)),
        Tile::new("spend", "Spend", "412")
            .unit("USD")
            .delta(change(8.1, "8.1%", false)),
        Tile::new("latency", "Median latency", "840")
            .unit("ms")
            .delta(change(-60.0, "60 ms", false)),
        Tile::new("blocked", "Blocked calls", "0").delta(change(0.0, "0", false)),
        Tile::new("users", "People", "37"),
    ]
}

fn stat_tiles(t: &Tokens, size: SizeClass) -> El {
    page(
        t,
        StatTiles::new("tiles", tiles()).build(t, size, Locale::En),
    )
}

fn cell(
    t: &Tokens,
    size: SizeClass,
    (key, title): (&str, Option<&str>),
    span: Span,
    words: &str,
) -> GridCell {
    GridCell {
        key: key.into(),
        title: title.map(Into::into),
        span,
        body: body(t, size, words),
    }
}

fn dashboard(t: &Tokens, size: SizeClass) -> El {
    let summary =
        StatTiles::new("pair", tiles().into_iter().take(2).collect()).build(t, size, Locale::En);
    let grid = DashboardGrid::new("grid")
        .cell(GridCell {
            key: "headline".into(),
            title: Some("This week".into()),
            span: Span::Full,
            body: summary,
        })
        .cell(cell(
            t,
            size,
            ("notes", Some("Notes")),
            Span::Two,
            "Spend rose with the new model on the support agent.",
        ))
        .cell(cell(
            t,
            size,
            ("owner", Some("Owner")),
            Span::One,
            "Platform team",
        ))
        .cell(cell(
            t,
            size,
            ("bare", None),
            Span::One,
            "A block with no title",
        ))
        .cell(cell(
            t,
            size,
            ("wide", Some("Where it came from")),
            Span::Two,
            "The gateway's request log, read at 09:26.",
        ));
    page(t, grid.build(t, size, Locale::En))
}

fn images(t: &Tokens) -> El {
    let size = SizeClass::Regular;
    let s = &t.layout.space;
    let ready = |key: &str, width, height| {
        ImageView::new(key, "Requests by day, last week")
            .caption("Figure 1")
            .state(ImageState::Ready { width, height })
            .build(t, size, Locale::En)
    };
    page(
        t,
        col()
            .w_full()
            .gap(s.lg)
            .child(
                ImageView::new("loading", "Requests by day")
                    .state(ImageState::Loading)
                    .build(t, size, Locale::En),
            )
            .child(ready("wide", 1600, 900))
            .child(ready("tall", 600, 800))
            .child(
                ImageView::new("failed", "Requests by day")
                    .state(ImageState::Failed)
                    .build(t, size, Locale::En),
            )
            .child(
                ImageView::new("withheld", "Requests by day")
                    .state(ImageState::Withheld)
                    .build(t, size, Locale::En),
            ),
    )
}

fn freshness(t: &Tokens, size: SizeClass) -> El {
    let s = &t.layout.space;
    let badge = |key: &str, state: Fresh| FreshnessBadge::new(key, state).at("09:26");
    let refresh = |_: &mut Gallery| {};
    page(
        t,
        col()
            .w_full()
            .gap(s.md)
            .child(FreshnessBadge::new("never", Fresh::Never).build(t, size, Locale::En, refresh))
            .child(badge("fresh", Fresh::Current).build(t, size, Locale::En, refresh))
            .child(badge("stale", Fresh::Stale).build(t, size, Locale::En, refresh))
            .child(badge("refreshing", Fresh::Refreshing).build(t, size, Locale::En, refresh))
            .child(
                badge("failed", Fresh::Failed)
                    .reason("The server did not answer in time.")
                    .build(t, size, Locale::En, refresh),
            )
            .child(FreshnessBadge::new("withheld", Fresh::Withheld).build(
                t,
                size,
                Locale::En,
                refresh,
            )),
    )
}

// Why: each is drawn at the three size classes the pieces lay out for, so one
// entry is three stories whose ids differ by the last word.
macro_rules! sized {
    ($id:literal, $title:literal, $subject:literal, $purpose:literal, $draw:expr) => {
        [
            sized!(@one $id, $title, "compact", "Compact", $subject, $purpose, SizeClass::Compact, $draw),
            sized!(@one $id, $title, "regular", "Regular", $subject, $purpose, SizeClass::Regular, $draw),
            sized!(@one $id, $title, "wide", "Wide", $subject, $purpose, SizeClass::Wide, $draw),
        ]
    };
    (@one $id:literal, $title:literal, $word:literal, $class:literal, $subject:literal, $purpose:literal, $size:expr, $draw:expr) => {
        Story {
            id: concat!("artifact-kit/", $id, "-", $word),
            title: concat!($title, ", ", $word),
            subject: $subject,
            purpose: concat!($purpose, " Drawn at ", $class, "."),
            tabs: 0,
            view: |t, _| $draw(t, $size),
            diff: None,
            size: $size,
        }
    };
}

const TILES: [Story; 3] = sized!(
    "stat-tiles",
    "Stat tiles",
    "tiles",
    "Five measures: a rise that is good, a rise that is bad, a fall that is good, no change, and a value with no change shown.",
    stat_tiles
);
const GRID: [Story; 3] = sized!(
    "dashboard",
    "Dashboard grid",
    "grid",
    "Blocks one level deep: a full-width tile row, a double block beside a single one, a block with no title, and a double block on its own row.",
    dashboard
);
const FRESH: [Story; 3] = sized!(
    "freshness",
    "Freshness badge",
    "fresh",
    "Never read, fresh, stale, refreshing, failed with its reason, and withheld. The refresh control is always drawn and disabled while refreshing or withheld.",
    freshness
);

const PICTURES: Story = Story {
    id: "artifact-kit/image-view",
    title: "Image view",
    subject: "wide",
    purpose: "Loading, ready at a wide and a tall ratio with the alt text in the frame, failed, and withheld. Drawing the pixels is owed: the state carries only the size.",
    tabs: 0,
    view: |t, _| images(t),
    diff: None,
    size: SizeClass::Regular,
};

pub(super) const STORIES: &[Story] = &[
    TILES[0], TILES[1], TILES[2], GRID[0], GRID[1], GRID[2], PICTURES, FRESH[0], FRESH[1], FRESH[2],
];
