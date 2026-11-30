// The compact review's blocking lines, held: touch targets in every brand,
// the approval card's facts and its settled and widening cells, the policy
// refusal that names its rule, one truth when offline, the way back down
// clear of the text, the loading shape that the content fills, and the
// labels a phone reads out.

use systemprompt_screens::governance::{Ago, SyncFailure, SyncLine};
use systemprompt_screens::optimistic::{ActionId, ActionKind, QueueView, QueuedItem, Target};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalFacts, ApprovalPhase, Load, RowKind, Saved, ShapeKind, ShapeRow,
    TranscriptState,
};

use crate::conv::{BRAND, PHONE, SessionHost, TOUCH, assert_targets, find, fixture, has, run_at};

fn settle(rt: &mut Runtime<SessionHost>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn phase(phase: ApprovalPhase) -> TranscriptState {
    let mut state = fixture::approval().1;
    state.approvals[0].phase = phase;
    state
}

fn offline() -> TranscriptState {
    let mut state = fixture::ready();
    state.load = Load::Offline;
    state.saved = Some(Saved {
        at_ms: fixture::NOW - 12 * 60_000,
        now_ms: fixture::NOW,
        cause: "The instance did not answer".to_owned(),
    });
    let item = |id, kind| QueuedItem {
        id: ActionId(id),
        kind,
        target: Target("session".to_owned()),
        age: Default::default(),
    };
    state.queue = Some(QueueView {
        count: 2,
        items: vec![item(1, ActionKind::Send), item(2, ActionKind::Approve)],
    });
    state
}

fn streaming(host: &mut SessionHost) {
    host.transcript = fixture::streaming().1;
    host.composer.phase = SendPhase::Streaming;
}

type Cell = (&'static str, fn(&mut SessionHost));

const CELLS: &[Cell] = &[
    ("ready", |_| {}),
    ("loading", |h| h.transcript = TranscriptState::default()),
    ("streaming", streaming),
    ("new-below", |h| {
        streaming(h);
        h.transcript.following = false;
        h.transcript.unseen = 3;
    }),
    ("approval", |h| h.transcript = phase(ApprovalPhase::Asking)),
    ("deciding", |h| {
        h.transcript = phase(ApprovalPhase::Approving)
    }),
    ("refused", |h| {
        h.transcript = phase(ApprovalPhase::Refused {
            cause: "The instance could not record the answer".to_owned(),
        });
    }),
    ("widening", |h| {
        h.transcript = phase(ApprovalPhase::ConfirmingAlways)
    }),
    ("decided", |h| {
        h.transcript = phase(ApprovalPhase::Decided(ApprovalDecision::Allowed))
    }),
    ("elsewhere", |h| {
        h.transcript = phase(ApprovalPhase::DecidedElsewhere {
            decision: ApprovalDecision::Denied,
            by: Some("Sam".to_owned()),
        });
    }),
    ("timed-out", |h| {
        h.transcript = phase(ApprovalPhase::TimedOut)
    }),
    ("policy", |h| h.transcript = fixture::policy()),
    ("offline", |h| h.transcript = offline()),
    ("send-failed", |h| {
        h.composer.failed("The instance did not answer")
    }),
    ("empty", |h| h.empty = true),
    ("long-title", |h| {
        h.title = "Fix the login flow for expired refresh tokens".to_owned()
    }),
    ("drawer", |h| h.drawer.open()),
];

fn cell(brand: Embedded, dark: bool, setup: fn(&mut SessionHost)) -> Runtime<SessionHost> {
    let mut host = SessionHost::sized(brand, dark, PHONE);
    setup(&mut host);
    let following = host.transcript.following;
    let mut rt = run_at(host, PHONE);
    // Why: settling scrolls the list to its end, which follows it again;
    // a cell scrolled up is read as it opens.
    if following {
        settle(&mut rt);
    }
    rt
}

#[test]
fn every_pressable_meets_the_touch_target_at_compact_in_every_brand() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            for (name, setup) in CELLS {
                let rt = cell(brand, dark, *setup);
                let t =
                    systemprompt_ui_views::components::theme::UiTheme::embedded(brand).tokens(dark);
                let check = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    assert_targets(&rt, t)
                }));
                assert!(check.is_ok(), "{name} {brand:?} dark={dark}");
            }
        }
    }
}

