// The conversation's looks, held where a test can hold them: the person's
// message on a quiet fill with the theme's small radius, its time revealed
// on a desktop and always shown on a phone; the caption under a finished
// reply (its time and tokens) always shown at every size; a run of tool rows as
// one group with varied durations; a pending request never drawn under the
// rows (it takes the composer's place) and one quiet line once it is
// answered. The reader's switches:
// a long message folds under Show more, and the agent's name sits over a
// reply, each only while its switch is on.

use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalOutcome, Reading, RowRef, TranscriptIntent, TranscriptState,
    set_reading,
};

use crate::conv::{BRAND, DESKTOP, PHONE, SessionHost, find, fixture, has, matrix, run_at};

const EPS: f32 = 0.5;

fn keyed(rt: &Runtime<SessionHost>, key: &str) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .collect()
}

#[test]
fn the_persons_message_is_a_quiet_fill_at_the_trailing_edge() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let compact = host.size.is_compact();
        let t = host.tokens();
        let (radius, quiet) = (t.layout.surface_radius, t.kit.c.layer_02);
        let rt = run_at(host, size);
        let list = find(&rt, "transcript-rows").rect;
        for bubble in keyed(&rt, "bubble") {
            assert!((bubble.radius - radius).abs() < EPS, "surface radius");
            assert_eq!(bubble.fill, quiet, "{dark}: one quiet fill role");
            assert_eq!(
                bubble.border_color, None,
                "an outlined box reads as an input"
            );
            assert!(
                (bubble.rect[0] + bubble.rect[2] - (list[0] + list[2])).abs() < EPS,
                "{size:?}: not at the trailing edge"
            );
            assert!(bubble.rect[2] <= list[2].mul_add(0.8, EPS));
        }
        for ago in keyed(&rt, "user-ago") {
            let want = if compact { 1.0 } else { 0.0 };
            assert!(
                (ago.opacity - want).abs() < 0.01,
                "{size:?}: the time's opacity is {}",
                ago.opacity
            );
        }
    }
}

#[test]
fn the_reply_caption_is_always_shown_and_the_meter_is_left_off_a_phone() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let compact = host.size.is_compact();
        let rt = run_at(host, size);
        assert!(has(&rt, "usage"), "{size:?}");
        for count in keyed(&rt, "usage-count") {
            assert!(count.opacity > 0.99, "hidden at rest: {}", count.opacity);
            assert!(
                count.text.as_deref().is_some_and(|w| !w.contains(',')),
                "the line is the short form: {:?}",
                count.text
            );
        }
        for usage in keyed(&rt, "usage") {
            assert!(usage.help.is_some(), "the exact counts are in its tooltip");
        }
        if compact {
            assert!(!has(&rt, "composer-meter"), "a phone leaves the figure out");
            continue;
        }
        let meter = find(&rt, "composer-meter");
        assert!(
            meter.text.as_deref().is_some_and(|w| w.ends_with("tokens")),
            "the total is labelled: {:?}",
            meter.text
        );
        assert!(meter.help.is_some(), "the exact count is in its tooltip");
    }
}

#[test]
fn a_run_of_tool_rows_reads_as_one_group() {
    let rt = run_at(SessionHost::sized(BRAND, false, DESKTOP), DESKTOP);
    let groups = keyed(&rt, "tool-group");
    assert_eq!(groups.len(), 3, "the fixture's three calls");
    for pair in groups.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(
            (a.rect[1] + a.rect[3] - b.rect[1]).abs() < EPS,
            "a gap inside the group"
        );
        assert_eq!(a.fill, b.fill);
        assert!((a.rect[0] - b.rect[0]).abs() < EPS && (a.rect[2] - b.rect[2]).abs() < EPS);
    }
    assert!(groups[1].border_color.is_some(), "a hairline between rows");
    assert!(groups[0].border_color.is_none());
    let times: Vec<String> = keyed(&rt, "tool-duration")
        .into_iter()
        .filter_map(|e| e.text)
        .collect();
    assert_eq!(times, ["38 ms", "412 ms", "8.7 s"]);
    for subject in keyed(&rt, "tool-subject") {
        assert!(subject.truncate);
    }
}

