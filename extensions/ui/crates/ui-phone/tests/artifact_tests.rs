// Artifacts on the phone, the section's side: a kept artifact draws inline at
// Compact and opens as a page, a session artifact held by reference says why
// its content is elsewhere, sort, filter, copy and submit run in the section,
// an edit is a write over the kept revision, Keep and Pin are Withheld.

use systemprompt_artifact_wire::decode_html;
use systemprompt_ui_phone::components::locale::Catalogue;
use systemprompt_ui_phone::live::artifact::{ArtifactCall, to_wire};
use systemprompt_ui_phone::state::artifact::{ArtifactPhoneSay, ArtifactRefLine};
use systemprompt_ui_phone::{Effect, HapticKind, Screen};
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactBody, ArtifactIntent, ArtifactProblem, EditOp, EditTarget, Field,
    FieldControl, KeepPhase, Submit, Value, shown_rows,
};
use systemprompt_ui_sections::conversation::ConversationCapability;
use systemprompt_ui_views::inline_artifact::{block_key, part_key};

use crate::artifact_scene::{
    EN, LIVE_HTML, TABLE_HTML, art, calls, card, chat_lines, chat_with, hear, id, in_chat, kept,
    list, seed_island, table, with_clipboard,
};
use crate::support::{COMPACT, has, run, settle, tap, words};

#[test]
fn the_fixtures_decode_as_kept_documents() {
    let table = decode_html(TABLE_HTML).expect("the table fixture decodes");
    assert_eq!(table.title, "Revenue by region");
    assert_eq!(table.body.kind_name(), "table");
    let live = decode_html(LIVE_HTML).expect("the live fixture decodes");
    assert!(live.binding.is_some());
    assert_eq!(live.actions.len(), 2);
}

#[test]
fn the_phone_serves_artifacts_and_still_withholds_the_rest() {
    let state = in_chat();
    assert!(
        state
            .conversation
            .serves
            .has(ConversationCapability::Artifacts)
    );
    assert!(
        !state
            .conversation
            .serves
            .has(ConversationCapability::Mentions)
    );
    assert!(
        !state
            .conversation
            .serves
            .has(ConversationCapability::Attachments)
    );
}

#[test]
fn a_kept_artifact_draws_inline_at_compact_and_opens_as_a_page_on_tap() {
    let mut state = in_chat();
    chat_with(&mut state, vec![card("t1", "Revenue by region", "table")]);
    state
        .artifacts
        .section
        .hold_kept(kept("t1", "Revenue by region", table()));
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    assert!(has(&rt, &block_key("t1")), "{}", words(&rt));
    assert!(words(&rt).contains("Revenue by region"));
    let open = part_key("t1", "open");
    assert!(has(&rt, &open));
    tap(&mut rt, &open);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Artifact("t1".to_owned()));
    assert!(has(&rt, &block_key("t1")), "the page draws the same block");
}

#[test]
fn a_session_artifact_never_kept_shows_its_reference_and_why() {
    let mut state = in_chat();
    chat_with(&mut state, vec![card("r1", "Draft plan", "text")]);
    state.artifacts.refs.push(ArtifactRefLine {
        id: id("r1"),
        title: "Draft plan".to_owned(),
        kind: "text".to_owned(),
        version: 3,
        kept: None,
    });
    let reason = ArtifactPhoneSay::OnComputer.say(EN, &[]);
    assert_ne!(reason, "");
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let said = words(&rt);
    assert!(said.contains("Draft plan"), "{said}");
    assert!(said.contains(&reason), "{said}");
    rt.update(|s, _| s.routes.push(Screen::Artifact("r1".to_owned())));
    settle(&mut rt);
    let page = words(&rt);
    assert!(
        page.contains("Draft plan") && page.contains(&reason),
        "{page}"
    );
    assert!(page.contains('3'), "the version shows: {page}");
}

#[test]
fn sort_and_filter_run_in_the_section_without_asking_the_host() {
    let mut state = in_chat();
    state
        .artifacts
        .section
        .hold_kept(kept("t1", "Revenue", table()));
    state.artifact_intent(ArtifactIntent::SortBy {
        id: id("t1"),
        column: "revenue".to_owned(),
    });
    state.artifact_intent(ArtifactIntent::Filter {
        id: id("t1"),
        text: "so".to_owned(),
    });
    let held = art(&state, "t1");
    assert!(held.look.sort.is_some());
    let Some(ArtifactBody::Table { columns, rows }) = &held.body else {
        panic!("a table");
    };
    assert_eq!(shown_rows(columns, rows, &held.look).len(), 1);
    assert!(calls(&state).is_empty() && chat_lines(&state).is_empty());
}

