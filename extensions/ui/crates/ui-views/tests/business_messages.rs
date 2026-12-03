// The Messages destination drawn from a plain model: each press hands the
// host the intent it names, the composer offers the attachment only when
// one can go, the words come in every language, and every intent has its
// palette entry.

use systemprompt_ui_views::business::{
    AttachmentChip, AuthorKind, ConversationMode, ConversationRow, MessageLine, MessagesHost,
    MessagesIntent, MessagesModel, ThreadView, messages_bindings_in, messages_page,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Place;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::{Reach, RowRef};

use crate::views_support::{BRAND, REGULAR, assert_state, find, has, run, settle, sizes, tokens};

struct App {
    model: MessagesModel,
    text: TextEdit,
    intents: Vec<MessagesIntent>,
    class: SizeClass,
    dark: bool,
}

fn send(app: &mut App, intent: MessagesIntent) {
    app.intents.push(intent);
}

const fn draft(app: &mut App) -> &mut TextEdit {
    &mut app.text
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = MessagesHost { send, draft };
    messages_page(
        tokens(BRAND, app.dark),
        &app.model,
        &app.text,
        host,
        app.class,
    )
}

fn app_at(
    model: MessagesModel,
    (class, dims): (SizeClass, (f32, f32)),
    dark: bool,
) -> Runtime<App> {
    run(
        App {
            model,
            text: TextEdit::default(),
            intents: Vec::new(),
            class,
            dark,
        },
        view,
        dims,
        dark,
    )
}

fn app(model: MessagesModel) -> Runtime<App> {
    app_at(model, (SizeClass::Regular, REGULAR), false)
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn list(unread: u32) -> MessagesModel {
    MessagesModel {
        place: Place::Pane,
        load: PageLoad::Ready,
        unread,
        conversations: vec![ConversationRow {
            id: RowRef("k1".to_owned()),
            title: "#sales".to_owned(),
            unread,
            selected: false,
            mode: ConversationMode::H2h,
        }],
        ..MessagesModel::default()
    }
}

fn thread(can_attach: bool, load: PageLoad) -> MessagesModel {
    let mut model = list(0);
    model.thread = Some(ThreadView {
        title: "#sales".to_owned(),
        load,
        messages: vec![MessageLine {
            id: RowRef("m1".to_owned()),
            author: "u1".to_owned(),
            mine: false,
            body: "hello".to_owned(),
            when: "2026-12-03 09:00".to_owned(),
            edited: true,
            attachments: vec!["Plan".to_owned()],
            ..MessageLine::default()
        }],
        attachments: vec![AttachmentChip {
            id: RowRef("d1".to_owned()),
            name: "Plan".to_owned(),
        }],
        can_attach,
        ..ThreadView::default()
    });
    model
}

#[test]
fn the_list_hands_the_host_open_and_refresh() {
    let mut rt = app(list(2));
    assert!(has(&rt, "conversation-unread-k1"));
    click(&mut rt, "conversation-k1");
    click(&mut rt, "messages-refresh");
    assert_eq!(
        rt.state.intents,
        [
            MessagesIntent::Open(RowRef("k1".to_owned())),
            MessagesIntent::Refresh
        ]
    );
}

#[test]
fn the_thread_hands_the_host_each_of_its_presses() {
    let mut rt = app(thread(true, PageLoad::Ready));
    assert!(has(&rt, "message-m1"));
    for key in [
        "message-attach-open",
        "message-attach-d1",
        "message-send",
        "thread-back",
    ] {
        click(&mut rt, key);
    }
    assert_eq!(
        rt.state.intents,
        [
            MessagesIntent::AttachOpenDocument,
            MessagesIntent::RemoveAttachment(RowRef("d1".to_owned())),
            MessagesIntent::Send,
            MessagesIntent::CloseThread,
        ]
    );
}

#[test]
fn the_attachment_step_waits_for_an_open_document() {
    let rt = app(thread(false, PageLoad::Ready));
    assert!(!has(&rt, "message-attach-open"));
}

#[test]
fn a_failed_thread_read_offers_a_retry() {
    let failed = PageLoad::Failed {
        cause: "no answer".to_owned(),
    };
    let mut rt = app(thread(false, failed));
    click(&mut rt, "thread-read-retry");
    assert_eq!(rt.state.intents, [MessagesIntent::Retry]);
}

#[test]
fn a_failed_send_says_why_in_place() {
    let mut model = thread(true, PageLoad::Ready);
    if let Some(open) = model.thread.as_mut() {
        open.failed = Some("not allowed".to_owned());
    }
    let rt = app(model);
    assert!(
        find(&rt, "thread-failed")
            .label
            .is_some_and(|l| l.contains("not allowed"))
    );
}

#[test]
fn the_conversations_speak_each_language() {
    let want = [
        (Locale::En, "No conversations yet."),
        (Locale::Es, "Aún no hay conversaciones."),
        (Locale::Fr, "Aucune conversation pour l'instant."),
        (Locale::Nl, "Nog geen gesprekken."),
    ];
    for (locale, empty) in want {
        let model = MessagesModel {
            locale,
            load: PageLoad::Ready,
            ..MessagesModel::default()
        };
        let rt = app(model);
        assert_eq!(
            find(&rt, "conversations-empty").label.as_deref(),
            Some(empty)
        );
    }
}

#[test]
fn every_intent_has_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let bindings = messages_bindings_in(locale);
        let row = Some(RowRef("k1".to_owned()));
        let made: Vec<MessagesIntent> = bindings
            .iter()
            .inspect(|b| assert!(matches!(b.reach, Reach::Palette(title) if !title.is_empty())))
            .filter_map(|b| b.intent(row.clone()))
            .collect();
        assert_eq!(made.len(), 8);
        assert!(made.contains(&MessagesIntent::ToggleEarlier));
        assert!(made.contains(&MessagesIntent::Open(RowRef("k1".to_owned()))));
        assert!(made.contains(&MessagesIntent::RemoveAttachment(RowRef("k1".to_owned()))));
    }
}

