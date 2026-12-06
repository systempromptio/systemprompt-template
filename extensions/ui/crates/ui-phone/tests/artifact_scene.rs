// Artifact scenes for the phone's tests: the section's bodies and kept
// items, a chat that holds an artifact line, and the kept documents as the
// fixtures hold them.

use std::sync::Arc;

use systemprompt_artifact_wire::{KeptArtifact, decode_html};
use systemprompt_ui_phone::bind::apply;
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::entry::install_theme;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::live::artifact::{ArtifactCall, ArtifactNews, Found};
use systemprompt_ui_phone::model::Admitted;
use systemprompt_ui_phone::state::artifact::ArtifactRefLine;
use systemprompt_ui_phone::{Intent, MemoryPlatform, PhoneState, Screen};
use systemprompt_ui_sections::artifact::{
    ActionKind, Artifact, ArtifactAnswer, ArtifactBody, ArtifactColumn, ArtifactIntent,
    ArtifactListItem, Declared, KeptItem, KeptRef, LiveAction, LiveSource, Value,
};
use systemprompt_ui_sections::conversation::model::{ArtifactCard, Line};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{COMPACT, mine, now, open_chat, reply, signed_in};

pub(crate) const EN: Locale = Locale::En;
pub(crate) const TABLE_HTML: &str = include_str!("fixtures/artifact/kept_table.html");
pub(crate) const LIVE_HTML: &str = include_str!("fixtures/artifact/kept_live.html");

pub(crate) fn id(text: &str) -> RowRef {
    RowRef(text.to_owned())
}

pub(crate) fn table() -> ArtifactBody {
    let column = |key: &str, numeric| ArtifactColumn {
        key: key.to_owned(),
        heading: key.to_uppercase(),
        numeric,
    };
    let row = |name: &str, n: f64| vec![Value::Text(name.to_owned()), Value::Number(n)];
    ArtifactBody::Table {
        columns: vec![column("region", false), column("revenue", true)],
        rows: vec![row("North", 120.0), row("South", 80.0), row("East", 200.0)],
    }
}

pub(crate) fn list() -> ArtifactBody {
    let item = |title: &str| ArtifactListItem {
        title: title.to_owned(),
        note: None,
        done: Some(false),
    };
    ArtifactBody::List {
        items: vec![item("Read the brief"), item("Send the plan")],
    }
}

pub(crate) fn kept(name: &str, title: &str, body: ArtifactBody) -> KeptItem {
    KeptItem {
        id: id(name),
        title: title.to_owned(),
        body,
        kept: KeptRef {
            document: format!("doc-{name}"),
            revision: Some("rev-1".to_owned()),
            folder: None,
        },
        pinned: false,
        source: None,
        actions: Vec::new(),
        stamp: None,
    }
}

pub(crate) const INPUT: &str = "{\"range\":\"week\"}";

// A kept text with a confirmed binding and one tool action.
pub(crate) fn live(name: &str) -> KeptItem {
    let mut item = kept(
        name,
        "Weekly summary",
        ArtifactBody::Text {
            markdown: "Nothing read yet.".to_owned(),
        },
    );
    item.source = Some(LiveSource {
        server: "analytics".to_owned(),
        server_name: "Analytics".to_owned(),
        tools: vec!["summary".to_owned(), "export".to_owned()],
        declared: Declared::Confirmed,
    });
    item.actions = vec![LiveAction {
        id: "export".to_owned(),
        label: "Export".to_owned(),
        kind: ActionKind::Tool {
            server: "analytics".to_owned(),
            server_name: "Analytics".to_owned(),
            tool: "export".to_owned(),
            summary: vec![("range".to_owned(), "week".to_owned())],
            input: INPUT.to_owned(),
        },
    }];
    item
}

pub(crate) fn card(name: &str, title: &str, kind: &str) -> Line {
    Line::Artifact(ArtifactCard {
        id: id(name),
        title: title.to_owned(),
        kind: kind.to_owned(),
    })
}

// A chat with the cards named, open on the chat screen.
pub(crate) fn chat_with(state: &mut PhoneState, cards: Vec<Line>) {
    let mut lines = vec![mine("Make the table", 2)];
    lines.extend(cards);
    lines.push(reply("Here it is.", true));
    open_chat(state, lines);
}