#[test]
fn copy_goes_to_the_clipboard_with_a_light_tap() {
    let (mut state, platform) = with_clipboard();
    state
        .artifacts
        .section
        .hold_kept(kept("t1", "Revenue", table()));
    state.artifact_intent(ArtifactIntent::Copy(id("t1")));
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let copied: Vec<String> = platform
        .effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::TextCopied(text) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(copied.len(), 1);
    assert!(copied[0].contains("North") && copied[0].contains("200"));
    let state = rt.state;
    assert!(platform.haptics().contains(&HapticKind::Light));
    assert!(art(&state, "t1").look.copied);
}

#[test]
fn a_form_submit_is_a_chat_line_and_its_answer_marks_it_sent() {
    let mut state = in_chat();
    let form = ArtifactBody::Form {
        fields: vec![Field {
            key: "name".to_owned(),
            label: "Name".to_owned(),
            control: FieldControl::Text,
            required: false,
            placeholder: None,
        }],
        submit_label: None,
    };
    state
        .artifacts
        .section
        .hold(id("f1"), "Sign up".to_owned(), 1, form);
    state.artifact_intent(ArtifactIntent::SetField {
        id: id("f1"),
        key: "name".to_owned(),
        value: Value::Text("Ada".to_owned()),
    });
    state.artifact_intent(ArtifactIntent::Submit(id("f1")));
    let lines = chat_lines(&state);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Ada"), "{lines:?}");
    hear(&mut state, ArtifactAnswer::Sent(id("f1")));
    assert_eq!(art(&state, "f1").look.submit, Submit::Sent);
}

#[test]
fn an_edit_of_a_kept_artifact_writes_over_its_revision_and_a_stale_write_is_put_back() {
    let mut state = in_chat();
    let mut island = decode_html(TABLE_HTML).expect("the table fixture decodes");
    island.body = to_wire(&list());
    seed_island(&mut state, "doc-l1", island);
    state
        .artifacts
        .section
        .hold_kept(kept("l1", "Plan", list()));
    let before = art(&state, "l1").body;
    state.artifact_intent(ArtifactIntent::BeginEdit {
        id: id("l1"),
        target: EditTarget::Item { index: 0 },
    });
    state.artifact_intent(ArtifactIntent::Edit {
        id: id("l1"),
        op: EditOp::Tick {
            index: 0,
            done: true,
        },
    });
    let writes: Vec<ArtifactCall> = calls(&state)
        .into_iter()
        .filter(|call| matches!(call, ArtifactCall::Write { .. }))
        .collect();
    assert!(
        matches!(
            writes.as_slice(),
            [ArtifactCall::Write { document, base, .. }] if document == "doc-l1" && base == "rev-1"
        ),
        "{writes:?}"
    );
    assert_ne!(art(&state, "l1").body, before, "drawn at once");
    hear(
        &mut state,
        ArtifactAnswer::Written {
            id: id("l1"),
            version: 2,
        },
    );
    assert_eq!(art(&state, "l1").version, 2);
    assert!(art(&state, "l1").look.edit.writing.is_none());

    let landed = art(&state, "l1").body;
    state.artifact_intent(ArtifactIntent::Edit {
        id: id("l1"),
        op: EditOp::Tick {
            index: 1,
            done: true,
        },
    });
    hear(
        &mut state,
        ArtifactAnswer::WriteRefused {
            id: id("l1"),
            problem: ArtifactProblem::Stale,
            current_version: Some(3),
        },
    );
    let held = art(&state, "l1");
    assert_eq!(held.body, landed, "the refused edit's body is put back");
    assert!(
        held.look.edit.refused == Some(ArtifactProblem::Stale) || held.look.edit.stale_at.is_some()
    );
}

#[test]
fn keep_and_pin_are_withheld_with_a_reason_and_a_refused_tap() {
    let (mut state, platform) = with_clipboard();
    state
        .artifacts
        .section
        .hold(id("s1"), "Draft".to_owned(), 1, list());
    state.artifact_intent(ArtifactIntent::Keep(id("s1")));
    assert!(matches!(
        art(&state, "s1").look.kept.phase,
        KeepPhase::Failed(ArtifactProblem::Withheld)
    ));
    state
        .artifacts
        .section
        .hold_kept(kept("k1", "Plan", list()));
    state.artifact_intent(ArtifactIntent::Pin(id("k1")));
    assert!(!art(&state, "k1").look.kept.pinned);
    assert!(platform.haptics().contains(&HapticKind::Refused));
    assert!(calls(&state).is_empty(), "nothing went to the instance");
    assert_ne!(ArtifactPhoneSay::KeepHere.say(EN, &[]), "");
    assert_ne!(ArtifactPhoneSay::PinHere.say(EN, &[]), "");
}
