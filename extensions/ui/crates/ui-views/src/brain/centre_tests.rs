//! The Brain in the centre: the facts as cards with what a person can do to
//! each, the card that asks before a fact is removed, the graph the same
//! facts make, and the page's own switch between the two.

use systemprompt_screens::brain::{Availability, Load};
use systemprompt_ui_components::graph::{EdgeStyle, NodeRole};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_tour::probe::{find, has, tokens};

use super::facts::fact_key;
use super::{
    BRAIN_GRAPH_KEY, BrainHost, BrainIntent, BrainLayout, BrainPage, CARDS_KEY, FactAction,
    FactRow, Place, brain_page, graph_model,
};
use crate::drive::When;
use crate::transcript::RowRef;

const CENTRE: (f32, f32) = (1100.0, 900.0);

struct App {
    page: BrainPage,
    search: TextEdit,
}

const fn search(app: &mut App) -> &mut TextEdit {
    &mut app.search
}

const fn graph(app: &mut App) -> &mut systemprompt_ui_components::graph::GraphState {
    &mut app.page.graph
}

fn send(_: &mut App, _: BrainIntent) {}

fn fact(id: &str, subject: &str, topics: &[&str], source: Option<&str>) -> FactRow {
    FactRow {
        id: RowRef(id.to_owned()),
        statement: format!("{subject} fact {id}"),
        kind: "decision".to_owned(),
        subject: subject.to_owned(),
        source: "From a session".to_owned(),
        status: "proposed".to_owned(),
        pinned: false,
        when: When {
            ago_ms: 60_000,
            absolute: "1 Jan 2026, 09:00".to_owned(),
        },
        topics: topics.iter().map(|t| (*t).to_owned()).collect(),
        source_key: source.map(str::to_owned),
        can_confirm: true,
        can_remove: true,
    }
}

fn facts() -> Vec<FactRow> {
    vec![
        fact("a", "client:acme", &["billing"], Some("session:1")),
        fact("b", "client:acme", &[], Some("session:1")),
        fact("c", "client:zenith", &["billing"], None),
    ]
}

fn page(layout: BrainLayout) -> BrainPage {
    BrainPage {
        availability: Availability::Ready,
        facts: Load::Ready(facts()),
        place: Place::Centre,
        layout,
        ..BrainPage::default()
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = BrainHost {
        search,
        graph,
        send,
    };
    brain_page(
        tokens(Embedded::Systemprompt, false),
        &app.page,
        &app.search,
        host,
        SizeClass::Regular,
    )
}

fn drawn(page: BrainPage) -> Runtime<App> {
    let app = App {
        page,
        search: TextEdit::default(),
    };
    let mut rt = Runtime::new(app, view, CENTRE, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

#[test]
fn the_centre_draws_the_facts_as_cards_with_their_actions() {
    let rt = drawn(page(BrainLayout::Cards));
    assert!(has(&rt, CARDS_KEY));
    assert!(has(&rt, "brain-layout"), "the centre has its own switch");
    for id in ["a", "b", "c"] {
        assert!(has(&rt, &fact_key(id)), "no card for {id}");
    }
    for action in ["confirm", "pin", "remove"] {
        assert!(has(&rt, action), "a card offers no {action}");
    }
    assert!(!has(&rt, "remove-yes"), "nothing is asked until Remove");
}

#[test]
fn the_pane_keeps_the_list_and_draws_no_switch() {
    let mut page = page(BrainLayout::Graph);
    page.place = Place::Pane;
    let rt = drawn(page);
    assert!(!has(&rt, CARDS_KEY));
    assert!(!has(&rt, "brain-layout"));
    assert!(!has(&rt, "brain-graph-page"));
    assert!(has(&rt, super::FACTS_KEY));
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

#[test]
fn the_switch_draws_the_graph_in_place_of_the_cards() {
    let rt = drawn(page(BrainLayout::Graph));
    assert!(has(&rt, "brain-graph-page"));
    assert!(has(&rt, "brain-graph-hint"));
    assert!(!has(&rt, CARDS_KEY));
    assert!(has(&rt, &format!("{BRAIN_GRAPH_KEY}-node-a")));
    assert!(has(
        &rt,
        &format!("{BRAIN_GRAPH_KEY}-node-subject:client:acme")
    ));
}

#[test]
fn the_graph_ties_facts_to_subjects_topics_and_a_shared_source() {
    let model = graph_model(&facts());
    let role = |id: &str| model.nodes.iter().find(|n| n.id == id).map(|n| n.role);
    assert_eq!(role("subject:client:acme"), Some(NodeRole::Hub));
    assert_eq!(role("subject:client:zenith"), Some(NodeRole::Hub));
    assert_eq!(role("topic:billing"), Some(NodeRole::Bridge));
    assert_eq!(role("a"), Some(NodeRole::Leaf));
    assert_eq!(model.nodes.len(), 6, "two subjects, one topic, three facts");
    let tied = |from: &str, to: &str, style: EdgeStyle| {
        model
            .edges
            .iter()
            .any(|e| e.from == from && e.to == to && e.style == style)
    };
    assert!(tied("a", "subject:client:acme", EdgeStyle::Solid));
    assert!(tied("c", "subject:client:zenith", EdgeStyle::Solid));
    assert!(tied("a", "topic:billing", EdgeStyle::Solid));
    assert!(tied("c", "topic:billing", EdgeStyle::Solid));
    assert!(tied("a", "b", EdgeStyle::Dashed), "one session, one thread");
    assert!(
        !model
            .edges
            .iter()
            .any(|e| e.style == EdgeStyle::Dashed && (e.from == "c" || e.to == "c")),
        "a fact with no shared source is tied to none"
    );
}

#[test]
fn the_same_facts_make_the_same_graph_in_any_order() {
    let forward = graph_model(&facts());
    let mut reversed = facts();
    reversed.reverse();
    let backward = graph_model(&reversed);
    let hubs = |m: &systemprompt_ui_components::graph::GraphModel| -> Vec<(String, usize)> {
        m.nodes
            .iter()
            .filter(|n| n.role != NodeRole::Leaf)
            .map(|n| (n.id.clone(), n.group))
            .collect()
    };
    assert_eq!(hubs(&forward), hubs(&backward));
    let group = |m: &systemprompt_ui_components::graph::GraphModel, id: &str| {
        m.nodes.iter().find(|n| n.id == id).map(|n| n.group)
    };
    assert_eq!(group(&forward, "c"), group(&backward, "c"));
}