fn said(id: &str, author: &str, agent: Option<&str>) -> MessageLine {
    MessageLine {
        id: RowRef(id.to_owned()),
        author: author.to_owned(),
        author_kind: if agent.is_some() {
            AuthorKind::Agent
        } else {
            AuthorKind::Person
        },
        agent: agent.map(str::to_owned),
        body: format!("body of {id}"),
        when: "2026-12-03 09:00".to_owned(),
        ..MessageLine::default()
    }
}

fn thread_of(
    mode: ConversationMode,
    lines: Vec<MessageLine>,
    earlier_shown: bool,
) -> MessagesModel {
    let mut model = list(0);
    model.thread = Some(ThreadView {
        title: "#ops".to_owned(),
        mode,
        earlier_shown,
        load: PageLoad::Ready,
        messages: lines,
        ..ThreadView::default()
    });
    model
}

fn label(rt: &Runtime<App>, key: &str) -> String {
    find(rt, key).label.unwrap_or_default()
}

#[test]
fn a_persons_words_are_a_plain_line_with_no_agent_cue() {
    let rt = app(thread_of(
        ConversationMode::H2h,
        vec![said("m1", "Ana", None)],
        false,
    ));
    assert!(has(&rt, "message-m1"));
    assert!(!has(&rt, "message-m1-agent"));
    assert!(label(&rt, "message-m1").starts_with("Ana, "));
    assert!(!has(&rt, "thread-machine"));
}

#[test]
fn a_message_an_agent_wrote_for_a_person_says_who_wrote_it_for_whom() {
    let rt = app(thread_of(
        ConversationMode::A2h,
        vec![said("m1", "Ana", None), said("m2", "Ana", Some("scribe"))],
        false,
    ));
    assert_eq!(label(&rt, "message-m2-agent"), "Agent");
    assert!(label(&rt, "message-m2").starts_with("Written by scribe for Ana"));
    assert!(!has(&rt, "message-m1-agent"));
}

