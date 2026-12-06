// Artifacts on the phone, the bindings: a snapshot's references become the
// section's references and its transcript cards, and the phone's own reasons
// speak every language.

use systemprompt_identifiers::ArtifactId;
use systemprompt_mobile::{
    ChatArtifact, ComposerSnapshot, ConversationSnapshot, FeaturePhase, StreamPhase,
};
use systemprompt_ui_phone::bind::apply;
use systemprompt_ui_phone::components::locale::parity::assert_parity;
use systemprompt_ui_phone::components::locale::{Catalogue, Locale};
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::live::artifact::ArtifactCall;
use systemprompt_ui_phone::state::artifact::ArtifactPhoneSay;
use systemprompt_ui_sections::artifact::ArtifactBody;
use systemprompt_ui_sections::conversation::model::Line;

use crate::artifact_scene::{EN, calls, in_chat};
use crate::support::{context, open, open_chat};
use systemprompt_ui_sections::row::RowRef;

fn snapshot(refs: Vec<ChatArtifact>) -> ConversationSnapshot {
    ConversationSnapshot {
        phase: FeaturePhase::Content,
        agent: systemprompt_identifiers::AgentName::try_new("builder").expect("an agent name"),
        context_id: Some(context(1)),
        events: Vec::new(),
        messages: Vec::new(),
        tools: Vec::new(),
        transcript: Vec::new(),
        held: Vec::new(),
        questions: Vec::new(),
        desk: Vec::new(),
        widening: Vec::new(),
        todos: Vec::new(),
        reasoning: Vec::new(),
        outputs: Vec::new(),
        artifacts: refs,
        context: Vec::new(),
        stream: StreamPhase::Live,
        composer: ComposerSnapshot {
            text: String::new(),
            dictated: false,
            attachments: Vec::new(),
        },
        sent: Vec::new(),
        sending: false,
        send_fault: None,
        stopping: false,
        stopped: false,
        control_fault: None,
    }
}

fn reference(name: &str, kind: &str, title: &str, version: u32) -> ChatArtifact {
    ChatArtifact {
        artifact_id: ArtifactId::new(name.to_owned()),
        kind: kind.to_owned(),
        title: title.to_owned(),
        version,
        body_json: None,
    }
}

#[test]
fn a_snapshot_with_two_references_holds_both_and_asks_for_the_kept_documents() {
    let mut state = in_chat();
    open_chat(&mut state, Vec::new());
    open(&mut state).conversation = Some(RowRef(context(1).to_string()));
    let heard = snapshot(vec![
        reference("a1", "table", "Revenue by region", 2),
        reference("a2", "text", "Draft plan", 1),
    ]);
    apply(&mut state, Update::Conversation(heard));
    let refs = &state.artifacts.refs;
    assert_eq!(refs.len(), 2);
    assert!(
        refs.iter()
            .any(|r| r.title == "Draft plan" && r.version == 1)
    );
    assert!(calls(&state).contains(&ArtifactCall::List(context(1))));
    let cards = state.conversation.open.as_ref().map_or(0, |t| {
        t.lines
            .iter()
            .filter(|l| matches!(l, Line::Artifact(_)))
            .count()
    });
    assert_eq!(cards, 2, "each reference has its card in the transcript");
}

fn heard_with(refs: Vec<ChatArtifact>) -> systemprompt_ui_phone::PhoneState {
    let mut state = in_chat();
    open_chat(&mut state, Vec::new());
    open(&mut state).conversation = Some(RowRef(context(1).to_string()));
    apply(&mut state, Update::Conversation(snapshot(refs)));
    state
}

#[test]
fn a_body_the_snapshot_carries_draws_inline_instead_of_the_reference() {
    let mut carried = reference("a1", "table", "Revenue", 2);
    carried.body_json = Some(
        r#"{"type":"table","columns":[{"key":"region","label":"Region","numeric":false}],"rows":[["North"]]}"#
            .to_owned(),
    );
    let state = heard_with(vec![carried, reference("a2", "text", "Draft plan", 1)]);
    let held = state.artifacts.section.get(&RowRef("a1".to_owned()));
    assert!(
        matches!(held.and_then(|a| a.body.as_ref()), Some(ArtifactBody::Table { rows, .. }) if rows.len() == 1),
        "{held:?}"
    );
    let bare = state.artifacts.section.get(&RowRef("a2".to_owned()));
    assert!(
        bare.is_some_and(|a| a.body.is_none()),
        "no body keeps the reference"
    );
    assert_eq!(state.artifacts.refs.len(), 2);
}

#[test]
fn a_body_that_does_not_decode_keeps_the_reference() {
    let mut garbled = reference("a1", "text", "Notes", 1);
    garbled.body_json = Some("{\"type\":\"nonsense\"}".to_owned());
    let state = heard_with(vec![garbled]);
    let held = state.artifacts.section.get(&RowRef("a1".to_owned()));
    assert!(held.is_some_and(|a| a.body.is_none()), "{held:?}");
}

#[test]
fn the_phone_reasons_say_the_same_things_in_every_language() {
    assert_parity::<ArtifactPhoneSay>();
    let on_computer = ArtifactPhoneSay::OnComputer.say(EN, &[]);
    assert!(on_computer.contains("computer"), "{on_computer}");
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        for say in [ArtifactPhoneSay::OnComputer, ArtifactPhoneSay::KeepHere] {
            assert_ne!(
                say.say(locale, &[]),
                say.say(EN, &[]),
                "{say:?} in {locale:?}"
            );
        }
    }
}