// On a phone the column cannot hold a path cut at its head and still be
// read, so a tool's subject wraps there and is never cut.
#[test]
fn a_tool_subject_wraps_on_a_phone() {
    let rt = run_at(SessionHost::sized(BRAND, false, PHONE), PHONE);
    let subjects = keyed(&rt, "tool-subject");
    assert!(!subjects.is_empty(), "the fixture's calls name a subject");
    for subject in subjects {
        assert!(!subject.truncate, "a phone cuts the subject");
        assert!(!subject.text_cut, "a phone cuts the subject");
    }
}

// A request waiting on the person never renders under the rows, at any
// size: the docks hold it in the composer's place, and its call carries a
// quiet waiting line instead.
#[test]
fn a_pending_request_never_renders_under_the_rows() {
    for size in [PHONE, DESKTOP] {
        let mut host = SessionHost::sized(BRAND, false, size);
        host.transcript = fixture::approval().1;
        let rt = run_at(host, size);
        for gone in [
            "approval-card-call_4",
            "approval-effect",
            "approve-call_4",
            "deny-call_4",
        ] {
            assert!(!has(&rt, gone), "{size:?}: {gone} drawn in the transcript");
        }
        let marker = find(&rt, "held-marker-call_4");
        assert!(marker.path.contains("transcript-rows/"), "{}", marker.path);
    }
}

#[test]
fn an_answered_request_is_one_quiet_line() {
    for size in [PHONE, DESKTOP] {
        let mut host = SessionHost::sized(BRAND, false, size);
        host.transcript = fixture::settled(ApprovalOutcome::Decided(ApprovalDecision::Allowed));
        let rt = run_at(host, size);
        let line = find(&rt, "approval-outcome");
        assert_eq!(line.role, "status");
        let words = line.label.unwrap_or_default();
        assert!(
            words.contains("Approved once") && words.contains(".env"),
            "{words}"
        );
        assert!(!has(&rt, "approval-card-call_4"), "a line, not a card");
        assert!(
            !has(&rt, "held-marker-call_4"),
            "a settled call still waits"
        );
    }
}

fn transcript_loops(rt: &Runtime<SessionHost>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.loop_phase.is_some() && e.path.contains("transcript"))
        .map(|e| e.path)
        .collect()
}

fn sent_and_waiting(busy: bool) -> SessionHost {
    let mut c = fixture::convo();
    c.user("Run the whole suite and summarise any failures.", &[]);
    let mut state = c.state();
    state.busy = busy;
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = state;
    host
}

// From the moment the run is busy until its first part arrives, the
// transcript holds the reply's place with a still line (NF-25).
#[test]
fn a_busy_run_with_no_reply_yet_shows_a_still_pending_reply() {
    let mut rt = run_at(sent_and_waiting(true), DESKTOP);
    rt.frame(0.25);
    let pending = find(&rt, "reply-pending");
    assert_eq!(pending.role, "group");
    assert_eq!(pending.label.as_deref(), Some("Assistant"));
    assert!(
        has(&rt, "pending-line"),
        "the pending reply says it is working"
    );
    let loops = transcript_loops(&rt);
    assert!(loops.is_empty(), "the pending reply loops: {loops:?}");
    let idle = run_at(sent_and_waiting(false), DESKTOP);
    assert!(
        !has(&idle, "reply-pending"),
        "nothing pends once the run is idle"
    );
}

// Once the reply has a part the pending row goes, and a streaming reply
// and a running tool show their state still: the session header's run dot
// is the view's one running indicator (NF-24).
#[test]
fn a_streaming_reply_and_a_running_tool_are_still() {
    let (_, mut state) = fixture::streaming();
    state.busy = true;
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = state;
    let mut rt = run_at(host, DESKTOP);
    rt.frame(0.25);
    assert!(!has(&rt, "reply-pending"), "the reply has begun");
    let loops = transcript_loops(&rt);
    assert!(loops.is_empty(), "looping in the transcript: {loops:?}");
}

fn bordered_under(rt: &Runtime<SessionHost>, key: &str) -> Vec<String> {
    let root = find(rt, key);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.starts_with(&root.path) && e.border_color.is_some())
        .map(|e| e.path)
        .collect()
}

