//! The Brain's tabs, grouping by kind, the proposals filter and translated
//! status chips.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_tour::probe::{find, has};

use super::centre_tests::{drawn, fact, page};
use super::facts::{grouped, shown};
use super::model::FactState;
use super::{
    BLOAT_ANALYSIS, BrainLayout, BrainTab, FactForm, FilterChip, KindInfo, MemoryProposal,
    ProposalEffect, ProposalQueue, TABS_KEY, proposal_key, strings, tab_key,
};
use crate::drive::When;
use crate::transcript::RowRef;

fn proposal(id: &str, source: &str) -> MemoryProposal {
    MemoryProposal {
        id: RowRef(id.to_owned()),
        remember: format!("proposal {id}"),
        kind: "Fact changes".to_owned(),
        source: source.to_owned(),
        when: When {
            ago_ms: 60_000,
            absolute: "1 Jan 2026, 09:00".to_owned(),
        },
        change: ProposalEffect::FactActions,
    }
}

fn queue() -> ProposalQueue {
    ProposalQueue {
        cards: Load::Ready(vec![
            proposal("keep", "weekly_failures"),
            proposal("bloat", BLOAT_ANALYSIS),
        ]),
        ..ProposalQueue::default()
    }
}

#[test]
fn each_tab_draws_its_own_panel() {
    for tab in BrainTab::ALL {
        let mut shown = page(BrainLayout::Cards);
        shown.tab = tab;
        let rt = drawn(shown);
        assert!(has(&rt, TABS_KEY), "{tab:?} keeps the tabs");
        assert!(has(&rt, &tab_key(tab)), "{tab:?} draws its panel");
        for other in BrainTab::ALL.into_iter().filter(|o| *o != tab) {
            assert!(!has(&rt, &tab_key(other)), "{tab:?} also drew {other:?}");
        }
    }
}

#[test]
fn facts_are_grouped_by_kind_in_name_order() {
    let mut facts = vec![
        fact("a", "client:acme", &[], None),
        fact("b", "client:acme", &[], None),
    ];
    facts[1].kind = "budget".to_owned();
    facts.push(fact("c", "client:zenith", &[], None));
    let all = shown(&facts, &Pick::All, None);
    let groups = grouped(&all);
    let names: Vec<(&str, usize)> = groups.iter().map(|(k, f)| (*k, f.len())).collect();
    assert_eq!(names, vec![("budget", 1), ("decision", 2)]);
    let only = shown(&facts, &Pick::Some(vec!["budget".to_owned()]), None);
    assert_eq!(only.len(), 1);
    let mut page = page(BrainLayout::List);
    page.facts = Load::Ready(facts);
    let rt = drawn(page);
    assert!(has(&rt, "group-budget"));
    assert!(has(&rt, "group-decision"));
}

#[test]
fn bloat_rows_never_reach_review() {
    let queue = queue();
    assert_eq!(queue.open_count(), 1);
    let mut shown = page(BrainLayout::Cards);
    shown.tab = BrainTab::Review;
    shown.admin = true;
    shown.queue = queue;
    let rt = drawn(shown);
    assert!(has(&rt, &proposal_key("keep")));
    assert!(!has(&rt, &proposal_key("bloat")));
    assert!(has(&rt, "accept"), "Accept is a labelled button");
    assert!(
        has(&rt, "accepting"),
        "each proposal says what accepting does"
    );
}

#[test]
fn status_chips_are_translated() {
    assert_eq!(strings::status(Locale::En, FactState::Stale), "Out of date");
    assert_eq!(strings::status(Locale::Es, FactState::Retired), "Retirado");
    let mut shown = page(BrainLayout::List);
    shown.filters = vec![FilterChip {
        id: RowRef("stale".to_owned()),
        label: "stale".to_owned(),
        on: true,
    }];
    shown.locale = Locale::Fr;
    let rt = drawn(shown);
    assert_eq!(
        find(&rt, "filter-stale").label.as_deref(),
        Some("Périmé, 0")
    );
}

#[test]
fn activity_says_when_recalls_arrive() {
    let mut shown = page(BrainLayout::Cards);
    shown.tab = BrainTab::Activity;
    shown.recalls = Load::Ready(Vec::new());
    let rt = drawn(shown);
    assert!(has(&rt, "brain-recalls-empty"));
    assert!(
        !has(&rt, "brain-audience"),
        "only an admin picks whose recalls"
    );
}

#[test]
fn the_add_form_shows_once_asked() {
    let mut shown = page(BrainLayout::Cards);
    assert!(has(&drawn(shown.clone()), "brain-add"));
    shown.form = Some(FactForm {
        kinds: vec![KindInfo {
            id: "decision".to_owned(),
            name: "Decision".to_owned(),
            description: "Something the team decided".to_owned(),
            subject: "project".to_owned(),
            fields: Vec::new(),
        }],
        ..FactForm::default()
    });
    let rt = drawn(shown);
    assert!(has(&rt, "brain-add-form"));
    assert!(has(&rt, "form-kind-decision"));
    assert!(!has(&rt, "brain-add"));
}
