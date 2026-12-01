// The compact review's blocking lines, held: touch targets in every brand,
// a held call's waiting line and a settled request's record for each
// outcome, the policy refusal that names its rule, one truth when offline,
// the way back down clear of the text, the loading shape that the content
// fills, and the labels a phone reads out.

use systemprompt_screens::governance::{Ago, SyncFailure, SyncLine};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalOutcome, Load, RowKind, ShapeKind, ShapeRow, TranscriptState,
};

use crate::conv::{BRAND, PHONE, SessionHost, TOUCH, assert_targets, find, fixture, has, run_at};

fn settle(rt: &mut Runtime<SessionHost>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn offline() -> TranscriptState {
    let mut state = fixture::ready();
    state.load = Load::Offline;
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
    ("held", |h| h.transcript = fixture::approval().1),
    ("decided", |h| {
        h.transcript = fixture::settled(ApprovalOutcome::Decided(ApprovalDecision::Allowed));
    }),
    ("elsewhere", |h| {
        h.transcript = fixture::settled(ApprovalOutcome::DecidedElsewhere {
            decision: ApprovalDecision::Denied,
            by: Some("Sam".to_owned()),
        });
    }),
    ("timed-out", |h| {
        h.transcript = fixture::settled(ApprovalOutcome::TimedOut)
    }),
    ("not-found", |h| {
        h.transcript = fixture::settled(ApprovalOutcome::NotFound)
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
fn a_held_call_waits_quietly_on_its_row_and_draws_no_card() {
    let mut rt = cell(BRAND, false, CELLS[4].1);
    let marker = find(&rt, "held-marker-call_4");
    assert_eq!(marker.role, "button");
    assert_eq!(marker.label.as_deref(), Some("Waiting for your decision"));
    for gone in [
        "approval-card-call_4",
        "approval-effect",
        "approve-call_4",
        "deny-call_4",
    ] {
        assert!(!has(&rt, gone), "{gone} drawn in the transcript");
    }
    let (x, y) = rt.find("held-marker-call_4").expect("laid out");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.update(|h, _| {
        assert_eq!(
            h.t_intents,
            [
                systemprompt_ui_views::transcript::TranscriptIntent::FocusHeld(
                    systemprompt_ui_views::transcript::RowRef("call_4".to_owned())
                )
            ]
        );
    });
}

#[test]
fn a_settled_request_is_a_record_line_for_each_outcome() {
    let said = [
        "Approved once",
        "Denied by Sam on another device",
        "Timed out",
        "no longer holds",
    ];
    for ((name, setup), words) in CELLS[5..9].iter().zip(said) {
        let rt = cell(BRAND, false, *setup);
        assert!(has(&rt, "approval-record-call_4"), "{name}");
        let label = find(&rt, "approval-outcome").label.unwrap_or_default();
        assert!(label.contains(words), "{name}: {label}");
        assert!(!has(&rt, "held-marker-call_4"), "{name} still waits");
        assert!(!has(&rt, "approve-call_4"), "{name} offers Approve");
    }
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

// Offline is said once: by the connection dot, and by the notice the host
// holds in the composer's place; the rows kept carry no banner of their own.
#[test]
fn offline_is_one_truth_and_the_rows_carry_no_banner() {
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
    for gone in [
        "offline",
        "offline-column",
        "offline-saved",
        "offline-queue",
    ] {
        assert!(!has(&rt, gone), "{gone} drawn over the rows");
    }
    assert!(has(&rt, "transcript-rows"));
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
    let long = cell(BRAND, false, CELLS[13].1);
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