#[test]
fn the_card_says_who_asked_the_rule_the_grant_and_the_lapse() {
    let rt = cell(BRAND, false, |h| {
        h.transcript = phase(ApprovalPhase::Asking)
    });
    assert!(
        find(&rt, "approval-agent")
            .text
            .unwrap_or_default()
            .contains(fixture::AGENT)
    );
    assert!(
        find(&rt, "fact-rule")
            .label
            .unwrap_or_default()
            .contains(fixture::ASK_RULE)
    );
    assert!(
        find(&rt, "fact-grant")
            .label
            .unwrap_or_default()
            .contains("once")
    );
    assert!(has(&rt, "fact-lapses"));
    let mut bare = phase(ApprovalPhase::Asking);
    bare.approvals[0].facts = ApprovalFacts::default();
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.transcript = bare;
    let rt = run_at(host, PHONE);
    for gone in ["approval-agent", "fact-rule", "fact-lapses"] {
        assert!(!has(&rt, gone), "{gone} drawn with no fact behind it");
    }
    assert!(has(&rt, "fact-grant"));
}

#[test]
fn deny_is_the_danger_secondary_and_approve_the_one_filled_action() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let rt = cell(brand, dark, |h| h.transcript = phase(ApprovalPhase::Asking));
            let t = systemprompt_ui_views::components::theme::UiTheme::embedded(brand).tokens(dark);
            let deny = find(&rt, "deny-call_4");
            assert!(
                deny.border_color.is_none(),
                "{brand:?} {dark}: no button draws an outline"
            );
            assert_ne!(deny.fill, t.kit.c.danger.icon);
            assert_ne!(deny.fill, find(&rt, "approve-call_4").fill);
        }
    }
}

#[test]
fn deciding_disables_the_other_answer_and_settling_replaces_the_actions() {
    let rt = cell(BRAND, false, |h| {
        h.transcript = phase(ApprovalPhase::Approving)
    });
    assert!(find(&rt, "approve-call_4").label.is_some());
    assert!(find(&rt, "deny-call_4").opacity < 0.99);
    for (name, setup) in &CELLS[8..11] {
        let rt = cell(BRAND, false, *setup);
        assert!(has(&rt, "approval-outcome"), "{name}");
        assert!(!has(&rt, "approve-call_4"), "{name} still offers Approve");
        for gone in ["fact-grant", "fact-lapses"] {
            assert!(!has(&rt, gone), "{name} keeps the pending {gone}");
        }
        let decided = find(&rt, "fact-decided").label.unwrap_or_default();
        assert!(decided.contains("UTC"), "{name}: {decided}");
    }
    let rt = cell(BRAND, false, CELLS[7].1);
    assert_eq!(
        find(&rt, "always-root").text.as_deref(),
        Some(fixture::ROOT)
    );
    assert!(
        find(&rt, "approve-always-call_4")
            .label
            .unwrap_or_default()
            .contains(fixture::ROOT)
    );
}

#[test]
fn a_policy_refusal_shows_its_whole_subject_and_its_rule() {
    let rt = cell(BRAND, false, |h| h.transcript = fixture::policy());
    let subject = find(&rt, "tool-subject");
    assert!(!subject.text_cut, "the governed subject is cut");
    assert!(
        find(&rt, "tool-rule")
            .text
            .unwrap_or_default()
            .contains(fixture::DENY_RULE)
    );
    let tag = find(&rt, "tool-tag");
    assert_eq!(tag.border_color, None, "the refusal tag has an outline");
    let words = find(&rt, "tool-cause-words");
    let group = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("tool-group") && words.path.starts_with(&e.path))
        .expect("the refused call's group");
    let pad = group.rect[1] + group.rect[3] - (words.rect[1] + words.rect[3]);
    let step = SessionHost::new(BRAND, false).tokens().layout.space.sm;
    assert!(pad >= step - 0.5, "the cause touches the foot: {pad}");
}

#[test]
fn offline_is_one_truth_with_when_why_and_what_waits() {
    let rt = cell(BRAND, false, |h| {
        h.transcript = offline();
        h.sync = SyncLine::Failed {
            kind: SyncFailure::Unreachable,
            ago: Ago::Minutes(12),
        };
    });
    assert!(
        find(&rt, "sync")
            .label
            .unwrap_or_default()
            .starts_with("Offline")
    );
    assert!(
        find(&rt, "offline-saved")
            .label
            .unwrap_or_default()
            .contains("UTC")
    );
    assert!(has(&rt, "offline-cause"));
    assert!(
        find(&rt, "offline-queue")
            .text
            .unwrap_or_default()
            .starts_with('2')
    );
    assert!(
        has(&rt, "queued-0") && !has(&rt, "queued-1"),
        "a decision listed in the queue"
    );
    assert!(has(&rt, "offline-decisions"));
    assert!(!has(&rt, "offline-title"), "a second connection strip");
}

