// Artifacts on the phone, the live side: the approval sheet asks Deny first
// and never takes the return key, Allow sends the exact input shown, consent
// and a refresh fold into the section, and the header count opens the list.

use systemprompt_ui_phone::components::theme::rune::{Key, KeyEvent};
use systemprompt_ui_phone::live::artifact::ArtifactCall;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactBody, ArtifactIntent, Consent, Freshness, Stamp,
};
use systemprompt_ui_views::docks::{artifact_action_allow_key, artifact_action_deny_key};
use systemprompt_ui_views::inline_artifact::{ARTIFACTS_COUNT_KEY, ARTIFACTS_LIST_KEY};

use crate::artifact_scene::{
    INPUT, art, asking, call_of, calls, card, chat_with, hear, id, in_chat, kept, live,
    live_island, ran, seed_island, table,
};
use crate::support::{COMPACT, context, find, has, run, settle, tap, words};
use systemprompt_artifact_wire::ActionRun;
use systemprompt_ui_phone::state::artifact;

#[test]
fn an_action_asks_in_a_sheet_with_deny_first_and_focus_on_deny() {
    let state = asking();
    let call = call_of(&state);
    assert!(ran(&state).is_empty(), "asking runs nothing");
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let (deny, allow) = (
        artifact_action_deny_key(&call),
        artifact_action_allow_key(&call),
    );
    assert!(has(&rt, &deny) && has(&rt, &allow));
    let order: Vec<Option<String>> = rt.elements().into_iter().map(|e| e.key).collect();
    let at = |key: &str| order.iter().position(|k| k.as_deref() == Some(key));
    assert!(at(&deny) < at(&allow), "Deny comes first");
    assert!(find(&rt, &deny).focused, "focus starts on Deny");
    let said = words(&rt);
    assert!(
        said.contains("Weekly summary") && said.contains("Analytics"),
        "{said}"
    );
}

#[test]
fn the_return_key_never_allows() {
    let mut rt = run(asking(), COMPACT, false);
    settle(&mut rt);
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    assert!(ran(&rt.state).is_empty(), "{:?}", calls(&rt.state));
}

#[test]
fn allow_sends_the_exact_input_the_sheet_showed_and_deny_sends_nothing() {
    let state = asking();
    let call = call_of(&state);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    tap(&mut rt, &artifact_action_allow_key(&call));
    let sent = ran(&rt.state);
    assert!(
        matches!(
            sent.as_slice(),
            [ArtifactCall::Run { document, server, tool, input, .. }]
                if document == "doc-w1" && server == "analytics" && tool == "export" && input == INPUT
        ),
        "{sent:?}"
    );

    let state = asking();
    let call = call_of(&state);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    tap(&mut rt, &artifact_action_deny_key(&call));
    settle(&mut rt);
    assert_eq!(ran(&rt.state), Vec::new());
    assert!(rt.state.artifacts.asking.is_none());
}

#[test]
fn an_island_that_changed_after_the_ask_sends_nothing() {
    let state = asking();
    let call = call_of(&state);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    rt.update(|s, _| {
        let mut island = live_island();
        if let Some(action) = island.actions.first_mut()
            && let ActionRun::Tool { input, .. } = &mut action.run
        {
            *input = serde_json::json!({"range": "year"});
        }
        seed_island(s, "doc-w1", island);
        s.artifacts.section.hold_kept(live("w1"));
    });
    tap(&mut rt, &artifact_action_allow_key(&call));
    settle(&mut rt);
    assert!(ran(&rt.state).is_empty(), "{:?}", calls(&rt.state));
    let refused = rt
        .state
        .artifacts
        .asking
        .as_ref()
        .and_then(|a| a.refused.clone());
    assert!(refused.is_some(), "the sheet stays and says why");
}

#[test]
fn consent_and_a_refresh_fold_into_the_section() {
    let mut state = in_chat();
    artifact::enter(&mut state, &context(1));
    seed_island(&mut state, "doc-w1", live_island());
    state.artifacts.section.hold_kept(live("w1"));
    hear(
        &mut state,
        ArtifactAnswer::Consented {
            id: id("w1"),
            granted: true,
        },
    );
    assert_eq!(art(&state, "w1").look.kept.live.consent, Consent::Granted);
    let owned = context(1).to_string();
    state.artifact_intent(ArtifactIntent::Refresh(id("w1")));
    assert!(calls(&state).iter().any(
        |call| matches!(call, ArtifactCall::Refresh { document, context, .. } if document == "doc-w1" && context.as_deref() == Some(owned.as_str()))
    ));
    hear(
        &mut state,
        ArtifactAnswer::Refreshed {
            id: id("w1"),
            body: ArtifactBody::Text {
                markdown: "Revenue is up.".to_owned(),
            },
            stamp: Stamp {
                at_ms: 1,
                shown: "just now".to_owned(),
            },
            missing: Vec::new(),
        },
    );
    let held = art(&state, "w1");
    assert_eq!(held.look.kept.live.fresh, Freshness::Fresh);
    assert!(held.look.kept.live.stamp.is_some());
    assert!(
        matches!(held.body, Some(ArtifactBody::Text { ref markdown }) if markdown == "Revenue is up.")
    );
}

#[test]
fn the_header_count_is_hidden_at_none_and_opens_the_list_at_some() {
    let mut empty = in_chat();
    chat_with(&mut empty, Vec::new());
    let rt = run(empty, COMPACT, false);
    assert!(!has(&rt, ARTIFACTS_COUNT_KEY));

    let mut state = in_chat();
    chat_with(&mut state, vec![card("t1", "Revenue", "table")]);
    state
        .artifacts
        .section
        .hold_kept(kept("t1", "Revenue", table()));
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    assert!(has(&rt, ARTIFACTS_COUNT_KEY));
    tap(&mut rt, ARTIFACTS_COUNT_KEY);
    settle(&mut rt);
    assert!(rt.state.artifacts.section.list_open);
    assert!(has(&rt, &format!("{ARTIFACTS_LIST_KEY}-rows")));
}
