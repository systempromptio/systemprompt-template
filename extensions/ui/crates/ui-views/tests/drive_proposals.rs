// The review of the changes proposed to an open document: the tracked
// lines in the diff colours, Accept and Reject with the proposal's id,
// when "Accept all" shows, and the busy, failed and conflict states.

mod work_support;

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::drive::{
    ProposalCard, ProposalLine, ProposalLineKind, ProposalState, proposals,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::WorkIntent;

use crate::work_support::{
    BRAND, assert_focus_in_visual_order, assert_labelled, click, find, focus_order, has, matrix,
    run, tokens,
};

const DOC: &str = "doc-plan";

struct Host {
    brand: Embedded,
    dark: bool,
    cards: Vec<ProposalCard>,
    intents: Vec<WorkIntent>,
}

impl Host {
    const fn new(brand: Embedded, dark: bool, cards: Vec<ProposalCard>) -> Self {
        Self {
            brand,
            dark,
            cards,
            intents: Vec::new(),
        }
    }
}

fn apply(host: &mut Host, intent: WorkIntent) {
    host.intents.push(intent);
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    proposals(t, DOC, &host.cards, SizeClass::Regular, apply)
}

fn line(kind: ProposalLineKind, text: &str) -> ProposalLine {
    ProposalLine {
        kind,
        text: text.to_owned(),
    }
}

fn card(id: &str, state: ProposalState) -> ProposalCard {
    ProposalCard {
        id: id.to_owned(),
        author: "Planner".to_owned(),
        agent: true,
        message: Some("Tighten the launch date".to_owned()),
        opened: "2 minutes ago".to_owned(),
        state,
        lines: vec![
            line(ProposalLineKind::Context, "## Launch"),
            line(ProposalLineKind::Delete, "Ships in Q3."),
            line(ProposalLineKind::Insert, "Ships on 14 August."),
        ],
    }
}

fn two_open() -> Vec<ProposalCard> {
    vec![
        card("p1", ProposalState::Open),
        card("p2", ProposalState::Open),
    ]
}

#[test]
fn inserts_and_deletes_are_drawn_in_the_diff_colours() {
    for (brand, dark) in matrix() {
        let t = tokens(brand, dark);
        let rt = run(
            Host::new(brand, dark, vec![card("p1", ProposalState::Open)]),
            view,
            dark,
        );
        assert_labelled(&rt);
        let lines = find(&rt, "proposal-lines");
        assert_eq!(lines.role, "list");
        let deleted = find(&rt, "line-1");
        assert_eq!(deleted.role, "listitem");
        assert_eq!(deleted.label.as_deref(), Some("Removed: Ships in Q3."));
        assert_eq!(deleted.fill, t.diff.removed_bg);
        let inserted = find(&rt, "line-2");
        assert_eq!(
            inserted.label.as_deref(),
            Some("Added: Ships on 14 August.")
        );
        assert_eq!(inserted.fill, t.diff.added_bg);
        assert_eq!(
            find(&rt, "line-0").label.as_deref(),
            Some("Unchanged: ## Launch")
        );
    }
}

#[test]
fn a_card_names_its_author_and_message() {
    let rt = run(
        Host::new(BRAND, false, vec![card("p1", ProposalState::Open)]),
        view,
        false,
    );
    let group = find(&rt, "proposal-p1");
    assert_eq!(group.role, "group");
    assert_eq!(group.label.as_deref(), Some("Change proposed by Planner"));
    assert_eq!(
        find(&rt, "proposal-author").text.as_deref(),
        Some("Planner (agent), 2 minutes ago")
    );
    assert_eq!(
        find(&rt, "proposal-message").text.as_deref(),
        Some("Tighten the launch date")
    );
    assert_eq!(
        find(&rt, "proposals-count").text.as_deref(),
        Some("1 proposed change")
    );
}

#[test]
fn accept_and_reject_carry_the_proposal_id() {
    let mut rt = run(Host::new(BRAND, false, two_open()), view, false);
    assert_eq!(
        find(&rt, "proposal-accept-p2").label.as_deref(),
        Some("Accept the change from Planner")
    );
    click(&mut rt, "proposal-accept-p2");
    click(&mut rt, "proposal-reject-p1");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [
                WorkIntent::AcceptProposal("p2".to_owned()),
                WorkIntent::RejectProposal("p1".to_owned())
            ]
        );
    });
}

