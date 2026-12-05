use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_ui_tour::probe::{has_state, keyed_node};
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{
    GOVERNANCE_KEY, GovernanceHost, GovernanceIntent, PageLoad, PolicyRefusal, PolicySource,
    governance_centre,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::governance_host::{GovernanceApp, detail};
use crate::views_support::{BRAND, find, focused, has, press, read, run};

const WINDOW: (f32, f32) = (1000.0, 700.0);
const SLACK: f32 = 0.5;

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

fn centre(app: GovernanceApp) -> Runtime<Centre> {
    let state = Centre {
        app,
        search: TextEdit::default(),
    };
    run(state, centre_view, WINDOW, false)
}

fn ready() -> GovernanceApp {
    GovernanceApp::new(BRAND, false, SizeClass::Regular)
}

fn sent(rt: &mut Runtime<Centre>, intent: &GovernanceIntent) -> bool {
    read(rt, |s: &Centre| s.app.intents.contains(intent))
}

fn tab_to(rt: &mut Runtime<Centre>, key: &str) {
    for _ in 0..40 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key), "Tab reaches {key}");
}

#[test]
fn governance_page_has_its_title_and_main_region() {
    let rt = centre(ready());
    assert_eq!(find(&rt, GOVERNANCE_KEY).role, "main");
    let title = find(&rt, &format!("{GOVERNANCE_KEY}-title"));
    assert_eq!(title.role, "heading");
    assert_eq!(title.level, Some(1));
    assert_ne!(title.label.unwrap_or_default().len(), 0);
    assert!(has(&rt, &format!("{GOVERNANCE_KEY}-column")));
    assert_eq!(find(&rt, "governance-find").role, "toolbar");
}

#[test]
fn governance_decision_row_opens_by_keyboard() {
    let mut rt = centre(ready());
    tab_to(&mut rt, "decision-d1");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(sent(
        &mut rt,
        &GovernanceIntent::OpenDecision(RowRef("d1".to_owned()))
    ));
}

#[test]
fn governance_open_rules_in_the_empty_state_acts_by_keyboard() {
    let mut app = ready();
    app.detail.applied.clear();
    let mut rt = centre(app);
    tab_to(&mut rt, "governance-open-rules");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(sent(&mut rt, &GovernanceIntent::OpenRules));
}

#[test]
fn governance_nothing_is_wider_than_its_card_or_the_window() {
    let rt = centre(ready());
    let all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[2] > 0.0)
        .collect();
    for e in &all {
        assert!(
            e.rect[0] + e.rect[2] <= WINDOW.0 + SLACK,
            "{:?} ends past the window: {:?}",
            e.key,
            e.rect
        );
    }
    let cards: Vec<_> = all
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.ends_with("-card")))
        .collect();
    assert!(cards.len() >= 2, "the rules and decisions cards are drawn");
    for card in cards {
        let edge = card.rect[0] + card.rect[2];
        for e in all
            .iter()
            .filter(|e| e.path.starts_with(&card.path) && e.path != card.path)
        {
            let right = e.rect[0] + e.rect[2];
            assert!(
                e.rect[0] >= card.rect[0] - SLACK && right <= edge + SLACK,
                "{:?} leaves {:?}: {:?} in {:?}",
                e.key,
                card.key,
                e.rect,
                card.rect
            );
        }
    }
}

#[test]
fn governance_open_decision_reads_selected_and_the_others_do_not() {
    let mut app = ready();
    app.detail.wide.selected = Some(RowRef("d2".to_owned()));
    let rt = centre(app);
    assert!(find(&rt, "decision-d2").item_selected);
    assert!(!find(&rt, "decision-d1").item_selected);
    let tree = rt.accessibility_json();
    let row = keyed_node(&tree, "decision-d2").unwrap_or_else(|| panic!("no decision-d2"));
    assert!(has_state(row, "selected"), "{row:#}");
}

#[test]
fn governance_focus_lands_on_the_row_tabbed_to() {
    let mut rt = centre(ready());
    tab_to(&mut rt, "decision-d2");
    assert!(find(&rt, "decision-d2").focused);
    assert!(!find(&rt, "decision-d1").focused);
}

#[test]
fn governance_no_decisions_and_no_rules_draw_their_empty_states() {
    let mut app = ready();
    app.detail.applied.clear();
    app.detail.decisions.clear();
    let rt = centre(app);
    assert_eq!(find(&rt, "rules-empty").role, "status");
    assert!(has(&rt, "rules-empty-title"));
    assert!(has(&rt, "decisions-empty"));
    assert!(!has(&rt, "decision-d1"));
}

#[test]
fn governance_failed_load_draws_the_failure_and_retries() {
    let mut app = ready();
    app.detail = detail(PageLoad::Failed {
        cause: "The audit log did not answer".to_owned(),
    });
    let mut rt = centre(app);
    assert!(has(&rt, "governance-failed"));
    assert!(!has(&rt, "decision-d1"));
    tab_to(&mut rt, "governance-retry");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(sent(&mut rt, &GovernanceIntent::RetryLoad));
}

#[test]
fn governance_refused_and_stale_loads_draw_their_designed_states() {
    let mut app = ready();
    app.detail = detail(PageLoad::Refused(PolicyRefusal {
        rule: Rule::new("audit", "*", Action::Deny),
        source: PolicySource::Organisation,
        scope: "the audit log of every session".to_owned(),
    }));
    let rt = centre(app);
    assert!(has(&rt, "governance-ask"));
    assert!(!has(&rt, "decision-d1"));
    let mut app = ready();
    app.detail = detail(PageLoad::Stale {
        since: Ago::Minutes(5),
        cause: "The instance could not be reached.".to_owned(),
    });
    let rt = centre(app);
    assert!(has(&rt, "governance-stale"));
    assert!(has(&rt, "decision-d1"));
}
