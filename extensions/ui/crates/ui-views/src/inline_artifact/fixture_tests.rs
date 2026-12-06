//! The app, host and artifact fixtures the inline artifact tests share.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactIntent, ArtifactProblem, ArtifactState, SortDir, Sorting,
    Value,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_tour::probe::{has, tokens};

use super::{ArtifactEdits, InlineHost, Lens, Route};

pub(super) const SIZES: [SizeClass; 3] = [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide];

pub(super) struct InlineFixture {
    pub state: ArtifactState,
    pub edits: ArtifactEdits,
    pub size: SizeClass,
    pub problem: Option<ArtifactProblem>,
}

const fn edits(app: &mut InlineFixture) -> &mut ArtifactEdits {
    &mut app.edits
}

fn send(_: &mut InlineFixture, _: ArtifactIntent) {}

pub(super) const fn host() -> InlineHost<InlineFixture> {
    InlineHost {
        send: Route::Direct(send),
        edits: Lens::Direct(edits),
    }
}

pub(super) const fn route() -> Route<InlineFixture> {
    Route::Direct(send)
}

pub(super) fn id() -> RowRef {
    RowRef("art_1".to_owned())
}

pub(super) fn table() -> ArtifactBody {
    let column = |key: &str, numeric| ArtifactColumn {
        key: key.to_owned(),
        heading: key.to_owned(),
        numeric,
    };
    let line = |region: &str, revenue| vec![Value::Text(region.to_owned()), Value::Number(revenue)];
    ArtifactBody::Table {
        columns: vec![column("region", false), column("revenue", true)],
        rows: vec![
            line("eu-west", 120.0),
            line("us-east", 340.0),
            line("ap-south", 80.0),
        ],
    }
}

pub(super) fn app(size: SizeClass, body: Option<ArtifactBody>) -> InlineFixture {
    let mut state = ArtifactState::default();
    match body {
        Some(body) => state.hold(id(), "Revenue".to_owned(), 2, body),
        None => state.note(
            id(),
            "Revenue".to_owned(),
            systemprompt_ui_sections::artifact::BodyKind::Table,
            2,
        ),
    }
    InlineFixture {
        state,
        edits: ArtifactEdits::new(),
        size,
        problem: None,
    }
}

pub(super) fn sorted(app: &mut InlineFixture) {
    if let Some(art) = app.state.items.get_mut(&id()) {
        art.look.expanded = true;
        art.look.sort = Some(Sorting {
            column: "revenue".to_owned(),
            dir: SortDir::Descending,
        });
    }
}

pub(super) fn run(
    app: InlineFixture,
    view: fn(&InlineFixture, &mut Cx<InlineFixture>) -> El,
) -> Runtime<InlineFixture> {
    let mut rt = Runtime::new(app, view, (720.0, 900.0), Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

pub(super) fn block_view(app: &InlineFixture, _: &mut Cx<InlineFixture>) -> El {
    let t = tokens(Embedded::Systemprompt, false);
    let art = app.state.get(&id()).expect("held");
    super::inline_artifact(
        t,
        (Locale::En, app.size),
        art,
        (&app.edits, app.problem),
        host(),
    )
}

pub(super) fn count_view(app: &InlineFixture, _: &mut Cx<InlineFixture>) -> El {
    let t = tokens(Embedded::Systemprompt, false);
    let mut layer = Vec::new();
    let count = super::artifacts_count(t, Locale::En, &app.state, app.size, (route(), &mut layer));
    root(
        systemprompt_ui_components::theme::rune::col().children(count),
        layer,
    )
}

pub(super) fn present(rt: &Runtime<InlineFixture>, key: &str) -> bool {
    has(rt, key)
}