#[test]
fn accept_all_shows_for_two_or_more_and_names_the_document() {
    let rt = run(
        Host::new(BRAND, false, vec![card("p1", ProposalState::Open)]),
        view,
        false,
    );
    assert!(!has(&rt, "proposal-accept-all"));
    let mut rt = run(Host::new(BRAND, false, two_open()), view, false);
    assert_eq!(
        find(&rt, "proposals-count").text.as_deref(),
        Some("2 proposed changes")
    );
    click(&mut rt, "proposal-accept-all");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [WorkIntent::AcceptAllProposals {
                document: DOC.to_owned()
            }]
        );
    });
}

#[test]
fn accept_all_hides_while_any_card_is_busy() {
    for busy in [ProposalState::Accepting, ProposalState::Rejecting] {
        let cards = vec![card("p1", busy), card("p2", ProposalState::Open)];
        let rt = run(Host::new(BRAND, false, cards), view, false);
        assert!(!has(&rt, "proposal-accept-all"));
    }
}

#[test]
fn a_busy_card_takes_no_second_press() {
    for busy in [ProposalState::Accepting, ProposalState::Rejecting] {
        let cards = vec![card("p1", busy), card("p2", ProposalState::Open)];
        let mut rt = run(Host::new(BRAND, false, cards), view, false);
        click(&mut rt, "proposal-accept-p1");
        click(&mut rt, "proposal-reject-p1");
        rt.update(|host, _| assert!(host.intents.is_empty(), "{:?}", host.intents));
        click(&mut rt, "proposal-accept-p2");
        rt.update(|host, _| {
            assert_eq!(host.intents, [WorkIntent::AcceptProposal("p2".to_owned())]);
        });
    }
}

#[test]
fn a_conflict_says_why_and_offers_a_reload() {
    let conflict = ProposalState::Conflict {
        reason: "the paragraph was rewritten".to_owned(),
    };
    let mut rt = run(
        Host::new(BRAND, false, vec![card("p1", conflict)]),
        view,
        false,
    );
    assert!(!has(&rt, "proposal-accept-p1") && !has(&rt, "proposal-reject-p1"));
    let why = find(&rt, "proposal-conflict-p1");
    assert_eq!(why.role, "status");
    assert_eq!(
        why.label.as_deref(),
        Some("The document changed since this was proposed: the paragraph was rewritten")
    );
    click(&mut rt, "proposal-reload-p1");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [WorkIntent::ReloadProposals {
                document: DOC.to_owned()
            }]
        );
    });
}

#[test]
fn a_failure_says_why_and_can_be_tried_again() {
    let failed = ProposalState::Failed {
        reason: "the instance did not answer".to_owned(),
    };
    let mut rt = run(
        Host::new(BRAND, false, vec![card("p1", failed)]),
        view,
        false,
    );
    assert_eq!(
        find(&rt, "proposal-failed-p1").label.as_deref(),
        Some("This change did not apply: the instance did not answer")
    );
    click(&mut rt, "proposal-accept-p1");
    rt.update(|host, _| {
        assert_eq!(host.intents, [WorkIntent::AcceptProposal("p1".to_owned())]);
    });
}

#[test]
fn focus_runs_from_the_header_down_the_cards() {
    for (brand, dark) in matrix() {
        let rt = run(Host::new(brand, dark, two_open()), view, dark);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        assert_eq!(
            focus_order(&rt),
            [
                "proposal-accept-all",
                "proposal-accept-p1",
                "proposal-reject-p1",
                "proposal-accept-p2",
                "proposal-reject-p2"
            ]
        );
    }
}
