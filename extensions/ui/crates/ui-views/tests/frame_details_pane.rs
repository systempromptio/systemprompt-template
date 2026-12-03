// The details panel as a definition list in section cards, with Todos and
// Changes under section titles and their empty lines inside the cards, and
// the empty working pane as a designed empty state: a glyph, a title, one
// line and the destinations as compact list rows.

use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, text};
use systemprompt_ui_views::frame::work::{
    DestinationView, WorkIntent, WorkPane, WorkSubject, work_pane_offering,
};
use systemprompt_ui_views::frame::{DetailFacts, SizeClass, details_panel_with};

use crate::common::{BRAND, DESKTOP, Host, apply, find, has, run};
use crate::work_support;

fn facts() -> DetailFacts {
    DetailFacts {
        locale: Locale::En,
        project: Some("acme".to_owned()),
        model: Some("a model".to_owned()),
        mode: None,
        tokens: None,
        cost_microdollars: None,
        todos: Vec::new(),
        governance: SyncLine::SignedOut,
        record: None,
    }
}

fn details_view(host: &Host, _: &mut Cx<Host>) -> El {
    details_panel_with(host.tokens(), &facts(), Some(&[]), host.size, apply)
}

fn inside(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0]
        && inner[1] >= outer[1]
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}

#[test]
fn the_details_are_a_definition_list_in_a_card_with_titled_sections() {
    for dark in [false, true] {
        let rt = run(Host::new(BRAND, dark), details_view, DESKTOP);
        let card = find(&rt, "facts-card").rect;
        for key in ["fact-project", "fact-model", "fact-governance"] {
            let row = find(&rt, key);
            assert!(inside(card, row.rect), "{key} sits outside the facts card");
        }
        let project = find(&rt, "fact-project").rect;
        let model = find(&rt, "fact-model").rect;
        assert!(
            (project[0] - model[0]).abs() < 0.5,
            "the rows share one edge"
        );
        assert!(has(&rt, "facts-rule-1"), "a hairline divides the rows");
        for title in ["todos-title", "changes-title"] {
            let heading = find(&rt, title);
            assert_eq!(heading.role, "heading");
            assert!(
                heading.rect[1] > card[1] + card[3] - 0.5,
                "{title} follows the facts"
            );
        }
        assert!(inside(
            find(&rt, "todos-card").rect,
            find(&rt, "no-todos").rect
        ));
        assert!(inside(
            find(&rt, "changes-card").rect,
            find(&rt, "no-changes").rect
        ));
    }
}

struct PaneHost {
    pane: WorkPane,
    offered: Vec<DestinationView>,
    intents: Vec<WorkIntent>,
}

fn send(host: &mut PaneHost, intent: WorkIntent) {
    host.intents.push(intent);
}

fn pane_view(host: &PaneHost, _: &mut Cx<PaneHost>) -> El {
    let t = work_support::tokens(BRAND, false);
    let body = text("The document's text").key("body");
    work_pane_offering(
        t,
        &host.pane,
        body,
        &host.offered,
        (SizeClass::Regular, send),
    )
}

fn pane_host(offered: &[DestinationView]) -> PaneHost {
    PaneHost {
        pane: WorkPane::new(),
        offered: offered.to_vec(),
        intents: Vec::new(),
    }
}

#[test]
fn the_empty_pane_is_a_glyph_a_title_a_line_and_destination_rows() {
    let offered = [DestinationView::Drive, DestinationView::Brain];
    let mut rt = work_support::run(pane_host(&offered), pane_view, false);
    assert!(has(&rt, "work-empty-glyph"));
    assert_eq!(
        find(&rt, "work-empty-title").text.as_deref(),
        Some("Nothing open here")
    );
    assert!(
        find(&rt, "work-empty")
            .label
            .as_deref()
            .is_some_and(|l| l.starts_with("Open a document"))
    );
    let pane = find(&rt, "work-pane").rect;
    for key in ["work-empty-drive", "work-empty-brain"] {
        let row = find(&rt, key);
        assert_eq!(row.role, "button", "{key}");
        assert!(
            row.rect[3] <= 40.0,
            "{key} is a compact row, not a tall button"
        );
        assert!(inside(pane, row.rect), "{key}");
    }
    assert_eq!(
        find(&rt, "work-empty-brain").label.as_deref(),
        Some("Open Brain")
    );
    work_support::click(&mut rt, "work-empty-brain");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [WorkIntent::Open(WorkSubject::Destination(
                DestinationView::Brain
            ))]
        );
    });
}

#[test]
fn an_empty_pane_with_nothing_offered_draws_no_destination_list() {
    let rt = work_support::run(pane_host(&[]), pane_view, true);
    assert!(has(&rt, "work-empty"));
    assert!(!has(&rt, "work-empty-actions") && !has(&rt, "work-empty-caption"));
}
