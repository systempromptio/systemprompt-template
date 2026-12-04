// The governance centre on the page scaffold: two section cards under one
// heading style, the rules stacked over the decisions at every width, a table
// whose outcome, call and age never overlap at the smallest desktop window, a
// designed empty rules state and a session toggle apart from the outcome
// switch.

use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{
    DECISION_KEY, GOVERNANCE_KEY, GovernanceHost, GovernanceIntent, decision_detail,
    governance_centre,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::governance_host::GovernanceApp;
use crate::views_support::{BRAND, REGULAR, find, has, read, run};

struct Centre {
    app: GovernanceApp,
    search: TextEdit,
}

fn centre_view(s: &Centre, _: &mut Cx<Centre>) -> El {
    let host = GovernanceHost {
        search: |s: &mut Centre| &mut s.search,
        send: |s: &mut Centre, intent| s.app.intents.push(intent),
    };
    governance_centre(s.app.tokens(), &s.app.detail, &s.search, host, s.app.size)
}

// Why: the centre drawn where the window leaves the content column about
// as wide as at the smallest desktop window with the sidebar open.
const NARROW: (f32, f32) = (720.0, 700.0);

fn card_title(rt: &Runtime<Centre>, card: &str) -> [f32; 4] {
    let card = find(rt, card);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("title") && e.path.starts_with(&card.path))
        .unwrap_or_else(|| panic!("{:?} has no title", card.key))
        .rect
}

#[test]
fn the_rules_and_decisions_are_two_cards_one_above_the_other() {
    for (size, window) in [
        (SizeClass::Regular, NARROW),
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, crate::views_support::WIDE),
    ] {
        let state = Centre {
            app: GovernanceApp::new(BRAND, false, size),
            search: TextEdit::default(),
        };
        let rt = run(state, centre_view, window, false);
        let rules = card_title(&rt, "governance-rules-card");
        let decisions = card_title(&rt, "governance-decisions-card");
        assert!(
            (rules[3] - decisions[3]).abs() < 0.5,
            "{size:?}: the two headings share one style"
        );
        let card = find(&rt, "governance-rules-card").rect;
        assert!(
            (card[0] - decisions[0]).abs() < 0.5 && rules[1] < decisions[1],
            "{size:?}: stacked, the rules card stands over the decisions heading at one edge"
        );
        let search = find(&rt, "governance-search").rect;
        assert!(
            search[1] + search[3] <= rules[1].min(decisions[1]),
            "{size:?}: the toolbar's search stands over both cards"
        );
    }
}

#[test]
fn the_centre_is_a_page_with_a_toolbar_and_a_ruled_table() {
    for (size, window) in [
        (SizeClass::Regular, NARROW),
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, crate::views_support::WIDE),
    ] {
        let state = Centre {
            app: GovernanceApp::new(BRAND, false, size),
            search: TextEdit::default(),
        };
        let rt = run(state, centre_view, window, false);
        assert_eq!(find(&rt, GOVERNANCE_KEY).role, "main");
        assert_eq!(find(&rt, "governance-find").role, "toolbar");
        assert!(has(&rt, "governance-filter-outcome"));
        assert!(has(&rt, "governance-filter-session"));
        let page = find(&rt, GOVERNANCE_KEY).rect;
        let column = find(&rt, &format!("{GOVERNANCE_KEY}-column")).rect;
        assert!(
            column[0] - page[0] < page[2] / 4.0,
            "{size:?}: the page column starts at the leading edge"
        );
        let head = find(&rt, "governance-table-head").rect;
        let heading = card_title(&rt, "governance-decisions-card");
        assert!(
            (heading[0] - head[0]).abs() < 0.5,
            "{size:?}: the decisions heading shares the table's leading edge"
        );
        assert_eq!(
            has(&rt, "governance-col-rule"),
            size.is_wide(),
            "{size:?}: the rule has a column only where the page is wide"
        );
        for key in ["outcome", "call", "when"] {
            let col = find(&rt, &format!("governance-col-{key}"));
            assert_eq!(col.role, "columnheader");
            assert!(
                (col.rect[1] + col.rect[3] / 2.0 - (head[1] + head[3] / 2.0)).abs() < 0.5,
                "{size:?}: {key} heading is centred in the header row"
            );
        }
        let chip = find(&rt, "decision-d1-action").rect;
        let call = find(&rt, "decision-d1-call").rect;
        let when = find(&rt, "decision-d1-when").rect;
        assert!(
            chip[0] + chip[2] < call[0] && call[0] + call[2] <= when[0],
            "{size:?}: the outcome pill, the call and the age never overlap"
        );
        assert!(has(&rt, "decision-d1-rule"), "{size:?}: the rule is shown");
        assert!(has(&rt, "governance-decisions-card"));
    }
}