// The empty session's suggestions are the kit's pressable chip: a fill with
// no outline (NF-28).
#[test]
fn suggestions_are_chips_without_an_outline() {
    let mut host = SessionHost::new(BRAND, false);
    host.empty = true;
    let rt = run_at(host, DESKTOP);
    for i in 0..3 {
        let key = format!("suggestion-{i}");
        assert_eq!(find(&rt, &key).role, "button");
        let outlined = bordered_under(&rt, &key);
        assert!(outlined.is_empty(), "{key} is outlined: {outlined:?}");
    }
}

// Every placeholder bar in the loading transcript takes the one skeleton
// tone: the bar in a person's bubble matches the reply's bars.
#[test]
fn loading_bars_share_one_tone() {
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = TranscriptState::default();
    let rt = run_at(host, DESKTOP);
    let fills = |key: &str| -> Vec<_> {
        let root = find(&rt, key);
        rt.elements()
            .into_iter()
            .filter(|e| e.path.starts_with(&root.path) && e.path != root.path && e.fill.a > 0.0)
            .map(|e| e.fill)
            .collect()
    };
    let (user, reply) = (fills("skeleton-bubble-line"), fills("skeleton-reply-lines"));
    assert!(!user.is_empty() && !reply.is_empty(), "both draw bars");
    assert!(
        user.iter().all(|c| *c == reply[0]),
        "the bubble's bar {user:?} is not the reply's tone {:?}",
        reply[0]
    );
}

fn long_message() -> SessionHost {
    let mut convo = fixture::Convo::new(fixture::NOW - 3_600_000);
    let body = (1..=30)
        .map(|i| format!("Line {i} of a long question about the module."))
        .collect::<Vec<_>>()
        .join("\n");
    convo.user(&body, &[]);
    convo.reply(fixture::Reply::done(
        vec![fixture::text("A short answer.")],
        0,
    ));
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.transcript = convo.state();
    host
}

fn more(rt: &Runtime<SessionHost>) -> Option<ElementInfo> {
    rt.elements().into_iter().find(|e| {
        !e.exiting && e.role == "button" && e.key.as_deref().is_some_and(|k| k.ends_with("-more"))
    })
}

#[test]
fn a_long_message_folds_under_show_more_and_opens_in_place() {
    set_reading(Reading::default());
    // Why: the fixture mints its ids from the clock, so the opened run
    // takes this run's transcript, where the toggle's key names the row.
    let first = long_message();
    let rows = first.transcript.clone();
    let rt = run_at(first, DESKTOP);
    let toggle = more(&rt).expect("a long message offers Show more");
    assert_eq!(toggle.label.as_deref(), Some("Show more"));
    let folded = find(&rt, "user-text-fold").rect[3];
    let line = long_message().tokens().kit.ty.body.line_height;
    assert!(folded < line * 14.0, "the fold is {folded} tall");

    let mut host = long_message();
    host.transcript = rows;
    let key = toggle.key.unwrap_or_default();
    crate::conv::apply_t(&mut host, TranscriptIntent::ToggleRow(RowRef(key)));
    let mut rt = run_at(host, DESKTOP);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let open = more(&rt).expect("an open message offers Show less");
    assert_eq!(open.label.as_deref(), Some("Show less"));
    assert!(
        find(&rt, "user-text-fold").rect[3] > folded,
        "Show more does not open it"
    );
}

#[test]
fn with_folding_off_a_long_message_draws_whole() {
    set_reading(Reading {
        collapse_long: false,
        ..Reading::default()
    });
    let rt = run_at(long_message(), DESKTOP);
    set_reading(Reading::default());
    assert!(more(&rt).is_none(), "Show more with folding off");
    assert!(!has(&rt, "user-text-fold"));
}

#[test]
fn the_agents_name_sits_over_a_reply_only_while_asked_for() {
    set_reading(Reading::default());
    let rt = run_at(long_message(), DESKTOP);
    let name = find(&rt, "reply-agent");
    assert_eq!(name.text.as_deref(), Some("build"));
    set_reading(Reading {
        show_agent: false,
        ..Reading::default()
    });
    let rt = run_at(long_message(), DESKTOP);
    set_reading(Reading::default());
    assert!(
        !has(&rt, "reply-agent"),
        "the agent named with the switch off"
    );
}