#[test]
fn the_agent_line_is_said_in_each_language() {
    let want = [
        (Locale::En, "Written by scribe for Ana"),
        (Locale::Es, "Escrito por scribe para Ana"),
        (Locale::Fr, "Écrit par scribe pour Ana"),
        (Locale::Nl, "Geschreven door scribe voor Ana"),
    ];
    for (locale, line) in want {
        let mut model = thread_of(
            ConversationMode::A2h,
            vec![said("m2", "Ana", Some("scribe"))],
            false,
        );
        model.locale = locale;
        let rt = app(model);
        assert!(label(&rt, "message-m2").starts_with(line), "{locale:?}");
    }
}

fn machine_lines() -> Vec<MessageLine> {
    (1..=6)
        .map(|n| {
            said(
                &format!("m{n}"),
                "Ana",
                Some(if n % 2 == 0 { "planner" } else { "builder" }),
            )
        })
        .collect()
}

#[test]
fn an_agents_only_thread_keeps_its_last_lines_and_says_both_sides_are_agents() {
    let mut rt = app(thread_of(ConversationMode::A2a, machine_lines(), false));
    assert!(label(&rt, "thread-machine-note").contains("Both sides"));
    assert!(label(&rt, "thread-mode").contains("Agent to agent"));
    for hidden in ["message-m1", "message-m2"] {
        assert!(!has(&rt, hidden), "{hidden} is folded");
    }
    for shown in ["message-m3", "message-m4", "message-m5", "message-m6"] {
        assert!(has(&rt, shown), "{shown} is drawn");
    }
    assert_eq!(label(&rt, "thread-earlier"), "Show 2 earlier lines");
    assert!(has(&rt, "message-send"), "a person can step in");
    click(&mut rt, "thread-earlier");
    assert_eq!(rt.state.intents, [MessagesIntent::ToggleEarlier]);
}

#[test]
fn the_folded_lines_show_when_asked_and_fold_again() {
    let rt = app(thread_of(ConversationMode::A2a, machine_lines(), true));
    assert!(has(&rt, "message-m1") && has(&rt, "message-m6"));
    assert_eq!(label(&rt, "thread-earlier"), "Show fewer lines");
    let short = app(thread_of(
        ConversationMode::A2a,
        machine_lines()[..3].to_vec(),
        false,
    ));
    assert!(!has(&short, "thread-earlier"), "nothing to fold");
}

#[test]
fn the_list_names_each_conversation_mode() {
    let mut model = list(0);
    model.conversations = [
        ("k1", ConversationMode::H2h),
        ("k2", ConversationMode::A2h),
        ("k3", ConversationMode::A2a),
    ]
    .into_iter()
    .map(|(id, mode)| ConversationRow {
        id: RowRef(id.to_owned()),
        title: id.to_owned(),
        mode,
        ..ConversationRow::default()
    })
    .collect();
    let rt = app(model);
    assert_eq!(label(&rt, "conversation-mode-k1"), "Person to person");
    assert_eq!(label(&rt, "conversation-mode-k2"), "Agent and person");
    assert_eq!(label(&rt, "conversation-mode-k3"), "Agent to agent");
}

#[test]
fn every_kind_of_sender_passes_the_state_checks_at_each_size_in_both_schemes() {
    for (class, dims) in sizes() {
        for dark in [false, true] {
            for (mode, lines) in [
                (ConversationMode::H2h, vec![said("m1", "Ana", None)]),
                (
                    ConversationMode::A2h,
                    vec![said("m2", "Ana", Some("scribe"))],
                ),
                (ConversationMode::A2a, machine_lines()),
            ] {
                let rt = app_at(thread_of(mode, lines, false), (class, dims), dark);
                assert_state(&rt, class);
            }
        }
    }
}