#[test]
fn no_rules_of_its_own_is_a_designed_state_that_leads_to_the_rules() {
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Regular);
    app.detail.applied.clear();
    let state = Centre {
        app,
        search: TextEdit::default(),
    };
    let mut rt = run(state, centre_view, REGULAR, false);
    assert_eq!(find(&rt, "rules-empty").role, "status");
    assert!(has(&rt, "rules-empty-title"));
    Run::tap(&mut rt, "governance-open-rules");
    rt.frame(0.0);
    assert!(read(&mut rt, |s: &Centre| s
        .app
        .intents
        .contains(&GovernanceIntent::OpenRules)));
}

fn pill_fill(rt: &Runtime<Centre>) -> systemprompt_ui_views::components::theme::rune::Color {
    let chip = find(rt, "governance-filter-session");
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("pill") && e.path.starts_with(&chip.path))
        .unwrap_or_else(|| panic!("the session chip has no pill"))
        .fill
}

#[test]
fn the_session_toggle_turns_back_to_every_decision() {
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Regular);
    app.detail.wide.filter = systemprompt_ui_views::governance::DecisionFilter::Session;
    let state = Centre {
        app,
        search: TextEdit::default(),
    };
    let resting = Centre {
        app: GovernanceApp::new(BRAND, false, SizeClass::Regular),
        search: TextEdit::default(),
    };
    let off = run(resting, centre_view, REGULAR, false);
    let mut rt = run(state, centre_view, REGULAR, false);
    assert_ne!(pill_fill(&rt), pill_fill(&off));
    Run::tap(&mut rt, "governance-filter-session");
    rt.frame(0.0);
    assert!(read(&mut rt, |s: &Centre| s
        .app
        .intents
        .contains(&GovernanceIntent::ShowAllDecisions)));
}

// Why: the narrowest the working pane is drawn.
const PANE: (f32, f32) = (320.0, 700.0);

fn decision_view(s: &GovernanceApp, _: &mut Cx<GovernanceApp>) -> El {
    decision_detail(
        s.tokens(),
        &s.detail,
        s.size,
        |s: &mut GovernanceApp, intent| {
            s.intents.push(intent);
        },
    )
}

#[test]
fn an_opened_decision_is_a_record_of_fact_rows_that_fits_the_pane() {
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Regular);
    app.detail
        .decisions
        .retain(|d| d.id == RowRef("d2".to_owned()));
    let mut rt = run(app, decision_view, PANE, false);
    let page = find(&rt, DECISION_KEY).rect;
    for key in [
        "decision-fact-call",
        "decision-fact-rule",
        "decision-fact-source",
        "decision-fact-when",
        "decision-fact-why",
    ] {
        let fact = find(&rt, key).rect;
        assert!(
            fact[0] >= page[0] && fact[0] + fact[2] <= page[0] + page[2] + 0.5,
            "{key} stays inside the pane"
        );
    }
    Run::tap(&mut rt, "decision-d2-ask");
    rt.frame(0.0);
    assert!(read(&mut rt, |a: &GovernanceApp| a.intents.contains(
        &GovernanceIntent::AskForAccess(RowRef("d2".to_owned()))
    )));
}

fn inside(rt: &Runtime<Centre>, outer: &str) {
    let card = find(rt, outer);
    let right = card.rect[0] + card.rect[2] + 0.5;
    for e in rt.elements() {
        if e.path.starts_with(&card.path) {
            assert!(
                e.rect[0] + e.rect[2] <= right,
                "{:?} is wider than {outer}",
                e.key
            );
        }
    }
}

#[test]
fn an_open_decision_folds_the_rule_under_the_call_and_nothing_overflows_its_card() {
    for (size, window) in [
        (SizeClass::Regular, NARROW),
        (SizeClass::Regular, (1000.0, 700.0)),
        (SizeClass::Wide, crate::views_support::WIDE),
    ] {
        let mut app = GovernanceApp::new(BRAND, false, size);
        app.detail.wide.selected = Some(RowRef("d1".to_owned()));
        let state = Centre {
            app,
            search: TextEdit::default(),
        };
        let rt = run(state, centre_view, window, false);
        assert!(
            !has(&rt, "governance-col-rule"),
            "{size:?}: with the pane open the rule is the call's second line"
        );
        assert!(has(&rt, "decision-d1-rule"));
        inside(&rt, "governance-rules-card");
        inside(&rt, "governance-decisions-card");
    }
}

#[test]
fn no_rules_of_its_own_fits_its_card_at_the_smallest_window() {
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Regular);
    app.detail.applied.clear();
    let state = Centre {
        app,
        search: TextEdit::default(),
    };
    let rt = run(state, centre_view, (1000.0, 700.0), false);
    assert!(has(&rt, "rules-empty-line"));
    inside(&rt, "governance-rules-card");
}

#[test]
fn no_decisions_is_the_designed_empty_state_without_a_header() {
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Wide);
    app.detail.decisions.clear();
    let state = Centre {
        app,
        search: TextEdit::default(),
    };
    let rt = run(state, centre_view, crate::views_support::WIDE, false);
    assert_eq!(find(&rt, "decisions-empty").role, "status");
    assert!(has(&rt, "decisions-empty-title"));
    assert!(has(&rt, "decisions-empty-glyph"));
    assert!(!has(&rt, "governance-table-head"));
}
