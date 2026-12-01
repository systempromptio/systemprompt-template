// The transcript's intents: every variant is in the table on a key or in
// the palette, and the transcript answers no approval: a held call's line
// asks the host for the request and changes nothing here.

use std::mem::discriminant;

use systemprompt_ui_views::transcript::{
    RowKind, RowRef, TranscriptIntent, TranscriptState, transcript_bindings,
};

use crate::conv::{BRAND, DESKTOP, PHONE, Run, SessionHost, fixture, has, run_at};

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let row = || RowRef("row".to_owned());
    let all = [
        TranscriptIntent::ToggleRow(row()),
        TranscriptIntent::FocusHeld(row()),
        TranscriptIntent::Retry(row()),
        TranscriptIntent::JumpToEnd,
        TranscriptIntent::LoadEarlier,
        TranscriptIntent::RetryLoad,
    ];
    let bound: Vec<_> = transcript_bindings()
        .iter()
        .filter_map(|b| b.intent(Some(row())))
        .map(|i| discriminant(&i))
        .collect();
    for intent in &all {
        assert!(
            bound.contains(&discriminant(intent)),
            "{intent:?} is unbound"
        );
    }
}

#[test]
fn the_waiting_line_asks_for_the_request_and_changes_nothing_here() {
    let (_, state) = fixture::approval();
    let before: TranscriptState = state.clone();
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.transcript = state;
    let mut rt = run_at(host, PHONE);
    Run::tap(&mut rt, "held-marker-call_4");
    rt.frame(1.0 / 60.0);
    rt.update(move |h, _| {
        assert_eq!(
            h.t_intents,
            [TranscriptIntent::FocusHeld(RowRef("call_4".to_owned()))]
        );
        assert_eq!(
            h.transcript.held, before.held,
            "the transcript owns no request"
        );
        assert!(h.transcript.records.is_empty());
    });
    assert!(has(&rt, "held-marker-call_4"), "the call still waits");
}

#[test]
fn a_tool_row_opens_in_place() {
    let host = SessionHost::new(BRAND, true);
    let key = host
        .transcript
        .rows
        .rows
        .iter()
        .find(|r| matches!(r.kind, systemprompt_ui_views::transcript::RowKind::Tool(_)))
        .map(|r| r.key.clone())
        .expect("a tool row");
    let mut rt = run_at(host, DESKTOP);
    assert!(!has(&rt, &format!("{key}-body")));
    Run::tap(&mut rt, &format!("toggle-{key}"));
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, &format!("{key}-body")));
}

// A host that offers message actions draws Copy under each settled message,
// once a reply; a press asks for the message by its id and reads Copied.
#[test]
fn copy_asks_for_the_message_by_its_id_and_reads_copied() {
    let mut state = fixture::ready();
    state.message_actions = true;
    let message = state
        .rows
        .rows
        .iter()
        .rev()
        .find(|r| matches!(r.kind, RowKind::User { .. }))
        .map(|r| r.key.clone())
        .unwrap_or_else(|| panic!("the fixture has no message from the person"));
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.transcript = state;
    let mut rt = run_at(host, DESKTOP);
    let copy = format!("copy-{message}");
    assert!(has(&rt, &copy), "a settled message draws no Copy");
    Run::tap(&mut rt, &copy);
    rt.frame(1.0 / 60.0);
    rt.update(move |h, _| {
        assert_eq!(
            h.t_intents,
            [TranscriptIntent::CopyMessage(RowRef(message.clone()))]
        );
        assert_eq!(h.transcript.copied.as_deref(), Some(message.as_str()));
    });
}

// A settled message from the person also offers Revert to here, asked for
// by the message's id; a reply offers none, and nothing does while a run
// goes, which the engine would refuse.
#[test]
fn revert_to_here_asks_for_the_person_s_message_by_its_id() {
    let mut state = fixture::ready();
    state.message_actions = true;
    let message = state
        .rows
        .rows
        .iter()
        .rev()
        .find(|r| matches!(r.kind, RowKind::User { .. }))
        .map(|r| r.key.clone())
        .unwrap_or_else(|| panic!("the fixture has no message from the person"));
    let reply = state.rows.rows.iter().find_map(|r| match &r.kind {
        RowKind::Assistant { message, .. } => Some(message.clone()),
        _ => None,
    });
    let mut busy = state.clone();
    busy.busy = true;
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.transcript = state;
    let mut rt = run_at(host, DESKTOP);
    let revert = format!("revert-{message}");
    assert!(
        has(&rt, &revert),
        "a settled message from the person draws no Revert to here"
    );
    if let Some(reply) = reply {
        assert!(
            !has(&rt, &format!("revert-{reply}")),
            "a reply offers a revert"
        );
    }
    Run::tap(&mut rt, &revert);
    rt.frame(1.0 / 60.0);
    rt.update(move |h, _| {
        assert_eq!(
            h.t_intents,
            [TranscriptIntent::RevertTo(RowRef(message.clone()))]
        );
    });
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.transcript = busy;
    let rt = run_at(host, DESKTOP);
    assert!(!has(&rt, &revert), "a running session offers a revert");
}
