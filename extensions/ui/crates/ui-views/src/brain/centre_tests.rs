//! The Brain in the centre: cards, the list, the graph and the asks before a
//! change.

use systemprompt_screens::brain::{Availability, Load};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_tour::probe::{find, has, tokens};

use super::facts::fact_key;
use super::{
    BrainHost, BrainIntent, BrainLayout, BrainPage, BrainTab, CARDS_KEY, FactAction, FactRow,
    FactState, Place, brain_page,
};
use crate::drive::When;
use crate::transcript::RowRef;

const CENTRE: (f32, f32) = (1100.0, 900.0);
const PANE: (f32, f32) = (320.0, 900.0);

pub(super) struct CentreApp {
    page: BrainPage,
    search: TextEdit,
    size: SizeClass,
    pub(super) sent: Vec<BrainIntent>,
}

const fn search(app: &mut CentreApp) -> &mut TextEdit {
    &mut app.search
}

const fn graph(app: &mut CentreApp) -> &mut systemprompt_ui_components::graph::GraphState {
    &mut app.page.graph
}

fn send(app: &mut CentreApp, intent: BrainIntent) {
    app.sent.push(intent);
}

fn slot(app: &mut CentreApp, _: usize) -> &mut TextEdit {
    &mut app.search
}

pub(super) fn fact(id: &str, subject: &str, topics: &[&str], source: Option<&str>) -> FactRow {
    FactRow {
        id: RowRef(id.to_owned()),
        statement: format!("{subject} fact {id}"),
        kind: "decision".to_owned(),
        kind_name: "Decision".to_owned(),
        subject: subject.to_owned(),
        source: "From a session".to_owned(),
        status: FactState::Proposed,
        pinned: false,
        when: When {
            ago_ms: 60_000,
            absolute: "1 Jan 2026, 09:00".to_owned(),
        },
        topics: topics.iter().map(|t| (*t).to_owned()).collect(),
        source_key: source.map(str::to_owned),
        can_confirm: true,
        can_remove: true,
        can_govern: true,
        review: None,
    }
}

pub(super) fn facts() -> Vec<FactRow> {
    vec![
        fact("a", "client:acme", &["billing"], Some("session:1")),
        fact("b", "client:acme", &[], Some("session:1")),
        fact("c", "client:zenith", &["billing"], None),
    ]
}

pub(super) fn page(layout: BrainLayout) -> BrainPage {
    let tab = if layout == BrainLayout::Graph {
        BrainTab::Graph
    } else {
        BrainTab::Facts
    };
    BrainPage {
        availability: Availability::Ready,
        facts: Load::Ready(facts()),
        place: Place::Centre,
        layout,
        tab,
        ..BrainPage::default()
    }
}

fn view(app: &CentreApp, _: &mut Cx<CentreApp>) -> El {
    brain_page(
        tokens(Embedded::Systemprompt, false),
        &app.page,
        &app.search,
        HOST,
        app.size,
    )
}

pub(super) const HOST: BrainHost<CentreApp> = BrainHost {
    search,
    graph,
    send,
    subject: search,
    field: slot,
    edit_field: slot,
    note: search,
    find: search,
};

impl CentreApp {
    pub(super) fn of(page: BrainPage) -> Self {
        Self {
            page,
            search: TextEdit::default(),
            size: SizeClass::Regular,
            sent: Vec::new(),
        }
    }

    pub(super) const fn page(&self) -> &BrainPage {
        &self.page
    }
}

pub(super) fn drawn_at(page: BrainPage, size: SizeClass) -> Runtime<CentreApp> {
    let room = if page.place == Place::Pane {
        PANE
    } else {
        CENTRE
    };
    let app = CentreApp {
        page,
        search: TextEdit::default(),
        size,
        sent: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, room, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

pub(super) fn drawn(page: BrainPage) -> Runtime<CentreApp> {
    drawn_at(page, SizeClass::Regular)
}

#[test]
fn the_centre_draws_the_facts_as_cards_with_their_actions() {
    let rt = drawn(page(BrainLayout::Cards));
    assert!(has(&rt, &format!("{CARDS_KEY}-decision")));
    assert!(has(&rt, "brain-layout"), "the facts have their own switch");
    for id in ["a", "b", "c"] {
        assert!(has(&rt, &fact_key(id)), "no card for {id}");
    }
    for action in ["confirm", "pin", "remove"] {
        assert!(has(&rt, action), "a card offers no {action}");
    }
    assert!(!has(&rt, "remove-yes"), "nothing is asked until Remove");
}

#[test]
fn the_list_layout_draws_rows_in_place_of_cards() {
    let mut page = page(BrainLayout::List);
    page.place = Place::Pane;
    let rt = drawn(page);
    assert!(!has(&rt, &format!("{CARDS_KEY}-decision")));
    assert!(!has(&rt, "brain-graph-page"));
    assert!(has(&rt, super::FACTS_KEY));
    assert!(has(&rt, &fact_key("a")));
}

#[test]
fn a_card_asks_before_its_fact_is_removed() {
    let mut page = page(BrainLayout::Cards);
    page.removing = Some(RowRef("b".to_owned()));
    let rt = drawn(page);
    assert!(has(&rt, "remove-ask"));
    assert!(has(&rt, "remove-yes"));
    assert!(has(&rt, "remove-no"));
}

#[test]
fn a_change_in_flight_holds_its_card() {
    let mut page = page(BrainLayout::Cards);
    page.acting = Some((RowRef("a".to_owned()), FactAction::Confirm));
    let rt = drawn(page);
    assert_eq!(
        find(&rt, &fact_key("a")).label.as_deref(),
        Some("client:acme fact a")
    );
    assert!(has(&rt, "confirm"));
}
