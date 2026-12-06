//! Artifacts worked in place in the conversation, each state drawn at
//! Compact, Regular and Wide.
//!
//! A checklist with a tick being saved, a table cell open for typing, a table
//! row in its sheet, text in edit, the versions held with one previewed, a
//! stale write put back, and the three kinds that draw from a kept artifact
//! (metrics, a dashboard of blocks, an image).

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, ArtifactLook, ArtifactProblem, ArtifactState,
    Block, BlockSpan, EditTarget, Picture, PictureSource, Polarity, Tile, Value, Writing,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::inline_artifact::{
    ArtifactEdits, InlineHost, Lens, Route, inline_artifact,
};

use crate::story::{Gallery, Story, page};

const ID: &str = "art-plan";

const fn edits(gallery: &mut Gallery) -> &mut ArtifactEdits {
    &mut gallery.artifact_edits
}

fn held(body: &ArtifactBody, version: u32, f: impl FnOnce(&mut ArtifactLook)) -> ArtifactState {
    let mut state = ArtifactState::default();
    let id = RowRef(ID.to_owned());
    for v in 1..=version {
        state.hold(id.clone(), "Launch plan".to_owned(), v, body.clone());
    }
    if let Some(art) = state.items.get_mut(&id) {
        art.look.expanded = true;
        f(&mut art.look);
    }
    state
}

fn scene(t: &Tokens, size: SizeClass, state: &ArtifactState) -> El {
    let host = InlineHost {
        send: Route::Direct(|_: &mut Gallery, _| {}),
        edits: Lens::Direct(edits),
    };
    let Some(art) = state.get(&RowRef(ID.to_owned())) else {
        return page(t, row());
    };
    let none = ArtifactEdits::new();
    page(
        t,
        inline_artifact(t, (Locale::En, size), art, (&none, None), host),
    )
}

fn checklist() -> ArtifactBody {
    let item = |title: &str, detail: Option<&str>, done| ArtifactListItem {
        title: title.to_owned(),
        note: detail.map(str::to_owned),
        done: Some(done),
    };
    ArtifactBody::List {
        items: vec![
            item("Confirm notice dates with legal", None, true),
            item("Set the negotiating ceiling", Some("Finance, Friday"), true),
            item("Draft the four notice letters", None, false),
            item(
                "Courier each letter",
                Some("By the dates in the summary"),
                false,
            ),
        ],
    }
}

fn budget() -> ArtifactBody {
    let column = |key: &str, label: &str, numeric| ArtifactColumn {
        key: key.to_owned(),
        heading: label.to_owned(),
        numeric,
    };
    let line = |team: &str, owner: &str, amount| {
        vec![
            Value::Text(team.to_owned()),
            Value::Text(owner.to_owned()),
            Value::Number(amount),
        ]
    };
    ArtifactBody::Table {
        columns: vec![
            column("team", "Team", false),
            column("owner", "Owner", false),
            column("budget", "Budget (k)", true),
        ],
        rows: vec![
            line("Platform", "Ana", 420.0),
            line("Sales", "Bram", 310.0),
            line("Support", "Chen", 180.0),
        ],
    }
}

fn notes() -> ArtifactBody {
    ArtifactBody::Text {
        markdown: "## Launch notes\n\nThe beta opens to forty seats on Monday.".to_owned(),
    }
}

fn writing(body: ArtifactBody) -> Writing {
    Writing {
        base_version: 3,
        before: body.clone(),
        sent: body,
        notes: Vec::new(),
        landed: Vec::new(),
        landed_version: None,
        title: None,
    }
}

fn tile(label: &str, value: f64, delta: Option<f64>, good_when: Polarity) -> Tile {
    Tile {
        label: label.to_owned(),
        value: Value::Number(value),
        unit: None,
        delta,
        good_when: Some(good_when),
    }
}

fn metrics() -> ArtifactBody {
    ArtifactBody::Metrics {
        tiles: vec![
            tile("Active seats", 38.0, Some(6.0), Polarity::Higher),
            tile("Open tickets", 12.0, Some(-4.0), Polarity::Lower),
            tile("Spend (k)", 41.5, Some(2.5), Polarity::Lower),
            tile("Uptime (%)", 99.9, None, Polarity::Higher),
        ],
    }
}

fn dashboard() -> ArtifactBody {
    let block = |title: &str, span, body| Block {
        title: Some(title.to_owned()),
        span,
        body,
    };
    ArtifactBody::Dashboard {
        blocks: vec![
            block("This week", BlockSpan::Full, metrics()),
            block("Budget", BlockSpan::Two, budget()),
            block("Next steps", BlockSpan::One, checklist()),
        ],
    }
}

