//! The tabs wired to core's reads: Overview, Activity and Review drawn from
//! their models, the admin gating and the refused and failed states.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_tour::probe::{find, has};

use super::centre_tests::{drawn, drawn_at, page};
use super::{
    BrainLayout, BrainOverview, BrainTab, Dispute, KindHealth, MemoryProposal, Place,
    ProposalEffect, ProposalQueue, Recall, RecallDay, RecallFact, RecallOpen, RecallOutcome,
    Replay, ReplaySummary, Resolving, TopicInfo, Withheld, WithheldCount, proposal_key,
};
use crate::drive::When;
use crate::transcript::RowRef;

fn at() -> When {
    When {
        ago_ms: 120_000,
        absolute: "3 Dec 2026, 09:00".to_owned(),
    }
}

fn kind(id: &str, facts: u64, recalled: u64) -> KindHealth {
    KindHealth {
        kind: id.to_owned(),
        name: id.to_owned(),
        facts,
        recalled,
        cited: Some(0.5),
        corrected: None,
        review_due: 1,
        disputes: 0,
    }
}

fn overview() -> BrainOverview {
    BrainOverview {
        live: 1_234,
        recalled: 40,
        recalls: 12,
        awaiting: 3,
        disputed: 1,
        kinds: vec![kind("decision", 10, 40), kind("preference", 4, 0)],
    }
}

fn on(tab: BrainTab) -> super::BrainPage {
    let mut shown = page(BrainLayout::List);
    shown.tab = tab;
    shown
}