#[test]
fn the_way_down_clears_the_text_and_a_stream_shows_stop() {
    let rt = cell(BRAND, false, CELLS[3].1);
    let pill = find(&rt, "new-below");
    let list = find(&rt, "transcript");
    let dock = find(&rt, "composer-surface");
    assert!(
        pill.rect[1] >= list.rect[1] + list.rect[3] - 0.5,
        "the pill covers the list"
    );
    assert!(pill.rect[1] + pill.rect[3] <= dock.rect[1] + 0.5);
    assert_eq!(find(&rt, "send").label.as_deref(), Some("Stop"));
    assert!(
        pill.border_color.is_none(),
        "the way down draws no outline (N5)"
    );
}

fn bottom(e: &ElementInfo) -> f32 {
    e.rect[1] + e.rect[3]
}

#[test]
fn content_arriving_moves_nothing_more_than_one_spacing_step() {
    let mut ready = run_at(SessionHost::sized(BRAND, false, PHONE), PHONE);
    settle(&mut ready);
    let view = find(&ready, "transcript");
    let top = view.rect[1];
    let step = SessionHost::new(BRAND, false).tokens().layout.space.sm;
    let state = fixture::ready();
    let mut mounted: Vec<(Option<usize>, ElementInfo)> = ready
        .elements()
        .into_iter()
        .filter(|e| {
            !e.exiting
                && e.rect[1] + e.rect[3] > top
                && e.path
                    .split_once("transcript-rows/")
                    .is_some_and(|(_, rest)| !rest.contains('/'))
        })
        .map(|e| {
            let i = state
                .rows
                .rows
                .iter()
                .position(|r| e.key.as_deref() == Some(r.key.as_str()));
            (i, e)
        })
        .collect();
    mounted.sort_by(|a, b| a.1.rect[1].total_cmp(&b.1.rect[1]));
    let shape: Vec<ShapeRow> = mounted
        .iter()
        .map(|(i, e)| ShapeRow {
            kind: match i
                .map(|i| &state.rows.rows[i].kind)
                .unwrap_or(&RowKind::Compacted)
            {
                RowKind::User { .. } => ShapeKind::User,
                RowKind::Assistant { .. } => ShapeKind::Reply,
                RowKind::Tool(_) => ShapeKind::Tool,
                _ => ShapeKind::Other,
            },
            height: e.rect[3],
        })
        .collect();
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.transcript = TranscriptState {
        shape,
        ..TranscriptState::default()
    };
    let mut loading = run_at(host, PHONE);
    settle(&mut loading);
    for (n, (_, row)) in mounted.iter().enumerate() {
        let skeleton = find(&loading, &format!("skeleton-{n}"));
        let moved = (bottom(&skeleton) - bottom(row)).abs();
        assert!(
            moved <= step + 0.5,
            "row {n} moves {moved} on arrival: {:?} vs {:?}; all {:?}",
            skeleton.rect,
            row.rect,
            mounted.iter().map(|(_, e)| e.rect).collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_relative_time_carries_the_absolute_one() {
    let rt = cell(BRAND, false, |_| {});
    assert!(
        find(&rt, "user-ago")
            .label
            .unwrap_or_default()
            .contains("UTC")
    );
}

#[test]
fn the_compact_dot_names_the_whole_state_and_opens_the_line() {
    let mut rt = cell(BRAND, false, |_| {});
    let dot = find(&rt, "sync");
    assert_eq!(dot.role, "button");
    assert!(dot.rect[2] >= TOUCH - 0.5 && dot.rect[3] >= TOUCH - 0.5);
    let (x, y) = rt.find("sync").expect("laid out");
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    rt.update(|h, _| assert!(h.f_intents.contains(&FrameIntent::ShowStatus)));
}

#[test]
fn a_long_title_cuts_at_its_end_and_the_changes_keep_their_size() {
    let short = cell(BRAND, false, |_| {});
    let long = cell(BRAND, false, CELLS[15].1);
    // At Compact the details toggle opens the changes, so the summary is
    // not in the bar whatever the title's length.
    assert!(!has(&short, "changes") && !has(&long, "changes"));
    let title = long
        .elements()
        .into_iter()
        .find(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("header-title-"))
        })
        .expect("a title");
    assert!(
        title.truncate && title.text_cut,
        "the long title is not cut"
    );
}

#[test]
fn a_queued_decision_waits_on_its_card_and_says_what_a_lapse_does() {
    let rt = cell(BRAND, false, |h| {
        h.transcript = phase(ApprovalPhase::Queued(ApprovalDecision::Allowed));
    });
    let words = find(&rt, "approval-sending").text.unwrap_or_default();
    assert!(
        words.contains("Queued") && words.contains("lapses"),
        "{words}"
    );
    assert!(
        find(&rt, "deny-call_4").opacity < 0.99,
        "the other answer stays live"
    );
}