fn image() -> ArtifactBody {
    ArtifactBody::Image(Picture {
        source: PictureSource::Inline {
            media_type: "image/png".to_owned(),
            base64: String::new(),
        },
        alt: "Seats used per day across the beta's first month".to_owned(),
        caption: Some("Seats per day".to_owned()),
        width: Some(1280),
        height: Some(720),
    })
}

macro_rules! sized {
    ($state:literal, $title:literal, $purpose:literal, $word:literal, $class:literal, $size:expr, $draw:expr) => {
        Story {
            id: concat!("inline-artifact-edit/", $state, "-", $word),
            title: concat!($title, ", ", $word),
            subject: "inline-artifact-art-plan",
            purpose: concat!($purpose, " Drawn at ", $class, "."),
            tabs: 0,
            view: |t, _| $draw(t, $size),
            diff: None,
            size: $size,
        }
    };
}

macro_rules! stories {
    ($(($state:literal, $title:literal, $purpose:literal, $draw:expr)),* $(,)?) => {
        &[$(
            sized!($state, $title, $purpose, "compact", "Compact", SizeClass::Compact, $draw),
            sized!($state, $title, $purpose, "regular", "Regular", SizeClass::Regular, $draw),
            sized!($state, $title, $purpose, "wide", "Wide", SizeClass::Wide, $draw),
        )*]
    };
}

pub(super) const STORIES: &[Story] = stories!(
    (
        "list-saving",
        "Checklist, tick saving",
        "A tick drawn at once while the host writes it: the facts say Saving.",
        |t, size| scene(
            t,
            size,
            &held(&checklist(), 3, |l| l.edit.writing =
                Some(writing(checklist())))
        )
    ),
    (
        "list-item-open",
        "Checklist, item in edit",
        "An item renamed in its row, with Cancel and Remove beside the field.",
        |t, size| scene(
            t,
            size,
            &held(&checklist(), 3, |l| l.edit.open =
                Some(EditTarget::Item { index: 2 }))
        )
    ),
    (
        "table-cell-open",
        "Table, cell in edit",
        "A budget cell open for typing; Enter saves, Tab moves on. At Compact cells stay read-only.",
        |t, size| scene(
            t,
            size,
            &held(&budget(), 3, |l| l.edit.open = Some(EditTarget::Cell {
                row: 1,
                column: "budget".to_owned()
            }))
        )
    ),
    (
        "table-row-sheet",
        "Table, row sheet",
        "Edit row opens one field per column under the table.",
        |t, size| scene(
            t,
            size,
            &held(&budget(), 3, |l| l.edit.open =
                Some(EditTarget::Row { row: 0 }))
        )
    ),
    (
        "text-edit",
        "Text, in edit",
        "The markdown in a growing field with Save and Cancel.",
        |t, size| scene(
            t,
            size,
            &held(&notes(), 2, |l| l.edit.open = Some(EditTarget::Markdown))
        )
    ),
    (
        "versions",
        "Versions held",
        "The version button opened: three versions, the current one and none unheld.",
        |t, size| scene(t, size, &held(&notes(), 3, |l| l.versions_open = true))
    ),
    (
        "version-preview",
        "Earlier version, previewed",
        "Version 2 drawn read-only under its banner with Back to latest.",
        |t, size| scene(t, size, &held(&notes(), 3, |l| l.preview = Some(2)))
    ),
    (
        "stale",
        "Edit put back",
        "The store moved on: the edit was put back and the notice names the version now.",
        |t, size| scene(
            t,
            size,
            &held(&budget(), 3, |l| {
                l.edit.refused = Some(ArtifactProblem::Stale);
                l.edit.stale_at = Some(4);
            })
        )
    ),
    (
        "metrics",
        "Metrics",
        "Four stat tiles, each change toned by the direction the agent called good.",
        |t, size| scene(t, size, &held(&metrics(), 1, |_| {}))
    ),
    (
        "dashboard",
        "Dashboard",
        "Tiles across the top, the budget over two tracks and the checklist beside it.",
        |t, size| scene(t, size, &held(&dashboard(), 1, |_| {}))
    ),
    (
        "image",
        "Image",
        "A chart image held inline, named by its alt text with its caption under it.",
        |t, size| scene(t, size, &held(&image(), 1, |_| {}))
    ),
);