fn chat(cards: &[(&str, &str, &str)]) -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    chat_with(
        &mut state,
        cards.iter().map(|(n, t, k)| card(n, t, k)).collect(),
    );
    state
}

// Scenes for the look walk: register them in `scenes::ALL` to put them under
// the contrast floor with every other screen.
pub(crate) fn table_scene() -> PhoneState {
    let mut state = chat(&[("t1", "Revenue by region", "table")]);
    state
        .artifacts
        .section
        .hold_kept(kept("t1", "Revenue by region", table()));
    state
}

pub(crate) fn reference_scene() -> PhoneState {
    let mut state = chat(&[("r1", "Draft plan", "text")]);
    state.artifacts.refs.push(ArtifactRefLine {
        id: id("r1"),
        title: "Draft plan".to_owned(),
        kind: "text".to_owned(),
        version: 3,
        kept: None,
    });
    state
}

pub(crate) fn asking_scene() -> PhoneState {
    let mut state = chat(&[("w1", "Weekly summary", "text")]);
    state.artifacts.section.hold_kept(live("w1"));
    state.artifact_intent(ArtifactIntent::RunAction {
        id: id("w1"),
        action: "export".to_owned(),
    });
    state
}

pub(crate) fn in_chat() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    state
}

// A phone whose device has a clipboard, so a copy lands somewhere.
pub(crate) fn with_clipboard() -> (PhoneState, Arc<MemoryPlatform>) {
    install_theme();
    let platform = Arc::new(MemoryPlatform::new(true));
    let mut state = PhoneState::offline(COMPACT, Arc::<MemoryPlatform>::clone(&platform)).at(now());
    state.admitted = Admitted::ALL;
    state.routes.reset(Screen::Chat);
    (state, platform)
}

// The host's answer, folded the way the client's updates are.
pub(crate) fn hear(state: &mut PhoneState, answer: ArtifactAnswer) {
    apply(
        state,
        Update::Artifacts(Box::new(ArtifactNews::Answer(answer))),
    );
}

pub(crate) fn calls(state: &PhoneState) -> Vec<ArtifactCall> {
    state
        .sent
        .iter()
        .chain(&state.outbox)
        .filter_map(|intent| match intent {
            Intent::Artifacts(call) => Some(call.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn chat_lines(state: &PhoneState) -> Vec<String> {
    state
        .sent
        .iter()
        .chain(&state.outbox)
        .filter_map(|intent| match intent {
            Intent::ChatSend(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn art(state: &PhoneState, name: &str) -> Artifact {
    state
        .artifacts
        .section
        .get(&id(name))
        .cloned()
        .expect("a held artifact")
}

// The island a kept document holds, as a listing of the open chat finds it,
// so a write, a refresh and an action check what they send against it.
pub(crate) fn seed_island(state: &mut PhoneState, document: &str, island: KeptArtifact) {
    let conversation = id("chat-artifacts");
    systemprompt_ui_sections::artifact::enter(state, conversation.clone());
    let found = vec![Found {
        document: document.to_owned(),
        revision: Some("rev-1".to_owned()),
        island,
        live: (None, None),
        unread: None,
    }];
    apply(
        state,
        Update::Artifacts(Box::new(ArtifactNews::Listed {
            conversation,
            found,
        })),
    );
}

pub(crate) fn live_island() -> KeptArtifact {
    decode_html(LIVE_HTML).expect("the live fixture decodes")
}

pub(crate) fn asking() -> PhoneState {
    let mut state = in_chat();
    chat_with(&mut state, vec![card("w1", "Weekly summary", "text")]);
    seed_island(&mut state, "doc-w1", live_island());
    state.artifacts.section.hold_kept(live("w1"));
    state.artifact_intent(ArtifactIntent::RunAction {
        id: id("w1"),
        action: "export".to_owned(),
    });
    state
}

pub(crate) fn call_of(state: &PhoneState) -> String {
    state
        .artifacts
        .asking
        .as_ref()
        .map(|pending| pending.call.clone())
        .expect("an action waiting for approval")
}

pub(crate) fn ran(state: &PhoneState) -> Vec<ArtifactCall> {
    calls(state)
        .into_iter()
        .filter(|call| matches!(call, ArtifactCall::Run { .. }))
        .collect()
}
