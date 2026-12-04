//! The recalls, disputes, proposals and subject graph the pictures draw.

use crate::brain::{
    Dispute, MemoryProposal, ProposalEffect, Recall, RecallDay, RecallFact, RecallOpen,
    RecallOutcome, SubjectGraph, SubjectLink, SubjectNode, Withheld, WithheldCount,
};
use crate::drive::When;
use crate::transcript::RowRef;

const MIN: i64 = 60_000;

const NOW: i64 = 9 * 60 + 54;
const DAY: i64 = 24 * 60;

fn when(ago: i64) -> When {
    let at = NOW - ago / MIN;
    let day = 3 + at.div_euclid(DAY);
    let minute = at.rem_euclid(DAY);
    When {
        ago_ms: ago,
        absolute: format!("{day} Dec 2026, {:02}:{:02}", minute / 60, minute % 60),
    }
}

fn r(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

#[must_use]
pub fn recalls() -> Vec<RecallDay> {
    let rc = |id: &str, client: &str, session: &str, ago, given, held| Recall {
        id: r(id),
        when: when(ago),
        client: client.to_owned(),
        session: session.to_owned(),
        project: (id == "r1").then(|| "enterprise-demo".to_owned()),
        given,
        held,
    };
    vec![
        RecallDay {
            day: "2026-12-03".to_owned(),
            date: "3 Dec 2026".to_owned(),
            days_ago: 0,
            recalls: vec![
                rc("r1", "Claude Code", "a91f02c4", 14 * MIN, 3, 3),
                rc("r2", "Claude Desktop", "77be1d90", 52 * MIN, 4, 0),
            ],
        },
        RecallDay {
            day: "2026-12-02".to_owned(),
            date: "2 Dec 2026".to_owned(),
            days_ago: 1,
            recalls: vec![rc("r3", "Claude Code", "0c3e88aa", 25 * 60 * MIN, 8, 5)],
        },
    ]
}

#[must_use]
pub fn recall_open() -> RecallOpen {
    let g = |id: &str, statement: &str, kind: &str, outcome| RecallFact {
        id: r(id),
        statement: statement.to_owned(),
        kind: kind.to_owned(),
        outcome,
    };
    RecallOpen {
        given: vec![
            g(
                "f1",
                "Acme renews on the enterprise tier each March",
                "decision",
                RecallOutcome::Cited,
            ),
            g(
                "f5",
                "Acme pays 48,000 a year on the enterprise tier",
                "price_point",
                RecallOutcome::Corrected,
            ),
            g(
                "f3",
                "Invoices go to the finance inbox",
                "preference",
                RecallOutcome::Unused,
            ),
        ],
        withheld: vec![
            WithheldCount {
                reason: Withheld::Budget,
                count: 2,
            },
            WithheldCount {
                reason: Withheld::Disputed,
                count: 1,
            },
        ],
    }
}

#[must_use]
pub fn disputes() -> Vec<Dispute> {
    vec![
        Dispute {
            id: r("d1"),
            fact: r("f5"),
            statement: "Acme pays 48,000 a year on the enterprise tier".to_owned(),
            kind: "price_point".to_owned(),
            reason: "The renewal raised it to 52,000".to_owned(),
            when: when(40 * MIN),
            can_resolve: true,
        },
        Dispute {
            id: r("d2"),
            fact: r("f6"),
            statement: "Northwind asked for net 60 payment terms".to_owned(),
            kind: "decision".to_owned(),
            reason: "They withdrew the request".to_owned(),
            when: when(3 * 60 * MIN),
            can_resolve: true,
        },
    ]
}

#[must_use]
pub fn proposals() -> Vec<MemoryProposal> {
    vec![
        MemoryProposal {
            id: r("p1"),
            remember: "Merge Price point into Decision".to_owned(),
            kind: "Fact changes".to_owned(),
            source: "the weekly analysis".to_owned(),
            when: when(3 * 60 * MIN),
            change: ProposalEffect::FactActions,
        },
        MemoryProposal {
            id: r("p2"),
            remember: "Review preferences every 90 days".to_owned(),
            kind: "Configuration change".to_owned(),
            source: "the weekly analysis".to_owned(),
            when: when(26 * 60 * MIN),
            change: ProposalEffect::ConfigDiff,
        },
    ]
}

#[must_use]
pub fn graph(truncated: bool) -> SubjectGraph {
    let n = |id: &str, label: &str, facts, kind: &str| SubjectNode {
        id: id.to_owned(),
        label: label.to_owned(),
        facts,
        kinds: vec![kind.to_owned()],
    };
    let mut nodes = vec![
        n("client:acme", "Acme", 14, "decision"),
        n("client:zenith", "Zenith", 6, "decision"),
        n("client:northwind", "Northwind", 4, "decision"),
        n("client:globex", "Globex", 3, "decision"),
        n("client:initech", "Initech", 2, "decision"),
        n("person:dana", "Dana Whitfield", 9, "preference"),
        n("person:ada", "Ada Okafor", 5, "preference"),
        n("person:priya", "Priya Raman", 4, "preference"),
        n("person:tom", "Tom Berg", 2, "preference"),
        n("tier:enterprise", "Enterprise tier", 7, "price_point"),
        n("tier:team", "Team tier", 3, "price_point"),
    ];
    if truncated {
        nodes.truncate(7);
    }
    let l = |from: &str, to: &str, label: &str| SubjectLink {
        from: from.to_owned(),
        to: to.to_owned(),
        label: label.to_owned(),
    };
    SubjectGraph {
        nodes,
        links: vec![
            l("client:acme", "person:dana", "Owner"),
            l("client:acme", "tier:enterprise", "Tier"),
            l("client:zenith", "person:dana", "Owner"),
            l("client:zenith", "tier:team", "Tier"),
            l("client:northwind", "person:priya", "Contact"),
            l("client:globex", "person:ada", "Owner"),
            l("client:initech", "person:tom", "Contact"),
            l("person:ada", "person:dana", "Reports to"),
            l("client:globex", "tier:enterprise", "Tier"),
        ],
        truncated,
    }
}
