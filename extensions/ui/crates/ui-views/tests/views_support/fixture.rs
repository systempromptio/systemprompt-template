// The Drive and Brain the tests and the states example draw: a small tree
// of folders and documents flattened by which folders are open (as core's
// folder_rows does), a sync in flight, a preview, and a Brain with facts and
// proposals waiting.

use std::collections::HashSet;

use systemprompt_screens::brain::{Availability, Load};
use systemprompt_ui_views::brain::{
    BrainLink, BrainPage, FactBody, FactOpen, FactRow, FilterChip, MemoryProposal, ProposalQueue,
    TimelineLine,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::{
    Crumb, DriveEntry, DrivePage, DrivePreview, DriveRead, EntryKind, EntrySync, PreviewBody,
    PreviewThreads, RevisionLine, SyncIssue, SyncProgress, When,
};
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::transcript::RowRef;

const MIN: i64 = 60_000;

pub(crate) struct Node {
    pub id: &'static str,
    pub parent: Option<&'static str>,
    pub name: &'static str,
    pub kind: EntryKind,
    pub access: Option<&'static str>,
    pub ago: i64,
    pub sync: fn() -> EntrySync,
}

const fn synced() -> EntrySync {
    EntrySync::Synced
}
const fn syncing() -> EntrySync {
    EntrySync::Syncing
}
const fn conflict() -> EntrySync {
    EntrySync::Conflict
}
fn failed() -> EntrySync {
    EntrySync::Failed {
        cause: "The file is open in another program".to_owned(),
    }
}
const fn cloud() -> EntrySync {
    EntrySync::CloudOnly
}

pub(crate) const NODES: &[Node] = &[
    Node {
        id: "contracts",
        parent: None,
        name: "Contracts",
        kind: EntryKind::Folder,
        access: Some("Legal team"),
        ago: 40 * MIN,
        sync: synced,
    },
    Node {
        id: "msa",
        parent: Some("contracts"),
        name: "Master services agreement.md",
        kind: EntryKind::Markdown,
        access: Some("Legal team"),
        ago: 40 * MIN,
        sync: synced,
    },
    Node {
        id: "renewal",
        parent: Some("contracts"),
        name: "Renewal terms for the enterprise tier.md",
        kind: EntryKind::Markdown,
        access: None,
        ago: 3 * 60 * MIN,
        sync: syncing,
    },
    Node {
        id: "archive",
        parent: Some("contracts"),
        name: "Archive",
        kind: EntryKind::Folder,
        access: None,
        ago: 9 * 24 * 60 * MIN,
        sync: synced,
    },
    Node {
        id: "pricing",
        parent: Some("archive"),
        name: "2024 pricing.txt",
        kind: EntryKind::Text,
        access: None,
        ago: 30 * 24 * 60 * MIN,
        sync: cloud,
    },
    Node {
        id: "design",
        parent: None,
        name: "Design",
        kind: EntryKind::Folder,
        access: Some("Shared"),
        ago: 2 * 24 * 60 * MIN,
        sync: synced,
    },
    Node {
        id: "brand",
        parent: Some("design"),
        name: "Brand guide.md",
        kind: EntryKind::Markdown,
        access: Some("Shared"),
        ago: 2 * 24 * 60 * MIN,
        sync: synced,
    },
    Node {
        id: "logo",
        parent: Some("design"),
        name: "Logo.png",
        kind: EntryKind::Image,
        access: None,
        ago: 5 * 24 * 60 * MIN,
        sync: synced,
    },
    Node {
        id: "roadmap",
        parent: None,
        name: "Roadmap.md",
        kind: EntryKind::Markdown,
        access: Some("Only you"),
        ago: 5 * MIN,
        sync: conflict,
    },
    Node {
        id: "notes",
        parent: None,
        name: "Release notes.md",
        kind: EntryKind::Markdown,
        access: None,
        ago: 0,
        sync: syncing,
    },
    Node {
        id: "retry",
        parent: None,
        name: "retry_policy.rs",
        kind: EntryKind::Code,
        access: None,
        ago: 20 * MIN,
        sync: failed,
    },
];

// The fixture's now: 30 November 2026 at 10:00, so every absolute time
// is the relative one counted back from it.
const NOW_MINUTE: i64 = 10 * 60;
const MONTHS: [(&str, i64); 3] = [("November", 30), ("October", 31), ("September", 30)];

pub(crate) fn when(ago: i64) -> When {
    let total = NOW_MINUTE - ago / MIN;
    let mut back = -total.div_euclid(24 * 60);
    let minute = total.rem_euclid(24 * 60);
    let (mut month, mut day) = (0, 30);
    while back >= day {
        back -= day;
        month += 1;
        day = MONTHS[month.min(MONTHS.len() - 1)].1;
    }
    let (name, _) = MONTHS[month.min(MONTHS.len() - 1)];
    When {
        ago_ms: ago,
        absolute: format!(
            "{} {name} 2026 at {:02}:{:02}",
            day - back,
            minute / 60,
            minute % 60
        ),
    }
}

fn entry(node: &Node, depth: u32, open: &HashSet<String>) -> DriveEntry {
    let has_children = NODES.iter().any(|n| n.parent == Some(node.id));
    DriveEntry {
        id: RowRef(node.id.to_owned()),
        name: node.name.to_owned(),
        kind: node.kind,
        depth,
        has_children,
        expanded: has_children && open.contains(node.id),
        access: node.access.map(str::to_owned),
        modified: when(node.ago),
        sync: (node.sync)(),
    }
}

fn push(parent: Option<&str>, depth: u32, open: &HashSet<String>, out: &mut Vec<DriveEntry>) {
    let mut kids: Vec<&Node> = NODES.iter().filter(|n| n.parent == parent).collect();
    kids.sort_by_key(|n| (!n.kind.is_folder(), n.name.to_lowercase()));
    for node in kids {
        out.push(entry(node, depth, open));
        if open.contains(node.id) {
            push(Some(node.id), depth + 1, open, out);
        }
    }
}

pub(crate) fn entries(open: &HashSet<String>) -> Vec<DriveEntry> {
    let mut out = Vec::new();
    push(None, 0, open, &mut out);
    out
}

pub(crate) fn opened(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

pub(crate) fn sync() -> SyncProgress {
    SyncProgress {
        running: true,
        items: 12,
        items_total: Some(40),
        bytes: 3 * 1024 * 1024,
        bytes_total: Some(11 * 1024 * 1024),
        conflicts: vec![SyncIssue {
            id: RowRef("roadmap".to_owned()),
            name: "Roadmap.md".to_owned(),
            cause: "It changed here and in the Drive since the last sync".to_owned(),
        }],
        failures: vec![SyncIssue {
            id: RowRef("retry".to_owned()),
            name: "retry_policy.rs".to_owned(),
            cause: "The file is open in another program".to_owned(),
        }],
    }
}

pub(crate) fn drive(read: DriveRead) -> DrivePage {
    let open = opened(&["contracts"]);
    DrivePage {
        read,
        path: vec![
            Crumb {
                id: RowRef("clients".to_owned()),
                name: "Clients".to_owned(),
            },
            Crumb {
                id: RowRef("acme".to_owned()),
                name: "Acme".to_owned(),
            },
            Crumb {
                id: RowRef("work".to_owned()),
                name: "Enterprise programme".to_owned(),
            },
        ],
        entries: entries(&open),
        version: 1,
        sync: sync(),
        ..DrivePage::default()
    }
}

pub(crate) fn preview(id: &str, body: PreviewBody) -> DrivePreview {
    let node = NODES.iter().find(|n| n.id == id).unwrap_or(&NODES[1]);
    DrivePreview {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: RowRef(node.id.to_owned()),
        name: node.name.to_owned(),
        kind: node.kind,
        body,
        threads: PreviewThreads::default(),
        facts: vec![
            ("Owner".to_owned(), "Dana Whitfield".to_owned()),
            ("Your access".to_owned(), "Can edit".to_owned()),
            ("Size".to_owned(), "18.4 KB".to_owned()),
            ("Modified".to_owned(), when(40 * MIN).absolute),
        ],
        revisions: vec![
            RevisionLine {
                id: RowRef("r3".to_owned()),
                label: "Current".to_owned(),
                by: "Dana Whitfield".to_owned(),
                when: when(40 * MIN),
            },
            RevisionLine {
                id: RowRef("r2".to_owned()),
                label: "Revision 2".to_owned(),
                by: "Agent".to_owned(),
                when: when(26 * 60 * MIN),
            },
            RevisionLine {
                id: RowRef("r1".to_owned()),
                label: "Revision 1".to_owned(),
                by: "Sam Okafor".to_owned(),
                when: when(9 * 24 * 60 * MIN),
            },
        ],
    }
}

pub(crate) fn markdown() -> PreviewBody {
    PreviewBody::Markdown {
        source: "# Master services agreement\n\nThis agreement sets out how the supplier delivers the services and how the customer pays for them.\n\n## Term\n\nThe agreement runs for **24 months** from the start date and renews for twelve months at a time unless either side gives ninety days' notice.\n\n## Fees\n\n- Platform fee, billed annually\n- Usage above the commitment, billed monthly in arrears".to_owned(),
        truncated: false,
    }
}

pub(crate) fn facts() -> Vec<FactRow> {
    let f = |id: &str,
             statement: &str,
             kind: &str,
             subject: &str,
             source: &str,
             ago: i64,
             pinned: bool| FactRow {
        id: RowRef(id.to_owned()),
        statement: statement.to_owned(),
        kind: kind.to_owned(),
        kind_name: kind.to_owned(),
        subject: subject.to_owned(),
        source: source.to_owned(),
        status: systemprompt_ui_views::brain::FactState::Confirmed,
        pinned,
        when: when(ago),
        topics: Vec::new(),
        source_key: None,
        can_confirm: false,
        can_remove: true,
        can_govern: true,
        review: None,
    };
    vec![
        f(
            "f1",
            "Acme renews on the enterprise tier each March",
            "Decision",
            "Acme",
            "the renewal call",
            2 * 60 * MIN,
            true,
        ),
        f(
            "f2",
            "Invoices go to the finance inbox, never to the account owner",
            "Preference",
            "Acme",
            "Dana Whitfield",
            26 * 60 * MIN,
            false,
        ),
        f(
            "f3",
            "The staging cluster is rebuilt every Sunday night",
            "Fact",
            "Infrastructure",
            "the ops runbook",
            3 * 24 * 60 * MIN,
            false,
        ),
        f(
            "f4",
            "Release notes are written in plain English with no marketing phrasing",
            "Style",
            "Docs team",
            "a review in Writing guide.md",
            8 * 24 * 60 * MIN,
            false,
        ),
    ]
}

pub(crate) fn filters() -> Vec<FilterChip> {
    ["Confirmed", "Disputed", "Pinned", "Stale"]
        .iter()
        .enumerate()
        .map(|(i, label)| FilterChip {
            id: RowRef(label.to_lowercase()),
            label: (*label).to_owned(),
            on: i == 0,
        })
        .collect()
}

pub(crate) fn cards() -> Vec<MemoryProposal> {
    let c = |id: &str, remember: &str, kind: &str, source: &str, ago: i64| MemoryProposal {
        id: RowRef(id.to_owned()),
        remember: remember.to_owned(),
        kind: kind.to_owned(),
        source: source.to_owned(),
        when: when(ago),
        change: systemprompt_ui_views::brain::ProposalEffect::FactActions,
    };
    vec![
        c(
            "p1",
            "Acme's procurement contact is now Priya Raman",
            "New fact",
            "the session Renew the Acme contract",
            12 * MIN,
        ),
        c(
            "p2",
            "Stop treating the staging cluster as always available on Sundays",
            "Fact change",
            "the weekly analysis of failed runs",
            3 * 60 * MIN,
        ),
    ]
}

pub(crate) fn brain(facts: Load<Vec<FactRow>>) -> BrainPage {
    BrainPage {
        availability: Availability::Ready,
        link: BrainLink::Online,
        facts,
        filters: filters(),
        queue: ProposalQueue {
            cards: Load::Ready(cards()),
            pending: None,
            outcome: None,
        },
        admin: true,
        ..BrainPage::default()
    }
}

pub(crate) fn fact_open(id: &str, body: Load<FactBody>) -> FactOpen {
    let facts = facts();
    let fact = facts
        .iter()
        .find(|f| f.id.as_str() == id)
        .unwrap_or(&facts[0]);
    FactOpen {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: fact.id.clone(),
        title: fact.statement.clone(),
        body,
        why: Load::Idle,
        acts: systemprompt_ui_views::brain::FactActs::default(),
    }
}

pub(crate) fn fact_body() -> FactBody {
    FactBody {
        statement: "Acme renews on the enterprise tier each March, with the price fixed for the first year.".to_owned(),
        source: "The renewal call on 12 November, confirmed by Dana Whitfield".to_owned(),
        entered: None,
        when: when(2 * 60 * MIN),
        fields: vec![
            ("Kind".to_owned(), "Decision".to_owned()),
            ("Subject".to_owned(), "Acme".to_owned()),
            ("Shared with".to_owned(), "Your organisation".to_owned()),
        ],
        timeline: vec![
            TimelineLine { id: RowRef("t2".to_owned()), change: "Confirmed".to_owned(), by: "Dana Whitfield".to_owned(), when: when(2 * 60 * MIN) },
            TimelineLine { id: RowRef("t1".to_owned()), change: "Created".to_owned(), by: "Agent".to_owned(), when: when(26 * 60 * MIN) },
        ],
    }
}

// The sidebar's destinations in the one order every group's example draws:
// Approvals, Inbox, Schedules, Drive, Brain, Settings, with `selected` the
// page shown.
pub(crate) fn destinations(selected: &str) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected: id == selected,
        unavailable: None,
    };
    vec![
        d("approvals", "Approvals", &kit_glyphs::SHIELD_CHECK, Some(2)),
        d("inbox", "Inbox", &kit_glyphs::INBOX, Some(5)),
        // No clock glyph in the kit yet; the star stands in (a kit request
        // in the hand-off).
        d("schedules", "Schedules", &glyphs::STAR, None),
        d("drive", "Drive", &glyphs::FOLDER, None),
        d("brain", "Brain", &glyphs::SPARKLE, Some(2)),
        d("settings", "Settings", &kit_glyphs::GEAR, None),
    ]
}