#[test]
fn overview_shows_figures_flags_never_recalled_kinds_and_the_table() {
    let mut shown = on(BrainTab::Overview);
    shown.overview = Load::Ready(overview());
    let rt = drawn(shown);
    for key in [
        "overview-intro",
        "figure-live",
        "figure-recalled",
        "figure-awaiting",
        "figure-disputed",
        "brain-overview-kinds",
        "never-preference",
        "never-open-preference",
        "open-kind-decision",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
    assert!(
        !has(&rt, "never-decision"),
        "a recalled kind is not flagged"
    );
    assert!(KindHealth::never_recalled(&kind("x", 3, 0)));
    assert!(
        !KindHealth::never_recalled(&kind("x", 0, 0)),
        "no live facts, nothing to flag"
    );
}

#[test]
fn overview_states_loading_refused_failed_and_empty() {
    let cases = [
        (Load::Loading, "brain-overview-loading"),
        (
            Load::Failed(BrainFailure::Forbidden),
            "brain-overview-refused",
        ),
        (
            Load::Failed(BrainFailure::Unexpected),
            "brain-overview-failed",
        ),
        (Load::Ready(BrainOverview::default()), "overview-empty"),
    ];
    for (load, key) in cases {
        let mut shown = on(BrainTab::Overview);
        shown.overview = load;
        assert!(has(&drawn(shown), key), "no {key}");
    }
}

fn recalls() -> Vec<RecallDay> {
    vec![RecallDay {
        day: "2026-12-03".to_owned(),
        date: "3 Dec 2026".to_owned(),
        days_ago: 0,
        recalls: vec![Recall {
            id: RowRef("r1".to_owned()),
            when: at(),
            client: "Claude Code".to_owned(),
            session: "s1".to_owned(),
            project: None,
            given: 2,
            held: 3,
        }],
    }]
}

fn opened() -> RecallOpen {
    RecallOpen {
        given: vec![RecallFact {
            id: RowRef("f9".to_owned()),
            statement: "Acme pays net 30".to_owned(),
            kind: "decision".to_owned(),
            outcome: RecallOutcome::Corrected,
        }],
        withheld: vec![WithheldCount {
            reason: Withheld::Budget,
            count: 3,
        }],
    }
}

#[test]
fn activity_groups_recalls_by_day_and_opens_one() {
    let mut shown = on(BrainTab::Activity);
    shown.recalls = Load::Ready(recalls());
    shown.recalls_more = true;
    shown.open_recall = Some((RowRef("r1".to_owned()), Load::Ready(opened())));
    let rt = drawn(shown);
    assert_eq!(
        find(&rt, "recall-day-2026-12-03").label.as_deref(),
        Some("Today")
    );
    for key in [
        "recall-r1",
        "recall-open-r1",
        "given-f9",
        "wrong-f9",
        "held-0",
        "recalls-more",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
    assert!(
        !has(&rt, "brain-audience"),
        "Mine or Everyone is an admin's choice"
    );
}

#[test]
fn an_admin_picks_whose_recalls() {
    let mut shown = on(BrainTab::Activity);
    shown.admin = true;
    shown.recalls = Load::Ready(recalls());
    assert!(has(&drawn(shown), "brain-audience"));
}

fn dispute() -> Dispute {
    Dispute {
        id: RowRef("d1".to_owned()),
        fact: RowRef("a".to_owned()),
        statement: "Acme pays net 60".to_owned(),
        kind: "decision".to_owned(),
        reason: "It is wrong".to_owned(),
        when: at(),
        can_resolve: true,
    }
}

fn proposals() -> ProposalQueue {
    ProposalQueue {
        cards: Load::Ready(vec![MemoryProposal {
            id: RowRef("p1".to_owned()),
            remember: "Merge two kinds".to_owned(),
            kind: "Fact changes".to_owned(),
            source: "weekly".to_owned(),
            when: at(),
            change: ProposalEffect::FactActions,
        }]),
        ..ProposalQueue::default()
    }
}

#[test]
fn review_keeps_resolve_for_who_governs_and_proposals_for_admins() {
    let mut shown = on(BrainTab::Review);
    shown.disputes = Load::Ready(vec![Dispute {
        can_resolve: false,
        ..dispute()
    }]);
    shown.queue = proposals();
    let rt = drawn(shown.clone());
    assert!(has(&rt, "dispute-d1"));
    assert!(
        !has(&rt, "resolve-open-d1"),
        "who cannot govern the fact cannot resolve"
    );
    assert!(!has(&rt, &proposal_key("p1")), "a member sees no proposals");
    shown.disputes = Load::Ready(vec![dispute()]);
    shown.admin = true;
    let rt = drawn(shown);
    assert!(has(&rt, "resolve-open-d1"));
    assert!(has(&rt, &proposal_key("p1")));
    assert!(has(&rt, "replay"));
}

#[test]
fn resolving_asks_uphold_or_dismiss_with_a_note() {
    let mut shown = on(BrainTab::Review);
    shown.admin = true;
    shown.disputes = Load::Ready(vec![dispute()]);
    shown.resolving = Some(Resolving {
        id: RowRef("d1".to_owned()),
        refused: Some(BrainFailure::Forbidden),
        ..Resolving::default()
    });
    let rt = drawn(shown);
    for key in [
        "resolve-d1",
        "resolve-note",
        "resolve-upheld",
        "resolve-dismissed",
        "resolve-cancel",
        "resolve-refused",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
}

#[test]
fn a_replay_report_reads_as_a_sentence() {
    let mut shown = on(BrainTab::Review);
    shown.admin = true;
    shown.queue = proposals();
    shown.replay = Some(Replay {
        id: RowRef("p1".to_owned()),
        report: Load::Ready(ReplaySummary {
            events: 1_200,
            create: 4,
            revise: 2,
            dispute: 1,
            unchanged: 9,
            failed: 0,
        }),
    });
    let rt = drawn(shown);
    assert!(has(&rt, "replay-report"));
    let said = find(&rt, "replay-said").text.unwrap_or_default();
    assert!(said.contains("1,200"), "{said}");
}

#[test]
fn facts_offer_topic_filters_and_kind_names() {
    let mut shown = on(BrainTab::Facts);
    shown.topics = vec![TopicInfo {
        id: "billing".to_owned(),
        name: "Billing".to_owned(),
    }];
    let rt = drawn(shown);
    assert_eq!(
        find(&rt, "topic-filter-billing").label.as_deref(),
        Some("Billing")
    );
    assert!(has(&rt, "kind-decision"));
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("Decision")),
        "a kind is headed by its name"
    );
    assert!(has(&rt, "facts-intro"));
}

#[test]
fn every_tab_draws_in_the_pane_at_compact() {
    for tab in BrainTab::ALL {
        let mut shown = on(tab);
        shown.place = Place::Pane;
        shown.overview = Load::Ready(overview());
        shown.recalls = Load::Ready(recalls());
        shown.disputes = Load::Ready(vec![dispute()]);
        let rt = drawn_at(shown, SizeClass::Compact);
        assert!(
            has(&rt, &super::tab_key(tab)),
            "{tab:?} has no panel in the pane"
        );
    }
}
