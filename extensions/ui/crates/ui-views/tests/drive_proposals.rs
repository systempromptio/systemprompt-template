// The changes proposed to an open document: the tracked lines in the diff
// colours, the author and message, Accept and Reject, the card in flight,
// a failure's reason, and the browser fallback for a refused credential.

use systemprompt_identifiers::DocumentProposalId;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::drive::{
    DriveIntent, ProposalCard, ProposalLine, ProposalLineKind, ProposalState, proposals,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::work_support::{
    BRAND, assert_focus_in_visual_order, assert_labelled, click, find, focus_order, has, matrix,
    run, tokens,
};

const DOC: &str = "doc-plan";

struct Host {
    brand: Embedded,
    dark: bool,
    cards: Vec<ProposalCard>,
    intents: Vec<DriveIntent>,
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

fn apply(host: &mut Host, intent: DriveIntent) {
    host.intents.push(intent);
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    proposals(
        t,
        DOC,
        &host.cards,
        (
            SizeClass::Regular,
            systemprompt_ui_views::components::locale::Locale::En,
        ),
        apply,
    )
}

fn line(kind: ProposalLineKind, text: &str) -> ProposalLine {
    ProposalLine {
        kind,
        text: text.to_owned(),
    }
}

fn card(id: &str, state: ProposalState) -> ProposalCard {
    ProposalCard {
        id: DocumentProposalId::new(id),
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
fn an_open_proposal_offers_accept_and_reject_and_no_browser_button() {
    for (brand, dark) in matrix() {
        let mut rt = run(Host::new(brand, dark, two_open()), view, dark);
        assert_labelled(&rt);
        for gone in [
            "proposal-review-p1",
            "proposal-where-p1",
            "proposal-accept-all",
        ] {
            assert!(!has(&rt, gone), "{gone} is drawn");
        }
        assert_eq!(
            find(&rt, "proposal-accept-p1").label.as_deref(),
            Some("Accept the change from Planner")
        );
        assert_eq!(
            find(&rt, "proposal-reject-p2").label.as_deref(),
            Some("Reject the change from Planner")
        );
        click(&mut rt, "proposal-accept-p2");
        click(&mut rt, "proposal-reject-p1");
        rt.update(|host, _| {
            assert_eq!(
                host.intents,
                [
                    DriveIntent::AcceptProposal(RowRef("p2".to_owned())),
                    DriveIntent::RejectProposal(RowRef("p1".to_owned())),
                ]
            );
        });
    }
}

#[test]
fn a_refused_proposal_falls_back_to_the_browser_and_says_where() {
    for (brand, dark) in matrix() {
        let cards = vec![card("p1", ProposalState::Refused)];
        let mut rt = run(Host::new(brand, dark, cards), view, dark);
        assert_labelled(&rt);
        assert!(!has(&rt, "proposal-accept-p1"));
        assert!(!has(&rt, "proposal-reject-p1"));
        assert_eq!(
            find(&rt, "proposal-review-p1").label.as_deref(),
            Some("Review the change from Planner in the browser")
        );
        assert_eq!(
            find(&rt, "proposal-where-p1").text.as_deref(),
            Some("Edits are accepted in the browser, where you are signed in as yourself.")
        );
        click(&mut rt, "proposal-review-p1");
        rt.update(|host, _| {
            assert_eq!(
                host.intents,
                [DriveIntent::ReviewInBrowser(RowRef(DOC.to_owned()))]
            );
        });
    }
}

#[test]
fn a_card_in_flight_holds_its_buttons_and_a_failure_keeps_them_with_its_reason() {
    let busy = vec![card("p1", ProposalState::Accepting)];
    let mut rt = run(Host::new(BRAND, false, busy), view, false);
    assert!(!find(&rt, "proposal-accept-p1").focusable);
    assert!(!find(&rt, "proposal-reject-p1").focusable);
    click(&mut rt, "proposal-accept-p1");
    rt.update(|host, _| assert_eq!(host.intents, Vec::<DriveIntent>::new()));

    let failed = ProposalState::Failed {
        reason: "The answer did not reach the instance.".to_owned(),
    };
    let rt = run(
        Host::new(BRAND, false, vec![card("p1", failed)]),
        view,
        false,
    );
    assert!(find(&rt, "proposal-accept-p1").focusable);
    assert_eq!(
        find(&rt, "proposal-reason-p1").text.as_deref(),
        Some("The answer did not reach the instance.")
    );
}

#[test]
fn focus_runs_down_each_cards_accept_then_reject() {
    for (brand, dark) in matrix() {
        let rt = run(Host::new(brand, dark, two_open()), view, dark);
        assert_focus_in_visual_order(&rt);
        assert_eq!(
            focus_order(&rt),
            [
                "proposal-accept-p1",
                "proposal-reject-p1",
                "proposal-accept-p2",
                "proposal-reject-p2"
            ]
        );
    }
}
